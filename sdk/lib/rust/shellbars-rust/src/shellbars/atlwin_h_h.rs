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
    pub unsafe fn Attach(&mut self, hWndNew: HWND) {
        let this_: *mut Self = self;
        (*this_).m_hWnd = hWndNew;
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
    pub unsafe fn GetWindow(&mut self, nCmd: UINT) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetWindow((*this_).m_hWnd, nCmd);
    }
    pub unsafe fn GetWindowRect(&mut self, lpRect: LPRECT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindowRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn IsChild(&mut self, hWnd: HWND) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return IsChild((*this_).m_hWnd, hWnd);
    }
    pub unsafe fn KillTimer(&mut self, nIDEvent: UINT_PTR) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return KillTimer((*this_).m_hWnd, nIDEvent);
    }
    pub unsafe fn SendMessageW__0(&mut self, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd));
        return SendMessage((*this_).m_hWnd, message, wParam, lParam);
    }
    pub unsafe fn SendMessageW__1(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        ATLASSERT!(IsWindow(hWnd));
        return SendMessage(hWnd, message, wParam, lParam);
    }
    pub unsafe fn SetCapture(&mut self) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetCapture((*this_).m_hWnd);
    }
    pub unsafe fn SetTimer(&mut self, nIDEvent: UINT_PTR, nElapse: UINT, lpfnTimer: TIMERPROC) -> UINT_PTR {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd));
        return SetTimer((*this_).m_hWnd, nIDEvent, nElapse, lpfnTimer);
    }
    pub unsafe fn ShowWindow(&mut self, nCmdShow: i32) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return ShowWindow((*this_).m_hWnd, nCmdShow);
    }
}

impl _IDHWNDPAIR {
    // The C++ constructor is empty: nothing here is unsafe.
    pub fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
