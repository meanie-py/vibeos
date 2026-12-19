use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    fn IsWindow(hWnd: HWND) -> i32;
}












impl CWindow {
    pub unsafe fn __ctor_0(&mut self, hWnd: HWND) {
        let this_: *mut Self = self;
        {
            (*this_).m_hWnd = hWnd;
        }
    }
    pub unsafe fn GetDlgItem(&mut self, nID: i32) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetDlgItem((*this_).m_hWnd, nID);
    }
    pub unsafe fn GetFont(&mut self) -> HFONT {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SendMessage((*this_).m_hWnd, WM_GETFONT, 0, 0) as HFONT;
    }
    pub unsafe fn GetWindowRect(&mut self, lpRect: LPRECT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return GetWindowRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn InvalidateRect(&mut self, lpRect: LPCRECT, bErase: BOOL) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return InvalidateRect((*this_).m_hWnd, lpRect, bErase);
    }
    pub unsafe fn SetWindowPos(&mut self, hWndInsertAfter: HWND, x: i32, y: i32, cx: i32, cy: i32, nFlags: UINT) -> BOOL {
        let this_: *mut Self = self;
            ATLASSERT!(IsWindow((*this_).m_hWnd));
            return SetWindowPos((*this_).m_hWnd, hWndInsertAfter, x, y, cx, cy, nFlags);
        }
    pub unsafe fn SetWindowTextW(&mut self, lpszString: LPCTSTR) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetWindowText((*this_).m_hWnd, lpszString);
    }
}

impl _IDHWNDPAIR {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
