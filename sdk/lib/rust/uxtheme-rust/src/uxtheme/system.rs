// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::uxtheme::msstyles::MSSTYLES_CloseThemeClass;
use crate::uxtheme::msstyles::MSSTYLES_CloseThemeFile;
use crate::uxtheme::msstyles::MSSTYLES_FindPartState;
use crate::uxtheme::msstyles::MSSTYLES_GetThemeIni;
use crate::uxtheme::stylemap::MSSTYLES_LookupProperty;
use crate::uxtheme::msstyles::MSSTYLES_OpenThemeClass;
use crate::uxtheme::msstyles::MSSTYLES_OpenThemeFile;
use crate::uxtheme::msstyles::MSSTYLES_ParseThemeIni;
use crate::uxtheme::msstyles::MSSTYLES_ReferenceTheme;
use crate::uxtheme::errinfo::UXTHEME_DeleteParseErrorInfo;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_141EFDA4051C: [u16; 15] = [
    0x004Cu16, 0x0061, 0x0073, 0x0074, 0x0055, 0x0073, 0x0065, 0x0072, 0x004C, 0x0061,
    0x006E, 0x0067, 0x0049, 0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_4F8320D91E97: [u16; 2] = [0x0030u16, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_79252FEE9CC1: [u16; 11] = [
    0x0064u16, 0x0077, 0x006D, 0x0061, 0x0070, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
pub static RUSTCONV_WSTR_CCCAFA5CDA1F: [u16; 14] = [
    0x0075u16, 0x0078, 0x005F, 0x0057, 0x006E, 0x0064, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0065, 0x0078, 0x0074, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut gdwErrorInfoTlsIndex: DWORD = TLS_OUT_OF_INDEXES;

static mut szThemeManager: [WCHAR; 55] = [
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
    'T' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut szThemeActive: [WCHAR; 12] = [
    'T' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut szSizeName: [WCHAR; 9] = [
    'S' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut szColorName: [WCHAR; 10] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut szDllName: [WCHAR; 8] = [
    'D' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut szIniDocumentation: [WCHAR; 14] = [
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

#[no_mangle]
pub static mut hDllInst: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut atDialogThemeEnabled: ATOM = 0;

static mut dwThemeAppProperties: DWORD = (STAP_ALLOW_NONCLIENT | STAP_ALLOW_CONTROLS) as DWORD;

#[no_mangle]
pub static mut atWindowTheme: ATOM = 0;

static mut atSubAppName: ATOM = 0;

static mut atSubIdList: ATOM = 0;

#[no_mangle]
pub static mut atWndContext: ATOM = 0;

#[no_mangle]
pub static mut g_ActiveThemeFile: PTHEME_FILE =
    ::core::ptr::null::<_THEME_FILE>() as *mut _THEME_FILE;

#[no_mangle]
pub static mut g_UxThemeHandleTable: RTL_HANDLE_TABLE = _RTL_HANDLE_TABLE {
    MaximumNumberOfHandles: 0,
    SizeOfHandleTableEntry: 0,
    Reserved: [0; 2],
    FreeHandles: ::core::ptr::null::<_RTL_HANDLE_TABLE_ENTRY>() as *mut _RTL_HANDLE_TABLE_ENTRY,
    CommittedHandles: ::core::ptr::null::<_RTL_HANDLE_TABLE_ENTRY>()
        as *mut _RTL_HANDLE_TABLE_ENTRY,
    UnCommittedHandles: ::core::ptr::null::<_RTL_HANDLE_TABLE_ENTRY>()
        as *mut _RTL_HANDLE_TABLE_ENTRY,
    MaxReservedHandles: ::core::ptr::null::<_RTL_HANDLE_TABLE_ENTRY>()
        as *mut _RTL_HANDLE_TABLE_ENTRY,
};

#[no_mangle]
pub static mut g_cHandles: ::core::ffi::c_int = 0;

static mut SysColorsNames: [*const ::core::ffi::c_char; 31] = [
    b"Scrollbar\0" as *const u8 as *const ::core::ffi::c_char,
    b"Background\0" as *const u8 as *const ::core::ffi::c_char,
    b"ActiveTitle\0" as *const u8 as *const ::core::ffi::c_char,
    b"InactiveTitle\0" as *const u8 as *const ::core::ffi::c_char,
    b"Menu\0" as *const u8 as *const ::core::ffi::c_char,
    b"Window\0" as *const u8 as *const ::core::ffi::c_char,
    b"WindowFrame\0" as *const u8 as *const ::core::ffi::c_char,
    b"MenuText\0" as *const u8 as *const ::core::ffi::c_char,
    b"WindowText\0" as *const u8 as *const ::core::ffi::c_char,
    b"TitleText\0" as *const u8 as *const ::core::ffi::c_char,
    b"ActiveBorder\0" as *const u8 as *const ::core::ffi::c_char,
    b"InactiveBorder\0" as *const u8 as *const ::core::ffi::c_char,
    b"AppWorkSpace\0" as *const u8 as *const ::core::ffi::c_char,
    b"Hilight\0" as *const u8 as *const ::core::ffi::c_char,
    b"HilightText\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonFace\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonShadow\0" as *const u8 as *const ::core::ffi::c_char,
    b"GrayText\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonText\0" as *const u8 as *const ::core::ffi::c_char,
    b"InactiveTitleText\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonHilight\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonDkShadow\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonLight\0" as *const u8 as *const ::core::ffi::c_char,
    b"InfoText\0" as *const u8 as *const ::core::ffi::c_char,
    b"InfoWindow\0" as *const u8 as *const ::core::ffi::c_char,
    b"ButtonAlternateFace\0" as *const u8 as *const ::core::ffi::c_char,
    b"HotTrackingColor\0" as *const u8 as *const ::core::ffi::c_char,
    b"GradientActiveTitle\0" as *const u8 as *const ::core::ffi::c_char,
    b"GradientInactiveTitle\0" as *const u8 as *const ::core::ffi::c_char,
    b"MenuHilight\0" as *const u8 as *const ::core::ffi::c_char,
    b"MenuBar\0" as *const u8 as *const ::core::ffi::c_char,
];

static mut strColorKey: [WCHAR; 21] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keyFlatMenus: [WCHAR; 9] = [
    'F' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keyGradientCaption: [WCHAR; 16] = [
    'G' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keyNonClientMetrics: [WCHAR; 17] = [
    'N' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keyIconTitleFont: [WCHAR; 14] = [
    'I' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut backupSysParams: [BackupSysParam; 3] = unsafe {
    [
        BackupSysParam {
            spiGet: (SPI_GETFLATMENU as i32),
            spiSet: (SPI_SETFLATMENU as i32),
            keyName: &raw const keyFlatMenus as *const WCHAR,
        },
        BackupSysParam {
            spiGet: (SPI_GETGRADIENTCAPTIONS as i32),
            spiSet: (SPI_SETGRADIENTCAPTIONS as i32),
            keyName: &raw const keyGradientCaption as *const WCHAR,
        },
        BackupSysParam {
            spiGet: -(1 as ::core::ffi::c_int),
            spiSet: -(1 as ::core::ffi::c_int),
            keyName: ::core::ptr::null::<WCHAR>(),
        },
    ]
};

#[repr(C)]
pub struct BackupSysParam {
    pub spiGet: i32,
    pub spiSet: i32,
    pub keyName: *const u16,
}

unsafe impl Sync for BackupSysParam {}

pub const NUM_SYS_COLORS: i32 = 0x1f as i32;

pub type DWMISCOMPOSITIONENABLED = Option<unsafe extern "system" fn(enabled: *mut i32) -> HRESULT>;
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UXTHEME_send_theme_changed(hWnd: HWND, enable: LPARAM) -> BOOL {
    SendMessageW(hWnd, WM_THEMECHANGED as UINT, enable as WPARAM, 0 as LPARAM);
    return TRUE as BOOL;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UXTHEME_send_theme_changed(hWnd: HWND, enable: LPARAM) -> BOOL {
    SendMessageW(hWnd, WM_THEMECHANGED as UINT, enable as WPARAM, 0 as LPARAM);
    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn UXTHEME_broadcast_theme_changed(hWnd: HWND, enable: LPARAM) -> BOOL {
    if hWnd.is_null() {
        EnumWindows(
            Some(UXTHEME_broadcast_theme_changed as unsafe extern "system" fn(HWND, LPARAM) -> BOOL),
            enable,
        );
    } else {
        UXTHEME_send_theme_changed(hWnd, enable);
        EnumChildWindows(
            hWnd,
            Some(UXTHEME_send_theme_changed),
            enable,
        );
    }
    (TRUE as i32)
}
unsafe extern "C" fn query_reg_path(hKey: HKEY, lpszValue: LPCWSTR, pvData: LPVOID) -> DWORD {
    let mut dwRet: DWORD = 0;
    let mut dwType: DWORD = 0;
    let mut dwUnExpDataLen: DWORD = (MAX_PATH as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()) as DWORD;
    let mut dwExpDataLen: DWORD = 0;

    dwRet = RegQueryValueExW(hKey, lpszValue, core::ptr::null_mut(), &mut dwType, pvData as LPBYTE, &mut dwUnExpDataLen) as DWORD;
    if dwRet != ERROR_SUCCESS as DWORD && dwRet != ERROR_MORE_DATA as DWORD {
        return dwRet;
    }

    if dwType == REG_EXPAND_SZ as DWORD {
        let mut nBytesToAlloc: DWORD = 0;
        let mut szData: LPWSTR;

        if dwRet == ERROR_MORE_DATA as DWORD {
            let mut cNull: WCHAR = '\0' as u16;
            nBytesToAlloc = dwUnExpDataLen;

            szData = LocalAlloc(LMEM_ZEROINIT as UINT, nBytesToAlloc as SIZE_T) as LPWSTR;
            RegQueryValueExW(hKey, lpszValue, core::ptr::null_mut(), core::ptr::null_mut(), szData as LPBYTE, &mut nBytesToAlloc) as DWORD;
            dwExpDataLen = ExpandEnvironmentStringsW(szData as LPCWSTR, &mut cNull, 1 as DWORD) as DWORD;
            dwUnExpDataLen = max(nBytesToAlloc, dwExpDataLen);
            LocalFree(szData as HLOCAL);
        } else {
            nBytesToAlloc = ((lstrlenW(pvData as LPCWSTR) + 1 as core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>()) as DWORD;
            szData = LocalAlloc(LMEM_ZEROINIT as UINT, nBytesToAlloc as SIZE_T) as LPWSTR;
            lstrcpyW(szData, pvData as LPCWSTR);
            dwExpDataLen = ExpandEnvironmentStringsW(szData as LPCWSTR, pvData as LPWSTR, MAX_PATH as DWORD) as DWORD;
            if dwExpDataLen > MAX_PATH as DWORD {
                dwRet = ERROR_MORE_DATA as DWORD;
            }
            dwUnExpDataLen = max(nBytesToAlloc, dwExpDataLen);
            LocalFree(szData as HLOCAL);
        }
    }

    return dwRet;
}
unsafe extern "C" fn UXTHEME_SetActiveTheme(tf: PTHEME_FILE) -> HRESULT {
    if !g_ActiveThemeFile.is_null() {
        MSSTYLES_CloseThemeFile(g_ActiveThemeFile);
    }
    g_ActiveThemeFile = tf;
    if !g_ActiveThemeFile.is_null() {
        MSSTYLES_ReferenceTheme(g_ActiveThemeFile);
        MSSTYLES_ParseThemeIni(g_ActiveThemeFile);
    }
    S_OK
}
unsafe extern "C" fn bIsThemeActive(pszTheme: LPCWSTR, pszColor: LPCWSTR, pszSize: LPCWSTR) -> BOOL {
    if g_ActiveThemeFile.is_null() {
        return (FALSE) as BOOL;
    }

    if wcscmp(pszTheme, core::ptr::addr_of_mut!((*g_ActiveThemeFile).szThemeFile) as LPCWSTR) != 0 {
        return (FALSE) as BOOL;
    }

    if *pszColor.offset(0 as isize) == 0 {
        if (*g_ActiveThemeFile).pszAvailColors != (*g_ActiveThemeFile).pszSelectedColor {
            return (FALSE) as BOOL;
        }
    } else {
        if wcscmp(pszColor, (*g_ActiveThemeFile).pszSelectedColor as LPCWSTR) != 0 {
            return (FALSE) as BOOL;
        }
    }

    if *pszSize.offset(0 as isize) == 0 {
        if (*g_ActiveThemeFile).pszAvailSizes != (*g_ActiveThemeFile).pszSelectedSize {
            return (FALSE) as BOOL;
        }
    } else {
        if wcscmp(pszSize, (*g_ActiveThemeFile).pszSelectedSize as LPCWSTR) != 0 {
            return (FALSE) as BOOL;
        }
    }

    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_LoadTheme(bLoad: BOOL) {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut buffsize: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut tmp: [WCHAR; 10] = [0; 10];
    let mut pt: PTHEME_FILE = core::ptr::null_mut();
    let mut szCurrentTheme: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szCurrentColor: [WCHAR; 64] = [0; 64];
    let mut szCurrentSize: [WCHAR; 64] = [0; 64];
    let mut bThemeActive: BOOL = (FALSE) as BOOL;

    if bLoad != (FALSE as BOOL) && g_bThemeHooksActive != 0 {
        if RegOpenKeyW(
            HKEY_CURRENT_USER,
            szThemeManager.as_ptr() as LPCWSTR,
            &mut hKey,
        ) == 0
        {
            buffsize = core::mem::size_of_val(&tmp) as DWORD;
            if RegQueryValueExW(
                hKey,
                szThemeActive.as_ptr() as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                tmp.as_mut_ptr() as LPBYTE,
                &mut buffsize,
            ) == 0
            {
                bThemeActive = (tmp[0] != '0' as WCHAR) as BOOL;
            } else {
                bThemeActive = (FALSE) as BOOL;
            }
            buffsize = core::mem::size_of_val(&szCurrentColor) as DWORD;
            if RegQueryValueExW(
                hKey,
                szColorName.as_ptr() as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                szCurrentColor.as_mut_ptr() as LPBYTE,
                &mut buffsize,
            ) == 0
            {
                szCurrentColor[0] = 0 as WCHAR;
            }
            buffsize = core::mem::size_of_val(&szCurrentSize) as DWORD;
            if RegQueryValueExW(
                hKey,
                szSizeName.as_ptr() as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                szCurrentSize.as_mut_ptr() as LPBYTE,
                &mut buffsize,
            ) == 0
            {
                szCurrentSize[0] = 0 as WCHAR;
            }
            if query_reg_path(
                hKey,
                szDllName.as_ptr() as LPCWSTR,
                szCurrentTheme.as_mut_ptr() as LPVOID,
            ) == 0
            {
                szCurrentTheme[0] = 0 as WCHAR;
            }
            RegCloseKey(hKey);
        }
    } else {
        bThemeActive = (FALSE) as BOOL;
    }

    if bThemeActive != 0 {
        if bIsThemeActive(
            szCurrentTheme.as_ptr() as LPCWSTR,
            szCurrentColor.as_ptr() as LPCWSTR,
            szCurrentSize.as_ptr() as LPCWSTR,
        ) != 0
        {
            return;
        }

        hr = MSSTYLES_OpenThemeFile(
            szCurrentTheme.as_ptr() as LPCWSTR,
            (if szCurrentColor[0] != 0 {
                szCurrentColor.as_ptr()
            } else {
                core::ptr::null()
            }) as LPCWSTR,
            (if szCurrentSize[0] != 0 {
                szCurrentSize.as_ptr()
            } else {
                core::ptr::null()
            }) as LPCWSTR,
            &mut pt,
        );
        if hr < 0 {
            bThemeActive = (FALSE) as BOOL;
        } else {
            UXTHEME_SetActiveTheme(pt);
            MSSTYLES_CloseThemeFile(pt);
        }
    }
    if bThemeActive == 0 {
        UXTHEME_SetActiveTheme(core::ptr::null_mut());
    }
}
unsafe extern "C" fn save_sys_colors(mut baseKey: HKEY) {
    let mut colorStr: [::core::ffi::c_char; 13] = [0; 13];
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut i: ::core::ffi::c_int = 0;
    if RegCreateKeyExW(
        baseKey,
        &raw const strColorKey as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_ALL_ACCESS,
        core::ptr::null_mut(),
        &raw mut hKey,
        core::ptr::null_mut(),
    ) == (ERROR_SUCCESS as i32)
    {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_SYS_COLORS {
            let col: COLORREF = GetSysColor(i) as COLORREF;
            sprintf(
                colorStr.as_mut_ptr(),
                b"%d %d %d\0".as_ptr() as *const ::core::ffi::c_char,
                GetRValue!(col) as ::core::ffi::c_int,
                GetGValue!(col) as ::core::ffi::c_int,
                GetBValue!(col) as ::core::ffi::c_int,
            );
            RegSetValueExA(
                hKey,
                SysColorsNames[i as usize],
                0,
                REG_SZ,
                colorStr.as_mut_ptr() as *mut BYTE,
                strlen(colorStr.as_mut_ptr()).wrapping_add(1 as size_t)
                    as DWORD,
            );
            i += 1;
        }
        RegCloseKey(hKey);
    }
}
unsafe extern "C" fn UXTHEME_BackupSystemMetrics() {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut bsp: *const BackupSysParam = &raw const backupSysParams as *const BackupSysParam;

    if RegCreateKeyExW(
        HKEY_CURRENT_USER,
        &raw const szThemeManager as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_ALL_ACCESS,
        core::ptr::null_mut(),
        &raw mut hKey,
        core::ptr::null_mut(),
    ) == (ERROR_SUCCESS as i32)
    {
        let mut ncm: NONCLIENTMETRICSW = core::mem::zeroed();
        let mut iconTitleFont: LOGFONTW = core::mem::zeroed();

        /* back up colors */
        save_sys_colors(hKey);

        /* back up "other" settings */
        while (*bsp).spiGet >= 0 {
            let mut value: DWORD = 0;

            SystemParametersInfoW(
                (*bsp).spiGet as UINT,
                0,
                &raw mut value as PVOID,
                0,
            );
            RegSetValueExW(
                hKey,
                (*bsp).keyName as LPCWSTR,
                0,
                REG_DWORD,
                &raw mut value as LPBYTE as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );

            bsp = bsp.offset(1);
        }

        /* back up non-client metrics */
        memset(
            &raw mut ncm as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<NONCLIENTMETRICSW>() as size_t,
        );
        ncm.cbSize = core::mem::size_of::<NONCLIENTMETRICSW>() as UINT;
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            core::mem::size_of::<NONCLIENTMETRICSW>() as UINT,
            &raw mut ncm as PVOID,
            0,
        );
        RegSetValueExW(
            hKey,
            &raw const keyNonClientMetrics as LPCWSTR,
            0,
            REG_BINARY,
            &raw mut ncm as LPBYTE as *const BYTE,
            core::mem::size_of::<NONCLIENTMETRICSW>() as DWORD,
        );
        memset(
            &raw mut iconTitleFont as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<LOGFONTW>() as size_t,
        );
        SystemParametersInfoW(
            SPI_GETICONTITLELOGFONT,
            core::mem::size_of::<LOGFONTW>() as UINT,
            &raw mut iconTitleFont as PVOID,
            0,
        );
        RegSetValueExW(
            hKey,
            &raw const keyIconTitleFont as LPCWSTR,
            0,
            REG_BINARY,
            &raw mut iconTitleFont as LPBYTE as *const BYTE,
            core::mem::size_of::<LOGFONTW>() as DWORD,
        );

        RegCloseKey(hKey);
    }
}
unsafe extern "C" fn UXTHEME_RestoreSystemMetrics() {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut bsp: *const BackupSysParam = &raw const backupSysParams as *const BackupSysParam;

    if RegOpenKeyExW(HKEY_CURRENT_USER, &raw const szThemeManager as LPCWSTR,
        0, KEY_QUERY_VALUE, &raw mut hKey) == (ERROR_SUCCESS as i32)
    {
        let mut colorKey: HKEY = core::ptr::null_mut();

        /* read backed-up colors */
        if RegOpenKeyExW(hKey, &raw const strColorKey as LPCWSTR,
            0, KEY_QUERY_VALUE, &raw mut colorKey) == (ERROR_SUCCESS as i32)
        {
            let mut i: ::core::ffi::c_int = 0;
            let mut sysCols: [COLORREF; (NUM_SYS_COLORS as _)] = [0; (NUM_SYS_COLORS as _)];
            let mut sysColsIndices: [::core::ffi::c_int; (NUM_SYS_COLORS as _)] = [0; (NUM_SYS_COLORS as _)];
            let mut sysColCount: ::core::ffi::c_int = 0;

            i = 0;
            while i < NUM_SYS_COLORS {
                let mut type_0: DWORD = 0;
                let mut colorStr: [::core::ffi::c_char; 13] = [0; 13];
                let mut count: DWORD = ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as DWORD;

                if RegQueryValueExA(colorKey, SysColorsNames[i as usize], core::ptr::null_mut(),
                    &raw mut type_0, &raw mut colorStr as *mut ::core::ffi::c_char as LPBYTE,
                    &raw mut count) == (ERROR_SUCCESS as i32)
                {
                    let mut r: ::core::ffi::c_int = 0;
                    let mut g: ::core::ffi::c_int = 0;
                    let mut b: ::core::ffi::c_int = 0;
                    if sscanf(&raw mut colorStr as *mut ::core::ffi::c_char,
                        b"%d %d %d\0".as_ptr() as *const ::core::ffi::c_char,
                        &raw mut r, &raw mut g, &raw mut b) == 3
                    {
                        sysColsIndices[sysColCount as usize] = i;
                        sysCols[sysColCount as usize] = RGB!(r as BYTE, g as BYTE, b as BYTE);
                        sysColCount += 1;
                    }
                }
                i += 1;
            }
            RegCloseKey(colorKey);

            SetSysColors(sysColCount, &raw mut sysColsIndices as *mut ::core::ffi::c_int,
                &raw mut sysCols as *mut COLORREF);
        }

        /* read backed-up other settings */
        while (*bsp).spiGet >= 0 {
            let mut value: DWORD = 0;
            let mut count: DWORD = ::core::mem::size_of::<DWORD>() as DWORD;
            let mut type_1: DWORD = 0;

            if RegQueryValueExW(hKey, (*bsp).keyName as LPCWSTR, core::ptr::null_mut(),
                &raw mut type_1, &raw mut value as LPBYTE, &raw mut count) == (ERROR_SUCCESS as i32)
            {
                SystemParametersInfoW((*bsp).spiSet as UINT, 0 as UINT,
                    UlongToPtr!(value) as PVOID, SPIF_UPDATEINIFILE as UINT);
            }

            bsp = bsp.offset(1);
        }

        /* read backed-up non-client metrics */
        {
            let mut ncm: NONCLIENTMETRICSW = core::mem::zeroed();
            let mut iconTitleFont: LOGFONTW = core::mem::zeroed();
            let mut count: DWORD = ::core::mem::size_of::<NONCLIENTMETRICSW>() as DWORD;
            let mut type_2: DWORD = 0;

            if RegQueryValueExW(hKey, &raw const keyNonClientMetrics as LPCWSTR, core::ptr::null_mut(),
                &raw mut type_2, &raw mut ncm as LPBYTE, &raw mut count) == (ERROR_SUCCESS as i32)
            {
                SystemParametersInfoW(SPI_SETNONCLIENTMETRICS as UINT,
                    count as UINT, &raw mut ncm as PVOID, SPIF_UPDATEINIFILE as UINT);
            }

            count = ::core::mem::size_of::<LOGFONTW>() as DWORD;

            if RegQueryValueExW(hKey, &raw const keyIconTitleFont as LPCWSTR, core::ptr::null_mut(),
                &raw mut type_2, &raw mut iconTitleFont as LPBYTE, &raw mut count) == (ERROR_SUCCESS as i32)
            {
                SystemParametersInfoW(SPI_SETICONTITLELOGFONT as UINT,
                    count as UINT, &raw mut iconTitleFont as PVOID, SPIF_UPDATEINIFILE as UINT);
            }
        }

        RegCloseKey(hKey);
    }
}
unsafe extern "C" fn UXTHEME_SaveSystemMetrics() {
    let mut bsp: *const BackupSysParam = &raw const backupSysParams as *const BackupSysParam;
    let mut ncm: NONCLIENTMETRICSW = core::mem::zeroed();
    let mut iconTitleFont: LOGFONTW = core::mem::zeroed();

    save_sys_colors(HKEY_CURRENT_USER);

    while (*bsp).spiGet >= 0 {
        let mut value: DWORD = 0;
        SystemParametersInfoW(
            (*bsp).spiGet as UINT,
            0 as UINT,
            &raw mut value as PVOID,
            0 as UINT,
        );
        SystemParametersInfoW(
            (*bsp).spiSet as UINT,
            0 as UINT,
            UlongToPtr!(value as ULONG) as PVOID,
            SPIF_UPDATEINIFILE as UINT,
        );
        bsp = bsp.offset(1);
    }

    memset(
        &raw mut ncm as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<NONCLIENTMETRICSW>() as size_t,
    );
    ncm.cbSize = core::mem::size_of::<NONCLIENTMETRICSW>() as UINT;
    SystemParametersInfoW(
        SPI_GETNONCLIENTMETRICS as UINT,
        core::mem::size_of::<NONCLIENTMETRICSW>() as UINT,
        &raw mut ncm as PVOID,
        0 as UINT,
    );
    SystemParametersInfoW(
        SPI_SETNONCLIENTMETRICS as UINT,
        core::mem::size_of::<NONCLIENTMETRICSW>() as UINT,
        &raw mut ncm as PVOID,
        SPIF_UPDATEINIFILE as UINT,
    );

    memset(
        &raw mut iconTitleFont as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<LOGFONTW>() as size_t,
    );
    SystemParametersInfoW(
        SPI_GETICONTITLELOGFONT as UINT,
        core::mem::size_of::<LOGFONTW>() as UINT,
        &raw mut iconTitleFont as PVOID,
        0 as UINT,
    );
    SystemParametersInfoW(
        SPI_SETICONTITLELOGFONT as UINT,
        core::mem::size_of::<LOGFONTW>() as UINT,
        &raw mut iconTitleFont as PVOID,
        (SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) as UINT,
    );
}
unsafe extern "C" fn UXTHEME_ApplyTheme(tf: PTHEME_FILE) -> HRESULT {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut tmp: [WCHAR; 2] = [0; 2];
    let mut hr: HRESULT;

    if !tf.is_null() && g_ActiveThemeFile.is_null() {
        UXTHEME_BackupSystemMetrics();
    }

    hr = UXTHEME_SetActiveTheme(tf);
    if hr < 0 {
        return hr;
    }

    if tf.is_null() {
        UXTHEME_RestoreSystemMetrics();
    }

    if RegCreateKeyW(HKEY_CURRENT_USER, &raw const szThemeManager as LPCWSTR, &raw mut hKey) == 0 {
        tmp[0 as usize] = if !g_ActiveThemeFile.is_null() { '1' as WCHAR } else { '0' as WCHAR };
        tmp[1 as usize] = 0;
        RegSetValueExW(
            hKey,
            &raw const szThemeActive as LPCWSTR,
            0 as DWORD,
            REG_SZ as DWORD,
            &raw mut tmp as *mut WCHAR as *const BYTE,
            (core::mem::size_of::<WCHAR>() * 2 as usize) as DWORD,
        );
        if !g_ActiveThemeFile.is_null() {
            RegSetValueExW(
                hKey,
                &raw const szColorName as LPCWSTR,
                0 as DWORD,
                REG_SZ as DWORD,
                (*tf).pszSelectedColor as *const BYTE,
                (((lstrlenW((*tf).pszSelectedColor as LPCWSTR) + 1) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD,
            );
            RegSetValueExW(
                hKey,
                &raw const szSizeName as LPCWSTR,
                0 as DWORD,
                REG_SZ as DWORD,
                (*tf).pszSelectedSize as *const BYTE,
                (((lstrlenW((*tf).pszSelectedSize as LPCWSTR) + 1) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD,
            );
            RegSetValueExW(
                hKey,
                &raw const szDllName as LPCWSTR,
                0 as DWORD,
                REG_SZ as DWORD,
                &raw mut (*tf).szThemeFile as *mut WCHAR as *const BYTE,
                (((lstrlenW(&raw mut (*tf).szThemeFile as *mut WCHAR as LPCWSTR) + 1) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD,
            );
            {
                let mut buf: [WCHAR; 11] = [0; 11];
                let mut cch: UINT = wsprintfW(
                    &raw mut buf as LPWSTR,
                    RUSTCONV_WSTR_69A283E639E4.as_ptr() as LPCWSTR,
                    GetUserDefaultUILanguage() as core::ffi::c_int,
                ) as UINT;
                cch = cch.wrapping_add(1);
                RegSetValueExW(
                    hKey,
                    RUSTCONV_WSTR_141EFDA4051C.as_ptr() as LPCWSTR,
                    0 as DWORD,
                    REG_SZ as DWORD,
                    &raw mut buf as *mut WCHAR as *const BYTE,
                    (cch as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
                );
            }
        } else {
            RegDeleteValueW(hKey, &raw const szColorName as LPCWSTR);
            RegDeleteValueW(hKey, &raw const szSizeName as LPCWSTR);
            RegDeleteValueW(hKey, &raw const szDllName as LPCWSTR);
            RegDeleteValueW(hKey, RUSTCONV_WSTR_141EFDA4051C.as_ptr() as LPCWSTR);
        }
        RegCloseKey(hKey);
    } else { WINE_TRACE!("Failed to open theme registry key\n"); }

    UXTHEME_SaveSystemMetrics();

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_InitSystem(hInst: HINSTANCE) {
    static szWindowTheme: [WCHAR; 9] = [0x0075u16, 0x0078, 0x005F, 0x0074, 0x0068, 0x0065, 0x006D, 0x0065, 0x0000];
    static szSubAppName: [WCHAR; 10] = [0x0075u16, 0x0078, 0x005F, 0x0073, 0x0075, 0x0062, 0x0061, 0x0070, 0x0070, 0x0000];
    static szSubIdList: [WCHAR; 12] = [
    0x0075u16, 0x0078, 0x005F, 0x0073, 0x0075, 0x0062, 0x0069, 0x0064, 0x006C, 0x0073,
    0x0074, 0x0000,
];
    static szDialogThemeEnabled: [WCHAR; 15] = [
    0x0075u16, 0x0078, 0x005F, 0x0064, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0074,
    0x0068, 0x0065, 0x006D, 0x0065, 0x0000,
];

    hDllInst = hInst;

    atWindowTheme = GlobalAddAtomW(&raw const szWindowTheme as LPCWSTR);
    atSubAppName = GlobalAddAtomW(&raw const szSubAppName as LPCWSTR);
    atSubIdList = GlobalAddAtomW(&raw const szSubIdList as LPCWSTR);
    atDialogThemeEnabled = GlobalAddAtomW(&raw const szDialogThemeEnabled as LPCWSTR);
    atWndContext = GlobalAddAtomW(RUSTCONV_WSTR_CCCAFA5CDA1F.as_ptr());

    RtlInitializeHandleTable(0xFFF, ::core::mem::size_of::<UXTHEME_HANDLE>() as ULONG, &raw mut g_UxThemeHandleTable);
    g_cHandles = 0;

    gdwErrorInfoTlsIndex = TlsAlloc();
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_UnInitSystem(hInst: HINSTANCE) {
    UXTHEME_DeleteParseErrorInfo();
    TlsFree(gdwErrorInfoTlsIndex);
    gdwErrorInfoTlsIndex = TLS_OUT_OF_INDEXES;
}

#[no_mangle]
pub unsafe extern "system" fn IsAppThemed() -> BOOL {
    SetLastError(ERROR_SUCCESS);
    (g_ActiveThemeFile != core::ptr::null_mut()) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn IsThemeActive() -> BOOL {
    let mut bActive: BOOL;
    let mut Result: LRESULT;
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut tmp: [WCHAR; 10] = [0; 10];
    let mut buffsize: DWORD;

    SetLastError(ERROR_SUCCESS);

    if !g_ActiveThemeFile.is_null() {
        return (TRUE) as BOOL;
    }

    if g_bThemeHooksActive != 0 {
        return (FALSE) as BOOL;
    }

    bActive = (FALSE) as BOOL;
    Result = RegOpenKeyW(HKEY_CURRENT_USER, &raw const szThemeManager as LPCWSTR, &raw mut hKey) as LRESULT;
    if Result == ERROR_SUCCESS as LRESULT {
        buffsize = core::mem::size_of_val(&tmp) as DWORD;
        if RegQueryValueExW(
            hKey,
            &raw const szThemeActive as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw mut tmp as *mut WCHAR as LPBYTE,
            &raw mut buffsize,
        ) == 0
        {
            bActive = (tmp[0] != '0' as WCHAR) as BOOL;
        }
        RegCloseKey(hKey);
    }

    return bActive;
}
pub unsafe extern "system" fn IsCompositionActive() -> BOOL {
    let mut bIsCompositionActive: BOOL = 0;
    let mut hdwmapi: HMODULE = GetModuleHandleW(RUSTCONV_WSTR_79252FEE9CC1.as_ptr());

    if hdwmapi.is_null() {
        hdwmapi = LoadLibraryW(RUSTCONV_WSTR_79252FEE9CC1.as_ptr());
        if hdwmapi.is_null() {
            ERR!(b"Failed to load dwmapi\n\0".as_ptr() as PCHAR);
            return (FALSE) as BOOL;
        }
    }
    // Divergence from the C: system.c resolves DwmIsCompositionEnabled only inside the
    // LoadLibrary branch, so when dwmapi.dll is ALREADY loaded it calls through an
    // uninitialized local. The intent is plainly "resolve the export from the module either
    // way", so it is resolved on both paths here.
    let pDwmIsCompositionEnabled = ::core::mem::transmute::<FARPROC, DWMISCOMPOSITIONENABLED>(
        GetProcAddress(hdwmapi as HINSTANCE, b"DwmIsCompositionEnabled\0".as_ptr() as LPCSTR),
    );
    let Some(pDwmIsCompositionEnabled) = pDwmIsCompositionEnabled else {
        return (FALSE) as BOOL;
    };

    if pDwmIsCompositionEnabled(&raw mut bIsCompositionActive) == S_OK {
        return bIsCompositionActive;
    }

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn EnableTheming(fEnable: BOOL) -> HRESULT {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut szEnabled: [u16; 2] = [0x0030u16, 0x0000];

    if fEnable != ((!g_ActiveThemeFile.is_null()) as BOOL) {
        if fEnable != 0 {
            UXTHEME_BackupSystemMetrics();
        } else {
            UXTHEME_RestoreSystemMetrics();
        }
        UXTHEME_SaveSystemMetrics();

        if fEnable != 0 {
            szEnabled[0 as usize] = '1' as u16;
        }
        if RegOpenKeyW(HKEY_CURRENT_USER, szThemeManager.as_ptr(), &mut hKey) == 0 {
            RegSetValueExW(
                hKey,
                szThemeActive.as_ptr(),
                0,
                REG_SZ,
                szEnabled.as_mut_ptr() as LPBYTE,
                core::mem::size_of::<WCHAR>() as DWORD,
            );
            RegCloseKey(hKey);
        }
        UXTHEME_broadcast_theme_changed(core::ptr::null_mut(), (fEnable) as LPARAM);
    }
    return S_OK;
}
unsafe extern "C" fn UXTHEME_SetWindowProperty(hwnd: HWND, aProp: ATOM, pszValue: LPCWSTR) -> HRESULT {
    let mut pszValue = pszValue;
    let oldValue: ATOM = RemovePropW(hwnd, MAKEINTATOM!(aProp) as LPCWSTR) as usize as ATOM;
    if oldValue != 0 {
        DeleteAtom(oldValue);
    }

    if !pszValue.is_null() {
        let mut atValue: ATOM;

        if *pszValue.add(0 as usize) == 0 {
            pszValue = RUSTCONV_WSTR_4F8320D91E97.as_ptr();
        }

        atValue = AddAtomW(pszValue);
        if atValue == 0 {
            ERR!(
                b"AddAtomW for %S failed with last error %d!\n\0".as_ptr() as PCHAR,
                pszValue,
                GetLastError(),
            );
            return HRESULT_FROM_WIN32!(GetLastError());
        }

        if SetPropW(
            hwnd,
            MAKEINTATOM!(aProp) as LPCWSTR,
            (MAKEINTATOM!(atValue) as LPWSTR).cast(),
        ) == 0
        {
            ERR!(
                b"SetPropW for atom %d failed with last error %d\n\0".as_ptr() as PCHAR,
                aProp as core::ffi::c_int,
                GetLastError(),
            );
            if atValue != 0 {
                DeleteAtom(atValue);
            }
            return HRESULT_FROM_WIN32!(GetLastError());
        }
    }
    return S_OK;
}
unsafe extern "C" fn UXTHEME_GetWindowProperty(hwnd: HWND, aProp: ATOM, pszBuffer: LPWSTR, dwLen: core::ffi::c_int) -> LPWSTR {
    let atValue: ATOM = GetPropW(hwnd, MAKEINTATOM!(aProp) as LPCWSTR) as usize as ATOM;
    if atValue != 0 {
        if GetAtomNameW(atValue, pszBuffer, dwLen) != 0 {
            return pszBuffer;
        }
    }
    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn ValidateHandle(hTheme: HTHEME) -> PTHEME_CLASS {
    let mut pHandle: PUXTHEME_HANDLE;

    if g_bThemeHooksActive == 0 || hTheme.is_null() || hTheme == INVALID_HANDLE_VALUE {
        return core::ptr::null_mut();
    }

    if RtlIsValidHandle(
        core::ptr::addr_of_mut!(g_UxThemeHandleTable),
        hTheme as PRTL_HANDLE_TABLE_ENTRY,
    ) == 0u8
    {
        ERR!(b"Invalid handle 0x%x!\n\0".as_ptr() as PCHAR, hTheme);
        return core::ptr::null_mut();
    }

    pHandle = hTheme as PUXTHEME_HANDLE;
    (*pHandle).pClass
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn OpenThemeDataInternal(ThemeFile: PTHEME_FILE, hwnd: HWND, pszClassList: LPCWSTR, flags: DWORD) -> HTHEME {
    let mut szAppBuff: [WCHAR; 256] = [0; 256];
    let mut szClassBuff: [WCHAR; 256] = [0; 256];
    let mut pszAppName: LPCWSTR;
    let mut pszUseClassList: LPCWSTR;
    let mut hTheme: HTHEME = core::ptr::null_mut();

    if pszClassList.is_null() {
        SetLastError(E_POINTER as DWORD);
        return core::ptr::null_mut();
    }

    if (flags & OTD_NONCLIENT as DWORD) != 0 && (dwThemeAppProperties & STAP_ALLOW_NONCLIENT as DWORD) == 0 {
        SetLastError(E_PROP_ID_UNSUPPORTED as DWORD);
        return core::ptr::null_mut();
    }

    if (flags & OTD_NONCLIENT as DWORD) == 0 && (dwThemeAppProperties & STAP_ALLOW_CONTROLS as DWORD) == 0 {
        SetLastError(E_PROP_ID_UNSUPPORTED as DWORD);
        return core::ptr::null_mut();
    }

    if !ThemeFile.is_null() {
        pszAppName = UXTHEME_GetWindowProperty(
            hwnd,
            atSubAppName,
            szAppBuff.as_mut_ptr(),
            (core::mem::size_of_val(&szAppBuff) / core::mem::size_of_val(&szAppBuff[0])) as core::ffi::c_int,
        ) as LPCWSTR;
        pszUseClassList = UXTHEME_GetWindowProperty(
            hwnd,
            atSubIdList,
            szClassBuff.as_mut_ptr(),
            (core::mem::size_of_val(&szClassBuff) / core::mem::size_of_val(&szClassBuff[0])) as core::ffi::c_int,
        ) as LPCWSTR;
        if pszUseClassList.is_null() {
            pszUseClassList = pszClassList;
        }

        if !pszUseClassList.is_null() {
            let mut pClass: PTHEME_CLASS;
            let mut pHandle: PUXTHEME_HANDLE;

            if (*ThemeFile).classes.is_null() {
                MSSTYLES_ParseThemeIni(ThemeFile);
            }
            pClass = MSSTYLES_OpenThemeClass(ThemeFile, pszAppName, pszUseClassList);

            if !pClass.is_null() {
                pHandle = RtlAllocateHandle(
                    core::ptr::addr_of_mut!(g_UxThemeHandleTable),
                    core::ptr::null_mut(),
                ) as PUXTHEME_HANDLE;
                if !pHandle.is_null() {
                    g_cHandles += 1;
                    (*pHandle).pClass = pClass;
                    (*pHandle).Handle.__bindgen_anon_1.Flags = RTL_HANDLE_VALID as ULONG;
                    hTheme = pHandle as HTHEME;
                } else {
                    MSSTYLES_CloseThemeClass(pClass);
                }
            }
        }
    }

    if IsWindow(hwnd) != 0 {
        if (flags & OTD_NONCLIENT as DWORD) == 0 as DWORD {
            SetPropW(hwnd, MAKEINTATOM!(atWindowTheme) as LPCWSTR, hTheme as HANDLE);
        }
    } else {
        SetLastError(E_PROP_ID_UNSUPPORTED as DWORD);
    }

    SetLastError(
        (if !hTheme.is_null() { ERROR_SUCCESS } else { E_PROP_ID_UNSUPPORTED as DWORD }),
    );

    return hTheme;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn OpenThemeDataInternal(ThemeFile: PTHEME_FILE, hwnd: HWND, pszClassList: LPCWSTR, flags: DWORD) -> HTHEME {
    let mut szAppBuff: [WCHAR; 256] = [0; 256];
    let mut szClassBuff: [WCHAR; 256] = [0; 256];
    let mut pszAppName: LPCWSTR;
    let mut pszUseClassList: LPCWSTR;
    let mut hTheme: HTHEME = core::ptr::null_mut();

    if pszClassList.is_null() {
        SetLastError(E_POINTER as DWORD);
        return core::ptr::null_mut();
    }

    if (flags & OTD_NONCLIENT as DWORD) != 0 && (dwThemeAppProperties & STAP_ALLOW_NONCLIENT as DWORD) == 0 {
        SetLastError(E_PROP_ID_UNSUPPORTED as DWORD);
        return core::ptr::null_mut();
    }

    if (flags & OTD_NONCLIENT as DWORD) == 0 && (dwThemeAppProperties & STAP_ALLOW_CONTROLS as DWORD) == 0 {
        SetLastError(E_PROP_ID_UNSUPPORTED as DWORD);
        return core::ptr::null_mut();
    }

    if !ThemeFile.is_null() {
        pszAppName = UXTHEME_GetWindowProperty(
            hwnd,
            atSubAppName,
            szAppBuff.as_mut_ptr(),
            (core::mem::size_of_val(&szAppBuff) / core::mem::size_of_val(&szAppBuff[0])) as core::ffi::c_int,
        ) as LPCWSTR;
        pszUseClassList = UXTHEME_GetWindowProperty(
            hwnd,
            atSubIdList,
            szClassBuff.as_mut_ptr(),
            (core::mem::size_of_val(&szClassBuff) / core::mem::size_of_val(&szClassBuff[0])) as core::ffi::c_int,
        ) as LPCWSTR;
        if pszUseClassList.is_null() {
            pszUseClassList = pszClassList;
        }

        if !pszUseClassList.is_null() {
            let mut pClass: PTHEME_CLASS;
            let mut pHandle: PUXTHEME_HANDLE;

            if (*ThemeFile).classes.is_null() {
                MSSTYLES_ParseThemeIni(ThemeFile);
            }
            pClass = MSSTYLES_OpenThemeClass(ThemeFile, pszAppName, pszUseClassList);

            if !pClass.is_null() {
                pHandle = RtlAllocateHandle(
                    core::ptr::addr_of_mut!(g_UxThemeHandleTable),
                    core::ptr::null_mut(),
                ) as PUXTHEME_HANDLE;
                if !pHandle.is_null() {
                    g_cHandles += 1;
                    (*pHandle).pClass = pClass;
                    (*pHandle).Handle.__bindgen_anon_1.Flags = RTL_HANDLE_VALID as ULONG;
                    hTheme = pHandle as HTHEME;
                } else {
                    MSSTYLES_CloseThemeClass(pClass);
                }
            }
        }
    }

    if IsWindow(hwnd) != 0 {
        if (flags & OTD_NONCLIENT as DWORD) == 0 as DWORD {
            SetPropW(hwnd, MAKEINTATOM!(atWindowTheme) as LPCWSTR, hTheme as HANDLE);
        }
    } else {
        SetLastError(E_PROP_ID_UNSUPPORTED as DWORD);
    }

    SetLastError(
        (if !hTheme.is_null() { ERROR_SUCCESS } else { E_PROP_ID_UNSUPPORTED as DWORD }),
    );

    return hTheme;
}

#[no_mangle]
pub unsafe extern "system" fn OpenThemeDataEx(hwnd: HWND, pszClassList: LPCWSTR, flags: DWORD) -> HTHEME {
    OpenThemeDataInternal(g_ActiveThemeFile, hwnd, pszClassList, flags)
}

#[no_mangle]
pub unsafe extern "system" fn OpenThemeDataFromFile(hThemeFile: HTHEMEFILE, hwnd: HWND, pszClassList: LPCWSTR, flags: DWORD) -> HTHEME {
    OpenThemeDataInternal(hThemeFile as PTHEME_FILE, hwnd, pszClassList, flags)
}

#[no_mangle]
pub unsafe extern "system" fn OpenThemeData(hwnd: HWND, pszClassList: LPCWSTR) -> HTHEME {
    OpenThemeDataInternal(g_ActiveThemeFile, hwnd, pszClassList, 0)
}
pub unsafe extern "system" fn OpenThemeDataForDpi(hwnd: HWND, pszClassList: LPCWSTR, dpi: UINT) -> HTHEME {
    let _ = dpi;
    FIXME!(b"dpi (%x) is currently ignored\0".as_ptr() as PCHAR, dpi);
    OpenThemeDataInternal(g_ActiveThemeFile, hwnd, pszClassList, 0)
}

#[no_mangle]
pub unsafe extern "system" fn GetWindowTheme(hwnd: HWND) -> HTHEME {
    if IsWindow(hwnd) == 0 {
        SetLastError(E_HANDLE as DWORD);
        return core::ptr::null_mut();
    }

    GetPropW(hwnd, MAKEINTATOM!(atWindowTheme)) as HTHEME
}

#[no_mangle]
pub unsafe extern "system" fn SetWindowTheme(hwnd: HWND, pszSubAppName: LPCWSTR, pszSubIdList: LPCWSTR) -> HRESULT {
    let mut hr: HRESULT;
    if IsWindow(hwnd) == 0 {
        return E_HANDLE;
    }

    hr = UXTHEME_SetWindowProperty(hwnd, atSubAppName, pszSubAppName);
    if !(hr >= 0) {
        return hr;
    }

    hr = UXTHEME_SetWindowProperty(hwnd, atSubIdList, pszSubIdList);
    if !(hr >= 0) {
        return hr;
    }

    UXTHEME_broadcast_theme_changed(hwnd, (TRUE) as LPARAM);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GetCurrentThemeName(
    pszThemeFileName: LPWSTR,
    dwMaxNameChars: core::ffi::c_int,
    pszColorBuff: LPWSTR,
    cchMaxColorChars: core::ffi::c_int,
    pszSizeBuff: LPWSTR,
    cchMaxSizeChars: core::ffi::c_int,
) -> HRESULT {
    let mut cchar: core::ffi::c_int;

    if g_ActiveThemeFile.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }

    if !pszThemeFileName.is_null() && dwMaxNameChars != 0 {
        cchar = lstrlenW(core::ptr::addr_of_mut!((*g_ActiveThemeFile).szThemeFile) as *mut WCHAR as LPCWSTR) + 1;
        if cchar > dwMaxNameChars {
            return HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER);
        }
        lstrcpynW(pszThemeFileName, core::ptr::addr_of_mut!((*g_ActiveThemeFile).szThemeFile) as *mut WCHAR as LPCWSTR, cchar);
    }

    if !pszColorBuff.is_null() && cchMaxColorChars != 0 {
        cchar = lstrlenW((*g_ActiveThemeFile).pszSelectedColor as LPCWSTR) + 1;
        if cchar > cchMaxColorChars {
            return HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER);
        }
        lstrcpynW(pszColorBuff, (*g_ActiveThemeFile).pszSelectedColor as LPCWSTR, cchar);
    }

    if !pszSizeBuff.is_null() && cchMaxSizeChars != 0 {
        cchar = lstrlenW((*g_ActiveThemeFile).pszSelectedSize as LPCWSTR) + 1;
        if cchar > cchMaxSizeChars {
            return HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER);
        }
        lstrcpynW(pszSizeBuff, (*g_ActiveThemeFile).pszSelectedSize as LPCWSTR, cchar);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeAppProperties() -> DWORD {
    return dwThemeAppProperties;
}

#[no_mangle]
pub unsafe extern "system" fn SetThemeAppProperties(dwFlags: DWORD) {
    dwThemeAppProperties = dwFlags;
}

#[no_mangle]
pub unsafe extern "system" fn CloseThemeData(hTheme: HTHEME) -> HRESULT {
    let pHandle: PUXTHEME_HANDLE = hTheme as PUXTHEME_HANDLE;
    let mut hr: HRESULT;

    if RtlIsValidHandle(
        core::ptr::addr_of_mut!(g_UxThemeHandleTable),
        hTheme as PRTL_HANDLE_TABLE_ENTRY,
    ) == 0
    {
        return E_HANDLE;
    }

    hr = MSSTYLES_CloseThemeClass((*pHandle).pClass);
    if hr >= 0 {
        RtlFreeHandle(
            core::ptr::addr_of_mut!(g_UxThemeHandleTable),
            pHandle as PRTL_HANDLE_TABLE_ENTRY,
        );
        g_cHandles -= 1;
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn HitTestThemeBackground(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    dwOptions: DWORD,
    pRect: *const RECT,
    hrgn: HRGN,
    ptTest: POINT,
    pwHitTestCode: *mut WORD,
) -> HRESULT {
    FIXME!(b"%d %d 0x%08x: stub\n\0".as_ptr() as PCHAR, iPartId, iStateId, dwOptions);
    if ValidateHandle(hTheme).is_null() {
        return E_HANDLE;
    }
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn IsThemePartDefined(hTheme: HTHEME, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int) -> BOOL {
    let mut pClass: PTHEME_CLASS = core::ptr::null_mut();

    pClass = ValidateHandle(hTheme);
    if pClass.is_null() {
        SetLastError(E_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }
    let r = MSSTYLES_FindPartState(pClass, iPartId, iStateId, core::ptr::null_mut());
    if !r.is_null() {
        return (TRUE) as BOOL;
    }
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeDocumentationProperty(
    pszThemeName: LPCWSTR,
    pszPropertyName: LPCWSTR,
    pszValueBuff: LPWSTR,
    cchMaxValChars: ::core::ffi::c_int,
) -> HRESULT {
    let wDocToRes: [WORD; 16] = [
        TMT_DISPLAYNAME as WORD,
        5000 as WORD,
        TMT_TOOLTIP as WORD,
        5001 as WORD,
        TMT_COMPANY as WORD,
        5002 as WORD,
        TMT_AUTHOR as WORD,
        5003 as WORD,
        TMT_COPYRIGHT as WORD,
        5004 as WORD,
        TMT_URL as WORD,
        5005 as WORD,
        TMT_VERSION as WORD,
        5006 as WORD,
        TMT_DESCRIPTION as WORD,
        5007 as WORD,
    ];

    let mut pt: PTHEME_FILE = ::core::ptr::null_mut::<_THEME_FILE>();
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut iDocId: ::core::ffi::c_int = 0;

    if g_bThemeHooksActive == 0 {
        return E_FAIL;
    }

    hr = MSSTYLES_OpenThemeFile(
        pszThemeName,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        core::ptr::addr_of_mut!(pt),
    );
    if hr < 0 {
        return hr;
    }

    /* Try to load from string resources */
    hr = E_PROP_ID_UNSUPPORTED;
    if MSSTYLES_LookupProperty(
        pszPropertyName,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        core::ptr::addr_of_mut!(iDocId),
    ) != 0
    {
        i = 0 as ::core::ffi::c_uint;
        while (i as usize)
            < core::mem::size_of_val(&wDocToRes)
                / core::mem::size_of_val(&wDocToRes[0 as usize])
        {
            if wDocToRes[i as usize] as ::core::ffi::c_int == iDocId {
                if LoadStringW(
                    (*pt).hTheme as HINSTANCE,
                    wDocToRes[(i as usize) + (1 as usize)] as UINT,
                    pszValueBuff,
                    cchMaxValChars,
                ) != 0
                {
                    hr = S_OK;
                    break;
                }
            }
            i = i.wrapping_add(2 as ::core::ffi::c_uint);
        }
    }

    /* If loading from string resource failed, try getting it from the theme.ini */
    if hr < 0 {
        let uf: PUXINI_FILE = MSSTYLES_GetThemeIni(pt);
        if UXINI_FindSection(uf, szIniDocumentation.as_ptr()) != 0 {
            let mut lpValue: LPCWSTR = ::core::ptr::null::<WCHAR>();
            let mut dwLen: DWORD = 0;
            if UXINI_FindValue(
                uf,
                pszPropertyName,
                core::ptr::addr_of_mut!(lpValue),
                core::ptr::addr_of_mut!(dwLen),
            ) != 0
            {
                lstrcpynW(
                    pszValueBuff,
                    lpValue,
                    min(
                        dwLen.wrapping_add(1 as DWORD),
                        cchMaxValChars as DWORD,
                    ) as ::core::ffi::c_int,
                );
                hr = S_OK;
            }
        }
        UXINI_CloseINI(uf);
    }

    MSSTYLES_CloseThemeFile(pt);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn QueryThemeServices() -> DWORD {
    FIXME!(b"stub\n\0".as_ptr() as PCHAR);
    3
}

#[no_mangle]
pub unsafe extern "system" fn OpenThemeFile(
    pszThemeFileName: LPCWSTR,
    pszColorName: LPCWSTR,
    pszSizeName: LPCWSTR,
    hThemeFile: *mut HTHEMEFILE,
    unknown: DWORD,
) -> HRESULT {
    if g_bThemeHooksActive == 0 {
        return E_FAIL;
    }

    return MSSTYLES_OpenThemeFile(pszThemeFileName, pszColorName, pszSizeName, hThemeFile as *mut PTHEME_FILE);
}

#[no_mangle]
pub unsafe extern "system" fn CloseThemeFile(hThemeFile: HTHEMEFILE) -> HRESULT {
    MSSTYLES_CloseThemeFile(hThemeFile as PTHEME_FILE);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ApplyTheme(hThemeFile: HTHEMEFILE, Flags: UINT, hWnd: HWND) -> HRESULT {
    let mut hr: HRESULT;
    hr = UXTHEME_ApplyTheme(hThemeFile as PTHEME_FILE);
    UXTHEME_broadcast_theme_changed(core::ptr::null_mut(), (g_ActiveThemeFile != core::ptr::null_mut()) as LPARAM);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SetSystemVisualStyle(pszStyleFile: PCWSTR, mut pszColor: PCWSTR, mut pszSize: PCWSTR, Flags: UINT) -> HRESULT {
    let mut pThemeFile: PTHEME_FILE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !pszStyleFile.is_null() {
        if ((g_bThemeHooksActive) == 0) {
            return E_FAIL;
        }

        if !pszColor.is_null() && *pszColor == 0 {
            pszColor = core::ptr::null();
        }
        if !pszSize.is_null() && *pszSize == 0 {
            pszSize = core::ptr::null();
        }

        hr = MSSTYLES_OpenThemeFile(pszStyleFile as LPCWSTR, pszColor as LPCWSTR, pszSize as LPCWSTR, core::ptr::addr_of_mut!(pThemeFile));
        if hr < 0 {
            return hr;
        }
    }
    hr = ApplyTheme(pThemeFile as HTHEMEFILE, Flags, core::ptr::null_mut());

    if !pThemeFile.is_null() {
        MSSTYLES_CloseThemeFile(pThemeFile);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeDefaults(pszThemeFileName: LPCWSTR, pszColorName: LPWSTR, dwColorNameLen: DWORD, pszSizeName: LPWSTR, dwSizeNameLen: DWORD) -> HRESULT {
    let mut pt: PTHEME_FILE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if g_bThemeHooksActive == 0 {
        return E_FAIL;
    }

    hr = MSSTYLES_OpenThemeFile(pszThemeFileName, core::ptr::null_mut(), core::ptr::null_mut(), &mut pt);
    if hr < 0 {
        return hr;
    }

    if !pszColorName.is_null() {
        lstrcpynW(pszColorName, (*pt).pszSelectedColor as LPCWSTR, dwColorNameLen as core::ffi::c_int);
    }
    if !pszSizeName.is_null() {
        lstrcpynW(pszSizeName, (*pt).pszSelectedSize as LPCWSTR, dwSizeNameLen as core::ffi::c_int);
    }

    MSSTYLES_CloseThemeFile(pt);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn EnumThemes(
    pszThemePath: LPCWSTR,
    callback: ENUMTHEMEPROC,
    lpData: LPVOID,
) -> HRESULT {
    let mut szDir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    static szStar: [u16; 4] = [0x002Au16, 0x002E, 0x002A, 0x0000];
    static szFormat: [u16; 17] = [
    0x0025u16, 0x0073, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x002E, 0x006D, 0x0073,
    0x0073, 0x0074, 0x0079, 0x006C, 0x0065, 0x0073, 0x0000,
];
    static szDisplayName: [u16; 12] = [
    0x0064u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x006E, 0x0061, 0x006D,
    0x0065, 0x0000,
];
    static szTooltip: [u16; 8] = [0x0074u16, 0x006F, 0x006F, 0x006C, 0x0074, 0x0069, 0x0070, 0x0000];
    let mut szName: [WCHAR; 60] = [0; 60];
    let mut szTip: [WCHAR; 60] = [0; 60];
    let mut hFind: HANDLE = core::ptr::null_mut();
    let mut wfd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut pathLen: size_t;

    if pszThemePath.is_null() || callback.is_none() {
        return E_POINTER;
    }

    lstrcpyW(szDir.as_mut_ptr(), pszThemePath);
    pathLen = lstrlenW(szDir.as_ptr()) as size_t;
    if pathLen > 0
        && pathLen < (MAX_PATH - 1) as _
        && szDir[pathLen - 1] != '\\' as WCHAR
    {
        szDir[pathLen] = '\\' as WCHAR;
        szDir[pathLen + 1] = 0;
    }

    lstrcpyW(szPath.as_mut_ptr(), szDir.as_ptr());
    lstrcatW(szPath.as_mut_ptr(), szStar.as_ptr());

    hFind = FindFirstFileW(szPath.as_ptr(), &mut wfd);
    if hFind != INVALID_HANDLE_VALUE {
        'do_loop: loop {
            'next: {
                if (wfd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0
                    && !(wfd.cFileName[0] == '.' as WCHAR
                        && ((wfd.cFileName[1] == '.' as WCHAR
                            && wfd.cFileName[2] == 0)
                            || wfd.cFileName[1] == 0))
                {
                    wsprintfW(
                        szPath.as_mut_ptr(),
                        szFormat.as_ptr(),
                        szDir.as_mut_ptr(),
                        wfd.cFileName.as_mut_ptr(),
                        wfd.cFileName.as_mut_ptr(),
                    );

                    hr = GetThemeDocumentationProperty(
                        szPath.as_ptr(),
                        szDisplayName.as_ptr(),
                        szName.as_mut_ptr(),
                        (core::mem::size_of_val(&szName)
                            / core::mem::size_of_val(&szName[0]))
                            as core::ffi::c_int,
                    );
                    if hr < 0 {
                        ERR!(
                            b"Failed to get theme name from %S\n\0".as_ptr() as PCHAR,
                            szPath.as_mut_ptr(),
                        );
                        break 'next;
                    }

                    hr = GetThemeDocumentationProperty(
                        szPath.as_ptr(),
                        szTooltip.as_ptr(),
                        szTip.as_mut_ptr(),
                        (core::mem::size_of_val(&szTip)
                            / core::mem::size_of_val(&szTip[0]))
                            as core::ffi::c_int,
                    );
                    if hr < 0 {
                        szTip[0] = 0;
                    }

                    if (callback.unwrap_unchecked())(
                        core::ptr::null_mut(),
                        szPath.as_ptr(),
                        szName.as_ptr(),
                        szTip.as_ptr(),
                        core::ptr::null_mut(),
                        lpData,
                    ) == 0
                    {
                        break 'do_loop;
                    }
                }
            }
            if !(FindNextFileW(hFind, &mut wfd) != 0) {
                break 'do_loop;
            }
        }
        FindClose(hFind);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn EnumThemeColors(
    pszThemeFileName: LPWSTR,
    pszSizeName: LPWSTR,
    mut dwColorNum: DWORD,
    pszColorNames: PTHEMENAMES,
) -> HRESULT {
    let mut pt: PTHEME_FILE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut tmp: LPWSTR;
    let resourceId: UINT = (dwColorNum as UINT).wrapping_add(1000 as UINT);

    if g_bThemeHooksActive == 0 {
        return E_FAIL as HRESULT;
    }

    hr = MSSTYLES_OpenThemeFile(
        pszThemeFileName as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        pszSizeName as LPCWSTR,
        &raw mut pt,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    tmp = (*pt).pszAvailColors;
    while dwColorNum != 0 && *tmp != 0 {
        dwColorNum = dwColorNum.wrapping_sub(1);
        tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1) as isize);
    }
    if dwColorNum == 0 && *tmp != 0 {
        lstrcpyW((*pszColorNames).szName.as_mut_ptr(), tmp as LPCWSTR);
        LoadStringW(
            (*pt).hTheme as HINSTANCE,
            resourceId,
            (*pszColorNames).szDisplayName.as_mut_ptr(),
            (core::mem::size_of_val(&(*pszColorNames).szDisplayName) / core::mem::size_of::<WCHAR>()) as i32,
        );
        LoadStringW(
            (*pt).hTheme as HINSTANCE,
            resourceId.wrapping_add(1000 as UINT),
            (*pszColorNames).szTooltip.as_mut_ptr(),
            (core::mem::size_of_val(&(*pszColorNames).szTooltip) / core::mem::size_of::<WCHAR>()) as i32,
        );
    } else {
        hr = E_PROP_ID_UNSUPPORTED as HRESULT;
    }

    MSSTYLES_CloseThemeFile(pt);
    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn EnumThemeSizes(
    pszThemeFileName: LPWSTR,
    pszColorName: LPWSTR,
    mut dwSizeNum: DWORD,
    pszSizeNames: PTHEMENAMES,
) -> HRESULT {
    let mut pt: PTHEME_FILE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut tmp: LPWSTR;
    let mut resourceId: UINT = dwSizeNum.wrapping_add(3000 as UINT);

    if g_bThemeHooksActive == 0 {
        return E_FAIL as HRESULT;
    }

    hr = MSSTYLES_OpenThemeFile(
        pszThemeFileName as LPCWSTR,
        pszColorName as LPCWSTR,
        core::ptr::null(),
        &mut pt,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    tmp = (*pt).pszAvailSizes;
    while dwSizeNum != 0 && *tmp != 0 {
        dwSizeNum -= 1;
        tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1 as core::ffi::c_int) as isize);
    }
    if dwSizeNum == 0 && *tmp != 0 {
        lstrcpyW(
            core::ptr::addr_of_mut!((*pszSizeNames).szName) as LPWSTR,
            tmp as LPCWSTR,
        );
        LoadStringW(
            (*pt).hTheme as HINSTANCE,
            resourceId,
            core::ptr::addr_of_mut!((*pszSizeNames).szDisplayName) as LPWSTR,
            (core::mem::size_of_val(&(*pszSizeNames).szDisplayName) / core::mem::size_of::<WCHAR>())
                as core::ffi::c_int,
        );
        LoadStringW(
            (*pt).hTheme as HINSTANCE,
            resourceId.wrapping_add(1000 as UINT),
            core::ptr::addr_of_mut!((*pszSizeNames).szTooltip) as LPWSTR,
            (core::mem::size_of_val(&(*pszSizeNames).szTooltip) / core::mem::size_of::<WCHAR>())
                as core::ffi::c_int,
        );
    } else {
        hr = E_PROP_ID_UNSUPPORTED as HRESULT;
    }

    MSSTYLES_CloseThemeFile(pt);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ParseThemeIniFile(
    pszIniFileName: LPCWSTR,
    pszUnknown: LPWSTR,
    callback: PARSETHEMEINIFILEPROC,
    lpData: LPVOID,
) -> HRESULT {
    FIXME!(b"%s %s: stub\n\0".as_ptr() as PCHAR, debugstr_w(pszIniFileName), debugstr_w(pszUnknown as LPCWSTR));
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CheckThemeSignature(pszThemeFileName: LPCWSTR) -> HRESULT {
    let mut pt: PTHEME_FILE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ((g_bThemeHooksActive) == 0) {
        return E_FAIL;
    }

    hr = MSSTYLES_OpenThemeFile(pszThemeFileName, core::ptr::null_mut(), core::ptr::null_mut(), &mut pt);
    if hr < 0 {
        return hr;
    }
    MSSTYLES_CloseThemeFile(pt);
    S_OK
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 Theme system
//  *
//  * Copyright (C) 2003 Kevin Koltzau
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "uxthemep.h"
//
// #include <stdio.h>
// #include <winreg.h>
// #include <uxundoc.h>
//
// DWORD gdwErrorInfoTlsIndex = TLS_OUT_OF_INDEXES;
//
// /***********************************************************************
//  * Defines and global variables
//  */
//
// static const WCHAR szThemeManager[] = {
//     'S','o','f','t','w','a','r','e','\\',
//     'M','i','c','r','o','s','o','f','t','\\',
//     'W','i','n','d','o','w','s','\\',
//     'C','u','r','r','e','n','t','V','e','r','s','i','o','n','\\',
//     'T','h','e','m','e','M','a','n','a','g','e','r','\0'
// };
// static const WCHAR szThemeActive[] = {'T','h','e','m','e','A','c','t','i','v','e','\0'};
// static const WCHAR szSizeName[] = {'S','i','z','e','N','a','m','e','\0'};
// static const WCHAR szColorName[] = {'C','o','l','o','r','N','a','m','e','\0'};
// static const WCHAR szDllName[] = {'D','l','l','N','a','m','e','\0'};
//
// static const WCHAR szIniDocumentation[] = {'d','o','c','u','m','e','n','t','a','t','i','o','n','\0'};
//
// HINSTANCE hDllInst;
// ATOM atDialogThemeEnabled;
//
// static DWORD dwThemeAppProperties = STAP_ALLOW_NONCLIENT | STAP_ALLOW_CONTROLS;
// ATOM atWindowTheme;
// static ATOM atSubAppName;
// static ATOM atSubIdList;
// ATOM atWndContext;
//
// PTHEME_FILE g_ActiveThemeFile;
//
// RTL_HANDLE_TABLE g_UxThemeHandleTable;
// int g_cHandles;
//
// /***********************************************************************/
//
// static BOOL __stdcall UXTHEME_send_theme_changed (HWND hWnd, LPARAM enable)
// {
//     SendMessageW(hWnd, WM_THEMECHANGED, enable, 0);
//     return TRUE;
// }
//
// /* Broadcast WM_THEMECHANGED to *all* windows, including children */
// BOOL __stdcall UXTHEME_broadcast_theme_changed (HWND hWnd, LPARAM enable)
// {
//     if (hWnd == NULL)
//     {
//         EnumWindows (UXTHEME_broadcast_theme_changed, enable);
//     }
//     else
//     {
//         UXTHEME_send_theme_changed(hWnd, enable);
//         EnumChildWindows (hWnd, UXTHEME_send_theme_changed, enable);
//     }
//     return TRUE;
// }
//
// /* At the end of the day this is a subset of what SHRegGetPath() does - copied
//  * here to avoid linking against shlwapi. */
// static DWORD query_reg_path (HKEY hKey, LPCWSTR lpszValue,
//                              LPVOID pvData)
// {
//   DWORD dwRet, dwType, dwUnExpDataLen = MAX_PATH * sizeof(WCHAR), dwExpDataLen;
//
//   TRACE("(hkey=%p,%s,%p)\n", hKey, debugstr_w(lpszValue),
//         pvData);
//
//   dwRet = RegQueryValueExW(hKey, lpszValue, 0, &dwType, pvData, &dwUnExpDataLen);
//   if (dwRet!=ERROR_SUCCESS && dwRet!=ERROR_MORE_DATA)
//       return dwRet;
//
//   if (dwType == REG_EXPAND_SZ)
//   {
//     DWORD nBytesToAlloc;
//
//     /* Expand type REG_EXPAND_SZ into REG_SZ */
//     LPWSTR szData;
//
//     /* If the caller didn't supply a buffer or the buffer is too small we have
//      * to allocate our own
//      */
//     if (dwRet == ERROR_MORE_DATA)
//     {
//       WCHAR cNull = '\0';
//       nBytesToAlloc = dwUnExpDataLen;
//
//       szData = LocalAlloc(LMEM_ZEROINIT, nBytesToAlloc);
//       RegQueryValueExW (hKey, lpszValue, 0, NULL, (LPBYTE)szData, &nBytesToAlloc);
//       dwExpDataLen = ExpandEnvironmentStringsW(szData, &cNull, 1);
//       dwUnExpDataLen = max(nBytesToAlloc, dwExpDataLen);
//       LocalFree(szData);
//     }
//     else
//     {
//       nBytesToAlloc = (lstrlenW(pvData) + 1) * sizeof(WCHAR);
//       szData = LocalAlloc(LMEM_ZEROINIT, nBytesToAlloc );
//       lstrcpyW(szData, pvData);
//       dwExpDataLen = ExpandEnvironmentStringsW(szData, pvData, MAX_PATH );
//       if (dwExpDataLen > MAX_PATH) dwRet = ERROR_MORE_DATA;
//       dwUnExpDataLen = max(nBytesToAlloc, dwExpDataLen);
//       LocalFree(szData);
//     }
//   }
//
//   return dwRet;
// }
//
// static HRESULT UXTHEME_SetActiveTheme(PTHEME_FILE tf)
// {
//     if(g_ActiveThemeFile)
//         MSSTYLES_CloseThemeFile(g_ActiveThemeFile);
//     g_ActiveThemeFile = tf;
//     if (g_ActiveThemeFile)
//     {
//         MSSTYLES_ReferenceTheme(g_ActiveThemeFile);
//         MSSTYLES_ParseThemeIni(g_ActiveThemeFile);
//     }
//     return S_OK;
// }
//
// static BOOL bIsThemeActive(LPCWSTR pszTheme, LPCWSTR pszColor, LPCWSTR pszSize)
// {
//     if (g_ActiveThemeFile == NULL)
//         return FALSE;
//
//     if (wcscmp(pszTheme, g_ActiveThemeFile->szThemeFile) != 0)
//         return FALSE;
//
//     if (!pszColor[0])
//     {
//         if (g_ActiveThemeFile->pszAvailColors != g_ActiveThemeFile->pszSelectedColor)
//             return FALSE;
//     }
//     else
//     {
//         if (wcscmp(pszColor, g_ActiveThemeFile->pszSelectedColor) != 0)
//             return FALSE;
//     }
//
//     if (!pszSize[0])
//     {
//         if (g_ActiveThemeFile->pszAvailSizes != g_ActiveThemeFile->pszSelectedSize)
//             return FALSE;
//     }
//     else
//     {
//         if (wcscmp(pszSize, g_ActiveThemeFile->pszSelectedSize) != 0)
//             return FALSE;
//     }
//
//     return TRUE;
// }
//
// /***********************************************************************
//  *      UXTHEME_LoadTheme
//  *
//  * Set the current active theme from the registry
//  */
// void UXTHEME_LoadTheme(BOOL bLoad)
// {
//     HKEY hKey;
//     DWORD buffsize;
//     HRESULT hr;
//     WCHAR tmp[10];
//     PTHEME_FILE pt;
//     WCHAR szCurrentTheme[MAX_PATH];
//     WCHAR szCurrentColor[64];
//     WCHAR szCurrentSize[64];
//     BOOL bThemeActive = FALSE;
//
//     if ((bLoad != FALSE) && g_bThemeHooksActive)
//     {
//         /* Get current theme configuration */
//         if(!RegOpenKeyW(HKEY_CURRENT_USER, szThemeManager, &hKey)) {
//             TRACE("Loading theme config\n");
//             buffsize = sizeof(tmp);
//             if(!RegQueryValueExW(hKey, szThemeActive, NULL, NULL, (LPBYTE)tmp, &buffsize)) {
//                 bThemeActive = (tmp[0] != '0');
//             }
//             else {
//                 bThemeActive = FALSE;
//                 TRACE("Failed to get ThemeActive: %d\n", GetLastError());
//             }
//             buffsize = sizeof(szCurrentColor);
//             if(RegQueryValueExW(hKey, szColorName, NULL, NULL, (LPBYTE)szCurrentColor, &buffsize))
//                 szCurrentColor[0] = '\0';
//             buffsize = sizeof(szCurrentSize);
//             if(RegQueryValueExW(hKey, szSizeName, NULL, NULL, (LPBYTE)szCurrentSize, &buffsize))
//                 szCurrentSize[0] = '\0';
//             if (query_reg_path (hKey, szDllName, szCurrentTheme))
//                 szCurrentTheme[0] = '\0';
//             RegCloseKey(hKey);
//         }
//         else
//             TRACE("Failed to open theme registry key\n");
//     }
//     else
//     {
//         bThemeActive = FALSE;
//     }
//
//     if(bThemeActive)
//     {
//         if( bIsThemeActive(szCurrentTheme, szCurrentColor, szCurrentSize) )
//         {
//             TRACE("Tried to load active theme again\n");
//             return;
//         }
//
//         /* Make sure the theme requested is actually valid */
//         hr = MSSTYLES_OpenThemeFile(szCurrentTheme,
//                                     szCurrentColor[0]?szCurrentColor:NULL,
//                                     szCurrentSize[0]?szCurrentSize:NULL,
//                                     &pt);
//         if(FAILED(hr)) {
//             bThemeActive = FALSE;
//         }
//         else {
//             TRACE("Theme active: %s %s %s\n", debugstr_w(szCurrentTheme),
//                 debugstr_w(szCurrentColor), debugstr_w(szCurrentSize));
//
//             UXTHEME_SetActiveTheme(pt);
//             MSSTYLES_CloseThemeFile(pt);
//         }
//     }
//     if(!bThemeActive) {
//         UXTHEME_SetActiveTheme(NULL);
//         TRACE("Theming not active\n");
//     }
// }
//
// /***********************************************************************/
//
// static const char * const SysColorsNames[] =
// {
//     "Scrollbar",                /* COLOR_SCROLLBAR */
//     "Background",               /* COLOR_BACKGROUND */
//     "ActiveTitle",              /* COLOR_ACTIVECAPTION */
//     "InactiveTitle",            /* COLOR_INACTIVECAPTION */
//     "Menu",                     /* COLOR_MENU */
//     "Window",                   /* COLOR_WINDOW */
//     "WindowFrame",              /* COLOR_WINDOWFRAME */
//     "MenuText",                 /* COLOR_MENUTEXT */
//     "WindowText",               /* COLOR_WINDOWTEXT */
//     "TitleText",                /* COLOR_CAPTIONTEXT */
//     "ActiveBorder",             /* COLOR_ACTIVEBORDER */
//     "InactiveBorder",           /* COLOR_INACTIVEBORDER */
//     "AppWorkSpace",             /* COLOR_APPWORKSPACE */
//     "Hilight",                  /* COLOR_HIGHLIGHT */
//     "HilightText",              /* COLOR_HIGHLIGHTTEXT */
//     "ButtonFace",               /* COLOR_BTNFACE */
//     "ButtonShadow",             /* COLOR_BTNSHADOW */
//     "GrayText",                 /* COLOR_GRAYTEXT */
//     "ButtonText",               /* COLOR_BTNTEXT */
//     "InactiveTitleText",        /* COLOR_INACTIVECAPTIONTEXT */
//     "ButtonHilight",            /* COLOR_BTNHIGHLIGHT */
//     "ButtonDkShadow",           /* COLOR_3DDKSHADOW */
//     "ButtonLight",              /* COLOR_3DLIGHT */
//     "InfoText",                 /* COLOR_INFOTEXT */
//     "InfoWindow",               /* COLOR_INFOBK */
//     "ButtonAlternateFace",      /* COLOR_ALTERNATEBTNFACE */
//     "HotTrackingColor",         /* COLOR_HOTLIGHT */
//     "GradientActiveTitle",      /* COLOR_GRADIENTACTIVECAPTION */
//     "GradientInactiveTitle",    /* COLOR_GRADIENTINACTIVECAPTION */
//     "MenuHilight",              /* COLOR_MENUHILIGHT */
//     "MenuBar",                  /* COLOR_MENUBAR */
// };
// static const WCHAR strColorKey[] =
//     { 'C','o','n','t','r','o','l',' ','P','a','n','e','l','\\',
//       'C','o','l','o','r','s',0 };
// static const WCHAR keyFlatMenus[] = { 'F','l','a','t','M','e','n','u', 0};
// static const WCHAR keyGradientCaption[] = { 'G','r','a','d','i','e','n','t',
//                                             'C','a','p','t','i','o','n', 0 };
// static const WCHAR keyNonClientMetrics[] = { 'N','o','n','C','l','i','e','n','t',
//                                              'M','e','t','r','i','c','s',0 };
// static const WCHAR keyIconTitleFont[] = { 'I','c','o','n','T','i','t','l','e',
// 					  'F','o','n','t',0 };
//
// static const struct BackupSysParam
// {
//     int spiGet, spiSet;
//     const WCHAR* keyName;
// } backupSysParams[] =
// {
//     {SPI_GETFLATMENU, SPI_SETFLATMENU, keyFlatMenus},
//     {SPI_GETGRADIENTCAPTIONS, SPI_SETGRADIENTCAPTIONS, keyGradientCaption},
//     {-1, -1, 0}
// };
//
// #define NUM_SYS_COLORS     (COLOR_MENUBAR+1)
//
// static void save_sys_colors (HKEY baseKey)
// {
//     char colorStr[13];
//     HKEY hKey;
//     int i;
//
//     if (RegCreateKeyExW( baseKey, strColorKey,
//                          0, 0, 0, KEY_ALL_ACCESS,
//                          0, &hKey, 0 ) == ERROR_SUCCESS)
//     {
//         for (i = 0; i < NUM_SYS_COLORS; i++)
//         {
//             COLORREF col = GetSysColor (i);
//
//             sprintf (colorStr, "%d %d %d",
//                 GetRValue (col), GetGValue (col), GetBValue (col));
//
//             RegSetValueExA (hKey, SysColorsNames[i], 0, REG_SZ,
//                 (BYTE*)colorStr, strlen (colorStr)+1);
//         }
//         RegCloseKey (hKey);
//     }
// }
//
// /* Before activating a theme, query current system colors, certain settings
//  * and backup them in the registry, so they can be restored when the theme
//  * is deactivated */
// static void UXTHEME_BackupSystemMetrics(void)
// {
//     HKEY hKey;
//     const struct BackupSysParam* bsp = backupSysParams;
//
//     if (RegCreateKeyExW( HKEY_CURRENT_USER, szThemeManager,
//                          0, 0, 0, KEY_ALL_ACCESS,
//                          0, &hKey, 0) == ERROR_SUCCESS)
//     {
//         NONCLIENTMETRICSW ncm;
//         LOGFONTW iconTitleFont;
//
//         /* back up colors */
//         save_sys_colors (hKey);
//
//         /* back up "other" settings */
//         while (bsp->spiGet >= 0)
//         {
//             DWORD value;
//
//             SystemParametersInfoW (bsp->spiGet, 0, &value, 0);
//             RegSetValueExW (hKey, bsp->keyName, 0, REG_DWORD,
//                 (LPBYTE)&value, sizeof (value));
//
//             bsp++;
//         }
//
// 	/* back up non-client metrics */
//         memset (&ncm, 0, sizeof (ncm));
//         ncm.cbSize = sizeof (ncm);
//         SystemParametersInfoW (SPI_GETNONCLIENTMETRICS, sizeof (ncm), &ncm, 0);
//         RegSetValueExW (hKey, keyNonClientMetrics, 0, REG_BINARY, (LPBYTE)&ncm,
//             sizeof (ncm));
// 	memset (&iconTitleFont, 0, sizeof (iconTitleFont));
// 	SystemParametersInfoW (SPI_GETICONTITLELOGFONT, sizeof (iconTitleFont),
// 	    &iconTitleFont, 0);
// 	RegSetValueExW (hKey, keyIconTitleFont, 0, REG_BINARY,
// 	    (LPBYTE)&iconTitleFont, sizeof (iconTitleFont));
//
//         RegCloseKey (hKey);
//     }
// }
//
// /* Read back old settings after a theme was deactivated */
// static void UXTHEME_RestoreSystemMetrics(void)
// {
//     HKEY hKey;
//     const struct BackupSysParam* bsp = backupSysParams;
//
//     if (RegOpenKeyExW (HKEY_CURRENT_USER, szThemeManager,
//                        0, KEY_QUERY_VALUE, &hKey) == ERROR_SUCCESS)
//     {
//         HKEY colorKey;
//
//         /* read backed-up colors */
//         if (RegOpenKeyExW (hKey, strColorKey,
//                            0, KEY_QUERY_VALUE, &colorKey) == ERROR_SUCCESS)
//         {
//             int i;
//             COLORREF sysCols[NUM_SYS_COLORS];
//             int sysColsIndices[NUM_SYS_COLORS];
//             int sysColCount = 0;
//
//             for (i = 0; i < NUM_SYS_COLORS; i++)
//             {
//                 DWORD type;
//                 char colorStr[13];
//                 DWORD count = sizeof(colorStr);
//
//                 if (RegQueryValueExA (colorKey, SysColorsNames[i], 0,
//                     &type, (LPBYTE) colorStr, &count) == ERROR_SUCCESS)
//                 {
//                     int r, g, b;
//                     if (sscanf (colorStr, "%d %d %d", &r, &g, &b) == 3)
//                     {
//                         sysColsIndices[sysColCount] = i;
//                         sysCols[sysColCount] = RGB(r, g, b);
//                         sysColCount++;
//                     }
//                 }
//             }
//             RegCloseKey (colorKey);
//
//             SetSysColors (sysColCount, sysColsIndices, sysCols);
//         }
//
//         /* read backed-up other settings */
//         while (bsp->spiGet >= 0)
//         {
//             DWORD value;
//             DWORD count = sizeof(value);
//             DWORD type;
//
//             if (RegQueryValueExW (hKey, bsp->keyName, 0,
//                 &type, (LPBYTE)&value, &count) == ERROR_SUCCESS)
//             {
//                 SystemParametersInfoW (bsp->spiSet, 0, UlongToPtr(value), SPIF_UPDATEINIFILE);
//             }
//
//             bsp++;
//         }
//
//         /* read backed-up non-client metrics */
//         {
//             NONCLIENTMETRICSW ncm;
//             LOGFONTW iconTitleFont;
//             DWORD count = sizeof(ncm);
//             DWORD type;
//
// 	    if (RegQueryValueExW (hKey, keyNonClientMetrics, 0,
// 		&type, (LPBYTE)&ncm, &count) == ERROR_SUCCESS)
// 	    {
// 		SystemParametersInfoW (SPI_SETNONCLIENTMETRICS,
//                     count, &ncm, SPIF_UPDATEINIFILE);
// 	    }
//
//             count = sizeof(iconTitleFont);
//
// 	    if (RegQueryValueExW (hKey, keyIconTitleFont, 0,
// 		&type, (LPBYTE)&iconTitleFont, &count) == ERROR_SUCCESS)
// 	    {
// 		SystemParametersInfoW (SPI_SETICONTITLELOGFONT,
//                     count, &iconTitleFont, SPIF_UPDATEINIFILE);
// 	    }
// 	}
//
//         RegCloseKey (hKey);
//     }
// }
//
// /* Make system settings persistent, so they're in effect even w/o uxtheme
//  * loaded.
//  * For efficiency reasons, only the last SystemParametersInfoW sets
//  * SPIF_SENDCHANGE */
// static void UXTHEME_SaveSystemMetrics(void)
// {
//     const struct BackupSysParam* bsp = backupSysParams;
//     NONCLIENTMETRICSW ncm;
//     LOGFONTW iconTitleFont;
//
//     save_sys_colors (HKEY_CURRENT_USER);
//
//     while (bsp->spiGet >= 0)
//     {
//         DWORD value;
//
//         SystemParametersInfoW (bsp->spiGet, 0, &value, 0);
//         SystemParametersInfoW (bsp->spiSet, 0, UlongToPtr(value), SPIF_UPDATEINIFILE);
//         bsp++;
//     }
//
//     memset (&ncm, 0, sizeof (ncm));
//     ncm.cbSize = sizeof (ncm);
//     SystemParametersInfoW (SPI_GETNONCLIENTMETRICS, sizeof (ncm), &ncm, 0);
//     SystemParametersInfoW (SPI_SETNONCLIENTMETRICS, sizeof (ncm), &ncm,
//         SPIF_UPDATEINIFILE);
//
//     memset (&iconTitleFont, 0, sizeof (iconTitleFont));
//     SystemParametersInfoW (SPI_GETICONTITLELOGFONT, sizeof (iconTitleFont),
//         &iconTitleFont, 0);
//     SystemParametersInfoW (SPI_SETICONTITLELOGFONT, sizeof (iconTitleFont),
//         &iconTitleFont, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
// }
//
// /***********************************************************************
//  *      UXTHEME_ApplyTheme
//  *
//  * Change the current active theme
//  */
// static HRESULT UXTHEME_ApplyTheme(PTHEME_FILE tf)
// {
//     HKEY hKey;
//     WCHAR tmp[2];
//     HRESULT hr;
//
//     TRACE("UXTHEME_ApplyTheme\n");
//
//     if (tf && !g_ActiveThemeFile)
//     {
//         UXTHEME_BackupSystemMetrics();
//     }
//
//     hr = UXTHEME_SetActiveTheme(tf);
//     if (FAILED(hr))
//         return hr;
//
//     if (!tf)
//     {
//         UXTHEME_RestoreSystemMetrics();
//     }
//
//     TRACE("Writing theme config to registry\n");
//     if(!RegCreateKeyW(HKEY_CURRENT_USER, szThemeManager, &hKey)) {
//         tmp[0] = g_ActiveThemeFile ? '1' : '0';
//         tmp[1] = '\0';
//         RegSetValueExW(hKey, szThemeActive, 0, REG_SZ, (const BYTE*)tmp, sizeof(WCHAR)*2);
//         if (g_ActiveThemeFile) {
//             RegSetValueExW(hKey, szColorName, 0, REG_SZ, (const BYTE*)tf->pszSelectedColor,
// 		(lstrlenW(tf->pszSelectedColor)+1)*sizeof(WCHAR));
//             RegSetValueExW(hKey, szSizeName, 0, REG_SZ, (const BYTE*)tf->pszSelectedSize,
// 		(lstrlenW(tf->pszSelectedSize)+1)*sizeof(WCHAR));
//             RegSetValueExW(hKey, szDllName, 0, REG_SZ, (const BYTE*)tf->szThemeFile,
// 		(lstrlenW(tf->szThemeFile)+1)*sizeof(WCHAR));
//         {
//             WCHAR buf[sizeof("4294967295")];
//             UINT cch = wsprintfW(buf, L"%u", GetUserDefaultUILanguage());
//             RegSetValueExW(hKey, L"LastUserLangID", 0, REG_SZ, (const BYTE*)buf, ++cch * sizeof(WCHAR));
//         }
//         }
//         else {
//             RegDeleteValueW(hKey, szColorName);
//             RegDeleteValueW(hKey, szSizeName);
//             RegDeleteValueW(hKey, szDllName);
//             RegDeleteValueW(hKey, L"LastUserLangID");
//         }
//         RegCloseKey(hKey);
//     }
//     else
//         TRACE("Failed to open theme registry key\n");
//
//     UXTHEME_SaveSystemMetrics ();
//
//     return hr;
// }
//
// /***********************************************************************
//  *      UXTHEME_InitSystem
//  */
// void UXTHEME_InitSystem(HINSTANCE hInst)
// {
//     static const WCHAR szWindowTheme[] = {
//         'u','x','_','t','h','e','m','e','\0'
//     };
//     static const WCHAR szSubAppName[] = {
//         'u','x','_','s','u','b','a','p','p','\0'
//     };
//     static const WCHAR szSubIdList[] = {
//         'u','x','_','s','u','b','i','d','l','s','t','\0'
//     };
//     static const WCHAR szDialogThemeEnabled[] = {
//         'u','x','_','d','i','a','l','o','g','t','h','e','m','e','\0'
//     };
//
//     hDllInst = hInst;
//
//     atWindowTheme        = GlobalAddAtomW(szWindowTheme);
//     atSubAppName         = GlobalAddAtomW(szSubAppName);
//     atSubIdList          = GlobalAddAtomW(szSubIdList);
//     atDialogThemeEnabled = GlobalAddAtomW(szDialogThemeEnabled);
//     atWndContext        = GlobalAddAtomW(L"ux_WndContext");
//
//     RtlInitializeHandleTable(0xFFF, sizeof(UXTHEME_HANDLE), &g_UxThemeHandleTable);
//     g_cHandles = 0;
//
//     gdwErrorInfoTlsIndex = TlsAlloc();
// }
//
// /***********************************************************************
//  *      UXTHEME_UnInitSystem
//  */
// void UXTHEME_UnInitSystem(HINSTANCE hInst)
// {
//     UXTHEME_DeleteParseErrorInfo();
//
//     TlsFree(gdwErrorInfoTlsIndex);
//     gdwErrorInfoTlsIndex = TLS_OUT_OF_INDEXES;
// }
//
// /***********************************************************************
//  *      IsAppThemed                                         (UXTHEME.@)
//  */
// BOOL WINAPI IsAppThemed(void)
// {
//     TRACE("\n");
//     SetLastError(ERROR_SUCCESS);
//     return (g_ActiveThemeFile != NULL);
// }
//
// /***********************************************************************
//  *      IsThemeActive                                       (UXTHEME.@)
//  */
// BOOL WINAPI IsThemeActive(void)
// {
//     BOOL bActive;
//     LRESULT Result;
//     HKEY hKey;
//     WCHAR tmp[10];
//     DWORD buffsize;
//
//     TRACE("IsThemeActive\n");
//     SetLastError(ERROR_SUCCESS);
//
//     if (g_ActiveThemeFile)
//         return TRUE;
//
//     if (g_bThemeHooksActive)
//         return FALSE;
//
//     bActive = FALSE;
//     Result = RegOpenKeyW(HKEY_CURRENT_USER, szThemeManager, &hKey);
//     if (Result == ERROR_SUCCESS)
//     {
//         buffsize = sizeof(tmp);
//         if (!RegQueryValueExW(hKey, szThemeActive, NULL, NULL, (LPBYTE)tmp, &buffsize))
//             bActive = (tmp[0] != '0');
//         RegCloseKey(hKey);
//     }
//
//     return bActive;
// }
//
// typedef HRESULT (WINAPI* DWMISCOMPOSITIONENABLED)(BOOL *enabled);
//
// /************************************************************
// *       IsCompositionActive   (UXTHEME.@)
// */
// BOOL WINAPI IsCompositionActive(void)
// {
//     BOOL bIsCompositionActive;
//     DWMISCOMPOSITIONENABLED pDwmIsCompositionEnabled;
//     HMODULE hdwmapi = GetModuleHandleW(L"dwmapi.dll");
//
//     if (!hdwmapi)
//     {
//         hdwmapi = LoadLibraryW(L"dwmapi.dll");
//         if (!hdwmapi)
//         {
//             ERR("Failed to load dwmapi\n");
//             return FALSE;
//         }
//
//         pDwmIsCompositionEnabled = (DWMISCOMPOSITIONENABLED)GetProcAddress(hdwmapi, "DwmIsCompositionEnabled");
//     }
//     if (!pDwmIsCompositionEnabled)
//         return FALSE;
//
//     if (pDwmIsCompositionEnabled(&bIsCompositionActive) == S_OK)
//         return bIsCompositionActive;
//
//     return FALSE;
// }
//
// /***********************************************************************
//  *      EnableTheming                                       (UXTHEME.@)
//  *
//  * NOTES
//  * This is a global and persistent change
//  */
// HRESULT WINAPI EnableTheming(BOOL fEnable)
// {
//     HKEY hKey;
//     WCHAR szEnabled[] = {'0','\0'};
//
//     TRACE("(%d)\n", fEnable);
//
//     if (fEnable != (g_ActiveThemeFile != NULL)) {
//         if(fEnable)
//             UXTHEME_BackupSystemMetrics();
//         else
//             UXTHEME_RestoreSystemMetrics();
//         UXTHEME_SaveSystemMetrics ();
//
//         if (fEnable) szEnabled[0] = '1';
//         if(!RegOpenKeyW(HKEY_CURRENT_USER, szThemeManager, &hKey)) {
//             RegSetValueExW(hKey, szThemeActive, 0, REG_SZ, (LPBYTE)szEnabled, sizeof(WCHAR));
//             RegCloseKey(hKey);
//         }
// 	UXTHEME_broadcast_theme_changed (NULL, fEnable);
//     }
//     return S_OK;
// }
//
// /***********************************************************************
//  *      UXTHEME_SetWindowProperty
//  *
//  * I'm using atoms as there may be large numbers of duplicated strings
//  * and they do the work of keeping memory down as a cause of that quite nicely
//  */
// static HRESULT UXTHEME_SetWindowProperty(HWND hwnd, ATOM aProp, LPCWSTR pszValue)
// {
//     ATOM oldValue = (ATOM)(size_t)RemovePropW(hwnd, (LPCWSTR)MAKEINTATOM(aProp));
//     if(oldValue)
//     {
//         DeleteAtom(oldValue);
//     }
//
//     if(pszValue)
//     {
//         ATOM atValue;
//
//         /* A string with zero lenght is not acceptatble in AddAtomW but we want to support
//            users passing an empty string meaning they want no theme for the specified window */
//         if(!pszValue[0])
//             pszValue = L"0";
//
//         atValue = AddAtomW(pszValue);
//         if (!atValue)
//         {
//             ERR("AddAtomW for %S failed with last error %d!\n", pszValue, GetLastError());
//             return HRESULT_FROM_WIN32(GetLastError());
//         }
//
//         if (!SetPropW(hwnd, (LPCWSTR)MAKEINTATOM(aProp), (LPWSTR)MAKEINTATOM(atValue)))
//         {
//             ERR("SetPropW for atom %d failed with last error %d\n", aProp, GetLastError());
//             if(atValue) DeleteAtom(atValue);
//             return HRESULT_FROM_WIN32(GetLastError());
//         }
//     }
//     return S_OK;
// }
//
// static LPWSTR UXTHEME_GetWindowProperty(HWND hwnd, ATOM aProp, LPWSTR pszBuffer, int dwLen)
// {
//     ATOM atValue = (ATOM)(size_t)GetPropW(hwnd, (LPCWSTR)MAKEINTATOM(aProp));
//     if(atValue) {
//         if(GetAtomNameW(atValue, pszBuffer, dwLen))
//             return pszBuffer;
//         TRACE("property defined, but unable to get value\n");
//     }
//     return NULL;
// }
//
// PTHEME_CLASS ValidateHandle(HTHEME hTheme)
// {
//     PUXTHEME_HANDLE pHandle;
//
//     if (!g_bThemeHooksActive || !hTheme || hTheme == INVALID_HANDLE_VALUE)
//         return NULL;
//
//     if (!RtlIsValidHandle(&g_UxThemeHandleTable, (PRTL_HANDLE_TABLE_ENTRY)hTheme))
//     {
//         ERR("Invalid handle 0x%x!\n", hTheme);
//         return NULL;
//     }
//
//     pHandle = hTheme;
//     return pHandle->pClass;
// }
//
// static HTHEME WINAPI
// OpenThemeDataInternal(PTHEME_FILE ThemeFile, HWND hwnd, LPCWSTR pszClassList, DWORD flags)
// {
//     WCHAR szAppBuff[256];
//     WCHAR szClassBuff[256];
//     LPCWSTR pszAppName;
//     LPCWSTR pszUseClassList;
//     HTHEME hTheme = NULL;
//     TRACE("(%p,%s, %x)\n", hwnd, debugstr_w(pszClassList), flags);
//
//     if(!pszClassList)
//     {
//         SetLastError(E_POINTER);
//         return NULL;
//     }
//
//     if ((flags & OTD_NONCLIENT) && !(dwThemeAppProperties & STAP_ALLOW_NONCLIENT))
//     {
//         SetLastError(E_PROP_ID_UNSUPPORTED);
//         return NULL;
//     }
//
//     if (!(flags & OTD_NONCLIENT) && !(dwThemeAppProperties & STAP_ALLOW_CONTROLS))
//     {
//         SetLastError(E_PROP_ID_UNSUPPORTED);
//         return NULL;
//     }
//
//     if (ThemeFile)
//     {
//         pszAppName = UXTHEME_GetWindowProperty(hwnd, atSubAppName, szAppBuff, sizeof(szAppBuff)/sizeof(szAppBuff[0]));
//         /* If SetWindowTheme was used on the window, that overrides the class list passed to this function */
//         pszUseClassList = UXTHEME_GetWindowProperty(hwnd, atSubIdList, szClassBuff, sizeof(szClassBuff)/sizeof(szClassBuff[0]));
//         if(!pszUseClassList)
//             pszUseClassList = pszClassList;
//
//          if (pszUseClassList)
//          {
//             PTHEME_CLASS pClass;
//             PUXTHEME_HANDLE pHandle;
//
//              if (!ThemeFile->classes)
//                  MSSTYLES_ParseThemeIni(ThemeFile);
//             pClass = MSSTYLES_OpenThemeClass(ThemeFile, pszAppName, pszUseClassList);
//
//             if (pClass)
//             {
//                 pHandle = (PUXTHEME_HANDLE)RtlAllocateHandle(&g_UxThemeHandleTable, NULL);
//                 if (pHandle)
//                 {
//                     g_cHandles++;
//                     TRACE("Created handle 0x%x for class 0x%x, app %S, class %S. Count: %d\n", pHandle, pClass, pszAppName, pszUseClassList, g_cHandles);
//                     pHandle->pClass = pClass;
//                     pHandle->Handle.Flags = RTL_HANDLE_VALID;
//                     hTheme = pHandle;
//                 }
//                 else
//                 {
//                     MSSTYLES_CloseThemeClass(pClass);
//                 }
//             }
//         }
//     }
//
//     if(IsWindow(hwnd))
//     {
//         if ((flags & OTD_NONCLIENT) == 0)
//         {
//             SetPropW(hwnd, (LPCWSTR)MAKEINTATOM(atWindowTheme), hTheme);
//         }
//     }
//     else
//     {
//         SetLastError(E_PROP_ID_UNSUPPORTED);
//     }
//
//     SetLastError(hTheme ? ERROR_SUCCESS : E_PROP_ID_UNSUPPORTED);
//
//     TRACE(" = %p\n", hTheme);
//     return hTheme;
// }
//
// /***********************************************************************
//  *      OpenThemeDataEx                                     (UXTHEME.61)
//  */
// HTHEME WINAPI OpenThemeDataEx(HWND hwnd, LPCWSTR pszClassList, DWORD flags)
// {
//     return OpenThemeDataInternal(g_ActiveThemeFile, hwnd, pszClassList, flags);
// }
//
// /***********************************************************************
//  *      OpenThemeDataFromFile                               (UXTHEME.16)
//  */
// HTHEME WINAPI OpenThemeDataFromFile(HTHEMEFILE hThemeFile, HWND hwnd, LPCWSTR pszClassList, DWORD flags)
// {
//     return OpenThemeDataInternal((PTHEME_FILE)hThemeFile, hwnd, pszClassList, flags);
// }
//
// /***********************************************************************
//  *      OpenThemeData                                       (UXTHEME.@)
//  */
// HTHEME WINAPI OpenThemeData(HWND hwnd, LPCWSTR pszClassList)
// {
//     return OpenThemeDataInternal(g_ActiveThemeFile, hwnd, pszClassList, 0);
// }
//
// /***********************************************************************
//  *      OpenThemeDataForDpi                                 (UXTHEME.@)
//  */
// HTHEME
// WINAPI
// OpenThemeDataForDpi(
//          HWND hwnd,
//          LPCWSTR pszClassList,
//          UINT dpi)
// {
//     FIXME("dpi (%x) is currently ignored", dpi);
//     return OpenThemeDataInternal(g_ActiveThemeFile, hwnd, pszClassList, 0);
// }
//
// /***********************************************************************
//  *      GetWindowTheme                                      (UXTHEME.@)
//  *
//  * Retrieve the last theme opened for a window.
//  *
//  * PARAMS
//  *  hwnd  [I] window to retrieve the theme for
//  *
//  * RETURNS
//  *  The most recent theme.
//  */
// HTHEME WINAPI GetWindowTheme(HWND hwnd)
// {
//     TRACE("(%p)\n", hwnd);
//
// 	if(!IsWindow(hwnd))
//     {
// 		SetLastError(E_HANDLE);
//         return NULL;
//     }
//
//     return GetPropW(hwnd, (LPCWSTR)MAKEINTATOM(atWindowTheme));
// }
//
// /***********************************************************************
//  *      SetWindowTheme                                      (UXTHEME.@)
//  *
//  * Persistent through the life of the window, even after themes change
//  */
// HRESULT WINAPI SetWindowTheme(HWND hwnd, LPCWSTR pszSubAppName,
//                               LPCWSTR pszSubIdList)
// {
//     HRESULT hr;
//     TRACE("(%p,%s,%s)\n", hwnd, debugstr_w(pszSubAppName),
//         debugstr_w(pszSubIdList));
//
//     if(!IsWindow(hwnd))
//         return E_HANDLE;
//
//     hr = UXTHEME_SetWindowProperty(hwnd, atSubAppName, pszSubAppName);
//     if (!SUCCEEDED(hr))
//         return hr;
//
//     hr = UXTHEME_SetWindowProperty(hwnd, atSubIdList, pszSubIdList);
//     if (!SUCCEEDED(hr))
//         return hr;
//
//     UXTHEME_broadcast_theme_changed (hwnd, TRUE);
//     return hr;
// }
//
// #if (DLL_EXPORT_VERSION >= _WIN32_WINNT_VISTA)
// /***********************************************************************
//  *      SetWindowThemeAttribute                             (UXTHEME.@)
//  */
// HRESULT
// WINAPI
// SetWindowThemeAttribute(
//          HWND hwnd,
//          enum WINDOWTHEMEATTRIBUTETYPE eAttribute,
//          PVOID pvAttribute,
//          DWORD cbAttribute)
// {
//    FIXME("(%p,%d,%p,%ld): stub\n", hwnd, eAttribute, pvAttribute, cbAttribute);
//    return E_NOTIMPL;
// }
// #endif /* (DLL_EXPORT_VERSION >= _WIN32_WINNT_VISTA) */
//
// /***********************************************************************
//  *      GetCurrentThemeName                                 (UXTHEME.@)
//  */
// HRESULT WINAPI GetCurrentThemeName(LPWSTR pszThemeFileName, int dwMaxNameChars,
//                                    LPWSTR pszColorBuff, int cchMaxColorChars,
//                                    LPWSTR pszSizeBuff, int cchMaxSizeChars)
// {
//     int cchar;
//
//     if(g_ActiveThemeFile == NULL)
//          return E_PROP_ID_UNSUPPORTED;
//
//     if (pszThemeFileName && dwMaxNameChars)
//     {
//         cchar = lstrlenW(g_ActiveThemeFile->szThemeFile) + 1;
//         if(cchar > dwMaxNameChars)
//            return HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
//         lstrcpynW(pszThemeFileName, g_ActiveThemeFile->szThemeFile, cchar);
//     }
//
//     if (pszColorBuff && cchMaxColorChars)
//     {
//         cchar = lstrlenW(g_ActiveThemeFile->pszSelectedColor) + 1;
//         if(cchar > cchMaxColorChars)
//             return HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
//         lstrcpynW(pszColorBuff, g_ActiveThemeFile->pszSelectedColor, cchar);
//     }
//
//    if (pszSizeBuff && cchMaxSizeChars)
//     {
//         cchar = lstrlenW(g_ActiveThemeFile->pszSelectedSize) + 1;
//         if(cchar > cchMaxSizeChars)
//             return HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
//         lstrcpynW(pszSizeBuff, g_ActiveThemeFile->pszSelectedSize, cchar);
//     }
//
//     return S_OK;
// }
//
// /***********************************************************************
//  *      GetThemeAppProperties                               (UXTHEME.@)
//  */
// DWORD WINAPI GetThemeAppProperties(void)
// {
//     return dwThemeAppProperties;
// }
//
// /***********************************************************************
//  *      SetThemeAppProperties                               (UXTHEME.@)
//  */
// void WINAPI SetThemeAppProperties(DWORD dwFlags)
// {
//     TRACE("(0x%08x)\n", dwFlags);
//     dwThemeAppProperties = dwFlags;
// }
//
// /***********************************************************************
//  *      CloseThemeData                                      (UXTHEME.@)
//  */
// HRESULT WINAPI CloseThemeData(HTHEME hTheme)
// {
//     PUXTHEME_HANDLE pHandle = hTheme;
//     HRESULT hr;
//
//     TRACE("(%p)\n", hTheme);
//
//     if (!RtlIsValidHandle(&g_UxThemeHandleTable, (PRTL_HANDLE_TABLE_ENTRY)hTheme))
//         return E_HANDLE;
//
//     hr = MSSTYLES_CloseThemeClass(pHandle->pClass);
//     if (SUCCEEDED(hr))
//     {
//         RtlFreeHandle(&g_UxThemeHandleTable, (PRTL_HANDLE_TABLE_ENTRY)pHandle);
//         g_cHandles--;
//         TRACE("Destroying handle 0x%x for class 0x%x. Count: %d\n", pHandle, pHandle->pClass, g_cHandles);
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      HitTestThemeBackground                              (UXTHEME.@)
//  */
// HRESULT WINAPI HitTestThemeBackground(HTHEME hTheme, HDC hdc, int iPartId,
//                                      int iStateId, DWORD dwOptions,
//                                      const RECT *pRect, HRGN hrgn,
//                                      POINT ptTest, WORD *pwHitTestCode)
// {
//     FIXME("%d %d 0x%08x: stub\n", iPartId, iStateId, dwOptions);
//     if (!ValidateHandle(hTheme))
//         return E_HANDLE;
//     return E_NOTIMPL;
// }
//
// /***********************************************************************
//  *      IsThemePartDefined                                  (UXTHEME.@)
//  */
// BOOL WINAPI IsThemePartDefined(HTHEME hTheme, int iPartId, int iStateId)
// {
//     PTHEME_CLASS pClass;
//
//     TRACE("(%p,%d,%d)\n", hTheme, iPartId, iStateId);
//
//     pClass = ValidateHandle(hTheme);
//     if (!pClass)
//     {
//         SetLastError(E_HANDLE);
//         return FALSE;
//     }
//     if(MSSTYLES_FindPartState(pClass, iPartId, iStateId, NULL))
//         return TRUE;
//     return FALSE;
// }
//
// /***********************************************************************
//  *      GetThemeDocumentationProperty                       (UXTHEME.@)
//  *
//  * Try and retrieve the documentation property from string resources
//  * if that fails, get it from the [documentation] section of themes.ini
//  */
// HRESULT WINAPI GetThemeDocumentationProperty(LPCWSTR pszThemeName,
//                                              LPCWSTR pszPropertyName,
//                                              LPWSTR pszValueBuff,
//                                              int cchMaxValChars)
// {
//     const WORD wDocToRes[] = {
//         TMT_DISPLAYNAME,5000,
//         TMT_TOOLTIP,5001,
//         TMT_COMPANY,5002,
//         TMT_AUTHOR,5003,
//         TMT_COPYRIGHT,5004,
//         TMT_URL,5005,
//         TMT_VERSION,5006,
//         TMT_DESCRIPTION,5007
//     };
//
//     PTHEME_FILE pt;
//     HRESULT hr;
//     unsigned int i;
//     int iDocId;
//     TRACE("(%s,%s,%p,%d)\n", debugstr_w(pszThemeName), debugstr_w(pszPropertyName),
//           pszValueBuff, cchMaxValChars);
//
//     if (!g_bThemeHooksActive)
//         return E_FAIL;
//
//     hr = MSSTYLES_OpenThemeFile(pszThemeName, NULL, NULL, &pt);
//     if(FAILED(hr)) return hr;
//
//     /* Try to load from string resources */
//     hr = E_PROP_ID_UNSUPPORTED;
//     if(MSSTYLES_LookupProperty(pszPropertyName, NULL, &iDocId)) {
//         for(i=0; i<sizeof(wDocToRes)/sizeof(wDocToRes[0]); i+=2) {
//             if(wDocToRes[i] == iDocId) {
//                 if(LoadStringW(pt->hTheme, wDocToRes[i+1], pszValueBuff, cchMaxValChars)) {
//                     hr = S_OK;
//                     break;
//                 }
//             }
//         }
//     }
//     /* If loading from string resource failed, try getting it from the theme.ini */
//     if(FAILED(hr)) {
//         PUXINI_FILE uf = MSSTYLES_GetThemeIni(pt);
//         if(UXINI_FindSection(uf, szIniDocumentation)) {
//             LPCWSTR lpValue;
//             DWORD dwLen;
//             if(UXINI_FindValue(uf, pszPropertyName, &lpValue, &dwLen)) {
//                 lstrcpynW(pszValueBuff, lpValue, min(dwLen+1,cchMaxValChars));
//                 hr = S_OK;
//             }
//         }
//         UXINI_CloseINI(uf);
//     }
//
//     MSSTYLES_CloseThemeFile(pt);
//     return hr;
// }
//
// /**********************************************************************
//  *      Undocumented functions
//  */
//
// /**********************************************************************
//  *      QueryThemeServices                                 (UXTHEME.1)
//  *
//  * RETURNS
//  *     some kind of status flag
//  */
// DWORD WINAPI QueryThemeServices(void)
// {
//     FIXME("stub\n");
//     return 3; /* This is what is returned under XP in most cases */
// }
//
//
// /**********************************************************************
//  *      OpenThemeFile                                      (UXTHEME.2)
//  *
//  * Opens a theme file, which can be used to change the current theme, etc
//  *
//  * PARAMS
//  *     pszThemeFileName    Path to a msstyles theme file
//  *     pszColorName        Color defined in the theme, eg. NormalColor
//  *     pszSizeName         Size defined in the theme, eg. NormalSize
//  *     hThemeFile          Handle to theme file
//  *
//  * RETURNS
//  *     Success: S_OK
//  *     Failure: HRESULT error-code
//  */
// HRESULT WINAPI OpenThemeFile(LPCWSTR pszThemeFileName, LPCWSTR pszColorName,
//                              LPCWSTR pszSizeName, HTHEMEFILE *hThemeFile,
//                              DWORD unknown)
// {
//     TRACE("(%s,%s,%s,%p,%d)\n", debugstr_w(pszThemeFileName),
//           debugstr_w(pszColorName), debugstr_w(pszSizeName),
//           hThemeFile, unknown);
//
//     if (!g_bThemeHooksActive)
//         return E_FAIL;
//
//     return MSSTYLES_OpenThemeFile(pszThemeFileName, pszColorName, pszSizeName, (PTHEME_FILE*)hThemeFile);
// }
//
// /**********************************************************************
//  *      CloseThemeFile                                     (UXTHEME.3)
//  *
//  * Releases theme file handle returned by OpenThemeFile
//  *
//  * PARAMS
//  *     hThemeFile           Handle to theme file
//  *
//  * RETURNS
//  *     Success: S_OK
//  *     Failure: HRESULT error-code
//  */
// HRESULT WINAPI CloseThemeFile(HTHEMEFILE hThemeFile)
// {
//     TRACE("(%p)\n", hThemeFile);
//     MSSTYLES_CloseThemeFile(hThemeFile);
//     return S_OK;
// }
//
// /**********************************************************************
//  *      ApplyTheme                                         (UXTHEME.4)
//  *
//  * Set a theme file to be the currently active theme
//  *
//  * PARAMS
//  *     hThemeFile           Handle to theme file
//  *     Flags                Unknown flag bits
//  *     hWnd                 Window requesting the theme change
//  *
//  * RETURNS
//  *     Success: S_OK
//  *     Failure: HRESULT error-code
//  */
// HRESULT WINAPI ApplyTheme(HTHEMEFILE hThemeFile, UINT Flags, HWND hWnd)
// {
//     HRESULT hr;
//     TRACE("(%p,%#x,%p)\n", hThemeFile, Flags, hWnd);
//     hr = UXTHEME_ApplyTheme(hThemeFile);
//     UXTHEME_broadcast_theme_changed (NULL, (g_ActiveThemeFile != NULL));
//     return hr;
// }
//
// /**********************************************************************
//  *      SetSystemVisualStyle                              (UXTHEME.65)
//  */
// HRESULT WINAPI SetSystemVisualStyle(PCWSTR pszStyleFile, PCWSTR pszColor, PCWSTR pszSize, UINT Flags)
// {
//     PTHEME_FILE pThemeFile = NULL;
//     HRESULT hr;
//
//     if (pszStyleFile)
//     {
//         if (!g_bThemeHooksActive)
//             return E_FAIL;
//
//         if (pszColor && !*pszColor)
//             pszColor = NULL;
//         if (pszSize && !*pszSize)
//             pszSize = NULL;
//
//         hr = MSSTYLES_OpenThemeFile(pszStyleFile, pszColor, pszSize, &pThemeFile);
//         if (FAILED(hr))
//             return hr;
//     }
//     hr = ApplyTheme(pThemeFile, Flags, NULL);
//
//     if (pThemeFile)
//         MSSTYLES_CloseThemeFile(pThemeFile);
//
//     return hr;
// }
//
// /**********************************************************************
//  *      GetThemeDefaults                                   (UXTHEME.7)
//  *
//  * Get the default color & size for a theme
//  *
//  * PARAMS
//  *     pszThemeFileName    Path to a msstyles theme file
//  *     pszColorName        Buffer to receive the default color name
//  *     dwColorNameLen      Length, in characters, of color name buffer
//  *     pszSizeName         Buffer to receive the default size name
//  *     dwSizeNameLen       Length, in characters, of size name buffer
//  *
//  * RETURNS
//  *     Success: S_OK
//  *     Failure: HRESULT error-code
//  */
// HRESULT WINAPI GetThemeDefaults(LPCWSTR pszThemeFileName, LPWSTR pszColorName,
//                                 DWORD dwColorNameLen, LPWSTR pszSizeName,
//                                 DWORD dwSizeNameLen)
// {
//     PTHEME_FILE pt;
//     HRESULT hr;
//     TRACE("(%s,%p,%d,%p,%d)\n", debugstr_w(pszThemeFileName),
//           pszColorName, dwColorNameLen,
//           pszSizeName, dwSizeNameLen);
//
//     if (!g_bThemeHooksActive)
//         return E_FAIL;
//
//     hr = MSSTYLES_OpenThemeFile(pszThemeFileName, NULL, NULL, &pt);
//     if(FAILED(hr)) return hr;
//
//     if (pszColorName)
//         lstrcpynW(pszColorName, pt->pszSelectedColor, dwColorNameLen);
//     if (pszSizeName)
//         lstrcpynW(pszSizeName, pt->pszSelectedSize, dwSizeNameLen);
//
//     MSSTYLES_CloseThemeFile(pt);
//     return S_OK;
// }
//
// /**********************************************************************
//  *      EnumThemes                                         (UXTHEME.8)
//  *
//  * Enumerate available themes, calls specified EnumThemeProc for each
//  * theme found. Passes lpData through to callback function.
//  *
//  * PARAMS
//  *     pszThemePath        Path containing themes
//  *     callback            Called for each theme found in path
//  *     lpData              Passed through to callback
//  *
//  * RETURNS
//  *     Success: S_OK
//  *     Failure: HRESULT error-code
//  */
// HRESULT WINAPI EnumThemes(LPCWSTR pszThemePath, ENUMTHEMEPROC callback,
//                           LPVOID lpData)
// {
//     WCHAR szDir[MAX_PATH];
//     WCHAR szPath[MAX_PATH];
//     static const WCHAR szStar[] = {'*','.','*','\0'};
//     static const WCHAR szFormat[] = {'%','s','%','s','\\','%','s','.','m','s','s','t','y','l','e','s','\0'};
//     static const WCHAR szDisplayName[] = {'d','i','s','p','l','a','y','n','a','m','e','\0'};
//     static const WCHAR szTooltip[] = {'t','o','o','l','t','i','p','\0'};
//     WCHAR szName[60];
//     WCHAR szTip[60];
//     HANDLE hFind;
//     WIN32_FIND_DATAW wfd;
//     HRESULT hr;
//     size_t pathLen;
//
//     TRACE("(%s,%p,%p)\n", debugstr_w(pszThemePath), callback, lpData);
//
//     if(!pszThemePath || !callback)
//         return E_POINTER;
//
//     lstrcpyW(szDir, pszThemePath);
//     pathLen = lstrlenW (szDir);
//     if ((pathLen > 0) && (pathLen < MAX_PATH-1) && (szDir[pathLen - 1] != '\\'))
//     {
//         szDir[pathLen] = '\\';
//         szDir[pathLen+1] = 0;
//     }
//
//     lstrcpyW(szPath, szDir);
//     lstrcatW(szPath, szStar);
//     TRACE("searching %s\n", debugstr_w(szPath));
//
//     hFind = FindFirstFileW(szPath, &wfd);
//     if(hFind != INVALID_HANDLE_VALUE) {
//         do {
//             if(wfd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY
//                && !(wfd.cFileName[0] == '.' && ((wfd.cFileName[1] == '.' && wfd.cFileName[2] == 0) || wfd.cFileName[1] == 0))) {
//                 wsprintfW(szPath, szFormat, szDir, wfd.cFileName, wfd.cFileName);
//
//                 hr = GetThemeDocumentationProperty(szPath, szDisplayName, szName, sizeof(szName)/sizeof(szName[0]));
//                 if(FAILED(hr))
//                 {
//                     ERR("Failed to get theme name from %S\n", szPath);
//                     continue;
//                 }
//
//                 hr = GetThemeDocumentationProperty(szPath, szTooltip, szTip, sizeof(szTip)/sizeof(szTip[0]));
//                 if (FAILED(hr))
//                     szTip[0] = 0;
//
//                 TRACE("callback(%s,%s,%s,%p)\n", debugstr_w(szPath), debugstr_w(szName), debugstr_w(szTip), lpData);
//                 if(!callback(NULL, szPath, szName, szTip, NULL, lpData)) {
//                     TRACE("callback ended enum\n");
//                     break;
//                 }
//             }
//         } while(FindNextFileW(hFind, &wfd));
//         FindClose(hFind);
//     }
//     return S_OK;
// }
//
//
// /**********************************************************************
//  *      EnumThemeColors                                    (UXTHEME.9)
//  *
//  * Enumerate theme colors available with a particular size
//  *
//  * PARAMS
//  *     pszThemeFileName    Path to a msstyles theme file
//  *     pszSizeName         Theme size to enumerate available colors
//  *                         If NULL the default theme size is used
//  *     dwColorNum          Color index to retrieve, increment from 0
//  *     pszColorNames       Output color names
//  *
//  * RETURNS
//  *     S_OK on success
//  *     E_PROP_ID_UNSUPPORTED when dwColorName does not refer to a color
//  *          or when pszSizeName does not refer to a valid size
//  *
//  * NOTES
//  * XP fails with E_POINTER when pszColorNames points to a buffer smaller than
//  * sizeof(THEMENAMES).
//  *
//  * Not very efficient that I'm opening & validating the theme every call, but
//  * this is undocumented and almost never called..
//  * (and this is how windows works too)
//  */
// HRESULT WINAPI EnumThemeColors(LPWSTR pszThemeFileName, LPWSTR pszSizeName,
//                                DWORD dwColorNum, PTHEMENAMES pszColorNames)
// {
//     PTHEME_FILE pt;
//     HRESULT hr;
//     LPWSTR tmp;
//     UINT resourceId = dwColorNum + 1000;
//     TRACE("(%s,%s,%d)\n", debugstr_w(pszThemeFileName),
//           debugstr_w(pszSizeName), dwColorNum);
//
//     if (!g_bThemeHooksActive)
//         return E_FAIL;
//
//     hr = MSSTYLES_OpenThemeFile(pszThemeFileName, NULL, pszSizeName, &pt);
//     if(FAILED(hr)) return hr;
//
//     tmp = pt->pszAvailColors;
//     while(dwColorNum && *tmp) {
//         dwColorNum--;
//         tmp += lstrlenW(tmp)+1;
//     }
//     if(!dwColorNum && *tmp) {
//         TRACE("%s\n", debugstr_w(tmp));
//         lstrcpyW(pszColorNames->szName, tmp);
//         LoadStringW (pt->hTheme, resourceId,
//             pszColorNames->szDisplayName,
//             sizeof (pszColorNames->szDisplayName) / sizeof (WCHAR));
//         LoadStringW (pt->hTheme, resourceId+1000,
//             pszColorNames->szTooltip,
//             sizeof (pszColorNames->szTooltip) / sizeof (WCHAR));
//     }
//     else
//         hr = E_PROP_ID_UNSUPPORTED;
//
//     MSSTYLES_CloseThemeFile(pt);
//     return hr;
// }
//
// /**********************************************************************
//  *      EnumThemeSizes                                     (UXTHEME.10)
//  *
//  * Enumerate theme colors available with a particular size
//  *
//  * PARAMS
//  *     pszThemeFileName    Path to a msstyles theme file
//  *     pszColorName        Theme color to enumerate available sizes
//  *                         If NULL the default theme color is used
//  *     dwSizeNum           Size index to retrieve, increment from 0
//  *     pszSizeNames        Output size names
//  *
//  * RETURNS
//  *     S_OK on success
//  *     E_PROP_ID_UNSUPPORTED when dwSizeName does not refer to a size
//  *          or when pszColorName does not refer to a valid color
//  *
//  * NOTES
//  * XP fails with E_POINTER when pszSizeNames points to a buffer smaller than
//  * sizeof(THEMENAMES).
//  *
//  * Not very efficient that I'm opening & validating the theme every call, but
//  * this is undocumented and almost never called..
//  * (and this is how windows works too)
//  */
// HRESULT WINAPI EnumThemeSizes(LPWSTR pszThemeFileName, LPWSTR pszColorName,
//                               DWORD dwSizeNum, PTHEMENAMES pszSizeNames)
// {
//     PTHEME_FILE pt;
//     HRESULT hr;
//     LPWSTR tmp;
//     UINT resourceId = dwSizeNum + 3000;
//     TRACE("(%s,%s,%d)\n", debugstr_w(pszThemeFileName),
//           debugstr_w(pszColorName), dwSizeNum);
//
//     if (!g_bThemeHooksActive)
//         return E_FAIL;
//
//     hr = MSSTYLES_OpenThemeFile(pszThemeFileName, pszColorName, NULL, &pt);
//     if(FAILED(hr)) return hr;
//
//     tmp = pt->pszAvailSizes;
//     while(dwSizeNum && *tmp) {
//         dwSizeNum--;
//         tmp += lstrlenW(tmp)+1;
//     }
//     if(!dwSizeNum && *tmp) {
//         TRACE("%s\n", debugstr_w(tmp));
//         lstrcpyW(pszSizeNames->szName, tmp);
//         LoadStringW (pt->hTheme, resourceId,
//             pszSizeNames->szDisplayName,
//             sizeof (pszSizeNames->szDisplayName) / sizeof (WCHAR));
//         LoadStringW (pt->hTheme, resourceId+1000,
//             pszSizeNames->szTooltip,
//             sizeof (pszSizeNames->szTooltip) / sizeof (WCHAR));
//     }
//     else
//         hr = E_PROP_ID_UNSUPPORTED;
//
//     MSSTYLES_CloseThemeFile(pt);
//     return hr;
// }
//
// /**********************************************************************
//  *      ParseThemeIniFile                                  (UXTHEME.11)
//  *
//  * Enumerate data in a theme INI file.
//  *
//  * PARAMS
//  *     pszIniFileName      Path to a theme ini file
//  *     pszUnknown          Cannot be NULL, L"" is valid
//  *     callback            Called for each found entry
//  *     lpData              Passed through to callback
//  *
//  * RETURNS
//  *     S_OK on success
//  *     0x800706488 (Unknown property) when enumeration is canceled from callback
//  *
//  * NOTES
//  * When pszUnknown is NULL the callback is never called, the value does not seem to serve
//  * any other purpose
//  */
// HRESULT WINAPI ParseThemeIniFile(LPCWSTR pszIniFileName, LPWSTR pszUnknown,
//                                  PARSETHEMEINIFILEPROC callback, LPVOID lpData)
// {
//     FIXME("%s %s: stub\n", debugstr_w(pszIniFileName), debugstr_w(pszUnknown));
//     return E_NOTIMPL;
// }
//
// /**********************************************************************
//  *      CheckThemeSignature                                (UXTHEME.29)
//  *
//  * Validates the signature of a theme file
//  *
//  * PARAMS
//  *     pszIniFileName      Path to a theme file
//  *
//  * RETURNS
//  *     Success: S_OK
//  *     Failure: HRESULT error-code
//  */
// HRESULT WINAPI CheckThemeSignature(LPCWSTR pszThemeFileName)
// {
//     PTHEME_FILE pt;
//     HRESULT hr;
//     TRACE("(%s)\n", debugstr_w(pszThemeFileName));
//
//     if (!g_bThemeHooksActive)
//         return E_FAIL;
//
//     hr = MSSTYLES_OpenThemeFile(pszThemeFileName, NULL, NULL, &pt);
//     if(FAILED(hr))
//         return hr;
//     MSSTYLES_CloseThemeFile(pt);
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
