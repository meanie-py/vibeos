use crate::prelude::*;
use core::ffi::c_void;

/// CProgressDialog.cpp:43 `#define BUFFER_SIZE 256`, private to that TU (bytes per line buffer).
const BUFFER_SIZE: i32 = 256; // nolint: const-contradiction (CProgressDialog.cpp:43 private #define; other modules' BUFFER_SIZE are their own)






















unsafe extern "C" fn set_buffer(buffer: *mut LPWSTR, string: LPCWSTR) {
    if string.is_null() {
        *(*buffer).add(0) = UNICODE_NULL;
        return;
    }

    StringCbCopyW(*buffer, (BUFFER_SIZE) as usize, string);
}

unsafe extern "C" fn load_string(buffer: *mut LPWSTR, hInstance: HINSTANCE, uiResourceId: UINT) {
    let mut string: [u16; 256] = [0; 256];

    let _ = LoadStringW(hInstance, uiResourceId, string.as_mut_ptr(), (core::mem::size_of_val(&string) / core::mem::size_of_val(&string[0])) as i32);

    set_buffer(buffer, string.as_ptr());
}

unsafe extern "system" fn dialog_proc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut This: *mut CProgressDialog = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut CProgressDialog;

    match msg {
        WM_INITDIALOG => {
            let params: *mut create_params = lParam as *mut create_params;

            /* Note: until we set the hEvent, the object is protected by
             * the critical section held by StartProgress */
            SetWindowLongPtrW(hwnd, DWLP_USER, (*params).This as LONG_PTR);
            This = (*params).This;
            (*This).hwnd = hwnd;

            if ((*This).dwFlags & PROGDLG_NOPROGRESSBAR) != 0 {
                ShowWindow(GetDlgItem(hwnd, (IDC_PROGRESS_BAR as i32)), (SW_HIDE as i32));
            }
            if ((*This).dwFlags & PROGDLG_NOCANCEL) != 0 {
                ShowWindow(GetDlgItem(hwnd, (IDCANCEL as i32)), (SW_HIDE as i32));
            }
            if ((*This).dwFlags & PROGDLG_MARQUEEPROGRESS) != 0 {
                (*This).set_progress_marquee();
            }
            if ((*This).dwFlags & PROGDLG_NOMINIMIZE) != 0 {
                SetWindowLongW(hwnd, GWL_STYLE, GetWindowLongW(hwnd, GWL_STYLE) & ((!WS_MINIMIZEBOX)) as i32);
            }

            (*This).update_dialog(0xffffffff);
            (*This).dwUpdate = 0;
            (*This).isCancelled = (FALSE as i32);

            SetTimer(hwnd, ID_3SECONDS as UINT_PTR, 3 * 1000, None);

            SetEvent((*params).hEvent);
            return (TRUE) as INT_PTR;
        }

        __c if __c == WM_DLG_UPDATE as UINT => {
            EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
            (*This).update_dialog((*This).dwUpdate);
            (*This).dwUpdate = 0;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
            return (TRUE) as INT_PTR;
        }

        __c if __c == WM_DLG_DESTROY as UINT => {
            DestroyWindow(hwnd);
            PostThreadMessageW(GetCurrentThreadId(), WM_NULL, 0, 0); /* wake up the GetMessage */
            KillTimer(hwnd, ID_3SECONDS as UINT_PTR);

            return (TRUE) as INT_PTR;
        }

        WM_CLOSE | WM_COMMAND => {
            if msg == WM_CLOSE || wParam == (IDCANCEL as WPARAM) {
                EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
                (*This).isCancelled = (TRUE as i32);

                if *(*This).cancelMsg.add(0 as usize) == 0 {
                    load_string(core::ptr::addr_of_mut!((*This).cancelMsg), _AtlBaseModule.GetResourceInstance(), IDS_CANCELLING);
                }

                (*This).set_progress_marquee();
                EnableWindow(GetDlgItem((*This).hwnd, (IDCANCEL as i32)), (FALSE) as BOOL);
                (*This).update_dialog((UPDATE_LINE1 | UPDATE_LINE2 | UPDATE_LINE3) as DWORD);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
            }
            return (TRUE) as INT_PTR;
        }

        WM_TIMER => {
            EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
            if (*This).progressClock[29 as usize].ullMark != 0 {
                // We have enough info to take a guess
                let sizeDiff: ULONGLONG = (*This).progressClock[(*This).clockHand as usize].ullMark
                    - (*This).progressClock[(((*This).clockHand + 29) % 30) as usize].ullMark;
                let timeDiff: DWORD = (*This).progressClock[(*This).clockHand as usize].dwTime
                    - (*This).progressClock[(((*This).clockHand + 29) % 30) as usize].dwTime;
                let runDiff: DWORD = (*This).progressClock[(*This).clockHand as usize].dwTime
                    - (*This).dwStartTime;
                let sizeLeft: ULONGLONG = (*This).ullTotal - (*This).progressClock[(*This).clockHand as usize].ullMark;

                // A guess for time remaining based on the recent slope.
                let timeLeftD: DWORD = (((timeDiff as f64) * ((sizeLeft as f64)) / ((sizeDiff as f64))) as DWORD);
                // A guess for time remaining based on the start time and current position
                let timeLeftI: DWORD = (((runDiff as f64) * ((sizeLeft as f64)) / (((*This).progressClock[(*This).clockHand as usize].ullMark as f64))) as DWORD);

                StrFromTimeIntervalW((*This).lines[2 as usize], 128, ((timeLeftD as f64) * 0.3 + (timeLeftI as f64) * 0.7) as DWORD, 2);
                (*This).update_dialog((UPDATE_LINE1 << 2) as DWORD);
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

            return (TRUE) as INT_PTR;
        }

        _ => {}
    }
    return (FALSE) as INT_PTR;
}

unsafe extern "system" fn dialog_thread(lpParameter: LPVOID) -> DWORD {
    /* Note: until we set the hEvent in WM_INITDIALOG, the ProgressDialog object
     * is protected by the critical section held by StartProgress */
    let params: *mut create_params = lpParameter as *mut create_params;
    let mut hwnd: HWND;
    let mut msg: MSG = core::mem::zeroed();

    hwnd = CreateDialogParamW(_AtlBaseModule.GetResourceInstance(),
                              MAKEINTRESOURCEW!(IDD_PROGRESS_DLG),
                              (*params).hwndParent,
                              Some(core::mem::transmute(dialog_proc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR)),
                             (params as LPARAM));

    while GetMessageW(core::ptr::addr_of_mut!(msg), core::ptr::null_mut(), 0, 0) > 0
    {
        if IsWindow(hwnd) == 0 {
            break;
        }
        if IsDialogMessageW(hwnd, core::ptr::addr_of_mut!(msg)) == 0
        {
            TranslateMessage(core::ptr::addr_of_mut!(msg));
            DispatchMessageW(core::ptr::addr_of_mut!(msg));
        }
    }

    return 0;
}

impl CProgressDialog {
    pub unsafe fn set_progress_marquee(&mut self) {
        let this_: *mut Self = self;
        let hProgress: HWND = GetDlgItem((*this_).hwnd, (IDC_PROGRESS_BAR as i32));
        SetWindowLongW(hProgress, GWL_STYLE,
            GetWindowLongW(hProgress, GWL_STYLE) | (PBS_MARQUEE as i32));
    }
    pub unsafe fn update_dialog(&mut self, dwUpdate: DWORD) {
        let this_: *mut Self = self;
        let mut empty: [u16; 1] = [0];

        if (dwUpdate & (UPDATE_TITLE as DWORD)) != 0 {
            SetWindowTextW((*this_).hwnd, (*this_).title);
        }

        if (dwUpdate & (UPDATE_LINE1 as DWORD)) != 0 {
            SetDlgItemTextW((*this_).hwnd, (IDC_TEXT_LINE as i32), if (*this_).isCancelled != 0 { empty.as_mut_ptr() } else { (*this_).lines[0 as usize] });
        }
        if (dwUpdate & (UPDATE_LINE2 as DWORD)) != 0 {
            SetDlgItemTextW((*this_).hwnd, ((IDC_TEXT_LINE + 1) as i32), if (*this_).isCancelled != 0 { empty.as_mut_ptr() } else { (*this_).lines[1 as usize] });
        }
        if (dwUpdate & (UPDATE_LINE3 as DWORD)) != 0 {
            SetDlgItemTextW((*this_).hwnd, ((IDC_TEXT_LINE + 2) as i32), if (*this_).isCancelled != 0 { (*this_).cancelMsg } else { (*this_).lines[2 as usize] });
        }

        if (dwUpdate & (UPDATE_PROGRESS as DWORD)) != 0 {
            let mut ullTotal: ULONGLONG = (*this_).ullTotal;
            let mut ullCompleted: ULONGLONG = (*this_).ullCompleted;

            /* progress bar requires 32-bit coordinates */
            while (ullTotal >> 32) != 0 {
                ullTotal >>= 1;
                ullCompleted >>= 1;
            }

            SendDlgItemMessageW((*this_).hwnd, (IDC_PROGRESS_BAR as i32), PBM_SETRANGE32, 0, (ullTotal as DWORD) as LPARAM);
            SendDlgItemMessageW((*this_).hwnd, (IDC_PROGRESS_BAR as i32), PBM_SETPOS, (ullCompleted as DWORD) as WPARAM, 0);
        }
    }
    pub unsafe fn end_dialog(&mut self) {
        let this_: *mut Self = self;
        SendMessageW((*this_).hwnd, (WM_DLG_DESTROY as u32), 0, 0);
        /* native doesn't re-enable the window? */
        if !(*this_).hwndDisabledParent.is_null() {
            EnableWindow((*this_).hwndDisabledParent, (TRUE) as BOOL);
        }
        (*this_).hwnd = core::ptr::null_mut();
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).hwnd = core::ptr::null_mut();
            (*this_).lines[0 as usize] = HeapAlloc(GetProcessHeap(), 0, (BUFFER_SIZE) as SIZE_T) as LPWSTR;
            (*this_).lines[1 as usize] = HeapAlloc(GetProcessHeap(), 0, (BUFFER_SIZE) as SIZE_T) as LPWSTR;
            (*this_).lines[2 as usize] = HeapAlloc(GetProcessHeap(), 0, (BUFFER_SIZE) as SIZE_T) as LPWSTR;
            (*this_).cancelMsg = HeapAlloc(GetProcessHeap(), 0, (BUFFER_SIZE) as SIZE_T) as LPWSTR;
            (*this_).title = HeapAlloc(GetProcessHeap(), 0, (BUFFER_SIZE) as SIZE_T) as LPWSTR;

            // this_->lines[a][b] = this_->lines[c][d] = this_->lines[e][f] = value;
            // lines is an array of LPWSTR, so lines[i][j] is *lines[i].add(j).
            let __value_0 = UNICODE_NULL;
            *(*this_).lines[2 as usize].add(0 as usize) = __value_0;
            *(*this_).lines[1 as usize].add(0 as usize) = __value_0;
            *(*this_).lines[0 as usize].add(0 as usize) = __value_0;

            // this_->cancelMsg[x] = this_->title[y] = value;
            let __value_1 = UNICODE_NULL;
            *(*this_).title.add(0 as usize) = __value_1;
            *(*this_).cancelMsg.add(0 as usize) = __value_1;

            (*this_).clockHand = (-(1 as i32)) as UINT;
            (*this_).progressClock[29 as usize].ullMark = 0;
            (*this_).dwStartTime = GetTickCount();

            InitializeCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).hwnd.is_null() {
            (*this_).end_dialog();
        }
        HeapFree(GetProcessHeap(), 0, ((*this_).lines[0]).cast());
        HeapFree(GetProcessHeap(), 0, ((*this_).lines[1]).cast());
        HeapFree(GetProcessHeap(), 0, ((*this_).lines[2]).cast());
        HeapFree(GetProcessHeap(), 0, ((*this_).cancelMsg).cast());
        HeapFree(GetProcessHeap(), 0, ((*this_).title).cast());
        DeleteCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
    }
    pub unsafe fn StartProgressDialog(&mut self, hwndParent: HWND, punkEnableModeless: *mut IUnknown, dwFlags: DWORD, reserved: LPCVOID) -> HRESULT {
        let this_: *mut Self = self;
        let init = INITCOMMONCONTROLSEX {
            dwSize: core::mem::size_of::<INITCOMMONCONTROLSEX>() as DWORD,
            dwICC: ICC_ANIMATE_CLASS,
        };

        let mut params: create_params = create_params__make_0();
        let hThread: HANDLE;

        // TRACE("(%p, %p, %x, %p)\n", this, punkEnableModeless, dwFlags, reserved);
        if !punkEnableModeless.is_null() || !reserved.is_null() {
            FIXME!("Reserved parameters not null (%p, %p)\n", punkEnableModeless, reserved);
        }
        if dwFlags & PROGDLG_AUTOTIME != 0 {
            FIXME!("Flags PROGDLG_AUTOTIME not supported\n");
        }
        if dwFlags & PROGDLG_NOTIME != 0 {
            FIXME!("Flags PROGDLG_NOTIME not supported\n");
        }

        InitCommonControlsEx(core::ptr::addr_of!(init));

        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        if (*this_).hwnd as usize != 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
            return S_OK; /* as on XP */
        }
        (*this_).dwFlags = dwFlags;
        params.This = this_;
        params.hwndParent = hwndParent;
        params.hEvent = CreateEventW(
            core::ptr::null_mut(),
            (TRUE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null_mut(),
        );

        hThread = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(dialog_thread),
            core::ptr::addr_of_mut!(params) as LPVOID,
            0,
            core::ptr::null_mut(),
        );
        WaitForSingleObject(params.hEvent, INFINITE);
        CloseHandle(params.hEvent);
        CloseHandle(hThread);

        (*this_).hwndDisabledParent = core::ptr::null_mut();
        if hwndParent as usize != 0 && (dwFlags & PROGDLG_MODAL) != 0 {
            let hwndDisable: HWND = GetAncestor(hwndParent, GA_ROOT);
            if EnableWindow(hwndDisable, (FALSE) as BOOL) != 0 {
                (*this_).hwndDisabledParent = hwndDisable;
            }
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        return S_OK;
    }
    pub unsafe fn StopProgressDialog(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        if !(*this_).hwnd.is_null() {
            (*this_).end_dialog();
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        return S_OK;
    }
    pub unsafe fn SetTitle(&mut self, pwzTitle: LPCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let hwnd: HWND;

        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        set_buffer(core::ptr::addr_of_mut!((*this_).title), pwzTitle);
        (*this_).dwUpdate |= (UPDATE_TITLE as u32);
        hwnd = (*this_).hwnd;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        if hwnd as usize != 0 {
            SendMessageW(hwnd, (WM_DLG_UPDATE as u32), 0, 0);
        }

        return S_OK;
    }
    pub unsafe fn SetAnimation(&mut self, hInstance: HINSTANCE, uiResourceId: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let hAnimation: HWND = GetDlgItem((*this_).hwnd, (IDD_PROGRESS_DLG as i32));
        SetWindowLongW(hAnimation, GWL_STYLE,
            GetWindowLongW(hAnimation, GWL_STYLE) | (ACS_TRANSPARENT as i32) | (ACS_CENTER as i32) | (ACS_AUTOPLAY as i32));

        if Animate_OpenEx!(hAnimation, hInstance, MAKEINTRESOURCEW!(uiResourceId)) == 0 {
            return S_FALSE;
        }

        return S_OK;
    }
    pub unsafe fn HasUserCancelled(&mut self) -> BOOL {
        let this_: *mut Self = self;
        (*this_).isCancelled
    }
    pub unsafe fn SetProgress64(&mut self, ullCompleted: ULONGLONG, ullTotal: ULONGLONG) -> HRESULT {
        let this_: *mut Self = self;
        let mut hwnd: HWND;

        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        (*this_).ullTotal = ullTotal;
        (*this_).ullCompleted = ullCompleted;

        if GetTickCount().wrapping_sub((*this_).progressClock[(((*this_).clockHand + 29) % 30) as usize].dwTime) > 20 {
            (*this_).clockHand = ((*this_).clockHand + 1) % 30;
            (*this_).progressClock[(*this_).clockHand as usize].ullMark = ullCompleted;
            (*this_).progressClock[(*this_).clockHand as usize].dwTime = GetTickCount();
        }

        (*this_).dwUpdate |= (UPDATE_PROGRESS as u32);
        hwnd = (*this_).hwnd;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        if !hwnd.is_null() {
            SendMessageW(hwnd, (WM_DLG_UPDATE as u32), 0, 0);
        }

        return S_OK; // Windows sometimes returns S_FALSE
    }
    pub unsafe fn SetProgress(&mut self, dwCompleted: DWORD, dwTotal: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).SetProgress64(dwCompleted as ULONGLONG, dwTotal as ULONGLONG);
    }
    pub unsafe fn SetLine(&mut self, dwLineNum: DWORD, pwzLine: LPCWSTR, bPath: BOOL, reserved: LPCVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut dwLineNum = dwLineNum;
        let hwnd: HWND;

        if !reserved.is_null() {
            FIXME!("reserved pointer not null (%p)\n", reserved);
        }

        dwLineNum = dwLineNum.wrapping_sub(1);
        if dwLineNum >= 3 {  /* Windows seems to do something like that */
            dwLineNum = 0;
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        set_buffer(core::ptr::addr_of_mut!((*this_).lines[dwLineNum as usize]), pwzLine);
        (*this_).dwUpdate |= (UPDATE_LINE1 << dwLineNum) as u32;
        hwnd = if (*this_).isCancelled != 0 { core::ptr::null_mut() } else { (*this_).hwnd }; /* no sense to send the message if window cancelled */
        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        if !hwnd.is_null() {
            SendMessageW(hwnd, (WM_DLG_UPDATE as u32), 0, 0);
        }

        return S_OK;
    }
    pub unsafe fn SetCancelMsg(&mut self, pwzMsg: LPCWSTR, reserved: LPCVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut hwnd: HWND;

        if !reserved.is_null() {
            FIXME!("reserved pointer not null (%p)\n", reserved);
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        set_buffer(core::ptr::addr_of_mut!((*this_).cancelMsg), pwzMsg);
        (*this_).dwUpdate |= ((UPDATE_LINE1 << CANCEL_MSG_LINE) as u32);
        hwnd = if (*this_).isCancelled != 0 { (*this_).hwnd } else { core::ptr::null_mut() }; /* no sense to send the message if window not cancelled */
        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));

        if !hwnd.is_null() {
            SendMessageW(hwnd, (WM_DLG_UPDATE as u32), 0, 0);
        }

        return S_OK;
    }
    pub unsafe fn Timer(&mut self, dwTimerAction: DWORD, reserved: LPCVOID) -> HRESULT {
        let this_: *mut Self = self;
        if !reserved.is_null() {
            FIXME!("Reserved field not NULL but %p\n", reserved);
        }

        return S_OK;
    }
    pub unsafe fn GetWindow(&mut self, phwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        EnterCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        *phwnd = (*this_).hwnd;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*this_).cs));
        return S_OK;
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
}

impl create_params {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
