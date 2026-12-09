// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::uxtheme::draw::DrawThemeBackground;
use crate::uxtheme::draw::DrawThemeText;
use crate::uxtheme::draw::DrawThemeTextEx;
use crate::uxtheme::draw::GetThemePartSize;
use crate::uxtheme::metric::GetThemeSysColor;
use crate::uxtheme::metric::GetThemeSysColorBrush;
use crate::uxtheme::metric::GetThemeSysFont;
use crate::uxtheme::metric::GetThemeSysSize;
use crate::uxtheme::ncscrollbar::NC_TrackScrollBar;
use crate::uxtheme::ncscrollbar::ThemeDrawScrollBar;
use crate::uxtheme::ncscrollbar::ThemeDrawScrollBarEx;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_AC165C3A9DED: [u16; 24] = [
    0x0044u16, 0x0075, 0x006D, 0x006D, 0x0079, 0x0050, 0x0072, 0x0065, 0x0076, 0x0069,
    0x0065, 0x0077, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0043, 0x006C,
    0x0061, 0x0073, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_AC93A30F3CF3: [u16; 10] = [0x0053u16, 0x0043, 0x0052, 0x004F, 0x004C, 0x004C, 0x0042, 0x0041, 0x0052, 0x0000];
pub static RUSTCONV_WSTR_DDBF4DF411E1: [u16; 7] = [0x0057u16, 0x0049, 0x004E, 0x0044, 0x004F, 0x0057, 0x0000];
pub static RUSTCONV_WSTR_FFF8B798FDE6: [u16; 7] = [0x0042u16, 0x0055, 0x0054, 0x0054, 0x004F, 0x004E, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const NC_PREVIEW_MSGBOX_HALF_WIDTH: i32 = 75;
pub const NC_PREVIEW_MSGBOX_OFFSET_X: i32 = -29;
pub const NC_PREVIEW_MSGBOX_OFFSET_Y: i32 = 71;
unsafe extern "C" fn IsWindowActive(hWnd: HWND, ExStyle: DWORD) -> BOOL {
    let mut ret: BOOL;
    if ExStyle & WS_EX_MDICHILD != 0 {
        ret = IsChild(GetForegroundWindow(), hWnd);
        if ret != 0 {
            ret = (hWnd == SendMessageW(GetParent(hWnd), WM_MDIGETACTIVE, 0, 0) as HWND) as BOOL;
        }
    } else {
        ret = (GetForegroundWindow() == hWnd) as BOOL;
    }

    ret
}
#[no_mangle]
pub unsafe extern "C" fn IsScrollBarVisible(hWnd: HWND, hBar: INT) -> BOOL {
    let mut sbi: SCROLLBARINFO = SCROLLBARINFO {
        cbSize: core::mem::size_of::<SCROLLBARINFO>() as DWORD,
        ..core::mem::zeroed()
    };

    if GetScrollBarInfo(hWnd, hBar as LONG, &mut sbi) == 0 {
        return (FALSE) as BOOL;
    }

    return ((sbi.rgstate[0 as usize] & STATE_SYSTEM_OFFSCREEN) == 0) as BOOL;
}
unsafe extern "C" fn UserHasWindowEdge(mut Style: DWORD, mut ExStyle: DWORD) -> BOOL {
    if Style & WS_MINIMIZE as DWORD != 0 {
        return (TRUE) as BOOL;
    }
    if ExStyle & WS_EX_DLGMODALFRAME as DWORD != 0 {
        return (TRUE) as BOOL;
    }
    if ExStyle & WS_EX_STATICEDGE as DWORD != 0 {
        return (FALSE) as BOOL;
    }
    if Style & WS_THICKFRAME as DWORD != 0 {
        return (TRUE) as BOOL;
    }
    Style &= WS_CAPTION as DWORD;
    if Style == WS_DLGFRAME as DWORD || Style == WS_CAPTION as DWORD {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn UserGetWindowIcon(pcontext: PDRAW_CONTEXT) -> HICON {
    let mut hIcon: HICON = core::ptr::null_mut();

    SendMessageTimeout((*pcontext).hWnd, WM_GETICON as UINT, ICON_SMALL2 as WPARAM, 0 as LPARAM, SMTO_ABORTIFHUNG as UINT, 1000 as UINT, core::ptr::addr_of_mut!(hIcon) as PDWORD_PTR);

    if hIcon.is_null() {
        SendMessageTimeout((*pcontext).hWnd, WM_GETICON as UINT, ICON_SMALL as WPARAM, 0 as LPARAM, SMTO_ABORTIFHUNG as UINT, 1000 as UINT, core::ptr::addr_of_mut!(hIcon) as PDWORD_PTR);
    }

    if hIcon.is_null() {
        SendMessageTimeout((*pcontext).hWnd, WM_GETICON as UINT, ICON_BIG as WPARAM, 0 as LPARAM, SMTO_ABORTIFHUNG as UINT, 1000 as UINT, core::ptr::addr_of_mut!(hIcon) as PDWORD_PTR);
    }

    if hIcon.is_null() {
        hIcon = GetClassLongPtr((*pcontext).hWnd, GCLP_HICONSM as INT) as HICON;
    }

    if hIcon.is_null() {
        hIcon = GetClassLongPtr((*pcontext).hWnd, GCLP_HICON as INT) as HICON;
    }

    if hIcon.is_null() && ((*pcontext).wi.dwExStyle & WS_EX_DLGMODALFRAME as DWORD) == 0 {
        hIcon = LoadIconW(core::ptr::null_mut(), IDI_WINLOGO as LPCWSTR) as HICON;
    }

    hIcon
}
#[no_mangle]
pub unsafe extern "system" fn ThemeDrawCaptionText(
    pcontext: PDRAW_CONTEXT,
    pRect: *mut RECT,
    iPartId: ::core::ffi::c_int,
    iStateId: ::core::ffi::c_int,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut hFont: HFONT = core::ptr::null_mut();
    let mut oldFont: HGDIOBJ = core::ptr::null_mut();
    let mut logfont: LOGFONTW = core::mem::zeroed();
    let mut textColor: COLORREF;
    let mut oldTextColor: COLORREF;
    let mut align: ::core::ffi::c_int = (CA_LEFT) as i32;
    let mut drawStyles: ::core::ffi::c_int =
        (DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS) as i32;

    let mut buffer: [WCHAR; 50] = [0; 50];
    let mut pszText: *mut WCHAR = buffer.as_mut_ptr();
    let mut len: INT;

    len = InternalGetWindowText((*pcontext).hWnd, core::ptr::null_mut(), 0);
    if len == 0 {
        return S_OK;
    }

    len += 1;

    if (len as usize) > (ARRAYSIZE!(buffer) as usize) {
        pszText = HeapAlloc(
            GetProcessHeap(),
            0,
            (len as SIZE_T) * (core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if pszText.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    InternalGetWindowText((*pcontext).hWnd, pszText, len);

    hr = GetThemeSysFont((*pcontext).theme, (TMT_CAPTIONFONT) as i32, &mut logfont);
    if hr >= 0 {
        hFont = CreateFontIndirectW(&mut logfont);
    }

    if !hFont.is_null() {
        oldFont = SelectObject((*pcontext).hDC, hFont as HGDIOBJ);
    }

    textColor = GetThemeSysColor(
        (*pcontext).theme,
        if (*pcontext).Active != 0 {
            (COLOR_CAPTIONTEXT as i32)
        } else {
            (COLOR_INACTIVECAPTIONTEXT as i32)
        },
    );

    GetThemeEnumValue(
        (*pcontext).theme,
        iPartId,
        iStateId,
        (TMT_CONTENTALIGNMENT) as i32,
        &mut align,
    );
    if (align) as u32 == CA_CENTER {
        drawStyles |= (DT_CENTER as i32);
    } else if (align) as u32 == CA_RIGHT {
        drawStyles |= (DT_RIGHT as i32);
    }

    oldTextColor = SetTextColor((*pcontext).hDC, textColor);
    DrawThemeText(
        (*pcontext).theme,
        (*pcontext).hDC,
        iPartId,
        iStateId,
        pszText,
        len - 1,
        drawStyles as DWORD,
        0,
        pRect,
    );
    SetTextColor((*pcontext).hDC, oldTextColor);

    if !hFont.is_null() {
        SelectObject((*pcontext).hDC, oldFont);
        DeleteObject(hFont as HGDIOBJ);
    }
    if pszText != buffer.as_mut_ptr() {
        HeapFree(GetProcessHeap(), 0, pszText as PVOID);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ThemeInitDrawContext(pcontext: PDRAW_CONTEXT, hWnd: HWND, mut hRgn: HRGN) {
    (*pcontext).wi.cbSize = core::mem::size_of::<WINDOWINFO>() as DWORD;
    GetWindowInfo(hWnd, core::ptr::addr_of_mut!((*pcontext).wi));
    (*pcontext).hWnd = hWnd;
    (*pcontext).Active = IsWindowActive(hWnd, (*pcontext).wi.dwExStyle);
    (*pcontext).theme = GetNCCaptionTheme(hWnd, (*pcontext).wi.dwStyle);
    (*pcontext).scrolltheme = GetNCScrollbarTheme(hWnd, (*pcontext).wi.dwStyle);

    (*pcontext).CaptionHeight = (*pcontext).wi.cyWindowBorders as ::core::ffi::c_int;
    (*pcontext).CaptionHeight += GetSystemMetrics(
        if ((*pcontext).wi.dwExStyle & (WS_EX_TOOLWINDOW as DWORD)) != 0 {
            (SM_CYSMCAPTION as i32)
        } else {
            (SM_CYCAPTION as i32)
        },
    );

    if hRgn <= (1 as HRGN) {
        hRgn = CreateRectRgnIndirect(core::ptr::addr_of_mut!((*pcontext).wi.rcWindow) as LPCRECT);
    }
    (*pcontext).hRgn = hRgn;

    (*pcontext).hDC = GetDCEx(
        hWnd,
        hRgn,
        (DCX_WINDOW | DCX_INTERSECTRGN | DCX_USESTYLE | DCX_KEEPCLIPRGN) as DWORD,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ThemeCleanupDrawContext(pcontext: PDRAW_CONTEXT) {
    ReleaseDC((*pcontext).hWnd, (*pcontext).hDC);

    if !(*pcontext).hRgn.is_null() {
        DeleteObject((*pcontext).hRgn as HGDIOBJ);
    }
}
unsafe extern "C" fn ThemeStartBufferedPaint(pcontext: PDRAW_CONTEXT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int) {
    let mut hbmp: HBITMAP;
    (*pcontext).hDCScreen = (*pcontext).hDC;
    (*pcontext).hDC = CreateCompatibleDC((*pcontext).hDCScreen);
    hbmp = CreateCompatibleBitmap((*pcontext).hDCScreen, cx as INT, cy as INT);
    (*pcontext).hbmpOld = SelectObject((*pcontext).hDC, hbmp as HGDIOBJ) as HBITMAP;
}
unsafe extern "C" fn ThemeEndBufferedPaint(pcontext: PDRAW_CONTEXT, x: core::ffi::c_int, y: core::ffi::c_int, cx: core::ffi::c_int, cy: core::ffi::c_int) {
    let mut hbmp: HBITMAP;
    BitBlt((*pcontext).hDCScreen, 0 as INT, 0 as INT, cx as INT, cy as INT, (*pcontext).hDC, x as INT, y as INT, SRCCOPY as DWORD);
    hbmp = SelectObject((*pcontext).hDC, (*pcontext).hbmpOld as HGDIOBJ) as HBITMAP;
    DeleteObject((*pcontext).hDC as HGDIOBJ);
    DeleteObject(hbmp as HGDIOBJ);
    (*pcontext).hDC = (*pcontext).hDCScreen;
}
unsafe extern "C" fn ThemeCalculateCaptionButtonsPosEx(
    wi: *mut WINDOWINFO,
    hWnd: HWND,
    mut htheme: HTHEME,
    buttonHeight: INT,
) {
    let mut pwndData: PWND_DATA;
    let mut style: DWORD;
    let mut captionBtnWidth: INT;
    let mut captionBtnHeight: INT;
    let mut iPartId: INT;
    let mut i: INT;
    let mut rcCurrent: RECT = core::mem::zeroed();
    let mut ButtonSize: SIZE = core::mem::zeroed();

    style = GetWindowLongW(hWnd, GWL_STYLE) as DWORD;
    if (style & (WS_CAPTION | WS_SYSMENU) as DWORD)
        != (WS_CAPTION | WS_SYSMENU) as DWORD
    {
        return;
    }

    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return;
    }

    if htheme.is_null() {
        htheme = GetNCCaptionTheme(hWnd, style);
        if htheme.is_null() {
            return;
        }
    }

    rcCurrent.left = 0 as LONG;
    rcCurrent.top = rcCurrent.left;
    rcCurrent.right = (*wi).rcWindow.right - (*wi).rcWindow.left;
    rcCurrent.bottom = (*wi).rcWindow.bottom - (*wi).rcWindow.top;

    InflateRect(
        &mut rcCurrent,
        -((*wi).cyWindowBorders as INT) - (BUTTON_GAP_SIZE as i32),
        -((*wi).cyWindowBorders as INT) - (BUTTON_GAP_SIZE as i32),
    );

    iPartId = if ((*wi).dwExStyle & (WS_EX_TOOLWINDOW as DWORD)) != 0 {
        WP_SMALLCLOSEBUTTON
    } else {
        WP_CLOSEBUTTON
    } as INT;

    GetThemePartSize(
        htheme,
        core::ptr::null_mut(),
        iPartId,
        0,
        core::ptr::null_mut(),
        TS_MIN,
        &mut ButtonSize,
    );

    captionBtnWidth = MulDiv(ButtonSize.cx, buttonHeight, ButtonSize.cy) as INT;

    captionBtnHeight = buttonHeight - 4;
    captionBtnWidth -= 4;

    i = (CLOSEBUTTON) as INT;
    while ((i) as u32) <= HELPBUTTON {
        SetRect(
            (core::ptr::addr_of_mut!((*pwndData).rcCaptionButtons) as *mut RECT).offset(i as isize)
                as LPRECT,
            rcCurrent.right - captionBtnWidth,
            rcCurrent.top,
            rcCurrent.right,
            rcCurrent.top + captionBtnHeight,
        );

        rcCurrent.right -= captionBtnWidth + (BUTTON_GAP_SIZE as INT);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ThemeCalculateCaptionButtonsPos(hWnd: HWND, htheme: HTHEME) {
    let mut btnHeight: INT;
    let mut wi: WINDOWINFO = core::mem::zeroed();
    wi.cbSize = core::mem::size_of::<WINDOWINFO>() as DWORD;

    if GetWindowInfo(hWnd, &raw mut wi) == 0 {
        return;
    }
    btnHeight = GetSystemMetrics(if wi.dwExStyle & WS_EX_TOOLWINDOW != 0 {
        (SM_CYSMSIZE as i32)
    } else {
        (SM_CYSIZE as i32)
    }) as INT;

    ThemeCalculateCaptionButtonsPosEx(&raw mut wi, hWnd, htheme, btnHeight);
}
unsafe extern "C" fn ThemeDrawCaptionButton(
    pcontext: PDRAW_CONTEXT,
    prcCurrent: *mut RECT,
    buttonId: CAPTIONBUTTON,
    mut iStateId: INT,
) {
    let mut iPartId: INT;
    let mut SysMenu: HMENU;
    let mut MenuState: UINT;
    let pwndData: PWND_DATA = ThemeGetWndData((*pcontext).hWnd);
    if pwndData.is_null() {
        return;
    }

    match buttonId {
        CLOSEBUTTON => {
            SysMenu = GetSystemMenu((*pcontext).hWnd, (FALSE) as BOOL);
            MenuState = GetMenuState(SysMenu, SC_CLOSE, MF_BYCOMMAND);
            if (*pcontext).wi.dwStyle & WS_SYSMENU == 0
                || MenuState & (MF_GRAYED | MF_DISABLED) != 0
                || GetClassLongPtrW((*pcontext).hWnd, GCL_STYLE) & (CS_NOCLOSE as ULONG_PTR) != 0
            {
                iStateId = if (*pcontext).Active != 0 {
                    (BUTTON_DISABLED) as i32
                } else {
                    (BUTTON_INACTIVE_DISABLED) as i32
                };
            }

            iPartId = if (*pcontext).wi.dwExStyle & WS_EX_TOOLWINDOW != 0 {
                (WP_SMALLCLOSEBUTTON) as i32
            } else {
                (WP_CLOSEBUTTON) as i32
            };
        }
        MAXBUTTON => {
            if (*pcontext).wi.dwStyle & WS_MAXIMIZEBOX == 0 {
                if (*pcontext).wi.dwStyle & WS_MINIMIZEBOX == 0 {
                    return;
                } else {
                    iStateId = if (*pcontext).Active != 0 {
                        (BUTTON_DISABLED) as i32
                    } else {
                        (BUTTON_INACTIVE_DISABLED) as i32
                    };
                }
            }

            iPartId = if (*pcontext).wi.dwStyle & WS_MAXIMIZE != 0 {
                (WP_RESTOREBUTTON) as i32
            } else {
                (WP_MAXBUTTON) as i32
            };
        }
        MINBUTTON => {
            if (*pcontext).wi.dwStyle & WS_MINIMIZEBOX == 0 {
                if (*pcontext).wi.dwStyle & WS_MAXIMIZEBOX == 0 {
                    return;
                } else {
                    iStateId = if (*pcontext).Active != 0 {
                        (BUTTON_DISABLED) as i32
                    } else {
                        (BUTTON_INACTIVE_DISABLED) as i32
                    };
                }
            }

            iPartId = if (*pcontext).wi.dwStyle & WS_MINIMIZE != 0 {
                (WP_RESTOREBUTTON) as i32
            } else {
                (WP_MINBUTTON) as i32
            };
        }
        _ => {
            return;
        }
    }

    if !prcCurrent.is_null() {
        (*prcCurrent).right = (*pwndData).rcCaptionButtons[buttonId as usize].left;
    }

    DrawThemeBackground(
        (*pcontext).theme,
        (*pcontext).hDC,
        iPartId,
        iStateId,
        core::ptr::addr_of_mut!((*pwndData).rcCaptionButtons[buttonId as usize]),
        core::ptr::null_mut(),
    );
}
unsafe extern "C" fn ThemeGetButtonState(htCurrect: DWORD, htHot: DWORD, htDown: DWORD, Active: BOOL) -> DWORD {
    if htHot == htCurrect {
        return (if Active != 0 { BUTTON_HOT } else { BUTTON_INACTIVE_HOT }) as DWORD;
    }
    if htDown == htCurrect {
        return (if Active != 0 { BUTTON_PRESSED } else { BUTTON_INACTIVE_PRESSED }) as DWORD;
    }

    (if Active != 0 { BUTTON_NORMAL } else { BUTTON_INACTIVE }) as DWORD
}
unsafe extern "C" fn ThemeDrawCaptionButtons(pcontext: PDRAW_CONTEXT, htHot: DWORD, htDown: DWORD) {
    ThemeDrawCaptionButton(
        pcontext,
        core::ptr::null_mut(),
        CLOSEBUTTON,
        ThemeGetButtonState(HTCLOSE as DWORD, htHot, htDown, (*pcontext).Active) as INT,
    );
    ThemeDrawCaptionButton(
        pcontext,
        core::ptr::null_mut(),
        MAXBUTTON,
        ThemeGetButtonState(HTMAXBUTTON as DWORD, htHot, htDown, (*pcontext).Active) as INT,
    );
    ThemeDrawCaptionButton(
        pcontext,
        core::ptr::null_mut(),
        MINBUTTON,
        ThemeGetButtonState(HTMINBUTTON as DWORD, htHot, htDown, (*pcontext).Active) as INT,
    );
    ThemeDrawCaptionButton(
        pcontext,
        core::ptr::null_mut(),
        HELPBUTTON,
        ThemeGetButtonState(HTHELP as DWORD, htHot, htDown, (*pcontext).Active) as INT,
    );
}
unsafe extern "C" fn ThemeDrawCaption(pcontext: PDRAW_CONTEXT, prcCurrent: *mut RECT) {
    let mut rcPart: RECT = core::mem::zeroed();
    let mut iPart: ::core::ffi::c_int;
    let mut iState: ::core::ffi::c_int;
    let mut hIcon: HICON;

    if ((*pcontext).wi.dwStyle & (WS_SYSMENU as DWORD)) != 0
        && ((*pcontext).wi.dwExStyle & (WS_EX_TOOLWINDOW as DWORD)) == 0
    {
        hIcon = UserGetWindowIcon(pcontext);
    } else {
        hIcon = core::ptr::null_mut();
    }

    if ((*pcontext).wi.dwStyle & (WS_MINIMIZE as DWORD)) != 0 {
        iPart = WP_MINCAPTION as ::core::ffi::c_int;
    } else if ((*pcontext).wi.dwExStyle & (WS_EX_TOOLWINDOW as DWORD)) != 0 {
        iPart = WP_SMALLCAPTION as ::core::ffi::c_int;
    } else if ((*pcontext).wi.dwStyle & (WS_MAXIMIZE as DWORD)) != 0 {
        iPart = WP_MAXCAPTION as ::core::ffi::c_int;
    } else {
        iPart = WP_CAPTION as ::core::ffi::c_int;
    }

    iState = if (*pcontext).Active != 0 {
        FS_ACTIVE as ::core::ffi::c_int
    } else {
        FS_INACTIVE as ::core::ffi::c_int
    };

    rcPart = *prcCurrent;
    rcPart.bottom = (rcPart.top as ::core::ffi::c_int + (*pcontext).CaptionHeight as ::core::ffi::c_int) as LONG;
    (*prcCurrent).top = rcPart.bottom;
    DrawThemeBackground(
        (*pcontext).theme,
        (*pcontext).hDC,
        iPart,
        iState,
        core::ptr::addr_of_mut!(rcPart),
        core::ptr::null(),
    );

    InflateRect(
        core::ptr::addr_of_mut!(rcPart),
        -((*pcontext).wi.cyWindowBorders as ::core::ffi::c_int) - BUTTON_GAP_SIZE as ::core::ffi::c_int,
        -((*pcontext).wi.cyWindowBorders as ::core::ffi::c_int) - BUTTON_GAP_SIZE as ::core::ffi::c_int,
    );

    if ((*pcontext).wi.dwStyle & (WS_SYSMENU as DWORD)) != 0 {
        iState = if (*pcontext).Active != 0 {
            BUTTON_NORMAL as ::core::ffi::c_int
        } else {
            BUTTON_INACTIVE as ::core::ffi::c_int
        };

        ThemeDrawCaptionButton(pcontext, core::ptr::addr_of_mut!(rcPart), CLOSEBUTTON, iState as INT);
        ThemeDrawCaptionButton(pcontext, core::ptr::addr_of_mut!(rcPart), MAXBUTTON, iState as INT);
        ThemeDrawCaptionButton(pcontext, core::ptr::addr_of_mut!(rcPart), MINBUTTON, iState as INT);
        ThemeDrawCaptionButton(pcontext, core::ptr::addr_of_mut!(rcPart), HELPBUTTON, iState as INT);
    }

    rcPart.top += 3 as LONG;

    if !hIcon.is_null() {
        let IconHeight: ::core::ffi::c_int = GetSystemMetrics((SM_CYSMICON as i32));
        let IconWidth: ::core::ffi::c_int = GetSystemMetrics((SM_CXSMICON as i32));
        DrawIconEx(
            (*pcontext).hDC,
            rcPart.left,
            rcPart.top,
            hIcon,
            IconWidth,
            IconHeight,
            0 as UINT,
            core::ptr::null_mut(),
            DI_NORMAL as UINT,
        );
        rcPart.left += IconWidth + 4 as LONG;
    }

    rcPart.right -= 4 as LONG;

    ThemeDrawCaptionText(pcontext, core::ptr::addr_of_mut!(rcPart), iPart, iState);
}
unsafe extern "C" fn ThemeDrawBorders(pcontext: PDRAW_CONTEXT, prcCurrent: *mut RECT) {
    let mut rcPart: RECT = core::mem::zeroed();
    let iState: core::ffi::c_int = if (*pcontext).Active != 0 { (FS_ACTIVE) as i32 } else { (FS_INACTIVE) as i32 };

    /* Draw the bottom border */
    rcPart = *prcCurrent;
    rcPart.top = rcPart.bottom - ((*pcontext).wi.cyWindowBorders) as i32;
    (*prcCurrent).bottom = rcPart.top;
    DrawThemeBackground((*pcontext).theme, (*pcontext).hDC, (WP_FRAMEBOTTOM) as i32, iState, &mut rcPart, core::ptr::null_mut());

    /* Draw the left border */
    rcPart = *prcCurrent;
    rcPart.right = rcPart.left + ((*pcontext).wi.cxWindowBorders) as i32;
    (*prcCurrent).left = rcPart.right;
    DrawThemeBackground((*pcontext).theme, (*pcontext).hDC, (WP_FRAMELEFT) as i32, iState, &mut rcPart, core::ptr::null_mut());

    /* Draw the right border */
    rcPart = *prcCurrent;
    rcPart.left = rcPart.right - ((*pcontext).wi.cxWindowBorders) as i32;
    (*prcCurrent).right = rcPart.left;
    DrawThemeBackground((*pcontext).theme, (*pcontext).hDC, (WP_FRAMERIGHT) as i32, iState, &mut rcPart, core::ptr::null_mut());
}
unsafe extern "C" fn DrawClassicFrame(context: PDRAW_CONTEXT, prcCurrent: *mut RECT) {
    if UserHasWindowEdge((*context).wi.dwStyle, (*context).wi.dwExStyle) != 0 {
        DrawEdge(
            (*context).hDC,
            prcCurrent as LPRECT,
            EDGE_RAISED as UINT,
            (BF_RECT | BF_ADJUST) as UINT,
        );
    } else if (*context).wi.dwExStyle & WS_EX_STATICEDGE as DWORD != 0 {
        DrawEdge(
            (*context).hDC,
            prcCurrent as LPRECT,
            BDR_SUNKENINNER as UINT,
            (BF_RECT | BF_ADJUST | BF_FLAT) as UINT,
        );
    }

    if ((*context).wi.dwStyle & WS_THICKFRAME as DWORD != 0)
        && ((*context).wi.dwStyle & WS_MINIMIZE as DWORD == 0)
    {
        let Width: INT = ((GetSystemMetrics((SM_CXFRAME as i32)) as INT
            - GetSystemMetrics((SM_CXDLGFRAME as i32)) as INT)
            * GetSystemMetrics((SM_CXBORDER as i32)) as INT) as INT;
        let Height: INT = ((GetSystemMetrics((SM_CYFRAME as i32)) as INT
            - GetSystemMetrics((SM_CYDLGFRAME as i32)) as INT)
            * GetSystemMetrics((SM_CYBORDER as i32)) as INT) as INT;

        SelectObject(
            (*context).hDC,
            GetSysColorBrush(if (*context).Active != 0 {
                (COLOR_ACTIVEBORDER as i32)
            } else {
                (COLOR_INACTIVEBORDER as i32)
            }) as HGDIOBJ,
        );

        PatBlt(
            (*context).hDC,
            (*prcCurrent).left as ::core::ffi::c_int,
            (*prcCurrent).top as ::core::ffi::c_int,
            (*prcCurrent).right as ::core::ffi::c_int - (*prcCurrent).left as ::core::ffi::c_int,
            Height as ::core::ffi::c_int,
            PATCOPY as DWORD,
        );
        PatBlt(
            (*context).hDC,
            (*prcCurrent).left as ::core::ffi::c_int,
            (*prcCurrent).top as ::core::ffi::c_int,
            Width as ::core::ffi::c_int,
            (*prcCurrent).bottom as ::core::ffi::c_int - (*prcCurrent).top as ::core::ffi::c_int,
            PATCOPY as DWORD,
        );
        PatBlt(
            (*context).hDC,
            (*prcCurrent).left as ::core::ffi::c_int,
            (*prcCurrent).bottom as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
            (*prcCurrent).right as ::core::ffi::c_int - (*prcCurrent).left as ::core::ffi::c_int,
            -(Height as ::core::ffi::c_int),
            PATCOPY as DWORD,
        );
        PatBlt(
            (*context).hDC,
            (*prcCurrent).right as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
            (*prcCurrent).top as ::core::ffi::c_int,
            -(Width as ::core::ffi::c_int),
            (*prcCurrent).bottom as ::core::ffi::c_int - (*prcCurrent).top as ::core::ffi::c_int,
            PATCOPY as DWORD,
        );

        InflateRect(
            prcCurrent as LPRECT,
            -(Width as ::core::ffi::c_int),
            -(Height as ::core::ffi::c_int),
        );
    }

    if (*context).wi.dwStyle & (WS_DLGFRAME | WS_BORDER) as DWORD != 0
        || (*context).wi.dwExStyle & WS_EX_DLGMODALFRAME as DWORD != 0
    {
        let Width: INT = GetSystemMetrics((SM_CXBORDER as i32)) as INT;
        let Height: INT = GetSystemMetrics((SM_CYBORDER as i32)) as INT;

        SelectObject(
            (*context).hDC,
            GetSysColorBrush(
                if (*context).wi.dwExStyle & (WS_EX_DLGMODALFRAME | WS_EX_CLIENTEDGE) as DWORD != 0 {
                    (COLOR_3DFACE as i32)
                } else if (*context).wi.dwExStyle & WS_EX_STATICEDGE as DWORD != 0 {
                    (COLOR_WINDOWFRAME as i32)
                } else if (*context).wi.dwStyle & (WS_DLGFRAME | WS_THICKFRAME) as DWORD != 0 {
                    (COLOR_3DFACE as i32)
                } else {
                    (COLOR_WINDOWFRAME as i32)
                },
            ) as HGDIOBJ,
        );

        PatBlt(
            (*context).hDC,
            (*prcCurrent).left as ::core::ffi::c_int,
            (*prcCurrent).top as ::core::ffi::c_int,
            (*prcCurrent).right as ::core::ffi::c_int - (*prcCurrent).left as ::core::ffi::c_int,
            Height as ::core::ffi::c_int,
            PATCOPY as DWORD,
        );
        PatBlt(
            (*context).hDC,
            (*prcCurrent).left as ::core::ffi::c_int,
            (*prcCurrent).top as ::core::ffi::c_int,
            Width as ::core::ffi::c_int,
            (*prcCurrent).bottom as ::core::ffi::c_int - (*prcCurrent).top as ::core::ffi::c_int,
            PATCOPY as DWORD,
        );
        PatBlt(
            (*context).hDC,
            (*prcCurrent).left as ::core::ffi::c_int,
            (*prcCurrent).bottom as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
            (*prcCurrent).right as ::core::ffi::c_int - (*prcCurrent).left as ::core::ffi::c_int,
            -(Height as ::core::ffi::c_int),
            PATCOPY as DWORD,
        );
        PatBlt(
            (*context).hDC,
            (*prcCurrent).right as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
            (*prcCurrent).top as ::core::ffi::c_int,
            -(Width as ::core::ffi::c_int),
            (*prcCurrent).bottom as ::core::ffi::c_int - (*prcCurrent).top as ::core::ffi::c_int,
            PATCOPY as DWORD,
        );

        InflateRect(
            prcCurrent as LPRECT,
            -(Width as ::core::ffi::c_int),
            -(Height as ::core::ffi::c_int),
        );
    }
}
unsafe extern "C" fn ThemeDrawMenuBar(pcontext: PDRAW_CONTEXT, prcCurrent: *mut RECT) {
    (*prcCurrent).top += PaintMenuBar(
        (*pcontext).hWnd,
        (*pcontext).hDC,
        (*pcontext).wi.cxWindowBorders as ULONG,
        (*pcontext).wi.cxWindowBorders as ULONG,
        (*prcCurrent).top as ULONG,
        (*pcontext).Active,
    ) as core::ffi::c_int;
}
unsafe extern "C" fn ThemeDrawScrollBarsGrip(pcontext: PDRAW_CONTEXT, prcCurrent: *mut RECT) {
    let mut rcPart: RECT = *prcCurrent;
    let mut hwndParent: HWND = core::ptr::null_mut();
    let mut ParentClientRect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut ParentStyle: DWORD = 0;

    if ((*pcontext).wi.dwExStyle & WS_EX_LEFTSCROLLBAR) != 0 {
        rcPart.right = (rcPart.left as core::ffi::c_int
            + GetSystemMetrics((SM_CXVSCROLL as i32))) as LONG;
    } else {
        rcPart.left = (rcPart.right as core::ffi::c_int
            - GetSystemMetrics((SM_CXVSCROLL as i32))) as LONG;
    }

    rcPart.top = (rcPart.bottom as core::ffi::c_int
        - GetSystemMetrics((SM_CYHSCROLL as i32))) as LONG;

    FillRect(
        (*pcontext).hDC,
        core::ptr::addr_of_mut!(rcPart) as LPCRECT,
        GetSysColorBrush((COLOR_BTNFACE as i32)),
    );

    hwndParent = GetParent((*pcontext).hWnd);
    GetClientRect(hwndParent, core::ptr::addr_of_mut!(ParentClientRect));
    ParentStyle = GetWindowLongW(hwndParent, GWL_STYLE) as DWORD;

    if ((*pcontext).wi.dwStyle & WS_CHILD as DWORD) == 0
        && ((*pcontext).wi.dwStyle & WS_THICKFRAME as DWORD) != 0
        && ((*pcontext).wi.dwStyle & WS_MAXIMIZE as DWORD) == 0
        || ((*pcontext).wi.dwStyle & WS_CHILD as DWORD) != 0
            && (ParentStyle & WS_THICKFRAME as DWORD) != 0
            && (ParentStyle & WS_MAXIMIZE as DWORD) == 0
            && ((*pcontext).wi.rcWindow.right - (*pcontext).wi.rcWindow.left
                == ParentClientRect.right)
            && ((*pcontext).wi.rcWindow.bottom - (*pcontext).wi.rcWindow.top
                == ParentClientRect.bottom)
    {
        let mut iState: core::ffi::c_int;
        if ((*pcontext).wi.dwExStyle & WS_EX_LEFTSCROLLBAR) != 0 {
            iState = ((*pcontext).wi.dwExStyle & WS_EX_LEFTSCROLLBAR) as core::ffi::c_int;
        } else {
            iState = SZB_RIGHTALIGN as core::ffi::c_int;
        }
        DrawThemeBackground(
            (*pcontext).scrolltheme,
            (*pcontext).hDC,
            SBP_SIZEBOX as core::ffi::c_int,
            iState,
            core::ptr::addr_of_mut!(rcPart),
            core::ptr::null(),
        );
    }
}
unsafe extern "C" fn ThemePaintWindow(pcontext: PDRAW_CONTEXT, prcCurrent: *mut RECT, bDoDoubleBuffering: BOOL) {
    if ((*pcontext).wi.dwStyle & WS_VISIBLE) == 0 {
        return;
    }

    if ((*pcontext).wi.dwStyle & WS_CAPTION) == WS_CAPTION {
        if bDoDoubleBuffering != 0 {
            ThemeStartBufferedPaint(pcontext, (*prcCurrent).right as core::ffi::c_int, (*pcontext).CaptionHeight);
        }
        ThemeDrawCaption(pcontext, prcCurrent);
        if bDoDoubleBuffering != 0 {
            ThemeEndBufferedPaint(pcontext, 0, 0, (*prcCurrent).right as core::ffi::c_int, (*pcontext).CaptionHeight);
        }
        ThemeDrawBorders(pcontext, prcCurrent);
    } else {
        DrawClassicFrame(pcontext, prcCurrent);
    }

    if ((*pcontext).wi.dwStyle & WS_MINIMIZE) != 0 {
        return;
    }

    if HAS_MENU!((*pcontext).hWnd, (*pcontext).wi.dwStyle) != 0 {
        ThemeDrawMenuBar(pcontext, prcCurrent);
    }

    if ((*pcontext).wi.dwExStyle & WS_EX_CLIENTEDGE) != 0 {
        DrawEdge((*pcontext).hDC, prcCurrent, EDGE_SUNKEN, BF_RECT | BF_ADJUST);
    }

    if ((*pcontext).wi.dwStyle & WS_HSCROLL) != 0 && IsScrollBarVisible((*pcontext).hWnd, OBJID_HSCROLL) != 0 {
        ThemeDrawScrollBar(pcontext, (SB_HORZ) as INT, core::ptr::null_mut());
    }

    if ((*pcontext).wi.dwStyle & WS_VSCROLL) != 0 && IsScrollBarVisible((*pcontext).hWnd, OBJID_VSCROLL) != 0 {
        ThemeDrawScrollBar(pcontext, (SB_VERT) as INT, core::ptr::null_mut());
    }

    if ((*pcontext).wi.dwStyle & (WS_HSCROLL | WS_VSCROLL)) == (WS_HSCROLL | WS_VSCROLL)
        && IsScrollBarVisible((*pcontext).hWnd, OBJID_HSCROLL) != 0
        && IsScrollBarVisible((*pcontext).hWnd, OBJID_VSCROLL) != 0
    {
        ThemeDrawScrollBarsGrip(pcontext, prcCurrent);
    }
}
unsafe extern "C" fn ThemeHandleNCPaint(hWnd: HWND, hRgn: HRGN) -> LRESULT {
    let mut context: DRAW_CONTEXT = core::mem::zeroed();
    let mut rcCurrent: RECT = core::mem::zeroed();
    ThemeInitDrawContext(&raw mut context, hWnd, hRgn);
    rcCurrent = context.wi.rcWindow;
    OffsetRect(&raw mut rcCurrent, -context.wi.rcWindow.left, -context.wi.rcWindow.top);
    ThemePaintWindow(&raw mut context, &raw mut rcCurrent, (TRUE) as BOOL);
    ThemeCleanupDrawContext(&raw mut context);
    return 0;
}
unsafe extern "C" fn ThemeHandleNcMouseMove(hWnd: HWND, ht: DWORD, pt: *mut POINT) -> LRESULT {
    let mut context: DRAW_CONTEXT = core::mem::zeroed();
    let mut tme: TRACKMOUSEEVENT = core::mem::zeroed();
    let mut style: DWORD;
    let mut pwndData: PWND_DATA;

    style = GetWindowLongW(hWnd, GWL_STYLE) as DWORD;
    if (style & (WS_CAPTION | WS_HSCROLL | WS_VSCROLL)) == 0 {
        return 0;
    }

    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return 0;
    }

    tme.cbSize = core::mem::size_of::<TRACKMOUSEEVENT>() as DWORD;
    tme.dwFlags = TME_QUERY as DWORD;
    tme.hwndTrack = hWnd;
    TrackMouseEvent(&raw mut tme);
    if tme.dwFlags != (TME_LEAVE | TME_NONCLIENT) as DWORD {
        tme.hwndTrack = hWnd;
        tme.dwFlags = (TME_LEAVE | TME_NONCLIENT) as DWORD;
        TrackMouseEvent(&raw mut tme);
    }

    ThemeInitDrawContext(&raw mut context, hWnd, core::ptr::null_mut());
    if context.wi.dwStyle & WS_SYSMENU as DWORD != 0 {
        if HT_ISBUTTON!(ht) || HT_ISBUTTON!((*pwndData).lastHitTest as DWORD) {
            ThemeDrawCaptionButtons(&raw mut context, ht, 0);
        }
    }

    if context.wi.dwStyle & WS_HSCROLL as DWORD != 0 {
        if ht == HTHSCROLL as DWORD || (*pwndData).lastHitTest == HTHSCROLL as UINT {
            ThemeDrawScrollBar(
                &raw mut context,
                (SB_HORZ) as INT,
                if ht == HTHSCROLL as DWORD { pt } else { core::ptr::null_mut() },
            );
        }
    }

    if context.wi.dwStyle & WS_VSCROLL as DWORD != 0 {
        if ht == HTVSCROLL as DWORD || (*pwndData).lastHitTest == HTVSCROLL as UINT {
            ThemeDrawScrollBar(
                &raw mut context,
                (SB_VERT) as INT,
                if ht == HTVSCROLL as DWORD { pt } else { core::ptr::null_mut() },
            );
        }
    }
    ThemeCleanupDrawContext(&raw mut context);

    (*pwndData).lastHitTest = ht as UINT;

    0
}
unsafe extern "C" fn ThemeHandleNcMouseLeave(hWnd: HWND) -> LRESULT {
    let mut context: DRAW_CONTEXT = core::mem::zeroed();
    let mut style: DWORD;
    let mut pwndData: PWND_DATA;

    style = GetWindowLongW(hWnd, GWL_STYLE) as DWORD;
    if style & (WS_CAPTION | WS_HSCROLL | WS_VSCROLL) as DWORD == 0 as DWORD {
        return 0 as LRESULT;
    }

    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return 0 as LRESULT;
    }

    ThemeInitDrawContext(&raw mut context, hWnd, core::ptr::null_mut());
    if context.wi.dwStyle & WS_SYSMENU as DWORD != 0
        && HT_ISBUTTON!((*pwndData).lastHitTest)
    {
        ThemeDrawCaptionButtons(&raw mut context, 0 as DWORD, 0 as DWORD);
    }

    if context.wi.dwStyle & WS_HSCROLL as DWORD != 0
        && (*pwndData).lastHitTest == HTHSCROLL as UINT
    {
        ThemeDrawScrollBar(&raw mut context, (SB_HORZ) as INT, core::ptr::null_mut());
    }

    if context.wi.dwStyle & WS_VSCROLL as DWORD != 0
        && (*pwndData).lastHitTest == HTVSCROLL as UINT
    {
        ThemeDrawScrollBar(&raw mut context, (SB_VERT) as INT, core::ptr::null_mut());
    }

    ThemeCleanupDrawContext(&raw mut context);

    (*pwndData).lastHitTest = HTNOWHERE as UINT;

    return 0 as LRESULT;
}
unsafe extern "C" fn ThemeHandleButton(hWnd: HWND, wParam: WPARAM) {
    let mut Msg: MSG = core::mem::zeroed();
    let mut Pressed: BOOL = TRUE as BOOL;
    let mut SCMsg: WPARAM;
    let mut ht: WPARAM;
    let mut Style: ULONG;
    let mut context: DRAW_CONTEXT = core::mem::zeroed();
    let mut pwndData: PWND_DATA;

    Style = GetWindowLongW(hWnd, GWL_STYLE) as ULONG;
    if !(((Style & WS_CAPTION as ULONG) != 0) && ((Style & WS_SYSMENU as ULONG) != 0)) {
        return;
    }

    match wParam {
        __c if __c == HTCLOSE as _ => {
            SCMsg = SC_CLOSE as WPARAM;
        }
        __c if __c == HTMINBUTTON as _ => {
            if (Style & WS_MINIMIZEBOX as ULONG) == 0 {
                return;
            }
            SCMsg = (if (Style & WS_MINIMIZE as ULONG) != 0 {
                SC_RESTORE
            } else {
                SC_MINIMIZE
            }) as WPARAM;
        }
        __c if __c == HTMAXBUTTON as _ => {
            if (Style & WS_MAXIMIZEBOX as ULONG) == 0 {
                return;
            }
            SCMsg = (if (Style & WS_MAXIMIZE as ULONG) != 0 {
                SC_RESTORE
            } else {
                SC_MAXIMIZE
            }) as WPARAM;
        }
        _ => return,
    }

    /* Get theme data for this window */
    pwndData = ThemeGetWndData(hWnd);
    if pwndData.is_null() {
        return;
    }

    ThemeInitDrawContext(core::ptr::addr_of_mut!(context), hWnd, core::ptr::null_mut());
    ThemeDrawCaptionButtons(core::ptr::addr_of_mut!(context), 0 as DWORD, wParam as DWORD);
    (*pwndData).lastHitTest = wParam as UINT;

    SetCapture(hWnd);

    ht = wParam;

    loop {
        if GetMessageW(core::ptr::addr_of_mut!(Msg), 0 as HWND, WM_MOUSEFIRST as UINT, WM_MOUSELAST as UINT) <= 0 {
            break;
        }

        if Msg.message == WM_LBUTTONUP as UINT {
            break;
        }

        if Msg.message != WM_MOUSEMOVE as UINT {
            continue;
        }

        ht = SendMessage(hWnd, WM_NCHITTEST as UINT, 0 as WPARAM, MAKELPARAM!(Msg.pt.x, Msg.pt.y)) as WPARAM;
        Pressed = (ht == wParam) as BOOL;

        /* Only draw the buttons if the hit test changed */
        if ht != (*pwndData).lastHitTest as WPARAM
            && (HT_ISBUTTON!(ht) || HT_ISBUTTON!((*pwndData).lastHitTest as WPARAM))
        {
            ThemeDrawCaptionButtons(
                core::ptr::addr_of_mut!(context),
                0 as DWORD,
                (if Pressed != 0 { wParam } else { 0 as WPARAM }) as DWORD,
            );
            (*pwndData).lastHitTest = ht as UINT;
        }
    }

    ThemeDrawCaptionButtons(core::ptr::addr_of_mut!(context), ht as DWORD, 0 as DWORD);
    ThemeCleanupDrawContext(core::ptr::addr_of_mut!(context));

    ReleaseCapture();

    if Pressed != 0 {
        SendMessageW(hWnd, WM_SYSCOMMAND as UINT, SCMsg, 0 as LPARAM);
    }
}
unsafe extern "C" fn DefWndNCHitTest(mut hWnd: HWND, mut Point: POINT) -> LRESULT {
    let mut WindowRect: RECT = core::mem::zeroed();
    let mut ClientPoint: POINT = core::mem::zeroed();
    let mut wi: WINDOWINFO = core::mem::zeroed();

    wi.cbSize = ::core::mem::size_of::<WINDOWINFO>() as DWORD;
    GetWindowInfo(hWnd, &raw mut wi);

    if PtInRect(&raw mut wi.rcWindow as LPCRECT, Point) == 0 {
        return HTNOWHERE as LRESULT;
    }
    WindowRect = wi.rcWindow;

    if UserHasWindowEdge(wi.dwStyle, wi.dwExStyle) != 0 {
        let mut XSize: LONG = 0;
        let mut YSize: LONG = 0;

        InflateRect(
            &raw mut WindowRect,
            -(wi.cxWindowBorders as ::core::ffi::c_int),
            -(wi.cyWindowBorders as ::core::ffi::c_int),
        );
        XSize = (GetSystemMetrics((SM_CXSIZE as i32)) * GetSystemMetrics((SM_CXBORDER as i32))) as LONG;
        YSize = (GetSystemMetrics((SM_CYSIZE as i32)) * GetSystemMetrics((SM_CYBORDER as i32))) as LONG;
        if PtInRect(&raw mut WindowRect as LPCRECT, Point) == 0 {
            let mut ThickFrame: BOOL = 0;

            ThickFrame = (wi.dwStyle & (WS_THICKFRAME as DWORD)) as BOOL;
            if Point.y < WindowRect.top {
                if (wi.dwStyle & (WS_MINIMIZE as DWORD)) != 0 {
                    return HTCAPTION as LRESULT;
                }
                if ThickFrame == 0 {
                    return HTBORDER as LRESULT;
                }
                if Point.x < (WindowRect.left + XSize) {
                    return HTTOPLEFT as LRESULT;
                }
                if Point.x >= (WindowRect.right - XSize) {
                    return HTTOPRIGHT as LRESULT;
                }
                return HTTOP as LRESULT;
            }
            if Point.y >= WindowRect.bottom {
                if (wi.dwStyle & (WS_MINIMIZE as DWORD)) != 0 {
                    return HTCAPTION as LRESULT;
                }
                if ThickFrame == 0 {
                    return HTBORDER as LRESULT;
                }
                if Point.x < (WindowRect.left + XSize) {
                    return HTBOTTOMLEFT as LRESULT;
                }
                if Point.x >= (WindowRect.right - XSize) {
                    return HTBOTTOMRIGHT as LRESULT;
                }
                return HTBOTTOM as LRESULT;
            }
            if Point.x < WindowRect.left {
                if (wi.dwStyle & (WS_MINIMIZE as DWORD)) != 0 {
                    return HTCAPTION as LRESULT;
                }
                if ThickFrame == 0 {
                    return HTBORDER as LRESULT;
                }
                if Point.y < (WindowRect.top + YSize) {
                    return HTTOPLEFT as LRESULT;
                }
                if Point.y >= (WindowRect.bottom - YSize) {
                    return HTBOTTOMLEFT as LRESULT;
                }
                return HTLEFT as LRESULT;
            }
            if Point.x >= WindowRect.right {
                if (wi.dwStyle & (WS_MINIMIZE as DWORD)) != 0 {
                    return HTCAPTION as LRESULT;
                }
                if ThickFrame == 0 {
                    return HTBORDER as LRESULT;
                }
                if Point.y < (WindowRect.top + YSize) {
                    return HTTOPRIGHT as LRESULT;
                }
                if Point.y >= (WindowRect.bottom - YSize) {
                    return HTBOTTOMRIGHT as LRESULT;
                }
                return HTRIGHT as LRESULT;
            }
        }
    } else {
        if (wi.dwExStyle & (WS_EX_STATICEDGE as DWORD)) != 0 {
            InflateRect(
                &raw mut WindowRect,
                -GetSystemMetrics((SM_CXBORDER as i32)),
                -GetSystemMetrics((SM_CYBORDER as i32)),
            );
        }
        if PtInRect(&raw mut WindowRect as LPCRECT, Point) == 0 {
            return HTBORDER as LRESULT;
        }
    }

    if (wi.dwStyle & (WS_CAPTION as DWORD)) == (WS_CAPTION as DWORD) {
        if (wi.dwExStyle & (WS_EX_TOOLWINDOW as DWORD)) != 0 {
            WindowRect.top += GetSystemMetrics((SM_CYSMCAPTION as i32));
        } else {
            WindowRect.top += GetSystemMetrics((SM_CYCAPTION as i32));
        }

        if PtInRect(&raw mut WindowRect as LPCRECT, Point) == 0 {
            if (wi.dwStyle & (WS_SYSMENU as DWORD)) != 0 {
                let mut pwndData: PWND_DATA = ThemeGetWndData(hWnd);

                if (wi.dwExStyle & (WS_EX_TOOLWINDOW as DWORD)) == 0 {
                    // if (!(wi.dwExStyle & WS_EX_DLGMODALFRAME))
                    // FIXME: The real test should check whether there is
                    // an icon for the system window, and if so, do the
                    // rect.left increase.
                    // See win32ss/user/user32/windows/nonclient.c!DefWndNCHitTest
                    // and win32ss/user/ntuser/nonclient.c!GetNCHitEx which does
                    // the test better.
                    WindowRect.left += GetSystemMetrics((SM_CXSMICON as i32));
                }

                if !pwndData.is_null() {
                    let mut pt: POINT = POINT {
                        x: Point.x - wi.rcWindow.left,
                        y: Point.y - wi.rcWindow.top,
                    };
                    if PtInRect(
                        &raw mut (*pwndData).rcCaptionButtons[CLOSEBUTTON as usize] as LPCRECT,
                        pt,
                    ) != 0
                    {
                        return HTCLOSE as LRESULT;
                    }
                    if PtInRect(
                        &raw mut (*pwndData).rcCaptionButtons[MAXBUTTON as usize] as LPCRECT,
                        pt,
                    ) != 0
                    {
                        return HTMAXBUTTON as LRESULT;
                    }
                    if PtInRect(
                        &raw mut (*pwndData).rcCaptionButtons[MINBUTTON as usize] as LPCRECT,
                        pt,
                    ) != 0
                    {
                        return HTMINBUTTON as LRESULT;
                    }
                }
            }
            if Point.x < WindowRect.left {
                return HTSYSMENU as LRESULT;
            }
            return HTCAPTION as LRESULT;
        }
    }

    if (wi.dwStyle & (WS_MINIMIZE as DWORD)) == 0 {
        let mut menu: HMENU = core::ptr::null_mut();

        ClientPoint = Point;
        ScreenToClient(hWnd, &raw mut ClientPoint);
        GetClientRect(hWnd, &raw mut wi.rcClient);

        if PtInRect(&raw mut wi.rcClient as LPCRECT, ClientPoint) != 0 {
            return HTCLIENT as LRESULT;
        }

        menu = GetMenu(hWnd);
        if !menu.is_null() && (wi.dwStyle & (WS_CHILD as DWORD)) == 0 {
            if Point.x > 0 && Point.x < WindowRect.right && ClientPoint.y < 0 {
                return HTMENU as LRESULT;
            }
        }

        if (wi.dwExStyle & (WS_EX_CLIENTEDGE as DWORD)) != 0 {
            InflateRect(
                &raw mut WindowRect,
                -(2 as ::core::ffi::c_int) * GetSystemMetrics((SM_CXBORDER as i32)),
                -(2 as ::core::ffi::c_int) * GetSystemMetrics((SM_CYBORDER as i32)),
            );
        }

        if (wi.dwStyle & (WS_VSCROLL as DWORD)) != 0
            && (wi.dwStyle & (WS_HSCROLL as DWORD)) != 0
            && (WindowRect.bottom - WindowRect.top) > GetSystemMetrics((SM_CYHSCROLL as i32))
        {
            let mut ParentRect: RECT = core::mem::zeroed();
            let mut TempRect: RECT = WindowRect;
            let mut TempRect2: RECT = WindowRect;
            let mut Parent: HWND = GetParent(hWnd);

            TempRect.bottom -= GetSystemMetrics((SM_CYHSCROLL as i32));
            if (wi.dwExStyle & (WS_EX_LEFTSCROLLBAR as DWORD)) != (0 as DWORD) {
                TempRect.right = TempRect.left + GetSystemMetrics((SM_CXVSCROLL as i32));
            } else {
                TempRect.left = TempRect.right - GetSystemMetrics((SM_CXVSCROLL as i32));
            }
            if PtInRect(&raw mut TempRect as LPCRECT, Point) != 0 {
                return HTVSCROLL as LRESULT;
            }

            TempRect2.top = TempRect2.bottom - GetSystemMetrics((SM_CYHSCROLL as i32));
            if (wi.dwExStyle & (WS_EX_LEFTSCROLLBAR as DWORD)) != (0 as DWORD) {
                TempRect2.left += GetSystemMetrics((SM_CXVSCROLL as i32));
            } else {
                TempRect2.right -= GetSystemMetrics((SM_CXVSCROLL as i32));
            }
            if PtInRect(&raw mut TempRect2 as LPCRECT, Point) != 0 {
                return HTHSCROLL as LRESULT;
            }

            TempRect.top = TempRect2.top;
            TempRect.bottom = TempRect2.bottom;
            if !Parent.is_null() {
                GetClientRect(Parent, &raw mut ParentRect);
            }
            if PtInRect(&raw mut TempRect as LPCRECT, Point) != 0
                && HASSIZEGRIP!(
                    wi.dwStyle,
                    wi.dwExStyle,
                    GetWindowLongW(Parent, GWL_STYLE),
                    wi.rcWindow,
                    ParentRect,
                ) != 0
            {
                if (wi.dwExStyle & (WS_EX_LEFTSCROLLBAR as DWORD)) != (0 as DWORD) {
                    return HTBOTTOMLEFT as LRESULT;
                } else {
                    return HTBOTTOMRIGHT as LRESULT;
                }
            }
        } else {
            if (wi.dwStyle & (WS_VSCROLL as DWORD)) != 0 {
                let mut TempRect: RECT = WindowRect;

                if (wi.dwExStyle & (WS_EX_LEFTSCROLLBAR as DWORD)) != (0 as DWORD) {
                    TempRect.right = TempRect.left + GetSystemMetrics((SM_CXVSCROLL as i32));
                } else {
                    TempRect.left = TempRect.right - GetSystemMetrics((SM_CXVSCROLL as i32));
                }
                if PtInRect(&raw mut TempRect as LPCRECT, Point) != 0 {
                    return HTVSCROLL as LRESULT;
                }
            } else if (wi.dwStyle & (WS_HSCROLL as DWORD)) != 0 {
                let mut TempRect: RECT = WindowRect;

                TempRect.top = TempRect.bottom - GetSystemMetrics((SM_CYHSCROLL as i32));
                if PtInRect(&raw mut TempRect as LPCRECT, Point) != 0 {
                    return HTHSCROLL as LRESULT;
                }
            }
        }
    }

    return HTNOWHERE as LRESULT;
}
#[no_mangle]
pub unsafe extern "system" fn ThemeWndProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, DefWndProc: WNDPROC) -> LRESULT {
    match Msg {
        WM_NCPAINT => return ThemeHandleNCPaint(hWnd, wParam as HRGN),
        WM_NCUAHDRAWCAPTION | WM_NCUAHDRAWFRAME | WM_NCACTIVATE => {
            if (GetWindowLongW(hWnd, GWL_STYLE) as ::core::ffi::c_int & (WS_CAPTION as i32)) != (WS_CAPTION as i32) {
                return TRUE as LRESULT;
            }
            ThemeHandleNCPaint(hWnd, 1 as HRGN);
            return TRUE as LRESULT;
        }
        WM_NCMOUSEMOVE => {
            let mut Point: POINT = POINT { x: 0, y: 0 };
            Point.x = GET_X_LPARAM!(lParam) as LONG;
            Point.y = GET_Y_LPARAM!(lParam) as LONG;
            return ThemeHandleNcMouseMove(hWnd, wParam as DWORD, core::ptr::addr_of_mut!(Point));
        }
        WM_NCMOUSELEAVE => return ThemeHandleNcMouseLeave(hWnd),
        WM_NCLBUTTONDOWN => match wParam {
            __c if __c == HTMINBUTTON as _ || __c == HTMAXBUTTON as _ || __c == HTCLOSE as _ => {
                ThemeHandleButton(hWnd, wParam);
                return 0 as LRESULT;
            }
            _ => {
                return DefWndProc.unwrap_unchecked()(hWnd, Msg, wParam, lParam);
            }
        },
        WM_NCHITTEST => {
            let mut Point: POINT = POINT { x: 0, y: 0 };
            Point.x = GET_X_LPARAM!(lParam) as LONG;
            Point.y = GET_Y_LPARAM!(lParam) as LONG;
            return DefWndNCHitTest(hWnd, Point);
        }
        WM_SYSCOMMAND => {
            if (wParam & 0xfff0) == (SC_VSCROLL as _)
                || (wParam & 0xfff0) == (SC_HSCROLL as _)
            {
                let mut Pt: POINT = POINT { x: 0, y: 0 };
                Pt.x = LOWORD!(lParam) as ::core::ffi::c_short as LONG;
                Pt.y = HIWORD!(lParam) as ::core::ffi::c_short as LONG;
                NC_TrackScrollBar(hWnd, wParam, Pt);
                return 0 as LRESULT;
            } else {
                return DefWndProc.unwrap_unchecked()(hWnd, Msg, wParam, lParam);
            }
        }
        _ => {
            return DefWndProc.unwrap_unchecked()(hWnd, Msg, wParam, lParam);
        }
    }
}
unsafe extern "C" fn DrawWindowForNCPreview(
    hDC: HDC,
    pcontext: PDRAW_CONTEXT,
    left: INT,
    top: INT,
    right: INT,
    bottom: INT,
    clientAreaColor: INT,
    prcClient: LPRECT,
) {
    if hDC.is_null() {
        return;
    }

    if pcontext.is_null() {
        return;
    }

    let dwStyle: DWORD = (*pcontext).wi.dwStyle;
    let dwExStyle: DWORD = (*pcontext).wi.dwExStyle;
    (*pcontext).CaptionHeight = (*pcontext).wi.cyWindowBorders.wrapping_add(
        GetThemeSysSize(
            (*pcontext).theme,
            if dwExStyle & WS_EX_TOOLWINDOW != 0 {
                (SM_CYSMSIZE as i32)
            } else {
                (SM_CYSIZE as i32)
            },
        ) as UINT,
    ) as INT;

    let rcWindowPrev: RECT = RECT {
        left: (*pcontext).wi.rcWindow.left,
        top: (*pcontext).wi.rcWindow.top,
        right: (*pcontext).wi.rcWindow.right,
        bottom: (*pcontext).wi.rcWindow.bottom,
    };
    let rcClientPrev: RECT = RECT {
        left: (*pcontext).wi.rcClient.left,
        top: (*pcontext).wi.rcClient.top,
        right: (*pcontext).wi.rcClient.right,
        bottom: (*pcontext).wi.rcClient.bottom,
    };
    SetWindowPos(
        (*pcontext).hWnd,
        core::ptr::null_mut(),
        left,
        top,
        right - left,
        bottom - top,
        SWP_NOZORDER | SWP_NOACTIVATE | SWP_DRAWFRAME | SWP_NOCOPYBITS,
    );
    let mut rcWindowNew: RECT = RECT {
        left,
        top,
        right,
        bottom,
    };
    (*pcontext).wi.rcWindow = rcWindowNew;

    let hasVScrollBar: BOOL = (dwStyle & WS_VSCROLL) as BOOL;
    if hasVScrollBar != 0 {
        let mut dummyScrollInfo: SCROLLINFO = core::mem::zeroed();
        EnableScrollBar(
            (*pcontext).hWnd,
            SB_VERT,
            ESB_ENABLE_BOTH,
        );

        dummyScrollInfo.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
        dummyScrollInfo.fMask = SIF_DISABLENOSCROLL | SIF_POS | SIF_RANGE;
        dummyScrollInfo.nMin = 0;
        dummyScrollInfo.nMax = rcWindowNew.bottom - rcWindowNew.top;
        dummyScrollInfo.nPos = 0;
        SetScrollInfo(
            (*pcontext).hWnd,
            (SB_VERT as i32),
            &mut dummyScrollInfo as *mut SCROLLINFO as LPCSCROLLINFO,
            (TRUE) as BOOL,
        );
    }

    SetViewportOrgEx(hDC, rcWindowNew.left, rcWindowNew.top, core::ptr::null_mut());

    let offsetX: INT = -rcWindowNew.left;
    let offsetY: INT = -rcWindowNew.top;
    OffsetRect(&mut rcWindowNew, offsetX, offsetY);
    ThemeCalculateCaptionButtonsPosEx(
        &mut (*pcontext).wi,
        (*pcontext).hWnd,
        (*pcontext).theme,
        (*pcontext).CaptionHeight - ((*pcontext).wi.cyWindowBorders) as i32,
    );

    let leftBorderInset: INT = ((*pcontext).wi.cxWindowBorders) as INT;
    let titleBarInset: INT = (*pcontext).CaptionHeight;
    let rightBorderInset: INT = ((*pcontext).wi.cxWindowBorders) as INT;
    let bottomBorderInset: INT = ((*pcontext).wi.cyWindowBorders) as INT;

    let mut rcClientNew: RECT = core::mem::zeroed();
    if GetWindowRect((*pcontext).hWnd, &mut rcClientNew) != 0 {
        rcClientNew.left += leftBorderInset;
        rcClientNew.top += titleBarInset;
        rcClientNew.right -= rightBorderInset;
        rcClientNew.bottom -= bottomBorderInset;
    }
    (*pcontext).wi.rcClient = rcClientNew;

    (*pcontext).wi.dwStyle &= !(WS_HSCROLL | WS_VSCROLL);
    ThemePaintWindow(pcontext, &mut rcWindowNew, (FALSE) as BOOL);
    (*pcontext).wi.dwStyle = dwStyle;

    if hasVScrollBar != 0 && IsScrollBarVisible((*pcontext).hWnd, OBJID_VSCROLL) != 0 {
        let mut sbi: SCROLLBARINFO = core::mem::zeroed();
        sbi.cbSize = core::mem::size_of::<SCROLLBARINFO>() as DWORD;
        GetScrollBarInfo((*pcontext).hWnd, OBJID_VSCROLL, &mut sbi);
        let scWidth: INT = sbi.rcScrollBar.right - sbi.rcScrollBar.left;

        sbi.rcScrollBar.right = rcClientNew.right;
        rcClientNew.right -= scWidth;
        sbi.rcScrollBar.left = rcClientNew.right;

        sbi.rcScrollBar.top = rcClientNew.top;
        sbi.rcScrollBar.bottom = rcClientNew.bottom;

        ThemeDrawScrollBarEx(pcontext, (SB_VERT) as INT, &mut sbi, core::ptr::null_mut());
    }
    (*pcontext).wi.rcClient = rcClientNew;

    OffsetRect(
        &mut rcClientNew,
        -(*pcontext).wi.rcWindow.left,
        -(*pcontext).wi.rcWindow.top,
    );

    let hbrWindow: HBRUSH = GetThemeSysColorBrush((*pcontext).theme, clientAreaColor);
    FillRect(hDC, &mut rcClientNew, hbrWindow);
    DeleteObject((hbrWindow).cast());

    (*pcontext).wi.rcWindow = rcWindowPrev;
    (*pcontext).wi.rcClient = rcClientPrev;

    SetViewportOrgEx(hDC, 0, 0, core::ptr::null_mut());
    if !prcClient.is_null() {
        (*prcClient).left = rcClientNew.left;
        (*prcClient).top = rcClientNew.top;
        (*prcClient).right = rcClientNew.right;
        (*prcClient).bottom = rcClientNew.bottom;
        OffsetRect(prcClient, -offsetX, -offsetY);
    }
}
#[no_mangle]
pub unsafe extern "C" fn SetWindowResourceText(hwnd: HWND, uID: UINT) {
    let mut lpszDestBuf: LPWSTR = core::ptr::null_mut();
    let mut lpszResourceString: LPWSTR = core::ptr::null_mut();
    let mut iStrSize: size_t = 0;

    iStrSize = LoadStringW(hDllInst, uID, core::ptr::addr_of_mut!(lpszResourceString) as LPWSTR, 0) as size_t;

    if !lpszResourceString.is_null() {
        lpszDestBuf = HeapAlloc(GetProcessHeap(), 0, (iStrSize as SIZE_T).wrapping_add(1).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
        if !lpszDestBuf.is_null() {
            wcsncpy(lpszDestBuf as *mut WCHAR, lpszResourceString as *const WCHAR, iStrSize);
            *lpszDestBuf.offset(iStrSize as isize) = UNICODE_NULL;

            SetWindowTextW(hwnd, lpszDestBuf as LPCWSTR);
            HeapFree(GetProcessHeap(), 0, lpszDestBuf as PVOID);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn DrawNCPreview(
    hDC: HDC,
    DNCP_Flag: DWORD,
    prcPreview: LPRECT,
    pszThemeFileName: LPCWSTR,
    pszColorName: LPCWSTR,
    pszSizeName: LPCWSTR,
    pncMetrics: PNONCLIENTMETRICSW,
    lpaRgbValues: *mut COLORREF,
) -> HRESULT {
    let mut DummyPreviewWindowClass: WNDCLASSEXW = core::mem::zeroed();
    let mut hwndDummy: HWND = core::ptr::null_mut();
    let mut hres: HRESULT;
    let mut hThemeFile: HTHEMEFILE = core::ptr::null_mut();
    let mut context: DRAW_CONTEXT = core::mem::zeroed();
    let mut szText: LPWSTR = core::ptr::null_mut();
    let mut len: core::ffi::c_int;

    memset(
        &raw mut DummyPreviewWindowClass as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<WNDCLASSEXW>() as size_t,
    );
    DummyPreviewWindowClass.cbSize = core::mem::size_of::<WNDCLASSEXW>() as UINT;
    DummyPreviewWindowClass.lpszClassName = RUSTCONV_WSTR_AC165C3A9DED.as_ptr();
    DummyPreviewWindowClass.hbrBackground =
        (COLOR_WINDOW + 1) as HBRUSH;
    DummyPreviewWindowClass.hInstance = hDllInst;
    DummyPreviewWindowClass.lpfnWndProc = Some(DefWindowProcW);
    if RegisterClassExW(&raw mut DummyPreviewWindowClass) == 0 {
        return E_FAIL;
    }

    hwndDummy = CreateWindowExW(
        WS_EX_DLGMODALFRAME,
        RUSTCONV_WSTR_AC165C3A9DED.as_ptr(),
        core::ptr::null(),
        WS_OVERLAPPEDWINDOW | WS_VSCROLL,
        30,
        30,
        300,
        150,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        hDllInst,
        core::ptr::null_mut(),
    );
    if hwndDummy.is_null() {
        return E_FAIL;
    }

    hres = OpenThemeFile(
        pszThemeFileName,
        pszColorName,
        pszSizeName,
        &raw mut hThemeFile,
        0,
    );
    if hres < 0 {
        return hres;
    }

    context.hDC = hDC;
    context.hWnd = hwndDummy;
    context.theme = OpenThemeDataFromFile(
        hThemeFile,
        hwndDummy,
        RUSTCONV_WSTR_DDBF4DF411E1.as_ptr(),
        0,
    );
    if context.theme.is_null() {
        return E_FAIL;
    }
    context.scrolltheme = OpenThemeDataFromFile(
        hThemeFile,
        hwndDummy,
        RUSTCONV_WSTR_AC93A30F3CF3.as_ptr(),
        0,
    );
    if context.scrolltheme.is_null() {
        return E_FAIL;
    }
    context.wi.cbSize = core::mem::size_of::<WINDOWINFO>() as DWORD;
    if GetWindowInfo(hwndDummy, &raw mut context.wi) == 0 {
        return E_FAIL;
    }
    context.wi.dwStyle |= WS_VISIBLE;

    context.hRgn = CreateRectRgnIndirect(&raw mut context.wi.rcWindow);
    let mut rcAdjPreview: RECT = RECT {
        left: (*prcPreview).left,
        top: (*prcPreview).top,
        right: (*prcPreview).right,
        bottom: (*prcPreview).bottom,
    };
    let previewWidth: INT = rcAdjPreview.right - rcAdjPreview.left;
    let previewHeight: INT = rcAdjPreview.bottom - rcAdjPreview.top;

    context.Active = (FALSE as i32);
    SetWindowResourceText(hwndDummy, IDS_INACTIVEWIN);
    DrawWindowForNCPreview(
        hDC,
        &raw mut context,
        rcAdjPreview.left,
        rcAdjPreview.top,
        rcAdjPreview.right - 17,
        rcAdjPreview.bottom - 20,
        (COLOR_WINDOW) as INT,
        core::ptr::null_mut(),
    );

    context.Active = (TRUE as i32);
    SetWindowResourceText(hwndDummy, IDS_ACTIVEWIN);

    let textDrawFlags: DWORD = DT_NOPREFIX | DT_SINGLELINE | DT_WORDBREAK;
    let mut rcWindowClient: RECT = core::mem::zeroed();
    DrawWindowForNCPreview(
        hDC,
        &raw mut context,
        rcAdjPreview.left + 10,
        rcAdjPreview.top + 22,
        rcAdjPreview.right,
        rcAdjPreview.bottom,
        (COLOR_WINDOW) as INT,
        &raw mut rcWindowClient,
    );
    let mut lfText: LOGFONTW = core::mem::zeroed();
    let mut textFont: HFONT = core::ptr::null_mut();
    if GetThemeSysFont(context.theme, (TMT_MSGBOXFONT) as i32, &raw mut lfText)
        >= 0
    {
        textFont = CreateFontIndirectW(&raw mut lfText);
    }

    if !textFont.is_null() {
        SelectObject(hDC, textFont as HGDIOBJ);
    }

    let hBtnTheme: HTHEME = OpenThemeDataFromFile(
        hThemeFile,
        hwndDummy,
        RUSTCONV_WSTR_FFF8B798FDE6.as_ptr(),
        OTD_NONCLIENT,
    );
    len = LoadStringW(
        hDllInst,
        IDS_WINTEXT,
        &raw mut szText as LPWSTR,
        0,
    );
    if len > 0 {
        let mut dttOpts: DTTOPTS = core::mem::zeroed();
        dttOpts.dwSize = core::mem::size_of::<DTTOPTS>() as DWORD;
        dttOpts.dwFlags = DTT_TEXTCOLOR;
        dttOpts.crText = GetThemeSysColor(context.theme, (COLOR_WINDOWTEXT as i32));

        DrawThemeTextEx(
            hBtnTheme,
            hDC,
            (BP_PUSHBUTTON) as i32,
            (PBS_DEFAULTED) as i32,
            szText as LPCWSTR,
            len,
            DT_LEFT | DT_TOP | textDrawFlags,
            &raw mut rcWindowClient,
            &raw mut dttOpts,
        );
    }

    SetWindowResourceText(hwndDummy, IDS_MESSAGEBOX);
    let dwStyleNew: DWORD =
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_DLGFRAME;
    SetWindowLongPtr(hwndDummy, GWL_STYLE, (dwStyleNew as LONG_PTR) as _);

    if GetWindowInfo(hwndDummy, &raw mut context.wi) == 0 {
        return E_FAIL;
    }

    context.wi.dwStyle = WS_VISIBLE | dwStyleNew;

    let msgBoxHCenter: INT = rcAdjPreview.left + (previewWidth / 2);
    let msgBoxVCenter: INT = rcAdjPreview.top + (previewHeight / 2);

    DrawWindowForNCPreview(
        hDC,
        &raw mut context,
        msgBoxHCenter - NC_PREVIEW_MSGBOX_HALF_WIDTH,
        msgBoxVCenter + NC_PREVIEW_MSGBOX_OFFSET_X,
        msgBoxHCenter + NC_PREVIEW_MSGBOX_HALF_WIDTH,
        msgBoxVCenter + NC_PREVIEW_MSGBOX_OFFSET_Y,
        (COLOR_BTNFACE) as INT,
        &raw mut rcWindowClient,
    );

    if !hBtnTheme.is_null() {
        let btnCenterH: INT = rcWindowClient.left
            + ((rcWindowClient.right - rcWindowClient.left) / 2);
        let btnCenterV: INT = rcWindowClient.top
            + ((rcWindowClient.bottom - rcWindowClient.top) / 2);
        let mut rcBtn: RECT = RECT {
            left: btnCenterH - 40,
            top: btnCenterV - 15,
            right: btnCenterH + 40,
            bottom: btnCenterV + 15,
        };
        let btnPart: core::ffi::c_int = (BP_PUSHBUTTON) as i32;
        let btnState: core::ffi::c_int = (PBS_DEFAULTED) as i32;
        DrawThemeBackground(
            hBtnTheme,
            hDC,
            btnPart,
            btnState,
            &raw mut rcBtn,
            core::ptr::null(),
        );
        let mut btnContentMargins: MARGINS = core::mem::zeroed();
        if GetThemeMargins(
            hBtnTheme,
            hDC,
            btnPart,
            btnState,
            (TMT_CONTENTMARGINS) as i32,
            core::ptr::null_mut(),
            &raw mut btnContentMargins,
        ) == S_OK
        {
            rcBtn.left += btnContentMargins.cxLeftWidth;
            rcBtn.top += btnContentMargins.cyTopHeight;
            rcBtn.right -= btnContentMargins.cxRightWidth;
            rcBtn.bottom -= btnContentMargins.cyBottomHeight;
        }

        let mut lfBtn: LOGFONTW = core::mem::zeroed();
        if (GetThemeFont(
            hBtnTheme,
            hDC,
            btnPart,
            btnState,
            (TMT_FONT) as i32,
            &raw mut lfBtn,
        ) != S_OK)
            && !textFont.is_null()
        {
            SelectObject(hDC, textFont as HGDIOBJ);
        }

        len = LoadStringW(
            hDllInst,
            IDS_OK,
            &raw mut szText as LPWSTR,
            0,
        );
        if len > 0 {
            DrawThemeText(
                hBtnTheme,
                hDC,
                btnPart,
                btnState,
                szText as LPCWSTR,
                len,
                DT_CENTER | DT_VCENTER | textDrawFlags,
                0,
                &raw mut rcBtn,
            );
        }
        CloseThemeData(hBtnTheme);
    }

    context.hDC = core::ptr::null_mut();
    CloseThemeData(context.theme);
    CloseThemeData(context.scrolltheme);
    ThemeCleanupDrawContext(&raw mut context);

    DestroyWindow(hwndDummy);
    UnregisterClassW(RUSTCONV_WSTR_AC165C3A9DED.as_ptr(), hDllInst);

    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS uxtheme.dll
//  * FILE:            dll/win32/uxtheme/nonclient.c
//  * PURPOSE:         uxtheme non client area management
//  * PROGRAMMER:      Giannis Adamopoulos
//  */
//
// #include "uxthemep.h"
//
// #define NC_PREVIEW_MSGBOX_HALF_WIDTH 75
// #define NC_PREVIEW_MSGBOX_OFFSET_X -29
// #define NC_PREVIEW_MSGBOX_OFFSET_Y 71
//
// static BOOL
// IsWindowActive(HWND hWnd, DWORD ExStyle)
// {
//     BOOL ret;
//
//     if (ExStyle & WS_EX_MDICHILD)
//     {
//         ret = IsChild(GetForegroundWindow(), hWnd);
//         if (ret)
//             ret = (hWnd == (HWND)SendMessageW(GetParent(hWnd), WM_MDIGETACTIVE, 0, 0));
//     }
//     else
//     {
//         ret = (GetForegroundWindow() == hWnd);
//     }
//
//     return ret;
// }
//
// BOOL
// IsScrollBarVisible(HWND hWnd, INT hBar)
// {
//   SCROLLBARINFO sbi = {sizeof(SCROLLBARINFO)};
//
//   if (!GetScrollBarInfo(hWnd, hBar, &sbi))
//     return FALSE;
//
//   return !(sbi.rgstate[0] & STATE_SYSTEM_OFFSCREEN);
// }
//
// static BOOL
// UserHasWindowEdge(DWORD Style, DWORD ExStyle)
// {
//     if (Style & WS_MINIMIZE)
//         return TRUE;
//     if (ExStyle & WS_EX_DLGMODALFRAME)
//         return TRUE;
//     if (ExStyle & WS_EX_STATICEDGE)
//         return FALSE;
//     if (Style & WS_THICKFRAME)
//         return TRUE;
//     Style &= WS_CAPTION;
//     if (Style == WS_DLGFRAME || Style == WS_CAPTION)
//         return TRUE;
//    return FALSE;
// }
//
// static HICON
// UserGetWindowIcon(PDRAW_CONTEXT pcontext)
// {
//     HICON hIcon = NULL;
//
//     SendMessageTimeout(pcontext->hWnd, WM_GETICON, ICON_SMALL2, 0, SMTO_ABORTIFHUNG, 1000, (PDWORD_PTR)&hIcon);
//
//     if (!hIcon)
//         SendMessageTimeout(pcontext->hWnd, WM_GETICON, ICON_SMALL, 0, SMTO_ABORTIFHUNG, 1000, (PDWORD_PTR)&hIcon);
//
//     if (!hIcon)
//         SendMessageTimeout(pcontext->hWnd, WM_GETICON, ICON_BIG, 0, SMTO_ABORTIFHUNG, 1000, (PDWORD_PTR)&hIcon);
//
//     if (!hIcon)
//         hIcon = (HICON)GetClassLongPtr(pcontext->hWnd, GCLP_HICONSM);
//
//     if (!hIcon)
//         hIcon = (HICON)GetClassLongPtr(pcontext->hWnd, GCLP_HICON);
//
//     // See also win32ss/user/ntuser/nonclient.c!NC_IconForWindow
//     if (!hIcon && !(pcontext->wi.dwExStyle & WS_EX_DLGMODALFRAME))
//         hIcon = LoadIconW(NULL, (LPCWSTR)IDI_WINLOGO);
//
//     return hIcon;
// }
//
// HRESULT WINAPI ThemeDrawCaptionText(PDRAW_CONTEXT pcontext, RECT* pRect, int iPartId, int iStateId)
// {
//     HRESULT hr;
//     HFONT hFont = NULL;
//     HGDIOBJ oldFont = NULL;
//     LOGFONTW logfont;
//     COLORREF textColor;
//     COLORREF oldTextColor;
//     int align = CA_LEFT;
//     int drawStyles = DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
//
//     WCHAR buffer[50];
//     WCHAR *pszText = buffer;
//     INT len;
//
//     len = InternalGetWindowText(pcontext->hWnd, NULL, 0);
//     if (!len)
//         return S_OK;
//
//     len++; /* From now on this is the size of the buffer so include the null */
//
//     if (len > ARRAYSIZE(buffer))
//     {
//         pszText = HeapAlloc(GetProcessHeap(), 0, len  * sizeof(WCHAR));
//         if (!pszText)
//             return E_OUTOFMEMORY;
//     }
//
//     InternalGetWindowText(pcontext->hWnd, pszText, len);
//
//     hr = GetThemeSysFont(pcontext->theme, TMT_CAPTIONFONT, &logfont);
//     if (SUCCEEDED(hr))
//         hFont = CreateFontIndirectW(&logfont);
//
//     if (hFont)
//         oldFont = SelectObject(pcontext->hDC, hFont);
//
//     textColor = GetThemeSysColor(pcontext->theme, pcontext->Active ? COLOR_CAPTIONTEXT : COLOR_INACTIVECAPTIONTEXT);
//
//     GetThemeEnumValue(pcontext->theme, iPartId, iStateId, TMT_CONTENTALIGNMENT, &align);
//     if (align == CA_CENTER)
//         drawStyles |= DT_CENTER;
//     else if (align == CA_RIGHT)
//         drawStyles |= DT_RIGHT;
//
//     oldTextColor = SetTextColor(pcontext->hDC, textColor);
//     DrawThemeText(pcontext->theme,
//                   pcontext->hDC,
//                   iPartId,
//                   iStateId,
//                   pszText,
//                   len - 1,
//                   drawStyles,
//                   0,
//                   pRect);
//     SetTextColor(pcontext->hDC, oldTextColor);
//
//     if (hFont)
//     {
//         SelectObject(pcontext->hDC, oldFont);
//         DeleteObject(hFont);
//     }
//     if (pszText != buffer)
//     {
//         HeapFree(GetProcessHeap(), 0, pszText);
//     }
//     return S_OK;
// }
//
// void
// ThemeInitDrawContext(PDRAW_CONTEXT pcontext,
//                      HWND hWnd,
//                      HRGN hRgn)
// {
//     pcontext->wi.cbSize = sizeof(pcontext->wi);
//     GetWindowInfo(hWnd, &pcontext->wi);
//     pcontext->hWnd = hWnd;
//     pcontext->Active = IsWindowActive(hWnd, pcontext->wi.dwExStyle);
//     pcontext->theme = GetNCCaptionTheme(hWnd, pcontext->wi.dwStyle);
//     pcontext->scrolltheme = GetNCScrollbarTheme(hWnd, pcontext->wi.dwStyle);
//
//     pcontext->CaptionHeight = pcontext->wi.cyWindowBorders;
//     pcontext->CaptionHeight += GetSystemMetrics(pcontext->wi.dwExStyle & WS_EX_TOOLWINDOW ? SM_CYSMCAPTION : SM_CYCAPTION );
//
//     if (hRgn <= (HRGN)1)
//     {
//         hRgn = CreateRectRgnIndirect(&pcontext->wi.rcWindow);
//     }
//     pcontext->hRgn = hRgn;
//
//     pcontext->hDC = GetDCEx(hWnd, hRgn, DCX_WINDOW | DCX_INTERSECTRGN | DCX_USESTYLE | DCX_KEEPCLIPRGN);
// }
//
// void
// ThemeCleanupDrawContext(PDRAW_CONTEXT pcontext)
// {
//     ReleaseDC(pcontext->hWnd ,pcontext->hDC);
//
//     if (pcontext->hRgn != NULL)
//     {
//         DeleteObject(pcontext->hRgn);
//     }
// }
//
// static void
// ThemeStartBufferedPaint(PDRAW_CONTEXT pcontext, int cx, int cy)
// {
//     HBITMAP hbmp;
//
//     pcontext->hDCScreen = pcontext->hDC;
//     pcontext->hDC = CreateCompatibleDC(pcontext->hDCScreen);
//     hbmp = CreateCompatibleBitmap(pcontext->hDCScreen, cx, cy);
//     pcontext->hbmpOld = (HBITMAP)SelectObject(pcontext->hDC, hbmp);
// }
//
// static void
// ThemeEndBufferedPaint(PDRAW_CONTEXT pcontext, int x, int y, int cx, int cy)
// {
//     HBITMAP hbmp;
//     BitBlt(pcontext->hDCScreen, 0, 0, cx, cy, pcontext->hDC, x, y, SRCCOPY);
//     hbmp = (HBITMAP) SelectObject(pcontext->hDC, pcontext->hbmpOld);
//     DeleteObject(pcontext->hDC);
//     DeleteObject(hbmp);
//
//     pcontext->hDC = pcontext->hDCScreen;
// }
//
// static void ThemeCalculateCaptionButtonsPosEx(WINDOWINFO* wi, HWND hWnd, HTHEME htheme, INT buttonHeight)
// {
//     PWND_DATA pwndData;
//     DWORD style;
//     INT captionBtnWidth, captionBtnHeight, iPartId, i;
//     RECT rcCurrent;
//     SIZE ButtonSize;
//
//     /* First of all check if we have something to do here */
//     style = GetWindowLongW(hWnd, GWL_STYLE);
//     if ((style & (WS_CAPTION | WS_SYSMENU)) != (WS_CAPTION | WS_SYSMENU))
//         return;
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return;
//
//     if (!htheme)
//     {
//         htheme = GetNCCaptionTheme(hWnd, style);
//         if (!htheme)
//             return;
//     }
//
//     /* Calculate the area of the caption */
//     rcCurrent.top = rcCurrent.left = 0;
//     rcCurrent.right = wi->rcWindow.right - wi->rcWindow.left;
//     rcCurrent.bottom = wi->rcWindow.bottom - wi->rcWindow.top;
//
//     /* Add a padding around the objects of the caption */
//     InflateRect(&rcCurrent, -(int)wi->cyWindowBorders-BUTTON_GAP_SIZE,
//                             -(int)wi->cyWindowBorders-BUTTON_GAP_SIZE);
//
//     iPartId = wi->dwExStyle & WS_EX_TOOLWINDOW ? WP_SMALLCLOSEBUTTON : WP_CLOSEBUTTON;
//
//     GetThemePartSize(htheme, NULL, iPartId, 0, NULL, TS_MIN, &ButtonSize);
//
//     captionBtnWidth = MulDiv(ButtonSize.cx, buttonHeight, ButtonSize.cy);
//
//     captionBtnHeight = buttonHeight - 4;
//     captionBtnWidth -= 4;
//
//     for (i = CLOSEBUTTON; i <= HELPBUTTON; i++)
//     {
//         SetRect(&pwndData->rcCaptionButtons[i],
//                 rcCurrent.right - captionBtnWidth,
//                 rcCurrent.top,
//                 rcCurrent.right,
//                 rcCurrent.top + captionBtnHeight);
//
//         rcCurrent.right -= captionBtnWidth + BUTTON_GAP_SIZE;
//     }
// }
//
// void ThemeCalculateCaptionButtonsPos(HWND hWnd, HTHEME htheme)
// {
//     INT btnHeight;
//     WINDOWINFO wi = {sizeof(wi)};
//
//     if (!GetWindowInfo(hWnd, &wi))
//         return;
//     btnHeight = GetSystemMetrics(wi.dwExStyle & WS_EX_TOOLWINDOW ? SM_CYSMSIZE : SM_CYSIZE);
//
//     ThemeCalculateCaptionButtonsPosEx(&wi, hWnd, htheme, btnHeight);
// }
//
// static void
// ThemeDrawCaptionButton(PDRAW_CONTEXT pcontext,
//                        RECT* prcCurrent,
//                        CAPTIONBUTTON buttonId,
//                        INT iStateId)
// {
//     INT iPartId;
//     HMENU SysMenu;
//     UINT MenuState;
//     PWND_DATA pwndData = ThemeGetWndData(pcontext->hWnd);
//     if (!pwndData)
//         return;
//
//     switch(buttonId)
//     {
//     case CLOSEBUTTON:
//         SysMenu = GetSystemMenu(pcontext->hWnd, FALSE);
//         MenuState = GetMenuState(SysMenu, SC_CLOSE, MF_BYCOMMAND);
//         if (!(pcontext->wi.dwStyle & WS_SYSMENU) || (MenuState & (MF_GRAYED | MF_DISABLED)) || (GetClassLongPtrW(pcontext->hWnd, GCL_STYLE) & CS_NOCLOSE))
//         {
//             iStateId = (pcontext->Active ? BUTTON_DISABLED : BUTTON_INACTIVE_DISABLED);
//         }
//
//         iPartId = pcontext->wi.dwExStyle & WS_EX_TOOLWINDOW ? WP_SMALLCLOSEBUTTON : WP_CLOSEBUTTON;
//         break;
//
//     case MAXBUTTON:
//         if (!(pcontext->wi.dwStyle & WS_MAXIMIZEBOX))
//         {
//             if (!(pcontext->wi.dwStyle & WS_MINIMIZEBOX))
//                 return;
//             else
//                 iStateId = (pcontext->Active ? BUTTON_DISABLED : BUTTON_INACTIVE_DISABLED);
//         }
//
//         iPartId = pcontext->wi.dwStyle & WS_MAXIMIZE ? WP_RESTOREBUTTON : WP_MAXBUTTON;
//         break;
//
//     case MINBUTTON:
//         if (!(pcontext->wi.dwStyle & WS_MINIMIZEBOX))
//         {
//             if (!(pcontext->wi.dwStyle & WS_MAXIMIZEBOX))
//                 return;
//             else
//                 iStateId = (pcontext->Active ? BUTTON_DISABLED : BUTTON_INACTIVE_DISABLED);
//         }
//
//         iPartId = pcontext->wi.dwStyle & WS_MINIMIZE ? WP_RESTOREBUTTON : WP_MINBUTTON;
//         break;
//
//     default:
//         //FIXME: Implement Help Button
//         return;
//     }
//
//     if (prcCurrent)
//         prcCurrent->right = pwndData->rcCaptionButtons[buttonId].left;
//
//     DrawThemeBackground(pcontext->theme, pcontext->hDC, iPartId, iStateId, &pwndData->rcCaptionButtons[buttonId], NULL);
// }
//
// static DWORD
// ThemeGetButtonState(DWORD htCurrect, DWORD htHot, DWORD htDown, BOOL Active)
// {
//     if (htHot == htCurrect)
//         return (Active ? BUTTON_HOT : BUTTON_INACTIVE_HOT);
//     if (htDown == htCurrect)
//         return (Active ? BUTTON_PRESSED : BUTTON_INACTIVE_PRESSED);
//
//     return (Active ? BUTTON_NORMAL : BUTTON_INACTIVE);
// }
//
// /* Used only from mouse event handlers */
// static void
// ThemeDrawCaptionButtons(PDRAW_CONTEXT pcontext, DWORD htHot, DWORD htDown)
// {
//     /* Draw the buttons */
//     ThemeDrawCaptionButton(pcontext, NULL, CLOSEBUTTON,
//                            ThemeGetButtonState(HTCLOSE, htHot, htDown, pcontext->Active));
//     ThemeDrawCaptionButton(pcontext, NULL, MAXBUTTON,
//                            ThemeGetButtonState(HTMAXBUTTON, htHot, htDown, pcontext->Active));
//     ThemeDrawCaptionButton(pcontext, NULL, MINBUTTON,
//                            ThemeGetButtonState(HTMINBUTTON, htHot, htDown, pcontext->Active));
//     ThemeDrawCaptionButton(pcontext, NULL, HELPBUTTON,
//                            ThemeGetButtonState(HTHELP, htHot, htDown, pcontext->Active));
// }
//
// /* Used from WM_NCPAINT and WM_NCACTIVATE handlers */
// static void
// ThemeDrawCaption(PDRAW_CONTEXT pcontext, RECT* prcCurrent)
// {
//     RECT rcPart;
//     int iPart, iState;
//     HICON hIcon;
//
//     // See also win32ss/user/ntuser/nonclient.c!UserDrawCaptionBar
//     // and win32ss/user/ntuser/nonclient.c!UserDrawCaption
//     if ((pcontext->wi.dwStyle & WS_SYSMENU) && !(pcontext->wi.dwExStyle & WS_EX_TOOLWINDOW))
//         hIcon = UserGetWindowIcon(pcontext);
//     else
//         hIcon = NULL;
//
//     /* Get the caption part and state id */
//     if (pcontext->wi.dwStyle & WS_MINIMIZE)
//         iPart = WP_MINCAPTION;
//     else if (pcontext->wi.dwExStyle & WS_EX_TOOLWINDOW)
//         iPart = WP_SMALLCAPTION;
//     else if (pcontext->wi.dwStyle & WS_MAXIMIZE)
//         iPart = WP_MAXCAPTION;
//     else
//         iPart = WP_CAPTION;
//
//     iState = pcontext->Active ? FS_ACTIVE : FS_INACTIVE;
//
//     /* Draw the caption background */
//     rcPart = *prcCurrent;
//     rcPart.bottom = rcPart.top + pcontext->CaptionHeight;
//     prcCurrent->top = rcPart.bottom;
//     DrawThemeBackground(pcontext->theme, pcontext->hDC,iPart,iState,&rcPart,NULL);
//
//     /* Add a padding around the objects of the caption */
//     InflateRect(&rcPart, -(int)pcontext->wi.cyWindowBorders-BUTTON_GAP_SIZE,
//                          -(int)pcontext->wi.cyWindowBorders-BUTTON_GAP_SIZE);
//
//     /* Draw the caption buttons */
//     if (pcontext->wi.dwStyle & WS_SYSMENU)
//     {
//         iState = pcontext->Active ? BUTTON_NORMAL : BUTTON_INACTIVE;
//
//         ThemeDrawCaptionButton(pcontext, &rcPart, CLOSEBUTTON, iState);
//         ThemeDrawCaptionButton(pcontext, &rcPart, MAXBUTTON, iState);
//         ThemeDrawCaptionButton(pcontext, &rcPart, MINBUTTON, iState);
//         ThemeDrawCaptionButton(pcontext, &rcPart, HELPBUTTON, iState);
//     }
//
//     rcPart.top += 3 ;
//
//     /* Draw the icon */
//     if (hIcon)
//     {
//         int IconHeight = GetSystemMetrics(SM_CYSMICON);
//         int IconWidth = GetSystemMetrics(SM_CXSMICON);
//         DrawIconEx(pcontext->hDC, rcPart.left, rcPart.top , hIcon, IconWidth, IconHeight, 0, NULL, DI_NORMAL);
//         rcPart.left += IconWidth + 4;
//     }
//
//     rcPart.right -= 4;
//
//     /* Draw the caption */
//     ThemeDrawCaptionText(pcontext, &rcPart, iPart, iState);
// }
//
// static void
// ThemeDrawBorders(PDRAW_CONTEXT pcontext, RECT* prcCurrent)
// {
//     RECT rcPart;
//     int iState = pcontext->Active ? FS_ACTIVE : FS_INACTIVE;
//
//     /* Draw the bottom border */
//     rcPart = *prcCurrent;
//     rcPart.top = rcPart.bottom - pcontext->wi.cyWindowBorders;
//     prcCurrent->bottom = rcPart.top;
//     DrawThemeBackground(pcontext->theme, pcontext->hDC, WP_FRAMEBOTTOM, iState, &rcPart, NULL);
//
//     /* Draw the left border */
//     rcPart = *prcCurrent;
//     rcPart.right = rcPart.left + pcontext->wi.cxWindowBorders ;
//     prcCurrent->left = rcPart.right;
//     DrawThemeBackground(pcontext->theme, pcontext->hDC,WP_FRAMELEFT, iState, &rcPart, NULL);
//
//     /* Draw the right border */
//     rcPart = *prcCurrent;
//     rcPart.left = rcPart.right - pcontext->wi.cxWindowBorders;
//     prcCurrent->right = rcPart.left;
//     DrawThemeBackground(pcontext->theme, pcontext->hDC,WP_FRAMERIGHT, iState, &rcPart, NULL);
// }
//
// static void
// DrawClassicFrame(PDRAW_CONTEXT context, RECT* prcCurrent)
// {
//     /* Draw outer edge */
//     if (UserHasWindowEdge(context->wi.dwStyle, context->wi.dwExStyle))
//     {
//         DrawEdge(context->hDC, prcCurrent, EDGE_RAISED, BF_RECT | BF_ADJUST);
//     }
//     else if (context->wi.dwExStyle & WS_EX_STATICEDGE)
//     {
//         DrawEdge(context->hDC, prcCurrent, BDR_SUNKENINNER, BF_RECT | BF_ADJUST | BF_FLAT);
//     }
//
//     /* Firstly the "thick" frame */
//     if ((context->wi.dwStyle & WS_THICKFRAME) && !(context->wi.dwStyle & WS_MINIMIZE))
//     {
//         INT Width =
//             (GetSystemMetrics(SM_CXFRAME) - GetSystemMetrics(SM_CXDLGFRAME)) *
//             GetSystemMetrics(SM_CXBORDER);
//         INT Height =
//             (GetSystemMetrics(SM_CYFRAME) - GetSystemMetrics(SM_CYDLGFRAME)) *
//             GetSystemMetrics(SM_CYBORDER);
//
//         SelectObject(context->hDC, GetSysColorBrush(
//                      context->Active ? COLOR_ACTIVEBORDER : COLOR_INACTIVEBORDER));
//
//         /* Draw frame */
//         PatBlt(context->hDC, prcCurrent->left, prcCurrent->top,
//                prcCurrent->right - prcCurrent->left, Height, PATCOPY);
//         PatBlt(context->hDC, prcCurrent->left, prcCurrent->top,
//                Width, prcCurrent->bottom - prcCurrent->top, PATCOPY);
//         PatBlt(context->hDC, prcCurrent->left, prcCurrent->bottom - 1,
//                prcCurrent->right - prcCurrent->left, -Height, PATCOPY);
//         PatBlt(context->hDC, prcCurrent->right - 1, prcCurrent->top,
//                -Width, prcCurrent->bottom - prcCurrent->top, PATCOPY);
//
//         InflateRect(prcCurrent, -Width, -Height);
//     }
//
//     /* Now the other bit of the frame */
//     if (context->wi.dwStyle & (WS_DLGFRAME | WS_BORDER) || (context->wi.dwExStyle & WS_EX_DLGMODALFRAME))
//     {
//         INT Width = GetSystemMetrics(SM_CXBORDER);
//         INT Height = GetSystemMetrics(SM_CYBORDER);
//
//         SelectObject(context->hDC, GetSysColorBrush(
//             (context->wi.dwExStyle & (WS_EX_DLGMODALFRAME | WS_EX_CLIENTEDGE)) ? COLOR_3DFACE :
//             (context->wi.dwExStyle & WS_EX_STATICEDGE) ? COLOR_WINDOWFRAME :
//             (context->wi.dwStyle & (WS_DLGFRAME | WS_THICKFRAME)) ? COLOR_3DFACE :
//             COLOR_WINDOWFRAME));
//
//         /* Draw frame */
//         PatBlt(context->hDC, prcCurrent->left, prcCurrent->top,
//                prcCurrent->right - prcCurrent->left, Height, PATCOPY);
//         PatBlt(context->hDC, prcCurrent->left, prcCurrent->top,
//                Width, prcCurrent->bottom - prcCurrent->top, PATCOPY);
//         PatBlt(context->hDC, prcCurrent->left, prcCurrent->bottom - 1,
//                prcCurrent->right - prcCurrent->left, -Height, PATCOPY);
//         PatBlt(context->hDC, prcCurrent->right - 1, prcCurrent->top,
//               -Width, prcCurrent->bottom - prcCurrent->top, PATCOPY);
//
//         InflateRect(prcCurrent, -Width, -Height);
//     }
// }
//
// static void ThemeDrawMenuBar(PDRAW_CONTEXT pcontext, RECT* prcCurrent)
// {
//     /* Let the window manager paint the menu */
//     prcCurrent->top += PaintMenuBar(pcontext->hWnd,
//                                     pcontext->hDC,
//                                     pcontext->wi.cxWindowBorders,
//                                     pcontext->wi.cxWindowBorders,
//                                     prcCurrent->top,
//                                     pcontext->Active);
// }
//
// static void ThemeDrawScrollBarsGrip(PDRAW_CONTEXT pcontext, RECT* prcCurrent)
// {
//     RECT rcPart;
//     HWND hwndParent;
//     RECT ParentClientRect;
//     DWORD ParentStyle;
//
//     rcPart = *prcCurrent;
//
//     if (pcontext->wi.dwExStyle & WS_EX_LEFTSCROLLBAR)
//        rcPart.right = rcPart.left + GetSystemMetrics(SM_CXVSCROLL);
//     else
//        rcPart.left = rcPart.right - GetSystemMetrics(SM_CXVSCROLL);
//
//     rcPart.top = rcPart.bottom - GetSystemMetrics(SM_CYHSCROLL);
//
//     FillRect(pcontext->hDC, &rcPart, GetSysColorBrush(COLOR_BTNFACE));
//
//     hwndParent = GetParent(pcontext->hWnd);
//     GetClientRect(hwndParent, &ParentClientRect);
//     ParentStyle = GetWindowLongW(hwndParent, GWL_STYLE);
//
//     if (HASSIZEGRIP(pcontext->wi.dwStyle, pcontext->wi.dwExStyle, ParentStyle, pcontext->wi.rcWindow, ParentClientRect))
//     {
//         int iState;
//         if (pcontext->wi.dwExStyle & WS_EX_LEFTSCROLLBAR)
//             iState = pcontext->wi.dwExStyle & WS_EX_LEFTSCROLLBAR;
//         else
//             iState = SZB_RIGHTALIGN;
//         DrawThemeBackground(pcontext->scrolltheme, pcontext->hDC, SBP_SIZEBOX, iState, &rcPart, NULL);
//     }
// }
//
// static void
// ThemePaintWindow(PDRAW_CONTEXT pcontext, RECT* prcCurrent, BOOL bDoDoubleBuffering)
// {
//     if (!(pcontext->wi.dwStyle & WS_VISIBLE))
//         return;
//
//     if ((pcontext->wi.dwStyle & WS_CAPTION)==WS_CAPTION)
//     {
//         if (bDoDoubleBuffering)
//             ThemeStartBufferedPaint(pcontext, prcCurrent->right, pcontext->CaptionHeight);
//         ThemeDrawCaption(pcontext, prcCurrent);
//         if (bDoDoubleBuffering)
//             ThemeEndBufferedPaint(pcontext, 0, 0, prcCurrent->right, pcontext->CaptionHeight);
//         ThemeDrawBorders(pcontext, prcCurrent);
//     }
//     else
//     {
//         DrawClassicFrame(pcontext, prcCurrent);
//     }
//
//     if (pcontext->wi.dwStyle & WS_MINIMIZE)
//         return;
//
//     if (HAS_MENU(pcontext->hWnd, pcontext->wi.dwStyle))
//         ThemeDrawMenuBar(pcontext, prcCurrent);
//
//     if (pcontext->wi.dwExStyle & WS_EX_CLIENTEDGE)
//         DrawEdge(pcontext->hDC, prcCurrent, EDGE_SUNKEN, BF_RECT | BF_ADJUST);
//
//     if ((pcontext->wi.dwStyle & WS_HSCROLL) && IsScrollBarVisible(pcontext->hWnd, OBJID_HSCROLL))
//         ThemeDrawScrollBar(pcontext, SB_HORZ , NULL);
//
//     if ((pcontext->wi.dwStyle & WS_VSCROLL) && IsScrollBarVisible(pcontext->hWnd, OBJID_VSCROLL))
//         ThemeDrawScrollBar(pcontext, SB_VERT, NULL);
//
//     if ((pcontext->wi.dwStyle & (WS_HSCROLL|WS_VSCROLL)) == (WS_HSCROLL|WS_VSCROLL) &&
//         IsScrollBarVisible(pcontext->hWnd, OBJID_HSCROLL) &&
//         IsScrollBarVisible(pcontext->hWnd, OBJID_VSCROLL))
//     {
//         ThemeDrawScrollBarsGrip(pcontext, prcCurrent);
//     }
// }
//
// /*
//  * Message handlers
//  */
//
// static LRESULT
// ThemeHandleNCPaint(HWND hWnd, HRGN hRgn)
// {
//     DRAW_CONTEXT context;
//     RECT rcCurrent;
//
//     ThemeInitDrawContext(&context, hWnd, hRgn);
//
//     rcCurrent = context.wi.rcWindow;
//     OffsetRect( &rcCurrent, -context.wi.rcWindow.left, -context.wi.rcWindow.top);
//
//     ThemePaintWindow(&context, &rcCurrent, TRUE);
//     ThemeCleanupDrawContext(&context);
//
//     return 0;
// }
//
// static LRESULT
// ThemeHandleNcMouseMove(HWND hWnd, DWORD ht, POINT* pt)
// {
//     DRAW_CONTEXT context;
//     TRACKMOUSEEVENT tme;
//     DWORD style;
//     PWND_DATA pwndData;
//
//     /* First of all check if we have something to do here */
//     style = GetWindowLongW(hWnd, GWL_STYLE);
//     if ((style & (WS_CAPTION|WS_HSCROLL|WS_VSCROLL))==0)
//         return 0;
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return 0;
//
//     /* Begin tracking in the non client area if we are not tracking yet */
//     tme.cbSize = sizeof(TRACKMOUSEEVENT);
//     tme.dwFlags = TME_QUERY;
//     tme.hwndTrack  = hWnd;
//     TrackMouseEvent(&tme);
//     if (tme.dwFlags != (TME_LEAVE | TME_NONCLIENT))
//     {
//         tme.hwndTrack  = hWnd;
//         tme.dwFlags = TME_LEAVE | TME_NONCLIENT;
//         TrackMouseEvent(&tme);
//     }
//
//     ThemeInitDrawContext(&context, hWnd, 0);
//     if (context.wi.dwStyle & WS_SYSMENU)
//     {
//         if (HT_ISBUTTON(ht) || HT_ISBUTTON(pwndData->lastHitTest))
//             ThemeDrawCaptionButtons(&context, ht, 0);
//     }
//
//    if (context.wi.dwStyle & WS_HSCROLL)
//    {
//        if (ht == HTHSCROLL || pwndData->lastHitTest == HTHSCROLL)
//            ThemeDrawScrollBar(&context, SB_HORZ , ht == HTHSCROLL ? pt : NULL);
//    }
//
//     if (context.wi.dwStyle & WS_VSCROLL)
//     {
//         if (ht == HTVSCROLL || pwndData->lastHitTest == HTVSCROLL)
//             ThemeDrawScrollBar(&context, SB_VERT, ht == HTVSCROLL ? pt : NULL);
//     }
//     ThemeCleanupDrawContext(&context);
//
//     pwndData->lastHitTest = ht;
//
//     return 0;
// }
//
// static LRESULT
// ThemeHandleNcMouseLeave(HWND hWnd)
// {
//     DRAW_CONTEXT context;
//     DWORD style;
//     PWND_DATA pwndData;
//
//     /* First of all check if we have something to do here */
//     style = GetWindowLongW(hWnd, GWL_STYLE);
//     if ((style & (WS_CAPTION|WS_HSCROLL|WS_VSCROLL))==0)
//         return 0;
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return 0;
//
//     ThemeInitDrawContext(&context, hWnd, 0);
//     if (context.wi.dwStyle & WS_SYSMENU && HT_ISBUTTON(pwndData->lastHitTest))
//         ThemeDrawCaptionButtons(&context, 0, 0);
//
//    if (context.wi.dwStyle & WS_HSCROLL && pwndData->lastHitTest == HTHSCROLL)
//         ThemeDrawScrollBar(&context, SB_HORZ,  NULL);
//
//     if (context.wi.dwStyle & WS_VSCROLL && pwndData->lastHitTest == HTVSCROLL)
//         ThemeDrawScrollBar(&context, SB_VERT, NULL);
//
//     ThemeCleanupDrawContext(&context);
//
//     pwndData->lastHitTest = HTNOWHERE;
//
//     return 0;
// }
//
// static VOID
// ThemeHandleButton(HWND hWnd, WPARAM wParam)
// {
//     MSG Msg;
//     BOOL Pressed = TRUE;
//     WPARAM SCMsg, ht;
//     ULONG Style;
//     DRAW_CONTEXT context;
//     PWND_DATA pwndData;
//
//     Style = GetWindowLongW(hWnd, GWL_STYLE);
//     if (!((Style & WS_CAPTION) && (Style & WS_SYSMENU)))
//         return ;
//
//     switch (wParam)
//     {
//         case HTCLOSE:
//             SCMsg = SC_CLOSE;
//             break;
//         case HTMINBUTTON:
//             if (!(Style & WS_MINIMIZEBOX))
//                 return;
//             SCMsg = ((Style & WS_MINIMIZE) ? SC_RESTORE : SC_MINIMIZE);
//             break;
//         case HTMAXBUTTON:
//             if (!(Style & WS_MAXIMIZEBOX))
//                 return;
//             SCMsg = ((Style & WS_MAXIMIZE) ? SC_RESTORE : SC_MAXIMIZE);
//             break;
//         default :
//             return;
//     }
//
//     /* Get theme data for this window */
//     pwndData = ThemeGetWndData(hWnd);
//     if (pwndData == NULL)
//         return;
//
//     ThemeInitDrawContext(&context, hWnd, 0);
//     ThemeDrawCaptionButtons(&context, 0,  wParam);
//     pwndData->lastHitTest = wParam;
//
//     SetCapture(hWnd);
//
//     ht = wParam;
//
//     for (;;)
//     {
//         if (GetMessageW(&Msg, 0, WM_MOUSEFIRST, WM_MOUSELAST) <= 0)
//             break;
//
//         if (Msg.message == WM_LBUTTONUP)
//             break;
//
//         if (Msg.message != WM_MOUSEMOVE)
//             continue;
//
//         ht = SendMessage(hWnd, WM_NCHITTEST, 0, MAKELPARAM(Msg.pt.x, Msg.pt.y));
//         Pressed = (ht == wParam);
//
//         /* Only draw the buttons if the hit test changed */
//         if (ht != pwndData->lastHitTest &&
//             (HT_ISBUTTON(ht) || HT_ISBUTTON(pwndData->lastHitTest)))
//         {
//             ThemeDrawCaptionButtons(&context, 0, Pressed ? wParam: 0);
//             pwndData->lastHitTest = ht;
//         }
//     }
//
//     ThemeDrawCaptionButtons(&context, ht, 0);
//     ThemeCleanupDrawContext(&context);
//
//     ReleaseCapture();
//
//     if (Pressed)
//         SendMessageW(hWnd, WM_SYSCOMMAND, SCMsg, 0);
// }
//
// static LRESULT
// DefWndNCHitTest(HWND hWnd, POINT Point)
// {
//     RECT WindowRect;
//     POINT ClientPoint;
//     WINDOWINFO wi;
//
//     wi.cbSize = sizeof(wi);
//     GetWindowInfo(hWnd, &wi);
//
//     if (!PtInRect(&wi.rcWindow, Point))
//     {
//         return HTNOWHERE;
//     }
//     WindowRect = wi.rcWindow;
//
//     if (UserHasWindowEdge(wi.dwStyle, wi.dwExStyle))
//     {
//         LONG XSize, YSize;
//
//         InflateRect(&WindowRect, -(int)wi.cxWindowBorders, -(int)wi.cyWindowBorders);
//         XSize = GetSystemMetrics(SM_CXSIZE) * GetSystemMetrics(SM_CXBORDER);
//         YSize = GetSystemMetrics(SM_CYSIZE) * GetSystemMetrics(SM_CYBORDER);
//         if (!PtInRect(&WindowRect, Point))
//         {
//             BOOL ThickFrame;
//
//             ThickFrame = (wi.dwStyle & WS_THICKFRAME);
//             if (Point.y < WindowRect.top)
//             {
//                 if (wi.dwStyle & WS_MINIMIZE)
//                     return HTCAPTION;
//                 if (!ThickFrame)
//                     return HTBORDER;
//                 if (Point.x < (WindowRect.left + XSize))
//                     return HTTOPLEFT;
//                 if (Point.x >= (WindowRect.right - XSize))
//                     return HTTOPRIGHT;
//                 return HTTOP;
//             }
//             if (Point.y >= WindowRect.bottom)
//             {
//                 if (wi.dwStyle & WS_MINIMIZE)
//                     return HTCAPTION;
//                 if (!ThickFrame)
//                     return HTBORDER;
//                 if (Point.x < (WindowRect.left + XSize))
//                     return HTBOTTOMLEFT;
//                 if (Point.x >= (WindowRect.right - XSize))
//                     return HTBOTTOMRIGHT;
//                 return HTBOTTOM;
//             }
//             if (Point.x < WindowRect.left)
//             {
//                 if (wi.dwStyle & WS_MINIMIZE)
//                     return HTCAPTION;
//                 if (!ThickFrame)
//                     return HTBORDER;
//                 if (Point.y < (WindowRect.top + YSize))
//                     return HTTOPLEFT;
//                 if (Point.y >= (WindowRect.bottom - YSize))
//                     return HTBOTTOMLEFT;
//                 return HTLEFT;
//             }
//             if (Point.x >= WindowRect.right)
//             {
//                 if (wi.dwStyle & WS_MINIMIZE)
//                     return HTCAPTION;
//                 if (!ThickFrame)
//                     return HTBORDER;
//                 if (Point.y < (WindowRect.top + YSize))
//                     return HTTOPRIGHT;
//                 if (Point.y >= (WindowRect.bottom - YSize))
//                     return HTBOTTOMRIGHT;
//                 return HTRIGHT;
//             }
//         }
//     }
//     else
//     {
//         if (wi.dwExStyle & WS_EX_STATICEDGE)
//             InflateRect(&WindowRect, -GetSystemMetrics(SM_CXBORDER),
//                                      -GetSystemMetrics(SM_CYBORDER));
//         if (!PtInRect(&WindowRect, Point))
//             return HTBORDER;
//     }
//
//     if ((wi.dwStyle & WS_CAPTION) == WS_CAPTION)
//     {
//         if (wi.dwExStyle & WS_EX_TOOLWINDOW)
//             WindowRect.top += GetSystemMetrics(SM_CYSMCAPTION);
//         else
//             WindowRect.top += GetSystemMetrics(SM_CYCAPTION);
//
//         if (!PtInRect(&WindowRect, Point))
//         {
//             if (wi.dwStyle & WS_SYSMENU)
//             {
//                 PWND_DATA pwndData = ThemeGetWndData(hWnd);
//
//                 if (!(wi.dwExStyle & WS_EX_TOOLWINDOW))
//                 {
//                     // if (!(wi.dwExStyle & WS_EX_DLGMODALFRAME))
//                     // FIXME: The real test should check whether there is
//                     // an icon for the system window, and if so, do the
//                     // rect.left increase.
//                     // See win32ss/user/user32/windows/nonclient.c!DefWndNCHitTest
//                     // and win32ss/user/ntuser/nonclient.c!GetNCHitEx which does
//                     // the test better.
//                         WindowRect.left += GetSystemMetrics(SM_CXSMICON);
//                 }
//
//                 if (pwndData)
//                 {
//                     POINT pt = {Point.x - wi.rcWindow.left, Point.y - wi.rcWindow.top};
//                     if (PtInRect(&pwndData->rcCaptionButtons[CLOSEBUTTON], pt))
//                         return HTCLOSE;
//                     if (PtInRect(&pwndData->rcCaptionButtons[MAXBUTTON], pt))
//                         return HTMAXBUTTON;
//                     if (PtInRect(&pwndData->rcCaptionButtons[MINBUTTON], pt))
//                         return HTMINBUTTON;
//                 }
//             }
//             if (Point.x < WindowRect.left)
//                 return HTSYSMENU;
//             return HTCAPTION;
//         }
//     }
//
//     if (!(wi.dwStyle & WS_MINIMIZE))
//     {
//         HMENU menu;
//
//         ClientPoint = Point;
//         ScreenToClient(hWnd, &ClientPoint);
//         GetClientRect(hWnd, &wi.rcClient);
//
//         if (PtInRect(&wi.rcClient, ClientPoint))
//         {
//             return HTCLIENT;
//         }
//
//         if ((menu = GetMenu(hWnd)) && !(wi.dwStyle & WS_CHILD))
//         {
//             if (Point.x > 0 && Point.x < WindowRect.right && ClientPoint.y < 0)
//                 return HTMENU;
//         }
//
//         if (wi.dwExStyle & WS_EX_CLIENTEDGE)
//         {
//             InflateRect(&WindowRect, -2 * GetSystemMetrics(SM_CXBORDER),
//                         -2 * GetSystemMetrics(SM_CYBORDER));
//         }
//
//         if ((wi.dwStyle & WS_VSCROLL) && (wi.dwStyle & WS_HSCROLL) &&
//             (WindowRect.bottom - WindowRect.top) > GetSystemMetrics(SM_CYHSCROLL))
//         {
//             RECT ParentRect, TempRect = WindowRect, TempRect2 = WindowRect;
//             HWND Parent = GetParent(hWnd);
//
//             TempRect.bottom -= GetSystemMetrics(SM_CYHSCROLL);
//             if ((wi.dwExStyle & WS_EX_LEFTSCROLLBAR) != 0)
//                 TempRect.right = TempRect.left + GetSystemMetrics(SM_CXVSCROLL);
//             else
//                 TempRect.left = TempRect.right - GetSystemMetrics(SM_CXVSCROLL);
//             if (PtInRect(&TempRect, Point))
//                 return HTVSCROLL;
//
//             TempRect2.top = TempRect2.bottom - GetSystemMetrics(SM_CYHSCROLL);
//             if ((wi.dwExStyle & WS_EX_LEFTSCROLLBAR) != 0)
//                 TempRect2.left += GetSystemMetrics(SM_CXVSCROLL);
//             else
//                 TempRect2.right -= GetSystemMetrics(SM_CXVSCROLL);
//             if (PtInRect(&TempRect2, Point))
//                 return HTHSCROLL;
//
//             TempRect.top = TempRect2.top;
//             TempRect.bottom = TempRect2.bottom;
//             if (Parent)
//                 GetClientRect(Parent, &ParentRect);
//             if (PtInRect(&TempRect, Point) && HASSIZEGRIP(wi.dwStyle, wi.dwExStyle,
//                       GetWindowLongW(Parent, GWL_STYLE), wi.rcWindow, ParentRect))
//             {
//                 if ((wi.dwExStyle & WS_EX_LEFTSCROLLBAR) != 0)
//                     return HTBOTTOMLEFT;
//                 else
//                     return HTBOTTOMRIGHT;
//             }
//         }
//         else
//         {
//             if (wi.dwStyle & WS_VSCROLL)
//             {
//                 RECT TempRect = WindowRect;
//
//                 if ((wi.dwExStyle & WS_EX_LEFTSCROLLBAR) != 0)
//                     TempRect.right = TempRect.left + GetSystemMetrics(SM_CXVSCROLL);
//                 else
//                     TempRect.left = TempRect.right - GetSystemMetrics(SM_CXVSCROLL);
//                 if (PtInRect(&TempRect, Point))
//                     return HTVSCROLL;
//             }
//             else if (wi.dwStyle & WS_HSCROLL)
//             {
//                 RECT TempRect = WindowRect;
//                 TempRect.top = TempRect.bottom - GetSystemMetrics(SM_CYHSCROLL);
//                 if (PtInRect(&TempRect, Point))
//                     return HTHSCROLL;
//             }
//         }
//     }
//
//     return HTNOWHERE;
// }
//
// LRESULT __stdcall
// ThemeWndProc(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam, WNDPROC DefWndProc)
// {
//     switch(Msg)
//     {
//     case WM_NCPAINT:
//         return ThemeHandleNCPaint(hWnd, (HRGN)wParam);
//     //
//     // WM_NCUAHDRAWCAPTION : wParam are DC_* flags.
//     //
//     case WM_NCUAHDRAWCAPTION:
//     //
//     // WM_NCUAHDRAWFRAME : wParam is HDC, lParam are DC_ACTIVE and or DC_REDRAWHUNGWND.
//     //
//     case WM_NCUAHDRAWFRAME:
//     case WM_NCACTIVATE:
//
//         if ((GetWindowLongW(hWnd, GWL_STYLE) & WS_CAPTION) != WS_CAPTION)
//             return TRUE;
//
//         ThemeHandleNCPaint(hWnd, (HRGN)1);
//         return TRUE;
//     case WM_NCMOUSEMOVE:
//     {
//         POINT Point;
//         Point.x = GET_X_LPARAM(lParam);
//         Point.y = GET_Y_LPARAM(lParam);
//         return ThemeHandleNcMouseMove(hWnd, wParam, &Point);
//     }
//     case WM_NCMOUSELEAVE:
//         return ThemeHandleNcMouseLeave(hWnd);
//     case WM_NCLBUTTONDOWN:
//         switch (wParam)
//         {
//             case HTMINBUTTON:
//             case HTMAXBUTTON:
//             case HTCLOSE:
//             {
//                 ThemeHandleButton(hWnd, wParam);
//                 return 0;
//             }
//             default:
//                 return DefWndProc(hWnd, Msg, wParam, lParam);
//         }
//     case WM_NCHITTEST:
//     {
//         POINT Point;
//         Point.x = GET_X_LPARAM(lParam);
//         Point.y = GET_Y_LPARAM(lParam);
//         return DefWndNCHitTest(hWnd, Point);
//     }
//     case WM_SYSCOMMAND:
//     {
//         if ((wParam & 0xfff0) == SC_VSCROLL ||
//             (wParam & 0xfff0) == SC_HSCROLL)
//         {
//             POINT Pt;
//             Pt.x = (short)LOWORD(lParam);
//             Pt.y = (short)HIWORD(lParam);
//             NC_TrackScrollBar(hWnd, wParam, Pt);
//             return 0;
//         }
//         else
//         {
//             return DefWndProc(hWnd, Msg, wParam, lParam);
//         }
//     }
//     default:
//         return DefWndProc(hWnd, Msg, wParam, lParam);
//     }
// }
//
// static
// void
// DrawWindowForNCPreview(
//          HDC hDC,
//          PDRAW_CONTEXT pcontext,
//          INT left,
//          INT top,
//          INT right,
//          INT bottom,
//          INT clientAreaColor,
//               LPRECT prcClient)
// {
//     if (!hDC)
//         return;
//
//     if (!pcontext)
//         return;
//
//     DWORD dwStyle = pcontext->wi.dwStyle;
//     DWORD dwExStyle = pcontext->wi.dwExStyle;
//     pcontext->CaptionHeight = pcontext->wi.cyWindowBorders + GetThemeSysSize(pcontext->theme, dwExStyle & WS_EX_TOOLWINDOW ? SM_CYSMSIZE : SM_CYSIZE);
//     /* FIXME: still need to use ncmetrics from parameters for window border width */
//
//     RECT rcWindowPrev = { pcontext->wi.rcWindow.left, pcontext->wi.rcWindow.top, pcontext->wi.rcWindow.right, pcontext->wi.rcWindow.bottom };
//     RECT rcClientPrev = { pcontext->wi.rcClient.left, pcontext->wi.rcClient.top, pcontext->wi.rcClient.right, pcontext->wi.rcClient.bottom };
//     SetWindowPos(pcontext->hWnd, NULL, left, top, right - left, bottom - top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_DRAWFRAME | SWP_NOCOPYBITS);
//     RECT rcWindowNew = { left, top, right, bottom };
//     pcontext->wi.rcWindow = rcWindowNew;
//
//     BOOL hasVScrollBar = dwStyle & WS_VSCROLL;
//     if (hasVScrollBar)
//     {
//         SCROLLINFO dummyScrollInfo;
//         EnableScrollBar(pcontext->hWnd, SB_VERT, ESB_ENABLE_BOTH);
//
//         dummyScrollInfo.cbSize = sizeof(dummyScrollInfo);
//         dummyScrollInfo.fMask = SIF_DISABLENOSCROLL | SIF_POS | SIF_RANGE;
//         dummyScrollInfo.nMin = 0;
//         dummyScrollInfo.nMax = rcWindowNew.bottom - rcWindowNew.top;
//         dummyScrollInfo.nPos = 0;
//         SetScrollInfo(pcontext->hWnd, SB_VERT, &dummyScrollInfo, TRUE);
//     }
//
//     SetViewportOrgEx(hDC, rcWindowNew.left, rcWindowNew.top, NULL);
//
//     INT offsetX = -rcWindowNew.left;
//     INT offsetY = -rcWindowNew.top;
//     OffsetRect(&rcWindowNew, offsetX, offsetY);
//     ThemeCalculateCaptionButtonsPosEx(&pcontext->wi, pcontext->hWnd, pcontext->theme, pcontext->CaptionHeight - pcontext->wi.cyWindowBorders);
//
//     INT leftBorderInset = pcontext->wi.cxWindowBorders;
//     INT titleBarInset = pcontext->CaptionHeight; // + pcontext->wi.cyWindowBorders;
//     INT rightBorderInset = pcontext->wi.cxWindowBorders;
//     INT bottomBorderInset = pcontext->wi.cyWindowBorders;
//
//     RECT rcClientNew;
//     if (GetWindowRect(pcontext->hWnd, &rcClientNew))
//     {
//         rcClientNew.left += leftBorderInset;
//         rcClientNew.top += titleBarInset;
//         rcClientNew.right -= rightBorderInset;
//         rcClientNew.bottom -= bottomBorderInset;
//     }
//     pcontext->wi.rcClient = rcClientNew;
//
//     pcontext->wi.dwStyle &= ~(WS_HSCROLL | WS_VSCROLL);
//     ThemePaintWindow(pcontext, &rcWindowNew, FALSE);
//     pcontext->wi.dwStyle = dwStyle;
//
//     if (hasVScrollBar && IsScrollBarVisible(pcontext->hWnd, OBJID_VSCROLL))
//     {
//         SCROLLBARINFO sbi;
//         sbi.cbSize = sizeof(sbi);
//         GetScrollBarInfo(pcontext->hWnd, OBJID_VSCROLL, &sbi);
//         INT scWidth = sbi.rcScrollBar.right - sbi.rcScrollBar.left;
//
//         sbi.rcScrollBar.right = rcClientNew.right;
//         rcClientNew.right -= scWidth;
//         sbi.rcScrollBar.left = rcClientNew.right;
//
//         sbi.rcScrollBar.top = rcClientNew.top;
//         sbi.rcScrollBar.bottom = rcClientNew.bottom;
//
//         ThemeDrawScrollBarEx(pcontext, SB_VERT, &sbi, NULL);
//     }
//     pcontext->wi.rcClient = rcClientNew;
//
//     OffsetRect(&rcClientNew, -pcontext->wi.rcWindow.left, -pcontext->wi.rcWindow.top);
//
//     HBRUSH hbrWindow = GetThemeSysColorBrush(pcontext->theme, clientAreaColor);
//     FillRect(hDC, &rcClientNew, hbrWindow);
//     DeleteObject(hbrWindow);
//
//     pcontext->wi.rcWindow = rcWindowPrev;
//     pcontext->wi.rcClient = rcClientPrev;
//
//     SetViewportOrgEx(hDC, 0, 0, NULL);
//     if (prcClient != NULL)
//     {
//         prcClient->left = rcClientNew.left;
//         prcClient->top = rcClientNew.top;
//         prcClient->right = rcClientNew.right;
//         prcClient->bottom = rcClientNew.bottom;
//         OffsetRect(prcClient, -offsetX, -offsetY);
//     }
// }
//
// VOID
// SetWindowResourceText(
//          HWND hwnd,
//          UINT uID)
// {
//     LPWSTR lpszDestBuf = NULL, lpszResourceString = NULL;
//     size_t iStrSize = 0;
//
//     /* When passing a zero-length buffer size, LoadString() returns
//      * a read-only pointer buffer to the program's resource string. */
//     iStrSize = LoadStringW(hDllInst, uID, (LPWSTR)&lpszResourceString, 0);
//
//     if (lpszResourceString && ((lpszDestBuf = HeapAlloc(GetProcessHeap(), 0, (iStrSize + 1) * sizeof(WCHAR))) != NULL))
//     {
//         wcsncpy(lpszDestBuf, lpszResourceString, iStrSize);
//         lpszDestBuf[iStrSize] = UNICODE_NULL; // NULL-terminate the string
//
//         SetWindowTextW(hwnd, lpszDestBuf);
//         HeapFree(GetProcessHeap(), 0, lpszDestBuf);
//     }
// }
//
// HRESULT WINAPI DrawNCPreview(HDC hDC,
//                              DWORD DNCP_Flag,
//                              LPRECT prcPreview,
//                              LPCWSTR pszThemeFileName,
//                              LPCWSTR pszColorName,
//                              LPCWSTR pszSizeName,
//                              PNONCLIENTMETRICSW pncMetrics,
//                              COLORREF* lpaRgbValues)
// {
//     WNDCLASSEXW DummyPreviewWindowClass;
//     HWND hwndDummy;
//     HRESULT hres;
//     HTHEMEFILE hThemeFile;
//     DRAW_CONTEXT context;
//     LPWSTR szText;
//     int len;
//
//     /* Create a dummy window that will be used to trick the paint funtions */
//     memset(&DummyPreviewWindowClass, 0, sizeof(DummyPreviewWindowClass));
//     DummyPreviewWindowClass.cbSize = sizeof(DummyPreviewWindowClass);
//     DummyPreviewWindowClass.lpszClassName = L"DummyPreviewWindowClass";
//     DummyPreviewWindowClass.hbrBackground = (HBRUSH)(COLOR_WINDOW+1);
//     DummyPreviewWindowClass.hInstance = hDllInst;
//     DummyPreviewWindowClass.lpfnWndProc = DefWindowProcW;
//     if (!RegisterClassExW(&DummyPreviewWindowClass))
//         return E_FAIL;
//
//     hwndDummy = CreateWindowExW(WS_EX_DLGMODALFRAME, L"DummyPreviewWindowClass", NULL, WS_OVERLAPPEDWINDOW | WS_VSCROLL, 30, 30, 300, 150, 0, 0, hDllInst, NULL);
//     if (!hwndDummy)
//         return E_FAIL;
//
//     hres = OpenThemeFile(pszThemeFileName, pszColorName, pszSizeName, &hThemeFile,0);
//     if (FAILED(hres))
//         return hres;
//
//     /* Initialize the special draw context for the preview */
//     context.hDC = hDC;
//     context.hWnd = hwndDummy;
//     context.theme = OpenThemeDataFromFile(hThemeFile, hwndDummy, L"WINDOW", 0);
//     if (!context.theme)
//         return E_FAIL;
//     context.scrolltheme = OpenThemeDataFromFile(hThemeFile, hwndDummy, L"SCROLLBAR", 0);
//     if (!context.scrolltheme)
//         return E_FAIL;
//     context.wi.cbSize = sizeof(context.wi);
//     if (!GetWindowInfo(hwndDummy, &context.wi))
//         return E_FAIL;
//     context.wi.dwStyle |= WS_VISIBLE;
//
//     context.hRgn = CreateRectRgnIndirect(&context.wi.rcWindow);
//     RECT rcAdjPreview = { prcPreview->left, prcPreview->top, prcPreview->right, prcPreview->bottom };
//     INT previewWidth = rcAdjPreview.right - rcAdjPreview.left;
//     INT previewHeight = rcAdjPreview.bottom - rcAdjPreview.top;
//
//     /* Draw inactive preview window */
//     context.Active = FALSE;
//     SetWindowResourceText(hwndDummy, IDS_INACTIVEWIN);
//     DrawWindowForNCPreview(hDC, &context, rcAdjPreview.left, rcAdjPreview.top, rcAdjPreview.right - 17, rcAdjPreview.bottom - 20, COLOR_WINDOW, NULL);
//
//     /* Draw active preview window */
//     context.Active = TRUE;
//     SetWindowResourceText(hwndDummy, IDS_ACTIVEWIN);
//
//     DWORD textDrawFlags = DT_NOPREFIX | DT_SINGLELINE | DT_WORDBREAK;
//     RECT rcWindowClient;
//     DrawWindowForNCPreview(hDC, &context, rcAdjPreview.left + 10, rcAdjPreview.top + 22, rcAdjPreview.right, rcAdjPreview.bottom, COLOR_WINDOW, &rcWindowClient);
//     LOGFONTW lfText;
//     HFONT textFont = NULL;
//     if (SUCCEEDED(GetThemeSysFont(context.theme, TMT_MSGBOXFONT, &lfText)))
//         textFont = CreateFontIndirectW(&lfText);
//
//     if (textFont)
//         SelectFont(hDC, textFont);
//
//     HTHEME hBtnTheme = OpenThemeDataFromFile(hThemeFile, hwndDummy, L"BUTTON", OTD_NONCLIENT);
//     len = LoadStringW(hDllInst, IDS_WINTEXT, (LPWSTR)&szText, 0);
//     if (len > 0)
//     {
//         DTTOPTS dttOpts = { sizeof(dttOpts) };
//         dttOpts.dwFlags = DTT_TEXTCOLOR;
//         dttOpts.crText = GetThemeSysColor(context.theme, COLOR_WINDOWTEXT);
//
//         DrawThemeTextEx(hBtnTheme, hDC, BP_PUSHBUTTON, PBS_DEFAULTED, szText, len, DT_LEFT | DT_TOP | textDrawFlags, &rcWindowClient, &dttOpts);
//     }
//
//     /* Draw preview dialog window */
//     SetWindowResourceText(hwndDummy, IDS_MESSAGEBOX);
//     DWORD dwStyleNew = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_DLGFRAME;
//     SetWindowLongPtr(hwndDummy, GWL_STYLE, dwStyleNew);
//
//     if (!GetWindowInfo(hwndDummy, &context.wi))
//         return E_FAIL;
//
//     context.wi.dwStyle = WS_VISIBLE | dwStyleNew;
//
//     INT msgBoxHCenter = rcAdjPreview.left + (previewWidth / 2);
//     INT msgBoxVCenter = rcAdjPreview.top + (previewHeight / 2);
//
//     DrawWindowForNCPreview(hDC, &context, msgBoxHCenter - NC_PREVIEW_MSGBOX_HALF_WIDTH, msgBoxVCenter + NC_PREVIEW_MSGBOX_OFFSET_X, msgBoxHCenter + NC_PREVIEW_MSGBOX_HALF_WIDTH, msgBoxVCenter + NC_PREVIEW_MSGBOX_OFFSET_Y, COLOR_BTNFACE, &rcWindowClient);
//
//     /* Draw preview dialog button */
//     if (hBtnTheme)
//     {
//         INT btnCenterH = rcWindowClient.left + ((rcWindowClient.right - rcWindowClient.left) / 2);
//         INT btnCenterV = rcWindowClient.top + ((rcWindowClient.bottom - rcWindowClient.top) / 2);
//         RECT rcBtn = {btnCenterH - 40, btnCenterV - 15, btnCenterH + 40, btnCenterV + 15};
//         int btnPart = BP_PUSHBUTTON;
//         int btnState = PBS_DEFAULTED;
//         DrawThemeBackground(hBtnTheme, hDC, btnPart, btnState, &rcBtn, NULL);
//         MARGINS btnContentMargins;
//         if (GetThemeMargins(hBtnTheme, hDC, btnPart, btnState, TMT_CONTENTMARGINS, NULL, &btnContentMargins) == S_OK)
//         {
//             rcBtn.left += btnContentMargins.cxLeftWidth;
//             rcBtn.top += btnContentMargins.cyTopHeight;
//             rcBtn.right -= btnContentMargins.cxRightWidth;
//             rcBtn.bottom -= btnContentMargins.cyBottomHeight;
//         }
//
//         LOGFONTW lfBtn;
//         if ((GetThemeFont(hBtnTheme, hDC, btnPart, btnState, TMT_FONT, &lfBtn) != S_OK) && textFont)
//             SelectFont(hDC, textFont);
//
//         len = LoadStringW(hDllInst, IDS_OK, (LPWSTR)&szText, 0);
//         if (len > 0)
//             DrawThemeText(hBtnTheme, hDC, btnPart, btnState, szText, len, DT_CENTER | DT_VCENTER | textDrawFlags, 0, &rcBtn);
//         CloseThemeData(hBtnTheme);
//     }
//
//     context.hDC = NULL;
//     CloseThemeData (context.theme);
//     CloseThemeData (context.scrolltheme);
//     ThemeCleanupDrawContext(&context);
//
//     /* Cleanup */
//     DestroyWindow(hwndDummy);
//     UnregisterClassW(L"DummyPreviewWindowClass", hDllInst);
//
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
