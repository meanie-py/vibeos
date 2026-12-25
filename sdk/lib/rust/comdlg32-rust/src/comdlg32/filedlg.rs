use crate::comdlg32::cdlg32::COMDLG32_SetCommDlgExtendedError;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub tmplate: DLGTEMPLATE,
    pub menu: WORD,
    pub class: WORD,
    pub title: WORD,
}

pub static RUSTCONV_WSTR_075DE2B906DB: [u16; 2] = [0x000Au16, 0x0000];
pub static RUSTCONV_WSTR_0FAEDF66079A: [u16; 4] = [0x002Au16, 0x005B, 0x005D, 0x0000];
pub static RUSTCONV_WSTR_2CBECA8C1D10: [u16; 3] = [0x002Au16, 0x003F, 0x0000];
pub static RUSTCONV_WSTR_4C2FA4329645: [u16; 12] = [
    0x004Eu16, 0x006F, 0x0050, 0x006C, 0x0061, 0x0063, 0x0065, 0x0073, 0x0042, 0x0061,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_80BFB0927865: [u16; 75] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072,
    0x005C, 0x0043, 0x006F, 0x006D, 0x0044, 0x006C, 0x0067, 0x0033, 0x0032, 0x005C,
    0x004C, 0x0061, 0x0073, 0x0074, 0x0056, 0x0069, 0x0073, 0x0069, 0x0074, 0x0065,
    0x0064, 0x004D, 0x0052, 0x0055, 0x0000,
];
pub static RUSTCONV_WSTR_941B268AFB62: [u16; 17] = [
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x004F, 0x0070, 0x0065, 0x006E, 0x0044, 0x006C,
    0x0067, 0x0049, 0x006E, 0x0066, 0x006F, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B66F6C749323: [u16; 6] = [0x002Fu16, 0x003A, 0x003C, 0x003E, 0x007C, 0x0000];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_BBAEC67C90FF: [u16; 8] = [0x004Du16, 0x0052, 0x0055, 0x004C, 0x0069, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];
pub static RUSTCONV_WSTR_E065CE82047B: [u16; 108] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072,
    0x005C, 0x0044, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x005C, 0x004E,
    0x0061, 0x006D, 0x0065, 0x0053, 0x0070, 0x0061, 0x0063, 0x0065, 0x005C, 0x007B,
    0x0039, 0x0044, 0x0032, 0x0030, 0x0041, 0x0041, 0x0045, 0x0038, 0x002D, 0x0030,
    0x0036, 0x0032, 0x0035, 0x002D, 0x0034, 0x0034, 0x0042, 0x0030, 0x002D, 0x0039,
    0x0043, 0x0041, 0x0037, 0x002D, 0x0037, 0x0031, 0x0038, 0x0038, 0x0039, 0x0043,
    0x0032, 0x0032, 0x0035, 0x0034, 0x0044, 0x0039, 0x007D, 0x0000,
];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];
pub static RUSTCONV_WSTR_F3740E378771: [u16; 8] = [0x0050u16, 0x006C, 0x0061, 0x0063, 0x0065, 0x0025, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static LBSELCHSTRINGW: [::core::ffi::c_ushort; 27] = unsafe {
    ::core::mem::transmute::<[u8; 54], [::core::ffi::c_ushort; 27]>(
        *b"c\0o\0m\0m\0d\0l\0g\0_\0L\0B\0S\0e\0l\0C\0h\0a\0n\0g\0e\0d\0N\0o\0t\0i\0f\0y\0\0\0",
    )
};

pub static SHAREVISTRINGW: [::core::ffi::c_ushort; 23] = unsafe {
    ::core::mem::transmute::<[u8; 46], [::core::ffi::c_ushort; 23]>(
        *b"c\0o\0m\0m\0d\0l\0g\0_\0S\0h\0a\0r\0e\0V\0i\0o\0l\0a\0t\0i\0o\0n\0\0\0",
    )
};

pub static FILEOKSTRINGW: [::core::ffi::c_ushort; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
        *b"c\0o\0m\0m\0d\0l\0g\0_\0F\0i\0l\0e\0N\0a\0m\0e\0O\0K\0\0\0",
    )
};

pub static HELPMSGSTRINGW: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"c\0o\0m\0m\0d\0l\0g\0_\0h\0e\0l\0p\0\0\0",
    )
};

pub const TOOLBARCLASSNAMEW: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"T\0o\0o\0l\0b\0a\0r\0W\0i\0n\0d\0o\0w\x003\x002\0\0\0",
    )
};

pub const TOOLBARCLASSNAMEA: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"ToolbarWindow32\0") };

pub const CMDSTR_NEWFOLDERA: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"NewFolder\0") };

pub const CMDSTR_VIEWLISTA: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"ViewList\0") };

pub const CMDSTR_VIEWDETAILSA: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"ViewDetails\0") };

pub const CFSTR_SHELLIDLISTA: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"Shell IDList Array\0")
};

static mut s_hFileDialogHook: HHOOK = ::core::ptr::null::<HHOOK__>() as *mut HHOOK__;

static mut s_nFileDialogHookCount: LONG = 0 as LONG;

static mut s_ahwndTranslate: [HWND; 8] = [
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
    ::core::ptr::null::<HWND__>() as *mut HWND__,
];

static mut LookInInfosStr: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"LookInInfos\0") };

static mut MemDialogSize: SIZE = tagSIZE {
    cx: 0 as LONG,
    cy: 0 as LONG,
};

static mut s_subkey: [WCHAR; 72] = [
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut s_szAst: [WCHAR; 2] = ['*' as i32 as WCHAR, 0 as ::core::ffi::c_int as WCHAR];

static mut s_hComCtl32: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut s_pCreateMRUListW: CREATEMRULISTW = None;

static mut s_pAddMRUStringW: ADDMRUSTRINGW = None;

static mut s_pFindMRUStringW: FINDMRUSTRINGW = None;

static mut s_pEnumMRUListW: ENUMMRULISTW = None;

static mut s_pFreeMRUList: FREEMRULIST = None;

pub const UNIMPLEMENTED_FLAGS: u32 = 0x0200_0000 | 0x0010_0000 | 0x0000_8000 | 0x0001_0000;

#[repr(C)]
pub struct SFolder {
    pub m_iImageIndex: i32,
    pub hImgList: HIMAGELIST,
    pub m_iIndent: i32,
    pub pidlItem: LPITEMIDLIST,
}
pub type SFOLDER = SFolder;
pub type LPSFOLDER = *mut SFolder;

#[repr(C)]
pub struct tagLookInInfo {
    pub iMaxIndentation: i32,
    pub uSelectedItem: UINT,
}
pub type LookInInfos = tagLookInInfo;

pub const MAX_TRANSLATE: i32 = 8;

pub const XTEXTOFFSET: i32 = 3;

pub const LISTEND: i32 = -1;

pub const SEARCH_PIDL: i32 = 1;

pub const SEARCH_EXP: i32 = 2;

pub const ITEM_NOTFOUND: i32 = -1;

pub const WM_GETISHELLBROWSER: u32 = 0x0400 + 7;

pub const TBPLACES_CMDID_PLACE0: u32 = 0xa064;

pub const TBPLACES_CMDID_PLACE1: u32 = 0xa065;

pub const TBPLACES_CMDID_PLACE2: u32 = 0xa066;

pub const TBPLACES_CMDID_PLACE3: u32 = 0xa067;

pub const TBPLACES_CMDID_PLACE4: u32 = 0xa068;

pub type MRUStringCmpFnW = Option<unsafe extern "system" fn(lhs: LPCWSTR, rhs: LPCWSTR) -> INT>;

pub type MRUBinaryCmpFn = Option<unsafe extern "system" fn(lhs: LPCVOID, rhs: LPCVOID, length: DWORD) -> INT>;

#[repr(C)]
pub union tagMRUINFOW__u {
    pub string_cmpfn: MRUStringCmpFnW,
    pub binary_cmpfn: MRUBinaryCmpFn,
}

#[repr(C)]
pub struct tagMRUINFOW {
    pub cbSize: DWORD,
    pub uMax: UINT,
    pub fFlags: UINT,
    pub hKey: HKEY,
    pub lpszSubKey: LPCWSTR,
    pub u: tagMRUINFOW__u,
}
pub type MRUINFOW = tagMRUINFOW;
pub type LPMRUINFOW = *mut tagMRUINFOW;

pub const MRU_STRING: u32 = 0x0000;

pub const MRU_BINARY: u32 = 0x0001;

pub const MRU_CACHEWRITE: u32 = 0x0002;

pub type CREATEMRULISTW = Option<unsafe extern "system" fn(*const MRUINFOW) -> HANDLE>;

pub type ADDMRUSTRINGW = Option<unsafe extern "system" fn(HANDLE, LPCWSTR) -> INT>;

pub type FINDMRUSTRINGW = Option<unsafe extern "system" fn(HANDLE, LPCWSTR, LPINT) -> INT>;

pub type ENUMMRULISTW = Option<unsafe extern "system" fn(HANDLE, INT, LPVOID, DWORD) -> INT>;

pub type FREEMRULIST = Option<unsafe extern "system" fn(HANDLE)>;

unsafe extern "C" fn FILEDLG95_AddRemoveTranslate(hwndOld: HWND, hwndNew: HWND) {
    let mut i: LONG;
    i = 0;
    while i < MAX_TRANSLATE {
        if s_ahwndTranslate[i as usize] == hwndOld {
            s_ahwndTranslate[i as usize] = hwndNew;
            break;
        }
        i += 1;
    }
}

unsafe extern "C" fn FILEDLG95_DoTranslate(i: LONG, hwndFocus: HWND, pMsg: LPMSG) -> BOOL {
    let mut fodInfos: *mut FileOpenDlgInfos = core::ptr::null_mut();
    let mut hwndView: HWND = core::ptr::null_mut();

    if s_ahwndTranslate[i as usize].is_null() {
        return (FALSE) as BOOL;
    }

    fodInfos = get_filedlg_infoptr(s_ahwndTranslate[i as usize]);
    if fodInfos.is_null() {
        return (FALSE) as BOOL;
    }

    hwndView = (*fodInfos).ShellInfos.hwndView;
    if hwndView == hwndFocus || IsChild(hwndView, hwndFocus) != 0 {
        IShellView_TranslateAccelerator((*fodInfos).Shell.FOIShellView, pMsg);
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "system" fn FILEDLG95_TranslateMsgProc(nCode: INT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut pMsg: LPMSG;
    if nCode < 0 {
        return CallNextHookEx(s_hFileDialogHook, nCode, wParam, lParam);
    }
    if nCode != (MSGF_DIALOGBOX as INT) {
        return 0;
    }
    pMsg = lParam as LPMSG;
    if WM_KEYFIRST <= (*pMsg).message && (*pMsg).message <= WM_KEYLAST {
        let mut i: LONG;
        let hwndFocus: HWND = GetFocus();
        EnterCriticalSection(core::ptr::addr_of_mut!(COMDLG32_OpenFileLock));
        i = 0;
        while i < MAX_TRANSLATE {
            if FILEDLG95_DoTranslate(i, hwndFocus, pMsg) != 0 {
                break;
            }
            i += 1;
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(COMDLG32_OpenFileLock));
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn get_filedlg_infoptr(hwnd: HWND) -> *mut FileOpenDlgInfos {
    return GetPropW(hwnd, RUSTCONV_WSTR_941B268AFB62.as_ptr()) as *mut FileOpenDlgInfos;
}

unsafe extern "C" fn is_dialog_hooked(info: *const FileOpenDlgInfos) -> BOOL {
    return (((*(*info).ofnInfos).Flags & OFN_ENABLEHOOK as DWORD) != 0
        && core::ptr::addr_of!((*(*info).ofnInfos).lpfnHook).read_unaligned().is_some()) as BOOL;
}

unsafe extern "C" fn filedialog_is_readonly_hidden(info: *const FileOpenDlgInfos) -> BOOL {
    return ((((*(*info).ofnInfos).Flags & OFN_HIDEREADONLY as DWORD) != 0)
        || (((*info).DlgInfos.dwDlgProp & FODPROP_SAVEDLG as DWORD) != 0)) as BOOL;
}

unsafe extern "C" fn get_config_key_as_dword(hkey: HKEY, name: *const WCHAR, value: *mut DWORD) -> BOOL {
    let mut type_: DWORD = 0;
    let mut data: DWORD = 0;
    let mut size: DWORD = 0;

    size = core::mem::size_of::<DWORD>() as DWORD;
    if !hkey.is_null()
        && RegQueryValueExW(
            hkey,
            name as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            core::ptr::addr_of_mut!(data) as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) == 0
    {
        *value = data;
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_config_key_dword(hkey: HKEY, name: *const WCHAR, value: *mut DWORD) -> BOOL {
    let mut type_0: DWORD = 0;
    let mut data: DWORD = 0;
    let mut size: DWORD = 0;
    size = core::mem::size_of::<DWORD>() as DWORD;
    if !hkey.is_null()
        && RegQueryValueExW(
            hkey,
            name as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_0),
            core::ptr::addr_of_mut!(data) as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) == 0
        && type_0 == REG_DWORD as DWORD
    {
        *value = data;
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_config_key_string(hkey: HKEY, name: *const WCHAR, value: *mut *mut WCHAR) -> BOOL {
    let mut type_0: DWORD = 0;
    let mut size: DWORD = 0;
    let mut str: *mut WCHAR = core::ptr::null_mut();
    if RegQueryValueExW(hkey, name as LPCWSTR, core::ptr::null_mut(), core::ptr::addr_of_mut!(type_0), core::ptr::null_mut(), core::ptr::addr_of_mut!(size)) != 0 {
        return (FALSE) as BOOL;
    }
    if type_0 != REG_SZ && type_0 != REG_EXPAND_SZ {
        return (FALSE) as BOOL;
    }

    str = heap_alloc((size as SIZE_T) as _) as *mut WCHAR;
    if RegQueryValueExW(hkey, name as LPCWSTR, core::ptr::null_mut(), core::ptr::addr_of_mut!(type_0), str as LPBYTE, core::ptr::addr_of_mut!(size)) != 0 {
        heap_free(str as LPVOID);
        return (FALSE) as BOOL;
    }

    *value = str;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn is_places_bar_enabled(fodInfos: *const FileOpenDlgInfos) -> BOOL {
    let mut value: DWORD;
    let mut hkey: HKEY;

    if (*(*fodInfos).ofnInfos).lStructSize as usize != ::core::mem::size_of::<tagOFNW>() as usize
        || ((*(*fodInfos).ofnInfos).FlagsEx & OFN_EX_NOPLACESBAR) != 0
        || ((*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER) == 0
    {
        return (FALSE) as BOOL;
    }

    hkey = ::core::ptr::null_mut::<HKEY__>();
    if RegOpenKeyA(
        HKEY_CURRENT_USER,
        b"Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Comdlg32\0".as_ptr() as LPCSTR,
        &raw mut hkey,
    ) != 0
    {
        return (TRUE) as BOOL;
    }

    value = 0;
    get_config_key_as_dword(hkey, RUSTCONV_WSTR_4C2FA4329645.as_ptr(), &raw mut value);
    RegCloseKey(hkey);
    return (value == 0) as BOOL;
}

unsafe extern "C" fn filedlg_collect_places_pidls(fodInfos: *mut FileOpenDlgInfos) {
    static default_places: [::core::ffi::c_int; 5] = [
        (CSIDL_RECENT as i32),
        (CSIDL_DESKTOP as i32),
        (CSIDL_MYDOCUMENTS as i32),
        (CSIDL_DRIVES as i32),
        (CSIDL_NETWORK as i32),
    ];
    let mut i: ::core::ffi::c_uint;
    let mut hkey: HKEY = ::core::ptr::null_mut::<HKEY__>();

    if RegOpenKeyA(
        HKEY_CURRENT_USER,
        b"Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Comdlg32\\Placesbar\0".as_ptr()
            as LPCSTR,
        core::ptr::addr_of_mut!(hkey),
    ) == 0
    {
        i = 0 as ::core::ffi::c_uint;
        while (i as usize) < ARRAY_SIZE!((*fodInfos).places) as usize {
            let mut nameW: [WCHAR; 8] = [0; 8];
            let mut value: DWORD = 0;
            let mut hr: HRESULT = 0;
            let mut str: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

            swprintf(
                core::ptr::addr_of_mut!(nameW) as *mut WCHAR,
                (ARRAY_SIZE!(nameW)) as _,
                RUSTCONV_WSTR_F3740E378771.as_ptr(),
                i,
            );
            if get_config_key_dword(
                hkey,
                core::ptr::addr_of_mut!(nameW) as *mut WCHAR,
                core::ptr::addr_of_mut!(value),
            ) != 0
            {
                hr = SHGetSpecialFolderLocation(
                    ::core::ptr::null_mut::<HWND__>(),
                    value as ::core::ffi::c_int,
                    (core::ptr::addr_of_mut!((*fodInfos).places) as *mut LPITEMIDLIST)
                        .offset(i as isize) as *mut PIDLIST_ABSOLUTE,
                );
                if hr < 0 {
                    WARN!(
                        b"Unrecognized special folder %lu.\n\0".as_ptr() as *const ::core::ffi::c_char,
                        value
                    );
                }
            } else if get_config_key_string(
                hkey,
                core::ptr::addr_of_mut!(nameW) as *mut WCHAR,
                core::ptr::addr_of_mut!(str),
            ) != 0
            {
                hr = SHParseDisplayName(
                    str as PCWSTR,
                    ::core::ptr::null_mut::<IBindCtx>(),
                    (core::ptr::addr_of_mut!((*fodInfos).places) as *mut LPITEMIDLIST)
                        .offset(i as isize) as *mut PIDLIST_ABSOLUTE,
                    0 as SFGAOF,
                    ::core::ptr::null_mut::<SFGAOF>(),
                );
                if hr < 0 {
                    WARN!(
                        b"Failed to parse custom places location, %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
                        debugstr_w(str)
                    );
                }
                heap_free(str as *mut ::core::ffi::c_void);
            }
            i = i.wrapping_add(1);
        }

        /* FIXME: eliminate duplicates. */

        RegCloseKey(hkey);
        return;
    }

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(default_places) as usize {
        SHGetSpecialFolderLocation(
            ::core::ptr::null_mut::<HWND__>(),
            default_places[i as usize],
            (core::ptr::addr_of_mut!((*fodInfos).places) as *mut LPITEMIDLIST)
                .offset(i as isize) as *mut PIDLIST_ABSOLUTE,
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn GetFileName95(mut fodInfos: *mut FileOpenDlgInfos) -> BOOL {
    let mut lRes: LRESULT = 0;
    let mut template: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut hRes: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
    let mut hDlgTmpl: HANDLE = core::ptr::null_mut();
    let mut templateid: WORD = 0;
    /* test for missing functionality */
    if ((*(*fodInfos).ofnInfos).Flags & (UNIMPLEMENTED_FLAGS as DWORD)) != 0 {
        WINE_FIXME!("Flags 0x%08lx not yet implemented\n", (*(*fodInfos).ofnInfos).Flags & (0x2000000 as ::core::ffi::c_int | 0x100000 as ::core::ffi::c_int | 0x8000 as ::core::ffi::c_int | 0x10000 as ::core::ffi::c_int) as DWORD);
    }

    /* Create the dialog from a template */
    if is_places_bar_enabled(fodInfos) != 0 {
        templateid = NEWFILEOPENV2ORD as WORD;
    } else {
        templateid = NEWFILEOPENORD as WORD;
    }

    hRes = FindResourceW(
        COMDLG32_hInstance as HMODULE,
        MAKEINTRESOURCEW!(templateid) as LPCWSTR,
        RT_DIALOG as LPCWSTR,
    );
    if hRes.is_null() {
        COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
        return (FALSE) as BOOL;
    }
    hDlgTmpl = LoadResource(COMDLG32_hInstance, hRes) as HANDLE;
    if hDlgTmpl.is_null() || {
        template = LockResource(hDlgTmpl as HGLOBAL) as *mut ::core::ffi::c_void;
        template.is_null()
    } {
        COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
        return (FALSE) as BOOL;
    }

    /* msdn: explorer style dialogs permit sizing by default.
     * The OFN_ENABLESIZING flag is only needed when a hook or
     * custom template is provided */
    if ((*(*fodInfos).ofnInfos).Flags & (OFN_EXPLORER as DWORD)) != 0
        && ((*(*fodInfos).ofnInfos).Flags
            & ((OFN_ENABLEHOOK as DWORD)
                | (OFN_ENABLETEMPLATE as DWORD)
                | (OFN_ENABLETEMPLATEHANDLE as DWORD))
            == 0)
    {
        (*(*fodInfos).ofnInfos).Flags |= OFN_ENABLESIZING as DWORD;
    }

    if ((*(*fodInfos).ofnInfos).Flags & (OFN_ENABLESIZING as DWORD)) != 0 {
        (*fodInfos).sizedlg.cy = 0 as LONG;
        (*fodInfos).sizedlg.cx = (*fodInfos).sizedlg.cy;
        (*fodInfos).initial_size.y = 0 as LONG;
        (*fodInfos).initial_size.x = (*fodInfos).initial_size.y;
    }

    /* old style hook messages */
    if is_dialog_hooked(fodInfos) != 0 {
        (*fodInfos).HookMsg.fileokstring =
            RegisterWindowMessageW(FILEOKSTRINGW.as_ptr() as LPCWSTR);
        (*fodInfos).HookMsg.lbselchstring =
            RegisterWindowMessageW(LBSELCHSTRINGW.as_ptr() as LPCWSTR);
        (*fodInfos).HookMsg.helpmsgstring =
            RegisterWindowMessageW(HELPMSGSTRINGW.as_ptr() as LPCWSTR);
        (*fodInfos).HookMsg.sharevistring =
            RegisterWindowMessageW(SHAREVISTRINGW.as_ptr() as LPCWSTR);
    }

    if (*fodInfos).unicode != 0 {
        lRes = DialogBoxIndirectParamW(
            COMDLG32_hInstance,
            template as LPCDLGTEMPLATE,
            (*(*fodInfos).ofnInfos).hwndOwner,
            Some(FileOpenDlgProc95),
            fodInfos as LPARAM,
        ) as LRESULT;
    } else {
        lRes = DialogBoxIndirectParamA(
            COMDLG32_hInstance,
            template as LPCDLGTEMPLATE,
            (*(*fodInfos).ofnInfos).hwndOwner,
            Some(FileOpenDlgProc95),
            fodInfos as LPARAM,
        ) as LRESULT;
    }
    if (*fodInfos).ole_initialized != 0 {
        OleUninitialize();
    }

    /* Unable to create the dialog */
    if lRes == -(1 as LRESULT) {
        return (FALSE) as BOOL;
    }

    return lRes as BOOL;
}

// Allocator: wine-11.x moved filedlg.c from heap_* to malloc/free. This file stays on
// heap_* throughout, the bought wine-11.19 bodies included, because defext, initdir and the
// look-in folders are allocated in one function and freed in another: mixing the two families
// frees a HeapAlloc block with msvcrt free (or the reverse).
unsafe extern "C" fn heap_strdupAtoW(str: *const ::core::ffi::c_char) -> *mut WCHAR {
    let mut ret: *mut WCHAR;
    let mut len: INT;
    if str.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    len = MultiByteToWideChar(CP_ACP, 0, str as LPCSTR, -1, core::ptr::null_mut(), 0) as INT;
    ret = heap_alloc(((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as *mut WCHAR;
    MultiByteToWideChar(CP_ACP, 0, str as LPCSTR, -1, ret as LPWSTR, len as ::core::ffi::c_int);
    return ret;
}

unsafe extern "C" fn init_filedlg_infoW(ofn: *mut OPENFILENAMEW, info: *mut FileOpenDlgInfos) {
    let mut icc: INITCOMMONCONTROLSEX = tagINITCOMMONCONTROLSEX {
        dwSize: 0,
        dwICC: 0,
    };

    /* Initialize ComboBoxEx32 */
    icc.dwSize = core::mem::size_of::<INITCOMMONCONTROLSEX>() as DWORD;
    icc.dwICC = ICC_USEREX_CLASSES as DWORD;
    InitCommonControlsEx(core::ptr::addr_of_mut!(icc));

    /* Initialize CommDlgExtendedError() */
    COMDLG32_SetCommDlgExtendedError(0);

    memset(
        info as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<FileOpenDlgInfos>() as usize,
    );

    /* Pass in the original ofn */
    (*info).ofnInfos = ofn as LPOPENFILENAMEW;

    (*info).title = (*ofn).lpstrTitle;
    if !(*ofn).lpstrDefExt.is_null() {
        let mut cchExt: INT = lstrlenW((*ofn).lpstrDefExt) as INT;
        let mut pszExt: LPWSTR = heap_alloc(
            (((cchExt as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        lstrcpyW(pszExt, (*ofn).lpstrDefExt);
        (*info).defext = pszExt as LPCWSTR;
    }
    (*info).filter = (*ofn).lpstrFilter;
    (*info).customfilter = (*ofn).lpstrCustomFilter as LPCWSTR;

    if !(*ofn).lpstrFile.is_null() {
        (*info).filename = heap_alloc(
            (((*ofn).nMaxFile as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        lstrcpynW(
            (*info).filename,
            (*ofn).lpstrFile as LPCWSTR,
            (*ofn).nMaxFile as ::core::ffi::c_int,
        );
    }

    if !(*ofn).lpstrInitialDir.is_null() {
        let mut len: DWORD = ExpandEnvironmentStringsW(
            (*ofn).lpstrInitialDir,
            core::ptr::null_mut::<WCHAR>(),
            0 as DWORD,
        );
        if len != 0 {
            (*info).initdir = heap_alloc(
                ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
            ) as LPWSTR;
            ExpandEnvironmentStringsW((*ofn).lpstrInitialDir, (*info).initdir, len);
        }
    }

    (*info).unicode = TRUE as BOOL;
}

unsafe extern "C" fn init_filedlg_infoA(ofn: *mut OPENFILENAMEA, info: *mut FileOpenDlgInfos) {
    let mut ofnW: OPENFILENAMEW = *(ofn as *mut OPENFILENAMEW);
    let mut len: ::core::ffi::c_int = 0;
    ofnW.lpstrInitialDir =
        heap_strdupAtoW((*ofn).lpstrInitialDir as *const ::core::ffi::c_char) as LPCWSTR;
    ofnW.lpstrDefExt =
        heap_strdupAtoW((*ofn).lpstrDefExt as *const ::core::ffi::c_char) as LPCWSTR;
    ofnW.lpstrTitle =
        heap_strdupAtoW((*ofn).lpstrTitle as *const ::core::ffi::c_char) as LPCWSTR;
    if !(*ofn).lpstrFile.is_null() {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*ofn).lpstrFile as LPCSTR,
            (*ofn).nMaxFile as ::core::ffi::c_int,
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        ofnW.lpstrFile = heap_alloc(
            ((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*ofn).lpstrFile as LPCSTR,
            (*ofn).nMaxFile as ::core::ffi::c_int,
            ofnW.lpstrFile,
            len,
        );
        ofnW.nMaxFile = len as DWORD;
    }
    if !(*ofn).lpstrFilter.is_null() {
        let mut s: LPCSTR = ::core::ptr::null::<CHAR>();
        let mut n: ::core::ffi::c_int = 0;

        /* filter is a list...  title\0ext\0......\0\0 */
        s = (*ofn).lpstrFilter;
        while *s != 0 {
            s = s
                .offset(strlen(s as *const ::core::ffi::c_char) as isize)
                .offset(1 as isize);
        }
        s = s.offset(1);
        n = s.offset_from((*ofn).lpstrFilter) as ::core::ffi::c_longlong as ::core::ffi::c_int;
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*ofn).lpstrFilter,
            n,
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        ofnW.lpstrFilter = heap_alloc(
            ((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPCWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*ofn).lpstrFilter,
            n,
            ofnW.lpstrFilter as LPWSTR,
            len,
        );
    }

    /* convert lpstrCustomFilter */
    if !(*ofn).lpstrCustomFilter.is_null() {
        let mut n_0: ::core::ffi::c_int = 0;
        let mut len_0: ::core::ffi::c_int = 0;
        let mut s_0: LPCSTR = ::core::ptr::null::<CHAR>();

        /* customfilter contains a pair of strings...  title\0ext\0 */
        s_0 = (*ofn).lpstrCustomFilter as LPCSTR;
        if *s_0 != 0 {
            s_0 = s_0
                .offset(strlen(s_0 as *const ::core::ffi::c_char) as isize)
                .offset(1 as isize);
        }
        if *s_0 != 0 {
            s_0 = s_0
                .offset(strlen(s_0 as *const ::core::ffi::c_char) as isize)
                .offset(1 as isize);
        }
        n_0 = s_0.offset_from((*ofn).lpstrCustomFilter) as ::core::ffi::c_longlong
            as ::core::ffi::c_int;
        len_0 = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*ofn).lpstrCustomFilter as LPCSTR,
            n_0,
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        ofnW.lpstrCustomFilter = heap_alloc(
            ((len_0 as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*ofn).lpstrCustomFilter as LPCSTR,
            n_0,
            ofnW.lpstrCustomFilter,
            len_0,
        );
    }

    init_filedlg_infoW(&raw mut ofnW, info);

    /* fixup A-specific fields */
    (*info).ofnInfos = ofn as *mut OPENFILENAMEW as LPOPENFILENAMEW;
    (*info).unicode = FALSE as BOOL;

    /* free what was duplicated */
    heap_free(ofnW.lpstrInitialDir as *mut ::core::ffi::c_void);
    heap_free(ofnW.lpstrFile as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn GetFileDialog95(mut info: *mut FileOpenDlgInfos, mut dlg_type: UINT) -> BOOL {
    let mut current_dir: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: BOOL = 0;
    if ((*(*info).ofnInfos).Flags & (OFN_NOCHANGEDIR as DWORD)) != 0 {
        current_dir = heap_alloc(
            ((MAX_PATH as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as *mut WCHAR;
        GetCurrentDirectoryW(MAX_PATH as DWORD, current_dir as LPWSTR);
    }
    match dlg_type {
        OPEN_DIALOG => {
            ret = GetFileName95(info);
        }
        SAVE_DIALOG => {
            (*info).DlgInfos.dwDlgProp |= (FODPROP_SAVEDLG as DWORD);
            ret = GetFileName95(info);
        }
        _ => {
            ret = (FALSE as BOOL);
        }
    }
    if ret != 0
        && !(*(*info).ofnInfos).lpstrFile.is_null()
        && !(*(*info).ofnInfos).lpstrFileTitle.is_null()
    {
        if (*info).unicode != 0 {
            let mut ofn: LPOPENFILENAMEW = (*info).ofnInfos;
            let mut file_title: *mut WCHAR =
                PathFindFileNameW((*ofn).lpstrFile as LPCWSTR) as *mut WCHAR;
            lstrcpynW(
                (*ofn).lpstrFileTitle,
                file_title as LPCWSTR,
                (*ofn).nMaxFileTitle as ::core::ffi::c_int,
            );
        } else {
            let mut ofn_0: LPOPENFILENAMEA = (*info).ofnInfos as LPOPENFILENAMEA;
            let mut file_title_0: *mut ::core::ffi::c_char =
                PathFindFileNameA((*ofn_0).lpstrFile as LPCSTR) as *mut ::core::ffi::c_char;
            lstrcpynA(
                (*ofn_0).lpstrFileTitle,
                file_title_0 as LPCSTR,
                (*ofn_0).nMaxFileTitle as ::core::ffi::c_int,
            );
        }
    }
    if !current_dir.is_null() {
        SetCurrentDirectoryW(current_dir as LPCWSTR);
        heap_free(current_dir as *mut ::core::ffi::c_void);
    }
    if (*info).unicode == 0 {
        heap_free((*info).defext as *mut ::core::ffi::c_void);
        heap_free((*info).title as *mut ::core::ffi::c_void);
        heap_free((*info).filter as *mut ::core::ffi::c_void);
        heap_free((*info).customfilter as *mut ::core::ffi::c_void);
    } else {
        heap_free((*info).defext as *mut ::core::ffi::c_void);
    }
    heap_free((*info).filename as *mut ::core::ffi::c_void);
    heap_free((*info).initdir as *mut ::core::ffi::c_void);
    i = (0 as ::core::ffi::c_uint);
    while (i as usize) < (ARRAY_SIZE!((*info).places) as usize) {
        ILFree((*info).places[i as usize]);
        i = i.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn COMDLG32_GetDisplayNameOf(
    mut pidl: LPCITEMIDLIST,
    mut pwszPath: LPWSTR,
) -> BOOL {
    let mut psfDesktop: LPSHELLFOLDER = core::ptr::null_mut::<IShellFolder>();
    let mut strret: STRRET = _STRRET {
        uType: 0,
        __bindgen_anon_1: _STRRET__bindgen_ty_1 { pOleStr: core::ptr::null_mut::<WCHAR>(),
        },
    };
    if (SHGetDesktopFolder(core::ptr::addr_of_mut!(psfDesktop)) < 0) {
        return (FALSE) as BOOL;
    }
    if (IShellFolder_GetDisplayNameOf(
        psfDesktop as *mut IShellFolder,
        pidl as PCUITEMID_CHILD,
        SHGDN_FORPARSING as SHGDNF,
        core::ptr::addr_of_mut!(strret),
    ) < 0)
    {
        IShellFolder_Release(psfDesktop as *mut IShellFolder);
        return (FALSE) as BOOL;
    }
    IShellFolder_Release(psfDesktop as *mut IShellFolder);
    return (StrRetToBufW(
        core::ptr::addr_of_mut!(strret),
        pidl,
        pwszPath,
        MAX_PATH as UINT,
    ) >= 0) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn COMDLG32_GetCanonicalPath(
    pidlAbsCurrent: PCIDLIST_ABSOLUTE,
    lpstrFile: LPWSTR,
    lpstrPathAndFile: LPWSTR,
) {
    let mut lpstrTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    /* Get the current directory name */
    if COMDLG32_GetDisplayNameOf(pidlAbsCurrent as LPCITEMIDLIST, lpstrPathAndFile) == 0 {
        /* last fallback */
        GetCurrentDirectoryW(MAX_PATH as DWORD, lpstrPathAndFile);
    }
    PathAddBackslashW(lpstrPathAndFile);

    /* if the user specified a fully qualified path use it */
    if PathIsRelativeW(lpstrFile as LPCWSTR) != 0 {
        lstrcatW(lpstrPathAndFile, lpstrFile as LPCWSTR);
    } else {
        /* does the path have a drive letter? */
        if PathGetDriveNumberW(lpstrFile as LPCWSTR) == -(1) {
            lstrcpyW(
                lpstrPathAndFile.add(2 as usize),
                lpstrFile as LPCWSTR,
            );
        } else {
            lstrcpyW(lpstrPathAndFile, lpstrFile as LPCWSTR);
        }
    }

    /* resolve "." and ".." */
    PathCanonicalizeW(
        core::ptr::addr_of_mut!(lpstrTemp) as *mut WCHAR as LPWSTR,
        lpstrPathAndFile as LPCWSTR,
    );
    lstrcpyW(
        lpstrPathAndFile,
        core::ptr::addr_of_mut!(lpstrTemp) as *mut WCHAR as LPCWSTR,
    );

    TRACE!(
        "current directory=%s, file=%s\n",
        debugstr_w(lpstrPathAndFile as *const WCHAR),
        debugstr_w(lpstrFile as *const WCHAR)
    );
    TRACE!("canon=%s\n", debugstr_w(lpstrPathAndFile as *const WCHAR));
}
#[no_mangle]
pub unsafe extern "C" fn COMDLG32_SplitFileNames(
    lpstrEdit: LPWSTR,
    nStrLen: UINT,
    lpstrFileList: *mut LPWSTR,
    sizeUsed: *mut UINT,
) -> ::core::ffi::c_int {
    let mut nStrCharCount: UINT = 0 as UINT; /* index in src buffer */
    let mut nFileIndex: UINT = 0 as UINT; /* index in dest buffer */
    let mut nFileCount: UINT = 0 as UINT; /* number of files */

    /* we might get single filename without any '"',
     * so we need nStrLen + terminating \0 + end-of-list \0 */
    *lpstrFileList = heap_alloc(
        ((nStrLen.wrapping_add(2 as UINT) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as LPWSTR;
    *sizeUsed = 0 as UINT;

    /* build delimited file list from filenames */
    while nStrCharCount <= nStrLen {
        if *lpstrEdit.offset(nStrCharCount as isize) == '"' as WCHAR {
            nStrCharCount = nStrCharCount.wrapping_add(1);
            while nStrCharCount <= nStrLen
                && *lpstrEdit.offset(nStrCharCount as isize) != '"' as WCHAR
            {
                let fresh18 = nFileIndex;
                nFileIndex = nFileIndex.wrapping_add(1);
                *(*lpstrFileList).offset(fresh18 as isize) =
                    *lpstrEdit.offset(nStrCharCount as isize);
                nStrCharCount = nStrCharCount.wrapping_add(1);
            }
            let fresh19 = nFileIndex;
            nFileIndex = nFileIndex.wrapping_add(1);
            *(*lpstrFileList).offset(fresh19 as isize) = 0 as WCHAR;
            nFileCount = nFileCount.wrapping_add(1);
        }
        nStrCharCount = nStrCharCount.wrapping_add(1);
    }

    /* single, unquoted string */
    if nStrLen > 0 as UINT && nFileIndex == 0 as UINT {
        lstrcpyW(*lpstrFileList, lpstrEdit as LPCWSTR);
        nFileIndex = (lstrlenW(lpstrEdit as LPCWSTR)
            + 1 as ::core::ffi::c_int) as UINT;
        nFileCount = 1 as UINT;
    }

    /* trailing \0 */
    let fresh20 = nFileIndex;
    nFileIndex = nFileIndex.wrapping_add(1);
    *(*lpstrFileList).offset(fresh20 as isize) = '\0' as WCHAR;

    *sizeUsed = nFileIndex;
    return nFileCount as ::core::ffi::c_int;
}

unsafe extern "C" fn ArrangeCtrlPositions(mut hwndChildDlg: HWND, mut hwndParentDlg: HWND, mut hide_help: BOOL) {
    let mut hwndChild: HWND = core::ptr::null_mut();
    let mut hwndStc32: HWND = core::ptr::null_mut();
    let mut rectParent: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut rectChild: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut rectStc32: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut help_fixup: INT = 0;
    let mut chgx: ::core::ffi::c_int;
    let mut chgy: ::core::ffi::c_int;

    if hide_help != 0 {
        let mut rectHelp: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut rectCancel: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(
            GetDlgItem(hwndParentDlg, (pshHelp as i32)),
            core::ptr::addr_of_mut!(rectHelp),
        );
        GetWindowRect(
            GetDlgItem(hwndParentDlg, (IDCANCEL as i32)),
            core::ptr::addr_of_mut!(rectCancel),
        );
        help_fixup = (rectHelp.bottom - rectCancel.bottom) as INT;
    }

    GetClientRect(hwndParentDlg, core::ptr::addr_of_mut!(rectParent));

    rectParent.bottom -= help_fixup as LONG;

    hwndStc32 = GetDlgItem(hwndChildDlg, (stc32 as i32));
    if !hwndStc32.is_null() {
        GetWindowRect(hwndStc32, core::ptr::addr_of_mut!(rectStc32));
        MapWindowPoints(
            core::ptr::null_mut(),
            hwndChildDlg,
            core::ptr::addr_of_mut!(rectStc32) as LPPOINT,
            2,
        );

        SetWindowPos(
            hwndStc32,
            core::ptr::null_mut(),
            0,
            0,
            rectParent.right,
            rectParent.bottom,
            SWP_NOMOVE | SWP_NOZORDER,
        );
    } else {
        SetRectEmpty(core::ptr::addr_of_mut!(rectStc32));
    }

    hwndChild = GetWindow(hwndChildDlg, GW_CHILD);
    while !hwndChild.is_null() {
        if hwndChild != hwndStc32 {
            GetWindowRect(hwndChild, core::ptr::addr_of_mut!(rectChild));
            MapWindowPoints(
                core::ptr::null_mut(),
                hwndChildDlg,
                core::ptr::addr_of_mut!(rectChild) as LPPOINT,
                2,
            );

            if !hwndStc32.is_null() && rectChild.left > rectStc32.right {
                rectChild.left += rectParent.right;
                rectChild.left -= rectStc32.right;
            }
            if rectChild.top >= rectStc32.bottom {
                rectChild.top += rectParent.bottom;
                rectChild.top -= rectStc32.bottom - rectStc32.top;
            }

            SetWindowPos(
                hwndChild,
                core::ptr::null_mut(),
                rectChild.left,
                rectChild.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER,
            );
        }
        hwndChild = GetWindow(hwndChild, GW_HWNDNEXT);
    }

    hwndChild = GetWindow(hwndParentDlg, GW_CHILD);
    while !hwndChild.is_null() {
        if hwndChild != hwndChildDlg {
            GetWindowRect(hwndChild, core::ptr::addr_of_mut!(rectChild));
            MapWindowPoints(
                core::ptr::null_mut(),
                hwndParentDlg,
                core::ptr::addr_of_mut!(rectChild) as LPPOINT,
                2,
            );

            rectChild.left += rectStc32.left;
            rectChild.top += rectStc32.top;

            SetWindowPos(
                hwndChild,
                core::ptr::null_mut(),
                rectChild.left,
                rectChild.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER,
            );
        }
        hwndChild = GetWindow(hwndChild, GW_HWNDNEXT);
    }

    GetClientRect(hwndParentDlg, core::ptr::addr_of_mut!(rectParent));
    GetClientRect(hwndChildDlg, core::ptr::addr_of_mut!(rectChild));

    if !hwndStc32.is_null() {
        if rectParent.right > rectStc32.right - rectStc32.left {
            chgx = (rectChild.right - (rectStc32.right - rectStc32.left)) as ::core::ffi::c_int;
        } else {
            chgx = (rectChild.right - rectParent.right) as ::core::ffi::c_int;
        }
        if rectParent.bottom > rectStc32.bottom - rectStc32.top {
            chgy = (rectChild.bottom - (rectStc32.bottom - rectStc32.top) - help_fixup as LONG)
                as ::core::ffi::c_int;
        } else {
            chgy = (rectChild.bottom - rectParent.bottom) as ::core::ffi::c_int;
        }
    } else {
        chgx = 0;
        chgy = (rectChild.bottom - help_fixup as LONG) as ::core::ffi::c_int;
    }

    GetWindowRect(hwndParentDlg, core::ptr::addr_of_mut!(rectParent));
    SetWindowPos(
        hwndParentDlg,
        core::ptr::null_mut(),
        0,
        0,
        rectParent.right - rectParent.left + chgx as LONG,
        rectParent.bottom - rectParent.top + chgy as LONG,
        SWP_NOMOVE | SWP_NOZORDER,
    );
}

unsafe extern "system" fn FileOpenDlgProcUserTemplate(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    match uMsg {
        WM_INITDIALOG => return TRUE as INT_PTR,
        _ => {}
    }
    return FALSE as INT_PTR;
}

unsafe extern "C" fn CreateTemplateDialog(
    mut fodInfos: *mut FileOpenDlgInfos,
    mut hwnd: HWND,
) -> HWND {
    let mut template: LPCVOID = core::ptr::null::<core::ffi::c_void>();
    let mut hRes: HRSRC = core::ptr::null_mut::<HRSRC__>();
    let mut hDlgTmpl: HANDLE = core::ptr::null_mut();
    let mut hChildDlg: HWND = core::ptr::null_mut();
    if (*(*fodInfos).ofnInfos).Flags & (OFN_ENABLETEMPLATE | OFN_ENABLETEMPLATEHANDLE) as DWORD != 0
    {
        let mut hinst: HINSTANCE = core::ptr::null_mut::<HINSTANCE__>();
        if (*(*fodInfos).ofnInfos).Flags & OFN_ENABLETEMPLATEHANDLE as DWORD != 0 {
            hinst = COMDLG32_hInstance;
            template = LockResource((*(*fodInfos).ofnInfos).hInstance as HGLOBAL) as LPCVOID;
            if template.is_null() {
                COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
                return core::ptr::null_mut::<HWND__>();
            }
        } else {
            hinst = (*(*fodInfos).ofnInfos).hInstance;
            if (*fodInfos).unicode != 0 {
                let mut ofn: LPOPENFILENAMEW = (*fodInfos).ofnInfos;
                hRes = FindResourceW(
                    hinst as HMODULE,
                    (*ofn).lpTemplateName,
                    RT_DIALOG as LPWSTR as LPCWSTR,
                );
            } else {
                let mut ofn_0: LPOPENFILENAMEA = (*fodInfos).ofnInfos as LPOPENFILENAMEA;
                hRes = FindResourceA(
                    hinst as HMODULE,
                    (*ofn_0).lpTemplateName,
                    RT_DIALOG as LPSTR as LPCSTR,
                );
            }
            if hRes.is_null() {
                COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
                return core::ptr::null_mut::<HWND__>();
            }
            hDlgTmpl = LoadResource(hinst, hRes) as HANDLE;
            if hDlgTmpl.is_null() || {
                template = LockResource(hDlgTmpl as HGLOBAL) as LPCVOID;
                template.is_null()
            } {
                COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
                return core::ptr::null_mut::<HWND__>();
            }
        }
        if (*fodInfos).unicode != 0 {
            hChildDlg = CreateDialogIndirectParamW(
                hinst,
                template as LPCDLGTEMPLATE,
                hwnd,
                if is_dialog_hooked(fodInfos) != 0 {
                    core::mem::transmute::<LPOFNHOOKPROC, DLGPROC>(
                        (*(*fodInfos).ofnInfos).lpfnHook,
                    )
                } else {
                    Some(
                        FileOpenDlgProcUserTemplate,
                    )
                },
                (*fodInfos).ofnInfos as LPARAM,
            );
        } else {
            hChildDlg = CreateDialogIndirectParamA(
                hinst,
                template as LPCDLGTEMPLATE,
                hwnd,
                if is_dialog_hooked(fodInfos) != 0 {
                    core::mem::transmute::<LPOFNHOOKPROC, DLGPROC>(
                        (*(*fodInfos).ofnInfos).lpfnHook,
                    )
                } else {
                    Some(
                        FileOpenDlgProcUserTemplate,
                    )
                },
                (*fodInfos).ofnInfos as LPARAM,
            );
        }
        return hChildDlg;
    } else if is_dialog_hooked(fodInfos) != 0 {
        let mut rectHwnd: RECT = tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut temp: C2RustUnnamed_24 = C2RustUnnamed_24 {
            tmplate: DLGTEMPLATE {
                style: 0,
                dwExtendedStyle: 0,
                cdit: 0,
                x: 0,
                y: 0,
                cx: 0,
                cy: 0,
            },
            menu: 0,
            class: 0,
            title: 0,
        };
        GetClientRect(hwnd, &raw mut rectHwnd);
        temp.tmplate.style = (WS_CHILD
            | WS_CLIPSIBLINGS
            | WS_VISIBLE
            | DS_CONTROL
            | DS_3DLOOK) as DWORD;
        temp.tmplate.dwExtendedStyle = 0 as DWORD;
        temp.tmplate.cdit = 0 as WORD;
        temp.tmplate.x = 0 as ::core::ffi::c_short;
        temp.tmplate.y = 0 as ::core::ffi::c_short;
        temp.tmplate.cx = 0 as ::core::ffi::c_short;
        temp.tmplate.cy = 0 as ::core::ffi::c_short;
        temp.menu = 0 as WORD;
        temp.class = 0 as WORD;
        temp.title = 0 as WORD;

        hChildDlg = CreateDialogIndirectParamA(
            COMDLG32_hInstance,
            &raw mut temp.tmplate as LPCDLGTEMPLATE,
            hwnd,
            core::mem::transmute::<LPOFNHOOKPROC, DLGPROC>((*(*fodInfos).ofnInfos).lpfnHook),
            (*fodInfos).ofnInfos as LPARAM,
        );

        return hChildDlg;
    }
    return core::ptr::null_mut::<HWND__>();
}
#[no_mangle]
pub unsafe extern "C" fn SendCustomDlgNotificationMessage(hwndParentDlg: HWND, uCode: UINT) -> LRESULT {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwndParentDlg);
    let mut hook_result: LRESULT;
    let mut ofnNotify: OFNOTIFYW = OFNOTIFYW {
        hdr: NMHDR {
            hwndFrom: core::ptr::null_mut(),
            idFrom: 0,
            code: 0,
        },
        lpOFN: core::ptr::null_mut(),
        pszFile: core::ptr::null_mut(),
    };

    TRACE!("%p %d\n", hwndParentDlg, uCode);

    if fodInfos.is_null() || (*fodInfos).DlgInfos.hwndCustomDlg.is_null() {
        return 0;
    }

    TRACE!("CALL NOTIFY for %d\n", uCode);

    ofnNotify.hdr.hwndFrom = hwndParentDlg;
    ofnNotify.hdr.idFrom = 0 as UINT_PTR;
    ofnNotify.hdr.code = uCode;
    ofnNotify.lpOFN = (*fodInfos).ofnInfos;
    ofnNotify.pszFile = core::ptr::null_mut();

    if (*fodInfos).unicode != 0 {
        hook_result = SendMessageW(
            (*fodInfos).DlgInfos.hwndCustomDlg,
            WM_NOTIFY as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(ofnNotify) as LPARAM,
        );
    } else {
        hook_result = SendMessageA(
            (*fodInfos).DlgInfos.hwndCustomDlg,
            WM_NOTIFY as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(ofnNotify) as LPARAM,
        );
    }

    TRACE!("RET NOTIFY retval %#Ix\n", hook_result);

    return hook_result;
}

unsafe extern "C" fn FILEDLG95_Handle_GetFilePath(hwnd: HWND, size: DWORD, result: LPVOID) -> INT_PTR {
    let mut len: UINT = 0;
    let mut total: UINT = 0;
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut buffer: *mut WCHAR = core::ptr::null_mut();
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut pidlSelection: LPITEMIDLIST = core::ptr::null_mut();
    let mut pidlAbsolute: LPITEMIDLIST = core::ptr::null_mut();

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/comdlg32/filedlg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"FILEDLG95_Handle_GetFilePath\0" as *const u8 as *const core::ffi::c_char,
            1108 as core::ffi::c_int,
            b"CDM_GETFILEPATH:\n\0" as *const u8 as *const core::ffi::c_char,
        );
    }

    if (*(*fodInfos).ofnInfos).Flags & (OFN_EXPLORER as DWORD) == 0 {
        return -(1 as INT_PTR);
    }

    if GetNumSelected((*fodInfos).Shell.FOIDataObject) == 1 as UINT {
        buffer = heap_alloc(
            ((MAX_PATH as size_t) * (2 as size_t))
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if buffer.is_null() {
            return -(1 as INT_PTR);
        }

        pidlSelection = GetPidlFromDataObject(
            (*fodInfos).Shell.FOIDataObject,
            1 as UINT,
        );
        pidlAbsolute = ILCombine(
            (*fodInfos).ShellInfos.pidlAbsCurrent as PCIDLIST_ABSOLUTE,
            pidlSelection as PCUIDLIST_RELATIVE,
        ) as LPITEMIDLIST;
        COMDLG32_GetDisplayNameOf(pidlAbsolute as LPCITEMIDLIST, buffer as LPWSTR);
        ILFree(pidlSelection as PIDLIST_RELATIVE);
        ILFree(pidlAbsolute as PIDLIST_RELATIVE);
    } else {
        len = SendMessageW(
            (*fodInfos).DlgInfos.hwndFileName,
            WM_GETTEXTLENGTH as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as UINT;
        if len != 0 {
            filename = heap_alloc(
                (len.wrapping_add(1 as UINT) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;
            if filename.is_null() {
                return -(1 as INT_PTR);
            }

            SendMessageW(
                (*fodInfos).DlgInfos.hwndFileName,
                WM_GETTEXT as UINT,
                len.wrapping_add(1 as UINT) as WPARAM,
                filename as LPARAM,
            );
        }

        buffer = heap_alloc(
            (len
                .wrapping_add(2 as UINT)
                .wrapping_add(MAX_PATH as UINT) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if buffer.is_null() {
            heap_free(filename as *mut core::ffi::c_void);
            return -(1 as INT_PTR);
        }

        if len != 0 {
            if PathIsRelativeW(filename as LPCWSTR) != 0 {
                COMDLG32_GetDisplayNameOf(
                    (*fodInfos).ShellInfos.pidlAbsCurrent as LPCITEMIDLIST,
                    buffer as LPWSTR,
                );
                p = buffer.offset(lstrlenW(buffer as LPCWSTR) as isize);
                *p = '\\' as WCHAR;
                p = p.add(1);
                lstrcpyW(p as LPWSTR, filename as LPCWSTR);
            } else {
                lstrcpyW(buffer as LPWSTR, filename as LPCWSTR);
            }
        } else {
            COMDLG32_GetDisplayNameOf(
                (*fodInfos).ShellInfos.pidlAbsCurrent as LPCITEMIDLIST,
                buffer as LPWSTR,
            );
        }
    }

    if (*fodInfos).unicode != 0 {
        total = (lstrlenW(buffer as LPCWSTR) + 1 as core::ffi::c_int) as UINT;
        if !result.is_null() {
            lstrcpynW(
                result as LPWSTR,
                buffer as LPCWSTR,
                size as core::ffi::c_int,
            );
        }
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/comdlg32/filedlg.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"FILEDLG95_Handle_GetFilePath\0" as *const u8 as *const core::ffi::c_char,
                1165 as core::ffi::c_int,
                b"CDM_GETFILEPATH: returning %u %s\n\0" as *const u8 as *const core::ffi::c_char,
                total,
                debugstr_w(result as *const WCHAR),
            );
        }
    } else {
        total = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            buffer as LPCWSTR,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut(),
            0 as core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as UINT;
        if total as DWORD <= size {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                buffer as LPCWSTR,
                -(1 as core::ffi::c_int),
                result as LPSTR,
                size as core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
        }
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/comdlg32/filedlg.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"FILEDLG95_Handle_GetFilePath\0" as *const u8 as *const core::ffi::c_char,
                1171 as core::ffi::c_int,
                b"CDM_GETFILEPATH: returning %u %s\n\0" as *const u8 as *const core::ffi::c_char,
                total,
                debugstr_a(result as *const core::ffi::c_char),
            );
        }
    }

    heap_free(filename as *mut core::ffi::c_void);
    heap_free(buffer as *mut core::ffi::c_void);
    return total as INT_PTR;
}

unsafe extern "C" fn FILEDLG95_HandleCustomDialogMessages(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut lpstrPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut retval: INT_PTR = 0;

    if fodInfos.is_null() {
        return FALSE as INT_PTR;
    }

    match uMsg {
        CDM_GETFILEPATH => {
            retval = FILEDLG95_Handle_GetFilePath(hwnd, wParam as UINT as DWORD, lParam as LPVOID);
        }
        CDM_GETFOLDERPATH => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/comdlg32/filedlg.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"FILEDLG95_HandleCustomDialogMessages\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1198 as ::core::ffi::c_int,
                    b"CDM_GETFOLDERPATH:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            COMDLG32_GetDisplayNameOf(
                (*fodInfos).ShellInfos.pidlAbsCurrent as LPCITEMIDLIST,
                &raw mut lpstrPath as LPWSTR,
            );
            if lParam != 0 {
                if (*fodInfos).unicode != 0 {
                    lstrcpynW(
                        lParam as LPWSTR,
                        &raw mut lpstrPath as *mut WCHAR as LPCWSTR,
                        wParam as ::core::ffi::c_int,
                    );
                } else {
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        &raw mut lpstrPath as *mut WCHAR as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        lParam as LPSTR,
                        wParam as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    );
                }
            }
            retval = (lstrlenW(&raw mut lpstrPath as *mut WCHAR as LPCWSTR)
                + 1 as ::core::ffi::c_int) as INT_PTR;
        }
        CDM_GETFOLDERIDLIST => {
            retval = ILGetSize((*fodInfos).ShellInfos.pidlAbsCurrent as PCUIDLIST_RELATIVE) as INT_PTR;
            if retval as WPARAM <= wParam {
                memcpy(
                    lParam as *mut ::core::ffi::c_void,
                    (*fodInfos).ShellInfos.pidlAbsCurrent as *const ::core::ffi::c_void,
                    retval as size_t,
                );
            }
        }
        CDM_GETSPEC => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/comdlg32/filedlg.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"FILEDLG95_HandleCustomDialogMessages\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1218 as ::core::ffi::c_int,
                    b"CDM_GETSPEC:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            retval = (SendMessageW(
                (*fodInfos).DlgInfos.hwndFileName,
                WM_GETTEXTLENGTH as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) + 1 as LRESULT) as INT_PTR;
            if lParam != 0 {
                if (*fodInfos).unicode != 0 {
                    SendMessageW(
                        (*fodInfos).DlgInfos.hwndFileName,
                        WM_GETTEXT as UINT,
                        wParam,
                        lParam,
                    );
                } else {
                    SendMessageA(
                        (*fodInfos).DlgInfos.hwndFileName,
                        WM_GETTEXT as UINT,
                        wParam,
                        lParam,
                    );
                }
            }
        }
        CDM_SETCONTROLTEXT => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/win32/comdlg32/filedlg.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"FILEDLG95_HandleCustomDialogMessages\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1230 as ::core::ffi::c_int,
                    b"CDM_SETCONTROLTEXT:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if lParam != 0 {
                if wParam == edt1 as WPARAM {
                    if (*fodInfos).unicode != 0 {
                        SendMessageW(
                            (*fodInfos).DlgInfos.hwndFileName,
                            WM_SETTEXT as UINT,
                            0 as WPARAM,
                            lParam,
                        );
                    } else {
                        SendMessageA(
                            (*fodInfos).DlgInfos.hwndFileName,
                            WM_SETTEXT as UINT,
                            0 as WPARAM,
                            lParam,
                        );
                    }
                }
                if (*fodInfos).unicode != 0 {
                    SetDlgItemTextW(
                        hwnd,
                        wParam as UINT as ::core::ffi::c_int,
                        lParam as LPWSTR as LPCWSTR,
                    );
                } else {
                    SetDlgItemTextA(
                        hwnd,
                        wParam as UINT as ::core::ffi::c_int,
                        lParam as LPSTR as LPCSTR,
                    );
                }
            }
            retval = TRUE as INT_PTR;
        }
        CDM_HIDECONTROL => {
            if ((*(*fodInfos).ofnInfos).Flags & (OFN_EXPLORER as DWORD)) != 0 {
                let control: HWND = GetDlgItem(hwnd, wParam as ::core::ffi::c_int);
                if !control.is_null() {
                    ShowWindow(control, SW_HIDE as ::core::ffi::c_int);
                }
                retval = TRUE as INT_PTR;
            } else {
                retval = FALSE as INT_PTR;
            }
        }
        CDM_SETDEFEXT => {
            let olddefext: LPWSTR = (*fodInfos).defext as LPWSTR;
            (*fodInfos).defext = ::core::ptr::null_mut::<WCHAR>();

            if (*fodInfos).unicode != 0 {
                let pszExt: LPCWSTR = lParam as LPCWSTR;
                if !pszExt.is_null() {
                    let cchExt: INT = lstrlenW(pszExt) as INT;
                    (*fodInfos).defext = heap_alloc(
                        ((cchExt as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
                            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                    ) as LPCWSTR;
                    lstrcpyW((*fodInfos).defext as LPWSTR, pszExt);
                }
            } else {
                let pszExt_0: LPCSTR = lParam as LPCSTR;
                if !pszExt_0.is_null() {
                    (*fodInfos).defext =
                        heap_strdupAtoW(pszExt_0 as *const ::core::ffi::c_char) as LPCWSTR;
                }
            }

            heap_free(olddefext as *mut ::core::ffi::c_void);
        }
        _ => {
            if uMsg >= CDM_FIRST as UINT && uMsg <= CDM_LAST as UINT {
                FIXME!("message CDM_FIRST+%04x not implemented\n", uMsg.wrapping_sub(CDM_FIRST as UINT));
            }
            return FALSE as INT_PTR;
        }
    }
    SetWindowLongPtrW(hwnd, DWLP_MSGRESULT as ::core::ffi::c_int, retval as LONG_PTR);
    return TRUE as INT_PTR;
}

unsafe extern "C" fn FILEDLG95_OnWMGetMMI(mut hwnd: HWND, mut mmiptr: LPMINMAXINFO) -> LRESULT {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    if ((*(*fodInfos).ofnInfos).Flags & (OFN_ENABLESIZING as DWORD)) == 0 {
        return FALSE as LRESULT;
    }
    if (*fodInfos).initial_size.x != 0 || (*fodInfos).initial_size.y != 0 {
        (*mmiptr).ptMinTrackSize = (*fodInfos).initial_size;
    }
    return TRUE as LRESULT;
}

unsafe extern "C" fn FILEDLG95_OnWMSize(hwnd: HWND, wParam: WPARAM) -> LRESULT {
    let mut rc: RECT = core::mem::zeroed();
    let mut rcview: RECT = core::mem::zeroed();
    let mut chgx: i32 = 0;
    let mut chgy: i32 = 0;
    let mut ctrl: HWND = core::ptr::null_mut();
    let mut hdwp: HDWP = core::ptr::null_mut();
    let mut fodInfos: *mut FileOpenDlgInfos = core::ptr::null_mut();

    if wParam != (SIZE_RESTORED as WPARAM) {
        return FALSE as LRESULT;
    }
    fodInfos = get_filedlg_infoptr(hwnd);
    if ((*(*fodInfos).ofnInfos).Flags & OFN_ENABLESIZING) == 0 {
        return FALSE as LRESULT;
    }
    /* get the new dialog rectangle */
    GetWindowRect(hwnd, core::ptr::addr_of_mut!(rc));

    /* not initialized yet */
    if ((*fodInfos).sizedlg.cx == 0 && (*fodInfos).sizedlg.cy == 0)
        || (((*fodInfos).sizedlg.cx == rc.right - rc.left) /* no change */
            && ((*fodInfos).sizedlg.cy == rc.bottom - rc.top))
    {
        return FALSE as LRESULT;
    }
    chgx = rc.right - rc.left - (*fodInfos).sizedlg.cx;
    chgy = rc.bottom - rc.top - (*fodInfos).sizedlg.cy;
    (*fodInfos).sizedlg.cx = rc.right - rc.left;
    (*fodInfos).sizedlg.cy = rc.bottom - rc.top;
    /* change the size of the view window */
    GetWindowRect((*fodInfos).ShellInfos.hwndView, core::ptr::addr_of_mut!(rcview));
    MapWindowPoints(
        core::ptr::null_mut(),
        hwnd,
        core::ptr::addr_of_mut!(rcview) as LPPOINT,
        2,
    );
    hdwp = BeginDeferWindowPos(10);
    DeferWindowPos(
        hdwp,
        (*fodInfos).ShellInfos.hwndView,
        core::ptr::null_mut(),
        0,
        0,
        rcview.right - rcview.left + chgx,
        rcview.bottom - rcview.top + chgy,
        SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
    );
    /* change position and sizes of the controls */
    ctrl = GetWindow(hwnd, GW_CHILD);
    while !ctrl.is_null() {
        let ctrlid: i32 = GetDlgCtrlID(ctrl);
        GetWindowRect(ctrl, core::ptr::addr_of_mut!(rc));
        MapWindowPoints(
            core::ptr::null_mut(),
            hwnd,
            core::ptr::addr_of_mut!(rc) as LPPOINT,
            2,
        );
        if ctrl == (*fodInfos).DlgInfos.hwndGrip {
            DeferWindowPos(
                hdwp,
                ctrl,
                core::ptr::null_mut(),
                rc.left + chgx,
                rc.top + chgy,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
            );
        } else if rc.top > rcview.bottom {
            /* if it was below the shell view
             * move to bottom */
            match (ctrlid) as u32 {
                /* file name (edit or comboboxex) and file types combo change also width */
                edt1 | cmb13 | cmb1 => {
                    DeferWindowPos(
                        hdwp,
                        ctrl,
                        core::ptr::null_mut(),
                        rc.left,
                        rc.top + chgy,
                        rc.right - rc.left + chgx,
                        rc.bottom - rc.top,
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
                /* then these buttons must move out of the way */
                IDOK | IDCANCEL | pshHelp => {
                    DeferWindowPos(
                        hdwp,
                        ctrl,
                        core::ptr::null_mut(),
                        rc.left + chgx,
                        rc.top + chgy,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
                _ => {
                    DeferWindowPos(
                        hdwp,
                        ctrl,
                        core::ptr::null_mut(),
                        rc.left,
                        rc.top + chgy,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
            }
        } else if rc.left > rcview.right {
            /* if it was to the right of the shell view
             * move to right */
            DeferWindowPos(
                hdwp,
                ctrl,
                core::ptr::null_mut(),
                rc.left + chgx,
                rc.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
            );
        } else {
            /* special cases */
            match (ctrlid) as u32 {
                /* not resized in windows. Since wine uses this invisible control
                 * to size the browser view it needs to be resized */
                IDC_SHELLSTATIC => {
                    DeferWindowPos(
                        hdwp,
                        ctrl,
                        core::ptr::null_mut(),
                        0,
                        0,
                        rc.right - rc.left + chgx,
                        rc.bottom - rc.top + chgy,
                        SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
                IDC_TOOLBARPLACES => {
                    DeferWindowPos(
                        hdwp,
                        ctrl,
                        core::ptr::null_mut(),
                        0,
                        0,
                        rc.right - rc.left,
                        rc.bottom - rc.top + chgy,
                        SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
                _ => {}
            }
        }
        ctrl = GetWindow(ctrl, GW_HWNDNEXT);
    }
    if !(*fodInfos).DlgInfos.hwndCustomDlg.is_null()
        && ((*(*fodInfos).ofnInfos).Flags & (OFN_ENABLETEMPLATE | OFN_ENABLETEMPLATEHANDLE)) != 0
    {
        ctrl = GetWindow((*fodInfos).DlgInfos.hwndCustomDlg, GW_CHILD);
        while !ctrl.is_null() {
            GetWindowRect(ctrl, core::ptr::addr_of_mut!(rc));
            MapWindowPoints(
                core::ptr::null_mut(),
                hwnd,
                core::ptr::addr_of_mut!(rc) as LPPOINT,
                2,
            );
            if rc.top > rcview.bottom {
                /* if it was below the shell view
                 * move to bottom */
                DeferWindowPos(
                    hdwp,
                    ctrl,
                    core::ptr::null_mut(),
                    rc.left,
                    rc.top + chgy,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                );
            } else if rc.left > rcview.right {
                /* if it was to the right of the shell view
                 * move to right */
                DeferWindowPos(
                    hdwp,
                    ctrl,
                    core::ptr::null_mut(),
                    rc.left + chgx,
                    rc.top,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
            ctrl = GetWindow(ctrl, GW_HWNDNEXT);
        }
        /* size the custom dialog at the end: some applications do some
         * control re-arranging at this point */
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rc));
        DeferWindowPos(
            hdwp,
            (*fodInfos).DlgInfos.hwndCustomDlg,
            core::ptr::null_mut(),
            0,
            0,
            rc.right,
            rc.bottom,
            SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
        );
    }
    EndDeferWindowPos(hdwp);
    /* should not be needed */
    RedrawWindow(
        hwnd,
        core::ptr::null(),
        core::ptr::null_mut(),
        RDW_ALLCHILDREN | RDW_INVALIDATE,
    );
    return TRUE as LRESULT;
}
#[no_mangle]
pub unsafe extern "system" fn FileOpenDlgProc95(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    match uMsg {
        WM_INITDIALOG => {
            let mut fodInfos: *mut FileOpenDlgInfos = lParam as *mut FileOpenDlgInfos;
            let mut rc: RECT = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let mut rcstc: RECT = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let mut gripx: i32 = GetSystemMetrics(SM_CYHSCROLL as i32);
            let mut gripy: i32 = GetSystemMetrics(SM_CYVSCROLL as i32);

            /* Some shell namespace extensions depend on COM being initialized. */
            if OleInitialize(core::ptr::null_mut()) >= 0 as HRESULT {
                (*fodInfos).ole_initialized = TRUE as BOOL;
            }

            SetPropW(
                hwnd,
                RUSTCONV_WSTR_941B268AFB62.as_ptr(),
                fodInfos as HANDLE,
            );

            FILEDLG95_InitControls(hwnd);

            if (*(*fodInfos).ofnInfos).Flags & OFN_ENABLESIZING as DWORD != 0 {
                let mut style: DWORD = GetWindowLongW(hwnd, GWL_STYLE as i32) as DWORD;
                let mut ex_style: DWORD = GetWindowLongW(hwnd, GWL_EXSTYLE as i32) as DWORD;
                let mut client: RECT = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                let mut client_adjusted: RECT = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };

                if (*(*fodInfos).ofnInfos).Flags & OFN_ENABLESIZING as DWORD != 0 {
                    style |= WS_SIZEBOX as DWORD;
                    ex_style |= WS_EX_WINDOWEDGE as DWORD;
                } else {
                    style &= !(WS_SIZEBOX as DWORD);
                }
                SetWindowLongW(hwnd, GWL_STYLE as i32, style as i32);
                SetWindowLongW(hwnd, GWL_EXSTYLE as i32, ex_style as i32);

                GetClientRect(hwnd, &raw mut client);
                GetClientRect(hwnd, &raw mut client_adjusted);
                AdjustWindowRectEx(
                    &raw mut client_adjusted,
                    style,
                    FALSE as BOOL,
                    ex_style,
                );

                GetWindowRect(hwnd, &raw mut rc);
                rc.right += client_adjusted.right - client.right;
                rc.bottom += client_adjusted.bottom - client.bottom;
                SetWindowPos(
                    hwnd,
                    0 as HWND,
                    0 as i32,
                    0 as i32,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    (SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOMOVE) as UINT,
                );

                GetWindowRect(hwnd, &raw mut rc);
                (*fodInfos).DlgInfos.hwndGrip = CreateWindowExA(
                    0 as DWORD,
                    b"SCROLLBAR\0".as_ptr() as LPCSTR,
                    core::ptr::null(),
                    (WS_CHILD | WS_GROUP | WS_VISIBLE | WS_CLIPSIBLINGS | SBS_SIZEGRIP | SBS_SIZEBOXBOTTOMRIGHTALIGN) as DWORD,
                    rc.right - gripx,
                    rc.bottom - gripy,
                    gripx,
                    gripy,
                    hwnd,
                    (-(1 as isize)) as HMENU,
                    COMDLG32_hInstance,
                    core::ptr::null_mut(),
                );
            }

            (*fodInfos).DlgInfos.hwndCustomDlg =
                CreateTemplateDialog(lParam as *mut FileOpenDlgInfos, hwnd);

            FILEDLG95_ResizeControls(hwnd, wParam, lParam);
            FILEDLG95_FillControls(hwnd, wParam, lParam);

            if !(*fodInfos).DlgInfos.hwndCustomDlg.is_null() {
                ShowWindow((*fodInfos).DlgInfos.hwndCustomDlg, SW_SHOW as i32);
            }

            if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER as DWORD != 0 {
                SendCustomDlgNotificationMessage(hwnd, CDN_INITDONE as u32);
                SendCustomDlgNotificationMessage(hwnd, CDN_FOLDERCHANGE as u32);
            }

            /* if the app has changed the position of the invisible listbox,
             * change that of the listview (browser) as well */
            GetWindowRect((*fodInfos).ShellInfos.hwndView, &raw mut rc);
            GetWindowRect(
                GetDlgItem(hwnd, IDC_SHELLSTATIC as i32),
                &raw mut rcstc,
            );
            if EqualRect(&raw mut rc, &raw mut rcstc) == 0 {
                MapWindowPoints(
                    core::ptr::null_mut(),
                    hwnd,
                    &raw mut rcstc as LPPOINT,
                    2 as UINT,
                );
                SetWindowPos(
                    (*fodInfos).ShellInfos.hwndView,
                    core::ptr::null_mut(),
                    rcstc.left,
                    rcstc.top,
                    rcstc.right - rcstc.left,
                    rcstc.bottom - rcstc.top,
                    (SWP_NOACTIVATE | SWP_NOZORDER) as UINT,
                );
            }

            if (*(*fodInfos).ofnInfos).Flags & OFN_ENABLESIZING as DWORD != 0 {
                GetWindowRect(hwnd, &raw mut rc);
                (*fodInfos).sizedlg.cx = rc.right - rc.left;
                (*fodInfos).sizedlg.cy = rc.bottom - rc.top;
                (*fodInfos).initial_size.x = (*fodInfos).sizedlg.cx;
                (*fodInfos).initial_size.y = (*fodInfos).sizedlg.cy;
                GetClientRect(hwnd, &raw mut rc);
                SetWindowPos(
                    (*fodInfos).DlgInfos.hwndGrip,
                    core::ptr::null_mut(),
                    rc.right - gripx,
                    rc.bottom - gripy,
                    0 as i32,
                    0 as i32,
                    (SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER) as UINT,
                );
                /* resize the dialog to the previous invocation */
                if MemDialogSize.cx != 0 && MemDialogSize.cy != 0 {
                    SetWindowPos(
                        hwnd,
                        core::ptr::null_mut(),
                        0 as i32,
                        0 as i32,
                        MemDialogSize.cx,
                        MemDialogSize.cy,
                        (SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER) as UINT,
                    );
                }
            }

            if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER as DWORD != 0 {
                SendCustomDlgNotificationMessage(hwnd, CDN_SELCHANGE as u32);
            }

            /* Enable hook and translate */
            EnterCriticalSection(&raw mut COMDLG32_OpenFileLock);
            s_nFileDialogHookCount += 1;
            if s_nFileDialogHookCount == 1 as LONG {
                s_hFileDialogHook = SetWindowsHookEx(
                    WH_MSGFILTER as i32,
                    Some(FILEDLG95_TranslateMsgProc),
                    0 as HINSTANCE,
                    GetCurrentThreadId(),
                );
            }
            FILEDLG95_AddRemoveTranslate(core::ptr::null_mut(), hwnd);
            LeaveCriticalSection(&raw mut COMDLG32_OpenFileLock);
            return 0 as INT_PTR;
        }
        WM_SIZE => {
            return FILEDLG95_OnWMSize(hwnd, wParam) as INT_PTR;
        }
        WM_GETMINMAXINFO => {
            return FILEDLG95_OnWMGetMMI(hwnd, lParam as LPMINMAXINFO) as INT_PTR;
        }
        WM_COMMAND => {
            return FILEDLG95_OnWMCommand(hwnd, wParam) as INT_PTR;
        }
        WM_DRAWITEM => {
            match (*(lParam as LPDRAWITEMSTRUCT)).CtlID {
                IDC_LOOKIN => {
                    FILEDLG95_LOOKIN_DrawItem(hwnd, lParam as LPDRAWITEMSTRUCT);
                    return TRUE as INT_PTR;
                }
                _ => {}
            }
            return FALSE as INT_PTR;
        }
        WM_GETISHELLBROWSER => {
            return FILEDLG95_OnWMGetIShellBrowser(hwnd) as INT_PTR;
        }
        WM_DESTROY => {
            let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
            let mut places_bar: HWND = GetDlgItem(hwnd, IDC_TOOLBARPLACES as i32);
            let mut himl: HIMAGELIST;

            if !fodInfos.is_null()
                && (*(*fodInfos).ofnInfos).Flags & OFN_ENABLESIZING as DWORD != 0
            {
                MemDialogSize = (*fodInfos).sizedlg;
            }

            if !places_bar.is_null() {
                himl = SendDlgItemMessageW(
                    hwnd,
                    IDC_TOOLBARPLACES as i32,
                    (TB_GETIMAGELIST as WPARAM) as UINT,
                    (0 as LPARAM) as WPARAM,
                    0 as LPARAM,
                ) as HIMAGELIST;
                SendDlgItemMessageW(
                    hwnd,
                    IDC_TOOLBARPLACES as i32,
                    (TB_SETIMAGELIST as WPARAM) as UINT,
                    (0 as LPARAM) as WPARAM,
                    0 as LPARAM,
                );
                ImageList_Destroy(himl);
            }
            /* Disable hook and translate */
            EnterCriticalSection(&raw mut COMDLG32_OpenFileLock);
            FILEDLG95_AddRemoveTranslate(hwnd, core::ptr::null_mut());
            s_nFileDialogHookCount -= 1;
            if s_nFileDialogHookCount == 0 as LONG {
                UnhookWindowsHookEx(s_hFileDialogHook);
                s_hFileDialogHook = core::ptr::null_mut();
            }
            LeaveCriticalSection(&raw mut COMDLG32_OpenFileLock);
            DoReleaseAutoCompleteWithCWD(fodInfos);
            return FALSE as INT_PTR;
        }
        WM_NCDESTROY => {
            RemovePropW(hwnd, RUSTCONV_WSTR_941B268AFB62.as_ptr());
            return 0 as INT_PTR;
        }
        WM_NOTIFY => {
            let mut lpnmh: LPNMHDR = lParam as LPNMHDR;
            let mut stringId: UINT = (-(1 as i32)) as UINT;

            /* set up the button tooltips strings */
            if TTN_GETDISPINFOA as UINT == (*lpnmh).code {
                let mut lpdi: LPNMTTDISPINFOA = lParam as LPNMTTDISPINFOA;
                match (*lpnmh).idFrom {
                    /* Up folder button */
                    x if x == FCIDM_TB_UPFOLDER as UINT_PTR => {
                        stringId = IDS_UPFOLDER as UINT;
                    }
                    /* New folder button */
                    x if x == FCIDM_TB_NEWFOLDER as UINT_PTR => {
                        stringId = IDS_NEWFOLDER as UINT;
                    }
                    /* List option button */
                    x if x == FCIDM_TB_SMALLICON as UINT_PTR => {
                        stringId = IDS_LISTVIEW as UINT;
                    }
                    /* Details option button */
                    x if x == FCIDM_TB_REPORTVIEW as UINT_PTR => {
                        stringId = IDS_REPORTVIEW as UINT;
                    }
                    /* Desktop button */
                    x if x == FCIDM_TB_DESKTOP as UINT_PTR => {
                        stringId = IDS_TODESKTOP as UINT;
                    }
                    _ => {
                        stringId = 0 as UINT;
                    }
                }
                (*lpdi).hinst = COMDLG32_hInstance;
                (*lpdi).lpszText = MAKEINTRESOURCEA!(stringId);
            }
            return FALSE as INT_PTR;
        }
        _ => {
            if uMsg >= CDM_FIRST as UINT && uMsg <= CDM_LAST as UINT {
                return FILEDLG95_HandleCustomDialogMessages(hwnd, uMsg, wParam, lParam);
            }
            return FALSE as INT_PTR;
        }
    }
}

unsafe extern "C" fn filename_is_edit(info: *const FileOpenDlgInfos) -> BOOL {
    return (((*(*info).ofnInfos).lStructSize == OPENFILENAME_SIZE_VERSION_400W)
        && ((*(*info).ofnInfos).Flags & (OFN_ENABLEHOOK | OFN_ENABLETEMPLATE | OFN_ENABLETEMPLATEHANDLE)) != 0) as BOOL;
}

unsafe extern "C" fn FILEDLG95_InitControls(hwnd: HWND) -> LRESULT {
    let mut win2000plus: BOOL = FALSE as BOOL;
    let mut win98plus: BOOL = FALSE as BOOL;
    let mut handledPath: BOOL = FALSE as BOOL;
    let mut osVi: OSVERSIONINFOW = core::mem::zeroed();

    let tbb: [TBBUTTON; 9] = [
        TBBUTTON { iBitmap: 0 as i32, idCommand: 0 as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_SEP as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: VIEW_PARENTFOLDER as i32, idCommand: FCIDM_TB_UPFOLDER as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_BUTTON as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: 0 as i32, idCommand: 0 as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_SEP as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: (VIEW_NEWFOLDER + 1) as i32, idCommand: FCIDM_TB_DESKTOP as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_BUTTON as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: 0 as i32, idCommand: 0 as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_SEP as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: VIEW_NEWFOLDER as i32, idCommand: FCIDM_TB_NEWFOLDER as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_BUTTON as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: 0 as i32, idCommand: 0 as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_SEP as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: VIEW_LIST as i32, idCommand: FCIDM_TB_SMALLICON as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_BUTTON as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
        TBBUTTON { iBitmap: VIEW_DETAILS as i32, idCommand: FCIDM_TB_REPORTVIEW as i32, fsState: TBSTATE_ENABLED as BYTE, fsStyle: BTNS_BUTTON as BYTE, bReserved: unsafe { ::core::mem::zeroed() }, dwData: 0 as DWORD_PTR, iString: 0 as INT_PTR },
    ];
    let tba: TBADDBITMAP = TBADDBITMAP { hInst: HINST_COMMCTRL as HINSTANCE, nID: IDB_VIEW_SMALL_COLOR as UINT_PTR };

    let mut rectTB: RECT = core::mem::zeroed();
    let mut rectlook: RECT = core::mem::zeroed();

    let mut toolbarImageList: HIMAGELIST = core::ptr::null_mut();
    let mut desktopPidl: *mut ITEMIDLIST = core::ptr::null_mut();
    let mut fileinfo: SHFILEINFOW = core::mem::zeroed();

    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);

    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1691 as ::core::ffi::c_int, b"%p\n\0".as_ptr() as *const ::core::ffi::c_char, fodInfos);
    }

    /* Get windows version emulating */
    osVi.dwOSVersionInfoSize = core::mem::size_of::<OSVERSIONINFOW>() as DWORD;
    GetVersionExW(core::ptr::addr_of_mut!(osVi));
    if osVi.dwPlatformId == VER_PLATFORM_WIN32_WINDOWS as DWORD {
        win98plus = ((osVi.dwMajorVersion > 4 as DWORD) || ((osVi.dwMajorVersion == 4 as DWORD) && (osVi.dwMinorVersion > 0 as DWORD))) as BOOL;
    } else if osVi.dwPlatformId == VER_PLATFORM_WIN32_NT as DWORD {
        win2000plus = (osVi.dwMajorVersion > 4 as DWORD) as BOOL;
        if win2000plus != 0 {
            win98plus = TRUE as BOOL;
        }
    }

    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1702 as ::core::ffi::c_int, b"Running on 2000+ %d, 98+ %d\n\0".as_ptr() as *const ::core::ffi::c_char, win2000plus, win98plus);
    }

    /* Use either the edit or the comboboxex for the filename control */
    if filename_is_edit(fodInfos) != 0 {
        DestroyWindow(GetDlgItem(hwnd, (cmb13 as i32)));
        (*fodInfos).DlgInfos.hwndFileName = GetDlgItem(hwnd, (edt1 as i32));
    } else {
        DestroyWindow(GetDlgItem(hwnd, (edt1 as i32)));
        (*fodInfos).DlgInfos.hwndFileName = GetDlgItem(hwnd, (cmb13 as i32));
    }

    /* Get the hwnd of the controls */
    (*fodInfos).DlgInfos.hwndFileTypeCB = GetDlgItem(hwnd, IDC_FILETYPE as i32);
    (*fodInfos).DlgInfos.hwndLookInCB = GetDlgItem(hwnd, IDC_LOOKIN as i32);

    GetWindowRect((*fodInfos).DlgInfos.hwndLookInCB, core::ptr::addr_of_mut!(rectlook));
    MapWindowPoints(0 as HWND, hwnd, core::ptr::addr_of_mut!(rectlook) as LPPOINT, 2 as UINT);

    /* construct the toolbar */
    GetWindowRect(GetDlgItem(hwnd, IDC_TOOLBARSTATIC as i32), core::ptr::addr_of_mut!(rectTB));
    MapWindowPoints(0 as HWND, hwnd, core::ptr::addr_of_mut!(rectTB) as LPPOINT, 2 as UINT);

    rectTB.right = rectlook.right + rectTB.right - rectTB.left;
    rectTB.bottom = rectlook.top - 1 as LONG + rectTB.bottom - rectTB.top;
    rectTB.left = rectlook.right;
    rectTB.top = rectlook.top - 1 as LONG;

    if (*fodInfos).unicode != 0 {
        (*fodInfos).DlgInfos.hwndTB = CreateWindowExW(
            0 as DWORD,
            (TOOLBARCLASSNAMEW).as_ptr() as LPCWSTR,
            core::ptr::null(),
            (WS_CHILD | WS_GROUP | WS_VISIBLE | WS_CLIPSIBLINGS | TBSTYLE_TOOLTIPS | TBSTYLE_FLAT | CCS_NODIVIDER | CCS_NORESIZE) as DWORD,
            rectTB.left, rectTB.top,
            rectTB.right - rectTB.left, rectTB.bottom - rectTB.top,
            hwnd, IDC_TOOLBAR as HMENU, COMDLG32_hInstance, core::ptr::null_mut(),
        );
    } else {
        (*fodInfos).DlgInfos.hwndTB = CreateWindowExA(
            0 as DWORD,
            (TOOLBARCLASSNAMEA).as_ptr() as LPCSTR,
            core::ptr::null(),
            (WS_CHILD | WS_GROUP | WS_VISIBLE | WS_CLIPSIBLINGS | TBSTYLE_TOOLTIPS | TBSTYLE_FLAT | CCS_NODIVIDER | CCS_NORESIZE) as DWORD,
            rectTB.left, rectTB.top,
            rectTB.right - rectTB.left, rectTB.bottom - rectTB.top,
            hwnd, IDC_TOOLBAR as HMENU, COMDLG32_hInstance, core::ptr::null_mut(),
        );
    }

    SendMessageW((*fodInfos).DlgInfos.hwndTB, TB_BUTTONSTRUCTSIZE as UINT, core::mem::size_of::<TBBUTTON>() as WPARAM, 0 as LPARAM);

    /* FIXME: use TB_LOADIMAGES when implemented */
    /*  SendMessageW(fodInfos->DlgInfos.hwndTB, TB_LOADIMAGES, IDB_VIEW_SMALL_COLOR, HINST_COMMCTRL);*/
    SendMessageW((*fodInfos).DlgInfos.hwndTB, TB_SETMAXTEXTROWS as UINT, 0 as WPARAM, 0 as LPARAM);
    SendMessageW((*fodInfos).DlgInfos.hwndTB, TB_ADDBITMAP as UINT, 12 as WPARAM, core::ptr::addr_of!(tba) as LPARAM);

    /* Retrieve and add desktop icon to the toolbar */
    toolbarImageList = SendMessageW((*fodInfos).DlgInfos.hwndTB, TB_GETIMAGELIST as UINT, 0 as WPARAM, 0 as LPARAM) as HIMAGELIST;
    SHGetSpecialFolderLocation(hwnd, CSIDL_DESKTOP as i32, core::ptr::addr_of_mut!(desktopPidl));
    SHGetFileInfoW(desktopPidl as LPCWSTR, 0 as DWORD, core::ptr::addr_of_mut!(fileinfo), core::mem::size_of::<SHFILEINFOW>() as UINT, (SHGFI_PIDL | SHGFI_ICON | SHGFI_SMALLICON) as UINT);
    ImageList_AddIcon!(toolbarImageList, fileinfo.hIcon);

    DestroyIcon(fileinfo.hIcon);
    CoTaskMemFree(desktopPidl as LPVOID);

    /* Finish Toolbar Construction */
    SendMessageW((*fodInfos).DlgInfos.hwndTB, TB_ADDBUTTONSW as UINT, 9 as WPARAM, core::ptr::addr_of!(tbb) as *const TBBUTTON as LPARAM);
    SendMessageW((*fodInfos).DlgInfos.hwndTB, TB_AUTOSIZE as UINT, 0 as WPARAM, 0 as LPARAM);

    if is_places_bar_enabled(fodInfos) != 0 {
        let mut tb: TBBUTTON = core::mem::zeroed();
        let mut himl: HIMAGELIST = core::ptr::null_mut();
        let mut rect: RECT = core::mem::zeroed();
        let mut i: i32 = 0;
        let mut cx: i32 = 0;

        SendDlgItemMessageW(hwnd, IDC_TOOLBARPLACES as i32, TB_BUTTONSTRUCTSIZE as UINT, 0 as WPARAM, 0 as LPARAM);
        GetClientRect(GetDlgItem(hwnd, IDC_TOOLBARPLACES as i32), core::ptr::addr_of_mut!(rect));
        cx = rect.right - rect.left;

        SendDlgItemMessageW(hwnd, IDC_TOOLBARPLACES as i32, TB_SETBUTTONWIDTH as UINT, 0 as WPARAM, MAKELPARAM!(cx, cx));
        himl = ImageList_Create(GetSystemMetrics(SM_CXICON as i32), GetSystemMetrics(SM_CYICON as i32), ILC_COLOR32 as UINT, 4 as i32, 1 as i32);

        filedlg_collect_places_pidls(fodInfos);
        i = 0 as i32;
        while (i as usize) < ARRAY_SIZE!((*fodInfos).places) as usize {
            'body: {
                let mut index: i32 = 0;

                if (*fodInfos).places[i as usize].is_null() {
                    break 'body;
                }

                memset(core::ptr::addr_of_mut!(fileinfo) as *mut ::core::ffi::c_void, 0 as i32, core::mem::size_of::<SHFILEINFOW>() as size_t);
                SHGetFileInfoW((*fodInfos).places[i as usize] as LPCWSTR, 0 as DWORD, core::ptr::addr_of_mut!(fileinfo), core::mem::size_of::<SHFILEINFOW>() as UINT, (SHGFI_PIDL | SHGFI_DISPLAYNAME | SHGFI_ICON) as UINT);
                index = ImageList_AddIcon!(himl, fileinfo.hIcon);

                tb.iBitmap = index;
                tb.iString = core::ptr::addr_of_mut!(fileinfo.szDisplayName) as *mut WCHAR as INT_PTR;
                tb.fsState = (TBSTATE_ENABLED | TBSTATE_WRAP) as BYTE;
                tb.idCommand = TBPLACES_CMDID_PLACE0 as i32 + i;
                SendDlgItemMessageW(hwnd, IDC_TOOLBARPLACES as i32, TB_ADDBUTTONSW as UINT, 1 as WPARAM, core::ptr::addr_of_mut!(tb) as LPARAM);

                DestroyIcon(fileinfo.hIcon);
            }
            i += 1;
        }

        SendDlgItemMessageW(hwnd, IDC_TOOLBARPLACES as i32, TB_SETIMAGELIST as UINT, 0 as WPARAM, himl as LPARAM);
        SendDlgItemMessageW(hwnd, IDC_TOOLBARPLACES as i32, TB_SETBUTTONSIZE as UINT, 0 as WPARAM, MAKELPARAM!(cx, cx * 3 as i32 / 4 as i32));
    }

    /* Set the window text with the text specified in the OPENFILENAME structure */
    if !(*fodInfos).title.is_null() {
        SetWindowTextW(hwnd, (*fodInfos).title);
    } else if ((*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG as DWORD) != 0 {
        let mut buf: [WCHAR; 64] = [0; 64];
        LoadStringW(COMDLG32_hInstance, IDS_SAVE_AS as UINT, core::ptr::addr_of_mut!(buf) as LPWSTR, ARRAY_SIZE!(buf) as i32);
        SetWindowTextW(hwnd, core::ptr::addr_of_mut!(buf) as LPCWSTR);
    }

    /* Initialise the file name edit control */
    handledPath = FALSE as BOOL;

    if !(*fodInfos).filename.is_null() {
        /* 1. If win2000 or higher and filename contains a path, use it
           in preference over the lpstrInitialDir                       */
        if win2000plus != 0 && *(*fodInfos).filename as i32 != 0 && !wcspbrk((*fodInfos).filename as *const wchar_t, RUSTCONV_WSTR_B7FC02907B1F.as_ptr()).is_null() {
            let mut tmpBuf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut nameBit: *mut WCHAR = core::ptr::null_mut();
            let mut result: DWORD = 0;

            result = GetFullPathNameW((*fodInfos).filename as LPCWSTR, MAX_PATH as DWORD, core::ptr::addr_of_mut!(tmpBuf) as LPWSTR, core::ptr::addr_of_mut!(nameBit));
            if result != 0 {

                /* nameBit is always shorter than the original filename. It may be NULL
                 * when the filename contains only a drive name instead of file name */
                if !nameBit.is_null() {
                    lstrcpyW((*fodInfos).filename, nameBit as LPCWSTR);
                    *nameBit = 0x00 as WCHAR;
                } else {
                    *(*fodInfos).filename = '\0' as i32 as WCHAR;
                }

                heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
                (*fodInfos).initdir = heap_alloc((((lstrlenW(core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR) + 1 as i32) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
                lstrcpyW((*fodInfos).initdir, core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR);
                handledPath = TRUE as BOOL;

                if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                    ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1850 as ::core::ffi::c_int, b"Value in Filename includes path, overriding InitialDir: %s, %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w((*fodInfos).filename as *const WCHAR), debugstr_w((*fodInfos).initdir as *const WCHAR));
                }
            }
            SetWindowTextW((*fodInfos).DlgInfos.hwndFileName, (*fodInfos).filename as LPCWSTR);
        } else {
            SetWindowTextW((*fodInfos).DlgInfos.hwndFileName, (*fodInfos).filename as LPCWSTR);
        }
    }

    /* 2. (All platforms) If initdir is not null, then use it */
    if handledPath == 0 && !(*fodInfos).initdir.is_null() && *(*fodInfos).initdir as i32 != 0 {
        /* Work out the proper path as supplied one might be relative          */
        /* (Here because supplying '.' as dir browses to My Computer)          */
        let mut tmpBuf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut tmpBuf2: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut nameBit: *mut WCHAR = core::ptr::null_mut();
        let mut result: DWORD = 0;

        lstrcpyW(core::ptr::addr_of_mut!(tmpBuf) as LPWSTR, (*fodInfos).initdir as LPCWSTR);
        if PathFileExistsW(core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR) != 0 {
            /* initdir does not have to be a directory. If a file is
             * specified, the dir part is taken */
            if PathIsDirectoryW(core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR) != 0 {
                PathAddBackslashW(core::ptr::addr_of_mut!(tmpBuf) as LPWSTR);
                lstrcatW(core::ptr::addr_of_mut!(tmpBuf) as LPWSTR, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr());
            }
            result = GetFullPathNameW(core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR, MAX_PATH as DWORD, core::ptr::addr_of_mut!(tmpBuf2) as LPWSTR, core::ptr::addr_of_mut!(nameBit));
            if result != 0 {
                *nameBit = 0x00 as WCHAR;
                heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
                (*fodInfos).initdir = heap_alloc((((lstrlenW(core::ptr::addr_of_mut!(tmpBuf2) as LPCWSTR) + 1 as i32) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
                lstrcpyW((*fodInfos).initdir, core::ptr::addr_of_mut!(tmpBuf2) as LPCWSTR);
                handledPath = TRUE as BOOL;

                if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                    ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1884 as ::core::ffi::c_int, b"Value in InitDir changed to %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w((*fodInfos).initdir as *const WCHAR));
                }
            }
        } else if !(*fodInfos).initdir.is_null() {
            heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
            (*fodInfos).initdir = core::ptr::null_mut();

            if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1891 as ::core::ffi::c_int, b"Value in InitDir is not an existing path, changed to (nil)\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
        }
    }

    if handledPath == 0 && ((*fodInfos).initdir.is_null() || *(*fodInfos).initdir == 0) {
        /* 2.5. Win2000+: Recently used defext */
        if win2000plus != 0 {
            (*fodInfos).initdir = heap_alloc(((MAX_PATH as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
            *(*fodInfos).initdir.offset(0 as isize) = '\0' as i32 as WCHAR;

            FILEDLG95_MRU_load_ext((*fodInfos).initdir, MAX_PATH as size_t, (*fodInfos).defext);

            if *(*fodInfos).initdir.offset(0 as isize) as i32 != 0 && PathIsDirectoryW((*fodInfos).initdir as LPCWSTR) != 0 {
                handledPath = TRUE as BOOL;
            } else {
                heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
                (*fodInfos).initdir = core::ptr::null_mut();
            }
        }
    }

    if handledPath == 0 && ((*fodInfos).initdir.is_null() || *(*fodInfos).initdir == 0) {
        /* 3. All except w2k+: if filename contains a path use it */
        if win2000plus == 0 && !(*fodInfos).filename.is_null() && *(*fodInfos).filename as i32 != 0 && !wcspbrk((*fodInfos).filename as *const wchar_t, RUSTCONV_WSTR_B7FC02907B1F.as_ptr()).is_null() {
            let mut tmpBuf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut nameBit: *mut WCHAR = core::ptr::null_mut();
            let mut result: DWORD = 0;

            result = GetFullPathNameW((*fodInfos).filename as LPCWSTR, MAX_PATH as DWORD,
                                     core::ptr::addr_of_mut!(tmpBuf) as LPWSTR, core::ptr::addr_of_mut!(nameBit));
            if result != 0 {
                let mut len: i32 = 0;

                /* nameBit is always shorter than the original filename */
                lstrcpyW((*fodInfos).filename, nameBit as LPCWSTR);
                *nameBit = 0x00 as WCHAR;

                len = lstrlenW(core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR);
                heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
                (*fodInfos).initdir = heap_alloc((((len + 1 as i32) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
                lstrcpyW((*fodInfos).initdir, core::ptr::addr_of_mut!(tmpBuf) as LPCWSTR);

                handledPath = TRUE as BOOL;

                if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                    ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1940 as ::core::ffi::c_int, b"Value in Filename includes path, overriding initdir: %s, %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w((*fodInfos).filename as *const WCHAR), debugstr_w((*fodInfos).initdir as *const WCHAR));
                }
            }
            SetWindowTextW((*fodInfos).DlgInfos.hwndFileName, (*fodInfos).filename as LPCWSTR);
        }

        /* 4. Win2000+: Recently used */
        if handledPath == 0 && win2000plus != 0 {
            (*fodInfos).initdir = heap_alloc(((MAX_PATH as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
            *(*fodInfos).initdir.offset(0 as isize) = '\0' as i32 as WCHAR;

            FILEDLG95_MRU_load_filename((*fodInfos).initdir);

            if *(*fodInfos).initdir.offset(0 as isize) as i32 != 0 && PathFileExistsW((*fodInfos).initdir as LPCWSTR) != 0 {
                handledPath = TRUE as BOOL;
            } else {
                heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
                (*fodInfos).initdir = core::ptr::null_mut();
            }
        }

        /* 5. win98+ and win2000+ if any files of specified filter types in
              current directory, use it                                      */
        if win98plus != 0 && handledPath == 0 && !(*fodInfos).filter.is_null() && *(*fodInfos).filter as i32 != 0 {
            let mut lpstrPos: LPCWSTR = (*fodInfos).filter;
            let mut FindFileData: WIN32_FIND_DATAW = core::mem::zeroed();
            let mut hFind: HANDLE = core::ptr::null_mut();

            while 1 != 0 {
                /* filter is a list...  title\0ext\0......\0\0 */

                /* Skip the title */
                if *lpstrPos == 0 {
                    break;
                } /* end */
                lpstrPos = lpstrPos.offset((lstrlenW(lpstrPos) + 1 as i32) as isize);

                /* See if any files exist in the current dir with this extension */
                if *lpstrPos == 0 {
                    break;
                } /* end */

                hFind = FindFirstFileW(lpstrPos, core::ptr::addr_of_mut!(FindFileData));

                if hFind == INVALID_HANDLE_VALUE as HANDLE {
                    /* None found - continue search */
                    lpstrPos = lpstrPos.offset((lstrlenW(lpstrPos) + 1 as i32) as isize);
                } else {
                    heap_free((*fodInfos).initdir as *mut ::core::ffi::c_void);
                    (*fodInfos).initdir = heap_alloc(((MAX_PATH as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
                    GetCurrentDirectoryW(MAX_PATH as DWORD, (*fodInfos).initdir);

                    handledPath = TRUE as BOOL;

                    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                        ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 1993 as ::core::ffi::c_int, b"No initial dir specified, but files of type %s found in current, so using it\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w(lpstrPos as *const WCHAR));
                    }

                    FindClose(hFind);
                    break;
                }
            }
        }

        /* 6. Win98+ and 2000+: Use personal files dir, others use current dir */
        if handledPath == 0 && (win2000plus != 0 || win98plus != 0) {
            (*fodInfos).initdir = heap_alloc(((MAX_PATH as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;

            if SHGetFolderPathW(hwnd, CSIDL_PERSONAL as i32, 0 as HANDLE, 0 as DWORD, (*fodInfos).initdir) == S_OK as HRESULT {
                if SHGetFolderPathW(hwnd, (CSIDL_DESKTOPDIRECTORY | CSIDL_FLAG_CREATE) as i32, 0 as HANDLE, 0 as DWORD, (*fodInfos).initdir) == S_OK as HRESULT {
                    /* last fallback */
                    GetCurrentDirectoryW(MAX_PATH as DWORD, (*fodInfos).initdir);

                    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                        ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 2010 as ::core::ffi::c_int, b"No personal or desktop dir, using cwd as failsafe: %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w((*fodInfos).initdir as *const WCHAR));
                    }
                } else {
                    TRACE!("No personal dir, using desktop instead: %s\n", debugstr_w((*fodInfos).initdir));
                }
            } else {
                TRACE!("No initial dir specified, using personal files dir of %s\n", debugstr_w((*fodInfos).initdir));
            }

            handledPath = TRUE as BOOL;
        } else if handledPath == 0 {
            (*fodInfos).initdir = heap_alloc(((MAX_PATH as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
            GetCurrentDirectoryW(MAX_PATH as DWORD, (*fodInfos).initdir);
            handledPath = TRUE as BOOL;

            if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 2023 as ::core::ffi::c_int, b"No initial dir specified, using current dir of %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w((*fodInfos).initdir as *const WCHAR));
            }
        }
    }
    SetFocus((*fodInfos).DlgInfos.hwndFileName);

    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/comdlg32/filedlg.c\0".as_ptr() as *const ::core::ffi::c_char, b"FILEDLG95_InitControls\0".as_ptr() as *const ::core::ffi::c_char, 2027 as ::core::ffi::c_int, b"After manipulation, file = %s, dir = %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_w((*fodInfos).filename as *const WCHAR), debugstr_w((*fodInfos).initdir as *const WCHAR));
    }

    /* Must the open as read only check box be checked ?*/
    if ((*(*fodInfos).ofnInfos).Flags & OFN_READONLY as DWORD) != 0 {
        SendDlgItemMessageW(hwnd, IDC_OPENREADONLY as i32, BM_SETCHECK as UINT, TRUE as WPARAM, 0 as LPARAM);
    }

    /* Must the open as read only check box be hidden? */
    if filedialog_is_readonly_hidden(fodInfos) != 0 {
        ShowWindow(GetDlgItem(hwnd, IDC_OPENREADONLY as i32), SW_HIDE as i32);
        EnableWindow(GetDlgItem(hwnd, IDC_OPENREADONLY as i32), FALSE as BOOL);
    }

    /* Must the help button be hidden? */
    if ((*(*fodInfos).ofnInfos).Flags & OFN_SHOWHELP as DWORD) == 0 {
        ShowWindow(GetDlgItem(hwnd, (pshHelp as i32)), SW_HIDE as i32);
        EnableWindow(GetDlgItem(hwnd, (pshHelp as i32)), FALSE as BOOL);
    }

    /* change Open to Save */
    if ((*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG as DWORD) != 0 {
        let mut buf: [WCHAR; 24] = [0; 24];
        LoadStringW(COMDLG32_hInstance, IDS_SAVE_BUTTON as UINT, core::ptr::addr_of_mut!(buf) as LPWSTR, ARRAY_SIZE!(buf) as i32);
        SetDlgItemTextW(hwnd, IDOK as i32, core::ptr::addr_of_mut!(buf) as LPCWSTR);
        LoadStringW(COMDLG32_hInstance, IDS_SAVE_IN as UINT, core::ptr::addr_of_mut!(buf) as LPWSTR, ARRAY_SIZE!(buf) as i32);
        SetDlgItemTextW(hwnd, IDC_LOOKINSTATIC as i32, core::ptr::addr_of_mut!(buf) as LPCWSTR);
    }

    /* Initialize the filter combo box */
    FILEDLG95_FILETYPE_Init(hwnd);
    DoInitAutoCompleteWithCWD(fodInfos, (*fodInfos).DlgInfos.hwndFileName);

    return 0 as LRESULT;
}

unsafe extern "C" fn FILEDLG95_ResizeControls(mut hwnd: HWND, mut wParam: WPARAM, mut lParam: LPARAM) -> LRESULT {
    let mut fodInfos: *mut FileOpenDlgInfos = lParam as *mut FileOpenDlgInfos;

    if !(*fodInfos).DlgInfos.hwndCustomDlg.is_null() {
        let mut rc: RECT = tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut flags: UINT = SWP_NOACTIVATE as UINT;

        ArrangeCtrlPositions(
            (*fodInfos).DlgInfos.hwndCustomDlg,
            hwnd,
            (filedialog_is_readonly_hidden(fodInfos) != 0
                && ((*(*fodInfos).ofnInfos).Flags & (OFN_SHOWHELP as DWORD)) == 0)
                as BOOL,
        );

        /* resize the custom dialog to the parent size */
        if ((*(*fodInfos).ofnInfos).Flags
            & ((OFN_ENABLETEMPLATE | OFN_ENABLETEMPLATEHANDLE) as DWORD))
            != 0
        {
            GetClientRect(hwnd, &raw mut rc);
        } else {
            /* our own fake template is zero sized and doesn't have children, so
             * there is no need to resize it. Picasa depends on it.
             */
            flags |= SWP_NOSIZE as UINT;
            SetRectEmpty(&raw mut rc);
        }
        SetWindowPos(
            (*fodInfos).DlgInfos.hwndCustomDlg,
            HWND_BOTTOM,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            rc.right as ::core::ffi::c_int,
            rc.bottom as ::core::ffi::c_int,
            flags,
        );
    } else {
        /* Resize the height; if opened as read-only, checkbox and help button are
         * hidden and we are not using a custom template nor a customDialog
         */
        if filedialog_is_readonly_hidden(fodInfos) != 0
            && ((*(*fodInfos).ofnInfos).Flags
                & ((OFN_SHOWHELP | OFN_ENABLETEMPLATE | OFN_ENABLETEMPLATEHANDLE) as DWORD))
                == 0
        {
            let mut rectDlg: RECT = tagRECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let mut rectHelp: RECT = tagRECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let mut rectCancel: RECT = tagRECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetWindowRect(hwnd, &raw mut rectDlg);
            GetWindowRect(GetDlgItem(hwnd, (pshHelp as i32)), &raw mut rectHelp);
            GetWindowRect(
                GetDlgItem(hwnd, (IDCANCEL as i32)),
                &raw mut rectCancel,
            );
            /* subtract the height of the help button plus the space between the help
             * button and the cancel button to the height of the dialog
             */
            SetWindowPos(
                hwnd,
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                (rectDlg.right - rectDlg.left) as ::core::ffi::c_int,
                ((rectDlg.bottom - rectDlg.top) - (rectHelp.bottom - rectCancel.bottom))
                    as ::core::ffi::c_int,
                (SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOZORDER) as UINT,
            );
        }
    }
    return TRUE as LRESULT;
}

unsafe extern "C" fn FILEDLG95_FillControls(
    mut hwnd: HWND,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> LRESULT {
    let mut pidlItemId: LPITEMIDLIST = core::ptr::null_mut::<ITEMIDLIST>();
    let mut fodInfos: *mut FileOpenDlgInfos = lParam as *mut FileOpenDlgInfos;
    WINE_TRACE!("dir=%s file=%s\n", debugstr_w((*fodInfos).initdir as *const WCHAR), debugstr_w((*fodInfos).filename as *const WCHAR));

    /* Get the initial directory pidl */
    pidlItemId = GetPidlFromName((*fodInfos).Shell.FOIShellFolder, (*fodInfos).initdir);
    if pidlItemId.is_null() {
        let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        GetCurrentDirectoryW(MAX_PATH as DWORD, &raw mut path as LPWSTR);
        pidlItemId = GetPidlFromName((*fodInfos).Shell.FOIShellFolder, &raw mut path as LPWSTR);
    }

    /* Initialise shell objects */
    FILEDLG95_SHELL_Init(hwnd);

    /* Initialize the Look In combo box */
    FILEDLG95_LOOKIN_Init((*fodInfos).DlgInfos.hwndLookInCB);

    /* Browse to the initial directory */
    IShellBrowser_BrowseObject(
        (*fodInfos).Shell.FOIShellBrowser,
        pidlItemId as PCUIDLIST_RELATIVE,
        SBSP_ABSOLUTE as UINT,
    );

    ILFree(pidlItemId as PIDLIST_RELATIVE);

    return TRUE as LRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_Clean(hwnd: HWND) {
    FILEDLG95_FILETYPE_Clean(hwnd);
    FILEDLG95_LOOKIN_Clean(hwnd);
    FILEDLG95_SHELL_Clean(hwnd);
}

unsafe extern "C" fn filedlg_browse_to_pidl(info: *const FileOpenDlgInfos, pidl: LPITEMIDLIST) {
    IShellBrowser_BrowseObject((*info).Shell.FOIShellBrowser, pidl as PCUIDLIST_RELATIVE, SBSP_ABSOLUTE as UINT);
    if ((*(*info).ofnInfos).Flags & OFN_EXPLORER as DWORD) != 0 {
        SendCustomDlgNotificationMessage((*info).ShellInfos.hwndOwner, CDN_FOLDERCHANGE);
    }
}

unsafe extern "C" fn FILEDLG95_OnWMCommand(hwnd: HWND, wParam: WPARAM) -> LRESULT {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let wNotifyCode: WORD = HIWORD!(wParam); /* notification code */
    let id: WORD = LOWORD!(wParam); /* item, control, or accelerator identifier */

    match (id as ::core::ffi::c_int) as u32 {
        /* OK button */
        IDOK => {
            FILEDLG95_OnOpen(hwnd);
        }
        /* Cancel button */
        IDCANCEL => {
            FILEDLG95_Clean(hwnd);
            EndDialog(hwnd, (FALSE) as INT_PTR);
        }
        /* Filetype combo box */
        IDC_FILETYPE => {
            FILEDLG95_FILETYPE_OnCommand(hwnd, wNotifyCode);
        }
        /* LookIn combo box */
        IDC_LOOKIN => {
            FILEDLG95_LOOKIN_OnCommand(hwnd, wNotifyCode);
        }

        /* --- toolbar --- */
        /* Up folder button */
        FCIDM_TB_UPFOLDER => {
            FILEDLG95_SHELL_UpFolder(hwnd);
        }
        /* New folder button */
        FCIDM_TB_NEWFOLDER => {
            FILEDLG95_SHELL_ExecuteCommand(hwnd, (CMDSTR_NEWFOLDERA).as_ptr() as LPCSTR);
        }
        /* List option button */
        FCIDM_TB_SMALLICON => {
            FILEDLG95_SHELL_ExecuteCommand(hwnd, (CMDSTR_VIEWLISTA).as_ptr() as LPCSTR);
        }
        /* Details option button */
        FCIDM_TB_REPORTVIEW => {
            FILEDLG95_SHELL_ExecuteCommand(hwnd, (CMDSTR_VIEWDETAILSA).as_ptr() as LPCSTR);
        }

        FCIDM_TB_DESKTOP => {
            let mut pidl: LPITEMIDLIST = ::core::ptr::null_mut::<ITEMIDLIST>();

            SHGetSpecialFolderLocation(
                core::ptr::null_mut(),
                (CSIDL_DESKTOP as i32),
                core::ptr::addr_of_mut!(pidl),
            );
            filedlg_browse_to_pidl(fodInfos, pidl);
            ILFree(pidl);
        }

        /* Places bar */
        TBPLACES_CMDID_PLACE0
        | TBPLACES_CMDID_PLACE1
        | TBPLACES_CMDID_PLACE2
        | TBPLACES_CMDID_PLACE3
        | TBPLACES_CMDID_PLACE4 => {
            filedlg_browse_to_pidl(
                fodInfos,
                (*fodInfos).places[(id as ::core::ffi::c_int - (TBPLACES_CMDID_PLACE0 as i32)) as usize],
            );
        }

        edt1 | cmb13 => {}

        _ => {}
    }
    /* Do not use the listview selection anymore */
    (*fodInfos).DlgInfos.dwDlgProp &= !FODPROP_USEVIEW as DWORD;
    return 0 as LRESULT;
}

unsafe extern "C" fn FILEDLG95_OnWMGetIShellBrowser(hwnd: HWND) -> LRESULT {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    WINE_TRACE!("\n");
    SetWindowLongPtrW(
        hwnd,
        DWLP_MSGRESULT,
        (*fodInfos).Shell.FOIShellBrowser as LONG_PTR,
    );
    return TRUE as LRESULT;
}

unsafe extern "C" fn FILEDLG95_SendFileOK(mut hwnd: HWND, mut fodInfos: *mut FileOpenDlgInfos) -> BOOL {
    /* ask the hook if we can close */
    if is_dialog_hooked(fodInfos) != 0 {
        let mut retval: LRESULT = 0 as LRESULT;

        /* First send CDN_FILEOK as MSDN doc says */
        if ((*(*fodInfos).ofnInfos).Flags & (OFN_EXPLORER as DWORD)) != 0 {
            retval = SendCustomDlgNotificationMessage(hwnd, CDN_FILEOK as UINT);
        }
        if retval != 0 {
            return (FALSE) as BOOL;
        }

        /* fodInfos->ofnInfos points to an ASCII or UNICODE structure as appropriate */
        retval = SendMessageW(
            (*fodInfos).DlgInfos.hwndCustomDlg,
            (*fodInfos).HookMsg.fileokstring,
            0 as WPARAM,
            (*fodInfos).ofnInfos as LPARAM,
        );
        if retval != 0 {
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_OnOpenMultipleFiles(
    mut hwnd: HWND,
    mut lpstrFileList: LPWSTR,
    mut nFileCount: UINT,
    mut sizeUsed: UINT,
) -> BOOL {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut lpstrPathSpec: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];
    let mut nCount: UINT = 0;
    let mut nSizePath: UINT = 0;
    WINE_TRACE!("\n");
    if (*fodInfos).unicode != 0 {
        let mut ofn: LPOPENFILENAMEW = (*fodInfos).ofnInfos;
        *(*ofn).lpstrFile.offset(0 as isize) = '\0' as i32 as WCHAR;
    } else {
        let mut ofn_0: LPOPENFILENAMEA = (*fodInfos).ofnInfos as LPOPENFILENAMEA;
        *(*ofn_0).lpstrFile.offset(0 as isize) = '\0' as i32 as CHAR;
    }
    COMDLG32_GetDisplayNameOf(
        (*fodInfos).ShellInfos.pidlAbsCurrent as LPCITEMIDLIST,
        &raw mut lpstrPathSpec as LPWSTR,
    );
    if (*(*fodInfos).ofnInfos).Flags & OFN_NOVALIDATE as DWORD == 0
        && (*(*fodInfos).ofnInfos).Flags & OFN_FILEMUSTEXIST as DWORD != 0
        && (*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG as DWORD == 0
    {
        let mut lpstrTemp: LPWSTR = lpstrFileList;
        nCount = 0 as UINT;
        while nCount < nFileCount {
            let mut pidl: LPITEMIDLIST = ::core::ptr::null_mut::<ITEMIDLIST>();
            pidl = GetPidlFromName((*fodInfos).Shell.FOIShellFolder, lpstrTemp);
            if pidl.is_null() {
                let mut lpstrNotFound: [WCHAR; 100] =
                    [0 as WCHAR; 100];
                let mut lpstrMsg: [WCHAR; 100] =
                    [0 as WCHAR; 100];
                let mut tmp: [WCHAR; 400] = [0 as WCHAR; 400];
                LoadStringW(
                    COMDLG32_hInstance,
                    IDS_FILENOTFOUND as UINT,
                    &raw mut lpstrNotFound as LPWSTR,
                    100 as ::core::ffi::c_int,
                );
                LoadStringW(
                    COMDLG32_hInstance,
                    IDS_VERIFYFILE as UINT,
                    &raw mut lpstrMsg as LPWSTR,
                    100 as ::core::ffi::c_int,
                );
                lstrcpyW(&raw mut tmp as LPWSTR, lpstrTemp as LPCWSTR);
                lstrcatW(
                    &raw mut tmp as LPWSTR,
                    RUSTCONV_WSTR_075DE2B906DB.as_ptr(),
                );
                lstrcatW(
                    &raw mut tmp as LPWSTR,
                    &raw mut lpstrNotFound as *mut WCHAR as LPCWSTR,
                );
                lstrcatW(
                    &raw mut tmp as LPWSTR,
                    RUSTCONV_WSTR_075DE2B906DB.as_ptr(),
                );
                lstrcatW(
                    &raw mut tmp as LPWSTR,
                    &raw mut lpstrMsg as *mut WCHAR as LPCWSTR,
                );
                MessageBoxW(
                    hwnd,
                    &raw mut tmp as *mut WCHAR as LPCWSTR,
                    (*fodInfos).title,
                    (MB_OK | MB_ICONEXCLAMATION) as UINT,
                );
                return FALSE as BOOL;
            }
            /* move to the next file in the list of files */
            lpstrTemp = lpstrTemp.offset(
                (lstrlenW(lpstrTemp as LPCWSTR) + 1 as ::core::ffi::c_int)
                    as isize,
            );
            ILFree(pidl as PIDLIST_RELATIVE);
            nCount = nCount.wrapping_add(1);
        }
    }
    nSizePath = (lstrlenW(&raw mut lpstrPathSpec as *mut WCHAR as LPCWSTR)
        + 1 as ::core::ffi::c_int) as UINT;
    if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER as DWORD == 0 {
        /* For "oldstyle" dialog the components have to
           be separated by blanks (not '\0'!) and short
           filenames have to be used! */
        WINE_FIXME!("Components have to be separated by blanks\n");
    }
    if (*fodInfos).unicode != 0 {
        let mut ofn_1: LPOPENFILENAMEW = (*fodInfos).ofnInfos;
        lstrcpyW(
            (*ofn_1).lpstrFile,
            &raw mut lpstrPathSpec as *mut WCHAR as LPCWSTR,
        );
        memcpy(
            (*ofn_1).lpstrFile.offset(nSizePath as isize) as *mut ::core::ffi::c_void,
            lpstrFileList as *const ::core::ffi::c_void,
            (sizeUsed as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
    } else {
        let mut ofn_2: LPOPENFILENAMEA = (*fodInfos).ofnInfos as LPOPENFILENAMEA;
        if !(*ofn_2).lpstrFile.is_null() {
            nSizePath = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut lpstrPathSpec as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                (*ofn_2).lpstrFile,
                (*ofn_2).nMaxFile as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as UINT;
            if (*ofn_2).nMaxFile > nSizePath as DWORD {
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    lpstrFileList as LPCWSTR,
                    sizeUsed as ::core::ffi::c_int,
                    (*ofn_2).lpstrFile.offset(nSizePath as isize),
                    (*ofn_2).nMaxFile.wrapping_sub(nSizePath as DWORD) as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
            }
        }
    }
    (*(*fodInfos).ofnInfos).nFileOffset = nSizePath as WORD;
    (*(*fodInfos).ofnInfos).nFileExtension = 0 as WORD;
    if FILEDLG95_SendFileOK(hwnd, fodInfos) == 0 {
        return FALSE as BOOL;
    }
    /* clean and exit */
    FILEDLG95_Clean(hwnd);
    return EndDialog(hwnd, TRUE as INT_PTR);
}

unsafe extern "C" fn FILEDLG95_MRU_get_slot(
    module_name: LPCWSTR,
    stored_path: LPWSTR,
    hkey_ret: PHKEY,
) -> WCHAR {
    let mut mru_list: [WCHAR; 32 as usize] = [0; 32 as usize];
    let mut cur_mru_slot: *mut WCHAR = core::ptr::null_mut();
    let mut taken: [BOOL; 25 as usize] = [0; 25 as usize];
    let mut mru_list_size: DWORD = core::mem::size_of::<[WCHAR; 32 as usize]>() as DWORD;
    let mut key_type: DWORD = (-(1 as i32)) as DWORD;
    let mut i: DWORD;
    let mut hkey_tmp: HKEY = core::ptr::null_mut();
    let mut hkey: *mut HKEY;
    let mut ret: LONG;

    if !hkey_ret.is_null() {
        hkey = hkey_ret;
    } else {
        hkey = core::ptr::addr_of_mut!(hkey_tmp);
    }

    if !stored_path.is_null() {
        *stored_path = 0;
    }

    ret = RegCreateKeyW(
        HKEY_CURRENT_USER as HKEY,
        RUSTCONV_WSTR_80BFB0927865.as_ptr(),
        hkey as PHKEY,
    ) as LONG;
    if ret != 0 {
        WARN!("Unable to create MRU key: %ld\n", ret);
        return 0 as WCHAR;
    }

    ret = RegGetValueW(
        *hkey,
        core::ptr::null(),
        RUSTCONV_WSTR_BBAEC67C90FF.as_ptr(),
        RRF_RT_REG_SZ as DWORD,
        core::ptr::addr_of_mut!(key_type),
        (core::ptr::addr_of_mut!(mru_list) as *mut WCHAR as LPBYTE).cast(),
        core::ptr::addr_of_mut!(mru_list_size),
    ) as LONG;
    if ret != 0 || key_type != REG_SZ as DWORD {
        if ret == ERROR_FILE_NOT_FOUND as LONG {
            return 'a' as WCHAR;
        }

        WARN!("Error getting MRUList data: type: %ld, ret: %ld\n", key_type, ret);
        RegCloseKey(*hkey);
        return 0 as WCHAR;
    }

    cur_mru_slot = core::ptr::addr_of_mut!(mru_list) as *mut WCHAR;
    while *cur_mru_slot != 0 {
        let mut value_data: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
        let mut value_name: [WCHAR; 2 as usize] = [0; 2 as usize];
        let mut value_data_size: DWORD = core::mem::size_of::<[WCHAR; MAX_PATH as usize]>() as DWORD;

        *(core::ptr::addr_of_mut!(value_name) as *mut WCHAR) = *cur_mru_slot;

        ret = RegGetValueW(
            *hkey,
            core::ptr::null(),
            core::ptr::addr_of_mut!(value_name) as *mut WCHAR as LPCWSTR,
            RRF_RT_REG_BINARY as DWORD,
            core::ptr::addr_of_mut!(key_type),
            (core::ptr::addr_of_mut!(value_data) as *mut WCHAR as LPBYTE).cast(),
            core::ptr::addr_of_mut!(value_data_size),
        ) as LONG;
        if ret != 0 || key_type != REG_BINARY as DWORD {
            WARN!("Error getting MRU slot data: type: %ld, ret: %ld\n", key_type, ret);
        } else if wcsicmp(
            module_name,
            core::ptr::addr_of_mut!(value_data) as *mut WCHAR,
        ) == 0
        {
            if hkey_ret.is_null() {
                RegCloseKey(*hkey);
            }
            if !stored_path.is_null() {
                lstrcpyW(
                    stored_path,
                    (core::ptr::addr_of_mut!(value_data) as *mut WCHAR)
                        .offset(
                            lstrlenW(
                                core::ptr::addr_of_mut!(value_data) as *mut WCHAR as LPCWSTR,
                            ) as isize
                                + 1 as isize,
                        ) as LPCWSTR,
                );
            }
            return *(core::ptr::addr_of_mut!(value_name) as *mut WCHAR);
        }
        cur_mru_slot = cur_mru_slot.offset(1);
    }

    if hkey_ret.is_null() {
        RegCloseKey(*hkey);
    }

    /* the module name isn't in the registry, so find the next open slot */
    cur_mru_slot = core::ptr::addr_of_mut!(mru_list) as *mut WCHAR;
    while *cur_mru_slot != 0 {
        taken[(*cur_mru_slot as i32 - 'a' as i32) as usize] = TRUE as BOOL;
        cur_mru_slot = cur_mru_slot.offset(1);
    }
    i = 0 as DWORD;
    while i < 25 as DWORD {
        if taken[i as usize] == 0 {
            return i.wrapping_add('a' as DWORD) as WCHAR;
        }
        i = i.wrapping_add(1);
    }

    /* all slots are taken, so return the last one in MRUList */
    cur_mru_slot = cur_mru_slot.offset(-1);
    return *cur_mru_slot;
}

unsafe extern "C" fn FILEDLG95_MRU_save_filename(filename: LPCWSTR) {
    let mut module_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut module_name: *mut WCHAR = core::ptr::null_mut();
    let mut slot: WCHAR = 0;
    let mut slot_name: [WCHAR; 2] = [0; 2];
    let mut ret: LONG = 0;
    let mut hkey: HKEY = core::ptr::null_mut();

    /* get the current executable's name */
    if GetModuleFileNameW(
        GetModuleHandleW(core::ptr::null()) as HINSTANCE,
        core::ptr::addr_of_mut!(module_path) as *mut WCHAR as LPWSTR,
        ARRAY_SIZE!(module_path) as DWORD,
    ) == 0
    {
        WARN!("GotModuleFileName failed: %ld\n", GetLastError());
        return;
    }
    module_name = wcsrchr(
        core::ptr::addr_of_mut!(module_path) as *mut WCHAR as LPCWSTR,
        '\\' as WCHAR,
    ) as *mut WCHAR;
    if module_name.is_null() {
        module_name = core::ptr::addr_of_mut!(module_path) as *mut WCHAR;
    } else {
        module_name = module_name.offset(1 as isize);
    }

    slot = FILEDLG95_MRU_get_slot(
        module_name as LPCWSTR,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hkey),
    );
    if slot == 0 {
        return;
    }
    *(core::ptr::addr_of_mut!(slot_name) as *mut WCHAR) = slot;

    { /* update the slot's info */
        let mut path_ends: *mut WCHAR = core::ptr::null_mut();
        let mut final_0: *mut WCHAR = core::ptr::null_mut();
        let mut path_len: DWORD = 0;
        let mut final_len: DWORD = 0;

        /* use only the path segment of `filename' */
        path_ends = wcsrchr(filename, '\\' as WCHAR) as *mut WCHAR;
        path_len = path_ends.offset_from(filename) as DWORD;

        final_len = path_len
            + lstrlenW(module_name as LPCWSTR) as DWORD
            + 2;

        final_0 = heap_alloc(
            ((final_len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as _,
        ) as *mut WCHAR;
        if final_0.is_null() {
            return;
        }
        lstrcpyW(final_0 as LPWSTR, module_name as LPCWSTR);
        memcpy(
            final_0
                .offset(lstrlenW(final_0 as LPCWSTR) as isize + 1 as isize)
                as *mut core::ffi::c_void,
            filename as *const core::ffi::c_void,
            path_len as usize * core::mem::size_of::<WCHAR>(),
        );
        *final_0.offset((final_len - 1) as isize) = '\0' as WCHAR;

        ret = RegSetValueExW(
            hkey,
            core::ptr::addr_of_mut!(slot_name) as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            REG_BINARY as DWORD,
            final_0 as LPBYTE as *const BYTE,
            (final_len as usize * core::mem::size_of::<WCHAR>()) as DWORD,
        ) as LONG;
        if ret != 0 {
            WARN!(
                "Error saving MRU data to slot %s: %ld\n",
                wine_dbgstr_w(core::ptr::addr_of_mut!(slot_name) as *mut WCHAR),
                ret
            );
            heap_free(final_0 as LPVOID);
            RegCloseKey(hkey);
            return;
        }

        heap_free(final_0 as LPVOID);
    }

    { /* update MRUList value */
        let mut old_mru_list: [WCHAR; 32] = [0; 32];
        let mut new_mru_list: [WCHAR; 32] = [0; 32];
        let mut old_mru_slot: *mut WCHAR = core::ptr::null_mut();
        let mut new_mru_slot: *mut WCHAR = core::ptr::addr_of_mut!(new_mru_list) as *mut WCHAR;
        let mut mru_list_size: DWORD =
            core::mem::size_of::<[WCHAR; 32]>() as DWORD;
        let mut key_type: DWORD = 0;

        ret = RegGetValueW(
            hkey,
            core::ptr::null(),
            RUSTCONV_WSTR_BBAEC67C90FF.as_ptr(),
            RRF_RT_ANY as DWORD,
            core::ptr::addr_of_mut!(key_type),
            (core::ptr::addr_of_mut!(old_mru_list) as *mut WCHAR as LPBYTE).cast(),
            core::ptr::addr_of_mut!(mru_list_size),
        ) as LONG;
        if ret != 0 || key_type != REG_SZ as DWORD {
            if ret == ERROR_FILE_NOT_FOUND as LONG {
                new_mru_list[0 as usize] = slot;
                new_mru_list[1 as usize] = '\0' as WCHAR;
            } else {
                WARN!(
                    "Error getting MRUList data: type: %ld, ret: %ld\n",
                    key_type,
                    ret
                );
                RegCloseKey(hkey);
                return;
            }
        } else {
            /* copy old list data over so that the new slot is at the start
             * of the list */
            let fresh16 = new_mru_slot;
            new_mru_slot = new_mru_slot.offset(1);
            *fresh16 = slot;
            old_mru_slot = core::ptr::addr_of_mut!(old_mru_list) as *mut WCHAR;
            while *old_mru_slot != 0 {
                if *old_mru_slot != slot {
                    let fresh17 = new_mru_slot;
                    new_mru_slot = new_mru_slot.offset(1);
                    *fresh17 = *old_mru_slot;
                }
                old_mru_slot = old_mru_slot.offset(1);
            }
            *new_mru_slot = '\0' as WCHAR;
        }

        ret = RegSetValueExW(
            hkey,
            RUSTCONV_WSTR_BBAEC67C90FF.as_ptr(),
            0 as DWORD,
            REG_SZ as DWORD,
            core::ptr::addr_of_mut!(new_mru_list) as *mut WCHAR as LPBYTE as *const BYTE,
            ((lstrlenW(core::ptr::addr_of_mut!(new_mru_list) as *mut WCHAR as LPCWSTR)
                + 1 as INT) as usize
                * core::mem::size_of::<WCHAR>()) as DWORD,
        ) as LONG;
        if ret != 0 {
            WARN!("Error saving MRUList data: %ld\n", ret);
            RegCloseKey(hkey);
            return;
        }
    }
}

unsafe extern "C" fn FILEDLG95_MRU_load_filename(stored_path: LPWSTR) {
    let mut module_path: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];
    let mut module_name: *mut WCHAR;

    /* get the current executable's name */
    if GetModuleFileNameW(
        GetModuleHandleW(core::ptr::null_mut()) as HINSTANCE,
        module_path.as_mut_ptr() as LPWSTR,
        ARRAY_SIZE!(module_path) as DWORD,
    ) == 0
    {
        WARN!(
            "GotModuleFileName failed: %ld\n",
            GetLastError()
        );
        return;
    }
    module_name = wcsrchr(module_path.as_mut_ptr(), ('\\' as u16) as wchar_t) as *mut WCHAR;
    if module_name.is_null() {
        module_name = module_path.as_mut_ptr();
    } else {
        module_name = module_name.offset(1 as isize);
    }

    FILEDLG95_MRU_get_slot(module_name as LPCWSTR, stored_path, core::ptr::null_mut());
    TRACE!(
        "got MRU path: %s\n",
        wine_dbgstr_w(stored_path as *const WCHAR)
    );
}

unsafe extern "C" fn FILEDLG_InitMRUList() -> BOOL {
    if !s_hComCtl32.is_null() {
        return (TRUE) as BOOL;
    }

    s_hComCtl32 = GetModuleHandleA(b"comctl32\0" as *const u8 as LPCSTR) as HINSTANCE;
    if s_hComCtl32.is_null() {
        return (FALSE) as BOOL;
    }

    s_pCreateMRUListW = ::core::mem::transmute::<FARPROC, CREATEMRULISTW>(
        GetProcAddress(s_hComCtl32, 400 as LPCSTR),
    );
    s_pAddMRUStringW = ::core::mem::transmute::<FARPROC, ADDMRUSTRINGW>(
        GetProcAddress(s_hComCtl32, 401 as LPCSTR),
    );
    s_pFindMRUStringW = ::core::mem::transmute::<FARPROC, FINDMRUSTRINGW>(
        GetProcAddress(s_hComCtl32, 402 as LPCSTR),
    );
    s_pEnumMRUListW = ::core::mem::transmute::<FARPROC, ENUMMRULISTW>(
        GetProcAddress(s_hComCtl32, 403 as LPCSTR),
    );
    s_pFreeMRUList = ::core::mem::transmute::<FARPROC, FREEMRULIST>(
        GetProcAddress(s_hComCtl32, 152 as LPCSTR),
    );
    if s_pCreateMRUListW.is_none()
        || s_pAddMRUStringW.is_none()
        || s_pFindMRUStringW.is_none()
        || s_pEnumMRUListW.is_none()
        || s_pFreeMRUList.is_none()
    {
        s_hComCtl32 = ::core::ptr::null_mut();
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn ExtIsPicture(ext: LPCWSTR) -> BOOL {
    // C: static const WCHAR s_image_exts[][6] (10 entries, NUL-padded)
    static s_image_exts: [[WCHAR; 6]; 10] = [
        ['b' as WCHAR, 'm' as WCHAR, 'p' as WCHAR, 0, 0, 0],
        ['d' as WCHAR, 'i' as WCHAR, 'b' as WCHAR, 0, 0, 0],
        ['j' as WCHAR, 'p' as WCHAR, 'g' as WCHAR, 0, 0, 0],
        ['j' as WCHAR, 'p' as WCHAR, 'e' as WCHAR, 'g' as WCHAR, 0, 0],
        ['j' as WCHAR, 'p' as WCHAR, 'e' as WCHAR, 0, 0, 0],
        ['j' as WCHAR, 'f' as WCHAR, 'i' as WCHAR, 'f' as WCHAR, 0, 0],
        ['p' as WCHAR, 'n' as WCHAR, 'g' as WCHAR, 0, 0, 0],
        ['g' as WCHAR, 'i' as WCHAR, 'f' as WCHAR, 0, 0, 0],
        ['t' as WCHAR, 'i' as WCHAR, 'f' as WCHAR, 0, 0, 0],
        ['t' as WCHAR, 'i' as WCHAR, 'f' as WCHAR, 'f' as WCHAR, 0, 0],
    ];
    let mut i: size_t = 0;

    while i < (ARRAY_SIZE!(s_image_exts) as usize) {
        if lstrcmpiW(ext, core::ptr::addr_of!(s_image_exts[i]) as LPCWSTR) == 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn FILEDLG95_MRU_load_ext(mut stored_path: LPWSTR, mut cchMax: size_t, mut defext: LPCWSTR) {
    let mut hOpenSaveMRT: HKEY = core::ptr::null_mut();
    let mut result: LONG = 0;
    let mut mi: MRUINFOW = core::mem::zeroed();
    let mut hList: HANDLE = core::ptr::null_mut();
    let mut szText: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];
    let mut ret: INT = 0;

    *stored_path.offset(0 as isize) = 0;

    if defext.is_null() || *defext == 0 || FILEDLG_InitMRUList() == 0 {
        return;
    }

    if *defext as ::core::ffi::c_int == '.' as ::core::ffi::c_int {
        defext = defext.offset(1);
    }

    result = RegOpenKeyW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(s_subkey) as LPCWSTR,
        core::ptr::addr_of_mut!(hOpenSaveMRT),
    ) as LONG;
    if result == 0 && !hOpenSaveMRT.is_null() {
        ZeroMemory!(
            core::ptr::addr_of_mut!(mi) as *mut ::core::ffi::c_void,
            core::mem::size_of::<MRUINFOW>() as size_t,
        );
        mi.cbSize = core::mem::size_of::<MRUINFOW>() as DWORD;
        mi.uMax = 26 as UINT;
        mi.fFlags = MRU_STRING as UINT;
        mi.hKey = hOpenSaveMRT;
        mi.lpszSubKey = defext;
        mi.u.string_cmpfn = Some(lstrcmpiW);
        hList = (s_pCreateMRUListW.unwrap_unchecked())(core::ptr::addr_of_mut!(mi));
        if !hList.is_null() {
            ret = (s_pEnumMRUListW.unwrap_unchecked())(
                hList,
                0 as INT,
                szText.as_mut_ptr() as LPVOID,
                core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD,
            );
            if ret > 0 {
                lstrcpynW(
                    stored_path,
                    szText.as_mut_ptr() as LPCWSTR,
                    cchMax as ::core::ffi::c_int,
                );
                PathRemoveFileSpecW(stored_path);
            }
            (s_pFreeMRUList.unwrap_unchecked())(hList);
        }

        RegCloseKey(hOpenSaveMRT);
    }

    if *stored_path.offset(0 as isize) == 0 {
        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        if ExtIsPicture(defext) != 0 {
            SHGetSpecialFolderLocation(
                core::ptr::null_mut(),
                CSIDL_MYPICTURES as ::core::ffi::c_int,
                core::ptr::addr_of_mut!(pidl),
            );
        } else {
            SHGetSpecialFolderLocation(
                core::ptr::null_mut(),
                CSIDL_MYDOCUMENTS as ::core::ffi::c_int,
                core::ptr::addr_of_mut!(pidl),
            );
        }
        SHGetPathFromIDListW(pidl as PCIDLIST_ABSOLUTE, stored_path);
        ILFree(pidl as PIDLIST_RELATIVE);
    }
}

unsafe extern "C" fn FILEDLG95_MRU_save_ext(mut filename: LPCWSTR) {
    let mut hOpenSaveMRT: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut result: LONG = 0;
    let mut mi: MRUINFOW = core::mem::zeroed::<MRUINFOW>();
    let mut hList: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut defext: LPCWSTR = PathFindExtensionW(filename) as LPCWSTR;

    if defext.is_null() || *defext == 0 || FILEDLG_InitMRUList() == 0 {
        return;
    }

    if *defext as core::ffi::c_int == '.' as i32 {
        defext = defext.offset(1);
    }

    result = RegOpenKeyW(
        HKEY_CURRENT_USER,
        &raw const s_subkey as LPCWSTR,
        &raw mut hOpenSaveMRT,
    ) as LONG;
    if result == 0 && !hOpenSaveMRT.is_null() {
        ZeroMemory!(
            &raw mut mi as *mut core::ffi::c_void,
            core::mem::size_of::<MRUINFOW>() as usize,
        );
        mi.cbSize = core::mem::size_of::<MRUINFOW>() as DWORD;
        mi.uMax = 26 as UINT;
        mi.fFlags = MRU_STRING as UINT;
        mi.hKey = hOpenSaveMRT;
        mi.lpszSubKey = defext;
        mi.u.string_cmpfn =
            Some(lstrcmpiW);
        hList = Some(s_pCreateMRUListW.unwrap_unchecked())
            .unwrap_unchecked()(&raw mut mi);
        if !hList.is_null() {
            Some(s_pAddMRUStringW.unwrap_unchecked())
                .unwrap_unchecked()(hList, filename);
            Some(s_pFreeMRUList.unwrap_unchecked())
                .unwrap_unchecked()(hList);
        }

        mi.cbSize = core::mem::size_of::<MRUINFOW>() as DWORD;
        mi.uMax = 26 as UINT;
        mi.fFlags = MRU_STRING as UINT;
        mi.hKey = hOpenSaveMRT;
        mi.lpszSubKey = &raw const s_szAst as *const WCHAR as LPCWSTR;
        mi.u.string_cmpfn =
            Some(lstrcmpiW);
        hList = Some(s_pCreateMRUListW.unwrap_unchecked())
            .unwrap_unchecked()(&raw mut mi);
        if !hList.is_null() {
            Some(s_pAddMRUStringW.unwrap_unchecked())
                .unwrap_unchecked()(hList, filename);
            Some(s_pFreeMRUList.unwrap_unchecked())
                .unwrap_unchecked()(hList);
        }

        RegCloseKey(hOpenSaveMRT);
    }
}
#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_OnOpenMessage(hwnd: HWND, idCaption: ::core::ffi::c_int, idText: ::core::ffi::c_int) {
    let mut strMsgTitle: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut strMsgText: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    if idCaption != 0 {
        LoadStringW(
            COMDLG32_hInstance,
            idCaption as UINT,
            core::ptr::addr_of_mut!(strMsgTitle) as LPWSTR,
            ARRAY_SIZE!(strMsgTitle) as ::core::ffi::c_int,
        );
    } else {
        strMsgTitle[0 as usize] = 0 as WCHAR;
    }
    LoadStringW(
        COMDLG32_hInstance,
        idText as UINT,
        core::ptr::addr_of_mut!(strMsgText) as LPWSTR,
        ARRAY_SIZE!(strMsgText) as ::core::ffi::c_int,
    );
    MessageBoxW(
        hwnd,
        core::ptr::addr_of_mut!(strMsgText) as *mut WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!(strMsgTitle) as *mut WCHAR as LPCWSTR,
        (MB_OK | MB_ICONHAND) as UINT,
    );
}

unsafe extern "C" fn FILEDLG95_GetFallbackExtension(
    mut fodInfos: *mut FileOpenDlgInfos,
    mut lpstrPathAndFile: LPWSTR,
) -> LPWSTR {
    let mut lpstrFilter: LPWSTR = core::ptr::null_mut();
    let mut the_ext: LPWSTR = core::ptr::null_mut();
    let mut pchDot: LPWSTR = core::ptr::null_mut();
    if (*fodInfos).defext.is_null() {
        return core::ptr::null_mut();
    }
    lpstrFilter = CBGetItemDataPtr!(
        (*fodInfos).DlgInfos.hwndFileTypeCB,
        (*(*fodInfos).ofnInfos)
            .nFilterIndex
            .wrapping_sub(1 as DWORD) as WPARAM,
    ) as LPWSTR;
    if lpstrFilter != CB_ERR as LPWSTR
        && !lpstrFilter.is_null()
        && *lpstrFilter as ::core::ffi::c_int != 0
    {
        let mut pchSemicolon: LPWSTR = wcschr(lpstrFilter, 0x003Bu16) as LPWSTR;

        if !pchSemicolon.is_null() {
            *pchSemicolon = UNICODE_NULL as WCHAR;
        }

        pchDot = wcschr(lpstrFilter, 0x002Eu16) as LPWSTR;

        if !pchDot.is_null()
            && *pchDot.offset(1 as isize) as ::core::ffi::c_int != 0
            && !wcschr(pchDot, 0x002Au16).is_null()
            && !wcschr(pchDot, 0x003Fu16).is_null()
        {
            the_ext = StrDupW(pchDot.offset(1 as isize) as *const WCHAR) as LPWSTR;
        }

        if !pchSemicolon.is_null() {
            *pchSemicolon = 0x003Bu16;
        }
    }

    if the_ext.is_null()
        && (pchDot.is_null()
            || *pchDot.offset(1 as isize) as ::core::ffi::c_int != 0)
    {
        the_ext = StrDupW((*fodInfos).defext as *const WCHAR) as LPWSTR;
    }

    return the_ext;
}

unsafe extern "C" fn FILEDLG95_AddDotExtIfNeeded(fodInfos: *mut FileOpenDlgInfos, lpstrPathAndFile: LPWSTR) -> BOOL {
    let mut ret: BOOL = (FALSE as i32);
    let mut ext: LPWSTR = PathFindExtensionW(lpstrPathAndFile);
    let mut PathLength: ::core::ffi::c_int = lstrlenW(lpstrPathAndFile);
    let mut the_ext: LPWSTR = FILEDLG95_GetFallbackExtension(fodInfos, lpstrPathAndFile);

    if !the_ext.is_null()
        && *the_ext != 0
        && (*ext == UNICODE_NULL
            || lstrcmpiW(ext.offset(1 as isize) as LPCWSTR, the_ext as LPCWSTR) != 0)
    {
        if (strlenW(lpstrPathAndFile as LPCWSTR) + 1 + strlenW(the_ext as LPCWSTR) + 1) as UINT
            <= (*(*fodInfos).ofnInfos).nMaxFile
        {
            /* Make the extension lowercase */
            CharLowerW(the_ext);
            /* Append it (with dot) to the file */
            lstrcatW(lpstrPathAndFile, RUSTCONV_WSTR_C245AFF91259.as_ptr());
            lstrcatW(lpstrPathAndFile, the_ext as LPCWSTR);
            /* update ext */
            ext = PathFindExtensionW(lpstrPathAndFile as LPCWSTR);
            ret = (TRUE as i32);
        }
    }

    LocalFree(the_ext as HLOCAL);

    /* In Open dialog: if file does not exist try without extension */
    if ((*fodInfos).DlgInfos.dwDlgProp & (FODPROP_SAVEDLG as DWORD)) == 0
        && PathFileExistsW(lpstrPathAndFile as LPCWSTR) == 0
    {
        *lpstrPathAndFile.offset(PathLength as isize) = UNICODE_NULL;
        ret = (FALSE as i32);
    }

    /* Set/clear the output OFN_EXTENSIONDIFFERENT flag */
    if *ext != 0 {
        ext = ext.offset(1);
    }
    if lstrcmpiW((*fodInfos).defext, ext as LPCWSTR) == 0 {
        (*(*fodInfos).ofnInfos).Flags &= !(OFN_EXTENSIONDIFFERENT as DWORD);
    } else {
        (*(*fodInfos).ofnInfos).Flags |= OFN_EXTENSIONDIFFERENT as DWORD;
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_ValidatePathAction(
    fodInfos: *mut FileOpenDlgInfos,
    lpstrPathAndFile: LPWSTR,
    ppsf: *mut *mut IShellFolder,
    hwnd: HWND,
    flags: DWORD,
    isSaveDlg: BOOL,
    defAction: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut nOpenAction: ::core::ffi::c_int = defAction;
    let mut lpszTemp: LPWSTR = ::core::ptr::null_mut();
    let mut lpszTemp1: LPWSTR = ::core::ptr::null_mut();
    let mut pidl: LPITEMIDLIST = ::core::ptr::null_mut();

    /* check for invalid chars */
    if !(wcspbrk(
        lpstrPathAndFile.offset(3 as isize),
        RUSTCONV_WSTR_B66F6C749323.as_ptr(),
    ))
    .is_null()
        && (flags & OFN_NOVALIDATE) == 0
    {
        FILEDLG95_OnOpenMessage(hwnd, (IDS_INVALID_FILENAME_TITLE as i32), (IDS_INVALID_FILENAME as i32));
        return (FALSE as i32);
    }

    if SHGetDesktopFolder(ppsf) < 0 {
        return (FALSE as i32);
    }

    lpszTemp = lpstrPathAndFile;
    lpszTemp1 = lpszTemp;
    while !lpszTemp1.is_null() {
        let mut lpsfChild: LPSHELLFOLDER = ::core::ptr::null_mut();
        let mut lpwstrTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut dwEaten: DWORD = 0;
        let mut dwAttributes: DWORD = 0;
        let mut p: LPWSTR = ::core::ptr::null_mut();

        lstrcpyW(core::ptr::addr_of_mut!(lpwstrTemp) as LPWSTR, lpszTemp);
        if lpszTemp == lpstrPathAndFile && {
            p = PathSkipRootW(core::ptr::addr_of_mut!(lpwstrTemp) as LPCWSTR);
            !p.is_null()
        } {
            *p = 0 as WCHAR;
        } else {
            p = PathFindNextComponentW(core::ptr::addr_of_mut!(lpwstrTemp) as LPCWSTR);
            if p.is_null() {
                break;
            }
            *p = 0 as WCHAR;
        }
        lpszTemp = lpszTemp.offset(
            lstrlenW(core::ptr::addr_of_mut!(lpwstrTemp) as LPCWSTR) as isize,
        );

        /* There are no wildcards when OFN_NOVALIDATE is set */
        if (*lpszTemp as ::core::ffi::c_int) == 0
            && (flags & OFN_NOVALIDATE) == 0
        {
            /* if the last element is a wildcard do a search */
            if !(wcspbrk(lpszTemp1 as LPCWSTR, RUSTCONV_WSTR_2CBECA8C1D10.as_ptr())).is_null() {
                nOpenAction = (ONOPEN_SEARCH as i32);
                break;
            }
        }
        lpszTemp1 = lpszTemp;

        /* append a backslash to drive letters */
        if lstrlenW(core::ptr::addr_of_mut!(lpwstrTemp) as LPCWSTR)
            == 2
            && (lpwstrTemp[1 as usize] as ::core::ffi::c_int) == ':' as ::core::ffi::c_int
            && ((lpwstrTemp[0 as usize] as ::core::ffi::c_int) >= 'a' as ::core::ffi::c_int
                && (lpwstrTemp[0 as usize] as ::core::ffi::c_int) <= 'z' as ::core::ffi::c_int
                || (lpwstrTemp[0 as usize] as ::core::ffi::c_int) >= 'A' as ::core::ffi::c_int
                    && (lpwstrTemp[0 as usize] as ::core::ffi::c_int) <= 'Z' as ::core::ffi::c_int)
        {
            PathAddBackslashW(core::ptr::addr_of_mut!(lpwstrTemp) as LPWSTR);
        }

        dwAttributes = (SFGAO_FOLDER | SFGAO_FILESYSANCESTOR) as DWORD;
        if IShellFolder_ParseDisplayName(
            *ppsf,
            hwnd,
            ::core::ptr::null_mut(),
            core::ptr::addr_of_mut!(lpwstrTemp) as LPOLESTR,
            core::ptr::addr_of_mut!(dwEaten),
            core::ptr::addr_of_mut!(pidl),
            core::ptr::addr_of_mut!(dwAttributes),
        ) >= 0
        {
            /* the path component is valid, we have a pidl of the next path component */
            if (dwAttributes & (SFGAO_FOLDER | SFGAO_FILESYSANCESTOR))
                == (SFGAO_FOLDER | SFGAO_FILESYSANCESTOR)
            {
                if IShellFolder_BindToObject(
                    *ppsf,
                    pidl,
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(IID_IShellFolder),
                    core::ptr::addr_of_mut!(lpsfChild) as *mut LPVOID,
                ) < 0
                {
                    ERR!("bind to failed\n"); /* should not fail */
                    break;
                }
                IShellFolder_Release(*ppsf);
                *ppsf = lpsfChild as *mut IShellFolder;
                lpsfChild = ::core::ptr::null_mut();
            } else {
                /* end dialog, return value */
                nOpenAction = (ONOPEN_OPEN as i32);
                break;
            }
            ILFree(pidl);
            pidl = ::core::ptr::null_mut();
        } else if (flags & OFN_NOVALIDATE) == 0 {
            if *lpszTemp as ::core::ffi::c_int != 0 /* points to trailing null for last path element */
                || (lpwstrTemp[(lstrlenW(
                    core::ptr::addr_of_mut!(lpwstrTemp) as LPCWSTR,
                ) - 1) as usize] as ::core::ffi::c_int)
                    == '\\' as ::core::ffi::c_int
            /* or if last element ends in '\' */
            {
                if (flags & OFN_PATHMUSTEXIST) != 0 {
                    FILEDLG95_OnOpenMessage(hwnd, 0, (IDS_PATHNOTEXISTING as i32));
                    break;
                }
            } else {
                if (flags & OFN_FILEMUSTEXIST) != 0 && isSaveDlg == 0 {
                    FILEDLG95_AddDotExtIfNeeded(fodInfos, lpstrPathAndFile);
                    if PathFileExistsW(lpstrPathAndFile as LPCWSTR) == 0 {
                        FILEDLG95_OnOpenMessage(hwnd, 0, (IDS_FILENOTEXISTING as i32));
                        break;
                    }
                }
            }
            /* change to the current folder */
            nOpenAction = (ONOPEN_OPEN as i32);
            break;
        } else {
            nOpenAction = (ONOPEN_OPEN as i32);
            break;
        }
    }
    ILFree(pidl);

    return nOpenAction;
}
#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_OnOpen(hwnd: HWND) -> BOOL {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut lpstrFileList: LPWSTR = ::core::ptr::null_mut();
    let mut nFileCount: UINT = 0;
    let mut sizeUsed: UINT = 0;
    let mut ret: BOOL = (TRUE as i32);
    let mut lpstrPathAndFile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut lpsf: LPSHELLFOLDER = ::core::ptr::null_mut();
    let mut nOpenAction: ::core::ffi::c_int = 0;

    'ret: {
        /* try to browse the selected item */
        if BrowseSelectedFolder(hwnd) != 0 {
            return (FALSE) as BOOL;
        }

        /* get the files from the edit control */
        nFileCount = FILEDLG95_FILENAME_GetFileNames(hwnd, &raw mut lpstrFileList, &raw mut sizeUsed) as UINT;

        if nFileCount == 0 {
            return (FALSE) as BOOL;
        }

        if nFileCount > 1 {
            ret = FILEDLG95_OnOpenMultipleFiles(hwnd, lpstrFileList, nFileCount, sizeUsed);
            break 'ret;
        }

        /*
          Step 1:  Build a complete path name from the current folder and
          the filename or path in the edit box.
        */
        COMDLG32_GetCanonicalPath(
            (*fodInfos).ShellInfos.pidlAbsCurrent as PCIDLIST_ABSOLUTE,
            lpstrFileList,
            &raw mut lpstrPathAndFile as LPWSTR,
        );
        heap_free(lpstrFileList as *mut ::core::ffi::c_void);

        /*
          Step 2: here we have a cleaned up path
        */
        if nFileCount != 0
            && ((*(*fodInfos).ofnInfos).Flags & OFN_NOVALIDATE) != 0
            && ((*(*fodInfos).ofnInfos).Flags & OFN_FILEMUSTEXIST) == 0
        {
            nOpenAction = (ONOPEN_OPEN as i32);
        } else {
            nOpenAction = (ONOPEN_BROWSE as i32);
        }

        nOpenAction = FILEDLG95_ValidatePathAction(
            fodInfos,
            &raw mut lpstrPathAndFile as LPWSTR,
            &raw mut lpsf,
            hwnd,
            (*(*fodInfos).ofnInfos).Flags,
            ((*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG) as BOOL,
            nOpenAction,
        );
        if nOpenAction == 0 {
            break 'ret;
        }

        /*
          Step 3: here we have a cleaned up and validated path
        */
        let mut sw_at: u8 = if nOpenAction == (ONOPEN_SEARCH as i32) {
            0
        } else if nOpenAction == (ONOPEN_BROWSE as i32) {
            1
        } else if nOpenAction == (ONOPEN_OPEN as i32) {
            2
        } else {
            3
        };

        'sw: {
            /* case COMMENT_TOKEN_ECHO____: set the current filter to the file mask and refresh */
            if sw_at == 0 {
                TRACE!(
                    "ONOPEN_SEARCH %s\n",
                    debugstr_w(&raw mut lpstrPathAndFile as LPWSTR)
                );
                {
                    let mut iPos: ::core::ffi::c_int;
                    let mut lpszTemp: LPWSTR =
                        PathFindFileNameW(&raw mut lpstrPathAndFile as LPWSTR);
                    let mut len: DWORD;

                    /* replace the current filter */
                    heap_free((*fodInfos).ShellInfos.lpstrCurrentFilter as *mut ::core::ffi::c_void);
                    len = (lstrlenW(lpszTemp as LPCWSTR) + 1) as DWORD;
                    (*fodInfos).ShellInfos.lpstrCurrentFilter = heap_alloc(
                        ((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
                    ) as LPWSTR;
                    lstrcpyW((*fodInfos).ShellInfos.lpstrCurrentFilter, lpszTemp as LPCWSTR);

                    /* set the filter cb to the extension when possible */
                    iPos = FILEDLG95_FILETYPE_SearchExt(
                        (*fodInfos).DlgInfos.hwndFileTypeCB,
                        lpszTemp as LPCWSTR,
                    );
                    if -1 < iPos {
                        SendMessageW(
                            (*fodInfos).DlgInfos.hwndFileTypeCB,
                            CB_SETCURSEL,
                            iPos as WPARAM,
                            0,
                        );
                    }
                }
                /* fall through */
                sw_at = 1;
            }

            /* case COMMENT_TOKEN_ECHO____: browse to the highest folder we could bind to */
            if sw_at == 1 {
                TRACE!("ONOPEN_BROWSE\n");
                {
                    let mut ppf2: *mut IPersistFolder2 = ::core::ptr::null_mut();
                    if IShellFolder_QueryInterface(
                        lpsf as *mut IShellFolder,
                        &raw const IID_IPersistFolder2,
                        &raw mut ppf2 as *mut *mut ::core::ffi::c_void,
                    ) >= 0
                    {
                        let mut pidlCurrent: LPITEMIDLIST = ::core::ptr::null_mut();
                        IPersistFolder2_GetCurFolder(ppf2, &raw mut pidlCurrent);
                        IPersistFolder2_Release(ppf2);
                        if ILIsEqual(
                            pidlCurrent as PCIDLIST_ABSOLUTE,
                            (*fodInfos).ShellInfos.pidlAbsCurrent as PCIDLIST_ABSOLUTE,
                        ) == 0
                        {
                            if (IShellBrowser_BrowseObject(
                                (*fodInfos).Shell.FOIShellBrowser,
                                pidlCurrent as PCUIDLIST_RELATIVE,
                                SBSP_ABSOLUTE,
                            ) >= 0)
                                && ((*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER) != 0
                            {
                                SendCustomDlgNotificationMessage(hwnd, CDN_FOLDERCHANGE);
                                SendMessageA(
                                    (*fodInfos).DlgInfos.hwndFileName,
                                    WM_SETTEXT,
                                    0,
                                    b"\0".as_ptr() as LPARAM,
                                );
                            }
                        } else if nOpenAction == (ONOPEN_SEARCH as i32) {
                            if !(*fodInfos).Shell.FOIShellView.is_null() {
                                IShellView_Refresh((*fodInfos).Shell.FOIShellView);
                            }
                        }
                        ILFree(pidlCurrent as PIDLIST_RELATIVE);
                        if filename_is_edit(fodInfos) != 0 {
                            SendMessageW(
                                (*fodInfos).DlgInfos.hwndFileName,
                                EM_SETSEL,
                                0,
                                -1,
                            );
                        } else {
                            let mut hwnd: HWND;

                            hwnd = SendMessageA(
                                (*fodInfos).DlgInfos.hwndFileName,
                                CBEM_GETEDITCONTROL,
                                0,
                                0,
                            ) as HWND;
                            SendMessageW(
                                hwnd,
                                EM_SETSEL,
                                0,
                                -1,
                            );
                        }
                    }
                }
                ret = (FALSE as i32);
                break 'sw;
            }

            /* case COMMENT_TOKEN_ECHO____: fill in the return struct and close the dialog */
            if sw_at == 2 {
                TRACE!(
                    "ONOPEN_OPEN %s\n",
                    debugstr_w(&raw mut lpstrPathAndFile as LPWSTR)
                );
                {
                    /* update READONLY check box flag */
                    if (SendMessageW(
                        GetDlgItem(hwnd, (IDC_OPENREADONLY as i32)),
                        BM_GETCHECK,
                        0,
                        0,
                    ) & 0x03)
                        == (BST_CHECKED as LRESULT)
                    {
                        (*(*fodInfos).ofnInfos).Flags |= OFN_READONLY;
                    } else {
                        (*(*fodInfos).ofnInfos).Flags &= !OFN_READONLY;
                    }

                    /* Attach the file extension with file name*/
                    /* Add extension if necessary */
                    FILEDLG95_AddDotExtIfNeeded(fodInfos, &raw mut lpstrPathAndFile as LPWSTR);
                    /* update dialog data */
                    SetWindowTextW(
                        (*fodInfos).DlgInfos.hwndFileName,
                        PathFindFileNameW(&raw mut lpstrPathAndFile as LPWSTR) as LPCWSTR,
                    );

                    /* In Save dialog: check if the file already exists */
                    if ((*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG) != 0
                        && ((*(*fodInfos).ofnInfos).Flags & OFN_OVERWRITEPROMPT) != 0
                        && PathFileExistsW(&raw mut lpstrPathAndFile as LPWSTR) != 0
                    {
                        let mut lpstrOverwrite: [WCHAR; 100] = [0; 100];
                        let mut answer: ::core::ffi::c_int = 0;

                        LoadStringW(
                            COMDLG32_hInstance,
                            IDS_OVERWRITEFILE,
                            &raw mut lpstrOverwrite as LPWSTR,
                            100,
                        );
                        answer = MessageBoxW(
                            hwnd,
                            &raw mut lpstrOverwrite as LPCWSTR,
                            (*fodInfos).title as LPCWSTR,
                            MB_YESNO | MB_ICONEXCLAMATION,
                        );
                        if answer == (IDNO as i32) || answer == (IDCANCEL as i32) {
                            ret = (FALSE as i32);
                            break 'ret;
                        }
                    }

                    /* In Open dialog: check if it should be created if it doesn't exist */
                    if ((*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG) == 0
                        && ((*(*fodInfos).ofnInfos).Flags & OFN_CREATEPROMPT) != 0
                        && PathFileExistsW(&raw mut lpstrPathAndFile as LPWSTR) == 0
                    {
                        let mut lpstrCreate: [WCHAR; 100] = [0; 100];
                        let mut answer: ::core::ffi::c_int = 0;

                        LoadStringW(
                            COMDLG32_hInstance,
                            IDS_CREATEFILE,
                            &raw mut lpstrCreate as LPWSTR,
                            100,
                        );
                        answer = MessageBoxW(
                            hwnd,
                            &raw mut lpstrCreate as LPCWSTR,
                            (*fodInfos).title as LPCWSTR,
                            MB_YESNO | MB_ICONEXCLAMATION,
                        );
                        if answer == (IDNO as i32) || answer == (IDCANCEL as i32) {
                            ret = (FALSE as i32);
                            break 'ret;
                        }
                    }

                    /* Check that the size of the file does not exceed buffer size.
                       (Allow for extra \0 if OFN_MULTISELECT is set.) */
                    if (lstrlenW(&raw mut lpstrPathAndFile as LPWSTR) as DWORD)
                        < (*(*fodInfos).ofnInfos).nMaxFile.wrapping_sub(
                            (if ((*(*fodInfos).ofnInfos).Flags & OFN_ALLOWMULTISELECT) != 0 {
                                1
                            } else {
                                0
                            }) as DWORD,
                        )
                    {
                        /* fill destination buffer */
                        if !(*(*fodInfos).ofnInfos).lpstrFile.is_null() {
                            if (*fodInfos).unicode != 0 {
                                let mut ofn: LPOPENFILENAMEW = (*fodInfos).ofnInfos;

                                lstrcpynW(
                                    (*ofn).lpstrFile,
                                    &raw mut lpstrPathAndFile as LPWSTR as LPCWSTR,
                                    (*ofn).nMaxFile as ::core::ffi::c_int,
                                );
                                if ((*ofn).Flags & OFN_ALLOWMULTISELECT) != 0 {
                                    *(*ofn).lpstrFile.offset(
                                        (lstrlenW((*ofn).lpstrFile as LPCWSTR)
                                            + 1) as isize,
                                    ) = '\0' as i32 as WCHAR;
                                }
                            } else {
                                let mut ofn: LPOPENFILENAMEA = (*fodInfos).ofnInfos as LPOPENFILENAMEA;

                                WideCharToMultiByte(
                                    CP_ACP,
                                    0,
                                    &raw mut lpstrPathAndFile as LPWSTR as LPCWSTR,
                                    -1,
                                    (*ofn).lpstrFile,
                                    (*ofn).nMaxFile as ::core::ffi::c_int,
                                    ::core::ptr::null(),
                                    ::core::ptr::null_mut(),
                                );
                                if ((*ofn).Flags & OFN_ALLOWMULTISELECT) != 0 {
                                    *(*ofn).lpstrFile.offset(
                                        (lstrlenA((*ofn).lpstrFile as LPCSTR)
                                            + 1) as isize,
                                    ) = '\0' as i32 as CHAR;
                                }
                            }
                        }

                        if (*fodInfos).unicode != 0 {
                            let mut lpszTemp: LPWSTR = ::core::ptr::null_mut();

                            /* set filename offset */
                            lpszTemp = PathFindFileNameW(&raw mut lpstrPathAndFile as LPWSTR as LPCWSTR);
                            (*(*fodInfos).ofnInfos).nFileOffset = (lpszTemp.offset_from(
                                &raw mut lpstrPathAndFile as LPWSTR,
                            ) as isize) as WORD;

                            /* set extension offset */
                            lpszTemp = PathFindExtensionW(&raw mut lpstrPathAndFile as LPWSTR as LPCWSTR);
                            (*(*fodInfos).ofnInfos).nFileExtension = (if *lpszTemp != 0 {
                                (lpszTemp.offset_from(&raw mut lpstrPathAndFile as LPWSTR) as isize)
                                    + 1 as isize
                            } else {
                                0 as isize
                            }) as WORD;
                        } else {
                            let mut lpszTemp: LPSTR = ::core::ptr::null_mut();
                            let mut tempFileA: [CHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

                            /* avoid using fodInfos->ofnInfos->lpstrFile since it can be NULL */
                            WideCharToMultiByte(
                                CP_ACP,
                                0,
                                &raw mut lpstrPathAndFile as LPWSTR as LPCWSTR,
                                -1,
                                &raw mut tempFileA as LPSTR,
                                ::core::mem::size_of::<[CHAR; (MAX_PATH) as _]>() as ::core::ffi::c_int,
                                ::core::ptr::null(),
                                ::core::ptr::null_mut(),
                            );

                            /* set filename offset */
                            lpszTemp = PathFindFileNameA(&raw mut tempFileA as LPSTR as LPCSTR);
                            (*(*fodInfos).ofnInfos).nFileOffset =
                                (lpszTemp.offset_from(&raw mut tempFileA as LPSTR) as isize) as WORD;

                            /* set extension offset */
                            lpszTemp = PathFindExtensionA(&raw mut tempFileA as LPSTR as LPCSTR);
                            (*(*fodInfos).ofnInfos).nFileExtension = (if *lpszTemp != 0 {
                                (lpszTemp.offset_from(&raw mut tempFileA as LPSTR) as isize)
                                    + 1 as isize
                            } else {
                                0 as isize
                            }) as WORD;
                        }

                        /* set the lpstrFileTitle */
                        if !(*(*fodInfos).ofnInfos).lpstrFileTitle.is_null() {
                            let mut lpstrFileTitle: LPWSTR =
                                PathFindFileNameW(&raw mut lpstrPathAndFile as LPWSTR as LPCWSTR);
                            if (*fodInfos).unicode != 0 {
                                let mut ofn: LPOPENFILENAMEW = (*fodInfos).ofnInfos;
                                lstrcpynW(
                                    (*ofn).lpstrFileTitle,
                                    lpstrFileTitle as LPCWSTR,
                                    (*ofn).nMaxFileTitle as ::core::ffi::c_int,
                                );
                            } else {
                                let mut ofn: LPOPENFILENAMEA = (*fodInfos).ofnInfos as LPOPENFILENAMEA;
                                WideCharToMultiByte(
                                    CP_ACP,
                                    0,
                                    lpstrFileTitle as LPCWSTR,
                                    -1,
                                    (*ofn).lpstrFileTitle,
                                    (*ofn).nMaxFileTitle as ::core::ffi::c_int,
                                    ::core::ptr::null(),
                                    ::core::ptr::null_mut(),
                                );
                            }
                        }

                        /* copy currently selected filter to lpstrCustomFilter */
                        if !(*(*fodInfos).ofnInfos).lpstrCustomFilter.is_null() {
                            let mut ofn: LPOPENFILENAMEA = (*fodInfos).ofnInfos as LPOPENFILENAMEA;
                            let mut len: ::core::ffi::c_int = WideCharToMultiByte(
                                CP_ACP,
                                0,
                                (*fodInfos).ShellInfos.lpstrCurrentFilter as LPCWSTR,
                                -1,
                                ::core::ptr::null_mut(),
                                0,
                                ::core::ptr::null(),
                                ::core::ptr::null_mut(),
                            );
                            // C: len + strlen(...) + 1 is size_t arithmetic
                            if (((len as size_t) + strlen((*ofn).lpstrCustomFilter as LPCSTR)
                                + 1) as DWORD)
                                <= (*ofn).nMaxCustFilter
                            {
                                let mut s: LPSTR = (*ofn).lpstrCustomFilter;
                                s = s.offset(
                                    (strlen((*ofn).lpstrCustomFilter as LPCSTR)
                                        + 1) as isize,
                                );
                                WideCharToMultiByte(
                                    CP_ACP,
                                    0,
                                    (*fodInfos).ShellInfos.lpstrCurrentFilter as LPCWSTR,
                                    -1,
                                    s,
                                    len,
                                    ::core::ptr::null(),
                                    ::core::ptr::null_mut(),
                                );
                            }
                        }

                        if FILEDLG95_SendFileOK(hwnd, fodInfos) == 0 {
                            break 'ret;
                        }

                        FILEDLG95_MRU_save_filename(&raw mut lpstrPathAndFile as LPWSTR as LPCWSTR);
                        FILEDLG95_MRU_save_ext(&raw mut lpstrPathAndFile as LPWSTR as LPCWSTR);

                        FILEDLG95_Clean(hwnd);
                        ret = EndDialog(hwnd, (TRUE) as INT_PTR);
                    } else {
                        let mut size: WORD;

                        size = (lstrlenW(&raw mut lpstrPathAndFile as LPWSTR as LPCWSTR)
                            + 1) as WORD;
                        if ((*(*fodInfos).ofnInfos).Flags & OFN_ALLOWMULTISELECT) != 0 {
                            size = (size as ::core::ffi::c_int + 1) as WORD;
                        }
                        /* return needed size in first two bytes of lpstrFile */
                        if !(*(*fodInfos).ofnInfos).lpstrFile.is_null() {
                            *((*(*fodInfos).ofnInfos).lpstrFile as *mut WORD) = size;
                        }
                        FILEDLG95_Clean(hwnd);
                        ret = EndDialog(hwnd, (FALSE) as INT_PTR);
                        COMDLG32_SetCommDlgExtendedError(FNERR_BUFFERTOOSMALL);
                    }
                }
                break 'sw;
            }
        }
    }

    if !lpsf.is_null() {
        IShellFolder_Release(lpsf as *mut IShellFolder);
    }
    return ret;
}

unsafe extern "C" fn FILEDLG95_SHELL_Init(hwnd: HWND) -> LRESULT {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);

    (*fodInfos).ShellInfos.hwndOwner = hwnd;

    /* Disable multi-select if flag not set */
    if (*(*fodInfos).ofnInfos).Flags & (OFN_ALLOWMULTISELECT as DWORD) == 0 {
        (*fodInfos).ShellInfos.folderSettings.fFlags |= FWF_SINGLESEL as UINT;
    }
    (*fodInfos).ShellInfos.folderSettings.fFlags |=
        (FWF_AUTOARRANGE as UINT) | (FWF_ALIGNLEFT as UINT);
    (*fodInfos).ShellInfos.folderSettings.ViewMode = FVM_LIST as UINT;

    /* Construct the IShellBrowser interface */
    (*fodInfos).Shell.FOIShellBrowser = IShellBrowserImpl_Construct(hwnd);

    return NOERROR as LRESULT;
}

unsafe extern "C" fn FILEDLG95_SHELL_ExecuteCommand(mut hwnd: HWND, mut lpVerb: LPCSTR) -> BOOL {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut pcm: *mut IContextMenu = core::ptr::null_mut::<IContextMenu>();
    TRACE!("(%p,%p)\n", hwnd, lpVerb);
    if (IShellView_GetItemObject(
        (*fodInfos).Shell.FOIShellView,
        (SVGIO_BACKGROUND) as UINT,
        core::ptr::addr_of!(IID_IContextMenu),
        core::ptr::addr_of_mut!(pcm) as *mut *mut ::core::ffi::c_void,
    )) >= (0) as HRESULT
    {
        let mut ci: CMINVOKECOMMANDINFO = tagCMINVOKECOMMANDINFO {
            cbSize: 0,
            fMask: 0,
            hwnd: core::ptr::null_mut::<HWND__>(),
            lpVerb: core::ptr::null::<CHAR>(),
            lpParameters: core::ptr::null::<CHAR>(),
            lpDirectory: core::ptr::null::<CHAR>(),
            nShow: 0,
            dwHotKey: 0,
            hIcon: core::ptr::null_mut::<::core::ffi::c_void>(),
        };
        ZeroMemory!(
            core::ptr::addr_of_mut!(ci) as *mut ::core::ffi::c_void,
            (core::mem::size_of::<CMINVOKECOMMANDINFO>()) as usize,
        );
        ci.cbSize = (core::mem::size_of::<CMINVOKECOMMANDINFO>()) as DWORD;
        ci.lpVerb = lpVerb;
        ci.hwnd = hwnd;

        IContextMenu_InvokeCommand(pcm, core::ptr::addr_of_mut!(ci));
        IContextMenu_Release(pcm);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn FILEDLG95_SHELL_UpFolder(hwnd: HWND) -> BOOL {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);

    if (IShellBrowser_BrowseObject(
        (*fodInfos).Shell.FOIShellBrowser,
        core::ptr::null_mut(),
        SBSP_PARENT,
    )) >= 0
    {
        if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER != 0 {
            SendCustomDlgNotificationMessage(hwnd, CDN_FOLDERCHANGE);
        }
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn FILEDLG95_SHELL_Clean(hwnd: HWND) {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);

    ILFree((*fodInfos).ShellInfos.pidlAbsCurrent);

    /* clean Shell interfaces */
    if !(*fodInfos).Shell.FOIShellView.is_null() {
        IShellView_DestroyViewWindow((*fodInfos).Shell.FOIShellView);
        IShellView_Release((*fodInfos).Shell.FOIShellView);
    }
    if !(*fodInfos).Shell.FOIShellFolder.is_null() {
        IShellFolder_Release((*fodInfos).Shell.FOIShellFolder);
    }
    IShellBrowser_Release((*fodInfos).Shell.FOIShellBrowser);
    if !(*fodInfos).Shell.FOIDataObject.is_null() {
        IDataObject_Release((*fodInfos).Shell.FOIDataObject);
    }
}

unsafe extern "C" fn FILEDLG95_FILETYPE_Init(hwnd: HWND) -> HRESULT {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut nFilters: ::core::ffi::c_int = 0;
    let mut nFilterIndexCB: ::core::ffi::c_int = 0;
    WINE_TRACE!("%p\n", hwnd);
    if !(*fodInfos).customfilter.is_null() {
        let mut lpstrExt: LPWSTR = core::ptr::null_mut::<WCHAR>();
        let mut lpstrPos: LPCWSTR = (*fodInfos).customfilter;
        lpstrPos = lpstrPos.offset(
            (lstrlenW((*fodInfos).customfilter) + 1) as isize,
        );
        if *lpstrPos == 0 {
            return E_FAIL;
        }
        lpstrExt = heap_alloc(
            (((lstrlenW(lpstrPos) + 1) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        if lpstrExt.is_null() {
            return E_FAIL;
        }
        lstrcpyW(lpstrExt, lpstrPos);
        SendMessageW(
            (*fodInfos).DlgInfos.hwndFileTypeCB,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            (*fodInfos).customfilter as LPARAM,
        );
        SendMessageW(
            (*fodInfos).DlgInfos.hwndFileTypeCB,
            CB_SETITEMDATA as UINT,
            nFilters as WPARAM,
            lpstrExt as LPARAM,
        );
        nFilters += 1;
    }
    if !(*fodInfos).filter.is_null() {
        let mut lpstrPos_0: LPCWSTR = (*fodInfos).filter;
        loop {
            let mut lpstrDisplay: LPCWSTR = core::ptr::null::<WCHAR>();
            let mut lpstrExt_0: LPWSTR = core::ptr::null_mut::<WCHAR>();
            if *lpstrPos_0 == 0 {
                break;
            }
            lpstrDisplay = lpstrPos_0;
            lpstrPos_0 = lpstrPos_0.offset(
                (lstrlenW(lpstrPos_0) + 1) as isize,
            );
            SendMessageW(
                (*fodInfos).DlgInfos.hwndFileTypeCB,
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                lpstrDisplay as LPARAM,
            );
            nFilters += 1;
            lpstrExt_0 = heap_alloc(
                (((lstrlenW(lpstrPos_0) + 1) as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
            ) as LPWSTR;
            if lpstrExt_0.is_null() {
                return E_FAIL;
            }
            lstrcpyW(lpstrExt_0, lpstrPos_0);
            lpstrPos_0 = lpstrPos_0.offset(
                (lstrlenW(lpstrPos_0) + 1) as isize,
            );
            SendMessageW(
                (*fodInfos).DlgInfos.hwndFileTypeCB,
                CB_SETITEMDATA as UINT,
                (nFilters - 1) as WPARAM,
                lpstrExt_0 as LPARAM,
            );
            if *lpstrExt_0 == 0 {
                break;
            }
        }
    }
    if !(*fodInfos).filter.is_null() || !(*fodInfos).customfilter.is_null() {
        let mut lpstrFilter: LPWSTR = core::ptr::null_mut::<WCHAR>();
        if (*(*fodInfos).ofnInfos).nFilterIndex
            > (nFilters
                - (if (*fodInfos).customfilter.is_null() {
                    0
                } else {
                    1
                })) as DWORD
        {
            (*(*fodInfos).ofnInfos).nFilterIndex = (if (*fodInfos).customfilter.is_null() {
                1
            } else {
                0
            }) as DWORD;
        }
        if (*(*fodInfos).ofnInfos).nFilterIndex == 0 as DWORD
            && (*fodInfos).customfilter.is_null()
        {
            (*(*fodInfos).ofnInfos).nFilterIndex = 1 as DWORD;
        }
        nFilterIndexCB = (*(*fodInfos).ofnInfos).nFilterIndex as ::core::ffi::c_int;
        if (*fodInfos).customfilter.is_null() {
            nFilterIndexCB -= 1;
        }
        SendMessageW(
            (*fodInfos).DlgInfos.hwndFileTypeCB,
            CB_SETCURSEL as UINT,
            nFilterIndexCB as WPARAM,
            0 as LPARAM,
        );
        lpstrFilter = CBGetItemDataPtr!(
            (*fodInfos).DlgInfos.hwndFileTypeCB,
            nFilterIndexCB as WPARAM,
        ) as LPWSTR;
        if lpstrFilter as INT_PTR == CB_ERR as INT_PTR {
            lpstrFilter = core::ptr::null_mut::<WCHAR>();
        }
        if !lpstrFilter.is_null() {
            let mut len: DWORD = 0;
            CharLowerW(lpstrFilter);
            len = (lstrlenW(lpstrFilter as LPCWSTR) + 1) as DWORD;
            (*fodInfos).ShellInfos.lpstrCurrentFilter = heap_alloc(
                ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
            ) as LPWSTR;
            lstrcpyW(
                (*fodInfos).ShellInfos.lpstrCurrentFilter,
                lpstrFilter as LPCWSTR,
            );
        }
    } else {
        (*(*fodInfos).ofnInfos).nFilterIndex = 0 as DWORD;
    }
    return S_OK;
}

unsafe extern "C" fn FILEDLG95_FILETYPE_OnCommand(mut hwnd: HWND, mut wNotifyCode: WORD) -> BOOL {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    match (wNotifyCode as ::core::ffi::c_int) as u32 {
        CBN_SELENDOK => {
            let mut lpstrFilter: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            let mut iItem: ::core::ffi::c_int = SendMessageW(
                (*fodInfos).DlgInfos.hwndFileTypeCB,
                CB_GETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as ::core::ffi::c_int;
            (*(*fodInfos).ofnInfos).nFilterIndex = (iItem
                + (if (*fodInfos).customfilter.is_null() {
                    1
                } else {
                    0
                })) as DWORD;
            heap_free((*fodInfos).ShellInfos.lpstrCurrentFilter as *mut ::core::ffi::c_void);
            lpstrFilter = CBGetItemDataPtr!((*fodInfos).DlgInfos.hwndFileTypeCB, iItem) as LPWSTR;
            if lpstrFilter as INT_PTR != CB_ERR as INT_PTR {
                let mut len: DWORD = 0;
                CharLowerW(lpstrFilter);
                len = (lstrlenW(lpstrFilter as LPCWSTR) + 1) as DWORD;
                (*fodInfos).ShellInfos.lpstrCurrentFilter = heap_alloc(
                    ((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
                ) as LPWSTR;
                lstrcpyW(
                    (*fodInfos).ShellInfos.lpstrCurrentFilter,
                    lpstrFilter as LPCWSTR,
                );
                if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER as DWORD != 0 {
                    SendCustomDlgNotificationMessage(hwnd, CDN_TYPECHANGE as UINT);
                }
            }
            if !(*fodInfos).Shell.FOIShellView.is_null() {
                IShellView_Refresh((*fodInfos).Shell.FOIShellView);
            }
        }
        _ => {}
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn FILEDLG95_FILETYPE_SearchExt(hwnd: HWND, lpstrExt: LPCWSTR) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut iCount: ::core::ffi::c_int = 0;

    iCount = SendMessageW(hwnd, CB_GETCOUNT as UINT, 0 as WPARAM, 0 as LPARAM) as ::core::ffi::c_int;

    if iCount != CB_ERR as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < iCount {
            if lstrcmpiW(lpstrExt, CBGetItemDataPtr!(hwnd, i as WPARAM) as LPWSTR as LPCWSTR) == 0 {
                return i;
            }
            i += 1;
        }
    }
    return -(1 as ::core::ffi::c_int);
}

unsafe extern "C" fn FILEDLG95_FILETYPE_Clean(hwnd: HWND) {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut iPos: ::core::ffi::c_int;
    let mut iCount: ::core::ffi::c_int;

    iCount = SendMessageW(
        (*fodInfos).DlgInfos.hwndFileTypeCB,
        CB_GETCOUNT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;

    /* Delete each string of the combo and their associated data */
    if iCount != CB_ERR as ::core::ffi::c_int {
        iPos = iCount - 1 as ::core::ffi::c_int;
        while iPos >= 0 as ::core::ffi::c_int {
            heap_free(
                CBGetItemDataPtr!((*fodInfos).DlgInfos.hwndFileTypeCB, iPos) as *mut ::core::ffi::c_void,
            );
            SendMessageW(
                (*fodInfos).DlgInfos.hwndFileTypeCB,
                CB_DELETESTRING as UINT,
                iPos as WPARAM,
                0 as LPARAM,
            );
            iPos -= 1;
        }
    }
    /* Current filter */
    heap_free((*fodInfos).ShellInfos.lpstrCurrentFilter as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn FILEDLG95_unixfs_is_rooted_at_desktop() -> BOOL {
    let mut hKey: HKEY = core::ptr::null_mut();
    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        RUSTCONV_WSTR_E065CE82047B.as_ptr(),
        0,
        KEY_READ,
        core::ptr::addr_of_mut!(hKey),
    ) != (ERROR_SUCCESS as i32)
    {
        return (FALSE) as BOOL;
    }

    RegCloseKey(hKey);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_Init(hwndCombo: HWND) {
    let mut psfRoot: *mut IShellFolder = core::ptr::null_mut();
    let mut psfDrives: *mut IShellFolder = core::ptr::null_mut();
    let mut lpeRoot: *mut IEnumIDList = core::ptr::null_mut();
    let mut lpeDrives: *mut IEnumIDList = core::ptr::null_mut();
    let mut pidlDrives: LPITEMIDLIST = core::ptr::null_mut();
    let mut pidlTmp: LPITEMIDLIST = core::ptr::null_mut();
    let mut pidlTmp1: LPITEMIDLIST = core::ptr::null_mut();
    let mut pidlAbsTmp: LPITEMIDLIST = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut tm: TEXTMETRICW = core::mem::zeroed();
    let liInfos: *mut LookInInfos =
        heap_calloc((1 as usize) as _, (core::mem::size_of::<LookInInfos>() as usize) as _) as *mut LookInInfos;

    (*liInfos).iMaxIndentation = 0 as core::ffi::c_int;

    SetPropA(hwndCombo, LookInInfosStr.as_ptr() as LPCSTR, liInfos as HANDLE);

    hdc = GetDC(hwndCombo);
    SelectObject(
        hdc,
        SendMessageW(
            hwndCombo,
            WM_GETFONT as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as HFONT as HGDIOBJ,
    );
    GetTextMetricsW(hdc, &raw mut tm);
    ReleaseDC(hwndCombo, hdc);

    /* set item height for both text field and listbox */
    SendMessageW(
        hwndCombo,
        CB_SETITEMHEIGHT as UINT,
        -(1 as core::ffi::c_int) as WPARAM,
        max!(
            tm.tmHeight,
            GetSystemMetrics(SM_CYSMICON as core::ffi::c_int) as LONG,
        ) as LPARAM,
    );
    SendMessageW(
        hwndCombo,
        CB_SETITEMHEIGHT as UINT,
        0 as WPARAM,
        max!(
            tm.tmHeight,
            GetSystemMetrics(SM_CYSMICON as core::ffi::c_int) as LONG,
        ) as LPARAM,
    );

    /* Turn on the extended UI for the combo box like Windows does */
    SendMessageW(
        hwndCombo,
        CB_SETEXTENDEDUI as UINT,
        TRUE as WPARAM,
        0 as LPARAM,
    );

    /* Initialise data of Desktop folder */
    SHGetSpecialFolderLocation(
        0 as HWND,
        CSIDL_DESKTOP as core::ffi::c_int,
        &raw mut pidlTmp,
    );
    FILEDLG95_LOOKIN_AddItem(hwndCombo, pidlTmp, LISTEND as core::ffi::c_int);
    ILFree(pidlTmp);

    SHGetSpecialFolderLocation(
        0 as HWND,
        CSIDL_DRIVES as core::ffi::c_int,
        &raw mut pidlDrives,
    );

    SHGetDesktopFolder(&raw mut psfRoot);

    if !psfRoot.is_null() {
        /* enumerate the contents of the desktop */
        if IShellFolder_EnumObjects(
            psfRoot,
            hwndCombo,
            SHCONTF_FOLDERS as SHCONTF,
            &raw mut lpeRoot,
        ) >= 0 as HRESULT
        {
            while S_OK as HRESULT
                == IEnumIDList_Next(
                    lpeRoot,
                    1 as ULONG,
                    &raw mut pidlTmp,
                    core::ptr::null_mut::<ULONG>(),
                )
            {
                FILEDLG95_LOOKIN_AddItem(hwndCombo, pidlTmp, LISTEND as core::ffi::c_int);

                /* If the unixfs extension is rooted, we don't expand the drives by default */
                if FILEDLG95_unixfs_is_rooted_at_desktop() == 0 {
                    /* special handling for CSIDL_DRIVES */
                    if ILIsEqual(pidlTmp as PCIDLIST_ABSOLUTE, pidlDrives as PCIDLIST_ABSOLUTE) != 0 {
                        if IShellFolder_BindToObject(
                            psfRoot,
                            pidlTmp as PCUIDLIST_RELATIVE,
                            core::ptr::null_mut::<IBindCtx>(),
                            &raw const IID_IShellFolder,
                            &raw mut psfDrives as *mut *mut core::ffi::c_void,
                        ) >= 0 as HRESULT
                        {
                            /* enumerate the drives */
                            if IShellFolder_EnumObjects(
                                psfDrives,
                                hwndCombo,
                                SHCONTF_FOLDERS as SHCONTF,
                                &raw mut lpeDrives,
                            ) >= 0 as HRESULT
                            {
                                while S_OK as HRESULT
                                    == IEnumIDList_Next(
                                        lpeDrives,
                                        1 as ULONG,
                                        &raw mut pidlTmp1,
                                        core::ptr::null_mut::<ULONG>(),
                                    )
                                {
                                    pidlAbsTmp = ILCombine(
                                        pidlTmp as PCIDLIST_ABSOLUTE,
                                        pidlTmp1 as PCUIDLIST_RELATIVE,
                                    ) as LPITEMIDLIST;
                                    FILEDLG95_LOOKIN_AddItem(
                                        hwndCombo,
                                        pidlAbsTmp,
                                        LISTEND as core::ffi::c_int,
                                    );
                                    ILFree(pidlAbsTmp as PIDLIST_RELATIVE);
                                    ILFree(pidlTmp1 as PIDLIST_RELATIVE);
                                }
                                IEnumIDList_Release(lpeDrives);
                            }
                            IShellFolder_Release(psfDrives);
                        }
                    }
                }

                ILFree(pidlTmp as PIDLIST_RELATIVE);
            }
            IEnumIDList_Release(lpeRoot);
        }
        IShellFolder_Release(psfRoot);
    }

    ILFree(pidlDrives as PIDLIST_RELATIVE);
}

unsafe extern "C" fn FILEDLG95_LOOKIN_DrawItem(hwnd: HWND, pDIStruct: LPDRAWITEMSTRUCT) -> LRESULT {
    let mut crWin: COLORREF = GetSysColor((COLOR_WINDOW as i32)) as COLORREF;
    let mut crHighLight: COLORREF = GetSysColor((COLOR_HIGHLIGHT as i32)) as COLORREF;
    let mut crText: COLORREF = GetSysColor((COLOR_WINDOWTEXT as i32)) as COLORREF;
    let mut rectText: RECT = core::mem::zeroed();
    let mut rectIcon: RECT = core::mem::zeroed();
    let mut lookin_rect: RECT = core::mem::zeroed();
    let mut sfi: SHFILEINFOW = core::mem::zeroed();
    let mut ilItemImage: HIMAGELIST = core::ptr::null_mut();
    let mut iIndentation: ::core::ffi::c_int = 0;
    let mut tm: TEXTMETRICW = core::mem::zeroed();
    let mut tmpFolder: LPSFOLDER = core::ptr::null_mut();
    let mut shgfi_flags: UINT = SHGFI_PIDL as UINT
        | SHGFI_OPENICON as UINT
        | SHGFI_SYSICONINDEX as UINT
        | SHGFI_DISPLAYNAME as UINT;
    let mut icon_width: UINT = 0;
    let mut icon_height: UINT = 0;
    let mut dialog: *mut FileOpenDlgInfos = core::ptr::null_mut();
    let mut height: ::core::ffi::c_int = 0;

    WINE_TRACE!("\n");

    if (*pDIStruct).itemID == (-(1 as ::core::ffi::c_int)) as UINT {
        return 0 as LRESULT;
    }

    tmpFolder = CBGetItemDataPtr!((*pDIStruct).hwndItem, (*pDIStruct).itemID) as LPSFOLDER;
    if tmpFolder.is_null() {
        return 0 as LRESULT;
    }

    icon_width = GetSystemMetrics((SM_CXICON as i32)) as UINT;
    icon_height = GetSystemMetrics((SM_CYICON as i32)) as UINT;
    if (((*pDIStruct).rcItem.bottom - (*pDIStruct).rcItem.top) as ::core::ffi::c_ulong)
        < icon_height as ::core::ffi::c_ulong
    {
        icon_width = GetSystemMetrics((SM_CXSMICON as i32)) as UINT;
        icon_height = GetSystemMetrics((SM_CYSMICON as i32)) as UINT;
        shgfi_flags |= SHGFI_SMALLICON as UINT;
    }

    ilItemImage = SHGetFileInfoW(
        (*tmpFolder).pidlItem as LPCWSTR,
        0 as DWORD,
        core::ptr::addr_of_mut!(sfi),
        core::mem::size_of::<SHFILEINFOW>() as UINT,
        shgfi_flags,
    ) as HIMAGELIST;

    /* Is this item selected ? */
    if ((*pDIStruct).itemState & (ODS_SELECTED as UINT)) != 0 {
        SetTextColor(
            (*pDIStruct).hDC,
            (0x00FFFFFF as COLORREF) & !crText,
        );
        SetBkColor((*pDIStruct).hDC, crHighLight);
        FillRect(
            (*pDIStruct).hDC,
            core::ptr::addr_of_mut!((*pDIStruct).rcItem) as LPCRECT,
            GetSysColorBrush((COLOR_HIGHLIGHT as UINT) as i32),
        );
    } else {
        SetTextColor((*pDIStruct).hDC, crText);
        SetBkColor((*pDIStruct).hDC, crWin);
        FillRect(
            (*pDIStruct).hDC,
            core::ptr::addr_of_mut!((*pDIStruct).rcItem) as LPCRECT,
            GetSysColorBrush((COLOR_WINDOW as UINT) as i32),
        );
    }

    /* Do not indent item if drawing in the edit of the combo */
    if ((*pDIStruct).itemState & (ODS_COMBOBOXEDIT as UINT)) != 0 {
        iIndentation = 0 as ::core::ffi::c_int;
    } else {
        iIndentation = (*tmpFolder).m_iIndent;
    }

    /* Draw text and icon */

    /* Initialise the icon display area */
    rectIcon.left = ((((*pDIStruct).rcItem.left + 1 as LONG)
        as ::core::ffi::c_ulong)
        .wrapping_add(
            icon_width
                .wrapping_div(2 as UINT)
                .wrapping_mul(iIndentation as UINT) as ::core::ffi::c_ulong,
        )) as LONG;
    rectIcon.top = ((((*pDIStruct).rcItem.top + (*pDIStruct).rcItem.bottom) as ::core::ffi::c_ulong)
        .wrapping_sub(icon_height as ::core::ffi::c_ulong)
        .wrapping_div(2 as ::core::ffi::c_ulong)) as LONG;
    rectIcon.right = ((rectIcon.left as ::core::ffi::c_ulong)
        .wrapping_add(icon_width as ::core::ffi::c_ulong)
        .wrapping_add(XTEXTOFFSET as ::core::ffi::c_ulong)) as LONG;
    rectIcon.bottom = ((((*pDIStruct).rcItem.top + (*pDIStruct).rcItem.bottom)
        as ::core::ffi::c_ulong)
        .wrapping_add(icon_height as ::core::ffi::c_ulong)
        .wrapping_div(2 as ::core::ffi::c_ulong)) as LONG;

    /* Initialise the text display area */
    GetTextMetricsW((*pDIStruct).hDC, core::ptr::addr_of_mut!(tm));
    rectText.left = rectIcon.right;
    rectText.top = ((*pDIStruct).rcItem.top + (*pDIStruct).rcItem.bottom - tm.tmHeight)
        / 2 as LONG;
    rectText.right = (*pDIStruct).rcItem.right;
    rectText.bottom = ((*pDIStruct).rcItem.top + (*pDIStruct).rcItem.bottom + tm.tmHeight)
        / 2 as LONG;

    /* Draw the icon from the image list */
    ImageList_Draw(
        ilItemImage,
        sfi.iIcon,
        (*pDIStruct).hDC,
        rectIcon.left as ::core::ffi::c_int,
        rectIcon.top as ::core::ffi::c_int,
        ILD_TRANSPARENT as UINT,
    );

    /* Draw the associated text */
    TextOutW(
        (*pDIStruct).hDC,
        rectText.left as ::core::ffi::c_int,
        rectText.top as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(sfi.szDisplayName) as *mut WCHAR as LPCWSTR,
        lstrlenW(core::ptr::addr_of_mut!(sfi.szDisplayName) as *mut WCHAR as LPCWSTR),
    );

    dialog = get_filedlg_infoptr(hwnd);
    GetWindowRect(
        (*dialog).DlgInfos.hwndLookInCB,
        core::ptr::addr_of_mut!(lookin_rect),
    );
    height = (lookin_rect.bottom - lookin_rect.top) as ::core::ffi::c_int;
    SendMessageW(
        (*dialog).DlgInfos.hwndTB,
        TB_SETBUTTONSIZE as UINT,
        0 as WPARAM,
        MAKELPARAM!(height as WORD, height as WORD) as LPARAM,
    );

    return NOERROR as LRESULT;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_OnCommand(mut hwnd: HWND, mut wNotifyCode: WORD) -> BOOL {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);

    match (wNotifyCode as ::core::ffi::c_int) as u32 {
        CBN_SELENDOK => {
            let mut tmpFolder: LPSFOLDER = ::core::ptr::null_mut::<SFolder>();
            let mut iItem: ::core::ffi::c_int = 0;

            iItem = SendMessageW(
                (*fodInfos).DlgInfos.hwndLookInCB,
                CB_GETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as ::core::ffi::c_int;

            if iItem == CB_ERR {
                return (FALSE) as BOOL;
            }

            tmpFolder = CBGetItemDataPtr!((*fodInfos).DlgInfos.hwndLookInCB, iItem) as LPSFOLDER;
            if tmpFolder.is_null() {
                return (FALSE) as BOOL;
            }

            if IShellBrowser_BrowseObject(
                (*fodInfos).Shell.FOIShellBrowser,
                (*tmpFolder).pidlItem as PCUIDLIST_RELATIVE,
                SBSP_ABSOLUTE as UINT,
            ) >= 0 as HRESULT
            {
                if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER as DWORD != 0 {
                    SendCustomDlgNotificationMessage(hwnd, CDN_FOLDERCHANGE as UINT);
                }
                return (TRUE) as BOOL;
            }
        }
        _ => {}
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_AddItem(hwnd: HWND, pidl: LPITEMIDLIST, iInsertId: core::ffi::c_int) -> core::ffi::c_int {
    let mut pidlNext: LPITEMIDLIST;
    let mut sfi: SHFILEINFOW = core::mem::zeroed();
    let mut tmpFolder: *mut SFOLDER;
    let mut liInfos: *mut LookInInfos;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/comdlg32/filedlg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"FILEDLG95_LOOKIN_AddItem\0" as *const u8 as *const core::ffi::c_char,
            4118 as core::ffi::c_int,
            b"%p, %p, %d\n\0" as *const u8 as *const core::ffi::c_char,
            hwnd,
            pidl,
            iInsertId,
        );
    }
    if pidl.is_null() {
        return -1;
    }
    liInfos = GetPropA(hwnd, LookInInfosStr.as_ptr() as LPCSTR) as *mut LookInInfos;
    if liInfos.is_null() {
        return -1;
    }
    tmpFolder = heap_calloc((1 as size_t) as _, (core::mem::size_of::<SFOLDER>() as size_t) as _) as *mut SFOLDER;
    (*tmpFolder).m_iIndent = 0;
    pidlNext = pidl;
    loop {
        pidlNext = ILGetNext(pidlNext as PCUIDLIST_RELATIVE) as LPITEMIDLIST;
        if pidlNext.is_null() {
            break;
        }
        (*tmpFolder).m_iIndent += 1;
    }
    (*tmpFolder).pidlItem = ILClone(pidl as PCUIDLIST_RELATIVE) as LPITEMIDLIST;
    if (*tmpFolder).m_iIndent > (*liInfos).iMaxIndentation {
        (*liInfos).iMaxIndentation = (*tmpFolder).m_iIndent;
    }
    sfi.dwAttributes = (SFGAO_FILESYSANCESTOR | SFGAO_FILESYSTEM) as DWORD;
    SHGetFileInfoW(
        pidl as LPCWSTR,
        0 as DWORD,
        &raw mut sfi,
        core::mem::size_of::<SHFILEINFOW>() as UINT,
        (SHGFI_DISPLAYNAME | SHGFI_PIDL | SHGFI_ATTRIBUTES | SHGFI_ATTR_SPECIFIED) as UINT,
    );
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/win32/comdlg32/filedlg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"FILEDLG95_LOOKIN_AddItem\0" as *const u8 as *const core::ffi::c_char,
            4148 as core::ffi::c_int,
            b"-- Add %s attr=0x%08lx\n\0" as *const u8 as *const core::ffi::c_char,
            debugstr_w(core::ptr::addr_of_mut!(sfi.szDisplayName).cast()),
            sfi.dwAttributes,
        );
    }
    if (sfi.dwAttributes & (SFGAO_FILESYSANCESTOR as DWORD)) != 0
        || (sfi.dwAttributes & (SFGAO_FILESYSTEM as DWORD)) != 0
    {
        let mut iItemID: core::ffi::c_int = 0;
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/comdlg32/filedlg.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"FILEDLG95_LOOKIN_AddItem\0" as *const u8 as *const core::ffi::c_char,
                4154 as core::ffi::c_int,
                b"-- Add %s at %u\n\0" as *const u8 as *const core::ffi::c_char,
                debugstr_w(core::ptr::addr_of_mut!(sfi.szDisplayName).cast()),
                (*tmpFolder).m_iIndent,
            );
        }
        if iInsertId < 0 {
            iItemID = SendMessageW(
                hwnd,
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                core::ptr::addr_of_mut!(sfi.szDisplayName) as *mut WCHAR as LPARAM,
            ) as core::ffi::c_int;
        } else {
            iItemID = SendMessageW(
                hwnd,
                CB_INSERTSTRING as UINT,
                iInsertId as WPARAM,
                core::ptr::addr_of_mut!(sfi.szDisplayName) as *mut WCHAR as LPARAM,
            ) as core::ffi::c_int;
        }
        SendMessageW(
            hwnd,
            CB_SETITEMDATA as UINT,
            iItemID as WPARAM,
            tmpFolder as LPARAM,
        );
        return iItemID;
    }
    ILFree((*tmpFolder).pidlItem as PIDLIST_RELATIVE);
    heap_free(tmpFolder as *mut core::ffi::c_void);
    return -1;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_InsertItemAfterParent(mut hwnd: HWND, mut pidl: LPITEMIDLIST) -> core::ffi::c_int {
    let mut pidlParent: LPITEMIDLIST = GetParentPidl(pidl);
    let mut iParentPos: core::ffi::c_int;

    if pidl == pidlParent {
        return -(1 as core::ffi::c_int);
    }

    iParentPos = FILEDLG95_LOOKIN_SearchItem(hwnd, pidlParent as WPARAM, SEARCH_PIDL);

    if iParentPos < 0 as core::ffi::c_int {
        iParentPos = FILEDLG95_LOOKIN_InsertItemAfterParent(hwnd, pidlParent);
    }

    ILFree(pidlParent as PIDLIST_RELATIVE);

    return FILEDLG95_LOOKIN_AddItem(hwnd, pidl, iParentPos + 1 as core::ffi::c_int);
}

#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_LOOKIN_SelectItem(hwnd: HWND, pidl: LPITEMIDLIST) -> ::core::ffi::c_int {
    let mut iItemPos: core::ffi::c_int = 0;
    let mut liInfos: *mut LookInInfos = core::ptr::null_mut();
    // TRACE("%p, %p\n", hwnd, pidl);

    iItemPos = FILEDLG95_LOOKIN_SearchItem(hwnd, pidl as WPARAM, SEARCH_PIDL);

    liInfos = GetPropA(hwnd, core::ptr::addr_of!(LookInInfosStr) as LPCSTR) as *mut LookInInfos;

    if iItemPos < 0 {
        while FILEDLG95_LOOKIN_RemoveMostExpandedItem(hwnd) > -(1) {}
        iItemPos = FILEDLG95_LOOKIN_InsertItemAfterParent(hwnd, pidl);
    } else {
        let mut tmpFolder: *mut SFOLDER = SendMessageW(
            hwnd,
            CB_GETITEMDATA as UINT,
            iItemPos as WPARAM,
            0 as LPARAM,
        ) as *mut SFOLDER;
        while (*liInfos).iMaxIndentation > (*tmpFolder).m_iIndent {
            let mut iRemovedItem: core::ffi::c_int = 0;

            iRemovedItem = FILEDLG95_LOOKIN_RemoveMostExpandedItem(hwnd);
            if -(1) == iRemovedItem {
                break;
            }
            if iRemovedItem < iItemPos {
                iItemPos -= 1;
            }
        }
    }

    SendMessageW(hwnd, CB_SETCURSEL as UINT, iItemPos as WPARAM, 0 as LPARAM);
    (*liInfos).uSelectedItem = iItemPos as UINT;

    return 0;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_RemoveMostExpandedItem(mut hwnd: HWND) -> ::core::ffi::c_int {
    let mut iItemPos: ::core::ffi::c_int = 0;
    let mut liInfos: *mut LookInInfos =
        GetPropA(hwnd, core::ptr::addr_of!(LookInInfosStr) as LPCSTR) as *mut LookInInfos;
    if (*liInfos).iMaxIndentation <= 2 {
        return -1;
    }
    iItemPos = FILEDLG95_LOOKIN_SearchItem(hwnd, (*liInfos).iMaxIndentation as WPARAM, SEARCH_EXP);
    if iItemPos >= 0 {
        let mut tmpFolder: *mut SFOLDER =
            CBGetItemDataPtr!(hwnd, iItemPos as WPARAM) as *mut SFOLDER;
        ILFree((*tmpFolder).pidlItem as PIDLIST_RELATIVE);
        heap_free(tmpFolder as *mut ::core::ffi::c_void);
        SendMessageW(
            hwnd,
            CB_DELETESTRING as UINT,
            iItemPos as WPARAM,
            0 as LPARAM,
        );
        (*liInfos).iMaxIndentation -= 1;
        return iItemPos;
    }
    return -1;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_SearchItem(
    mut hwnd: HWND,
    mut searchArg: WPARAM,
    mut iSearchMethod: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut iCount: ::core::ffi::c_int;

    iCount = SendMessageW(
        hwnd,
        CB_GETCOUNT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;

    if iCount != CB_ERR {
        while i < iCount {
            let mut tmpFolder: LPSFOLDER =
                CBGetItemDataPtr!(hwnd, i as WPARAM) as LPSFOLDER;

            if iSearchMethod == SEARCH_PIDL
                && ILIsEqual(
                    searchArg as LPITEMIDLIST as PCIDLIST_ABSOLUTE,
                    (*tmpFolder).pidlItem as PCIDLIST_ABSOLUTE,
                ) != 0
            {
                return i;
            }
            if iSearchMethod == SEARCH_EXP
                && (*tmpFolder).m_iIndent == searchArg as ::core::ffi::c_int
            {
                return i;
            }
            i += 1;
        }
    }

    return -1;
}

unsafe extern "C" fn FILEDLG95_LOOKIN_Clean(hwnd: HWND) {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let liInfos: *mut LookInInfos = GetPropA(
        (*fodInfos).DlgInfos.hwndLookInCB,
        core::ptr::addr_of!(LookInInfosStr) as LPCSTR,
    ) as *mut LookInInfos;
    let mut iPos: ::core::ffi::c_int;
    let mut iCount: ::core::ffi::c_int;

    iCount = SendMessageW(
        (*fodInfos).DlgInfos.hwndLookInCB,
        CB_GETCOUNT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;

    /* Delete each string of the combo and their associated data */
    if iCount != CB_ERR {
        iPos = iCount - 1;
        while iPos >= 0 {
            let tmpFolder: *mut SFOLDER = CBGetItemDataPtr!(
                (*fodInfos).DlgInfos.hwndLookInCB,
                iPos,
            ) as *mut SFOLDER;
            ILFree((*tmpFolder).pidlItem as PIDLIST_RELATIVE);
            heap_free(tmpFolder as *mut ::core::ffi::c_void);
            SendMessageW(
                (*fodInfos).DlgInfos.hwndLookInCB,
                CB_DELETESTRING as UINT,
                iPos as WPARAM,
                0 as LPARAM,
            );
            iPos -= 1;
        }
    }

    /* LookInInfos structure */
    heap_free(liInfos as *mut ::core::ffi::c_void);
    RemovePropA(
        (*fodInfos).DlgInfos.hwndLookInCB,
        core::ptr::addr_of!(LookInInfosStr) as LPCSTR,
    );
}

unsafe extern "C" fn get_def_format() -> FORMATETC {
    static mut cfFormat: CLIPFORMAT = 0;
    let mut formatetc: FORMATETC = core::mem::zeroed();

    if cfFormat == 0 {
        cfFormat = RegisterClipboardFormatA((CFSTR_SHELLIDLISTA).as_ptr()) as CLIPFORMAT;
    }
    formatetc.cfFormat = cfFormat;
    formatetc.ptd = core::ptr::null_mut();
    formatetc.dwAspect = DVASPECT_CONTENT as DWORD;
    formatetc.lindex = -(1 as LONG);
    formatetc.tymed = TYMED_HGLOBAL as DWORD;
    return formatetc;
}
#[no_mangle]
pub unsafe extern "C" fn FILEDLG95_FILENAME_FillFromSelection(hwnd: HWND) {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
    let mut lpstrAllFiles: LPWSTR = core::ptr::null_mut();
    let mut lpstrTmp: LPWSTR = core::ptr::null_mut();
    let mut nFiles: UINT = 0;
    let mut nFileToOpen: UINT = 0;
    let mut nFileSelected: UINT = 0;
    let mut nAllFilesLength: UINT = 0;
    let mut nThisFileLength: UINT = 0;
    let mut nAllFilesMaxLength: UINT = 0;
    let mut medium: STGMEDIUM = core::mem::zeroed();
    let mut cida: LPIDA = core::ptr::null_mut();
    let mut formatetc: FORMATETC = get_def_format();

    if IDataObject_GetData(
        (*fodInfos).Shell.FOIDataObject,
        &mut formatetc,
        &mut medium,
    ) < 0
    {
        return;
    }

    cida = GlobalLock(medium.__bindgen_anon_1.hGlobal) as LPIDA;
    nFileSelected = (*cida).cidl;

    nAllFilesMaxLength = (MAX_PATH + 3) as UINT;
    'ret: {
        lpstrAllFiles = heap_alloc(
            (nAllFilesMaxLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as LPWSTR;
        if lpstrAllFiles.is_null() {
            break 'ret;
        }

        nFileToOpen = 0 as UINT;
        while nFileToOpen < nFileSelected {
            pidl = (cida as LPBYTE).add(
                *(&raw mut (*cida).aoffset as *mut UINT)
                    .add(nFileToOpen.wrapping_add(1) as usize)
                    as usize,
            ) as LPITEMIDLIST;
            if !pidl.is_null() {
                if IsPidlFolder((*fodInfos).Shell.FOIShellFolder, pidl) == 0 {
                    if nAllFilesLength
                        .wrapping_add(MAX_PATH)
                        .wrapping_add(3)
                        > nAllFilesMaxLength
                    {
                        nAllFilesMaxLength = nAllFilesMaxLength.wrapping_mul(2);
                        lpstrTmp = heap_realloc(
                            lpstrAllFiles as *mut core::ffi::c_void,
                            (nAllFilesMaxLength as usize)
                                .wrapping_mul(core::mem::size_of::<WCHAR>()),
                        ) as LPWSTR;
                        if lpstrTmp.is_null() {
                            break 'ret;
                        }
                        lpstrAllFiles = lpstrTmp;
                    }
                    nFiles = nFiles.wrapping_add(1);
                    *lpstrAllFiles.add(nAllFilesLength as usize) = '"' as WCHAR;
                    nAllFilesLength = nAllFilesLength.wrapping_add(1);
                    GetName(
                        (*fodInfos).Shell.FOIShellFolder,
                        pidl,
                        (SHGDN_INFOLDER | SHGDN_FORPARSING) as DWORD,
                        lpstrAllFiles.add(nAllFilesLength as usize),
                    );
                    nThisFileLength = lstrlenW(
                        lpstrAllFiles.add(nAllFilesLength as usize) as LPCWSTR,
                    ) as UINT;
                    nAllFilesLength = nAllFilesLength.wrapping_add(nThisFileLength);
                    *lpstrAllFiles.add(nAllFilesLength as usize) = '"' as WCHAR;
                    nAllFilesLength = nAllFilesLength.wrapping_add(1);
                    *lpstrAllFiles.add(nAllFilesLength as usize) = ' ' as WCHAR;
                    nAllFilesLength = nAllFilesLength.wrapping_add(1);
                }
            }
            nFileToOpen = nFileToOpen.wrapping_add(1);
        }

        *lpstrAllFiles.add(nAllFilesLength as usize) = 0 as WCHAR;

        if nFiles != 0 {
            lpstrTmp = lpstrAllFiles;
            if nFiles == 1 {
                lpstrTmp = lpstrTmp.add(1 as usize);
                *lpstrTmp.add(nThisFileLength as usize) = 0 as WCHAR;
            }
            SetWindowTextW((*fodInfos).DlgInfos.hwndFileName, lpstrTmp as LPCWSTR);
            if filename_is_edit(fodInfos) != 0 {
                SendMessageW(
                    (*fodInfos).DlgInfos.hwndFileName,
                    EM_SETSEL as UINT,
                    0 as WPARAM,
                    -(1) as LPARAM,
                );
            }
        }
    }

    heap_free(lpstrAllFiles as *mut core::ffi::c_void);
    ReleaseStgMedium(&mut medium);
}

unsafe extern "C" fn FILEDLG95_FILENAME_GetFileNames(
    mut hwnd: HWND,
    mut lpstrFileList: *mut LPWSTR,
    mut sizeUsed: *mut UINT,
) -> ::core::ffi::c_int {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut nFileCount: UINT = 0 as UINT; /* number of files */
    let mut nStrLen: UINT = 0 as UINT; /* length of string in edit control */
    let mut lpstrEdit: LPWSTR = ::core::ptr::null_mut::<WCHAR>(); /* buffer for string from edit control */
    WINE_TRACE!("\n");
    /* get the filenames from the filename control */
    nStrLen = GetWindowTextLengthW((*fodInfos).DlgInfos.hwndFileName) as UINT;
    lpstrEdit = heap_alloc(
        ((nStrLen.wrapping_add(1 as UINT) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as LPWSTR;
    GetWindowTextW(
        (*fodInfos).DlgInfos.hwndFileName,
        lpstrEdit,
        nStrLen.wrapping_add(1 as UINT) as ::core::ffi::c_int,
    );
    WINE_TRACE!("nStrLen=%u str=%s\n", nStrLen, debugstr_w(lpstrEdit as *const WCHAR));
    nFileCount = COMDLG32_SplitFileNames(lpstrEdit, nStrLen, lpstrFileList, sizeUsed) as UINT;
    heap_free(lpstrEdit as *mut ::core::ffi::c_void);
    return nFileCount as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "C" fn GetPidlFromDataObject(doSelected: *mut IDataObject, nPidlIndex: UINT) -> LPITEMIDLIST {
    let mut medium: STGMEDIUM = core::mem::zeroed();
    let mut formatetc: FORMATETC = get_def_format();
    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();

    if doSelected.is_null() {
        return core::ptr::null_mut();
    }

    if IDataObject_GetData(doSelected, &mut formatetc, &mut medium) >= 0 {
        let cida: LPIDA = GlobalLock(medium.__bindgen_anon_1.hGlobal) as LPIDA;
        if nPidlIndex <= (*cida).cidl {
            // CIDA is packed: read the offset unaligned rather than through a reference
            let off = core::ptr::read_unaligned(
                (core::ptr::addr_of!((*cida).aoffset) as *const UINT).add(nPidlIndex as usize),
            );
            let item: LPBYTE = (cida as LPBYTE).add(off as usize);
            pidl = ILClone(item as LPITEMIDLIST as PCUIDLIST_RELATIVE);
        }
        ReleaseStgMedium(&mut medium);
    }

    pidl
}

unsafe extern "C" fn GetNumSelected(doSelected: *mut IDataObject) -> UINT {
    let mut retVal: UINT = 0;
    let mut medium: STGMEDIUM = core::mem::zeroed();
    let mut formatetc: FORMATETC = get_def_format();
    if doSelected.is_null() {
        return 0;
    }
    if (IDataObject_GetData(doSelected, &mut formatetc, &mut medium)) >= 0 {
        let cida: LPIDA = GlobalLock(medium.__bindgen_anon_1.hGlobal) as LPIDA;
        retVal = (*cida).cidl;
        ReleaseStgMedium(&mut medium);
        return retVal;
    }
    return 0;
}

unsafe extern "C" fn GetName(
    mut lpsf: LPSHELLFOLDER,
    mut pidl: LPITEMIDLIST,
    mut dwFlags: DWORD,
    mut lpstrFileName: LPWSTR,
) -> HRESULT {
    let mut str: STRRET = core::mem::zeroed();
    let mut hRes: HRESULT;

    if lpsf.is_null() {
        SHGetDesktopFolder(&raw mut lpsf);
        hRes = GetName(lpsf, pidl, dwFlags, lpstrFileName);
        IShellFolder_Release(lpsf as *mut IShellFolder);
        return hRes;
    }

    hRes = IShellFolder_GetDisplayNameOf(
        lpsf as *mut IShellFolder,
        pidl as PCUITEMID_CHILD,
        dwFlags as SHGDNF,
        &raw mut str,
    );
    if hRes >= 0 {
        return StrRetToBufW(
            &raw mut str,
            pidl as LPCITEMIDLIST,
            lpstrFileName,
            MAX_PATH as UINT,
        );
    }
    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn GetShellFolderFromPidl(mut pidlAbs: LPITEMIDLIST) -> *mut IShellFolder {
    let mut psf: *mut IShellFolder = core::ptr::null_mut::<IShellFolder>();
    let mut psfParent: *mut IShellFolder = core::ptr::null_mut::<IShellFolder>();
    WINE_TRACE!("%p\n", pidlAbs);
    if SHGetDesktopFolder(core::ptr::addr_of_mut!(psfParent)) >= 0 as HRESULT {
        psf = psfParent;
        if !pidlAbs.is_null() && (*pidlAbs).mkid.cb as core::ffi::c_int != 0 {
            if IShellFolder_BindToObject(
                psfParent,
                pidlAbs as PCUIDLIST_RELATIVE,
                core::ptr::null_mut::<IBindCtx>(),
                core::ptr::addr_of!(IID_IShellFolder),
                core::ptr::addr_of_mut!(psf) as *mut *mut core::ffi::c_void,
            ) >= 0 as HRESULT
            {
                IShellFolder_Release(psfParent);
                return psf;
            }
        }
        return psfParent;
    }
    return core::ptr::null_mut::<IShellFolder>();
}
#[no_mangle]
pub unsafe extern "C" fn GetParentPidl(mut pidl: LPITEMIDLIST) -> LPITEMIDLIST {
    let mut pidlParent: LPITEMIDLIST;

    pidlParent = ILClone(pidl as PCUIDLIST_RELATIVE) as LPITEMIDLIST;
    ILRemoveLastID(pidlParent as PUIDLIST_RELATIVE);

    return pidlParent;
}

unsafe extern "C" fn GetPidlFromName(
    mut lpsf: *mut IShellFolder,
    mut lpcstrFileName: LPWSTR,
) -> LPITEMIDLIST {
    let mut pidl: LPITEMIDLIST = ::core::ptr::null_mut::<ITEMIDLIST>();
    let mut ulEaten: ULONG = 0;
    if lpcstrFileName.is_null() {
        return ::core::ptr::null_mut::<ITEMIDLIST>();
    }
    if *lpcstrFileName == 0 {
        return ::core::ptr::null_mut::<ITEMIDLIST>();
    }
    if lpsf.is_null() {
        if SHGetDesktopFolder(&raw mut lpsf) >= 0 {
            IShellFolder_ParseDisplayName(
                lpsf,
                ::core::ptr::null_mut::<HWND__>(),
                0 as *mut IBindCtx,
                lpcstrFileName as LPOLESTR,
                &raw mut ulEaten,
                &raw mut pidl,
                ::core::ptr::null_mut::<ULONG>(),
            );
            IShellFolder_Release(lpsf);
        }
    } else {
        IShellFolder_ParseDisplayName(
            lpsf,
            ::core::ptr::null_mut::<HWND__>(),
            0 as *mut IBindCtx,
            lpcstrFileName as LPOLESTR,
            &raw mut ulEaten,
            &raw mut pidl,
            ::core::ptr::null_mut::<ULONG>(),
        );
    }
    return pidl;
}

unsafe extern "C" fn IsPidlFolder(mut psf: LPSHELLFOLDER, mut pidl: LPCITEMIDLIST) -> BOOL {
    let mut uAttr: ULONG = (SFGAO_FOLDER as ULONG)
        | (SFGAO_HASSUBFOLDER as ULONG)
        | (SFGAO_FILESYSANCESTOR as ULONG);
    let mut ret: HRESULT;

    ret = IShellFolder_GetAttributesOf(
        psf as *mut IShellFolder,
        1 as UINT,
        core::ptr::addr_of_mut!(pidl) as PCUITEMID_CHILD_ARRAY,
        core::ptr::addr_of_mut!(uAttr),
    );

    return ((uAttr & ((SFGAO_FOLDER as ULONG) | (SFGAO_HASSUBFOLDER as ULONG)) != 0)
        && (uAttr & (SFGAO_FILESYSANCESTOR as ULONG) != 0)) as BOOL;
}

unsafe extern "C" fn BrowseSelectedFolder(hwnd: HWND) -> BOOL {
    let fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwnd);
    let mut bBrowseSelFolder: BOOL = (FALSE as i32);

    if GetNumSelected((*fodInfos).Shell.FOIDataObject) == 1 {
        let mut pidlSelection: LPITEMIDLIST;

        /* get the file selected */
        pidlSelection = GetPidlFromDataObject((*fodInfos).Shell.FOIDataObject, 1);
        if IsPidlFolder((*fodInfos).Shell.FOIShellFolder, pidlSelection) != 0 {
            if (IShellBrowser_BrowseObject(
                (*fodInfos).Shell.FOIShellBrowser,
                pidlSelection,
                SBSP_RELATIVE,
            )) < 0
            {
                let mut buf: [WCHAR; 64] = [0; 64];
                LoadStringW(
                    COMDLG32_hInstance,
                    IDS_PATHNOTEXISTING,
                    buf.as_mut_ptr(),
                    (ARRAY_SIZE!(buf)) as i32,
                );
                MessageBoxW(
                    hwnd,
                    buf.as_ptr(),
                    (*fodInfos).title,
                    MB_OK | MB_ICONEXCLAMATION,
                );
            }
            bBrowseSelFolder = (TRUE as i32);
            if ((*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER) != 0 {
                SendCustomDlgNotificationMessage(hwnd, CDN_FOLDERCHANGE);
            }
        }
        ILFree(pidlSelection);
    }

    return bBrowseSelFolder;
}

unsafe extern "C" fn valid_struct_size(size: DWORD) -> BOOL {
    return ((size == OPENFILENAME_SIZE_VERSION_400W)
        || (size == core::mem::size_of::<OPENFILENAMEW>() as DWORD)) as BOOL;
}

unsafe extern "C" fn is_win16_looks(flags: DWORD) -> BOOL {
    return ((flags & (OFN_ALLOWMULTISELECT | OFN_ENABLEHOOK | OFN_ENABLETEMPLATE)) != 0
        && (flags & OFN_EXPLORER) == 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetOpenFileNameA(ofn: *mut OPENFILENAMEA) -> BOOL {
    if valid_struct_size((*ofn).lStructSize) == 0 {
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE as DWORD);
        return (FALSE) as BOOL;
    }

    /* OFN_FILEMUSTEXIST implies OFN_PATHMUSTEXIST */
    if ((*ofn).Flags & OFN_FILEMUSTEXIST as DWORD) != 0 {
        (*ofn).Flags |= OFN_PATHMUSTEXIST as DWORD;
    }

    if is_win16_looks((*ofn).Flags) != 0 {
        return GetFileName31A(ofn, OPEN_DIALOG as UINT);
    } else {
        let mut info: FileOpenDlgInfos = core::mem::zeroed();

        init_filedlg_infoA(ofn, &mut info as *mut FileOpenDlgInfos);
        return GetFileDialog95(&mut info as *mut FileOpenDlgInfos, OPEN_DIALOG as UINT);
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> BOOL {
    if valid_struct_size((*ofn).lStructSize) == 0 {
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE);
        return (FALSE) as BOOL;
    }

    /* OFN_FILEMUSTEXIST implies OFN_PATHMUSTEXIST */
    if ((*ofn).Flags & OFN_FILEMUSTEXIST) != 0 {
        (*ofn).Flags |= OFN_PATHMUSTEXIST;
    }

    if is_win16_looks((*ofn).Flags) != 0 {
        return GetFileName31W(ofn, OPEN_DIALOG);
    } else {
        let mut info: FileOpenDlgInfos = core::mem::zeroed();

        init_filedlg_infoW(ofn, core::ptr::addr_of_mut!(info));
        return GetFileDialog95(core::ptr::addr_of_mut!(info), OPEN_DIALOG);
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetSaveFileNameA(ofn: *mut OPENFILENAMEA) -> BOOL {
    if valid_struct_size((*ofn).lStructSize) == 0 {
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE as DWORD);
        return (FALSE) as BOOL;
    }

    if is_win16_looks((*ofn).Flags) != 0 {
        return GetFileName31A(ofn, SAVE_DIALOG as UINT);
    } else {
        let mut info: FileOpenDlgInfos = core::mem::zeroed();

        init_filedlg_infoA(ofn, core::ptr::addr_of_mut!(info));
        return GetFileDialog95(core::ptr::addr_of_mut!(info), SAVE_DIALOG as UINT);
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetSaveFileNameW(ofn: LPOPENFILENAMEW) -> BOOL {
    if valid_struct_size((*ofn).lStructSize) == 0 {
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE);
        return (FALSE) as BOOL;
    }

    if is_win16_looks((*ofn).Flags) != 0 {
        return GetFileName31W(ofn, SAVE_DIALOG);
    } else {
        let mut info: FileOpenDlgInfos = core::mem::zeroed();

        init_filedlg_infoW(ofn, core::ptr::addr_of_mut!(info));
        return GetFileDialog95(core::ptr::addr_of_mut!(info), SAVE_DIALOG);
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetFileTitleA(lpFile: LPCSTR, lpTitle: LPSTR, cbBuf: WORD) -> ::core::ffi::c_short {
    let mut ret: ::core::ffi::c_int = 0;
    let mut strWFile: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let mut lpWTitle: LPWSTR = core::ptr::null_mut();

    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(strWFile), lpFile);
    lpWTitle = heap_alloc(((cbBuf as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
    ret = GetFileTitleW(strWFile.Buffer as LPCWSTR, lpWTitle, cbBuf) as ::core::ffi::c_int;
    if ret == 0 {
        WideCharToMultiByte(
            CP_ACP,
            0,
            lpWTitle as LPCWSTR,
            -1,
            lpTitle,
            cbBuf as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    RtlFreeUnicodeString(core::ptr::addr_of_mut!(strWFile));
    heap_free(lpWTitle as *mut ::core::ffi::c_void);
    return ret as ::core::ffi::c_short;
}

#[no_mangle]
pub unsafe extern "system" fn GetFileTitleW(lpFile: LPCWSTR, lpTitle: LPWSTR, cbBuf: WORD) -> i16 {
    let mut i: i32 = 0;
    let mut len: i32 = 0;

    if lpFile.is_null() || lpTitle.is_null() {
        return -1 as i16;
    }

    len = lstrlenW(lpFile);

    if len == 0 {
        return -1 as i16;
    }

    if !wcspbrk(lpFile, RUSTCONV_WSTR_0FAEDF66079A.as_ptr()).is_null() {
        return -1 as i16;
    }

    len -= 1;

    if *lpFile.offset(len as isize) == '/' as u16
        || *lpFile.offset(len as isize) == '\\' as u16
        || *lpFile.offset(len as isize) == ':' as u16
    {
        return -1 as i16;
    }

    i = len;
    while i >= 0 {
        if *lpFile.offset(i as isize) == '/' as u16
            || *lpFile.offset(i as isize) == '\\' as u16
            // Only a drive's colon separates: `file.txt:stream` keeps its name (upstream 50901ab3ff5).
            || (i == 1 && *lpFile.offset(1) == ':' as u16 && PathGetDriveNumberW(lpFile) >= 0)
        {
            i += 1;
            break;
        }
        i -= 1;
    }

    if i == -1 {
        i += 1;
    }

    len = lstrlenW(lpFile.offset(i as isize)) + 1;
    if (cbBuf as i32) < len {
        return len as i16;
    }

    lstrcpyW(lpTitle, lpFile.offset(i as isize));
    return 0 as i16;
}
