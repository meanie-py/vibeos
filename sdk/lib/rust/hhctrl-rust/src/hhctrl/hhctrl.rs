use crate::hhctrl::help::CreateHelpViewer;
use crate::hhctrl::chm::FindContextAlias;
use crate::hhctrl::chm::MergeChmProperties;
use crate::hhctrl::help::NavigateToChm;
use crate::hhctrl::help::NavigateToUrl;
use crate::hhctrl::help::ReleaseHelpViewer;
use crate::hhctrl::help::UpdateHelpWindow;
use crate::hhctrl::help::find_window;
use crate::hhctrl::chm::skip_schema;
use crate::hhctrl::help::wintype_stringsA_free;
use crate::hhctrl::help::wintype_stringsW_free;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut hhctrl_hinstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut hh_process: BOOL = (FALSE as i32);


#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstance: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            hhctrl_hinstance = hInstance;
            DisableThreadLibraryCalls(hInstance as HMODULE);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn command_to_string(mut command: UINT) -> *const ::core::ffi::c_char {
    match command {
        HH_DISPLAY_TOPIC => return b"HH_DISPLAY_TOPIC\0" as *const u8 as *const ::core::ffi::c_char,
        HH_DISPLAY_TOC => return b"HH_DISPLAY_TOC\0" as *const u8 as *const ::core::ffi::c_char,
        HH_DISPLAY_INDEX => return b"HH_DISPLAY_INDEX\0" as *const u8 as *const ::core::ffi::c_char,
        HH_DISPLAY_SEARCH => return b"HH_DISPLAY_SEARCH\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SET_WIN_TYPE => return b"HH_SET_WIN_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_GET_WIN_TYPE => return b"HH_GET_WIN_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_GET_WIN_HANDLE => return b"HH_GET_WIN_HANDLE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_ENUM_INFO_TYPE => return b"HH_ENUM_INFO_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SET_INFO_TYPE => return b"HH_SET_INFO_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SYNC => return b"HH_SYNC\0" as *const u8 as *const ::core::ffi::c_char,
        HH_RESERVED1 => return b"HH_RESERVED1\0" as *const u8 as *const ::core::ffi::c_char,
        HH_RESERVED2 => return b"HH_RESERVED2\0" as *const u8 as *const ::core::ffi::c_char,
        HH_RESERVED3 => return b"HH_RESERVED3\0" as *const u8 as *const ::core::ffi::c_char,
        HH_KEYWORD_LOOKUP => return b"HH_KEYWORD_LOOKUP\0" as *const u8 as *const ::core::ffi::c_char,
        HH_DISPLAY_TEXT_POPUP => return b"HH_DISPLAY_TEXT_POPUP\0" as *const u8 as *const ::core::ffi::c_char,
        HH_HELP_CONTEXT => return b"HH_HELP_CONTEXT\0" as *const u8 as *const ::core::ffi::c_char,
        HH_TP_HELP_CONTEXTMENU => return b"HH_TP_HELP_CONTEXTMENU\0" as *const u8 as *const ::core::ffi::c_char,
        HH_TP_HELP_WM_HELP => return b"HH_TP_HELP_WM_HELP\0" as *const u8 as *const ::core::ffi::c_char,
        HH_CLOSE_ALL => return b"HH_CLOSE_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        HH_ALINK_LOOKUP => return b"HH_ALINK_LOOKUP\0" as *const u8 as *const ::core::ffi::c_char,
        HH_GET_LAST_ERROR => return b"HH_GET_LAST_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        HH_ENUM_CATEGORY => return b"HH_ENUM_CATEGORY\0" as *const u8 as *const ::core::ffi::c_char,
        HH_ENUM_CATEGORY_IT => return b"HH_ENUM_CATEGORY_IT\0" as *const u8 as *const ::core::ffi::c_char,
        HH_RESET_IT_FILTER => return b"HH_RESET_IT_FILTER\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SET_INCLUSIVE_FILTER => return b"HH_SET_INCLUSIVE_FILTER\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SET_EXCLUSIVE_FILTER => return b"HH_SET_EXCLUSIVE_FILTER\0" as *const u8 as *const ::core::ffi::c_char,
        HH_INITIALIZE => return b"HH_INITIALIZE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_UNINITIALIZE => return b"HH_UNINITIALIZE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SAFE_DISPLAY_TOPIC => return b"HH_SAFE_DISPLAY_TOPIC\0" as *const u8 as *const ::core::ffi::c_char,
        HH_PRETRANSLATEMESSAGE => return b"HH_PRETRANSLATEMESSAGE\0" as *const u8 as *const ::core::ffi::c_char,
        HH_SET_GLOBAL_PROPERTY => return b"HH_SET_GLOBAL_PROPERTY\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"???\0" as *const u8 as *const ::core::ffi::c_char,
    }
}

unsafe extern "C" fn resolve_filename(
    mut env_filename: *const WCHAR,
    mut fullname: *mut WCHAR,
    mut buflen: DWORD,
    mut index: *mut *mut WCHAR,
    mut window: *mut *mut WCHAR,
) -> BOOL {
    static helpW: [WCHAR; 7] = [0x005Cu16, 0x0068, 0x0065, 0x006C, 0x0070, 0x005C, 0x0000];
    static delimW: [WCHAR; 3] = [0x003Au16, 0x003A, 0x0000];
    static delim2W: [WCHAR; 2] = [0x003Eu16, 0x0000];

    let mut env_len: DWORD = 0;
    let mut filename: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut extra: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    env_filename = skip_schema(env_filename as LPCWSTR) as *const WCHAR;

    /* the format is "helpFile[::/index][>window]" */
    if !index.is_null() {
        *index = core::ptr::null_mut::<WCHAR>();
    }
    if !window.is_null() {
        *window = core::ptr::null_mut::<WCHAR>();
    }

    env_len = ExpandEnvironmentStringsW(
        env_filename as LPCWSTR,
        core::ptr::null_mut::<WCHAR>(),
        0,
    );
    if env_len == 0 {
        return 0;
    }

    filename = malloc(
        (env_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if filename.is_null() {
        return 0;
    }

    ExpandEnvironmentStringsW(env_filename as LPCWSTR, filename as LPWSTR, env_len);

    extra = wcsstr(
        filename as *const WCHAR,
        core::ptr::addr_of!(delim2W) as *const WCHAR,
    ) as *mut WCHAR;
    if !extra.is_null() {
        *extra = 0;
        if !window.is_null() {
            *window = wcsdup(
                extra.offset(1 as isize) as *const WCHAR,
            ) as *mut WCHAR;
        }
    }

    extra = wcsstr(
        filename as *const WCHAR,
        core::ptr::addr_of!(delimW) as *const WCHAR,
    ) as *mut WCHAR;
    if !extra.is_null() {
        *extra = 0;
        if !index.is_null() {
            *index = wcsdup(
                extra.offset(2 as isize) as *const WCHAR,
            ) as *mut WCHAR;
        }
    }

    GetFullPathNameW(
        filename as LPCWSTR,
        buflen,
        fullname as LPWSTR,
        core::ptr::null_mut::<LPWSTR>(),
    );
    if GetFileAttributesW(fullname as LPCWSTR) == INVALID_FILE_ATTRIBUTES {
        GetWindowsDirectoryW(fullname as LPWSTR, buflen as UINT);
        lstrcatW(fullname as LPWSTR, core::ptr::addr_of!(helpW) as LPCWSTR);
        lstrcatW(fullname as LPWSTR, filename as LPCWSTR);
    }

    free(filename as *mut core::ffi::c_void);

    if GetFileAttributesW(fullname as LPCWSTR) == INVALID_FILE_ATTRIBUTES {
        if !window.is_null() {
            free(*window as *mut core::ffi::c_void);
        }
        if !index.is_null() {
            free(*index as *mut core::ffi::c_void);
        }
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn HtmlHelpW(
    caller: HWND,
    filename: LPCWSTR,
    command: UINT,
    data: DWORD_PTR,
) -> HWND {
    let mut fullname: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    match command {
        HH_DISPLAY_TOPIC | HH_DISPLAY_TOC | HH_DISPLAY_INDEX | HH_DISPLAY_SEARCH => {
            let mut res: BOOL = 0;
            let mut nmhdr: NMHDR = core::mem::zeroed();
            let mut info: *mut HHInfo = core::ptr::null_mut();
            let mut window: *mut WCHAR = core::ptr::null_mut();
            let mut index: *const WCHAR = core::ptr::null();
            let mut default_index: *mut WCHAR = core::ptr::null_mut();
            let mut tab_index: ::core::ffi::c_int = (TAB_CONTENTS as i32);

            if filename.is_null() {
                return core::ptr::null_mut();
            }

            if resolve_filename(
                filename,
                addr_of_mut!(fullname) as *mut WCHAR,
                MAX_PATH,
                addr_of_mut!(default_index),
                addr_of_mut!(window),
            ) == 0
            {
                WARN!("can't find %s\n", debugstr_w(filename));
                return core::ptr::null_mut();
            }
            index = default_index;

            if !window.is_null() {
                info = find_window(window);
            }

            info = CreateHelpViewer(info, addr_of_mut!(fullname) as *mut WCHAR as LPCWSTR, caller);
            if info.is_null() {
                free(default_index as *mut ::core::ffi::c_void);
                free(window as *mut ::core::ffi::c_void);
                return core::ptr::null_mut();
            }

            if index.is_null() {
                index = (*info).WinType.pszFile as *const WCHAR;
            }
            if (*info).WinType.pszType.is_null() {
                (*info).stringsW.pszType = window;
                (*info).WinType.pszType = (*info).stringsW.pszType as LPCWSTR;
            } else {
                free(window as *mut ::core::ffi::c_void);
            }

            /* called to load a specified topic */
            match command {
                HH_DISPLAY_TOPIC | HH_DISPLAY_TOC => {
                    if data != 0 {
                        static delimW: [u16; 3] = [0x003Au16, 0x003A, 0x0000];
                        let i: *const WCHAR = data as *const WCHAR;

                        index = wcsstr(i as *const wchar_t, addr_of!(delimW) as *const wchar_t) as *const WCHAR;
                        if !index.is_null() {
                            if memcmp(
                                (*(*info).pCHMInfo).szFile as *const ::core::ffi::c_void,
                                i as *const ::core::ffi::c_void,
                                index.offset_from(i) as usize,
                            ) != 0
                            {
                                FIXME!("Opening a CHM file in the context of another is not supported.\n");
                            }
                            index = index.offset(lstrlenW(addr_of!(delimW) as LPCWSTR) as isize);
                        } else {
                            index = i;
                        }
                    }
                }
                _ => {}
            }

            res = NavigateToChm(info, (*(*info).pCHMInfo).szFile as LPCWSTR, index as LPCWSTR);
            free(default_index as *mut ::core::ffi::c_void);

            if res == 0 {
                ReleaseHelpViewer(info);
                return core::ptr::null_mut();
            }

            match command {
                HH_DISPLAY_TOPIC | HH_DISPLAY_TOC => {
                    tab_index = (TAB_CONTENTS as i32);
                }
                HH_DISPLAY_INDEX => {
                    tab_index = (TAB_INDEX as i32);
                    if data != 0 {
                        FIXME!("Should select keyword '%s'.\n", debugstr_w(data as *mut WCHAR));
                    }
                }
                HH_DISPLAY_SEARCH => {
                    tab_index = (TAB_SEARCH as i32);
                    if data != 0 {
                        FIXME!("Should display search specified by HH_FTS_QUERY structure.\n");
                    }
                }
                _ => {}
            }

            /* open the requested tab */
            memset(addr_of_mut!(nmhdr) as *mut ::core::ffi::c_void, 0, core::mem::size_of::<NMHDR>() as size_t);
            nmhdr.code = (TCN_SELCHANGE) as u32;
            SendMessageW(
                (*info).hwndTabCtrl,
                TCM_SETCURSEL,
                (*info).tabs[tab_index as usize].id as WPARAM,
                0,
            );
            SendMessageW(
                (*info).WinType.hwndNavigation,
                WM_NOTIFY,
                0,
                addr_of_mut!(nmhdr) as LPARAM,
            );

            return (*info).WinType.hwndHelp;
        }
        HH_HELP_CONTEXT => {
            let mut window_0: *mut WCHAR = core::ptr::null_mut();
            let mut info_0: *mut HHInfo = core::ptr::null_mut();
            let mut url: LPWSTR = core::ptr::null_mut();

            if filename.is_null() {
                return core::ptr::null_mut();
            }

            if resolve_filename(
                filename,
                addr_of_mut!(fullname) as *mut WCHAR,
                MAX_PATH,
                core::ptr::null_mut::<*mut WCHAR>(),
                addr_of_mut!(window_0),
            ) == 0
            {
                WARN!("can't find %s\n", debugstr_w(filename));
                return core::ptr::null_mut();
            }

            if !window_0.is_null() {
                info_0 = find_window(window_0);
            }

            info_0 = CreateHelpViewer(info_0, addr_of_mut!(fullname) as *mut WCHAR as LPCWSTR, caller);
            if info_0.is_null() {
                free(window_0 as *mut ::core::ffi::c_void);
                return core::ptr::null_mut();
            }

            if (*info_0).WinType.pszType.is_null() {
                (*info_0).stringsW.pszType = window_0;
                (*info_0).WinType.pszType = (*info_0).stringsW.pszType as LPCWSTR;
            } else {
                free(window_0 as *mut ::core::ffi::c_void);
            }

            url = FindContextAlias((*info_0).pCHMInfo, data as DWORD);
            if url.is_null() {
                if data == 0 {
                    /* there may legitimately be no context alias for id 0 */
                    return (*info_0).WinType.hwndHelp;
                }
                ReleaseHelpViewer(info_0);
                return core::ptr::null_mut();
            }

            NavigateToUrl(info_0, url as LPCWSTR);
            free(url as *mut ::core::ffi::c_void);
            return (*info_0).WinType.hwndHelp;
        }
        HH_PRETRANSLATEMESSAGE => {
            static mut warned: BOOL = (FALSE as i32);

            if warned == 0 {
                warned = (TRUE as i32);
            }
            return core::ptr::null_mut();
        }
        HH_CLOSE_ALL => {
            let mut info_1: *mut HHInfo = core::ptr::null_mut();
            let mut next: *mut HHInfo = core::ptr::null_mut();

            info_1 = (window_list.next as *mut ::core::ffi::c_char)
                .offset(-(core::mem::offset_of!(HHInfo, entry) as isize)) as *mut HHInfo;
            next = ((*info_1).entry.next as *mut ::core::ffi::c_char)
                .offset(-(core::mem::offset_of!(HHInfo, entry) as isize)) as *mut HHInfo;
            while addr_of_mut!((*info_1).entry) != addr_of_mut!(window_list) {
                ReleaseHelpViewer(info_1);
                info_1 = next;
                next = ((*info_1).entry.next as *mut ::core::ffi::c_char)
                    .offset(-(core::mem::offset_of!(HHInfo, entry) as isize)) as *mut HHInfo;
            }
            return core::ptr::null_mut();
        }
        HH_SET_WIN_TYPE => {
            let mut wintype: *mut HH_WINTYPEW = data as *mut HH_WINTYPEW;
            let mut window: *mut WCHAR = core::ptr::null_mut();
            let mut info: *mut HHInfo = core::ptr::null_mut();

            if filename.is_null() && !(*wintype).pszType.is_null() {
                window = wcsdup((*wintype).pszType as *const wchar_t) as *mut WCHAR;
            } else if filename.is_null()
                || resolve_filename(
                    filename,
                    addr_of_mut!(fullname) as *mut WCHAR,
                    MAX_PATH,
                    core::ptr::null_mut::<*mut WCHAR>(),
                    addr_of_mut!(window),
                ) == 0
                || window.is_null()
            {
                WARN!("can't find window name: %s\n", debugstr_w(filename));
                return core::ptr::null_mut();
            }
            info = find_window(window);
            if info.is_null() {
                info = calloc(1 as size_t, core::mem::size_of::<HHInfo>() as size_t) as *mut HHInfo;
                (*info).stringsW.pszType = window;
                (*info).WinType.pszType = (*info).stringsW.pszType as LPCWSTR;
                list_add_tail(addr_of_mut!(window_list), addr_of_mut!((*info).entry));
            } else {
                free(window as *mut ::core::ffi::c_void);
            }

            MergeChmProperties(wintype, info, (TRUE) as BOOL);
            UpdateHelpWindow(info);
            return core::ptr::null_mut();
        }
        HH_GET_WIN_TYPE => {
            let mut wintype: *mut HH_WINTYPEW = data as *mut HH_WINTYPEW;
            let mut window: *mut WCHAR = core::ptr::null_mut();
            let mut info: *mut HHInfo = core::ptr::null_mut();

            if filename.is_null()
                || resolve_filename(
                    filename,
                    addr_of_mut!(fullname) as *mut WCHAR,
                    MAX_PATH,
                    core::ptr::null_mut::<*mut WCHAR>(),
                    addr_of_mut!(window),
                ) == 0
                || window.is_null()
            {
                WARN!("can't find window name: %s\n", debugstr_w(filename));
                return core::ptr::null_mut();
            }
            info = find_window(window);
            if info.is_null() {
                WARN!("Could not find window named %s.\n", debugstr_w(window));
                free(window as *mut ::core::ffi::c_void);
                return (!(0 as isize)) as HWND;
            }

            *wintype = (*info).WinType;
            free(window as *mut ::core::ffi::c_void);
            return core::ptr::null_mut();
        }
        _ => {
            FIXME!("HH case %s not handled.\n", command_to_string(command));
        }
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn wintypeAtoW(data: *const HH_WINTYPEA, wdata: *mut HH_WINTYPEW, stringsW: *mut wintype_stringsW) {
    memcpy(wdata as *mut ::core::ffi::c_void, data as *const ::core::ffi::c_void, ::core::mem::size_of::<HH_WINTYPEA>() as usize);
    /* convert all of the ANSI strings to Unicode */
    (*stringsW).pszType = strdupAtoW((*data).pszType) as *mut WCHAR;
    (*wdata).pszType = (*stringsW).pszType as LPCWSTR;
    (*stringsW).pszCaption = strdupAtoW((*data).pszCaption) as *mut WCHAR;
    (*wdata).pszCaption = (*stringsW).pszCaption as LPCWSTR;
    (*stringsW).pszToc = strdupAtoW((*data).pszToc) as *mut WCHAR;
    (*wdata).pszToc = (*stringsW).pszToc as LPCWSTR;
    (*stringsW).pszIndex = strdupAtoW((*data).pszIndex) as *mut WCHAR;
    (*wdata).pszIndex = (*stringsW).pszIndex as LPCWSTR;
    (*stringsW).pszFile = strdupAtoW((*data).pszFile) as *mut WCHAR;
    (*wdata).pszFile = (*stringsW).pszFile as LPCWSTR;
    (*stringsW).pszHome = strdupAtoW((*data).pszHome) as *mut WCHAR;
    (*wdata).pszHome = (*stringsW).pszHome as LPCWSTR;
    (*stringsW).pszJump1 = strdupAtoW((*data).pszJump1) as *mut WCHAR;
    (*wdata).pszJump1 = (*stringsW).pszJump1 as LPCWSTR;
    (*stringsW).pszJump2 = strdupAtoW((*data).pszJump2) as *mut WCHAR;
    (*wdata).pszJump2 = (*stringsW).pszJump2 as LPCWSTR;
    (*stringsW).pszUrlJump1 = strdupAtoW((*data).pszUrlJump1) as *mut WCHAR;
    (*wdata).pszUrlJump1 = (*stringsW).pszUrlJump1 as LPCWSTR;
    (*stringsW).pszUrlJump2 = strdupAtoW((*data).pszUrlJump2) as *mut WCHAR;
    (*wdata).pszUrlJump2 = (*stringsW).pszUrlJump2 as LPCWSTR;
    (*stringsW).pszCustomTabs = strdupAtoW((*data).pszCustomTabs) as *mut WCHAR;
    (*wdata).pszCustomTabs = (*stringsW).pszCustomTabs as LPCWSTR;
}

unsafe extern "C" fn wintypeWtoA(
    wdata: *const HH_WINTYPEW,
    data: *mut HH_WINTYPEA,
    stringsA: *mut wintype_stringsA,
) {
    memcpy(
        data as *mut ::core::ffi::c_void,
        wdata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<HH_WINTYPEW>(),
    );
    /* convert all of the Unicode strings to ANSI */
    (*stringsA).pszType = strdupWtoA((*wdata).pszType) as *mut ::core::ffi::c_char;
    (*data).pszType = (*stringsA).pszType as LPCSTR;
    (*stringsA).pszCaption = strdupWtoA((*wdata).pszCaption) as *mut ::core::ffi::c_char;
    (*data).pszCaption = (*stringsA).pszCaption as LPCSTR;
    (*stringsA).pszToc = strdupWtoA((*wdata).pszToc) as *mut ::core::ffi::c_char;
    (*data).pszToc = (*stringsA).pszToc as LPCSTR;
    (*stringsA).pszFile = strdupWtoA((*wdata).pszIndex) as *mut ::core::ffi::c_char;
    (*data).pszIndex = (*stringsA).pszFile as LPCSTR;
    (*stringsA).pszFile = strdupWtoA((*wdata).pszFile) as *mut ::core::ffi::c_char;
    (*data).pszFile = (*stringsA).pszFile as LPCSTR;
    (*stringsA).pszHome = strdupWtoA((*wdata).pszHome) as *mut ::core::ffi::c_char;
    (*data).pszHome = (*stringsA).pszHome as LPCSTR;
    (*stringsA).pszJump1 = strdupWtoA((*wdata).pszJump1) as *mut ::core::ffi::c_char;
    (*data).pszJump1 = (*stringsA).pszJump1 as LPCSTR;
    (*stringsA).pszJump2 = strdupWtoA((*wdata).pszJump2) as *mut ::core::ffi::c_char;
    (*data).pszJump2 = (*stringsA).pszJump2 as LPCSTR;
    (*stringsA).pszUrlJump1 = strdupWtoA((*wdata).pszUrlJump1) as *mut ::core::ffi::c_char;
    (*data).pszUrlJump1 = (*stringsA).pszUrlJump1 as LPCSTR;
    (*stringsA).pszUrlJump2 = strdupWtoA((*wdata).pszUrlJump2) as *mut ::core::ffi::c_char;
    (*data).pszUrlJump2 = (*stringsA).pszUrlJump2 as LPCSTR;
    (*stringsA).pszCustomTabs = strdupWtoA((*wdata).pszCustomTabs) as *mut ::core::ffi::c_char;
    (*data).pszCustomTabs = (*stringsA).pszCustomTabs as LPCSTR;
}

#[no_mangle]
pub unsafe extern "system" fn HtmlHelpA(
    caller: HWND,
    filename: LPCSTR,
    command: UINT,
    data: DWORD_PTR,
) -> HWND {
    let wfile: *mut WCHAR = strdupAtoW(filename) as *mut WCHAR;
    let mut result: HWND = core::ptr::null_mut();

    'done: {
        if data != 0 {
            'sw: {
                match command {
                    HH_ALINK_LOOKUP
                    | HH_DISPLAY_SEARCH
                    | HH_DISPLAY_TEXT_POPUP
                    | HH_GET_LAST_ERROR
                    | HH_KEYWORD_LOOKUP
                    | HH_SYNC => {
                        FIXME!("structures not handled yet\n");
                        break 'sw;
                    }

                    HH_SET_WIN_TYPE => {
                        let mut stringsW: wintype_stringsW = core::mem::zeroed();
                        let mut wdata: HH_WINTYPEW = core::mem::zeroed();

                        wintypeAtoW(
                            data as *mut HH_WINTYPEA,
                            core::ptr::addr_of_mut!(wdata),
                            core::ptr::addr_of_mut!(stringsW),
                        );
                        result = HtmlHelpW(
                            caller,
                            wfile as LPCWSTR,
                            command,
                            core::ptr::addr_of_mut!(wdata) as DWORD_PTR,
                        );
                        wintype_stringsW_free(core::ptr::addr_of_mut!(stringsW));
                        break 'done;
                    }
                    HH_GET_WIN_TYPE => {
                        let mut wdata: HH_WINTYPEW = core::mem::zeroed();
                        let mut info: *mut HHInfo = core::ptr::null_mut();

                        result = HtmlHelpW(
                            caller,
                            wfile as LPCWSTR,
                            command,
                            core::ptr::addr_of_mut!(wdata) as DWORD_PTR,
                        );
                        if wdata.pszType.is_null() {
                            break 'sw;
                        }
                        info = find_window(wdata.pszType as *const WCHAR);
                        if info.is_null() {
                            break 'sw;
                        }
                        wintype_stringsA_free(core::ptr::addr_of_mut!((*info).stringsA));
                        wintypeWtoA(
                            core::ptr::addr_of_mut!(wdata),
                            data as *mut HH_WINTYPEA,
                            core::ptr::addr_of_mut!((*info).stringsA),
                        );
                        break 'done;
                    }

                    HH_DISPLAY_INDEX
                    | HH_DISPLAY_TOPIC
                    | HH_DISPLAY_TOC
                    | HH_GET_WIN_HANDLE
                    | HH_SAFE_DISPLAY_TOPIC => {
                        let wdata: *mut WCHAR =
                            strdupAtoW(data as LPCSTR) as *mut WCHAR;
                        result = HtmlHelpW(
                            caller,
                            wfile as LPCWSTR,
                            command,
                            wdata as DWORD_PTR,
                        );
                        free(wdata as *mut core::ffi::c_void);
                        break 'done;
                    }

                    HH_CLOSE_ALL
                    | HH_HELP_CONTEXT
                    | HH_INITIALIZE
                    | HH_PRETRANSLATEMESSAGE
                    | HH_TP_HELP_CONTEXTMENU
                    | HH_TP_HELP_WM_HELP
                    | HH_UNINITIALIZE => {
                        // either scalar or pointer to scalar - do nothing
                        break 'sw;
                    }

                    _ => {
                        FIXME!(
                            "Unknown command: %s (%d)\n",
                            command_to_string(command),
                            command
                        );
                        break 'sw;
                    }
                }
            }
        }

        result = HtmlHelpW(caller, wfile as LPCWSTR, command, data);
    }

    free(wfile as *mut core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "system" fn doWinMain(mut hInstance: HINSTANCE, mut szCmdLine: LPSTR) -> ::core::ffi::c_int {
    let mut msg: MSG = core::mem::zeroed();
    let mut len: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut mapid: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut filename: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut endq: *mut ::core::ffi::c_char = core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hwnd: HWND = core::ptr::null_mut();

    hh_process = (TRUE as i32);

    while *szCmdLine as ::core::ffi::c_int == '-' as ::core::ffi::c_int {
        let mut space: LPSTR = core::ptr::null_mut::<CHAR>();
        let mut ptr: LPSTR = core::ptr::null_mut::<CHAR>();

        ptr = szCmdLine.offset(1 as isize);
        space = strchr(ptr as *const ::core::ffi::c_char, ' ' as ::core::ffi::c_int) as LPSTR;
        if strncmp(
            ptr as *const ::core::ffi::c_char,
            b"mapid\0".as_ptr() as *const ::core::ffi::c_char,
            space.offset_from(ptr) as ::core::ffi::c_longlong as usize,
        ) == 0
        {
            let mut idtxt: [::core::ffi::c_char; 10 as usize] =
                [0 as ::core::ffi::c_char; 10 as usize];

            ptr = ptr.offset(
                (strlen(b"mapid\0".as_ptr() as *const ::core::ffi::c_char) as usize)
                    .wrapping_add(1 as usize) as isize,
            );
            space = strchr(ptr as *const ::core::ffi::c_char, ' ' as ::core::ffi::c_int) as LPSTR;
            /* command line ends without number */
            if space.is_null() {
                return 0 as ::core::ffi::c_int;
            }
            memcpy(
                &raw mut idtxt as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                ptr as *const ::core::ffi::c_void,
                space.offset_from(ptr) as ::core::ffi::c_longlong as usize,
            );
            idtxt[space.offset_from(ptr) as ::core::ffi::c_longlong as usize] = '\0' as ::core::ffi::c_char;
            mapid = atoi(&raw mut idtxt as *mut ::core::ffi::c_char);
            szCmdLine = space.offset(1 as isize);
        } else {
            WINE_FIXME!("Unhandled HTML Help command line parameter! (%.*s)\n", space.offset_from(szCmdLine) as ::core::ffi::c_longlong as ::core::ffi::c_int, szCmdLine);
            return 0 as ::core::ffi::c_int;
        }
    }

    /* FIXME: Check szCmdLine for bad arguments */
    if *szCmdLine as ::core::ffi::c_int == '"' as ::core::ffi::c_int {
        szCmdLine = szCmdLine.offset(1);
        endq = strchr(szCmdLine, '"' as ::core::ffi::c_int) as *mut _; // C's strchr returns char *
    }

    if !endq.is_null() {
        len = endq.offset_from(szCmdLine) as ::core::ffi::c_longlong as ::core::ffi::c_int;
    } else {
        len = strlen(szCmdLine as *const ::core::ffi::c_char) as ::core::ffi::c_int;
    }

    /* no filename given */
    if len == 0 {
        return 0 as ::core::ffi::c_int;
    }

    buflen = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szCmdLine as LPCSTR,
        len,
        core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) + 1 as ::core::ffi::c_int;
    filename = malloc(
        (buflen as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szCmdLine as LPCSTR,
        len,
        filename as LPWSTR,
        buflen,
    );
    *filename.offset((buflen - 1 as ::core::ffi::c_int) as isize) =
        0 as WCHAR;

    /* Open a specific help topic */
    if mapid != -(1 as ::core::ffi::c_int) {
        hwnd = HtmlHelpW(
            GetDesktopWindow(),
            filename as LPCWSTR,
            HH_HELP_CONTEXT as UINT,
            mapid as DWORD_PTR,
        );
    } else {
        hwnd = HtmlHelpW(
            GetDesktopWindow(),
            filename as LPCWSTR,
            HH_DISPLAY_TOPIC as UINT,
            0 as DWORD_PTR,
        );
    }

    free(filename as *mut ::core::ffi::c_void);

    if hwnd.is_null() {
        ERR!("Failed to open HTML Help file '%s'.\n", szCmdLine);
        return 0 as ::core::ffi::c_int;
    }

    while GetMessageW(
        &raw mut msg,
        0 as usize as HWND,
        0 as UINT,
        0 as UINT,
    ) != 0
    {
        TranslateMessage(&raw mut msg);
        DispatchMessageW(&raw mut msg);
    }

    return 0 as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: REFCLSID,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    // FIXME("(%s %s %p)\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
    CLASS_E_CLASSNOTAVAILABLE
}
