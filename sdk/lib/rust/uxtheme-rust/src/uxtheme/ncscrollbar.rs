// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::uxtheme::draw::DrawThemeBackground;
use core::ffi::c_void;
unsafe extern "C" fn ScreenToWindow(hWnd: HWND, pt: *mut POINT) {
    let mut rcWnd: RECT = core::mem::zeroed();
    GetWindowRect(hWnd, core::ptr::addr_of_mut!(rcWnd));
    (*pt).x -= rcWnd.left;
    (*pt).y -= rcWnd.top;
}
unsafe extern "C" fn SCROLL_IsVertical(hwnd: HWND, nBar: INT) -> BOOL {
    match (nBar) as u32 {
        SB_HORZ => {
            return (FALSE) as BOOL;
        }
        SB_VERT => {
            return (TRUE) as BOOL;
        }
        _ => {
            assert!(((FALSE) != 0));
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn SCROLL_getObjectId(nBar: INT) -> LONG {
    match (nBar) as u32 {
        SB_HORZ => return OBJID_HSCROLL,
        SB_VERT => return OBJID_VSCROLL,
        _ => {
            assert!(((FALSE) != 0));
            return 0;
        }
    }
}
unsafe extern "C" fn SCROLL_PtInRectEx(lpRect: LPRECT, pt: POINT, vertical: BOOL) -> BOOL {
    let mut rect: RECT = *lpRect;
    let mut scrollbarWidth: i32 = 0;
    if vertical != 0 {
        scrollbarWidth = (*lpRect).right - (*lpRect).left;
        rect.left -= scrollbarWidth * 8;
        rect.right += scrollbarWidth * 8;
        rect.top -= scrollbarWidth * 2;
        rect.bottom += scrollbarWidth * 2;
    } else {
        scrollbarWidth = (*lpRect).bottom - (*lpRect).top;
        rect.left -= scrollbarWidth * 2;
        rect.right += scrollbarWidth * 2;
        rect.top -= scrollbarWidth * 8;
        rect.bottom += scrollbarWidth * 8;
    }
    return PtInRect(core::ptr::addr_of_mut!(rect) as LPCRECT, pt);
}
unsafe extern "C" fn SCROLL_HitTest(hwnd: HWND, psbi: *mut SCROLLBARINFO, vertical: BOOL, mut pt: POINT, bDragging: BOOL) -> SCROLL_HITTEST {
    if (bDragging != 0 && SCROLL_PtInRectEx(&raw mut (*psbi).rcScrollBar, pt, vertical) == 0)
        || PtInRect(&raw mut (*psbi).rcScrollBar as LPCRECT, pt) == 0
    {
        return SCROLL_NOWHERE;
    }

    if vertical != 0 {
        if pt.y < (*psbi).rcScrollBar.top as core::ffi::c_int + (*psbi).dxyLineButton {
            return SCROLL_TOP_ARROW;
        }
        if pt.y >= (*psbi).rcScrollBar.bottom as core::ffi::c_int - (*psbi).dxyLineButton {
            return SCROLL_BOTTOM_ARROW;
        }
        if (*psbi).xyThumbTop == 0 {
            return SCROLL_TOP_RECT;
        }
        pt.y -= (*psbi).rcScrollBar.top;
        if pt.y < (*psbi).xyThumbTop {
            return SCROLL_TOP_RECT;
        }
        if pt.y >= (*psbi).xyThumbBottom {
            return SCROLL_BOTTOM_RECT;
        }
    } else {
        if pt.x < (*psbi).rcScrollBar.left as core::ffi::c_int + (*psbi).dxyLineButton {
            return SCROLL_TOP_ARROW;
        }
        if pt.x >= (*psbi).rcScrollBar.right as core::ffi::c_int - (*psbi).dxyLineButton {
            return SCROLL_BOTTOM_ARROW;
        }
        if (*psbi).xyThumbTop == 0 {
            return SCROLL_TOP_RECT;
        }
        pt.x -= (*psbi).rcScrollBar.left;
        if pt.x < (*psbi).xyThumbTop {
            return SCROLL_TOP_RECT;
        }
        if pt.x >= (*psbi).xyThumbBottom {
            return SCROLL_BOTTOM_RECT;
        }
    }
    return SCROLL_THUMB;
}
unsafe extern "C" fn SCROLL_ThemeDrawPart(pcontext: PDRAW_CONTEXT, iPartId: ::core::ffi::c_int, mut iStateId: ::core::ffi::c_int, psbi: *mut SCROLLBARINFO, htCurrent: ::core::ffi::c_int, htDown: ::core::ffi::c_int, htHot: ::core::ffi::c_int, r: *mut RECT) {
    if (*r).right <= (*r).left || (*r).bottom <= (*r).top {
        return;
    }
    if ((*psbi).rgstate[htCurrent as usize] & STATE_SYSTEM_UNAVAILABLE as DWORD) != 0 {
        iStateId += BUTTON_DISABLED as ::core::ffi::c_int - BUTTON_NORMAL as ::core::ffi::c_int;
    } else if htHot == htCurrent {
        iStateId += BUTTON_HOT as ::core::ffi::c_int - BUTTON_NORMAL as ::core::ffi::c_int;
    } else if htDown == htCurrent {
        iStateId += BUTTON_PRESSED as ::core::ffi::c_int - BUTTON_NORMAL as ::core::ffi::c_int;
    }
    DrawThemeBackground(
        (*pcontext).scrolltheme,
        (*pcontext).hDC,
        iPartId,
        iStateId,
        r,
        ::core::ptr::null::<RECT>(),
    );
}
unsafe extern "C" fn SCROLL_DrawArrows(pcontext: PDRAW_CONTEXT, psbi: *mut SCROLLBARINFO, vertical: BOOL, htDown: ::core::ffi::c_int, htHot: ::core::ffi::c_int) {
    let mut r: RECT = core::mem::zeroed();
    let mut iStateId: ::core::ffi::c_int = 0;
    r = (*psbi).rcScrollBar;
    if vertical != 0 {
        r.bottom = (r.top as ::core::ffi::c_int + (*psbi).dxyLineButton) as LONG;
        iStateId = ABS_UPNORMAL as ::core::ffi::c_int;
    } else {
        r.right = (r.left as ::core::ffi::c_int + (*psbi).dxyLineButton) as LONG;
        iStateId = ABS_LEFTNORMAL as ::core::ffi::c_int;
    }
    SCROLL_ThemeDrawPart(
        pcontext,
        SBP_ARROWBTN as ::core::ffi::c_int,
        iStateId,
        psbi,
        SCROLL_TOP_ARROW as ::core::ffi::c_int,
        htDown,
        htHot,
        core::ptr::addr_of_mut!(r),
    );
    r = (*psbi).rcScrollBar;
    if vertical != 0 {
        r.top = (r.bottom as ::core::ffi::c_int - (*psbi).dxyLineButton) as LONG;
        iStateId = ABS_DOWNNORMAL as ::core::ffi::c_int;
    } else {
        iStateId = ABS_RIGHTNORMAL as ::core::ffi::c_int;
        r.left = (r.right as ::core::ffi::c_int - (*psbi).dxyLineButton) as LONG;
    }
    SCROLL_ThemeDrawPart(
        pcontext,
        SBP_ARROWBTN as ::core::ffi::c_int,
        iStateId,
        psbi,
        SCROLL_BOTTOM_ARROW as ::core::ffi::c_int,
        htDown,
        htHot,
        core::ptr::addr_of_mut!(r),
    );
}
unsafe extern "C" fn SCROLL_DrawInterior(pcontext: PDRAW_CONTEXT, psbi: *mut SCROLLBARINFO, mut thumbPos: INT, vertical: BOOL, htDown: ::core::ffi::c_int, htHot: ::core::ffi::c_int) {
    let mut r: RECT = core::mem::zeroed();
    let mut rcPart: RECT = core::mem::zeroed();
    r = (*psbi).rcScrollBar;
    if vertical != 0 {
        if thumbPos != 0 {
            thumbPos += ((*pcontext).wi.rcClient.top - (*pcontext).wi.rcWindow.top) as ::core::ffi::c_int;
        }
        r.top += (*psbi).dxyLineButton;
        r.bottom -= (*psbi).dxyLineButton;
    } else {
        if thumbPos != 0 {
            thumbPos += ((*pcontext).wi.rcClient.left - (*pcontext).wi.rcWindow.left) as ::core::ffi::c_int;
        }
        r.left += (*psbi).dxyLineButton;
        r.right -= (*psbi).dxyLineButton;
    }

    if r.right <= r.left || r.bottom <= r.top {
        return;
    }

    if thumbPos == 0 {
        rcPart = r;
        SCROLL_ThemeDrawPart(
            pcontext,
            if vertical != 0 { (SBP_UPPERTRACKVERT) as i32 } else { (SBP_UPPERTRACKHORZ) as i32 },
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_THUMB) as i32,
            0,
            0,
            &raw mut rcPart,
        );
        return;
    }

    if vertical != 0 {
        rcPart = r;
        rcPart.bottom = thumbPos as LONG;
        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_LOWERTRACKVERT) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_TOP_RECT) as i32,
            htDown,
            htHot,
            &raw mut rcPart,
        );
        r.top = rcPart.bottom;

        rcPart = r;
        rcPart.top += (*psbi).xyThumbBottom - (*psbi).xyThumbTop;
        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_UPPERTRACKVERT) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_BOTTOM_RECT) as i32,
            htDown,
            htHot,
            &raw mut rcPart,
        );
        r.bottom = rcPart.top;

        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_THUMBBTNVERT) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_THUMB) as i32,
            htDown,
            htHot,
            &raw mut r,
        );
        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_GRIPPERVERT) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_THUMB) as i32,
            htDown,
            htHot,
            &raw mut r,
        );
    } else {
        rcPart = r;
        rcPart.right = thumbPos as LONG;
        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_LOWERTRACKHORZ) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_TOP_RECT) as i32,
            htDown,
            htHot,
            &raw mut rcPart,
        );
        r.left = rcPart.right;

        rcPart = r;
        rcPart.left += (*psbi).xyThumbBottom - (*psbi).xyThumbTop;
        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_UPPERTRACKHORZ) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_BOTTOM_RECT) as i32,
            htDown,
            htHot,
            &raw mut rcPart,
        );
        r.right = rcPart.left;

        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_THUMBBTNHORZ) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_THUMB) as i32,
            htDown,
            htHot,
            &raw mut r,
        );
        SCROLL_ThemeDrawPart(
            pcontext,
            (SBP_GRIPPERHORZ) as i32,
            (BUTTON_NORMAL) as i32,
            psbi,
            (SCROLL_THUMB) as i32,
            htDown,
            htHot,
            &raw mut r,
        );
    }
}
unsafe extern "C" fn SCROLL_DrawMovingThumb(pwndData: PWND_DATA, pcontext: PDRAW_CONTEXT, psbi: *mut SCROLLBARINFO, vertical: BOOL) {
    let mut pos: INT = (*pwndData).SCROLL_TrackingPos;
    let mut max_size: INT;
    if vertical != 0 {
        max_size = (*psbi).rcScrollBar.bottom - (*psbi).rcScrollBar.top;
    } else {
        max_size = (*psbi).rcScrollBar.right - (*psbi).rcScrollBar.left;
    }
    max_size -= (*psbi).xyThumbBottom - (*psbi).xyThumbTop + (*psbi).dxyLineButton as INT;
    if pos < (*psbi).dxyLineButton as INT {
        pos = (*psbi).dxyLineButton as INT;
    } else if pos > max_size {
        pos = max_size;
    }
    SCROLL_DrawInterior(pcontext, psbi, pos, vertical, (SCROLL_THUMB) as i32, 0);
    (*pwndData).SCROLL_MovingThumb = ((*pwndData).SCROLL_MovingThumb == 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ThemeDrawScrollBarEx(pcontext: PDRAW_CONTEXT, nBar: INT, psbi: PSCROLLBARINFO, pt: *mut POINT) {
    let mut si: SCROLLINFO = core::mem::zeroed();
    let mut vertical: BOOL;
    let mut htHot: SCROLL_HITTEST = SCROLL_NOWHERE;
    let mut pwndData: PWND_DATA;

    pwndData = ThemeGetWndData((*pcontext).hWnd);
    if pwndData.is_null() {
        return;
    }

    if !(*pwndData).SCROLL_TrackingWin.is_null() {
        return;
    }

    si.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
    si.fMask = SIF_ALL as UINT;
    GetScrollInfo((*pcontext).hWnd, nBar as ::core::ffi::c_int, core::ptr::addr_of_mut!(si));
    vertical = SCROLL_IsVertical((*pcontext).hWnd, nBar);
    if (*psbi).rgstate[SCROLL_TOP_ARROW as usize] & STATE_SYSTEM_UNAVAILABLE as DWORD != 0
        && (*psbi).rgstate[SCROLL_BOTTOM_ARROW as usize] & STATE_SYSTEM_UNAVAILABLE as DWORD != 0
    {
        (*psbi).xyThumbTop = 0;
    }

    OffsetRect(
        core::ptr::addr_of_mut!((*psbi).rcScrollBar),
        -(*pcontext).wi.rcWindow.left,
        -(*pcontext).wi.rcWindow.top,
    );

    if !pt.is_null() {
        ScreenToWindow((*pcontext).hWnd, pt);
        htHot = SCROLL_HitTest(
            (*pcontext).hWnd,
            psbi,
            vertical,
            *pt,
            (FALSE) as BOOL,
        );
    }

    if IsRectEmpty(core::ptr::addr_of_mut!((*psbi).rcScrollBar) as LPCRECT) != 0 {
        return;
    }

    SCROLL_DrawArrows(
        pcontext,
        psbi,
        vertical,
        0,
        htHot as ::core::ffi::c_int,
    );
    SCROLL_DrawInterior(
        pcontext,
        psbi,
        (*psbi).xyThumbTop as INT,
        vertical,
        0,
        htHot as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ThemeDrawScrollBar(pcontext: PDRAW_CONTEXT, nBar: INT, pt: *mut POINT) {
    let mut sbi: SCROLLBARINFO = core::mem::zeroed();
    if (nBar == (SB_VERT as INT) && ((*pcontext).wi.dwStyle & WS_VSCROLL as DWORD) == 0)
        || (nBar == (SB_HORZ as INT) && ((*pcontext).wi.dwStyle & WS_HSCROLL as DWORD) == 0)
    {
        return;
    }
    sbi.cbSize = ::core::mem::size_of::<SCROLLBARINFO>() as DWORD;
    GetScrollBarInfo((*pcontext).hWnd, SCROLL_getObjectId(nBar), &raw mut sbi);
    ThemeDrawScrollBarEx(pcontext, nBar, &raw mut sbi, pt);
}
unsafe extern "C" fn SCROLL_ClipPos(lpRect: LPRECT, mut pt: POINT) -> POINT {
    if pt.x < (*lpRect).left {
        pt.x = (*lpRect).left;
    } else if pt.x > (*lpRect).right {
        pt.x = (*lpRect).right;
    }

    if pt.y < (*lpRect).top {
        pt.y = (*lpRect).top;
    } else if pt.y > (*lpRect).bottom {
        pt.y = (*lpRect).bottom;
    }

    pt
}
unsafe extern "C" fn SCROLL_GetThumbVal(
    psi: *mut SCROLLINFO,
    rect: *mut RECT,
    vertical: BOOL,
    mut pos: INT,
) -> UINT {
    let mut thumbSize: INT;
    let mut pixels: INT = if vertical != 0 {
        (*rect).bottom - (*rect).top
    } else {
        (*rect).right - (*rect).left
    };
    let mut range: INT;

    pixels -= 2 * (GetSystemMetrics((SM_CXVSCROLL as i32)) - (SCROLL_ARROW_THUMB_OVERLAP as i32));
    if pixels <= 0 {
        return (*psi).nMin as UINT;
    }

    if (*psi).nPage != 0 {
        thumbSize = MulDiv(
            pixels,
            (*psi).nPage as INT,
            (*psi).nMax - (*psi).nMin + 1,
        );
        if thumbSize < (SCROLL_MIN_THUMB as INT) {
            thumbSize = (SCROLL_MIN_THUMB) as INT;
        }
    } else {
        thumbSize = GetSystemMetrics((SM_CXVSCROLL as i32));
    }

    pixels -= thumbSize;
    if pixels <= 0 {
        return (*psi).nMin as UINT;
    }

    pos = max(
        0,
        pos - (GetSystemMetrics((SM_CXVSCROLL as i32)) - (SCROLL_ARROW_THUMB_OVERLAP as i32)),
    );
    if pos > pixels {
        pos = pixels;
    }

    if (*psi).nPage == 0 {
        range = (*psi).nMax - (*psi).nMin;
    } else {
        range = (*psi).nMax - (*psi).nMin - (*psi).nPage as INT + 1;
    }

    return ((*psi).nMin + MulDiv(pos, range, pixels)) as UINT;
}
unsafe extern "C" fn SCROLL_HandleScrollEvent(pwndData: PWND_DATA, hwnd: HWND, nBar: INT, msg: UINT, mut pt: POINT) {
    static mut prevPt: POINT = POINT { x: 0, y: 0 };
    static mut trackThumbPos: UINT = 0;
    static mut lastClickPos: INT = 0;
    static mut lastMousePos: INT = 0;

    let mut hittest: SCROLL_HITTEST = core::mem::zeroed();
    let mut hwndOwner: HWND = core::ptr::null_mut();
    let mut hwndCtl: HWND = core::ptr::null_mut();
    let mut vertical: BOOL = 0;
    let mut si: SCROLLINFO = core::mem::zeroed();
    let mut sbi: SCROLLBARINFO = core::mem::zeroed();
    let mut context: DRAW_CONTEXT = core::mem::zeroed();

    si.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
    sbi.cbSize = core::mem::size_of::<SCROLLBARINFO>() as DWORD;
    si.fMask = SIF_ALL as UINT;
    GetScrollInfo(hwnd, nBar, &raw mut si);
    GetScrollBarInfo(hwnd, SCROLL_getObjectId(nBar), &raw mut sbi);
    vertical = SCROLL_IsVertical(hwnd, nBar);
    if sbi.rgstate[SCROLL_TOP_ARROW as usize] & STATE_SYSTEM_UNAVAILABLE as DWORD != 0
        && sbi.rgstate[SCROLL_BOTTOM_ARROW as usize] & STATE_SYSTEM_UNAVAILABLE as DWORD != 0
    {
        return;
    }

    if (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int == SCROLL_NOWHERE as ::core::ffi::c_int
        && msg != WM_LBUTTONDOWN as UINT
    {
        return;
    }

    ThemeInitDrawContext(&raw mut context, hwnd, core::ptr::null_mut());

    OffsetRect(
        &raw mut sbi.rcScrollBar,
        -(context.wi.rcWindow.left as ::core::ffi::c_int),
        -(context.wi.rcWindow.top as ::core::ffi::c_int),
    );

    hwndOwner = if nBar == SB_CTL as INT {
        GetParent(hwnd)
    } else {
        hwnd
    };
    hwndCtl = if nBar == SB_CTL as INT {
        hwnd
    } else {
        core::ptr::null_mut()
    };

    if msg == WM_LBUTTONDOWN as UINT {
        HideCaret(hwnd);
        (*pwndData).SCROLL_trackVertical = vertical;
        hittest = SCROLL_HitTest(hwnd, &raw mut sbi, vertical, pt, (FALSE) as BOOL);
        (*pwndData).SCROLL_trackHitTest = hittest;
        lastClickPos = (if vertical != 0 {
            pt.y - sbi.rcScrollBar.top
        } else {
            pt.x - sbi.rcScrollBar.left
        }) as INT;
        lastMousePos = lastClickPos;
        trackThumbPos = sbi.xyThumbTop as UINT;
        prevPt = pt;
        SetCapture(hwnd);
    } else if msg == WM_MOUSEMOVE as UINT {
        hittest = SCROLL_HitTest(hwnd, &raw mut sbi, vertical, pt, (TRUE) as BOOL);
        prevPt = pt;
    } else if msg == WM_LBUTTONUP as UINT {
        hittest = SCROLL_NOWHERE;
        ReleaseCapture();
        if hwnd == GetFocus() {
            ShowCaret(hwnd);
        }
    } else if msg == WM_SYSTIMER as UINT {
        pt = prevPt;
        hittest = SCROLL_HitTest(hwnd, &raw mut sbi, vertical, pt, (FALSE) as BOOL);
    } else {
        return;
    }

    let trackKind = (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int;
    if trackKind == SCROLL_NOWHERE as ::core::ffi::c_int {
    } else if trackKind == SCROLL_TOP_ARROW as ::core::ffi::c_int {
        if hittest as ::core::ffi::c_int == (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int {
            SCROLL_DrawArrows(
                &raw mut context,
                &raw mut sbi,
                vertical,
                (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int,
                0,
            );
            if msg == WM_LBUTTONDOWN as UINT || msg == WM_SYSTIMER as UINT {
                SendMessageW(
                    hwndOwner,
                    (if vertical != 0 {
                        WM_VSCROLL
                    } else {
                        WM_HSCROLL
                    }) as UINT,
                    SB_LINEUP as WPARAM,
                    hwndCtl as LPARAM,
                );
            }
            SetSystemTimer(
                hwnd,
                (SCROLL_TIMER as UINT) as UINT_PTR,
                (if msg == WM_LBUTTONDOWN as UINT {
                    SCROLL_FIRST_DELAY
                } else {
                    SCROLL_REPEAT_DELAY
                }) as UINT,
                None,
            );
        } else {
            SCROLL_DrawArrows(
                &raw mut context,
                &raw mut sbi,
                vertical,
                0,
                0,
            );
            KillSystemTimer(hwnd, (SCROLL_TIMER) as UINT_PTR);
        }
    } else if trackKind == SCROLL_TOP_RECT as ::core::ffi::c_int {
        SCROLL_DrawInterior(
            &raw mut context,
            &raw mut sbi,
            sbi.xyThumbTop as INT,
            vertical,
            (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int,
            0,
        );
        if hittest as ::core::ffi::c_int == (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int {
            if msg == WM_LBUTTONDOWN as UINT || msg == WM_SYSTIMER as UINT {
                SendMessageW(
                    hwndOwner,
                    (if vertical != 0 {
                        WM_VSCROLL
                    } else {
                        WM_HSCROLL
                    }) as UINT,
                    SB_PAGEUP as WPARAM,
                    hwndCtl as LPARAM,
                );
            }
            SetSystemTimer(
                hwnd,
                (SCROLL_TIMER as UINT) as UINT_PTR,
                (if msg == WM_LBUTTONDOWN as UINT {
                    SCROLL_FIRST_DELAY
                } else {
                    SCROLL_REPEAT_DELAY
                }) as UINT,
                None,
            );
        } else {
            KillSystemTimer(hwnd, (SCROLL_TIMER) as UINT_PTR);
        }
    } else if trackKind == SCROLL_THUMB as ::core::ffi::c_int {
        if msg == WM_LBUTTONDOWN as UINT {
            (*pwndData).SCROLL_TrackingWin = hwnd;
            (*pwndData).SCROLL_TrackingBar = nBar;
            (*pwndData).SCROLL_TrackingPos = trackThumbPos
                .wrapping_add(lastMousePos as UINT)
                .wrapping_sub(lastClickPos as UINT) as INT;
            (*pwndData).SCROLL_TrackingVal = SCROLL_GetThumbVal(
                &raw mut si,
                &raw mut sbi.rcScrollBar,
                vertical,
                (*pwndData).SCROLL_TrackingPos,
            ) as INT;
            if (*pwndData).SCROLL_MovingThumb == 0 {
                SCROLL_DrawMovingThumb(pwndData, &raw mut context, &raw mut sbi, vertical);
            }
        } else if msg == WM_LBUTTONUP as UINT {
            if (*pwndData).SCROLL_MovingThumb != 0 {
                SCROLL_DrawMovingThumb(pwndData, &raw mut context, &raw mut sbi, vertical);
            }
            SCROLL_DrawInterior(
                &raw mut context,
                &raw mut sbi,
                sbi.xyThumbTop as INT,
                vertical,
                0,
                (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int,
            );
        } else {
            let mut pos: INT;
            if SCROLL_PtInRectEx(&raw mut sbi.rcScrollBar, pt, vertical) == 0 {
                pos = lastClickPos;
            } else {
                pt = SCROLL_ClipPos(&raw mut sbi.rcScrollBar, pt);
                pos = (if vertical != 0 {
                    pt.y - sbi.rcScrollBar.top
                } else {
                    pt.x - sbi.rcScrollBar.left
                }) as INT;
            }
            if pos != lastMousePos || (*pwndData).SCROLL_MovingThumb == 0 {
                if (*pwndData).SCROLL_MovingThumb != 0 {
                    SCROLL_DrawMovingThumb(pwndData, &raw mut context, &raw mut sbi, vertical);
                }
                lastMousePos = pos;
                (*pwndData).SCROLL_TrackingPos = trackThumbPos
                    .wrapping_add(pos as UINT)
                    .wrapping_sub(lastClickPos as UINT) as INT;
                (*pwndData).SCROLL_TrackingVal = SCROLL_GetThumbVal(
                    &raw mut si,
                    &raw mut sbi.rcScrollBar,
                    vertical,
                    (*pwndData).SCROLL_TrackingPos,
                ) as INT;
                SendMessageW(
                    hwndOwner,
                    (if vertical != 0 {
                        WM_VSCROLL
                    } else {
                        WM_HSCROLL
                    }) as UINT,
                    MAKEWPARAM!(
                        SB_THUMBTRACK as WORD,
                        (*pwndData).SCROLL_TrackingVal as WORD,
                    ) as WPARAM,
                    hwndCtl as LPARAM,
                );
                if (*pwndData).SCROLL_MovingThumb == 0 {
                    SCROLL_DrawMovingThumb(pwndData, &raw mut context, &raw mut sbi, vertical);
                }
            }
        }
    } else if trackKind == SCROLL_BOTTOM_RECT as ::core::ffi::c_int {
        if hittest as ::core::ffi::c_int == (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int {
            SCROLL_DrawInterior(
                &raw mut context,
                &raw mut sbi,
                sbi.xyThumbTop as INT,
                vertical,
                (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int,
                0,
            );
            if msg == WM_LBUTTONDOWN as UINT || msg == WM_SYSTIMER as UINT {
                SendMessageW(
                    hwndOwner,
                    (if vertical != 0 {
                        WM_VSCROLL
                    } else {
                        WM_HSCROLL
                    }) as UINT,
                    SB_PAGEDOWN as WPARAM,
                    hwndCtl as LPARAM,
                );
            }
            SetSystemTimer(
                hwnd,
                (SCROLL_TIMER as UINT) as UINT_PTR,
                (if msg == WM_LBUTTONDOWN as UINT {
                    SCROLL_FIRST_DELAY
                } else {
                    SCROLL_REPEAT_DELAY
                }) as UINT,
                None,
            );
        } else {
            SCROLL_DrawInterior(
                &raw mut context,
                &raw mut sbi,
                sbi.xyThumbTop as INT,
                vertical,
                0,
                0,
            );
            KillSystemTimer(hwnd, (SCROLL_TIMER) as UINT_PTR);
        }
    } else if trackKind == SCROLL_BOTTOM_ARROW as ::core::ffi::c_int {
        if hittest as ::core::ffi::c_int == (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int {
            SCROLL_DrawArrows(
                &raw mut context,
                &raw mut sbi,
                vertical,
                (*pwndData).SCROLL_trackHitTest as ::core::ffi::c_int,
                0,
            );
            if msg == WM_LBUTTONDOWN as UINT || msg == WM_SYSTIMER as UINT {
                SendMessageW(
                    hwndOwner,
                    (if vertical != 0 {
                        WM_VSCROLL
                    } else {
                        WM_HSCROLL
                    }) as UINT,
                    SB_LINEDOWN as WPARAM,
                    hwndCtl as LPARAM,
                );
            }
            SetSystemTimer(
                hwnd,
                (SCROLL_TIMER as UINT) as UINT_PTR,
                (if msg == WM_LBUTTONDOWN as UINT {
                    SCROLL_FIRST_DELAY
                } else {
                    SCROLL_REPEAT_DELAY
                }) as UINT,
                None,
            );
        } else {
            SCROLL_DrawArrows(
                &raw mut context,
                &raw mut sbi,
                vertical,
                0,
                0,
            );
            KillSystemTimer(hwnd, (SCROLL_TIMER) as UINT_PTR);
        }
    }

    if msg == WM_LBUTTONDOWN as UINT {
        if hittest as ::core::ffi::c_int == SCROLL_THUMB as ::core::ffi::c_int {
            let val: UINT = SCROLL_GetThumbVal(
                &raw mut si,
                &raw mut sbi.rcScrollBar,
                vertical,
                trackThumbPos
                    .wrapping_add(lastMousePos as UINT)
                    .wrapping_sub(lastClickPos as UINT) as INT,
            );
            SendMessageW(
                hwndOwner,
                (if vertical != 0 {
                    WM_VSCROLL
                } else {
                    WM_HSCROLL
                }) as UINT,
                MAKEWPARAM!(SB_THUMBTRACK as WORD, val as WORD) as WPARAM,
                hwndCtl as LPARAM,
            );
        }
    }

    if msg == WM_LBUTTONUP as UINT {
        hittest = (*pwndData).SCROLL_trackHitTest;
        (*pwndData).SCROLL_trackHitTest = SCROLL_NOWHERE;

        if hittest as ::core::ffi::c_int == SCROLL_THUMB as ::core::ffi::c_int {
            let val: UINT = SCROLL_GetThumbVal(
                &raw mut si,
                &raw mut sbi.rcScrollBar,
                vertical,
                trackThumbPos
                    .wrapping_add(lastMousePos as UINT)
                    .wrapping_sub(lastClickPos as UINT) as INT,
            );
            SendMessageW(
                hwndOwner,
                (if vertical != 0 {
                    WM_VSCROLL
                } else {
                    WM_HSCROLL
                }) as UINT,
                MAKEWPARAM!(SB_THUMBPOSITION as WORD, val as WORD) as WPARAM,
                hwndCtl as LPARAM,
            );
        }
        SendMessageW(
            hwndOwner,
            (if vertical != 0 {
                WM_VSCROLL
            } else {
                WM_HSCROLL
            }) as UINT,
            SB_ENDSCROLL as WPARAM,
            hwndCtl as LPARAM,
        );

        (*pwndData).SCROLL_TrackingWin = core::ptr::null_mut();
    }

    ThemeCleanupDrawContext(&raw mut context);
}
unsafe extern "C" fn SCROLL_TrackScrollBar(hwnd: HWND, scrollbar: INT, mut pt: POINT) {
    let mut msg: MSG = core::mem::zeroed();
    let pwndData: PWND_DATA = ThemeGetWndData(hwnd);
    if pwndData.is_null() {
        return;
    }

    ScreenToWindow(hwnd, &mut pt);

    SCROLL_HandleScrollEvent(pwndData, hwnd, scrollbar, WM_LBUTTONDOWN, pt);

    'scroll: loop {
        'body: {
            if GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) == 0 {
                break 'scroll;
            }
            if CallMsgFilterW(&mut msg, (MSGF_SCROLLBAR) as INT) != 0 {
                break 'body;
            }
            if msg.message == WM_LBUTTONUP
                || msg.message == WM_MOUSEMOVE
                || (msg.message == WM_SYSTIMER && msg.wParam == (SCROLL_TIMER as _))
            {
                pt.x = GET_X_LPARAM!(msg.lParam);
                pt.y = GET_Y_LPARAM!(msg.lParam);
                ClientToScreen(hwnd, &mut pt);
                ScreenToWindow(hwnd, &mut pt);
                SCROLL_HandleScrollEvent(pwndData, hwnd, scrollbar, msg.message, pt);
            } else {
                TranslateMessage(&mut msg);
                DispatchMessageW(&mut msg);
            }
            if IsWindow(hwnd) == 0 {
                ReleaseCapture();
                break 'scroll;
            }
        }
        if !(msg.message != WM_LBUTTONUP && GetCapture() == hwnd) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn NC_TrackScrollBar(hwnd: HWND, wParam: WPARAM, pt: POINT) {
    let scrollbar: INT;
    if (wParam & 0xfff0) == (SC_HSCROLL as _) {
        if (wParam & 0x0f) != (HTHSCROLL as _) {
            return;
        }
        scrollbar = (SB_HORZ) as INT;
    } else {
        if (wParam & 0x0f) != (HTVSCROLL as _) {
            return;
        }
        scrollbar = (SB_VERT) as INT;
    }
    SCROLL_TrackScrollBar(hwnd, scrollbar, pt);
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS uxtheme.dll
//  * FILE:            dll/win32/uxtheme/ncscrollbar.c
//  * PURPOSE:         uxtheme scrollbar support
//  * PROGRAMMER:      Giannis Adamopoulos
//  *                  This file is heavily based on code from the wine project:
//  *                  Copyright 1993 Martin Ayotte
//  *                  Copyright 1994, 1996 Alexandre Julliard
//  */
//
// #include "uxthemep.h"
//
// #include <assert.h>
//
// static void ScreenToWindow( HWND hWnd, POINT* pt)
// {
//     RECT rcWnd;
//     GetWindowRect(hWnd, &rcWnd);
//     pt->x -= rcWnd.left;
//     pt->y -= rcWnd.top;
// }
//
// static BOOL SCROLL_IsVertical(HWND hwnd, INT nBar)
// {
//     switch(nBar)
//     {
//     case SB_HORZ:
//         return FALSE;
//     case SB_VERT:
//         return TRUE;
//     default:
//         assert(FALSE);
//         return FALSE;
//     }
// }
//
// LONG SCROLL_getObjectId(INT nBar)
// {
//     switch(nBar)
//     {
//     case SB_HORZ:
//         return OBJID_HSCROLL;
//     case SB_VERT:
//         return OBJID_VSCROLL;
//     default:
//         assert(FALSE);
//         return 0;
//     }
// }
//
// /***********************************************************************
//  *           SCROLL_PtInRectEx
//  */
// static BOOL SCROLL_PtInRectEx( LPRECT lpRect, POINT pt, BOOL vertical )
// {
//     RECT rect = *lpRect;
//     int scrollbarWidth;
//
//     /* Pad hit rect to allow mouse to be dragged outside of scrollbar and
//      * still be considered in the scrollbar. */
//     if (vertical)
//     {
//         scrollbarWidth = lpRect->right - lpRect->left;
//         rect.left -= scrollbarWidth*8;
//         rect.right += scrollbarWidth*8;
//         rect.top -= scrollbarWidth*2;
//         rect.bottom += scrollbarWidth*2;
//     }
//     else
//     {
//         scrollbarWidth = lpRect->bottom - lpRect->top;
//         rect.left -= scrollbarWidth*2;
//         rect.right += scrollbarWidth*2;
//         rect.top -= scrollbarWidth*8;
//         rect.bottom += scrollbarWidth*8;
//     }
//     return PtInRect( &rect, pt );
// }
//
//
// /***********************************************************************
//  *           SCROLL_HitTest
//  *
//  * Scroll-bar hit testing (don't confuse this with WM_NCHITTEST!).
//  */
// static enum SCROLL_HITTEST SCROLL_HitTest( HWND hwnd, SCROLLBARINFO* psbi, BOOL vertical,
//                                            POINT pt, BOOL bDragging )
// {
//     if ( (bDragging && !SCROLL_PtInRectEx( &psbi->rcScrollBar, pt, vertical )) ||
// 	     (!PtInRect( &psbi->rcScrollBar, pt )) )
//     {
//          return SCROLL_NOWHERE;
//     }
//
//     if (vertical)
//     {
//         if (pt.y < psbi->rcScrollBar.top + psbi->dxyLineButton)
//             return SCROLL_TOP_ARROW;
//         if (pt.y >= psbi->rcScrollBar.bottom - psbi->dxyLineButton)
//             return SCROLL_BOTTOM_ARROW;
//         if (!psbi->xyThumbTop)
//             return SCROLL_TOP_RECT;
//         pt.y -= psbi->rcScrollBar.top;
//         if (pt.y < psbi->xyThumbTop)
//             return SCROLL_TOP_RECT;
//         if (pt.y >= psbi->xyThumbBottom)
//             return SCROLL_BOTTOM_RECT;
//     }
//     else  /* horizontal */
//     {
//         if (pt.x < psbi->rcScrollBar.left + psbi->dxyLineButton)
//             return SCROLL_TOP_ARROW;
//         if (pt.x >= psbi->rcScrollBar.right - psbi->dxyLineButton)
//             return SCROLL_BOTTOM_ARROW;
//         if (!psbi->xyThumbTop)
//             return SCROLL_TOP_RECT;
//         pt.x -= psbi->rcScrollBar.left;
//         if (pt.x < psbi->xyThumbTop)
//             return SCROLL_TOP_RECT;
//         if (pt.x >= psbi->xyThumbBottom)
//             return SCROLL_BOTTOM_RECT;
//     }
//     return SCROLL_THUMB;
// }
//
// static void SCROLL_ThemeDrawPart(PDRAW_CONTEXT pcontext, int iPartId,int iStateId,  SCROLLBARINFO* psbi, int htCurrent, int htDown, int htHot, RECT* r)
// {
//     if (r->right <= r->left || r->bottom <= r->top)
//         return;
//
//     if(psbi->rgstate[htCurrent] & STATE_SYSTEM_UNAVAILABLE)
//         iStateId += BUTTON_DISABLED - BUTTON_NORMAL;
//     else if (htHot == htCurrent)
//         iStateId += BUTTON_HOT - BUTTON_NORMAL;
//     else if (htDown == htCurrent)
//         iStateId += BUTTON_PRESSED - BUTTON_NORMAL;
//
//     DrawThemeBackground(pcontext->scrolltheme, pcontext->hDC, iPartId, iStateId, r, NULL);
// }
//
// /***********************************************************************
//  *           SCROLL_DrawArrows
//  *
//  * Draw the scroll bar arrows.
//  */
// static void SCROLL_DrawArrows( PDRAW_CONTEXT pcontext, SCROLLBARINFO* psbi,
//                                BOOL vertical, int htDown, int htHot )
// {
//     RECT r;
//     int iStateId;
//
//     r = psbi->rcScrollBar;
//     if( vertical )
//     {
//         r.bottom = r.top + psbi->dxyLineButton;
//         iStateId = ABS_UPNORMAL;
//     }
//     else
//     {
//         r.right = r.left + psbi->dxyLineButton;
//         iStateId = ABS_LEFTNORMAL;
//     }
//
//     SCROLL_ThemeDrawPart(pcontext, SBP_ARROWBTN, iStateId, psbi, SCROLL_TOP_ARROW, htDown, htHot, &r);
//
//     r = psbi->rcScrollBar;
//     if( vertical )
//     {
//         r.top = r.bottom - psbi->dxyLineButton;
//         iStateId = ABS_DOWNNORMAL;
//     }
//     else
//     {
//         iStateId = ABS_RIGHTNORMAL;
//         r.left = r.right - psbi->dxyLineButton;
//     }
//
//     SCROLL_ThemeDrawPart(pcontext, SBP_ARROWBTN, iStateId, psbi, SCROLL_BOTTOM_ARROW, htDown, htHot, &r);
// }
//
// static void SCROLL_DrawInterior( PDRAW_CONTEXT pcontext, SCROLLBARINFO* psbi,
//                                   INT thumbPos, BOOL vertical,
//                                   int htDown, int htHot )
// {
//     RECT r, rcPart;
//
//     /* thumbPos is relative to the edge of the scrollbar */
//
//     r = psbi->rcScrollBar;
//     if (vertical)
//     {
//         if (thumbPos)
//             thumbPos += pcontext->wi.rcClient.top - pcontext->wi.rcWindow.top;
//         r.top    += psbi->dxyLineButton;
//         r.bottom -= (psbi->dxyLineButton);
//     }
//     else
//     {
//         if (thumbPos)
//             thumbPos += pcontext->wi.rcClient.left - pcontext->wi.rcWindow.left;
//         r.left  += psbi->dxyLineButton;
//         r.right -= psbi->dxyLineButton;
//     }
//
//     if (r.right <= r.left || r.bottom <= r.top)
//         return;
//
//     /* Draw the scroll rectangles and thumb */
//
//     if (!thumbPos)  /* No thumb to draw */
//     {
//         rcPart = r;
//         SCROLL_ThemeDrawPart(pcontext, vertical ? SBP_UPPERTRACKVERT: SBP_UPPERTRACKHORZ , BUTTON_NORMAL, psbi, SCROLL_THUMB, 0, 0, &rcPart);
//         return;
//     }
//
//     /* Some themes have different bitmaps for the upper and lower tracks
//        It seems that windows use the bitmap for the lower track in the upper track */
//     if (vertical)
//     {
//         rcPart = r;
//         rcPart.bottom = thumbPos;
//         SCROLL_ThemeDrawPart(pcontext, SBP_LOWERTRACKVERT, BUTTON_NORMAL, psbi, SCROLL_TOP_RECT, htDown, htHot, &rcPart);
//         r.top = rcPart.bottom;
//
//         rcPart = r;
//         rcPart.top += psbi->xyThumbBottom - psbi->xyThumbTop;
//         SCROLL_ThemeDrawPart(pcontext, SBP_UPPERTRACKVERT, BUTTON_NORMAL, psbi, SCROLL_BOTTOM_RECT, htDown, htHot, &rcPart);
//         r.bottom = rcPart.top;
//
//         SCROLL_ThemeDrawPart(pcontext, SBP_THUMBBTNVERT, BUTTON_NORMAL, psbi, SCROLL_THUMB, htDown, htHot, &r);
//         SCROLL_ThemeDrawPart(pcontext, SBP_GRIPPERVERT, BUTTON_NORMAL, psbi, SCROLL_THUMB, htDown, htHot, &r);
//     }
//     else  /* horizontal */
//     {
//         rcPart = r;
//         rcPart.right = thumbPos;
//         SCROLL_ThemeDrawPart(pcontext, SBP_LOWERTRACKHORZ, BUTTON_NORMAL, psbi, SCROLL_TOP_RECT, htDown, htHot, &rcPart);
//         r.left = rcPart.right;
//
//         rcPart = r;
//         rcPart.left += psbi->xyThumbBottom - psbi->xyThumbTop;
//         SCROLL_ThemeDrawPart(pcontext, SBP_UPPERTRACKHORZ, BUTTON_NORMAL, psbi, SCROLL_BOTTOM_RECT, htDown, htHot, &rcPart);
//         r.right = rcPart.left;
//
//         SCROLL_ThemeDrawPart(pcontext, SBP_THUMBBTNHORZ, BUTTON_NORMAL, psbi, SCROLL_THUMB, htDown, htHot, &r);
//         SCROLL_ThemeDrawPart(pcontext, SBP_GRIPPERHORZ, BUTTON_NORMAL, psbi, SCROLL_THUMB, htDown, htHot, &r);
//     }
// }
//
// static void SCROLL_DrawMovingThumb(PWND_DATA pwndData, PDRAW_CONTEXT pcontext, SCROLLBARINFO* psbi,  BOOL vertical)
// {
//   INT pos = pwndData->SCROLL_TrackingPos;
//   INT max_size;
//
//   if( vertical )
//       max_size = psbi->rcScrollBar.bottom - psbi->rcScrollBar.top;
//   else
//       max_size = psbi->rcScrollBar.right - psbi->rcScrollBar.left;
//
//   max_size -= psbi->xyThumbBottom - psbi->xyThumbTop + psbi->dxyLineButton;
//
//   if( pos < (psbi->dxyLineButton) )
//     pos = (psbi->dxyLineButton);
//   else if( pos > max_size )
//     pos = max_size;
//
//   SCROLL_DrawInterior(pcontext, psbi, pos, vertical, SCROLL_THUMB, 0);
//
//   pwndData->SCROLL_MovingThumb = !pwndData->SCROLL_MovingThumb;
// }
//
//
// void
// ThemeDrawScrollBarEx(PDRAW_CONTEXT pcontext, INT nBar, PSCROLLBARINFO psbi, POINT* pt)
// {
//     SCROLLINFO si;
//     BOOL vertical;
//     enum SCROLL_HITTEST htHot = SCROLL_NOWHERE;
//     PWND_DATA pwndData;
//
//     if (!(pwndData = ThemeGetWndData(pcontext->hWnd)))
//         return;
//
//     if (pwndData->SCROLL_TrackingWin)
//         return;
//
//     /* Retrieve scrollbar info */
//     si.cbSize = sizeof(si);
//     si.fMask = SIF_ALL ;
//     GetScrollInfo(pcontext->hWnd, nBar, &si);
//     vertical = SCROLL_IsVertical(pcontext->hWnd, nBar);
//     if(psbi->rgstate[SCROLL_TOP_ARROW] & STATE_SYSTEM_UNAVAILABLE  &&
//        psbi->rgstate[SCROLL_BOTTOM_ARROW] & STATE_SYSTEM_UNAVAILABLE  )
//     {
//         psbi->xyThumbTop = 0;
//     }
//
//     /* The scrollbar rect is in screen coordinates */
//     OffsetRect(&psbi->rcScrollBar, -pcontext->wi.rcWindow.left, -pcontext->wi.rcWindow.top);
//
//     if(pt)
//     {
//         ScreenToWindow(pcontext->hWnd, pt);
//         htHot = SCROLL_HitTest(pcontext->hWnd, psbi, vertical, *pt, FALSE);
//     }
//
//     /* do not draw if the scrollbar rectangle is empty */
//     if(IsRectEmpty(&psbi->rcScrollBar)) return;
//
//     /* Draw the scrollbar */
//     SCROLL_DrawArrows( pcontext, psbi, vertical, 0, htHot );
// 	SCROLL_DrawInterior( pcontext, psbi, psbi->xyThumbTop, vertical, 0, htHot );
// }
//
// void
// ThemeDrawScrollBar(PDRAW_CONTEXT pcontext, INT nBar, POINT* pt)
// {
//     SCROLLBARINFO sbi;
//
//     if (((nBar == SB_VERT) && !(pcontext->wi.dwStyle & WS_VSCROLL)) ||
//         ((nBar == SB_HORZ) && !(pcontext->wi.dwStyle & WS_HSCROLL)))
//     {
//         return;
//     }
//
//     sbi.cbSize = sizeof(sbi);
//     GetScrollBarInfo(pcontext->hWnd, SCROLL_getObjectId(nBar), &sbi);
//     ThemeDrawScrollBarEx(pcontext, nBar, &sbi, pt);
// }
//
//
// /***********************************************************************
//  *           SCROLL_ClipPos
//  */
// static POINT SCROLL_ClipPos( LPRECT lpRect, POINT pt )
// {
//     if( pt.x < lpRect->left )
// 	    pt.x = lpRect->left;
//     else
//         if( pt.x > lpRect->right )
// 	pt.x = lpRect->right;
//
//     if( pt.y < lpRect->top )
// 	    pt.y = lpRect->top;
//     else
//     if( pt.y > lpRect->bottom )
// 	    pt.y = lpRect->bottom;
//
//     return pt;
// }
//
//
//
// /***********************************************************************
//  *           SCROLL_GetThumbVal
//  *
//  * Compute the current scroll position based on the thumb position in pixels
//  * from the top of the scroll-bar.
//  */
// static UINT SCROLL_GetThumbVal( SCROLLINFO *psi, RECT *rect,
//                                   BOOL vertical, INT pos )
// {
//     INT thumbSize;
//     INT pixels = vertical ? rect->bottom-rect->top : rect->right-rect->left;
//     INT range;
//
//     if ((pixels -= 2*(GetSystemMetrics(SM_CXVSCROLL) - SCROLL_ARROW_THUMB_OVERLAP)) <= 0)
//         return psi->nMin;
//
//     if (psi->nPage)
//     {
//         thumbSize = MulDiv(pixels,psi->nPage,(psi->nMax-psi->nMin+1));
//         if (thumbSize < SCROLL_MIN_THUMB) thumbSize = SCROLL_MIN_THUMB;
//     }
//     else thumbSize = GetSystemMetrics(SM_CXVSCROLL);
//
//     if ((pixels -= thumbSize) <= 0) return psi->nMin;
//
//     pos = max( 0, pos - (GetSystemMetrics(SM_CXVSCROLL) - SCROLL_ARROW_THUMB_OVERLAP) );
//     if (pos > pixels) pos = pixels;
//
//     if (!psi->nPage)
//         range = psi->nMax - psi->nMin;
//     else
//         range = psi->nMax - psi->nMin - psi->nPage + 1;
//
//     return psi->nMin + MulDiv(pos, range, pixels);
// }
//
// static void
// SCROLL_HandleScrollEvent(PWND_DATA pwndData, HWND hwnd, INT nBar, UINT msg, POINT pt)
// {
//       /* Previous mouse position for timer events */
//     static POINT prevPt;
//       /* Thumb position when tracking started. */
//     static UINT trackThumbPos;
//       /* Position in the scroll-bar of the last button-down event. */
//     static INT lastClickPos;
//       /* Position in the scroll-bar of the last mouse event. */
//     static INT lastMousePos;
//
//     enum SCROLL_HITTEST hittest;
//     HWND hwndOwner, hwndCtl;
//     BOOL vertical;
//     SCROLLINFO si;
//     SCROLLBARINFO sbi;
//     DRAW_CONTEXT context;
//
//     si.cbSize = sizeof(si);
//     sbi.cbSize = sizeof(sbi);
//     si.fMask = SIF_ALL;
//     GetScrollInfo(hwnd, nBar, &si);
//     GetScrollBarInfo(hwnd, SCROLL_getObjectId(nBar), &sbi);
//     vertical = SCROLL_IsVertical(hwnd, nBar);
//     if(sbi.rgstate[SCROLL_TOP_ARROW] & STATE_SYSTEM_UNAVAILABLE  &&
//        sbi.rgstate[SCROLL_BOTTOM_ARROW] & STATE_SYSTEM_UNAVAILABLE  )
//     {
//         return;
//     }
//
//     if ((pwndData->SCROLL_trackHitTest == SCROLL_NOWHERE) && (msg != WM_LBUTTONDOWN))
// 		  return;
//
//     ThemeInitDrawContext(&context, hwnd, 0);
//
//     /* The scrollbar rect is in screen coordinates */
//     OffsetRect(&sbi.rcScrollBar, -context.wi.rcWindow.left, -context.wi.rcWindow.top);
//
//     hwndOwner = (nBar == SB_CTL) ? GetParent(hwnd) : hwnd;
//     hwndCtl   = (nBar == SB_CTL) ? hwnd : 0;
//
//     switch(msg)
//     {
//       case WM_LBUTTONDOWN:  /* Initialise mouse tracking */
//           HideCaret(hwnd);  /* hide caret while holding down LBUTTON */
//           pwndData->SCROLL_trackVertical = vertical;
//           pwndData->SCROLL_trackHitTest  = hittest = SCROLL_HitTest( hwnd, &sbi, vertical, pt, FALSE );
//           lastClickPos  = vertical ? (pt.y - sbi.rcScrollBar.top) : (pt.x - sbi.rcScrollBar.left);
//           lastMousePos  = lastClickPos;
//           trackThumbPos = sbi.xyThumbTop;
//           prevPt = pt;
//           SetCapture( hwnd );
//           break;
//
//       case WM_MOUSEMOVE:
//           hittest = SCROLL_HitTest( hwnd, &sbi, vertical, pt, TRUE );
//           prevPt = pt;
//           break;
//
//       case WM_LBUTTONUP:
//           hittest = SCROLL_NOWHERE;
//           ReleaseCapture();
//           /* if scrollbar has focus, show back caret */
//           if (hwnd==GetFocus())
//               ShowCaret(hwnd);
//           break;
//
//       case WM_SYSTIMER:
//           pt = prevPt;
//           hittest = SCROLL_HitTest( hwnd, &sbi, vertical, pt, FALSE );
//           break;
//
//       default:
//           return;  /* Should never happen */
//     }
//
//     //TRACE("Event: hwnd=%p bar=%d msg=%s pt=%d,%d hit=%d\n",
//     //      hwnd, nBar, SPY_GetMsgName(msg,hwnd), pt.x, pt.y, hittest );
//
//     switch(pwndData->SCROLL_trackHitTest)
//     {
//     case SCROLL_NOWHERE:  /* No tracking in progress */
//         break;
//
//     case SCROLL_TOP_ARROW:
//         if (hittest == pwndData->SCROLL_trackHitTest)
//         {
//             SCROLL_DrawArrows( &context, &sbi, vertical, pwndData->SCROLL_trackHitTest, 0 );
//             if ((msg == WM_LBUTTONDOWN) || (msg == WM_SYSTIMER))
//             {
//                 SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                                 SB_LINEUP, (LPARAM)hwndCtl );
// 	        }
//
//         SetSystemTimer( hwnd, SCROLL_TIMER, (msg == WM_LBUTTONDOWN) ?
//                             SCROLL_FIRST_DELAY : SCROLL_REPEAT_DELAY, NULL );
//         }
//         else
//         {
//             SCROLL_DrawArrows( &context, &sbi, vertical, 0, 0 );
//             KillSystemTimer( hwnd, SCROLL_TIMER );
//         }
//
//         break;
//
//     case SCROLL_TOP_RECT:
//         SCROLL_DrawInterior( &context, &sbi, sbi.xyThumbTop, vertical, pwndData->SCROLL_trackHitTest, 0);
//         if (hittest == pwndData->SCROLL_trackHitTest)
//         {
//             if ((msg == WM_LBUTTONDOWN) || (msg == WM_SYSTIMER))
//             {
//                 SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                                 SB_PAGEUP, (LPARAM)hwndCtl );
//             }
//             SetSystemTimer( hwnd, SCROLL_TIMER, (msg == WM_LBUTTONDOWN) ?
//                               SCROLL_FIRST_DELAY : SCROLL_REPEAT_DELAY, NULL );
//         }
//         else KillSystemTimer( hwnd, SCROLL_TIMER );
//         break;
//
//     case SCROLL_THUMB:
//         if (msg == WM_LBUTTONDOWN)
//         {
//             pwndData->SCROLL_TrackingWin = hwnd;
//             pwndData->SCROLL_TrackingBar = nBar;
//             pwndData->SCROLL_TrackingPos = trackThumbPos + lastMousePos - lastClickPos;
//             pwndData->SCROLL_TrackingVal = SCROLL_GetThumbVal( &si, &sbi.rcScrollBar,
//                                                      vertical, pwndData->SCROLL_TrackingPos );
// 	        if (!pwndData->SCROLL_MovingThumb)
// 		        SCROLL_DrawMovingThumb(pwndData, &context, &sbi, vertical);
//         }
//         else if (msg == WM_LBUTTONUP)
//         {
// 	        if (pwndData->SCROLL_MovingThumb)
// 		        SCROLL_DrawMovingThumb(pwndData, &context, &sbi, vertical);
//
//             SCROLL_DrawInterior(  &context, &sbi, sbi.xyThumbTop, vertical, 0, pwndData->SCROLL_trackHitTest );
//         }
//         else  /* WM_MOUSEMOVE */
//         {
//             INT pos;
//
//             if (!SCROLL_PtInRectEx( &sbi.rcScrollBar, pt, vertical ))
//                 pos = lastClickPos;
//             else
//             {
//                 pt = SCROLL_ClipPos( &sbi.rcScrollBar, pt );
//                 pos = vertical ? (pt.y - sbi.rcScrollBar.top) : (pt.x - sbi.rcScrollBar.left);
//             }
//             if ( (pos != lastMousePos) || (!pwndData->SCROLL_MovingThumb) )
//             {
//                 if (pwndData->SCROLL_MovingThumb)
//                     SCROLL_DrawMovingThumb(pwndData, &context, &sbi, vertical);
//                 lastMousePos = pos;
//                 pwndData->SCROLL_TrackingPos = trackThumbPos + pos - lastClickPos;
//                 pwndData->SCROLL_TrackingVal = SCROLL_GetThumbVal( &si, &sbi.rcScrollBar,
//                                                          vertical,
//                                                          pwndData->SCROLL_TrackingPos );
//                 SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                                 MAKEWPARAM( SB_THUMBTRACK, pwndData->SCROLL_TrackingVal),
//                                 (LPARAM)hwndCtl );
//                 if (!pwndData->SCROLL_MovingThumb)
//                     SCROLL_DrawMovingThumb(pwndData, &context, &sbi, vertical);
//             }
//         }
//         break;
//
//     case SCROLL_BOTTOM_RECT:
//         if (hittest == pwndData->SCROLL_trackHitTest)
//         {
//             SCROLL_DrawInterior(  &context, &sbi, sbi.xyThumbTop, vertical, pwndData->SCROLL_trackHitTest, 0 );
//             if ((msg == WM_LBUTTONDOWN) || (msg == WM_SYSTIMER))
//             {
//                 SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                                 SB_PAGEDOWN, (LPARAM)hwndCtl );
//             }
//             SetSystemTimer( hwnd, SCROLL_TIMER, (msg == WM_LBUTTONDOWN) ?
//                               SCROLL_FIRST_DELAY : SCROLL_REPEAT_DELAY, NULL );
//         }
//         else
//         {
//             SCROLL_DrawInterior(  &context, &sbi, sbi.xyThumbTop, vertical, 0, 0 );
//             KillSystemTimer( hwnd, SCROLL_TIMER );
//         }
//         break;
//
//     case SCROLL_BOTTOM_ARROW:
//         if (hittest == pwndData->SCROLL_trackHitTest)
//         {
//             SCROLL_DrawArrows(  &context, &sbi, vertical, pwndData->SCROLL_trackHitTest, 0 );
//             if ((msg == WM_LBUTTONDOWN) || (msg == WM_SYSTIMER))
//             {
//                 SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                                 SB_LINEDOWN, (LPARAM)hwndCtl );
// 	        }
//
//         SetSystemTimer( hwnd, SCROLL_TIMER, (msg == WM_LBUTTONDOWN) ?
//                             SCROLL_FIRST_DELAY : SCROLL_REPEAT_DELAY, NULL );
//         }
//         else
//         {
//             SCROLL_DrawArrows(  &context, &sbi, vertical, 0, 0 );
//             KillSystemTimer( hwnd, SCROLL_TIMER );
//         }
//         break;
//     }
//
//     if (msg == WM_LBUTTONDOWN)
//     {
//
//         if (hittest == SCROLL_THUMB)
//         {
//             UINT val = SCROLL_GetThumbVal( &si, &sbi.rcScrollBar, vertical,
//                                  trackThumbPos + lastMousePos - lastClickPos );
//             SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                             MAKEWPARAM( SB_THUMBTRACK, val ), (LPARAM)hwndCtl );
//         }
//     }
//
//     if (msg == WM_LBUTTONUP)
//     {
//         hittest = pwndData->SCROLL_trackHitTest;
//         pwndData->SCROLL_trackHitTest = SCROLL_NOWHERE;  /* Terminate tracking */
//
//         if (hittest == SCROLL_THUMB)
//         {
//             UINT val = SCROLL_GetThumbVal( &si, &sbi.rcScrollBar, vertical,
//                                  trackThumbPos + lastMousePos - lastClickPos );
//             SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                             MAKEWPARAM( SB_THUMBPOSITION, val ), (LPARAM)hwndCtl );
//         }
//         /* SB_ENDSCROLL doesn't report thumb position */
//         SendMessageW( hwndOwner, vertical ? WM_VSCROLL : WM_HSCROLL,
//                           SB_ENDSCROLL, (LPARAM)hwndCtl );
//
//         /* Terminate tracking */
//         pwndData->SCROLL_TrackingWin = 0;
//     }
//
//     ThemeCleanupDrawContext(&context);
// }
//
// static void
// SCROLL_TrackScrollBar( HWND hwnd, INT scrollbar, POINT pt )
// {
//     MSG msg;
//     PWND_DATA pwndData = ThemeGetWndData(hwnd);
//     if(!pwndData)
//         return;
//
//     ScreenToWindow(hwnd, &pt);
//
//     SCROLL_HandleScrollEvent(pwndData, hwnd, scrollbar, WM_LBUTTONDOWN, pt );
//
//     do
//     {
//         if (!GetMessageW( &msg, 0, 0, 0 )) break;
//         if (CallMsgFilterW( &msg, MSGF_SCROLLBAR )) continue;
//         if (msg.message == WM_LBUTTONUP ||
//             msg.message == WM_MOUSEMOVE ||
//             (msg.message == WM_SYSTIMER && msg.wParam == SCROLL_TIMER))
//         {
//             pt.x = GET_X_LPARAM(msg.lParam);
//             pt.y = GET_Y_LPARAM(msg.lParam);
//             ClientToScreen(hwnd, &pt);
//             ScreenToWindow(hwnd, &pt);
//             SCROLL_HandleScrollEvent(pwndData, hwnd, scrollbar, msg.message, pt );
//         }
//         else
//         {
//             TranslateMessage( &msg );
//             DispatchMessageW( &msg );
//         }
//         if (!IsWindow( hwnd ))
//         {
//             ReleaseCapture();
//             break;
//         }
//     } while (msg.message != WM_LBUTTONUP && GetCapture() == hwnd);
// }
//
// void NC_TrackScrollBar( HWND hwnd, WPARAM wParam, POINT pt )
// {
//     INT scrollbar;
//
//     if ((wParam & 0xfff0) == SC_HSCROLL)
//     {
//         if ((wParam & 0x0f) != HTHSCROLL) return;
//         scrollbar = SB_HORZ;
//     }
//     else  /* SC_VSCROLL */
//     {
//         if ((wParam & 0x0f) != HTVSCROLL) return;
//         scrollbar = SB_VERT;
//     }
//     SCROLL_TrackScrollBar( hwnd, scrollbar, pt );
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
