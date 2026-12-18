use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    fn IsWindow(hWnd: HWND) -> BOOL;
}
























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
    pub unsafe fn ClientToScreen__0(&mut self, lpPoint: LPPOINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return ClientToScreen((*this_).m_hWnd, lpPoint);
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
        let hWnd: HWND = (*this_).m_hWnd;
        (*this_).m_hWnd = core::ptr::null_mut();
        return hWnd;
    }
    pub unsafe fn GetClientRect(&mut self, lpRect: LPRECT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetClientRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn GetWindow(&mut self, nCmd: UINT) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetWindow((*this_).m_hWnd, nCmd);
    }
    pub unsafe fn GetWindowRect(&mut self, lpRect: LPRECT) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindowRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn IsChild(&mut self, hWnd: HWND) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return IsChild((*this_).m_hWnd, hWnd);
    }
    pub unsafe fn KillTimer(&mut self, nIDEvent: UINT_PTR) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return KillTimer((*this_).m_hWnd, nIDEvent);
    }
    pub unsafe fn MoveWindow(&mut self, x: i32, y: i32, nWidth: i32, nHeight: i32, bRepaint: BOOL) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return MoveWindow((*this_).m_hWnd, x, y, nWidth, nHeight, bRepaint);
    }
    pub unsafe fn ScreenToClient(&mut self, lpPoint: LPPOINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return ScreenToClient((*this_).m_hWnd, lpPoint);
    }
    pub unsafe fn SendMessageW__0(&mut self, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SendMessage((*this_).m_hWnd, message, wParam, lParam);
    }
    pub unsafe fn SendMessageW__1(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        ATLASSERT!(IsWindow(hWnd) != 0);
        return SendMessage(hWnd, message, wParam, lParam);
    }
    pub unsafe fn SetFocus(&mut self) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SetFocus((*this_).m_hWnd);
    }
    pub unsafe fn SetParent(&mut self, hWndNewParent: HWND) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetParent((*this_).m_hWnd, hWndNewParent);
    }
    pub unsafe fn SetTimer(&mut self, nIDEvent: UINT_PTR, nElapse: UINT, lpfnTimer: Option<unsafe extern "system" fn(HWND, UINT, UINT_PTR, DWORD)>) -> UINT_PTR {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return SetTimer((*this_).m_hWnd, nIDEvent, nElapse, lpfnTimer);
    }
    pub unsafe fn ShowWindow(&mut self, nCmdShow: i32) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return ShowWindow((*this_).m_hWnd, nCmdShow);
    }
}

impl _IDHWNDPAIR {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
