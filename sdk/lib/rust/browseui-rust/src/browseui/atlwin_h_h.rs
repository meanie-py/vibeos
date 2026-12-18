use crate::prelude::*;
use core::ffi::c_void;

impl CWindow {
    pub unsafe fn __ctor_0(&mut self, hWnd: HWND) {
        let this_: *mut Self = self;
        {
            (*this_).m_hWnd = hWnd;
        }
    }
    pub unsafe fn op_to_HWND(&mut self) -> HWND {
        let this_: *mut Self = self;
        return (*this_).m_hWnd;
    }
    pub unsafe fn Attach(&mut self, hWndNew: HWND) {
        let this_: *mut Self = self;
        (*this_).m_hWnd = hWndNew;
    }
    pub unsafe fn BeginPaint(&mut self, lpPaint: LPPAINTSTRUCT) -> HDC {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return BeginPaint((*this_).m_hWnd, lpPaint);
    }
    pub unsafe fn ChildWindowFromPoint(&mut self, point: POINT) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return ChildWindowFromPoint((*this_).m_hWnd, point);
    }
    pub unsafe fn DestroyWindow(&mut self) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));

        if DestroyWindow((*this_).m_hWnd) == 0 {
            return (FALSE) as BOOL;
        }

        (*this_).m_hWnd = core::ptr::null_mut();
        return (TRUE) as BOOL;
    }
    pub unsafe fn Detach(&mut self) -> HWND {
        let this_: *mut Self = self;
            let mut hWnd: HWND = (*this_).m_hWnd;
            (*this_).m_hWnd = core::ptr::null_mut();
            return hWnd;
        }
    pub unsafe fn EndPaint(&mut self, lpPaint: LPPAINTSTRUCT) {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        EndPaint((*this_).m_hWnd, lpPaint);
    }
    pub unsafe fn GetClientRect(&mut self, lpRect: LPRECT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetClientRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn GetDC(&mut self) -> HDC {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetDC((*this_).m_hWnd);
    }
    pub unsafe fn GetExStyle(&mut self) -> DWORD {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindowLong((*this_).m_hWnd, GWL_EXSTYLE) as DWORD;
    }
    pub unsafe fn GetMenu(&mut self) -> HMENU {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetMenu((*this_).m_hWnd);
    }
    pub unsafe fn GetParent(&mut self) -> CWindow {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return CWindow__make_0(GetParent((*this_).m_hWnd));
    }
    pub unsafe fn GetScrollInfo(&mut self, nBar: i32, lpScrollInfo: LPSCROLLINFO) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetScrollInfo((*this_).m_hWnd, nBar, lpScrollInfo);
    }
    pub unsafe fn GetStyle(&mut self) -> DWORD {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindowLong((*this_).m_hWnd, GWL_STYLE) as u32;
    }
    pub unsafe fn GetWindow(&mut self, nCmd: UINT) -> HWND {
        let this_: *mut Self = self;
        ASSERT!((*this_).IsWindow() != 0);
        return GetWindow((*this_).m_hWnd, nCmd);
    }
    pub unsafe fn GetWindowRect(&mut self, lpRect: LPRECT) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetWindowRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn GetWindowTextW__0(&mut self, lpszStringBuf: LPTSTR, nMaxCount: i32) -> i32 {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindowText((*this_).m_hWnd, lpszStringBuf, nMaxCount);
    }
    pub unsafe fn GetWindowTextLengthW(&mut self) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetWindowTextLength((*this_).m_hWnd);
    }
    pub unsafe fn Invalidate(&mut self, bErase: BOOL) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return InvalidateRect((*this_).m_hWnd, core::ptr::null_mut(), bErase);
    }
    pub unsafe fn InvalidateRect(&mut self, lpRect: LPCRECT, bErase: BOOL) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return InvalidateRect((*this_).m_hWnd, lpRect, bErase);
    }
    pub unsafe fn IsWindow(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return IsWindow((*this_).m_hWnd);
    }
    pub unsafe fn IsWindowVisible(&mut self) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return IsWindowVisible((*this_).m_hWnd);
    }
    pub unsafe fn KillTimer(&mut self, nIDEvent: UINT_PTR) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return KillTimer((*this_).m_hWnd, nIDEvent);
    }
    pub unsafe fn LockWindowUpdate(&mut self, bLock: BOOL) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        if bLock != 0 {
            return LockWindowUpdate((*this_).m_hWnd);
        }
        return LockWindowUpdate(core::ptr::null_mut());
    }
    pub unsafe fn ModifyStyle(&mut self, dwRemove: DWORD, dwAdd: DWORD, nFlags: UINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        SetWindowLong((*this_).m_hWnd, GWL_STYLE, (((GetWindowLong((*this_).m_hWnd, GWL_STYLE) as DWORD) & !dwRemove) | dwAdd) as LONG);
        if nFlags != 0 as UINT {
            return SetWindowPos((*this_).m_hWnd, core::ptr::null_mut(), 0, 0, 0, 0, nFlags | SWP_NOSIZE | SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        return (TRUE) as BOOL;
    }
    pub unsafe fn MoveWindow(&mut self, x: i32, y: i32, nWidth: i32, nHeight: i32, bRepaint: BOOL) -> BOOL {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return MoveWindow((*this_).m_hWnd, x, y, nWidth, nHeight, bRepaint);
    }
    pub unsafe fn PostMessageW(&mut self, message: u32, wParam: WPARAM, lParam: LPARAM) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return PostMessage((*this_).m_hWnd, message, wParam, lParam);
    }
    pub unsafe fn ReleaseDC(&mut self, hDC: HDC) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return ReleaseDC((*this_).m_hWnd, hDC);
    }
    pub unsafe fn ScreenToClient(&mut self, lpPoint: LPPOINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return ScreenToClient((*this_).m_hWnd, lpPoint);
    }
    pub unsafe fn SendMessageW__0(&mut self, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SendMessage((*this_).m_hWnd, message, wParam, lParam);
    }
    pub unsafe fn SendMessageW__1(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        ASSERT!(IsWindow(hWnd) != 0);
        return SendMessage(hWnd, message, wParam, lParam);
    }
    pub unsafe fn SetCapture(&mut self) -> HWND {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd));
        return SetCapture((*this_).m_hWnd);
    }
    pub unsafe fn SetFocus(&mut self) -> HWND {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SetFocus((*this_).m_hWnd);
    }
    pub unsafe fn SetMenu(&mut self, hMenu: HMENU) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetMenu((*this_).m_hWnd, hMenu);
    }
    pub unsafe fn SetScrollInfo(&mut self, nBar: i32, lpScrollInfo: LPSCROLLINFO, bRedraw: BOOL) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetScrollInfo((*this_).m_hWnd, nBar, lpScrollInfo, bRedraw);
    }
    pub unsafe fn SetTimer(&mut self, nIDEvent: UINT_PTR, nElapse: UINT, lpfnTimer: Option<unsafe extern "system" fn(HWND, UINT, UINT_PTR, DWORD)>) -> UINT_PTR {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SetTimer((*this_).m_hWnd, nIDEvent, nElapse, core::mem::transmute(lpfnTimer));
    }
    pub unsafe fn SetWindowPos(&mut self, hWndInsertAfter: HWND, x: i32, y: i32, cx: i32, cy: i32, nFlags: UINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetWindowPos((*this_).m_hWnd, hWndInsertAfter, x, y, cx, cy, nFlags);
    }
    pub unsafe fn SetWindowRgn(&mut self, hRgn: HRGN, bRedraw: BOOL) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SetWindowRgn((*this_).m_hWnd, hRgn, bRedraw);
    }
    pub unsafe fn SetWindowTextW(&mut self, lpszString: LPCTSTR) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetWindowText((*this_).m_hWnd, lpszString);
    }
    pub unsafe fn ShowWindow(&mut self, nCmdShow: i32) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return ShowWindow((*this_).m_hWnd, nCmdShow);
    }
    pub unsafe fn UpdateWindow(&mut self) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).IsWindow());
        return UpdateWindow((*this_).m_hWnd);
    }
}

impl _IDHWNDPAIR {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
