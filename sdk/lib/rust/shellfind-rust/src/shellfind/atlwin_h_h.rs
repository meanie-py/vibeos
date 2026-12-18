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
    pub unsafe fn CheckDlgButton(&mut self, nIDButton: i32, nCheck: UINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return CheckDlgButton((*this_).m_hWnd, nIDButton, nCheck);
    }
    pub unsafe fn DeferWindowPos(&mut self, hWinPosInfo: HDWP, hWndInsertAfter: HWND, x: i32, y: i32, cx: i32, cy: i32, uFlags: UINT) -> HDWP {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return DeferWindowPos(hWinPosInfo, (*this_).m_hWnd, hWndInsertAfter, x, y, cx, cy, uFlags);
    }
    pub unsafe fn DestroyWindow(&mut self) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));

        if DestroyWindow((*this_).m_hWnd) == 0 {
            return (FALSE as i32);
        }

        (*this_).m_hWnd = core::ptr::null_mut();
        return (TRUE as i32);
    }
    pub unsafe fn Detach(&mut self) -> HWND {
        let this_: *mut Self = self;
            let hWnd: HWND = (*this_).m_hWnd;
            (*this_).m_hWnd = core::ptr::null_mut();
            return hWnd;
        }
    pub unsafe fn GetDlgItem(&mut self, nID: i32) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetDlgItem((*this_).m_hWnd, nID);
    }
    pub unsafe fn GetDlgItemTextW__0(&mut self, nID: i32, lpStr: LPTSTR, nMaxCount: i32) -> u32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetDlgItemText((*this_).m_hWnd, nID, lpStr, nMaxCount);
    }
    pub unsafe fn GetWindow(&mut self, nCmd: UINT) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindow((*this_).m_hWnd, nCmd);
    }
    pub unsafe fn GetWindowRect(&mut self, lpRect: LPRECT) -> i32 {
        let this_: *mut Self = self;
        ASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return GetWindowRect((*this_).m_hWnd, lpRect);
    }
    pub unsafe fn IsChild(&mut self, hWnd: HWND) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return IsChild((*this_).m_hWnd, hWnd);
    }
    pub unsafe fn IsDialogMessageW(&mut self, lpMsg: LPMSG) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return IsDialogMessage((*this_).m_hWnd, lpMsg);
    }
    pub unsafe fn IsDlgButtonChecked(&mut self, nIDButton: i32) -> UINT {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return IsDlgButtonChecked((*this_).m_hWnd, nIDButton);
    }
    pub unsafe fn PostMessageW(&mut self, message: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return PostMessage((*this_).m_hWnd, message, wParam, lParam);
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
    pub unsafe fn SendMessageW__1(hWnd: HWND, message: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        ATLASSERT!(IsWindow(hWnd) != 0);
        return SendMessage(hWnd, message, wParam, lParam);
    }
    pub unsafe fn SetActiveWindow(&mut self) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetActiveWindow((*this_).m_hWnd);
    }
    pub unsafe fn SetParent(&mut self, hWndNewParent: HWND) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetParent((*this_).m_hWnd, hWndNewParent);
    }
    pub unsafe fn SetWindowPos(&mut self, hWndInsertAfter: HWND, x: i32, y: i32, cx: i32, cy: i32, nFlags: UINT) -> BOOL {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd));
        return SetWindowPos((*this_).m_hWnd, hWndInsertAfter, x, y, cx, cy, nFlags);
    }
    pub unsafe fn ShowWindow(&mut self, nCmdShow: i32) -> i32 {
        let this_: *mut Self = self;
        ATLASSERT!(IsWindow((*this_).m_hWnd) != 0);
        return ShowWindow((*this_).m_hWnd, nCmdShow);
    }
}

impl _IDHWNDPAIR {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
