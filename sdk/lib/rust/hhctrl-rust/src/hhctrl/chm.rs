use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn GetChmString(chm: *mut CHMInfo, offset: DWORD) -> LPCSTR {
    let mut str: LPCSTR = core::ptr::null::<CHAR>();
    let mut new_strings: *mut *mut CHAR = core::ptr::null_mut::<*mut CHAR>();
    let mut new_strings_size: DWORD = 0;

    if (*chm).strings_stream.is_null() {
        return core::ptr::null::<CHAR>();
    }

    if (*chm).strings_size <= (offset >> BLOCK_BITS) {
        new_strings_size = (offset >> BLOCK_BITS) + 1;
        new_strings = realloc(
            (*chm).strings as *mut core::ffi::c_void,
            (new_strings_size as usize) * core::mem::size_of::<*mut CHAR>(),
        ) as *mut *mut CHAR;
        if new_strings.is_null() {
            return core::ptr::null::<CHAR>();
        }
        memset(
            new_strings.add((*chm).strings_size as usize) as *mut core::ffi::c_void,
            0 as i32,
            ((new_strings_size - (*chm).strings_size) as usize) * core::mem::size_of::<*mut CHAR>(),
        );
        (*chm).strings = new_strings;
        (*chm).strings_size = new_strings_size;
    }

    if (*(*chm).strings.add((offset >> BLOCK_BITS) as usize)).is_null() {
        let mut pos: LARGE_INTEGER = core::mem::zeroed();
        let mut read: DWORD = 0;
        let mut hres: HRESULT = 0;

        pos.QuadPart = (offset & !BLOCK_MASK) as i64;
        hres = IStream_Seek(
            (*chm).strings_stream,
            pos,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut(),
        );
        if hres < 0 {
            WARN!("Seek failed: %08lx\n", hres);
            return core::ptr::null::<CHAR>();
        }

        *(*chm).strings.add((offset >> BLOCK_BITS) as usize) =
            malloc(BLOCK_SIZE as usize) as *mut CHAR;

        hres = IStream_Read(
            (*chm).strings_stream,
            *(*chm).strings.add((offset >> BLOCK_BITS) as usize) as *mut core::ffi::c_void,
            BLOCK_SIZE as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if hres < 0 {
            WARN!("Read failed: %08lx\n", hres);
            free(
                *(*chm).strings.add((offset >> BLOCK_BITS) as usize) as *mut core::ffi::c_void,
            );
            *(*chm).strings.add((offset >> BLOCK_BITS) as usize) = core::ptr::null_mut();
            return core::ptr::null::<CHAR>();
        }
    }

    str = (*(*chm).strings.add((offset >> BLOCK_BITS) as usize))
        .add((offset & BLOCK_MASK) as usize) as LPCSTR;

    TRACE!(
        "offset %#lx => %s\n",
        offset,
        debugstr_a(str as *const core::ffi::c_char)
    );
    return str;
}

unsafe extern "C" fn ReadChmSystem(chm: *mut CHMInfo) -> BOOL {
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut ver: DWORD = 0xdeadbeef;
    let mut read: DWORD = 0;
    let mut buf_size: DWORD = 0;
    let mut buf: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut new_buf: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut hres: HRESULT;

    #[repr(C)]
    struct Entry {
        code: WORD,
        len: WORD,
    }
    let mut entry: Entry = Entry { code: 0, len: 0 };

    static mut wszSYSTEM: [WCHAR; 8] = [0x0023u16, 0x0053, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x0000];

    hres = IStorage_OpenStream(
        (*chm).pStorage,
        core::ptr::addr_of!(wszSYSTEM) as *const WCHAR,
        core::ptr::null_mut(),
        STGM_READ,
        0,
        core::ptr::addr_of_mut!(stream),
    );
    if hres < 0 {
        WARN!(
            "Could not open #SYSTEM stream: %08lx\n",
            hres
        );
        return (FALSE) as BOOL;
    }

    IStream_Read(
        stream,
        core::ptr::addr_of_mut!(ver) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::addr_of_mut!(read),
    );

    buf_size = (8 as usize * core::mem::size_of::<DWORD>()) as DWORD;
    buf = malloc(buf_size as usize) as *mut core::ffi::c_char;
    if buf.is_null() {
        IStream_Release(stream);
        return (FALSE) as BOOL;
    }

    while 1 != 0 {
        hres = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(entry) as *mut core::ffi::c_void,
            core::mem::size_of::<Entry>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if hres != S_OK {
            break;
        }

        if entry.len as DWORD > buf_size {
            new_buf = realloc(buf as *mut core::ffi::c_void, entry.len as usize)
                as *mut core::ffi::c_char;
            if new_buf.is_null() {
                hres = E_OUTOFMEMORY;
                break;
            }
            buf = new_buf;
            buf_size = entry.len as DWORD;
        }

        hres = IStream_Read(
            stream,
            buf as *mut core::ffi::c_void,
            entry.len as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if hres != S_OK {
            break;
        }

        match entry.code as i32 {
            0x0 => {
                TRACE!(
                    "TOC is %s\n",
                    debugstr_an(buf, entry.len as i32)
                );
                free((*chm).defToc as *mut core::ffi::c_void);
                (*chm).defToc = strdupnAtoW(buf as LPCSTR, entry.len as LONG) as *mut WCHAR;
            }
            0x2 => {
                TRACE!(
                    "Default topic is %s\n",
                    debugstr_an(buf, entry.len as i32)
                );
                free((*chm).defTopic as *mut core::ffi::c_void);
                (*chm).defTopic = strdupnAtoW(buf as LPCSTR, entry.len as LONG) as *mut WCHAR;
            }
            0x3 => {
                TRACE!(
                    "Title is %s\n",
                    debugstr_an(buf, entry.len as i32)
                );
                free((*chm).defTitle as *mut core::ffi::c_void);
                (*chm).defTitle = strdupnAtoW(buf as LPCSTR, entry.len as LONG) as *mut WCHAR;
            }
            0x4 => {
                // TODO: Currently only the Locale ID is loaded from this field
                TRACE!(
                    "Locale is: %ld\n",
                    *(buf.offset(0 as isize) as *mut LCID)
                );
                if GetLocaleInfoW(
                    *(buf.offset(0 as isize) as *mut LCID),
                    (LOCALE_IDEFAULTANSICODEPAGE | LOCALE_RETURN_NUMBER) as LCTYPE,
                    core::ptr::addr_of_mut!((*chm).codePage) as LPWSTR,
                    (core::mem::size_of::<UINT>() / core::mem::size_of::<WCHAR>()) as i32,
                ) == 0
                {
                    (*chm).codePage = CP_ACP as UINT;
                }
            }
            0x5 => {
                TRACE!(
                    "Window name is %s\n",
                    debugstr_an(buf, entry.len as i32)
                );
                (*chm).defWindow = strdupnAtoW(buf as LPCSTR, entry.len as LONG) as *mut WCHAR;
            }
            0x6 => {
                TRACE!(
                    "Compiled file is %s\n",
                    debugstr_an(buf, entry.len as i32)
                );
                free((*chm).compiledFile as *mut core::ffi::c_void);
                (*chm).compiledFile = strdupnAtoW(buf as LPCSTR, entry.len as LONG) as *mut WCHAR;
            }
            0x9 => {
                TRACE!(
                    "Version is %s\n",
                    debugstr_an(buf, entry.len as i32)
                );
            }
            0xa => {
                TRACE!("Time is %08lx\n", *(buf as *mut DWORD));
            }
            0xc => {
                TRACE!("Number of info types: %ld\n", *(buf as *mut DWORD));
            }
            0xf => {
                TRACE!("Check sum: %lx\n", *(buf as *mut DWORD));
            }
            _ => {
                TRACE!(
                    "unhandled code %x, size %x\n",
                    entry.code as i32,
                    entry.len as i32
                );
            }
        }
    }

    free(buf as *mut core::ffi::c_void);
    IStream_Release(stream);

    return (hres >= 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn FindContextAlias(chm: *mut CHMInfo, index: DWORD) -> LPWSTR {
    let mut ivb_stream: *mut IStream = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut read: DWORD = 0;
    let mut i: DWORD = 0;
    let mut buf: *mut DWORD = core::ptr::null_mut();
    let mut ret: LPCSTR = core::ptr::null();
    let mut hres: HRESULT;

    static wszIVB: [WCHAR; 5] = [0x0023u16, 0x0049, 0x0056, 0x0042, 0x0000];

    hres = IStorage_OpenStream(
        (*chm).pStorage,
        core::ptr::addr_of!(wszIVB) as LPCOLESTR,
        core::ptr::null_mut(),
        STGM_READ as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(ivb_stream),
    );
    if hres < 0 {
        WARN!("Could not open #IVB stream: %08lx\n", hres);
        return core::ptr::null_mut();
    }

    hres = IStream_Read(
        ivb_stream,
        core::ptr::addr_of_mut!(size) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::addr_of_mut!(read),
    );
    if hres < 0 {
        WARN!("Read failed: %08lx\n", hres);
        IStream_Release(ivb_stream);
        return core::ptr::null_mut();
    }

    buf = malloc(size as usize) as *mut DWORD;
    hres = IStream_Read(
        ivb_stream,
        buf as *mut core::ffi::c_void,
        size as ULONG,
        core::ptr::addr_of_mut!(read),
    );
    IStream_Release(ivb_stream);
    if hres < 0 {
        WARN!("Read failed: %08lx\n", hres);
        free(buf as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    size = ((size as usize) / (2 * core::mem::size_of::<DWORD>())) as DWORD;

    i = 0;
    while i < size {
        if *buf.offset((2 * i) as isize) == index {
            ret = GetChmString(
                chm,
                *buf.offset((2 * i + 1) as isize),
            );
            break;
        }
        i += 1;
    }

    free(buf as *mut core::ffi::c_void);

    TRACE!("returning %s\n", debugstr_a(ret as *const core::ffi::c_char));
    return strdupAtoW(ret);
}

unsafe extern "C" fn FindHTMLHelpSetting(info: *mut HHInfo, extW: *const WCHAR) -> *mut WCHAR {
    static mut periodW: [u16; 2] = [0x002Eu16, 0x0000];
    let mut pStorage: *mut IStorage = (*(*info).pCHMInfo).pStorage;
    let mut pStream: *mut IStream = core::ptr::null_mut();
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    filename = malloc(
        ((wcslen((*(*info).pCHMInfo).compiledFile) as usize
            + wcslen(core::ptr::addr_of!(periodW) as *const WCHAR) as usize
            + wcslen(extW) as usize
            + 1 as usize)
            * core::mem::size_of::<WCHAR>()) as usize,
    ) as *mut WCHAR;
    lstrcpyW(filename as LPWSTR, (*(*info).pCHMInfo).compiledFile as LPCWSTR);
    lstrcatW(filename as LPWSTR, core::ptr::addr_of!(periodW) as LPCWSTR);
    lstrcatW(filename as LPWSTR, extW as LPCWSTR);
    hr = IStorage_OpenStream(
        pStorage,
        filename as LPCOLESTR,
        core::ptr::null_mut(),
        STGM_READ as DWORD,
        0 as DWORD,
        &raw mut pStream,
    );
    if hr < 0 as HRESULT {
        free(filename as *mut core::ffi::c_void);
        return strdupAtoW(b"\0".as_ptr() as LPCSTR) as *mut WCHAR;
    }
    IStream_Release(pStream);
    return filename;
}

unsafe extern "C" fn MergeChmString(src: LPCWSTR, dst: *mut *mut WCHAR) -> *mut WCHAR {
    if (*dst).is_null() {
        *dst = wcsdup(src as *const wchar_t) as *mut WCHAR;
    }
    return *dst;
}
#[no_mangle]
pub unsafe extern "C" fn MergeChmProperties(src: *mut HH_WINTYPEW, info: *mut HHInfo, override_0: BOOL) {
    let mut unhandled_params: DWORD = (*src).fsValidMembers
        & !((HHWIN_PARAM_PROPERTIES as DWORD)
            | (HHWIN_PARAM_STYLES as DWORD)
            | (HHWIN_PARAM_EXSTYLES as DWORD)
            | (HHWIN_PARAM_RECT as DWORD)
            | (HHWIN_PARAM_NAV_WIDTH as DWORD)
            | (HHWIN_PARAM_SHOWSTATE as DWORD)
            | (HHWIN_PARAM_INFOTYPES as DWORD)
            | (HHWIN_PARAM_TB_FLAGS as DWORD)
            | (HHWIN_PARAM_EXPANSION as DWORD)
            | (HHWIN_PARAM_TABPOS as DWORD)
            | (HHWIN_PARAM_TABORDER as DWORD)
            | (HHWIN_PARAM_HISTORY_COUNT as DWORD)
            | (HHWIN_PARAM_CUR_TAB as DWORD));
    let dst: *mut HH_WINTYPEW = core::ptr::addr_of_mut!((*info).WinType);
    let mut merge: DWORD = if override_0 != 0 {
        (*src).fsValidMembers
    } else {
        (*src).fsValidMembers & !(*dst).fsValidMembers
    };

    if unhandled_params != 0 {
        FIXME!("Unsupported fsValidMembers fields: 0x%lx\n", unhandled_params);
    }

    (*dst).fsValidMembers |= merge;
    if (*dst).cbStruct == 0 {
        /* If the structure has not been filled in yet then use all of the values */
        (*dst).cbStruct = core::mem::size_of::<HH_WINTYPEW>() as _;
        merge = !(0 as DWORD);
    }
    if (merge & (HHWIN_PARAM_PROPERTIES as DWORD)) != 0 {
        (*dst).fsWinProperties = (*src).fsWinProperties;
    }
    if (merge & (HHWIN_PARAM_STYLES as DWORD)) != 0 {
        (*dst).dwStyles = (*src).dwStyles;
    }
    if (merge & (HHWIN_PARAM_EXSTYLES as DWORD)) != 0 {
        (*dst).dwExStyles = (*src).dwExStyles;
    }
    if (merge & (HHWIN_PARAM_RECT as DWORD)) != 0 {
        (*dst).rcWindowPos = (*src).rcWindowPos;
    }
    if (merge & (HHWIN_PARAM_NAV_WIDTH as DWORD)) != 0 {
        (*dst).iNavWidth = (*src).iNavWidth;
    }
    if (merge & (HHWIN_PARAM_SHOWSTATE as DWORD)) != 0 {
        (*dst).nShowState = (*src).nShowState;
    }
    if (merge & (HHWIN_PARAM_INFOTYPES as DWORD)) != 0 {
        (*dst).paInfoTypes = (*src).paInfoTypes;
    }
    if (merge & (HHWIN_PARAM_TB_FLAGS as DWORD)) != 0 {
        (*dst).fsToolBarFlags = (*src).fsToolBarFlags;
    }
    if (merge & (HHWIN_PARAM_EXPANSION as DWORD)) != 0 {
        (*dst).fNotExpanded = (*src).fNotExpanded;
    }
    if (merge & (HHWIN_PARAM_TABPOS as DWORD)) != 0 {
        (*dst).tabpos = (*src).tabpos;
    }
    if (merge & (HHWIN_PARAM_TABORDER as DWORD)) != 0 {
        memcpy(
            core::ptr::addr_of_mut!((*dst).tabOrder) as *mut BYTE as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*src).tabOrder) as *mut BYTE as *const core::ffi::c_void,
            core::mem::size_of::<[BYTE; 20]>(),
        );
    }
    if (merge & (HHWIN_PARAM_HISTORY_COUNT as DWORD)) != 0 {
        (*dst).cHistory = (*src).cHistory;
    }
    if (merge & (HHWIN_PARAM_CUR_TAB as DWORD)) != 0 {
        (*dst).curNavType = (*src).curNavType;
    }

    /*
     * Note: We assume that hwndHelp, hwndCaller, hwndToolBar, hwndNavigation, and hwndHTML cannot be
     * modified by the user.  rcHTML and rcMinSize are not currently supported, so don't bother to copy them.
     */

    (*dst).pszType = MergeChmString(
        (*src).pszType,
        core::ptr::addr_of_mut!((*info).stringsW.pszType),
    ) as LPCWSTR;
    (*dst).pszFile = MergeChmString(
        (*src).pszFile,
        core::ptr::addr_of_mut!((*info).stringsW.pszFile),
    ) as LPCWSTR;
    (*dst).pszToc = MergeChmString(
        (*src).pszToc,
        core::ptr::addr_of_mut!((*info).stringsW.pszToc),
    ) as LPCWSTR;
    (*dst).pszIndex = MergeChmString(
        (*src).pszIndex,
        core::ptr::addr_of_mut!((*info).stringsW.pszIndex),
    ) as LPCWSTR;
    (*dst).pszCaption = MergeChmString(
        (*src).pszCaption,
        core::ptr::addr_of_mut!((*info).stringsW.pszCaption),
    ) as LPCWSTR;
    (*dst).pszHome = MergeChmString(
        (*src).pszHome,
        core::ptr::addr_of_mut!((*info).stringsW.pszHome),
    ) as LPCWSTR;
    (*dst).pszJump1 = MergeChmString(
        (*src).pszJump1,
        core::ptr::addr_of_mut!((*info).stringsW.pszJump1),
    ) as LPCWSTR;
    (*dst).pszJump2 = MergeChmString(
        (*src).pszJump2,
        core::ptr::addr_of_mut!((*info).stringsW.pszJump2),
    ) as LPCWSTR;
    (*dst).pszUrlJump1 = MergeChmString(
        (*src).pszUrlJump1,
        core::ptr::addr_of_mut!((*info).stringsW.pszUrlJump1),
    ) as LPCWSTR;
    (*dst).pszUrlJump2 = MergeChmString(
        (*src).pszUrlJump2,
        core::ptr::addr_of_mut!((*info).stringsW.pszUrlJump2),
    ) as LPCWSTR;

    /* FIXME: pszCustomTabs is a list of multiple zero-terminated strings so ReadString won't
     * work in this case
     */
}

unsafe extern "C" fn ConvertChmString(info: *mut HHInfo, id: DWORD) -> *mut WCHAR {
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    if id != 0 {
        ret = strdupAtoW(GetChmString((*info).pCHMInfo, id)) as *mut WCHAR;
    }
    return ret;
}

unsafe extern "C" fn wintype_free(wintype: *mut HH_WINTYPEW) {
    free((*wintype).pszType as *mut core::ffi::c_void);
    free((*wintype).pszCaption as *mut core::ffi::c_void);
    free((*wintype).paInfoTypes as *mut core::ffi::c_void);
    free((*wintype).pszToc as *mut core::ffi::c_void);
    free((*wintype).pszIndex as *mut core::ffi::c_void);
    free((*wintype).pszFile as *mut core::ffi::c_void);
    free((*wintype).pszHome as *mut core::ffi::c_void);
    free((*wintype).pszJump1 as *mut core::ffi::c_void);
    free((*wintype).pszJump2 as *mut core::ffi::c_void);
    free((*wintype).pszUrlJump1 as *mut core::ffi::c_void);
    free((*wintype).pszUrlJump2 as *mut core::ffi::c_void);
    free((*wintype).pszCustomTabs as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn LoadWinTypeFromCHM(mut info: *mut HHInfo) -> BOOL {
    let mut liOffset: LARGE_INTEGER = core::mem::zeroed();
    let mut pStorage: *mut IStorage = (*(*info).pCHMInfo).pStorage;
    let mut pStream: *mut IStream = core::ptr::null_mut();
    let mut wintype: HH_WINTYPEW = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut cbRead: DWORD = 0;
    let mut ret: BOOL = FALSE as BOOL;

    static empty: [WCHAR; 1] = [0];
    static toc_extW: [WCHAR; 4] = [0x0068u16, 0x0068, 0x0063, 0x0000];
    static index_extW: [WCHAR; 4] = [0x0068u16, 0x0068, 0x006B, 0x0000];
    static windowsW: [WCHAR; 9] = [0x0023u16, 0x0057, 0x0049, 0x004E, 0x0044, 0x004F, 0x0057, 0x0053, 0x0000];

    /* HH_WINTYPE as stored on disk. */
    #[allow(non_camel_case_types)]
    #[repr(C)]
    struct file_wintype {
        cbStruct: core::ffi::c_int,
        fUniCodeStrings: BOOL,
        pszType: DWORD,
        fsValidMembers: DWORD,
        fsWinProperties: DWORD,
        pszCaption: DWORD,
        dwStyles: DWORD,
        dwExStyles: DWORD,
        rcWindowPos: RECT,
        nShowState: core::ffi::c_int,
        hwndHelp: DWORD,
        hwndCaller: DWORD,
        paInfoTypes: DWORD,
        hwndToolBar: DWORD,
        hwndNavigation: DWORD,
        hwndHTML: DWORD,
        iNavWidth: core::ffi::c_int,
        rcHTML: RECT,
        pszToc: DWORD,
        pszIndex: DWORD,
        pszFile: DWORD,
        pszHome: DWORD,
        fsToolBarFlags: DWORD,
        fNotExpanded: BOOL,
        curNavType: core::ffi::c_int,
        tabpos: core::ffi::c_int,
        idNotify: core::ffi::c_int,
        tabOrder: [BYTE; (HH_MAX_TABS + 1) as _],
        cHistory: core::ffi::c_int,
        pszJump1: DWORD,
        pszJump2: DWORD,
        pszUrlJump1: DWORD,
        pszUrlJump2: DWORD,
        rcMinSize: RECT,
        cbInfoTypes: core::ffi::c_int,
        pszCustomTabs: DWORD,
    }
    let mut file_wintype: file_wintype = core::mem::zeroed();

    const REACTOS: bool = true;

    memset(
        &raw mut wintype as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<HH_WINTYPEW>() as usize,
    );
    wintype.cbStruct = core::mem::size_of::<HH_WINTYPEW>() as core::ffi::c_int;
    wintype.fUniCodeStrings = TRUE as BOOL;

    'done: {
        hr = IStorage_OpenStream(
            pStorage,
            &raw const windowsW as LPCWSTR,
            core::ptr::null_mut(),
            STGM_READ as DWORD,
            0 as DWORD,
            &raw mut pStream,
        );
        if hr >= 0 as HRESULT {
            /* jump past the #WINDOWS header */
            liOffset.QuadPart =
                (core::mem::size_of::<DWORD>() * 2 as usize) as LONGLONG;

            hr = IStream_Seek(
                pStream,
                liOffset,
                STREAM_SEEK_SET as DWORD,
                core::ptr::null_mut(),
            );
            if hr < 0 as HRESULT {
                break 'done;
            }

            /* read the HH_WINTYPE struct data */
            hr = IStream_Read(
                pStream,
                &raw mut file_wintype as *mut core::ffi::c_void,
                core::mem::size_of::<file_wintype>() as DWORD,
                &raw mut cbRead,
            );
            if hr < 0 as HRESULT {
                break 'done;
            }

            /* convert the #STRINGS offsets to actual strings */
            wintype.pszType = ConvertChmString(info, file_wintype.pszType) as LPCWSTR;
            wintype.fsValidMembers = file_wintype.fsValidMembers;
            wintype.fsWinProperties = file_wintype.fsWinProperties;
            wintype.pszCaption = ConvertChmString(info, file_wintype.pszCaption) as LPCWSTR;
            wintype.dwStyles = file_wintype.dwStyles;
            wintype.dwExStyles = file_wintype.dwExStyles;
            wintype.rcWindowPos = file_wintype.rcWindowPos;
            wintype.nShowState = file_wintype.nShowState;
            wintype.iNavWidth = file_wintype.iNavWidth;
            wintype.rcHTML = file_wintype.rcHTML;
            wintype.pszToc = ConvertChmString(info, file_wintype.pszToc) as LPCWSTR;
            wintype.pszIndex = ConvertChmString(info, file_wintype.pszIndex) as LPCWSTR;
            wintype.pszFile = ConvertChmString(info, file_wintype.pszFile) as LPCWSTR;
            wintype.pszHome = ConvertChmString(info, file_wintype.pszHome) as LPCWSTR;
            wintype.fsToolBarFlags = file_wintype.fsToolBarFlags;
            wintype.fNotExpanded = file_wintype.fNotExpanded;
            wintype.curNavType = file_wintype.curNavType;
            wintype.tabpos = file_wintype.tabpos;
            wintype.idNotify = file_wintype.idNotify;
            memcpy(
                &raw mut wintype.tabOrder as *mut core::ffi::c_void,
                &raw mut file_wintype.tabOrder as *mut BYTE as *const core::ffi::c_void,
                core::mem::size_of::<[BYTE; (HH_MAX_TABS + 1) as _]>() as usize,
            );
            wintype.cHistory = file_wintype.cHistory;
            wintype.pszJump1 = ConvertChmString(info, file_wintype.pszJump1) as LPCWSTR;
            wintype.pszJump2 = ConvertChmString(info, file_wintype.pszJump2) as LPCWSTR;
            wintype.pszUrlJump1 = ConvertChmString(info, file_wintype.pszUrlJump1) as LPCWSTR;
            wintype.pszUrlJump2 = ConvertChmString(info, file_wintype.pszUrlJump2) as LPCWSTR;
            wintype.rcMinSize = file_wintype.rcMinSize;
            wintype.cbInfoTypes = file_wintype.cbInfoTypes;
        } else {
            /* no defined window types so use (hopefully) sane defaults */
            static defaultwinW: [WCHAR; 11] = [
    0x0064u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0077, 0x0069, 0x006E,
    0x0000,
];
            wintype.pszType = wcsdup(
                if !(*(*info).pCHMInfo).defWindow.is_null() {
                    (*(*info).pCHMInfo).defWindow as *const WCHAR
                } else {
                    &raw const defaultwinW as *const WCHAR
                },
            ) as LPCWSTR;
            wintype.pszToc = wcsdup(
                if !(*(*info).pCHMInfo).defToc.is_null() {
                    (*(*info).pCHMInfo).defToc as *const WCHAR
                } else {
                    &raw const empty as *const WCHAR
                },
            ) as LPCWSTR;
            wintype.pszIndex = wcsdup(&raw const empty as *const WCHAR) as LPCWSTR;
            wintype.fsValidMembers = 0 as DWORD;
            wintype.fsWinProperties = HHWIN_PROP_TRI_PANE as DWORD;
            wintype.dwStyles = WS_POPUP as DWORD;
            wintype.dwExStyles = 0 as DWORD;
            wintype.nShowState = SW_SHOW as core::ffi::c_int;
            wintype.curNavType = HHWIN_NAVTYPE_TOC as core::ffi::c_int;
        }

        /* merge the new data with any pre-existing HH_WINTYPE structure */
        MergeChmProperties(&raw mut wintype, info, FALSE as BOOL);
        if (*info).WinType.pszCaption.is_null() {
            {
                (*info).stringsW.pszCaption = (if !(*(*info).pCHMInfo).defTitle.is_null() {
                    wcsdup((*(*info).pCHMInfo).defTitle as *const WCHAR) as *mut WCHAR
                } else {
                    HH_LoadString(IDS_DEFTITLE as DWORD) as *mut WCHAR
                }) as *mut WCHAR;
            }
            (*info).WinType.pszCaption = (*info).stringsW.pszCaption as LPCWSTR;
        }
        if (*info).WinType.pszFile.is_null() {
            (*info).stringsW.pszFile = wcsdup(
                if !(*(*info).pCHMInfo).defTopic.is_null() {
                    (*(*info).pCHMInfo).defTopic as *const WCHAR
                } else {
                    &raw const empty as *const WCHAR
                },
            ) as *mut WCHAR;
            (*info).WinType.pszFile = (*info).stringsW.pszFile as LPCWSTR;
        }
        if (*info).WinType.pszToc.is_null() {
            (*info).stringsW.pszToc =
                FindHTMLHelpSetting(info, &raw const toc_extW as *const WCHAR) as *mut WCHAR;
            (*info).WinType.pszToc = (*info).stringsW.pszToc as LPCWSTR;
        }
        if (*info).WinType.pszIndex.is_null() {
            (*info).stringsW.pszIndex =
                FindHTMLHelpSetting(info, &raw const index_extW as *const WCHAR) as *mut WCHAR;
            (*info).WinType.pszIndex = (*info).stringsW.pszIndex as LPCWSTR;
        }

        wintype_free(&raw mut wintype);
        ret = TRUE as BOOL;
    }

    if !pStream.is_null() {
        IStream_Release(pStream);
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn skip_schema(mut url: LPCWSTR) -> LPCWSTR {
    static its_schema: [u16; 4] = [0x0069u16, 0x0074, 0x0073, 0x003A];
    static msits_schema: [u16; 7] = [0x006Du16, 0x0073, 0x002D, 0x0069, 0x0074, 0x0073, 0x003A];
    static mk_schema: [u16; 14] = [
    0x006Du16, 0x006B, 0x003A, 0x0040, 0x004D, 0x0053, 0x0049, 0x0054, 0x0053, 0x0074,
    0x006F, 0x0072, 0x0065, 0x003A,
];

    if wcsnicmp(
        core::ptr::addr_of!(its_schema) as *const u16,
        url,
        (ARRAY_SIZE!(its_schema)) as _,
    ) == 0
    {
        return url.offset(ARRAY_SIZE!(its_schema) as isize);
    }
    if wcsnicmp(
        core::ptr::addr_of!(msits_schema) as *const u16,
        url,
        (ARRAY_SIZE!(msits_schema)) as _,
    ) == 0
    {
        return url.offset(ARRAY_SIZE!(msits_schema) as isize);
    }
    if wcsnicmp(
        core::ptr::addr_of!(mk_schema) as *const u16,
        url,
        (ARRAY_SIZE!(mk_schema)) as _,
    ) == 0
    {
        return url.offset(ARRAY_SIZE!(mk_schema) as isize);
    }

    return url;
}
#[no_mangle]
pub unsafe extern "C" fn SetChmPath(mut file: *mut ChmPath, mut base_file: LPCWSTR, mut path: LPCWSTR) {
    let mut ptr: LPCWSTR;
    static separatorW: [WCHAR; 3] = [0x003Au16, 0x003A, 0x0000];

    path = skip_schema(path);

    ptr = wcsstr(path, separatorW.as_ptr()) as LPCWSTR;
    if !ptr.is_null() {
        let mut chm_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut rel_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut base_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut p: LPWSTR;

        lstrcpyW(core::ptr::addr_of_mut!(base_path) as *mut WCHAR, base_file);
        p = wcsrchr(core::ptr::addr_of_mut!(base_path) as *mut WCHAR, '\\' as WCHAR) as LPWSTR;
        if !p.is_null() {
            *p = 0 as WCHAR;
        }

        memcpy(
            core::ptr::addr_of_mut!(rel_path) as *mut WCHAR as *mut core::ffi::c_void,
            path as *const core::ffi::c_void,
            (ptr.offset_from(path) as usize) * core::mem::size_of::<WCHAR>(),
        );
        rel_path[ptr.offset_from(path) as usize] = 0 as WCHAR;

        PathCombineW(
            core::ptr::addr_of_mut!(chm_file) as *mut WCHAR,
            core::ptr::addr_of_mut!(base_path) as *mut WCHAR as LPCWSTR,
            core::ptr::addr_of_mut!(rel_path) as *mut WCHAR as LPCWSTR,
        );

        (*file).chm_file = wcsdup(core::ptr::addr_of_mut!(chm_file) as *mut WCHAR) as LPWSTR;
        ptr = ptr.offset(2 as isize);
    } else {
        (*file).chm_file = wcsdup(base_file) as LPWSTR;
        ptr = path;
    }

    (*file).chm_index = wcsdup(ptr) as LPWSTR;

    TRACE!(
        "ChmFile = {%s %s}\n",
        debugstr_w((*file).chm_file as *const WCHAR),
        debugstr_w((*file).chm_index as *const WCHAR)
    );
}
#[no_mangle]
pub unsafe extern "C" fn GetChmStream(info: *mut CHMInfo, parent_chm: LPCWSTR, chm_file: *mut ChmPath) -> *mut IStream {
    let mut storage: *mut IStorage = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!(
        "%s (%s :: %s)\n",
        debugstr_w(parent_chm as *const WCHAR),
        debugstr_w((*chm_file).chm_file as *const WCHAR),
        debugstr_w((*chm_file).chm_index as *const WCHAR)
    );

    if !parent_chm.is_null() || !(*chm_file).chm_file.is_null() {
        hres = IITStorage_StgOpenStorage(
            (*info).pITStorage,
            if !(*chm_file).chm_file.is_null() {
                (*chm_file).chm_file
            } else {
                parent_chm
            },
            core::ptr::null_mut(),
            (STGM_READ | STGM_SHARE_DENY_WRITE) as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            core::ptr::addr_of_mut!(storage),
        );
        if hres < 0 {
            WARN!("Could not open storage: %08lx\n", hres);
            return core::ptr::null_mut();
        }
    } else {
        storage = (*info).pStorage;
        IStorage_AddRef((*info).pStorage);
    }

    hres = IStorage_OpenStream(
        storage,
        (*chm_file).chm_index as LPCOLESTR,
        core::ptr::null_mut(),
        STGM_READ as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(stream),
    );
    IStorage_Release(storage);
    if hres < 0 {
        WARN!("Could not open stream: %08lx\n", hres);
    }

    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn GetDocumentTitle(info: *mut CHMInfo, document: LPCWSTR) -> *mut WCHAR {
    let mut node: strbuf_t = core::mem::zeroed();
    let mut node_name: strbuf_t = core::mem::zeroed();
    let mut content: strbuf_t = core::mem::zeroed();
    let mut document_title: *mut WCHAR = core::ptr::null_mut();
    let mut str: *mut IStream = core::ptr::null_mut();
    let mut storage: *mut IStorage;
    let mut stream: stream_t = core::mem::zeroed();
    let mut hres: HRESULT;

    storage = (*info).pStorage;
    if storage.is_null() {
        WARN!("Could not open storage to obtain the title for a document.\n");
        return core::ptr::null_mut();
    }
    IStorage_AddRef(storage);

    hres = IStorage_OpenStream(
        storage,
        document,
        core::ptr::null_mut(),
        STGM_READ,
        0,
        core::ptr::addr_of_mut!(str),
    );
    IStorage_Release(storage);
    if hres < 0 {
        WARN!("Could not open stream: %08lx\n", hres);
    }

    stream_init(core::ptr::addr_of_mut!(stream), str);
    strbuf_init(core::ptr::addr_of_mut!(node));
    strbuf_init(core::ptr::addr_of_mut!(content));
    strbuf_init(core::ptr::addr_of_mut!(node_name));

    while next_node(core::ptr::addr_of_mut!(stream), core::ptr::addr_of_mut!(node)) != 0 {
        get_node_name(core::ptr::addr_of_mut!(node), core::ptr::addr_of_mut!(node_name));

        if stricmp(
            node_name.buf,
            b"title\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            if next_content(core::ptr::addr_of_mut!(stream), core::ptr::addr_of_mut!(content)) != 0
                && content.len > 1
            {
                document_title = strdupnAtoW(
                    content.buf.offset(1 as isize) as *mut ::core::ffi::c_char
                        as LPCSTR,
                    (content.len - 1) as LONG,
                ) as *mut WCHAR;
                break;
            }
        }

        strbuf_zero(core::ptr::addr_of_mut!(node));
    }

    strbuf_free(core::ptr::addr_of_mut!(node));
    strbuf_free(core::ptr::addr_of_mut!(content));
    strbuf_free(core::ptr::addr_of_mut!(node_name));
    IStream_Release(str);

    return document_title;
}
#[no_mangle]
pub unsafe extern "C" fn OpenCHM(szFile: LPCWSTR) -> *mut CHMInfo {
    let mut hres: HRESULT = 0;
    let mut ret: *mut CHMInfo = core::ptr::null_mut();

    static wszSTRINGS: [WCHAR; 9] = [0x0023u16, 0x0053, 0x0054, 0x0052, 0x0049, 0x004E, 0x0047, 0x0053, 0x0000];

    ret = calloc(1, core::mem::size_of::<CHMInfo>()) as *mut CHMInfo;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    (*ret).codePage = CP_ACP as UINT;

    (*ret).szFile = wcsdup(szFile as *const wchar_t) as *mut WCHAR;
    if (*ret).szFile.is_null() {
        free(ret as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    hres = CoCreateInstance(
        &raw const CLSID_ITStorage,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        &raw const IID_IITStorage,
        &raw mut (*ret).pITStorage as *mut LPVOID,
    );
    if hres < 0 as HRESULT {
        WARN!("Could not create ITStorage: %08lx\n", hres);
        return CloseCHM(ret);
    }

    hres = IITStorage_StgOpenStorage(
        (*ret).pITStorage,
        szFile as *const WCHAR,
        core::ptr::null_mut(),
        (STGM_READ | STGM_SHARE_DENY_WRITE) as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        &raw mut (*ret).pStorage,
    );
    if hres < 0 as HRESULT {
        WARN!("Could not open storage: %08lx\n", hres);
        return CloseCHM(ret);
    }

    hres = IStorage_OpenStream(
        (*ret).pStorage,
        &raw const wszSTRINGS as LPCOLESTR,
        core::ptr::null_mut(),
        STGM_READ as DWORD,
        0 as DWORD,
        &raw mut (*ret).strings_stream,
    );
    if hres < 0 as HRESULT {
        WARN!("Could not open #STRINGS stream: %08lx\n", hres);
        /* It's not critical, so we pass */
    }

    if ReadChmSystem(ret) == 0 {
        WARN!("Could not read #SYSTEM\n");
        return CloseCHM(ret);
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn CloseCHM(chm: *mut CHMInfo) -> *mut CHMInfo {
    if !(*chm).pITStorage.is_null() {
        IITStorage_Release((*chm).pITStorage);
    }

    if !(*chm).pStorage.is_null() {
        IStorage_Release((*chm).pStorage);
    }

    if !(*chm).strings_stream.is_null() {
        IStream_Release((*chm).strings_stream);
    }

    if (*chm).strings_size != 0 {
        let mut i: DWORD = 0;

        while i < (*chm).strings_size {
            free(*(*chm).strings.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
    }

    free((*chm).strings as *mut ::core::ffi::c_void);
    free((*chm).defWindow as *mut ::core::ffi::c_void);
    free((*chm).defTitle as *mut ::core::ffi::c_void);
    free((*chm).defTopic as *mut ::core::ffi::c_void);
    free((*chm).defToc as *mut ::core::ffi::c_void);
    free((*chm).szFile as *mut ::core::ffi::c_void);
    free((*chm).compiledFile as *mut ::core::ffi::c_void);
    free(chm as *mut ::core::ffi::c_void);

    return ::core::ptr::null_mut::<CHMInfo>();
}
