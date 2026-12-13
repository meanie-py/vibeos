use crate::ieframe::dochost::DocHost_Init;
use crate::ieframe::navigate::HlinkFrame_Init;
use crate::ieframe::ie::InternetExplorer_WebBrowser_Init;
use crate::ieframe::dochost::create_doc_view_hwnd;
use crate::ieframe::shellbrowser::error_url_frag;
use crate::ieframe::dochost::process_dochost_tasks;
use crate::ieframe::ie::release_extern_ref;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_F8665A5CB107: [u16; 12] = [
    0x0069u16, 0x006E, 0x0065, 0x0074, 0x0063, 0x0070, 0x006C, 0x002E, 0x0063, 0x0070,
    0x006C, 0x0000,
];

use core::ffi::c_void;

extern "system" {
    fn UnregisterClassW(lpClassName: LPCWSTR, hInstance: HINSTANCE) -> BOOL;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const TOOLBARCLASSNAMEW: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"T\0o\0o\0l\0b\0a\0r\0W\0i\0n\0d\0o\0w\x003\x002\0\0\0",
    )
};

pub const REBARCLASSNAMEW: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"R\0e\0B\0a\0r\0W\0i\0n\0d\0o\0w\x003\x002\0\0\0",
    )
};

pub const WC_COMBOBOXEXW: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"C\0o\0m\0b\0o\0B\0o\0x\0E\0x\x003\x002\0\0\0",
    )
};

static mut szIEWinFrame: [WCHAR; 8] = [
    'I' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut wszWineInternetExplorer: [WCHAR; 23] = [
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut obj_cnt: LONG = 0;

static mut dde_inst: DWORD = 0;

static mut ddestr_iexplore: HSZ = ::core::ptr::null::<HSZ__>() as *mut HSZ__;

static mut ddestr_openurl: HSZ = ::core::ptr::null::<HSZ__>() as *mut HSZ__;

static mut ie_list: list = unsafe {
    list {
        next: &raw const ie_list as *mut list,
        prev: &raw const ie_list as *mut list,
    }
};

pub const IDI_APPICON: u32 = 1;

pub const WM_UPDATEADDRBAR: u32 = WM_APP + 1;
unsafe extern "C" fn ie_dialog_properties(hwnd: HWND) {
    ShellExecuteW(hwnd, core::ptr::null(), RUSTCONV_WSTR_F8665A5CB107.as_ptr(), core::ptr::null(), core::ptr::null(), 0);
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct InternetExplorerManager {
    pub IInternetExplorerManager_iface: IInternetExplorerManager,
    pub ref_: LONG,
}
pub type PInternetExplorerManager = *mut InternetExplorerManager;
#[no_mangle]
pub unsafe extern "C" fn update_ie_statustext(This: *mut InternetExplorer, text: LPCWSTR) -> HRESULT {
    if SendMessageW((*This).status_hwnd, SB_SETTEXTW, (MAKEWORD!(SB_SIMPLEID, 0)) as WPARAM, text as LPARAM) == 0 {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn adjust_ie_docobj_rect(frame: HWND, rc: *mut RECT) {
    let hwndRebar: HWND = GetDlgItem(frame, (IDC_BROWSE_REBAR as i32));
    let hwndStatus: HWND = GetDlgItem(frame, (IDC_BROWSE_STATUSBAR as i32));
    let barHeight: INT = SendMessageW(hwndRebar, RB_GETBARHEIGHT, 0, 0) as INT;

    InflateRect(rc, 0, -barHeight);

    if IsWindowVisible(hwndStatus) != 0 {
        let mut statusrc: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

        GetClientRect(hwndStatus, &mut statusrc);
        (*rc).bottom -= statusrc.bottom - statusrc.top;
    }
}

unsafe extern "C" fn get_tb_menu(menu: HMENU) -> HMENU {
    let menu_view: HMENU = GetSubMenu(menu, 1);

    return GetSubMenu(menu_view, 0);
}

unsafe extern "C" fn get_fav_menu(menu: HMENU) -> HMENU {
    return GetSubMenu(menu, 2);
}

unsafe extern "C" fn get_fav_url_from_id(mut menu: HMENU, mut id: UINT) -> LPWSTR {
    let mut item: MENUITEMINFOW = core::mem::zeroed();
    item.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
    item.fMask = MIIM_DATA;

    if GetMenuItemInfoW(menu, id, (FALSE) as BOOL, &raw mut item) == 0 {
        return core::ptr::null_mut();
    }

    return item.dwItemData as LPWSTR;
}

unsafe extern "C" fn free_fav_menu_data(menu: HMENU) {
    let mut url: LPWSTR;
    let mut i: i32;
    i = 0;
    loop {
        url = get_fav_url_from_id(menu, (ID_BROWSE_GOTOFAV_FIRST + (i as u32)) as UINT);
        if url.is_null() {
            break;
        }
        free(url as *mut core::ffi::c_void);
        i += 1;
    }
}

unsafe extern "C" fn get_menu_item_count(menu: HMENU) -> ::core::ffi::c_int {
    let mut item: MENUITEMINFOW = core::mem::zeroed();
    let mut count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int;

    item.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
    item.fMask = MIIM_DATA | MIIM_SUBMENU;

    i = 0;
    while GetMenuItemInfoW(menu, i as UINT, (TRUE) as BOOL, &raw mut item) != 0 {
        if !item.hSubMenu.is_null() {
            count += get_menu_item_count(item.hSubMenu);
        } else {
            count += 1;
        }
        i += 1;
    }

    return count;
}

unsafe extern "C" fn add_fav_to_menu(
    mut favmenu: HMENU,
    mut menu: HMENU,
    mut title: LPWSTR,
    mut url: LPCWSTR,
) {
    let mut item: MENUITEMINFOW = core::mem::zeroed();
    let mut favcount: ::core::ffi::c_int = get_menu_item_count(favmenu) - 2;
    let mut urlbuf: LPWSTR;

    if (favcount) as u32 > (ID_BROWSE_GOTOFAV_MAX - ID_BROWSE_GOTOFAV_FIRST) {
        return;
    }

    urlbuf = malloc(
        (wcslen(url) + 1) * core::mem::size_of::<WCHAR>(),
    ) as LPWSTR;

    if urlbuf.is_null() {
        return;
    }

    lstrcpyW(urlbuf, url);

    item.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
    item.fMask = (MIIM_FTYPE | MIIM_STRING | MIIM_DATA | MIIM_ID) as UINT;
    item.fType = MFT_STRING as UINT;
    item.dwTypeData = title;
    item.wID = (ID_BROWSE_GOTOFAV_FIRST + (favcount as u32)) as UINT;
    item.dwItemData = urlbuf as ULONG_PTR;
    InsertMenuItemW(
        menu,
        (1 as u32).wrapping_neg() as UINT,
        (TRUE) as BOOL,
        &mut item as *mut MENUITEMINFOW as LPCMENUITEMINFOW,
    );
}

unsafe extern "C" fn add_favs_to_menu(favmenu: HMENU, menu: HMENU, dir: LPCWSTR) {
    static mut search: [WCHAR; 2] = [0x002Au16, 0x0000];
    let mut path: [WCHAR; (MAX_PATH * 2) as _] = [0; (MAX_PATH * 2) as _];
    let mut filename: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut findhandle: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut finddata: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut urlobj: *mut IUniformResourceLocatorW = core::ptr::null_mut::<IUniformResourceLocatorW>();
    let mut urlfile: *mut IPersistFile = core::ptr::null_mut::<IPersistFile>();
    let mut res: HRESULT = 0;

    lstrcpyW(&raw mut path as LPWSTR, dir);
    PathAppendW(&raw mut path as LPWSTR, &raw const search as LPCWSTR);

    findhandle = FindFirstFileW(&raw mut path as *mut WCHAR as LPCWSTR, &raw mut finddata);

    if findhandle == INVALID_HANDLE_VALUE as HANDLE {
        return;
    }

    res = CoCreateInstance(
        &raw const CLSID_InternetShortcut,
        core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER as DWORD,
        &raw const IID_IUniformResourceLocatorW,
        &raw mut urlobj as *mut LPVOID,
    );

    if res >= 0 as HRESULT {
        res = IUnknown_QueryInterface(
            urlobj as *mut IUnknown,
            &raw const IID_IPersistFile,
            &raw mut urlfile as *mut LPVOID,
        );
    }

    if res >= 0 as HRESULT {
        filename = (&raw mut path as *mut WCHAR)
            .offset(lstrlenW(&raw mut path as *mut WCHAR as LPCWSTR) as isize)
            .offset(-(lstrlenW(&raw const search as LPCWSTR) as isize));

        loop {
            loop {
                lstrcpyW(filename as LPWSTR, finddata.cFileName.as_ptr());

                if finddata.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY as DWORD != 0 {
                    static mut ignore1: [WCHAR; 3] = [0x002Eu16, 0x002E, 0x0000];
                    static mut ignore2: [WCHAR; 2] = [0x002Eu16, 0x0000];
                    let mut item: MENUITEMINFOW = core::mem::zeroed();

                    if lstrcmpW(filename as LPCWSTR, &raw const ignore1 as LPCWSTR) == 0
                        || lstrcmpW(filename as LPCWSTR, &raw const ignore2 as LPCWSTR) == 0
                    {
                        break;
                    }

                    item.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
                    item.fMask = (MIIM_STRING | MIIM_SUBMENU) as UINT;
                    item.dwTypeData = filename as LPWSTR;
                    item.hSubMenu = CreatePopupMenu();
                    InsertMenuItemW(
                        menu,
                        (-(1 as i32)) as UINT,
                        TRUE as BOOL,
                        &raw mut item as LPCMENUITEMINFOW,
                    );
                    add_favs_to_menu(
                        favmenu,
                        item.hSubMenu,
                        &raw mut path as *mut WCHAR as LPCWSTR,
                    );
                } else {
                    static mut urlext: [WCHAR; 5] = [0x002Eu16, 0x0075, 0x0072, 0x006C, 0x0000];
                    let mut fileext: *mut WCHAR;
                    let mut url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

                    if lstrcmpiW(PathFindExtensionW(filename as LPCWSTR) as LPCWSTR, &raw const urlext as LPCWSTR) != 0 {
                        break;
                    }

                    if IPersistFile_Load(urlfile, &raw mut path as *mut WCHAR as LPCOLESTR, 0 as DWORD) < 0 as HRESULT {
                        break;
                    }

                    (*(*urlobj).lpVtbl).GetURL.unwrap_unchecked()(urlobj, &raw mut url);

                    if url.is_null() {
                        break;
                    }

                    fileext = filename
                        .offset(lstrlenW(filename as LPCWSTR) as isize)
                        .offset(-(lstrlenW(&raw const urlext as LPCWSTR) as isize));
                    *fileext = 0 as WCHAR;
                    add_fav_to_menu(favmenu, menu, filename as LPWSTR, url as LPCWSTR);
                }
                break;
            }
            if !(FindNextFileW(findhandle, &raw mut finddata) != 0) {
                break;
            }
        }
    }

    if !urlfile.is_null() {
        IPersistFile_Release(urlfile);
    }

    if !urlobj.is_null() {
        IUnknown_Release(urlobj as *mut IUnknown);
    }

    FindClose(findhandle);
}

unsafe extern "C" fn add_tbs_to_menu(menu: HMENU) {
    static toolbar_key: [u16; 45] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078,
    0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0054, 0x006F, 0x006F,
    0x006C, 0x0062, 0x0061, 0x0072, 0x0000,
];
    let mut toolbar_handle: HUSKEY = core::ptr::null_mut();

    if SHRegOpenUSKeyW(toolbar_key.as_ptr(), KEY_READ, core::ptr::null_mut(), &mut toolbar_handle, (TRUE) as BOOL) == (ERROR_SUCCESS as i32) {
        static classes_key: [u16; 23] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043,
    0x006C, 0x0061, 0x0073, 0x0073, 0x0065, 0x0073, 0x005C, 0x0043, 0x004C, 0x0053,
    0x0049, 0x0044, 0x0000,
];
        let mut classes_handle: HUSKEY = core::ptr::null_mut();
        let mut guid: [WCHAR; 39] = [0; 39];
        let mut value_len: DWORD = ARRAY_SIZE!(guid) as DWORD;
        let mut i: i32;

        if SHRegOpenUSKeyW(classes_key.as_ptr(), KEY_READ, core::ptr::null_mut(), &mut classes_handle, (TRUE) as BOOL) != (ERROR_SUCCESS as i32) {
            SHRegCloseUSKey(toolbar_handle);
            ERR!("Failed to open key %s\n", debugstr_w(classes_key.as_ptr()));
            return;
        }

        i = 0;
        while SHRegEnumUSValueW(toolbar_handle, i as DWORD, guid.as_mut_ptr(), &mut value_len, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), SHREGENUM_HKLM) == (ERROR_SUCCESS as i32) {
            let mut tb_name: [WCHAR; 100] = [0; 100];
            let mut tb_name_len: DWORD = ARRAY_SIZE!(tb_name) as DWORD;
            let mut tb_class_handle: HUSKEY = core::ptr::null_mut();
            let mut item: MENUITEMINFOW = core::mem::zeroed();
            let mut ret: LSTATUS;
            value_len = ARRAY_SIZE!(guid) as DWORD;

            if lstrlenW(guid.as_ptr()) != 38 {
                i += 1;
                continue;
            }

            if SHRegOpenUSKeyW(guid.as_ptr(), KEY_READ, classes_handle, &mut tb_class_handle, (TRUE) as BOOL) != (ERROR_SUCCESS as i32) {
                ERR!("Failed to get class info for %s\n", debugstr_w(guid.as_ptr()));
                i += 1;
                continue;
            }

            ret = SHRegQueryUSValueW(tb_class_handle, core::ptr::null_mut(), core::ptr::null_mut(), tb_name.as_mut_ptr() as LPVOID, &mut tb_name_len, (TRUE) as BOOL, core::ptr::null_mut(), 0);

            SHRegCloseUSKey(tb_class_handle);

            if ret != (ERROR_SUCCESS as LSTATUS) {
                ERR!("Failed to get toolbar name for %s\n", debugstr_w(guid.as_ptr()));
                i += 1;
                continue;
            }

            item.cbSize = core::mem::size_of::<MENUITEMINFOW>() as u32;
            item.fMask = MIIM_STRING;
            item.dwTypeData = tb_name.as_mut_ptr();
            InsertMenuItemW(menu, (GetMenuItemCount(menu)) as UINT, (TRUE) as BOOL, &mut item);
            i += 1;
        }

        SHRegCloseUSKey(classes_handle);
        SHRegCloseUSKey(toolbar_handle);
    }
}

unsafe extern "C" fn create_ie_menu() -> HMENU {
    let menu: HMENU = LoadMenuW(ieframe_instance, MAKEINTRESOURCEW!(IDR_BROWSE_MAIN_MENU));
    let favmenu: HMENU = get_fav_menu(menu);
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    add_tbs_to_menu(get_tb_menu(menu));

    if SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_COMMON_FAVORITES as i32), core::ptr::null_mut(), SHGFP_TYPE_CURRENT, path.as_mut_ptr()) == S_OK {
        add_favs_to_menu(favmenu, favmenu, path.as_ptr());
    }

    if SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_FAVORITES as i32), core::ptr::null_mut(), SHGFP_TYPE_CURRENT, path.as_mut_ptr()) == S_OK {
        add_favs_to_menu(favmenu, favmenu, path.as_ptr());
    }

    menu
}

unsafe extern "C" fn ie_navigate(This: *mut InternetExplorer, url: LPCWSTR) {
    let mut variant: VARIANT = core::mem::zeroed();
    V_VT!(&mut variant) = (VT_BSTR as u16);
    V_BSTR!(&mut variant) = SysAllocString(url as *const OLECHAR);

    IWebBrowser2_Navigate2(
        core::ptr::addr_of_mut!((*This).IWebBrowser2_iface),
        &mut variant,
        core::ptr::null_mut::<VARIANT>(),
        core::ptr::null_mut::<VARIANT>(),
        core::ptr::null_mut::<VARIANT>(),
        core::ptr::null_mut::<VARIANT>(),
    );

    SysFreeString(V_BSTR!(&mut variant));
}
unsafe extern "system" fn ie_dialog_open_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wparam: WPARAM,
    mut lparam: LPARAM,
) -> INT_PTR {
    static mut This: *mut InternetExplorer = core::ptr::null_mut::<InternetExplorer>();
    match msg {
        WM_INITDIALOG => {
            This = lparam as *mut InternetExplorer;
            EnableWindow(GetDlgItem(hwnd, (IDOK as i32)), (FALSE) as BOOL);
            return (TRUE) as INT_PTR;
        }
        WM_COMMAND => {
            let mut current_block_13: u64;
            match ((wparam & 0xffff as WPARAM) as u16 as i32) as u32 {
                IDC_BROWSE_OPEN_URL => {
                    let hwndurl: HWND = GetDlgItem(hwnd, (IDC_BROWSE_OPEN_URL as i32));
                    let len: i32 = GetWindowTextLengthW(hwndurl);
                    EnableWindow(
                        GetDlgItem(hwnd, (IDOK as i32)),
                        (len != 0) as i32,
                    );
                    current_block_13 = 17860125682698302841;
                }
                IDOK => {
                    let hwndurl_0: HWND = GetDlgItem(hwnd, (IDC_BROWSE_OPEN_URL as i32));
                    let len_0: i32 = GetWindowTextLengthW(hwndurl_0);
                    if len_0 != 0 {
                        let mut url: VARIANT = core::mem::zeroed();
                        url.n1.n2.vt = VT_BSTR as u16;
                        url.n1.n2.n3.bstrVal =
                            SysAllocStringLen(core::ptr::null::<u16>(), len_0 as u32);
                        GetWindowTextW(
                            hwndurl_0,
                            url.n1.n2.n3.bstrVal as *mut u16,
                            len_0 + 1,
                        );
                        IWebBrowser2_Navigate2(
                            &raw mut (*This).IWebBrowser2_iface,
                            &raw mut url,
                            core::ptr::null_mut::<VARIANT>(),
                            core::ptr::null_mut::<VARIANT>(),
                            core::ptr::null_mut::<VARIANT>(),
                            core::ptr::null_mut::<VARIANT>(),
                        );
                        SysFreeString(url.n1.n2.n3.bstrVal);
                    }
                    current_block_13 = 6656976536337305448;
                }
                IDCANCEL => {
                    current_block_13 = 6656976536337305448;
                }
                _ => {
                    current_block_13 = 17860125682698302841;
                }
            }
            match current_block_13 {
                17860125682698302841 => {}
                _ => {
                    EndDialog(hwnd, (wparam) as INT_PTR);
                    return (TRUE) as INT_PTR;
                }
            }
        }
        _ => {}
    }
    return (FALSE) as INT_PTR;
}

unsafe extern "C" fn ie_dialog_about(hwnd: HWND) {
    let icon: HICON = (LoadImageW(GetModuleHandleW(core::ptr::null()), MAKEINTRESOURCEW!(IDI_APPICON), IMAGE_ICON, 48, 48, LR_SHARED)).cast();

    ShellAboutW(hwnd, &raw const wszWineInternetExplorer as LPCWSTR, core::ptr::null::<WCHAR>(), icon);

    DestroyIcon(icon);
}

unsafe extern "C" fn add_tb_separator(ie: *mut InternetExplorer) {
    let mut btn: TBBUTTON = core::mem::zeroed();
    ZeroMemory!(
        core::ptr::addr_of_mut!(btn) as *mut core::ffi::c_void,
        core::mem::size_of::<TBBUTTON>(),
    );

    btn.iBitmap = 3;
    btn.fsStyle = (BTNS_SEP as u8);
    SendMessageW(
        (*ie).toolbar_hwnd,
        TB_ADDBUTTONSW,
        1,
        core::ptr::addr_of_mut!(btn) as LPARAM,
    );
}

unsafe extern "C" fn add_tb_button(ie: *mut InternetExplorer, bmp: i32, cmd: i32, strId: i32) {
    let mut btn: TBBUTTON = core::mem::zeroed();
    let mut buf: [WCHAR; 30] = [0; 30];

    LoadStringW(ieframe_instance, strId as UINT, buf.as_mut_ptr(), (ARRAY_SIZE!(buf)) as i32);

    btn.iBitmap = bmp;
    btn.idCommand = cmd;
    btn.fsState = TBSTATE_ENABLED as BYTE;
    btn.fsStyle = BTNS_SHOWTEXT as BYTE;
    btn.dwData = 0 as DWORD_PTR;
    btn.iString = buf.as_mut_ptr() as INT_PTR;

    SendMessageW((*ie).toolbar_hwnd, TB_ADDBUTTONSW as UINT, 1 as WPARAM, &raw mut btn as LPARAM);
}

unsafe extern "C" fn enable_toolbar_button(ie: *mut InternetExplorer, command: i32, enable: BOOL) {
    SendMessageW((*ie).toolbar_hwnd, TB_ENABLEBUTTON as UINT, command as WPARAM, enable as LPARAM);
}

unsafe extern "C" fn create_rebar(ie: *mut InternetExplorer) {
    let mut hwndRebar: HWND;
    let mut hwndAddress: HWND;
    let mut rebarinf: REBARINFO = core::mem::zeroed();
    let mut bandinf: REBARBANDINFOW = core::mem::zeroed();
    let mut addr: [WCHAR; 40] = [0; 40];
    let mut imagelist: HIMAGELIST;
    let mut toolbar_size: SIZE = core::mem::zeroed();

    LoadStringW(ieframe_instance, IDS_ADDRESS, addr.as_mut_ptr(), (ARRAY_SIZE!(addr)) as i32);

    hwndRebar = CreateWindowExW(WS_EX_TOOLWINDOW, (REBARCLASSNAMEW).as_ptr(), core::ptr::null(),
            WS_CHILD|WS_VISIBLE|WS_CLIPSIBLINGS|WS_CLIPCHILDREN|RBS_VARHEIGHT|CCS_TOP|CCS_NODIVIDER, 0, 0, 0, 0,
            (*ie).frame_hwnd, IDC_BROWSE_REBAR as HMENU, ieframe_instance, core::ptr::null_mut());

    rebarinf.cbSize = core::mem::size_of::<REBARINFO>() as UINT;
    rebarinf.fMask = 0;
    rebarinf.himl = core::ptr::null_mut();

    SendMessageW(hwndRebar, RB_SETBARINFO, 0, &mut rebarinf as *mut REBARINFO as LPARAM);

    (*ie).toolbar_hwnd = CreateWindowExW(TBSTYLE_EX_MIXEDBUTTONS, (TOOLBARCLASSNAMEW).as_ptr(), core::ptr::null(), TBSTYLE_FLAT | WS_CHILD | WS_VISIBLE | CCS_NORESIZE,
            0, 0, 0, 0, hwndRebar, IDC_BROWSE_TOOLBAR as HMENU, ieframe_instance, core::ptr::null_mut());

    imagelist = ImageList_LoadImageW(ieframe_instance, MAKEINTRESOURCEW!(IDB_IETOOLBAR), 32, 0, CLR_NONE, IMAGE_BITMAP, LR_CREATEDIBSECTION);

    SendMessageW((*ie).toolbar_hwnd, TB_SETIMAGELIST, 0, imagelist as LPARAM);
    SendMessageW((*ie).toolbar_hwnd, TB_BUTTONSTRUCTSIZE, core::mem::size_of::<TBBUTTON>() as WPARAM, 0);
    add_tb_button(ie, 0, (ID_BROWSE_BACK as i32), (IDS_TB_BACK as i32));
    add_tb_button(ie, 1, (ID_BROWSE_FORWARD as i32), (IDS_TB_FORWARD as i32));
    add_tb_button(ie, 2, (ID_BROWSE_STOP as i32), (IDS_TB_STOP as i32));
    add_tb_button(ie, 3, (ID_BROWSE_REFRESH as i32), (IDS_TB_REFRESH as i32));
    add_tb_button(ie, 4, (ID_BROWSE_HOME as i32), (IDS_TB_HOME as i32));
    add_tb_separator(ie);
    add_tb_button(ie, 5, (ID_BROWSE_PRINT as i32), (IDS_TB_PRINT as i32));
    SendMessageW((*ie).toolbar_hwnd, TB_SETBUTTONSIZE, 0, MAKELPARAM!(70,50));
    SendMessageW((*ie).toolbar_hwnd, TB_GETMAXSIZE, 0, &mut toolbar_size as *mut SIZE as LPARAM);

    bandinf.cbSize = core::mem::size_of::<REBARBANDINFOW>() as UINT;
    bandinf.fMask = RBBIM_STYLE | RBBIM_CHILD | RBBIM_CHILDSIZE;
    bandinf.fStyle = RBBS_CHILDEDGE;
    bandinf.cxMinChild = toolbar_size.cx as UINT;
    bandinf.cyMinChild = (toolbar_size.cy + 2) as UINT;
    bandinf.hwndChild = (*ie).toolbar_hwnd;

    SendMessageW(hwndRebar, RB_INSERTBANDW, (-1i32) as WPARAM, &mut bandinf as *mut REBARBANDINFOW as LPARAM);

    hwndAddress = CreateWindowExW(0, (WC_COMBOBOXEXW).as_ptr(), core::ptr::null(), WS_BORDER|WS_CHILD|WS_VISIBLE|CBS_DROPDOWN,
            0, 0, 100, 20, hwndRebar, IDC_BROWSE_ADDRESSBAR as HMENU, ieframe_instance, core::ptr::null_mut());

    bandinf.fMask |= RBBIM_TEXT;
    bandinf.fStyle = RBBS_CHILDEDGE | RBBS_BREAK;
    bandinf.lpText = addr.as_mut_ptr();
    bandinf.cxMinChild = 100;
    bandinf.cyMinChild = 20;
    bandinf.hwndChild = hwndAddress;

    SendMessageW(hwndRebar, RB_INSERTBANDW, (-1i32) as WPARAM, &mut bandinf as *mut REBARBANDINFOW as LPARAM);
}
unsafe extern "C" fn iewnd_OnCreate(hwnd: HWND, lpcs: LPCREATESTRUCTW) -> LRESULT {
    let This: *mut InternetExplorer = (*lpcs).lpCreateParams as *mut InternetExplorer;
    SetWindowLongPtrW(hwnd, 0, (*lpcs).lpCreateParams as LONG_PTR);

    (*This).doc_host.frame_hwnd = hwnd;
    (*This).frame_hwnd = hwnd;

    (*This).menu = create_ie_menu();

    (*This).status_hwnd = CreateStatusWindowW(
        (WS_VISIBLE | WS_CHILD | SBT_NOBORDERS | CCS_NODIVIDER) as LONG,
        core::ptr::null(),
        hwnd,
        IDC_BROWSE_STATUSBAR,
    );
    SendMessageW((*This).status_hwnd, SB_SIMPLE, (TRUE) as WPARAM, 0);

    create_rebar(This);

    0
}

unsafe extern "C" fn iewnd_OnSize(This: *mut InternetExplorer, width: INT, height: INT) -> LRESULT {
    let hwndRebar: HWND = GetDlgItem((*This).frame_hwnd, (IDC_BROWSE_REBAR as i32));
    let barHeight: INT = SendMessageW(hwndRebar, RB_GETBARHEIGHT, 0, 0) as INT;
    let mut docarea: RECT = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };

    SendMessageW((*This).status_hwnd, WM_SIZE, 0, 0);

    adjust_ie_docobj_rect((*This).frame_hwnd, &mut docarea);

    if !(*This).doc_host.hwnd.is_null() {
        SetWindowPos(
            (*This).doc_host.hwnd,
            core::ptr::null_mut(),
            docarea.left,
            docarea.top,
            docarea.right,
            docarea.bottom,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }

    SetWindowPos(
        hwndRebar,
        core::ptr::null_mut(),
        0,
        0,
        width,
        barHeight,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );

    0
}

unsafe extern "C" fn iewnd_OnNotify(This: *mut InternetExplorer, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let hdr: *mut NMHDR = lparam as *mut NMHDR;

    if (*hdr).idFrom == (IDC_BROWSE_ADDRESSBAR as _) && (*hdr).code == (CBEN_ENDEDITW) as u32 {
        let info: *mut NMCBEENDEDITW = lparam as *mut NMCBEENDEDITW;

        if (*info).fChanged != 0 && (*info).iWhy == (CBENF_RETURN as i32) {
            let mut vt: VARIANT = core::mem::zeroed();

            V_VT!(&mut vt) = (VT_BSTR as u16);
            V_BSTR!(&mut vt) = SysAllocString((*info).szText.as_mut_ptr());

            IWebBrowser2_Navigate2(
                core::ptr::addr_of_mut!((*This).IWebBrowser2_iface),
                &mut vt,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );

            SysFreeString(V_BSTR!(&mut vt));

            return 0;
        }
    }

    if (*hdr).idFrom == (IDC_BROWSE_REBAR as _) && (*hdr).code == (RBN_HEIGHTCHANGE) as u32 {
        let mut docarea: RECT = core::mem::zeroed();

        GetClientRect((*This).frame_hwnd, &mut docarea);
        adjust_ie_docobj_rect((*This).frame_hwnd, &mut docarea);

        if !(*This).doc_host.hwnd.is_null() {
            SetWindowPos(
                (*This).doc_host.hwnd,
                core::ptr::null_mut(),
                docarea.left,
                docarea.top,
                docarea.right,
                docarea.bottom,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    0
}

unsafe extern "C" fn iewnd_OnDestroy(This: *mut InternetExplorer) -> LRESULT {
    let list: HIMAGELIST = SendMessageW(
        (*This).toolbar_hwnd,
        TB_GETIMAGELIST as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as HIMAGELIST;

    free_fav_menu_data(get_fav_menu((*This).menu));
    ImageList_Destroy(list);
    (*This).frame_hwnd = core::ptr::null_mut::<HWND__>();

    return 0 as LRESULT;
}

unsafe extern "C" fn iewnd_OnCommand(This: *mut InternetExplorer, hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match (LOWORD!(wparam) as i32) as u32 {
        ID_BROWSE_OPEN => {
            DialogBoxParamW(ieframe_instance, MAKEINTRESOURCEW!(IDD_BROWSE_OPEN), hwnd, Some(ie_dialog_open_proc), This as LPARAM);
        }
        ID_BROWSE_PRINT => {
            if !(*This).doc_host.document.is_null() {
                let mut target: *mut IOleCommandTarget = core::ptr::null_mut();

                if (IUnknown_QueryInterface((*This).doc_host.document, &raw const IID_IOleCommandTarget, &raw mut target as *mut LPVOID) as i32) < 0 {
                    // break
                } else {
                    IOleCommandTarget_Exec(target, &raw const CGID_MSHTML, IDM_PRINT, OLECMDEXECOPT_DODEFAULT, core::ptr::null_mut(), core::ptr::null_mut());

                    IOleCommandTarget_Release(target);
                }
            }
        }
        ID_BROWSE_HOME => {
            IWebBrowser2_GoHome(&raw mut (*This).IWebBrowser2_iface);
        }
        ID_BROWSE_BACK => {
            IWebBrowser2_GoBack(&raw mut (*This).IWebBrowser2_iface);
        }
        ID_BROWSE_FORWARD => {
            IWebBrowser2_GoForward(&raw mut (*This).IWebBrowser2_iface);
        }
        ID_BROWSE_STOP => {
            IWebBrowser2_Stop(&raw mut (*This).IWebBrowser2_iface);
        }
        ID_BROWSE_REFRESH => {
            IWebBrowser2_Refresh(&raw mut (*This).IWebBrowser2_iface);
        }
        ID_BROWSE_ABOUT => {
            ie_dialog_about(hwnd);
        }
        ID_BROWSE_PROPERTIES => {
            ie_dialog_properties(hwnd);
        }
        ID_BROWSE_QUIT => {
            ShowWindow(hwnd, (SW_HIDE as i32));
        }
        _ => {
            if LOWORD!(wparam) as i32 >= (ID_BROWSE_GOTOFAV_FIRST as i32) && LOWORD!(wparam) as i32 <= (ID_BROWSE_GOTOFAV_MAX as i32) {
                let url: LPCWSTR = get_fav_url_from_id(get_fav_menu((*This).menu), (LOWORD!(wparam)) as UINT);

                if !url.is_null() {
                    ie_navigate(This, url);
                }
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
    }
    0
}

unsafe extern "C" fn update_addrbar(This: *mut InternetExplorer, lparam: LPARAM) -> LRESULT {
    let hwndRebar: HWND = GetDlgItem((*This).frame_hwnd, (IDC_BROWSE_REBAR as i32));
    let hwndAddress: HWND = GetDlgItem(hwndRebar, (IDC_BROWSE_ADDRESSBAR as i32));
    let hwndEdit: HWND = SendMessageW(hwndAddress, CBEM_GETEDITCONTROL, 0, 0) as HWND;
    let url: LPCWSTR = lparam as LPCWSTR;

    SendMessageW(hwndEdit, WM_SETTEXT, 0, url as LPARAM);

    return 0;
}

unsafe extern "system" fn ie_window_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let mut This: *mut InternetExplorer = GetWindowLongPtrW(hwnd, 0) as *mut InternetExplorer;

    match msg {
        WM_CREATE => {
            return iewnd_OnCreate(hwnd, lparam as LPCREATESTRUCTW);
        }
        WM_CLOSE => {
            TRACE!("WM_CLOSE\n");
            ShowWindow(hwnd, (SW_HIDE as i32));
            return 0;
        }
        WM_SHOWWINDOW => {
            TRACE!("WM_SHOWWINDOW %Ix\n", wparam);
            if wparam != 0 {
                IWebBrowser2_AddRef(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
                InterlockedIncrement(core::ptr::addr_of_mut!((*This).extern_ref));
            } else {
                release_extern_ref(This, (TRUE) as BOOL);
                IWebBrowser2_Release(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
            }
            // fallthrough to the tail (C `break`)
        }
        WM_DESTROY => {
            return iewnd_OnDestroy(This);
        }
        WM_SIZE => {
            return iewnd_OnSize(This, (LOWORD!(lparam)) as INT, (HIWORD!(lparam)) as INT);
        }
        WM_COMMAND => {
            return iewnd_OnCommand(This, hwnd, msg, wparam, lparam);
        }
        WM_NOTIFY => {
            return iewnd_OnNotify(This, wparam, lparam);
        }
        WM_DOCHOSTTASK => {
            return process_dochost_tasks(core::ptr::addr_of_mut!((*This).doc_host));
        }
        WM_UPDATEADDRBAR => {
            return update_addrbar(This, lparam);
        }
        _ => {}
    }
    return DefWindowProcW(hwnd, msg, wparam, lparam);
}

#[no_mangle]
pub unsafe extern "C" fn register_iewindow_class() {
    let mut wc: WNDCLASSEXW = core::mem::zeroed();
    memset(&mut wc as *mut WNDCLASSEXW as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<WNDCLASSEXW>());
    wc.cbSize = core::mem::size_of::<WNDCLASSEXW>() as UINT;
    wc.style = 0 as UINT;
    wc.lpfnWndProc = Some(ie_window_proc);
    wc.cbClsExtra = 0 as core::ffi::c_int;
    wc.cbWndExtra = core::mem::size_of::<*mut InternetExplorer>() as core::ffi::c_int;
    wc.hInstance = ieframe_instance;
    wc.hIcon = LoadIconW(
        GetModuleHandleW(core::ptr::null()),
        IDI_APPICON as usize as LPCWSTR,
    ) as HICON;
    wc.hIconSm = LoadImageW(
        GetModuleHandleW(core::ptr::null()),
        IDI_APPICON as usize as LPCWSTR,
        IMAGE_ICON as UINT,
        GetSystemMetrics((SM_CXSMICON as i32)),
        GetSystemMetrics((SM_CYSMICON as i32)),
        LR_SHARED as UINT,
    ) as HICON;
    wc.hCursor = LoadCursorW(0 as HINSTANCE, IDC_ARROW as usize as LPCWSTR) as HICON;
    wc.hbrBackground = 0 as HBRUSH;
    wc.lpszClassName = szIEWinFrame.as_ptr() as LPCWSTR;
    wc.lpszMenuName = core::ptr::null();

    RegisterClassExW(&mut wc as *mut WNDCLASSEXW);
}
#[no_mangle]
pub unsafe extern "C" fn unregister_iewindow_class() {
    UnregisterClassW(core::ptr::addr_of!(szIEWinFrame) as LPCWSTR, ieframe_instance);
}

unsafe extern "C" fn create_frame_hwnd(This: *mut InternetExplorer) {
    CreateWindowExW(
        WS_EX_WINDOWEDGE,
        &raw const szIEWinFrame as LPCWSTR,
        &raw const wszWineInternetExplorer as LPCWSTR,
        (WS_CLIPCHILDREN | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME
            | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as DWORD,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        core::ptr::null_mut::<HWND__>(),
        core::ptr::null_mut::<HMENU__>(),
        ieframe_instance,
        This as LPVOID,
    );
    create_doc_view_hwnd(&raw mut (*This).doc_host);
}

unsafe extern "C" fn impl_from_DocHost(iface: *mut DocHost) -> *mut InternetExplorer {
    CONTAINING_RECORD!(iface, InternetExplorer, doc_host)
}

unsafe extern "C" fn IEDocHost_addref(iface: *mut DocHost) -> ULONG {
    let This: *mut InternetExplorer = impl_from_DocHost(iface);
    return IWebBrowser2_AddRef(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
}

unsafe extern "C" fn IEDocHost_release(iface: *mut DocHost) -> ULONG {
    let This: *mut InternetExplorer = impl_from_DocHost(iface);
    return IWebBrowser2_Release(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
}

unsafe extern "C" fn DocHostContainer_get_docobj_rect(This: *mut DocHost, rc: *mut RECT) {
    GetClientRect((*This).frame_hwnd, rc);
    adjust_ie_docobj_rect((*This).frame_hwnd, rc);
}

unsafe extern "C" fn DocHostContainer_set_status_text(iface: *mut DocHost, text: *const WCHAR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_DocHost(iface);
    return update_ie_statustext(This, text as LPCWSTR);
}

unsafe extern "C" fn DocHostContainer_on_command_state_change(
    iface: *mut DocHost,
    command: LONG,
    enable: BOOL,
) {
    let This: *mut InternetExplorer = impl_from_DocHost(iface);

    match command {
        CSC_NAVIGATEBACK => {
            enable_toolbar_button(This, (ID_BROWSE_BACK as i32), enable);
        }
        CSC_NAVIGATEFORWARD => {
            enable_toolbar_button(This, (ID_BROWSE_FORWARD as i32), enable);
        }
        _ => {}
    }
}

unsafe extern "C" fn DocHostContainer_set_url(iface: *mut DocHost, url: *const WCHAR) {
    let This: *mut InternetExplorer = impl_from_DocHost(iface);
    let orig_url: *const WCHAR = error_url_frag(url);

    let mut url = url;
    if !orig_url.is_null() {
        url = orig_url;
    }

    (*This).nohome = (FALSE as i32);
    SendMessageW((*This).frame_hwnd, WM_UPDATEADDRBAR, 0, url as LPARAM);
}

unsafe extern "C" fn create_ie(ret_obj: *mut *mut InternetExplorer) -> HRESULT {
    let mut ret: *mut InternetExplorer = ::core::ptr::null_mut::<InternetExplorer>();
    // C: calloc(1, sizeof(InternetExplorer)). The translation had `calloc(1, 1)` (the seal
    // token for the count landed in the size slot): a one-byte object that DocHost_Init
    // overran, so the out-of-process InternetExplorer server died on its first COM call.
    ret = calloc(1 as size_t, core::mem::size_of::<InternetExplorer>() as size_t) as *mut InternetExplorer;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).ref_ = 1 as LONG;
    DocHost_Init(
        &raw mut (*ret).doc_host,
        &raw mut (*ret).IWebBrowser2_iface,
        &raw const DocHostContainerVtbl,
    );
    InternetExplorer_WebBrowser_Init(ret);
    HlinkFrame_Init(
        &raw mut (*ret).hlink_frame,
        &raw mut (*ret).IWebBrowser2_iface as *mut IUnknown,
        &raw mut (*ret).doc_host,
    );
    create_frame_hwnd(ret);
    InterlockedIncrement(&raw mut obj_cnt as *mut ::core::ffi::c_long);
    list_add_tail(&raw mut ie_list, &raw mut (*ret).entry);
    *ret_obj = ret;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn InternetExplorer_Create(iface: *mut IClassFactory, pOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p %s %p)\n", pOuter, debugstr_guid(riid), ppv);
    let mut ret: *mut InternetExplorer = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_ie(&mut ret);
    if 0 > hres {
        return hres;
    }

    hres = IWebBrowser2_QueryInterface(&mut (*ret).IWebBrowser2_iface, riid, ppv);
    IWebBrowser2_Release(&mut (*ret).IWebBrowser2_iface);
    if 0 > hres {
        return hres;
    }

    S_OK
}

unsafe extern "C" fn impl_from_IInternetExplorerManager(
    iface: *mut IInternetExplorerManager,
) -> *mut InternetExplorerManager {
    return CONTAINING_RECORD!(iface, InternetExplorerManager, IInternetExplorerManager_iface);
}

unsafe extern "system" fn InternetExplorerManager_QueryInterface(iface: *mut IInternetExplorerManager, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%p)->(%s, %p)\n", iface, debugstr_guid(riid), out);
    if IsEqualGUID!(riid, &IID_IInternetExplorerManager) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
        IInternetExplorerManager_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn InternetExplorerManager_AddRef(iface: *mut IInternetExplorerManager) -> ULONG {
    let This: *mut InternetExplorerManager = impl_from_IInternetExplorerManager(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    return ref_;
}

unsafe extern "system" fn InternetExplorerManager_Release(iface: *mut IInternetExplorerManager) -> ULONG {
    let This: *mut InternetExplorerManager = impl_from_IInternetExplorerManager(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
        released_obj();
    }

    return ref_;
}
unsafe extern "system" fn InternetExplorerManager_CreateObject(
    iface: *mut IInternetExplorerManager,
    config: DWORD,
    url: LPCWSTR,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("(%p)->(0x%lx, %s, %s, %p) stub!\n", iface, config, debugstr_w(url), debugstr_guid(riid), ppv);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn InternetExplorerManager_Create(iface: *mut IClassFactory, pOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p %s %p)\n", pOuter, debugstr_guid(riid), ppv);
    let mut ret: *mut InternetExplorerManager = core::ptr::null_mut();
    let mut hr: HRESULT;

    ret = calloc(1, core::mem::size_of::<InternetExplorerManager>()) as *mut InternetExplorerManager;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IInternetExplorerManager_iface.lpVtbl = core::ptr::addr_of!(InternetExplorerManager_vtbl);
    (*ret).ref_ = 1;

    hr = IInternetExplorerManager_QueryInterface(core::ptr::addr_of_mut!((*ret).IInternetExplorerManager_iface), riid, ppv);
    IInternetExplorerManager_Release(core::ptr::addr_of_mut!((*ret).IInternetExplorerManager_iface));

    InterlockedIncrement(core::ptr::addr_of_mut!(obj_cnt));
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn released_obj() {
    if InterlockedDecrement(core::ptr::addr_of_mut!(obj_cnt)) == 0 {
        PostQuitMessage(0);
    }
}

unsafe extern "C" fn create_ie_window(nohome: BOOL, cmdline: *const WCHAR) -> BOOL {
    let mut ie: *mut InternetExplorer = core::ptr::null_mut::<InternetExplorer>();
    let mut hres: HRESULT;

    hres = create_ie(&raw mut ie);
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    IWebBrowser2_put_Visible(&raw mut (*ie).IWebBrowser2_iface, VARIANT_TRUE);
    IWebBrowser2_put_MenuBar(&raw mut (*ie).IWebBrowser2_iface, VARIANT_TRUE);

    if *cmdline == 0 {
        if nohome != 0 {
            (*ie).nohome = (TRUE as i32);
        } else {
            IWebBrowser2_GoHome(&raw mut (*ie).IWebBrowser2_iface);
        }
    } else {
        let mut var_url: VARIANT = core::mem::zeroed();
        let mut cmdline = cmdline;
        let mut cmdlen: ::core::ffi::c_int;

        cmdlen = lstrlenW(cmdline as LPCWSTR);
        if cmdlen > 2
            && *cmdline.offset(0 as isize) as ::core::ffi::c_int == '"' as i32
            && *cmdline.offset((cmdlen - 1) as isize) as ::core::ffi::c_int == '"' as i32
        {
            cmdline = cmdline.offset(1);
            cmdlen -= 2;
        }

        V_VT!(&raw mut var_url) = (VT_BSTR as u16);
        V_BSTR!(&raw mut var_url) = SysAllocStringLen(cmdline as *const OLECHAR, cmdlen as UINT);

        /* navigate to the first page */
        IWebBrowser2_Navigate2(
            &raw mut (*ie).IWebBrowser2_iface,
            &raw mut var_url,
            core::ptr::null_mut::<VARIANT>(),
            core::ptr::null_mut::<VARIANT>(),
            core::ptr::null_mut::<VARIANT>(),
            core::ptr::null_mut::<VARIANT>(),
        );

        SysFreeString(V_BSTR!(&raw mut var_url));
    }

    IWebBrowser2_Release(&raw mut (*ie).IWebBrowser2_iface);
    (TRUE as i32)
}

unsafe extern "C" fn open_dde_url(dde_url: *mut WCHAR) -> HDDEDATA {
    TRACE!("%s\n", debugstr_w(dde_url));
    let mut ie: *mut InternetExplorer = core::ptr::null_mut();
    let mut iter: *mut InternetExplorer = core::ptr::null_mut();
    let mut url: *mut WCHAR;
    let mut url_end: *mut WCHAR;
    let mut urlv: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    url = dde_url;
    if *url == '"' as u16 {
        url = url.offset(1);
        url_end = wcschr(url, '"' as u16) as *mut WCHAR;
        if url_end.is_null() {
            return core::ptr::null_mut();
        }
        *url_end = 0;
    } else {
        url_end = wcschr(url, ',' as u16) as *mut WCHAR;
        if !url_end.is_null() {
            *url_end = 0;
        } else {
            url_end = url.offset(lstrlenW(url) as isize);
        }
    }

    iter = (ie_list.next as *mut u8).offset(-(core::mem::offset_of!(InternetExplorer, entry) as isize))
        as *mut InternetExplorer;
    while &raw mut (*iter).entry != &raw mut ie_list {
        if (*iter).nohome != 0 {
            IWebBrowser2_AddRef(&raw mut (*iter).IWebBrowser2_iface);
            ie = iter;
            break;
        } else {
            iter = ((*iter).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(InternetExplorer, entry) as isize))
                as *mut InternetExplorer;
        }
    }

    if ie.is_null() {
        hres = create_ie(&mut ie);
        if hres < 0 {
            return core::ptr::null_mut();
        }
    }

    IWebBrowser2_put_Visible(&raw mut (*ie).IWebBrowser2_iface, VARIANT_TRUE);
    IWebBrowser2_put_MenuBar(&raw mut (*ie).IWebBrowser2_iface, VARIANT_TRUE);

    urlv.n1.n2.vt = (VT_BSTR as u16);
    urlv.n1.n2.n3.bstrVal = SysAllocStringLen(url, url_end.offset_from(url) as UINT);
    if urlv.n1.n2.n3.bstrVal.is_null() {
        IWebBrowser2_Release(&raw mut (*ie).IWebBrowser2_iface);
        return core::ptr::null_mut();
    }

    hres = IWebBrowser2_Navigate2(
        &raw mut (*ie).IWebBrowser2_iface,
        &raw mut urlv,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    SysFreeString(urlv.n1.n2.n3.bstrVal);
    IWebBrowser2_Release(&raw mut (*ie).IWebBrowser2_iface);

    if hres < 0 {
        return core::ptr::null_mut();
    }
    ULongToHandle!(DDE_FACK) as HDDEDATA
}
unsafe extern "system" fn dde_proc(
    type_: UINT,
    uFmt: UINT,
    hConv: HCONV,
    hsz1: HSZ,
    hsz2: HSZ,
    data: HDDEDATA,
    dwData1: ULONG_PTR,
    dwData2: ULONG_PTR,
) -> HDDEDATA {
    match type_ {
        XTYP_CONNECT => {
            TRACE!("XTYP_CONNECT %p\n", hsz1);
            return ULongToHandle!(
                (DdeCmpStringHandles(hsz1, ddestr_openurl) == 0) as core::ffi::c_int as core::ffi::c_long,
            ) as HDDEDATA;
        }
        XTYP_EXECUTE => {
            let mut url: *mut WCHAR = core::ptr::null_mut();
            let mut size: DWORD;
            let mut ret: HDDEDATA;

            size = DdeGetData(data, core::ptr::null_mut(), 0, 0);
            if size == 0 {
                WARN!("size = 0\n");
                // break out of the switch
            } else {
                url = malloc(size as usize) as *mut WCHAR;
                if !url.is_null() {
                    if DdeGetData(data, url as *mut BYTE, size, 0) != size {
                        ERR!("error during read\n");
                        free(url as *mut core::ffi::c_void);
                        // break out of the switch
                    } else {
                        ret = open_dde_url(url);
                        free(url as *mut core::ffi::c_void);
                        return ret;
                    }
                }
            }
        }
        XTYP_REQUEST => {
            FIXME!("XTYP_REQUEST\n");
            // break out of the switch
        }
        _ => {
            TRACE!("type %d\n", type_);
        }
    }

    core::ptr::null_mut()
}

unsafe extern "C" fn init_dde() {
    let mut res: UINT;

    static mut iexploreW: [u16; 9] = [0x0049u16, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0000];
    static mut openurlW: [u16; 12] = [
    0x0057u16, 0x0057, 0x0057, 0x005F, 0x004F, 0x0070, 0x0065, 0x006E, 0x0055, 0x0052,
    0x004C, 0x0000,
];

    res = DdeInitializeW(&raw mut dde_inst, Some(dde_proc), CBF_SKIP_ALLNOTIFICATIONS | CBF_FAIL_ADVISES | CBF_FAIL_POKES, 0);
    if res != DMLERR_NO_ERROR {
        WARN!("DdeInitialize failed: %u\n", res);
        return;
    }

    ddestr_iexplore = DdeCreateStringHandleW(dde_inst, &raw const iexploreW as LPCWSTR, (CP_WINUNICODE as i32));
    if ddestr_iexplore.is_null() {
        WARN!("Failed to create string handle: %u\n", DdeGetLastError(dde_inst));
    }

    ddestr_openurl = DdeCreateStringHandleW(dde_inst, &raw const openurlW as LPCWSTR, (CP_WINUNICODE as i32));
    if ddestr_openurl.is_null() {
        WARN!("Failed to create string handle: %u\n", DdeGetLastError(dde_inst));
    }

    if DdeNameService(dde_inst, ddestr_iexplore, core::ptr::null_mut(), DNS_REGISTER).is_null() {
        WARN!("DdeNameService failed\n");
    }
}

unsafe extern "C" fn release_dde() {
    if !ddestr_iexplore.is_null() {
        DdeNameService(dde_inst, ddestr_iexplore, core::ptr::null_mut(), DNS_UNREGISTER);
    }
    if !ddestr_openurl.is_null() {
        DdeFreeStringHandle(dde_inst, ddestr_openurl);
    }
    if !ddestr_iexplore.is_null() {
        DdeFreeStringHandle(dde_inst, ddestr_iexplore);
    }
    DdeUninitialize(dde_inst);
}

#[no_mangle]
pub unsafe extern "system" fn IEWinMain(cmdline: *const WCHAR, nShowWindow: i32) -> DWORD {
    TRACE!("%s %d\n", debugstr_w(cmdline), nShowWindow);
    let mut embedding: BOOL = (FALSE) as BOOL;
    let mut nohome: BOOL = (FALSE) as BOOL;
    let mut manager: BOOL = (FALSE) as BOOL;
    let mut activated: BOOL = (FALSE) as BOOL;
    let mut msg: MSG = core::mem::zeroed();
    let mut hres: HRESULT;
    let mut context: HANDLE = INVALID_HANDLE_VALUE;
    let mut reg_cookie: DWORD = core::mem::zeroed();
    let mut ret: DWORD = 1;
    let mut context_cookie: ULONG_PTR = 0;
    let mut actctx: ACTCTXW = core::mem::zeroed();
    let mut cmdline = cmdline;

    static embeddingW: [u16; 11] = [
    0x002Du16, 0x0065, 0x006D, 0x0062, 0x0065, 0x0064, 0x0064, 0x0069, 0x006E, 0x0067,
    0x0000,
];
    static nohomeW: [u16; 8] = [0x002Du16, 0x006E, 0x006F, 0x0068, 0x006F, 0x006D, 0x0065, 0x0000];
    static startmanagerW: [u16; 14] = [
    0x002Du16, 0x0073, 0x0074, 0x0061, 0x0072, 0x0074, 0x006D, 0x0061, 0x006E, 0x0061,
    0x0067, 0x0065, 0x0072, 0x0000,
];

    CoInitialize(core::ptr::null_mut());

    memset(&mut actctx as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<ACTCTXW>());
    actctx.cbSize = core::mem::size_of::<ACTCTXW>() as u32;
    actctx.hModule = ieframe_instance;
    actctx.lpResourceName = MAKEINTRESOURCEW!(123);
    actctx.dwFlags = ACTCTX_FLAG_HMODULE_VALID | ACTCTX_FLAG_RESOURCE_NAME_VALID;
    context = CreateActCtxW(&mut actctx);
    if context != INVALID_HANDLE_VALUE {
        activated = ActivateActCtx(context, &mut context_cookie);
    }

    init_dde();

    while *cmdline != 0 {
        let mut length: i32 = 0;

        while *cmdline == ' ' as WCHAR || *cmdline == '\t' as WCHAR {
            cmdline = cmdline.add(1);
        }
        if *cmdline == 0 {
            break;
        }

        while *cmdline.add(length as usize) != 0
            && *cmdline.add(length as usize) != ' ' as WCHAR
            && *cmdline.add(length as usize) != '\t' as WCHAR
        {
            length += 1;
        }

        if wcsnicmp(cmdline, embeddingW.as_ptr(), (length) as usize) == 0 {
            embedding = (TRUE) as BOOL;
        } else if wcsnicmp(cmdline, nohomeW.as_ptr(), (length) as usize) == 0 {
            nohome = (TRUE) as BOOL;
        } else if wcsnicmp(cmdline, startmanagerW.as_ptr(), (length) as usize) == 0 {
            manager = (TRUE) as BOOL;
        } else {
            break;
        }

        cmdline = cmdline.add(length as usize);
    }

    if manager != 0 {
        hres = CoRegisterClassObject(
            &CLSID_InternetExplorerManager,
            &mut InternetExplorerManagerFactory as *mut _ as *mut IUnknown,
            (CLSCTX_SERVER) as DWORD,
            REGCLS_SINGLEUSE,
            &mut reg_cookie,
        );
    } else {
        hres = CoRegisterClassObject(
            &CLSID_InternetExplorer,
            &mut InternetExplorerFactory as *mut _ as *mut IUnknown,
            (CLSCTX_SERVER) as DWORD,
            REGCLS_MULTIPLEUSE,
            &mut reg_cookie,
        );
    }

    if hres < 0 {
        ERR!(
            "failed to register CLSID_InternetExplorer%s: %08lx\n",
            if manager != 0 { "Manager" } else { "" },
            hres
        );
        // goto done
        CoUninitialize();
        if activated != 0 {
            DeactivateActCtx(0, context_cookie);
        }
        ReleaseActCtx(context);
        ExitProcess(ret);
    }

    if embedding == 0 {
        if create_ie_window(nohome, cmdline) == 0 {
            // goto done
            CoUninitialize();
            if activated != 0 {
                DeactivateActCtx(0, context_cookie);
            }
            ReleaseActCtx(context);
            ExitProcess(ret);
        }
    }

    /* run the message loop for this thread */
    while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) != 0 {
        TranslateMessage(&mut msg);
        DispatchMessageW(&mut msg);
    }

    CoRevokeClassObject(reg_cookie);
    release_dde();

    ret = 0;
    // done:
    CoUninitialize();
    if activated != 0 {
        DeactivateActCtx(0, context_cookie);
    }
    ReleaseActCtx(context);
    ExitProcess(ret);
}

// COM vtable tables — generated from iexplore.c by vtbl_gen.py
/// iexplore.c:808 `static const IDocHostContainerVtbl DocHostContainerVtbl`  (slot order: rust:types_amd64.rs)
pub static DocHostContainerVtbl: IDocHostContainerVtbl = IDocHostContainerVtbl {
    addref: Some(IEDocHost_addref),
    release: Some(IEDocHost_release),
    get_docobj_rect: Some(DocHostContainer_get_docobj_rect),
    set_status_text: Some(DocHostContainer_set_status_text),
    on_command_state_change: Some(DocHostContainer_on_command_state_change),
    set_url: Some(DocHostContainer_set_url),
};

/// iexplore.c:922 `static const IInternetExplorerManagerVtbl InternetExplorerManager_vtbl`  (slot order: rust:types_amd64.rs)
pub static InternetExplorerManager_vtbl: IInternetExplorerManagerVtbl = IInternetExplorerManagerVtbl {
    QueryInterface: Some(InternetExplorerManager_QueryInterface),
    AddRef: Some(InternetExplorerManager_AddRef),
    Release: Some(InternetExplorerManager_Release),
    CreateObject: Some(InternetExplorerManager_CreateObject),
};
