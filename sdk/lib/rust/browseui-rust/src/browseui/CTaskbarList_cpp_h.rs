use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_258F57B256D3: [WCHAR; 10] = [0x0053, 0x0048, 0x0045, 0x004C, 0x004C, 0x0048, 0x004F, 0x004F, 0x004B, 0x0000];
pub static CPP_COM_WSTR_BB39C012AB62: [WCHAR; 14] = [0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x005F, 0x0054, 0x0072, 0x0061, 0x0079, 0x0057, 0x006E, 0x0064, 0x0000];

use core::ffi::c_void;






































impl CTaskbarList {
    pub unsafe fn TaskWnd(&mut self) -> HWND {
        let this_: *mut Self = self;
        let mut hTrayWnd: HWND;
        if !(*this_).m_hTaskWnd.is_null() && IsWindow((*this_).m_hTaskWnd) != 0 {
            return (*this_).m_hTaskWnd;
        }

        hTrayWnd = FindWindowW(CPP_COM_WSTR_BB39C012AB62.as_ptr(), core::ptr::null_mut());
        if !hTrayWnd.is_null() {
            (*this_).m_hTaskWnd = SendMessageW(hTrayWnd, (TWM_GETTASKSWITCH as u32), 0, 0) as HWND;
        }
        return (*this_).m_hTaskWnd;
    }
    pub unsafe fn SendTaskWndShellHook(&mut self, wParam: WPARAM, hWnd: HWND) {
        let this_: *mut Self = self;
        let hTaskWnd: HWND = (*this_).TaskWnd();
        if !hTaskWnd.is_null() && (*this_).m_ShellHookMsg != 0 {
            SendMessageW(hTaskWnd, (*this_).m_ShellHookMsg, wParam, hWnd as LPARAM);
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_hTaskWnd = core::ptr::null_mut();
        {
            (*this_).m_ShellHookMsg = RegisterWindowMessageW(CPP_COM_WSTR_258F57B256D3.as_ptr());
        }
    }
    pub unsafe fn SetTabProperties(&mut self, hwnd: HWND,
        stpFlags: STPFLAG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetProgressValue(&mut self, hwnd: HWND,
        ullCompleted: ULONGLONG,
        ullTotal: ULONGLONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetProgressState(&mut self, hwnd: HWND,
        tbpFlags: TBPFLAG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn RegisterTab(&mut self, hwnd: HWND,
        hwndMDI: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn UnregisterTab(&mut self, hwndTab: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetTabOrder(&mut self, hwndTab: HWND,
        hwndInsertBefore: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetTabActive(&mut self, hwndTab: HWND,
        hwndMDI: HWND,
        dwReserved: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn ThumbBarAddButtons(&mut self, hwnd: HWND,
        cButtons: UINT,
        pButton: LPTHUMBBUTTON,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn ThumbBarUpdateButtons(&mut self, hwnd: HWND,
        cButtons: UINT,
        pButton: LPTHUMBBUTTON,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn ThumbBarSetImageList(&mut self, hwnd: HWND,
        himl: HIMAGELIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetOverlayIcon(&mut self, hwnd: HWND,
        hIcon: HICON,
        pszDescription: LPCWSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetThumbnailTooltip(&mut self, hwnd: HWND,
        pszTip: LPCWSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn SetThumbnailClip(&mut self, hwnd: HWND,
        prcClip: *mut RECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn MarkFullscreenWindow(&mut self, hwnd: HWND,
        fFullscreen: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn HrInit(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_ShellHookMsg == 0 {
            return E_OUTOFMEMORY;
        }

        if (*this_).TaskWnd().is_null() {
            return E_HANDLE;
        }

        return S_OK;
    }
    pub unsafe fn AddTab(&mut self, hwnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SendTaskWndShellHook((HSHELL_WINDOWCREATED) as WPARAM, hwnd);
        return S_OK;
    }
    pub unsafe fn DeleteTab(&mut self, hwnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SendTaskWndShellHook((HSHELL_WINDOWDESTROYED) as WPARAM, hwnd);
        return S_OK;
    }
    pub unsafe fn ActivateTab(&mut self, hwnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SendTaskWndShellHook((HSHELL_WINDOWACTIVATED) as WPARAM, hwnd);
        return S_OK;
    }
    pub unsafe fn SetActiveAlt(&mut self, hwnd: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
}
