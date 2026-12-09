// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::uxtheme::system::CloseThemeData;
use crate::uxtheme::system::GetThemeAppProperties;
use crate::uxtheme::draw::GetThemeBackgroundRegion;
use crate::uxtheme::system::GetWindowTheme;
use crate::uxtheme::system::IsAppThemed;
use crate::uxtheme::draw::IsThemeDialogTextureEnabled;
use crate::uxtheme::system::OpenThemeData;
use crate::uxtheme::system::OpenThemeDataEx;
use crate::uxtheme::nonclient::ThemeCalculateCaptionButtonsPos;
use crate::uxtheme::nonclient::ThemeWndProc;
use crate::uxtheme::draw::UXTHEME_LoadImage;
use crate::uxtheme::system::UXTHEME_LoadTheme;
use crate::uxtheme::system::UXTHEME_broadcast_theme_changed;
use crate::uxtheme::system::atWndContext;
use crate::uxtheme::system::hDllInst;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_6063A4166BE4: [u16; 4] = [0x0054u16, 0x0041, 0x0042, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_AC93A30F3CF3: [u16; 10] = [0x0053u16, 0x0043, 0x0052, 0x004F, 0x004C, 0x004C, 0x0042, 0x0041, 0x0052, 0x0000];
pub static RUSTCONV_WSTR_CF2DBCF36ECE: [u16; 17] = [
    0x0054u16, 0x0068, 0x0065, 0x006D, 0x0065, 0x0049, 0x006E, 0x0069, 0x0074, 0x0041,
    0x0070, 0x0069, 0x0048, 0x006F, 0x006F, 0x006B, 0x0000,
];
pub static RUSTCONV_WSTR_DDBF4DF411E1: [u16; 7] = [0x0057u16, 0x0049, 0x004E, 0x0044, 0x004F, 0x0057, 0x0000];
pub static RUSTCONV_WSTR_FC7CAE4C93A6: [u16; 12] = [
    0x0075u16, 0x0078, 0x0074, 0x0068, 0x0065, 0x006D, 0x0065, 0x002E, 0x0064, 0x006C,
    0x006C, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static WC_STATICW: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"S\0t\0a\0t\0i\0c\0\0\0")
};

#[no_mangle]
pub static mut g_user32ApiHook: USERAPIHOOK = tagUSERAPIHOOK {
    size: 0,
    DefWindowProcA: None,
    DefWindowProcW: None,
    DefWndProcArray: _UAHOWP {
        MsgBitArray: ::core::ptr::null::<BYTE>() as *mut BYTE,
        Size: 0,
    },
    GetScrollInfo: None,
    SetScrollInfo: None,
    EnableScrollBar: None,
    AdjustWindowRectEx: None,
    SetWindowRgn: None,
    PreWndProc: None,
    PostWndProc: None,
    WndProcArray: _UAHOWP {
        MsgBitArray: ::core::ptr::null::<BYTE>() as *mut BYTE,
        Size: 0,
    },
    PreDefDlgProc: None,
    PostDefDlgProc: None,
    DlgProcArray: _UAHOWP {
        MsgBitArray: ::core::ptr::null::<BYTE>() as *mut BYTE,
        Size: 0,
    },
    GetSystemMetrics: None,
    SystemParametersInfoA: None,
    SystemParametersInfoW: None,
    ForceResetUserApiHook: None,
    DrawFrameControl: None,
    DrawCaption: None,
    MDIRedrawFrame: None,
    GetRealWindowOwner: None,
};

#[no_mangle]
pub static mut gabDWPmessages: [BYTE; 128] = [0; 128];

#[no_mangle]
pub static mut gabMSGPmessages: [BYTE; 128] = [0; 128];

#[no_mangle]
pub static mut gabDLGPmessages: [BYTE; 128] = [0; 128];

#[no_mangle]
pub static mut g_bThemeHooksActive: BOOL = (FALSE as i32);

pub type PREGISTER_UAH_WINXP =
    Option<unsafe extern "system" fn(hInstance: HINSTANCE, CallbackFunc: USERAPIHOOKPROC) -> BOOL>;
pub type PREGISTER_UUAH_WIN2003 =
    Option<unsafe extern "system" fn(puah: PUSERAPIHOOKINFO) -> BOOL>;
#[cfg(target_arch = "x86")]
unsafe extern "system" fn DumpWndProp(
    hWnd: HWND,
    lpszString: LPWSTR,
    hData: HANDLE,
    lParam: ULONG_PTR,
) -> BOOL {
    if IS_INTRESOURCE!(lpszString) {
        ERR!(
            b"  prop atom=%04x data=%p\n\0".as_ptr() as PCHAR,
            LOWORD!(lpszString as ULONG_PTR) as c_int,
            hData,
        );
    } else {
        ERR!(
            b"  prop %s data=%p\n\0".as_ptr() as PCHAR,
            debugstr_w(lpszString),
            hData,
        );
    }
    (TRUE as i32)
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn DumpWndProp(
    hWnd: HWND,
    lpszString: LPWSTR,
    hData: HANDLE,
    lParam: ULONG_PTR,
) -> BOOL {
    if IS_INTRESOURCE!(lpszString) {
        ERR!(
            b"  prop atom=%04x data=%p\n\0".as_ptr() as PCHAR,
            LOWORD!(lpszString as ULONG_PTR) as c_int,
            hData,
        );
    } else {
        ERR!(
            b"  prop %s data=%p\n\0".as_ptr() as PCHAR,
            debugstr_w(lpszString),
            hData,
        );
    }
    (TRUE as i32)
}
unsafe extern "C" fn DumpBogusWndData(hWnd: HWND, pwndData: PWND_DATA) {
    let mut szClass: [WCHAR; 64] = [0; 64];
    let mut szAtom: [WCHAR; 64] = [0; 64];
    {
        let src: *const u16 = RUSTCONV_WSTR_96A296D224F2.as_ptr();
        let mut i: usize = 0;
        while i + 1 < 64 {
            let c: u16 = *src.add(i);
            szAtom[i] = c;
            if c == 0 {
                break;
            }
            i += 1;
        }
    }
    GetClassNameW(hWnd, szClass.as_mut_ptr(), ARRAYSIZE!(szClass) as ::core::ffi::c_int);
    GlobalGetAtomNameW(atWndContext, szAtom.as_mut_ptr(), ARRAYSIZE!(szAtom) as ::core::ffi::c_int);
    ERR!(
        b"bogus WND_DATA %p hwnd=%p class=%s atWndContext=%04x now names %s\n\0".as_ptr() as PCHAR,
        pwndData,
        hWnd,
        debugstr_w(szClass.as_mut_ptr()),
        atWndContext as ::core::ffi::c_int,
        debugstr_w(szAtom.as_mut_ptr()),
    );
    EnumPropsExW(
        hWnd,
        Some(DumpWndProp),
        0 as LPARAM,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ThemeGetWndData(hWnd: HWND) -> PWND_DATA {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    let mut ProcessId: DWORD = 0;
    GetWindowThreadProcessId(hWnd, &raw mut ProcessId);
    if ProcessId != GetCurrentProcessId() {
        return core::ptr::null_mut();
    }

    pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as LPCWSTR) as PWND_DATA;
    if pwndData.is_null() {
        pwndData = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY as DWORD,
            (core::mem::size_of::<WND_DATA>()) as SIZE_T,
        ) as PWND_DATA;
        if pwndData.is_null() {
            return core::ptr::null_mut();
        }

        SetPropW(hWnd, MAKEINTATOM!(atWndContext) as LPCWSTR, pwndData as HANDLE);
    } else if (pwndData as ULONG_PTR) < (0x10000 as ULONG_PTR) {
        DumpBogusWndData(hWnd, pwndData);
    }

    pwndData
}
#[no_mangle]
pub unsafe extern "C" fn ThemeDestroyWndData(hWnd: HWND) {
    let mut pwndData: PWND_DATA;
    let mut ProcessId: DWORD = 0;

    GetWindowThreadProcessId(hWnd, core::ptr::addr_of_mut!(ProcessId));
    if ProcessId != GetCurrentProcessId() {
        return;
    }

    pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as usize as LPCWSTR) as PWND_DATA;
    if pwndData.is_null() {
        return;
    }

    if (*pwndData).HasThemeRgn != 0 {
        g_user32ApiHook
            .SetWindowRgn
            .unwrap_unchecked()(
            hWnd,
            core::ptr::null_mut(),
            (TRUE as i32)
        );
    }

    if !(*pwndData).hTabBackgroundBrush.is_null() {
        CloseThemeData(GetWindowTheme(hWnd));

        DeleteObject((*pwndData).hTabBackgroundBrush as HGDIOBJ);
    }

    if !(*pwndData).hTabBackgroundBmp.is_null() {
        DeleteObject((*pwndData).hTabBackgroundBmp as HGDIOBJ);
    }

    if !(*pwndData).hthemeWindow.is_null() {
        CloseThemeData((*pwndData).hthemeWindow);
    }

    if !(*pwndData).hthemeScrollbar.is_null() {
        CloseThemeData((*pwndData).hthemeScrollbar);
    }

    HeapFree(GetProcessHeap(), 0, pwndData as PVOID);

    SetPropW(hWnd, MAKEINTATOM!(atWndContext) as usize as LPCWSTR, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "C" fn GetNCCaptionTheme(hWnd: HWND, style: DWORD) -> HTHEME {
    let mut pwndData: PWND_DATA;
    if (style & WS_CAPTION) != WS_CAPTION {
        return core::ptr::null_mut();
    }
    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return core::ptr::null_mut();
    }
    if (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0 {
        if !(*pwndData).hthemeWindow.is_null() {
            CloseThemeData((*pwndData).hthemeWindow);
            (*pwndData).hthemeWindow = core::ptr::null_mut();
        }
        return core::ptr::null_mut();
    }
    if (*pwndData).hthemeWindow.is_null() {
        (*pwndData).hthemeWindow = OpenThemeDataEx(
            hWnd,
            RUSTCONV_WSTR_DDBF4DF411E1.as_ptr(),
            OTD_NONCLIENT as DWORD,
        );
    }
    (*pwndData).hthemeWindow
}
#[no_mangle]
pub unsafe extern "C" fn GetNCScrollbarTheme(hWnd: HWND, style: DWORD) -> HTHEME {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    if (style & (WS_HSCROLL | WS_VSCROLL)) == 0 {
        return core::ptr::null_mut();
    }
    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return core::ptr::null_mut();
    }
    if (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0 {
        if !(*pwndData).hthemeScrollbar.is_null() {
            CloseThemeData((*pwndData).hthemeScrollbar);
            (*pwndData).hthemeScrollbar = core::ptr::null_mut();
        }
        return core::ptr::null_mut();
    }
    if (*pwndData).hthemeScrollbar.is_null() {
        (*pwndData).hthemeScrollbar = OpenThemeDataEx(hWnd, RUSTCONV_WSTR_AC93A30F3CF3.as_ptr(), OTD_NONCLIENT);
    }
    (*pwndData).hthemeScrollbar
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemeCleanupChildWndContext(hWnd: HWND, msg: LPARAM) -> BOOL {
    ThemeDestroyWndData(hWnd);
    (TRUE as i32)
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemeCleanupChildWndContext(hWnd: HWND, msg: LPARAM) -> BOOL {
    ThemeDestroyWndData(hWnd);
    (TRUE as i32)
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemeCleanupWndContext(hWnd: HWND, msg: LPARAM) -> BOOL {
    if hWnd.is_null() {
        EnumWindows(
            Some(ThemeCleanupWndContext),
            0,
        );
    } else {
        ThemeDestroyWndData(hWnd);
        EnumChildWindows(
            hWnd,
            Some(ThemeCleanupChildWndContext),
            0,
        );
    }

    return (TRUE) as BOOL;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemeCleanupWndContext(hWnd: HWND, msg: LPARAM) -> BOOL {
    if hWnd.is_null() {
        EnumWindows(
            Some(ThemeCleanupWndContext as unsafe extern "system" fn(HWND, LPARAM) -> BOOL),
            0,
        );
    } else {
        ThemeDestroyWndData(hWnd);
        EnumChildWindows(
            hWnd,
            Some(ThemeCleanupChildWndContext as unsafe extern "system" fn(HWND, LPARAM) -> BOOL),
            0,
        );
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn SetThemeRegion(hWnd: HWND) {
    let mut hTheme: HTHEME = core::ptr::null_mut();
    let mut rcWindow: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut hrgn: HRGN = core::ptr::null_mut();
    let mut hrgn1: HRGN = core::ptr::null_mut();
    let mut CaptionHeight: core::ffi::c_int = 0;
    let mut iPart: core::ffi::c_int = 0;
    let mut wi: WINDOWINFO = core::mem::zeroed();

    wi.cbSize = core::mem::size_of::<WINDOWINFO>() as DWORD;
    GetWindowInfo(hWnd, &mut wi);

    if wi.dwStyle & WS_MINIMIZE as DWORD != 0 {
        iPart = WP_MINCAPTION as core::ffi::c_int;
    } else if wi.dwExStyle & WS_EX_TOOLWINDOW as DWORD != 0 {
        iPart = WP_SMALLCAPTION as core::ffi::c_int;
    } else if wi.dwStyle & WS_MAXIMIZE as DWORD != 0 {
        iPart = WP_MAXCAPTION as core::ffi::c_int;
    } else {
        iPart = WP_CAPTION as core::ffi::c_int;
    }

    CaptionHeight = wi.cyWindowBorders as core::ffi::c_int;
    CaptionHeight += GetSystemMetrics(if wi.dwExStyle & WS_EX_TOOLWINDOW as DWORD != 0 {
        (SM_CYSMCAPTION as i32)
    } else {
        (SM_CYCAPTION as i32)
    });

    GetWindowRect(hWnd, &mut rcWindow);
    rcWindow.right -= rcWindow.left;
    rcWindow.bottom = CaptionHeight as LONG;
    rcWindow.top = 0 as LONG;
    rcWindow.left = 0 as LONG;

    hTheme = GetNCCaptionTheme(hWnd, wi.dwStyle);
    GetThemeBackgroundRegion(
        hTheme,
        0 as HDC,
        iPart,
        FS_ACTIVE as core::ffi::c_int,
        &mut rcWindow,
        &mut hrgn,
    );

    GetWindowRect(hWnd, &mut rcWindow);
    rcWindow.right -= rcWindow.left;
    rcWindow.bottom -= rcWindow.top;
    rcWindow.top = CaptionHeight as LONG;
    rcWindow.left = 0 as LONG;
    hrgn1 = CreateRectRgnIndirect(&mut rcWindow);

    CombineRgn(hrgn, hrgn, hrgn1, RGN_OR as core::ffi::c_int);

    DeleteObject(hrgn1 as HGDIOBJ);

    g_user32ApiHook.SetWindowRgn.unwrap_unchecked()(hWnd, hrgn, TRUE as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn OnPostWinPosChanged(hWnd: HWND, pWinPos: *mut WINDOWPOS) -> ::core::ffi::c_int {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    let mut style: DWORD;

    style = GetWindowLongW(hWnd, GWL_STYLE) as DWORD;
    if (style & WS_CAPTION) != WS_CAPTION {
        pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as LPCWSTR) as PWND_DATA;
        if !pwndData.is_null() && (*pwndData).HasThemeRgn != 0 && (*pwndData).UpdatingRgn == 0 {
            (*pwndData).HasThemeRgn = (FALSE as i32);
            (*pwndData).DirtyThemeRegion = (TRUE as i32);
            (*pwndData).UpdatingRgn = (TRUE as i32);
            (g_user32ApiHook.SetWindowRgn.unwrap_unchecked())(
                hWnd,
                core::ptr::null_mut(),
                (TRUE as i32),
            );
            (*pwndData).UpdatingRgn = (FALSE as i32);
        }
        return 0;
    }

    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return 0;
    }

    if ((*pWinPos).flags & SWP_NOSIZE) != 0
        && (*pwndData).DirtyThemeRegion == (FALSE as i32)
    {
        return 0;
    }

    if (*pwndData).HasAppDefinedRgn != (FALSE as i32) {
        return 0;
    }

    if (*pwndData).UpdatingRgn != (FALSE as i32) {
        return 0;
    }

    if IsAppThemed() == 0
        || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0
    {
        if (*pwndData).HasThemeRgn != 0 {
            (*pwndData).HasThemeRgn = (FALSE as i32);
            (g_user32ApiHook.SetWindowRgn.unwrap_unchecked())(
                hWnd,
                core::ptr::null_mut(),
                (TRUE as i32),
            );
        }
        return 0;
    }

    (*pwndData).DirtyThemeRegion = (FALSE as i32);
    (*pwndData).HasThemeRgn = (TRUE as i32);
    (*pwndData).UpdatingRgn = (TRUE as i32);
    SetThemeRegion(hWnd);
    (*pwndData).UpdatingRgn = (FALSE as i32);

    0
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemeDefWindowProcW(mut hWnd: HWND, mut Msg: UINT, mut wParam: WPARAM, mut lParam: LPARAM) -> LRESULT {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as LPCWSTR) as PWND_DATA;
    if IsAppThemed() == 0
        || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0
        || (!pwndData.is_null() && (*pwndData).HasAppDefinedRgn != 0)
    {
        return g_user32ApiHook
            .DefWindowProcW
            .unwrap_unchecked()(hWnd, Msg, wParam, lParam);
    }
    return ThemeWndProc(hWnd, Msg, wParam, lParam, g_user32ApiHook.DefWindowProcW);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemeDefWindowProcW(mut hWnd: HWND, mut Msg: UINT, mut wParam: WPARAM, mut lParam: LPARAM) -> LRESULT {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as LPCWSTR) as PWND_DATA;
    if IsAppThemed() == 0
        || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0
        || (!pwndData.is_null() && (*pwndData).HasAppDefinedRgn != 0)
    {
        return g_user32ApiHook
            .DefWindowProcW
            .unwrap_unchecked()(hWnd, Msg, wParam, lParam);
    }
    return ThemeWndProc(hWnd, Msg, wParam, lParam, g_user32ApiHook.DefWindowProcW);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemeDefWindowProcA(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut pwndData: PWND_DATA;

    pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as ULONG_PTR as LPCWSTR) as PWND_DATA;

    if IsAppThemed() == 0
        || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT as DWORD) == 0
        || (!pwndData.is_null() && (*pwndData).HasAppDefinedRgn != 0)
    {
        return g_user32ApiHook
            .DefWindowProcA
            .unwrap_unchecked()(hWnd, Msg, wParam, lParam);
    }

    return ThemeWndProc(hWnd, Msg, wParam, lParam, g_user32ApiHook.DefWindowProcA);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemeDefWindowProcA(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut pwndData: PWND_DATA;

    pwndData = GetPropW(hWnd, MAKEINTATOM!(atWndContext) as ULONG_PTR as LPCWSTR) as PWND_DATA;

    if IsAppThemed() == 0
        || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT as DWORD) == 0
        || (!pwndData.is_null() && (*pwndData).HasAppDefinedRgn != 0)
    {
        return g_user32ApiHook
            .DefWindowProcA
            .unwrap_unchecked()(hWnd, Msg, wParam, lParam);
    }

    return ThemeWndProc(hWnd, Msg, wParam, lParam, g_user32ApiHook.DefWindowProcA);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemePreWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    match Msg {
        WM_CREATE | WM_STYLECHANGED | WM_SIZE | WM_WINDOWPOSCHANGED => {
            if IsAppThemed() != 0 && (GetThemeAppProperties() & (STAP_ALLOW_NONCLIENT as DWORD)) != 0 {
                ThemeCalculateCaptionButtonsPos(hWnd, core::ptr::null_mut());
            }
        }
        WM_THEMECHANGED => {
            let pwndData: PWND_DATA = ThemeGetWndData(hWnd);

            if GetAncestor(hWnd, GA_PARENT as UINT) == GetDesktopWindow() {
                UXTHEME_LoadTheme((TRUE) as BOOL);
            }

            if pwndData.is_null() {
                return 0 as LRESULT;
            }

            if !(*pwndData).hTabBackgroundBrush.is_null() {
                DeleteObject((*pwndData).hTabBackgroundBrush as HGDIOBJ);
                (*pwndData).hTabBackgroundBrush = core::ptr::null_mut::<HBRUSH__>();
            }

            if !(*pwndData).hTabBackgroundBmp.is_null() {
                DeleteObject((*pwndData).hTabBackgroundBmp as HGDIOBJ);
                (*pwndData).hTabBackgroundBmp = core::ptr::null_mut::<HBITMAP__>();
            }

            if !(*pwndData).hthemeWindow.is_null() {
                CloseThemeData((*pwndData).hthemeWindow);
                (*pwndData).hthemeWindow = NULL as HTHEME;
            }

            if !(*pwndData).hthemeScrollbar.is_null() {
                CloseThemeData((*pwndData).hthemeScrollbar);
                (*pwndData).hthemeScrollbar = NULL as HTHEME;
            }

            if IsAppThemed() != 0 && (GetThemeAppProperties() & (STAP_ALLOW_NONCLIENT as DWORD)) != 0 {
                ThemeCalculateCaptionButtonsPos(hWnd, core::ptr::null_mut());
            }

            (*pwndData).DirtyThemeRegion = TRUE as BOOL;
        }
        WM_NCCREATE => {
            let pwndData: PWND_DATA = ThemeGetWndData(hWnd);
            if pwndData.is_null() {
                return 0 as LRESULT;
            }
            (*pwndData).DirtyThemeRegion = TRUE as BOOL;
        }
        _ => {}
    }

    return 0 as LRESULT;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemePreWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    match Msg {
        WM_CREATE | WM_STYLECHANGED | WM_SIZE | WM_WINDOWPOSCHANGED => {
            if IsAppThemed() != 0 && (GetThemeAppProperties() & (STAP_ALLOW_NONCLIENT as DWORD)) != 0 {
                ThemeCalculateCaptionButtonsPos(hWnd, core::ptr::null_mut());
            }
        }
        WM_THEMECHANGED => {
            let pwndData: PWND_DATA = ThemeGetWndData(hWnd);

            if GetAncestor(hWnd, GA_PARENT as UINT) == GetDesktopWindow() {
                UXTHEME_LoadTheme((TRUE) as BOOL);
            }

            if pwndData.is_null() {
                return 0 as LRESULT;
            }

            if !(*pwndData).hTabBackgroundBrush.is_null() {
                DeleteObject((*pwndData).hTabBackgroundBrush as HGDIOBJ);
                (*pwndData).hTabBackgroundBrush = core::ptr::null_mut::<HBRUSH__>();
            }

            if !(*pwndData).hTabBackgroundBmp.is_null() {
                DeleteObject((*pwndData).hTabBackgroundBmp as HGDIOBJ);
                (*pwndData).hTabBackgroundBmp = core::ptr::null_mut::<HBITMAP__>();
            }

            if !(*pwndData).hthemeWindow.is_null() {
                CloseThemeData((*pwndData).hthemeWindow);
                (*pwndData).hthemeWindow = NULL as HTHEME;
            }

            if !(*pwndData).hthemeScrollbar.is_null() {
                CloseThemeData((*pwndData).hthemeScrollbar);
                (*pwndData).hthemeScrollbar = NULL as HTHEME;
            }

            if IsAppThemed() != 0 && (GetThemeAppProperties() & (STAP_ALLOW_NONCLIENT as DWORD)) != 0 {
                ThemeCalculateCaptionButtonsPos(hWnd, core::ptr::null_mut());
            }

            (*pwndData).DirtyThemeRegion = TRUE as BOOL;
        }
        WM_NCCREATE => {
            let pwndData: PWND_DATA = ThemeGetWndData(hWnd);
            if pwndData.is_null() {
                return 0 as LRESULT;
            }
            (*pwndData).DirtyThemeRegion = TRUE as BOOL;
        }
        _ => {}
    }

    return 0 as LRESULT;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemePostWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    match Msg {
        WM_WINDOWPOSCHANGED => {
            return OnPostWinPosChanged(hWnd, lParam as *mut WINDOWPOS) as LRESULT;
        }
        WM_NCDESTROY => {
            ThemeDestroyWndData(hWnd);
            return 0 as LRESULT;
        }
        _ => {}
    }

    return 0 as LRESULT;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemePostWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    match Msg {
        WM_WINDOWPOSCHANGED => {
            return OnPostWinPosChanged(hWnd, lParam as *mut WINDOWPOS) as LRESULT;
        }
        WM_NCDESTROY => {
            ThemeDestroyWndData(hWnd);
            return 0 as LRESULT;
        }
        _ => {}
    }

    return 0 as LRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn GetDiaogTextureBrush(theme: HTHEME, hwnd: HWND, hdc: HDC, result: *mut HBRUSH, changeOrigin: BOOL) -> HRESULT {
    let mut pwndData: PWND_DATA;

    pwndData = ThemeGetWndData(hwnd);
    if pwndData.is_null() {
        return E_FAIL;
    }

    if (*pwndData).hTabBackgroundBrush.is_null() {
        let mut hbmp: HBITMAP = core::ptr::null_mut();
        let mut dummy: RECT = core::mem::zeroed();
        let mut bmpRect: RECT = core::mem::zeroed();
        let mut hasImageAlpha: BOOL = 0;
        let mut hr: HRESULT;

        hr = UXTHEME_LoadImage(
            theme,
            core::ptr::null_mut(),
            (TABP_BODY) as i32,
            0,
            core::ptr::addr_of_mut!(dummy),
            (FALSE) as BOOL,
            core::ptr::addr_of_mut!(hbmp),
            core::ptr::addr_of_mut!(bmpRect),
            core::ptr::addr_of_mut!(hasImageAlpha),
        );
        if hr < 0 {
            return hr;
        }

        if changeOrigin != 0 {
            let mut rcWindow: RECT = core::mem::zeroed();
            let mut rcParent: RECT = core::mem::zeroed();
            let mut y: UINT;
            let mut hdcPattern: HDC;
            let mut hdcHackPattern: HDC;
            let mut hbmpOld1: HBITMAP;
            let mut hbmpold2: HBITMAP;
            let mut hbmpHack: HBITMAP;

            GetWindowRect(hwnd, core::ptr::addr_of_mut!(rcWindow));
            GetWindowRect(GetParent(hwnd), core::ptr::addr_of_mut!(rcParent));
            y = ((rcWindow.top - rcParent.top) % bmpRect.bottom) as UINT;

            hdcPattern = CreateCompatibleDC(hdc);
            hbmpOld1 = SelectObject(hdcPattern, hbmp as HGDIOBJ) as HBITMAP;

            hdcHackPattern = CreateCompatibleDC(hdc);
            hbmpHack = CreateCompatibleBitmap(hdc, bmpRect.right as INT, bmpRect.bottom as INT);
            hbmpold2 = SelectObject(hdcHackPattern, hbmpHack as HGDIOBJ) as HBITMAP;

            BitBlt(
                hdcHackPattern,
                0,
                0,
                bmpRect.right as INT,
                (bmpRect.bottom as UINT).wrapping_sub(y) as INT,
                hdcPattern,
                0,
                y as INT,
                SRCCOPY,
            );
            BitBlt(
                hdcHackPattern,
                0,
                (bmpRect.bottom as UINT).wrapping_sub(y) as INT,
                bmpRect.right as INT,
                y as INT,
                hdcPattern,
                0,
                0,
                SRCCOPY,
            );

            hbmpold2 = SelectObject(hdcHackPattern, hbmpold2 as HGDIOBJ) as HBITMAP;
            hbmpOld1 = SelectObject(hdcPattern, hbmpOld1 as HGDIOBJ) as HBITMAP;

            DeleteDC(hdcPattern);
            DeleteDC(hdcHackPattern);

            (*pwndData).hTabBackgroundBmp = hbmpHack;
            hbmp = hbmpHack;
        }

        (*pwndData).hTabBackgroundBrush = CreatePatternBrush(hbmp);
    }

    if (*pwndData).hTabBackgroundBrush.is_null() {
        return E_FAIL;
    }

    *result = (*pwndData).hTabBackgroundBrush;
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn HackFillStaticBg(hwnd: HWND, hdc: HDC, result: *mut HBRUSH) {
    let mut rcStatic: RECT = core::mem::zeroed();

    GetClientRect(hwnd, &raw mut rcStatic);
    FillRect(hdc, &raw mut rcStatic as LPCRECT, *result);

    SetBkMode(hdc, (TRANSPARENT as i32));
    *result = GetStockObject((NULL_BRUSH as i32)) as HBRUSH;
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemeDlgPreWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    0
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemeDlgPreWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    0
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ThemeDlgPostWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    match Msg {
        WM_CTLCOLORDLG | WM_CTLCOLORBTN | WM_CTLCOLORSTATIC => 'arm: {
            let hwndTarget: HWND = lParam as HWND;
            let hdc: HDC = wParam as HDC;
            let phbrush: *mut HBRUSH = ret as *mut HBRUSH;
            let mut hTheme: HTHEME = core::ptr::null_mut();

            if IsAppThemed() == 0 || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0 {
                break 'arm;
            }

            if IsThemeDialogTextureEnabled(hWnd) == 0 {
                break 'arm;
            }

            hTheme = GetWindowTheme(hWnd);
            if hTheme.is_null() {
                hTheme = OpenThemeData(hWnd, RUSTCONV_WSTR_6063A4166BE4.as_ptr());
            }

            if hTheme.is_null() {
                break 'arm;
            }

            GetDiaogTextureBrush(hTheme, hwndTarget, hdc, phbrush, (Msg != WM_CTLCOLORDLG as UINT) as BOOL);

            {
                let mut controlClass: [WCHAR; 32] = [0; 32];
                GetClassNameW(
                    hwndTarget,
                    controlClass.as_mut_ptr(),
                    (core::mem::size_of_val(&controlClass) / core::mem::size_of_val(&controlClass[0])) as core::ffi::c_int,
                );

                if lstrcmpiW(controlClass.as_ptr(), (WC_STATICW).as_ptr()) == 0 {
                    HackFillStaticBg(hwndTarget, hdc, phbrush);
                }
            }
            SetBkMode(hdc, (TRANSPARENT as i32));
        }
        _ => {}
    }

    return 0 as LRESULT;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ThemeDlgPostWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, ret: ULONG_PTR, unknown: PDWORD) -> LRESULT {
    match Msg {
        WM_CTLCOLORDLG | WM_CTLCOLORBTN | WM_CTLCOLORSTATIC => 'arm: {
            let hwndTarget: HWND = lParam as HWND;
            let hdc: HDC = wParam as HDC;
            let phbrush: *mut HBRUSH = ret as *mut HBRUSH;
            let mut hTheme: HTHEME = core::ptr::null_mut();

            if IsAppThemed() == 0 || (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) == 0 {
                break 'arm;
            }

            if IsThemeDialogTextureEnabled(hWnd) == 0 {
                break 'arm;
            }

            hTheme = GetWindowTheme(hWnd);
            if hTheme.is_null() {
                hTheme = OpenThemeData(hWnd, RUSTCONV_WSTR_6063A4166BE4.as_ptr());
            }

            if hTheme.is_null() {
                break 'arm;
            }

            GetDiaogTextureBrush(hTheme, hwndTarget, hdc, phbrush, (Msg != WM_CTLCOLORDLG as UINT) as BOOL);

            {
                let mut controlClass: [WCHAR; 32] = [0; 32];
                GetClassNameW(
                    hwndTarget,
                    controlClass.as_mut_ptr(),
                    (core::mem::size_of_val(&controlClass) / core::mem::size_of_val(&controlClass[0])) as core::ffi::c_int,
                );

                if lstrcmpiW(controlClass.as_ptr(), (WC_STATICW).as_ptr()) == 0 {
                    HackFillStaticBg(hwndTarget, hdc, phbrush);
                }
            }
            SetBkMode(hdc, (TRANSPARENT as i32));
        }
        _ => {}
    }

    return 0 as LRESULT;
}
#[no_mangle]
pub unsafe extern "system" fn ThemeSetWindowRgn(hWnd: HWND, hRgn: HRGN, bRedraw: BOOL) -> ::core::ffi::c_int {
    let pwndData: PWND_DATA = ThemeGetWndData(hWnd);
    if !pwndData.is_null() {
        (*pwndData).HasAppDefinedRgn = (TRUE as i32);
        (*pwndData).HasThemeRgn = (FALSE as i32);
    }

    return g_user32ApiHook
        .SetWindowRgn
        .unwrap_unchecked()(hWnd, hRgn, bRedraw);
}

#[no_mangle]
pub unsafe extern "system" fn ThemeGetScrollInfo(hwnd: HWND, fnBar: core::ffi::c_int, lpsi: LPSCROLLINFO) -> BOOL {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    let mut style: DWORD = 0;
    let mut ret: BOOL = 0;
    'dodefault: {
        if IsAppThemed() == 0 || (GetThemeAppProperties() as DWORD & STAP_ALLOW_NONCLIENT as DWORD) == 0 {
            break 'dodefault;
        }

        style = GetWindowLongW(hwnd, GWL_STYLE as core::ffi::c_int) as DWORD;
        if (style & (WS_HSCROLL as DWORD | WS_VSCROLL as DWORD)) == 0 as DWORD {
            break 'dodefault;
        }

        pwndData = ThemeGetWndData(hwnd);
        if pwndData.is_null() {
            break 'dodefault;
        }

        ret = g_user32ApiHook
            .GetScrollInfo
            .unwrap_unchecked()(hwnd, fnBar as INT, lpsi);
        if !lpsi.is_null()
            && ((*lpsi).fMask & SIF_TRACKPOS as UINT) != 0
            && (*pwndData).SCROLL_TrackingWin == hwnd
            && (*pwndData).SCROLL_TrackingBar == fnBar
        {
            (*lpsi).nTrackPos = (*pwndData).SCROLL_TrackingVal as core::ffi::c_int;
        }
        return ret;
    }
    g_user32ApiHook
        .GetScrollInfo
        .unwrap_unchecked()(hwnd, fnBar as INT, lpsi)
}

#[no_mangle]
pub unsafe extern "system" fn ThemeSetScrollInfo(hWnd: HWND, fnBar: core::ffi::c_int, lpsi: LPCSCROLLINFO, bRedraw: BOOL) -> INT {
    let mut pwndData: PWND_DATA = core::ptr::null_mut();
    let mut siout: SCROLLINFO = core::mem::zeroed();
    let mut lpsiout: LPSCROLLINFO = core::ptr::addr_of_mut!(siout);
    let mut IsThemed: BOOL = (FALSE) as BOOL;

    pwndData = ThemeGetWndData(hWnd);

    if pwndData.is_null() {
        return g_user32ApiHook
            .SetScrollInfo
            .unwrap_unchecked()(hWnd, fnBar, lpsi, bRedraw);
    }

    if !(*pwndData).hthemeScrollbar.is_null() {
        IsThemed = (TRUE) as BOOL;
    }

    memcpy(
        core::ptr::addr_of_mut!(siout) as *mut core::ffi::c_void,
        lpsi as *const core::ffi::c_void,
        ::core::mem::size_of::<SCROLLINFO>() as size_t,
    );
    if IsThemed != 0 {
        siout.fMask |= SIF_THEMED as UINT;
    }

    return g_user32ApiHook
        .SetScrollInfo
        .unwrap_unchecked()(hWnd, fnBar, lpsiout as LPCSCROLLINFO, bRedraw);
}

#[no_mangle]
pub unsafe extern "system" fn ThemeInitApiHook(mut State: UAPIHK, mut puah: PUSERAPIHOOK) -> BOOL {
    if puah.is_null() || State as ::core::ffi::c_uint != uahLoadInit as ::core::ffi::c_uint {
        UXTHEME_LoadTheme((FALSE) as BOOL);
        ThemeCleanupWndContext(core::ptr::null_mut(), 0);
        g_bThemeHooksActive = (FALSE as i32);
        return (TRUE) as BOOL;
    }

    g_bThemeHooksActive = (TRUE as i32);

    g_user32ApiHook = *puah;

    (*puah).DefWindowProcA =
        Some(ThemeDefWindowProcA);
    (*puah).DefWindowProcW =
        Some(ThemeDefWindowProcW);
    (*puah).PreWndProc = Some(ThemePreWindowProc);
    (*puah).PostWndProc = Some(ThemePostWindowProc);
    (*puah).PreDefDlgProc = Some(ThemeDlgPreWindowProc);
    (*puah).PostDefDlgProc = Some(ThemeDlgPostWindowProc);
    (*puah).DefWndProcArray.MsgBitArray = core::ptr::addr_of_mut!(gabDWPmessages) as *mut BYTE;
    (*puah).DefWndProcArray.Size = (UAHOWP_MAX_SIZE) as DWORD;
    (*puah).WndProcArray.MsgBitArray = core::ptr::addr_of_mut!(gabMSGPmessages) as *mut BYTE;
    (*puah).WndProcArray.Size = (UAHOWP_MAX_SIZE) as DWORD;
    (*puah).DlgProcArray.MsgBitArray = core::ptr::addr_of_mut!(gabDLGPmessages) as *mut BYTE;
    (*puah).DlgProcArray.Size = (UAHOWP_MAX_SIZE) as DWORD;

    (*puah).SetWindowRgn =
        Some(ThemeSetWindowRgn);
    (*puah).GetScrollInfo = Some(ThemeGetScrollInfo);
    (*puah).SetScrollInfo = Some(ThemeSetScrollInfo);

    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCPAINT);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCACTIVATE);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCMOUSEMOVE);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCMOUSELEAVE);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCHITTEST);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCLBUTTONDOWN);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCUAHDRAWCAPTION);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCUAHDRAWFRAME);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_SETTEXT);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_WINDOWPOSCHANGED);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_CONTEXTMENU);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_STYLECHANGED);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_SETICON);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_NCDESTROY);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_SYSCOMMAND);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_CTLCOLORMSGBOX);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_CTLCOLORBTN);
    UAH_HOOK_MESSAGE!((*puah).DefWndProcArray, WM_CTLCOLORSTATIC);

    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_CREATE);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_SETTINGCHANGE);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_DRAWITEM);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_MEASUREITEM);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_WINDOWPOSCHANGING);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_WINDOWPOSCHANGED);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_STYLECHANGING);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_STYLECHANGED);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_NCCREATE);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_NCDESTROY);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_NCPAINT);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_MENUCHAR);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_MDISETMENU);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_THEMECHANGED);
    UAH_HOOK_MESSAGE!((*puah).WndProcArray, WM_UAHINIT);

    (*puah).DlgProcArray.MsgBitArray = core::ptr::addr_of_mut!(gabDLGPmessages) as *mut BYTE;
    (*puah).DlgProcArray.Size = (UAHOWP_MAX_SIZE) as DWORD;

    UAH_HOOK_MESSAGE!((*puah).DlgProcArray, WM_INITDIALOG);
    UAH_HOOK_MESSAGE!((*puah).DlgProcArray, WM_CTLCOLORMSGBOX);
    UAH_HOOK_MESSAGE!((*puah).DlgProcArray, WM_CTLCOLORBTN);
    UAH_HOOK_MESSAGE!((*puah).DlgProcArray, WM_CTLCOLORDLG);
    UAH_HOOK_MESSAGE!((*puah).DlgProcArray, WM_CTLCOLORSTATIC);
    UAH_HOOK_MESSAGE!((*puah).DlgProcArray, WM_PRINTCLIENT);

    UXTHEME_LoadTheme((TRUE) as BOOL);

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ThemeHooksInstall() -> BOOL {
    let mut lpFunc: PVOID = core::ptr::null_mut();
    let mut osvi: OSVERSIONINFO = core::mem::zeroed();
    let mut ret: BOOL = 0;

    lpFunc = core::mem::transmute::<FARPROC, PVOID>(GetProcAddress(
        GetModuleHandle(b"user32.dll\0".as_ptr() as LPCSTR),
        b"RegisterUserApiHook\0".as_ptr() as LPCSTR,
    ));

    ZeroMemory!(
        &mut osvi as *mut OSVERSIONINFO as PVOID,
        core::mem::size_of::<OSVERSIONINFO>(),
    );
    osvi.dwOSVersionInfoSize = (core::mem::size_of::<OSVERSIONINFO>()) as _;
    GetVersionEx(&mut osvi);
    osvi.dwMajorVersion = 5;
    osvi.dwMinorVersion = 2;

    if osvi.dwMajorVersion == 5 && osvi.dwMinorVersion == 1 {
        let lpfuncxp: PREGISTER_UAH_WINXP = core::mem::transmute::<PVOID, PREGISTER_UAH_WINXP>(lpFunc);
        ret = (lpfuncxp.unwrap_unchecked())(hDllInst, Some(ThemeInitApiHook));
    } else if osvi.dwMajorVersion == 5 && osvi.dwMinorVersion == 2 {
        let lpfunc2003: PREGISTER_UUAH_WIN2003 = core::mem::transmute::<PVOID, PREGISTER_UUAH_WIN2003>(lpFunc);
        let mut uah: USERAPIHOOKINFO = core::mem::zeroed();

        uah.m_size = core::mem::size_of::<USERAPIHOOKINFO>() as DWORD;
        uah.m_dllname1 = RUSTCONV_WSTR_FC7CAE4C93A6.as_ptr();
        uah.m_funname1 = RUSTCONV_WSTR_CF2DBCF36ECE.as_ptr();
        uah.m_dllname2 = core::ptr::null_mut();
        uah.m_funname2 = core::ptr::null_mut();

        ret = (lpfunc2003.unwrap_unchecked())(&mut uah);
    } else {
        UNIMPLEMENTED!();
        ret = (FALSE) as BOOL;
    }

    UXTHEME_broadcast_theme_changed(core::ptr::null_mut(), (TRUE) as LPARAM);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ThemeHooksRemove() -> BOOL {
    let mut ret: BOOL;
    ret = UnregisterUserApiHook();
    UXTHEME_broadcast_theme_changed(core::ptr::null_mut(), FALSE as LPARAM);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ClassicSystemParametersInfoW(uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT) -> INT {
    if g_bThemeHooksActive != 0 {
        return g_user32ApiHook.SystemParametersInfoW.unwrap_unchecked()(uiAction, uiParam, pvParam, fWinIni) as INT;
    }
    return SystemParametersInfoW(uiAction, uiParam, pvParam, fWinIni) as INT;
}

#[no_mangle]
pub unsafe extern "system" fn ClassicSystemParametersInfoA(uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT) -> INT {
    if g_bThemeHooksActive != 0 {
        return g_user32ApiHook.SystemParametersInfoA.unwrap_unchecked()(uiAction, uiParam, pvParam, fWinIni) as INT;
    }
    return SystemParametersInfoA(uiAction, uiParam, pvParam, fWinIni) as INT;
}

#[no_mangle]
pub unsafe extern "system" fn ClassicGetSystemMetrics(nIndex: core::ffi::c_int) -> INT {
    if g_bThemeHooksActive != 0 {
        return g_user32ApiHook
            .GetSystemMetrics
            .unwrap_unchecked()(nIndex) as INT;
    }

    GetSystemMetrics(nIndex) as INT
}

#[no_mangle]
pub unsafe extern "system" fn ClassicAdjustWindowRectEx(lpRect: LPRECT, dwStyle: DWORD, bMenu: BOOL, dwExStyle: DWORD) -> BOOL {
    if g_bThemeHooksActive != 0 {
        return g_user32ApiHook.AdjustWindowRectEx.unwrap_unchecked()(lpRect, dwStyle, bMenu, dwExStyle);
    }

    return AdjustWindowRectEx(lpRect, dwStyle, bMenu, dwExStyle);
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS uxtheme.dll
//  * FILE:            dll/win32/uxtheme/themehooks.c
//  * PURPOSE:         uxtheme user api hook functions
//  * PROGRAMMER:      Giannis Adamopoulos
//  */
//
// #include "uxthemep.h"
//
// USERAPIHOOK g_user32ApiHook;
// BYTE gabDWPmessages[UAHOWP_MAX_SIZE];
// BYTE gabMSGPmessages[UAHOWP_MAX_SIZE];
// BYTE gabDLGPmessages[UAHOWP_MAX_SIZE];
// BOOL g_bThemeHooksActive = FALSE;
//
// /* Diagnostic (vibeos, 2026-10-05): control-panel applets intermittently got a WND_DATA of
//  * 1 from GetPropW(atWndContext) and faulted in OnPostWinPosChanged, leaving rundll32 with no
//  * window. Name every property on the window when the value cannot be a heap pointer, so the
//  * next occurrence says which property answers to uxtheme's atom. Behaviour is unchanged. */
// static BOOL __stdcall DumpWndProp(HWND hWnd, LPWSTR lpszString, HANDLE hData, ULONG_PTR lParam)
// {
//     if (IS_INTRESOURCE(lpszString))
//         ERR("  prop atom=%04x data=%p\n", LOWORD((ULONG_PTR)lpszString), hData);
//     else
//         ERR("  prop %s data=%p\n", debugstr_w(lpszString), hData);
//     return TRUE;
// }
//
// static void DumpBogusWndData(HWND hWnd, PWND_DATA pwndData)
// {
//     WCHAR szClass[64] = L"", szAtom[64] = L"";
//     GetClassNameW(hWnd, szClass, ARRAYSIZE(szClass));
//     GlobalGetAtomNameW(atWndContext, szAtom, ARRAYSIZE(szAtom));
//     ERR("bogus WND_DATA %p hwnd=%p class=%s atWndContext=%04x now names %s\n",
//         pwndData, hWnd, debugstr_w(szClass), atWndContext, debugstr_w(szAtom));
//     EnumPropsExW(hWnd, DumpWndProp, 0);
// }
//
// PWND_DATA ThemeGetWndData(HWND hWnd)
// {
//     PWND_DATA pwndData;
//     DWORD ProcessId;
//
//     /* The WND_DATA pointer is a heap address in the process that OWNS the
//      * window, and the property holding it is visible to every process. A
//      * cross-process call (SetScrollInfo on another process's window) used to
//      * read the owner's pointer and dereference it here, in the wrong address
//      * space: wine's user32:scroll write_process child faulted in
//      * ThemeSetScrollInfo, died with 0x80, and winetest reported that as "128
//      * failures in child process". ThemeDestroyWndData below always had this
//      * guard; the getter never did. NULL sends every caller down its existing
//      * unthemed default path, which is right: the owner paints its own window. */
//     GetWindowThreadProcessId(hWnd, &ProcessId);
//     if (ProcessId != GetCurrentProcessId())
//         return NULL;
//
//     pwndData = (PWND_DATA)GetPropW(hWnd, (LPCWSTR)MAKEINTATOM(atWndContext));
//     if(pwndData == NULL)
//     {
//         pwndData = HeapAlloc(GetProcessHeap(),
//                             HEAP_ZERO_MEMORY,
//                             sizeof(WND_DATA));
//         if(pwndData == NULL)
//         {
//             return NULL;
//         }
//
//         SetPropW( hWnd, (LPCWSTR)MAKEINTATOM(atWndContext), pwndData);
//     }
//     else if ((ULONG_PTR)pwndData < 0x10000)
//     {
//         DumpBogusWndData(hWnd, pwndData);
//     }
//
//     return pwndData;
// }
//
// void ThemeDestroyWndData(HWND hWnd)
// {
//     PWND_DATA pwndData;
//     DWORD ProcessId;
//
//     /*Do not destroy WND_DATA of a window that belong to another process */
//     GetWindowThreadProcessId(hWnd, &ProcessId);
//     if(ProcessId != GetCurrentProcessId())
//     {
//         return;
//     }
//
//     pwndData = (PWND_DATA)GetPropW(hWnd, (LPCWSTR)MAKEINTATOM(atWndContext));
//     if(pwndData == NULL)
//     {
//         return;
//     }
//
//     if(pwndData->HasThemeRgn)
//     {
//         g_user32ApiHook.SetWindowRgn(hWnd, 0, TRUE);
//     }
//
//     if (pwndData->hTabBackgroundBrush != NULL)
//     {
//         CloseThemeData(GetWindowTheme(hWnd));
//
//         DeleteObject(pwndData->hTabBackgroundBrush);
//     }
//
//     if (pwndData->hTabBackgroundBmp != NULL)
//     {
//         DeleteObject(pwndData->hTabBackgroundBmp);
//     }
//
//     if (pwndData->hthemeWindow)
//     {
//         CloseThemeData(pwndData->hthemeWindow);
//     }
//
//     if (pwndData->hthemeScrollbar)
//     {
//         CloseThemeData(pwndData->hthemeScrollbar);
//     }
//
//     HeapFree(GetProcessHeap(), 0, pwndData);
//
//     SetPropW( hWnd, (LPCWSTR)MAKEINTATOM(atWndContext), NULL);
// }
//
// HTHEME GetNCCaptionTheme(HWND hWnd, DWORD style)
// {
//     PWND_DATA pwndData;
//
//     /* We only get the theme for the window class if the window has a caption */
//     if((style & WS_CAPTION) != WS_CAPTION)
//         return NULL;
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return NULL;
//
//     if (!(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//     {
//         if (pwndData->hthemeWindow)
//         {
//             CloseThemeData(pwndData->hthemeWindow);
//             pwndData->hthemeWindow = NULL;
//         }
//         return NULL;
//     }
//
//     /* If the theme data was not cached, open it now */
//     if (!pwndData->hthemeWindow)
//         pwndData->hthemeWindow = OpenThemeDataEx(hWnd, L"WINDOW", OTD_NONCLIENT);
//
//     return pwndData->hthemeWindow;
// }
//
// HTHEME GetNCScrollbarTheme(HWND hWnd, DWORD style)
// {
//     PWND_DATA pwndData;
//
//     /* We only get the theme for the scrollbar class if the window has a scrollbar */
//     if((style & (WS_HSCROLL|WS_VSCROLL)) == 0)
//         return NULL;
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return NULL;
//
//     if (!(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//     {
//         if (pwndData->hthemeScrollbar)
//         {
//             CloseThemeData(pwndData->hthemeScrollbar);
//             pwndData->hthemeScrollbar = NULL;
//         }
//         return NULL;
//     }
//
//     /* If the theme data was not cached, open it now */
//     if (!pwndData->hthemeScrollbar)
//         pwndData->hthemeScrollbar = OpenThemeDataEx(hWnd, L"SCROLLBAR", OTD_NONCLIENT);
//
//     return pwndData->hthemeScrollbar;
// }
//
// static BOOL __stdcall ThemeCleanupChildWndContext (HWND hWnd, LPARAM msg)
// {
//     ThemeDestroyWndData(hWnd);
//     return TRUE;
// }
//
// static BOOL __stdcall ThemeCleanupWndContext(HWND hWnd, LPARAM msg)
// {
//     if (hWnd == NULL)
//     {
//         EnumWindows (ThemeCleanupWndContext, 0);
//     }
//     else
//     {
//         ThemeDestroyWndData(hWnd);
//         EnumChildWindows (hWnd, ThemeCleanupChildWndContext, 0);
//     }
//
//     return TRUE;
// }
//
// void SetThemeRegion(HWND hWnd)
// {
//     HTHEME hTheme;
//     RECT rcWindow;
//     HRGN hrgn, hrgn1;
//     int CaptionHeight, iPart;
//     WINDOWINFO wi;
//
//     TRACE("SetThemeRegion %d\n", hWnd);
//
//     wi.cbSize = sizeof(wi);
//     GetWindowInfo(hWnd, &wi);
//
//     /* Get the caption part id */
//     if (wi.dwStyle & WS_MINIMIZE)
//         iPart = WP_MINCAPTION;
//     else if (wi.dwExStyle & WS_EX_TOOLWINDOW)
//         iPart = WP_SMALLCAPTION;
//     else if (wi.dwStyle & WS_MAXIMIZE)
//         iPart = WP_MAXCAPTION;
//     else
//         iPart = WP_CAPTION;
//
//     CaptionHeight = wi.cyWindowBorders;
//     CaptionHeight += GetSystemMetrics(wi.dwExStyle & WS_EX_TOOLWINDOW ? SM_CYSMCAPTION : SM_CYCAPTION );
//
//     GetWindowRect(hWnd, &rcWindow);
//     rcWindow.right -= rcWindow.left;
//     rcWindow.bottom = CaptionHeight;
//     rcWindow.top = 0;
//     rcWindow.left = 0;
//
//     hTheme = GetNCCaptionTheme(hWnd, wi.dwStyle);
//     GetThemeBackgroundRegion(hTheme, 0, iPart, FS_ACTIVE, &rcWindow, &hrgn);
//
//     GetWindowRect(hWnd, &rcWindow);
//     rcWindow.right -= rcWindow.left;
//     rcWindow.bottom -= rcWindow.top;
//     rcWindow.top = CaptionHeight;
//     rcWindow.left = 0;
//     hrgn1 = CreateRectRgnIndirect(&rcWindow);
//
//     CombineRgn(hrgn, hrgn, hrgn1, RGN_OR );
//
//     DeleteObject(hrgn1);
//
//     g_user32ApiHook.SetWindowRgn(hWnd, hrgn, TRUE);
// }
//
// int OnPostWinPosChanged(HWND hWnd, WINDOWPOS* pWinPos)
// {
//     PWND_DATA pwndData;
//     DWORD style;
//
//     /* We only proceed to change the window shape if it has a caption */
//     style = GetWindowLongW(hWnd, GWL_STYLE);
//     if((style & WS_CAPTION)!=WS_CAPTION)
//     {
//         /* Drop the theme region once the caption is gone, e.g. when going fullscreen */
//         pwndData = (PWND_DATA)GetPropW(hWnd, (LPCWSTR)MAKEINTATOM(atWndContext));
//         if (pwndData && pwndData->HasThemeRgn && !pwndData->UpdatingRgn)
//         {
//             pwndData->HasThemeRgn = FALSE;
//             /* Rebuild it once the caption returns, even without a size change */
//             pwndData->DirtyThemeRegion = TRUE;
//             pwndData->UpdatingRgn = TRUE;
//             g_user32ApiHook.SetWindowRgn(hWnd, 0, TRUE);
//             pwndData->UpdatingRgn = FALSE;
//         }
//         return 0;
//     }
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return 0;
//
//     /* Do not change the region of the window if its size wasn't changed */
//     if ((pWinPos->flags & SWP_NOSIZE) != 0 && pwndData->DirtyThemeRegion == FALSE)
//         return 0;
//
//     /* We don't touch the shape of the window if the application sets it on its own */
//     if (pwndData->HasAppDefinedRgn != FALSE)
//         return 0;
//
//     /* Calling SetWindowRgn will call SetWindowPos again so we need to avoid this recursion */
//     if (pwndData->UpdatingRgn != FALSE)
//         return 0;
//
//     if(!IsAppThemed() || !(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//     {
//         if(pwndData->HasThemeRgn)
//         {
//             pwndData->HasThemeRgn = FALSE;
//             g_user32ApiHook.SetWindowRgn(hWnd, 0, TRUE);
//         }
//         return 0;
//     }
//
//     pwndData->DirtyThemeRegion = FALSE;
//     pwndData->HasThemeRgn = TRUE;
//     pwndData->UpdatingRgn = TRUE;
//     SetThemeRegion(hWnd);
//     pwndData->UpdatingRgn = FALSE;
//
//      return 0;
//  }
//
// /**********************************************************************
//  *      Hook Functions
//  */
//
// static LRESULT __stdcall
// ThemeDefWindowProcW(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
// {
//     PWND_DATA pwndData;
//
//     pwndData = (PWND_DATA)GetPropW(hWnd, (LPCWSTR)MAKEINTATOM(atWndContext));
//
//     if(!IsAppThemed() ||
//        !(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) ||
//        (pwndData && pwndData->HasAppDefinedRgn))
//     {
//         return g_user32ApiHook.DefWindowProcW(hWnd,
//                                             Msg,
//                                             wParam,
//                                             lParam);
//     }
//
//     return ThemeWndProc(hWnd,
//                         Msg,
//                         wParam,
//                         lParam,
//                         g_user32ApiHook.DefWindowProcW);
// }
//
// static LRESULT __stdcall
// ThemeDefWindowProcA(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
// {
//     PWND_DATA pwndData;
//
//     pwndData = (PWND_DATA)GetPropW(hWnd, (LPCWSTR)MAKEINTATOM(atWndContext));
//
//     if(!IsAppThemed() ||
//        !(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT) ||
//        (pwndData && pwndData->HasAppDefinedRgn))
//     {
//         return g_user32ApiHook.DefWindowProcA(hWnd,
//                                             Msg,
//                                             wParam,
//                                             lParam);
//     }
//
//     return ThemeWndProc(hWnd,
//                         Msg,
//                         wParam,
//                         lParam,
//                         g_user32ApiHook.DefWindowProcA);
// }
//
// static LRESULT __stdcall
// ThemePreWindowProc(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam, ULONG_PTR ret,PDWORD unknown)
// {
//     switch(Msg)
//     {
//         case WM_CREATE:
//         case WM_STYLECHANGED:
//         case WM_SIZE:
//         case WM_WINDOWPOSCHANGED:
//         {
//             if(IsAppThemed() && (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//                 ThemeCalculateCaptionButtonsPos(hWnd, NULL);
//             break;
//         }
//         case WM_THEMECHANGED:
//         {
//             PWND_DATA pwndData = ThemeGetWndData(hWnd);
//
//             if (GetAncestor(hWnd, GA_PARENT) == GetDesktopWindow())
//                 UXTHEME_LoadTheme(TRUE);
//
//             if (pwndData == NULL)
//                 return 0;
//
//             if (pwndData->hTabBackgroundBrush != NULL)
//             {
//                 DeleteObject(pwndData->hTabBackgroundBrush);
//                 pwndData->hTabBackgroundBrush = NULL;
//             }
//
//             if (pwndData->hTabBackgroundBmp != NULL)
//             {
//                 DeleteObject(pwndData->hTabBackgroundBmp);
//                 pwndData->hTabBackgroundBmp = NULL;
//             }
//
//             if (pwndData->hthemeWindow)
//             {
//                 CloseThemeData(pwndData->hthemeWindow);
//                 pwndData->hthemeWindow = NULL;
//             }
//
//             if (pwndData->hthemeScrollbar)
//             {
//                 CloseThemeData(pwndData->hthemeScrollbar);
//                 pwndData->hthemeScrollbar = NULL;
//             }
//
//             if(IsAppThemed() && (GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//                 ThemeCalculateCaptionButtonsPos(hWnd, NULL);
//
//             pwndData->DirtyThemeRegion = TRUE;
//             break;
//         }
//         case WM_NCCREATE:
//         {
//             PWND_DATA pwndData = ThemeGetWndData(hWnd);
//             if (pwndData == NULL)
//                 return 0;
//             pwndData->DirtyThemeRegion = TRUE;
//         }
//     }
//
//     return 0;
// }
//
//
// static LRESULT __stdcall
// ThemePostWindowProc(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam, ULONG_PTR ret,PDWORD unknown)
// {
//     switch(Msg)
//     {
//         case WM_WINDOWPOSCHANGED:
//         {
//             return OnPostWinPosChanged(hWnd, (WINDOWPOS*)lParam);
//         }
//         case WM_NCDESTROY:
//         {
//             ThemeDestroyWndData(hWnd);
//             return 0;
//         }
//     }
//
//     return 0;
// }
//
// HRESULT GetDiaogTextureBrush(HTHEME theme, HWND hwnd, HDC hdc, HBRUSH* result, BOOL changeOrigin)
// {
//     PWND_DATA pwndData;
//
//     pwndData = ThemeGetWndData(hwnd);
//     if (pwndData == NULL)
//         return E_FAIL;
//
//     if (pwndData->hTabBackgroundBrush == NULL)
//     {
//         HBITMAP hbmp;
//         RECT dummy, bmpRect;
//         BOOL hasImageAlpha;
//         HRESULT hr;
//
//         hr = UXTHEME_LoadImage(theme, 0, TABP_BODY, 0, &dummy, FALSE, &hbmp, &bmpRect, &hasImageAlpha);
//         if (FAILED(hr))
//             return hr;
//
//         if (changeOrigin)
//         {
//             /* Unfortunately SetBrushOrgEx doesn't work at all */
//             RECT rcWindow, rcParent;
//             UINT y;
//             HDC hdcPattern, hdcHackPattern;
//             HBITMAP hbmpOld1, hbmpold2, hbmpHack;
//
//             GetWindowRect(hwnd, &rcWindow);
//             GetWindowRect(GetParent(hwnd), &rcParent);
//             y = (rcWindow.top - rcParent.top) % bmpRect.bottom;
//
//             hdcPattern = CreateCompatibleDC(hdc);
//             hbmpOld1 = (HBITMAP)SelectObject(hdcPattern, hbmp);
//
//             hdcHackPattern = CreateCompatibleDC(hdc);
//             hbmpHack = CreateCompatibleBitmap(hdc, bmpRect.right, bmpRect.bottom);
//             hbmpold2 = (HBITMAP)SelectObject(hdcHackPattern, hbmpHack);
//
//             BitBlt(hdcHackPattern, 0, 0, bmpRect.right, bmpRect.bottom - y, hdcPattern, 0, y, SRCCOPY);
//             BitBlt(hdcHackPattern, 0, bmpRect.bottom - y, bmpRect.right, y, hdcPattern, 0, 0, SRCCOPY);
//
//             hbmpold2 = (HBITMAP)SelectObject(hdcHackPattern, hbmpold2);
//             hbmpOld1 = (HBITMAP)SelectObject(hdcPattern, hbmpOld1);
//
//             DeleteDC(hdcPattern);
//             DeleteDC(hdcHackPattern);
//
//             /* Keep the handle of the bitmap we created so that it can be used later */
//             pwndData->hTabBackgroundBmp = hbmpHack;
//             hbmp = hbmpHack;
//         }
//
//         /* hbmp is cached so there is no need to free it */
//         pwndData->hTabBackgroundBrush = CreatePatternBrush(hbmp);
//     }
//
//     if (!pwndData->hTabBackgroundBrush)
//         return E_FAIL;
//
//     *result = pwndData->hTabBackgroundBrush;
//     return S_OK;
// }
//
// void HackFillStaticBg(HWND hwnd, HDC hdc, HBRUSH* result)
// {
//     RECT rcStatic;
//
//     GetClientRect(hwnd, &rcStatic);
//     FillRect(hdc, &rcStatic, *result);
//
//     SetBkMode (hdc, TRANSPARENT);
//     *result = GetStockObject (NULL_BRUSH);
// }
//
// static LRESULT __stdcall
// ThemeDlgPreWindowProc(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam, ULONG_PTR ret,PDWORD unknown)
// {
//     return 0;
// }
//
// static LRESULT __stdcall
// ThemeDlgPostWindowProc(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam, ULONG_PTR ret,PDWORD unknown)
// {
//     switch(Msg)
//     {
//         case WM_CTLCOLORDLG:
//         case WM_CTLCOLORBTN:
//         case WM_CTLCOLORSTATIC:
//         {
//             HWND hwndTarget = (HWND)lParam;
//             HDC hdc = (HDC)wParam;
//             HBRUSH* phbrush = (HBRUSH*)ret;
//             HTHEME hTheme;
//
//             if(!IsAppThemed() || !(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//                 break;
//
//             if (!IsThemeDialogTextureEnabled (hWnd))
//                 break;
//
//             hTheme = GetWindowTheme(hWnd);
//             if (!hTheme)
//                 hTheme = OpenThemeData(hWnd, L"TAB");
//
//             if (!hTheme)
//                 break;
//
//             GetDiaogTextureBrush(hTheme, hwndTarget, hdc, phbrush, Msg != WM_CTLCOLORDLG);
//
//             {
//                 WCHAR controlClass[32];
//                 GetClassNameW (hwndTarget, controlClass, sizeof(controlClass) / sizeof(controlClass[0]));
//
//                 /* This is a hack for the static class. Windows have a v6 static class just for this. */
//                 if (lstrcmpiW (controlClass, WC_STATICW) == 0)
//                     HackFillStaticBg(hwndTarget, hdc, phbrush);
//             }
//             SetBkMode( hdc, TRANSPARENT );
//             break;
//         }
//     }
//
//     return 0;
// }
//
// int WINAPI ThemeSetWindowRgn(HWND hWnd, HRGN hRgn, BOOL bRedraw)
// {
//     PWND_DATA pwndData = ThemeGetWndData(hWnd);
//     if(pwndData)
//     {
//         pwndData->HasAppDefinedRgn = TRUE;
//         pwndData->HasThemeRgn = FALSE;
//     }
//
//     return g_user32ApiHook.SetWindowRgn(hWnd, hRgn, bRedraw);
// }
//
// BOOL WINAPI ThemeGetScrollInfo(HWND hwnd, int fnBar, LPSCROLLINFO lpsi)
// {
//     PWND_DATA pwndData;
//     DWORD style;
//     BOOL ret;
//
//     /* Avoid creating a window context if it is not needed */
//     if(!IsAppThemed() || !(GetThemeAppProperties() & STAP_ALLOW_NONCLIENT))
//         goto dodefault;
//
//     style = GetWindowLongW(hwnd, GWL_STYLE);
//     if((style & (WS_HSCROLL|WS_VSCROLL))==0)
//         goto dodefault;
//
//     pwndData = ThemeGetWndData(hwnd);
//     if (pwndData == NULL)
//         goto dodefault;
//
//     /*
//      * Uxtheme needs to handle the tracking of the scrollbar itself
//      * This means than if an application needs to get the track position
//      * with GetScrollInfo, it will get wrong data. So uxtheme needs to
//      * hook it and set the correct tracking position itself
//      */
//     ret = g_user32ApiHook.GetScrollInfo(hwnd, fnBar, lpsi);
//     if ( lpsi &&
//         (lpsi->fMask & SIF_TRACKPOS) &&
//          pwndData->SCROLL_TrackingWin == hwnd &&
//          pwndData->SCROLL_TrackingBar == fnBar)
//     {
//         lpsi->nTrackPos = pwndData->SCROLL_TrackingVal;
//     }
//     return ret;
//
// dodefault:
//     return g_user32ApiHook.GetScrollInfo(hwnd, fnBar, lpsi);
// }
//
// INT WINAPI ThemeSetScrollInfo(HWND hWnd, int fnBar, LPCSCROLLINFO lpsi, BOOL bRedraw)
// {
//     PWND_DATA pwndData;
//     SCROLLINFO siout;
//     LPSCROLLINFO lpsiout = &siout;
//     BOOL IsThemed = FALSE;
//
//     pwndData = ThemeGetWndData(hWnd);
//
//     /* Default path passes the CALLER's struct. It used to jump past the copy
//      * below and hand user32 `siout` uninitialized. */
//     if (!pwndData)
//         return g_user32ApiHook.SetScrollInfo(hWnd, fnBar, lpsi, bRedraw);
//
//     if (pwndData->hthemeScrollbar)
//         IsThemed = TRUE;
//
//     memcpy(&siout, lpsi, sizeof(SCROLLINFO));
//     if (IsThemed)
//         siout.fMask |= SIF_THEMED;
//
//     return g_user32ApiHook.SetScrollInfo(hWnd, fnBar, lpsiout, bRedraw);
// }
//
// /**********************************************************************
//  *      Exports
//  */
//
// BOOL __stdcall
// ThemeInitApiHook(UAPIHK State, PUSERAPIHOOK puah)
// {
//     if (!puah || State != uahLoadInit)
//     {
//         UXTHEME_LoadTheme(FALSE);
//         ThemeCleanupWndContext(NULL, 0);
//         g_bThemeHooksActive = FALSE;
//         return TRUE;
//     }
//
//     g_bThemeHooksActive = TRUE;
//
//     /* Store the original functions from user32 */
//     g_user32ApiHook = *puah;
//
//     puah->DefWindowProcA = ThemeDefWindowProcA;
//     puah->DefWindowProcW = ThemeDefWindowProcW;
//     puah->PreWndProc = ThemePreWindowProc;
//     puah->PostWndProc = ThemePostWindowProc;
//     puah->PreDefDlgProc = ThemeDlgPreWindowProc;
//     puah->PostDefDlgProc = ThemeDlgPostWindowProc;
//     puah->DefWndProcArray.MsgBitArray  = gabDWPmessages;
//     puah->DefWndProcArray.Size = UAHOWP_MAX_SIZE;
//     puah->WndProcArray.MsgBitArray = gabMSGPmessages;
//     puah->WndProcArray.Size = UAHOWP_MAX_SIZE;
//     puah->DlgProcArray.MsgBitArray = gabDLGPmessages;
//     puah->DlgProcArray.Size = UAHOWP_MAX_SIZE;
//
//     puah->SetWindowRgn = ThemeSetWindowRgn;
//     puah->GetScrollInfo = ThemeGetScrollInfo;
//     puah->SetScrollInfo = ThemeSetScrollInfo;
//
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCPAINT);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCACTIVATE);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCMOUSEMOVE);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCMOUSELEAVE);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCHITTEST);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCLBUTTONDOWN);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCUAHDRAWCAPTION);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCUAHDRAWFRAME);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_SETTEXT);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_WINDOWPOSCHANGED);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_CONTEXTMENU);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_STYLECHANGED);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_SETICON);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_NCDESTROY);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_SYSCOMMAND);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_CTLCOLORMSGBOX);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_CTLCOLORBTN);
//     UAH_HOOK_MESSAGE(puah->DefWndProcArray, WM_CTLCOLORSTATIC);
//
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_CREATE);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_SETTINGCHANGE);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_DRAWITEM);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_MEASUREITEM);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_WINDOWPOSCHANGING);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_WINDOWPOSCHANGED);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_STYLECHANGING);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_STYLECHANGED);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_NCCREATE);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_NCDESTROY);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_NCPAINT);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_MENUCHAR);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_MDISETMENU);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_THEMECHANGED);
//     UAH_HOOK_MESSAGE(puah->WndProcArray, WM_UAHINIT);
//
//     puah->DlgProcArray.MsgBitArray = gabDLGPmessages;
//     puah->DlgProcArray.Size = UAHOWP_MAX_SIZE;
//
//     UAH_HOOK_MESSAGE(puah->DlgProcArray, WM_INITDIALOG);
//     UAH_HOOK_MESSAGE(puah->DlgProcArray, WM_CTLCOLORMSGBOX);
//     UAH_HOOK_MESSAGE(puah->DlgProcArray, WM_CTLCOLORBTN);
//     UAH_HOOK_MESSAGE(puah->DlgProcArray, WM_CTLCOLORDLG);
//     UAH_HOOK_MESSAGE(puah->DlgProcArray, WM_CTLCOLORSTATIC);
//     UAH_HOOK_MESSAGE(puah->DlgProcArray, WM_PRINTCLIENT);
//
//     UXTHEME_LoadTheme(TRUE);
//
//     return TRUE;
// }
//
// typedef BOOL (WINAPI * PREGISTER_UAH_WINXP)(HINSTANCE hInstance, USERAPIHOOKPROC CallbackFunc);
// typedef BOOL (WINAPI * PREGISTER_UUAH_WIN2003)(PUSERAPIHOOKINFO puah);
//
// BOOL WINAPI
// ThemeHooksInstall()
// {
//     PVOID lpFunc;
//     OSVERSIONINFO osvi;
//     BOOL ret;
//
//     lpFunc = GetProcAddress(GetModuleHandle("user32.dll"), "RegisterUserApiHook");
//
//     ZeroMemory(&osvi, sizeof(OSVERSIONINFO));
//     osvi.dwOSVersionInfoSize = sizeof(OSVERSIONINFO);
//     GetVersionEx(&osvi);
// #ifdef __REACTOS__
//     /* The calling form is our user32's, not the reported Windows version's: user32-rust's
//        RegisterUserApiHook takes the 2003 USERAPIHOOKINFO at every version. Picking it by
//        GetVersionEx left the hook uninstalled at any version but 5.2 (and under an XP
//        version-lie shim, called it with the XP form). */
//     osvi.dwMajorVersion = 5;
//     osvi.dwMinorVersion = 2;
// #endif
//
//     if ( osvi.dwMajorVersion == 5 && osvi.dwMinorVersion == 1)
//     {
//         PREGISTER_UAH_WINXP lpfuncxp = (PREGISTER_UAH_WINXP)lpFunc;
//         ret = lpfuncxp(hDllInst, ThemeInitApiHook);
//     }
//     else if ( osvi.dwMajorVersion == 5 && osvi.dwMinorVersion == 2)
//     {
//         PREGISTER_UUAH_WIN2003 lpfunc2003 = (PREGISTER_UUAH_WIN2003)lpFunc;
//         USERAPIHOOKINFO uah;
//
//         uah.m_size = sizeof(uah);
//         uah.m_dllname1 = L"uxtheme.dll";
//         uah.m_funname1 = L"ThemeInitApiHook";
//         uah.m_dllname2 = NULL;
//         uah.m_funname2 = NULL;
//
//         ret = lpfunc2003(&uah);
//     }
//     else
//     {
//         UNIMPLEMENTED;
//         ret = FALSE;
//     }
//
//     UXTHEME_broadcast_theme_changed (NULL, TRUE);
//
//     return ret;
// }
//
// BOOL WINAPI
// ThemeHooksRemove()
// {
//     BOOL ret;
//
//     ret = UnregisterUserApiHook();
//
//     UXTHEME_broadcast_theme_changed (NULL, FALSE);
//
//     return ret;
// }
//
// INT WINAPI ClassicSystemParametersInfoW(UINT uiAction, UINT uiParam, PVOID pvParam, UINT fWinIni)
// {
//     if (g_bThemeHooksActive)
//     {
//         return g_user32ApiHook.SystemParametersInfoW(uiAction, uiParam, pvParam, fWinIni);
//     }
//
//     return SystemParametersInfoW(uiAction, uiParam, pvParam, fWinIni);
// }
//
// INT WINAPI ClassicSystemParametersInfoA(UINT uiAction, UINT uiParam, PVOID pvParam, UINT fWinIni)
// {
//     if (g_bThemeHooksActive)
//     {
//         return g_user32ApiHook.SystemParametersInfoA(uiAction, uiParam, pvParam, fWinIni);
//     }
//
//     return SystemParametersInfoA(uiAction, uiParam, pvParam, fWinIni);
// }
//
// INT WINAPI ClassicGetSystemMetrics(int nIndex)
// {
//     if (g_bThemeHooksActive)
//     {
//         return g_user32ApiHook.GetSystemMetrics(nIndex);
//     }
//
//     return GetSystemMetrics(nIndex);
// }
//
// BOOL WINAPI ClassicAdjustWindowRectEx(LPRECT lpRect, DWORD dwStyle, BOOL bMenu, DWORD dwExStyle)
// {
//     if (g_bThemeHooksActive)
//     {
//         return g_user32ApiHook.AdjustWindowRectEx(lpRect, dwStyle, bMenu, dwExStyle);
//     }
//
//     return AdjustWindowRectEx(lpRect, dwStyle, bMenu, dwExStyle);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
