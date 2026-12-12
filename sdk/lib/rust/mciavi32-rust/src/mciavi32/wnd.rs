use crate::mciavi32::mmoutput::MCIAVI_PaintFrame;
use crate::mciavi32::mciavi::MCIAVI_mciClose;
use crate::mciavi32::mciavi::MCIAVI_mciGetOpenDev;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_50F427EB7D65: [u16; 20] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0020, 0x004D, 0x0043, 0x0049, 0x002D, 0x0041,
    0x0056, 0x0049, 0x0020, 0x0070, 0x006C, 0x0061, 0x0079, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_9F162BF901B0: [u16; 7] = [0x004Du16, 0x0043, 0x0049, 0x0041, 0x0056, 0x0049, 0x0000];

use core::ffi::c_void;

unsafe extern "system" fn MCIAVI_WindowProc(hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match uMsg {
        WM_CREATE => {
            SetWindowLongW(hWnd, 0, ((*(lParam as *mut CREATESTRUCTW)).lpCreateParams as LPARAM) as LONG);
            return DefWindowProcW(hWnd, uMsg, wParam, lParam);
        }

        WM_DESTROY => {
            MCIAVI_mciClose(GetWindowLongW(hWnd, 0) as UINT, MCI_WAIT as DWORD, core::ptr::null_mut());
            SetWindowLongW(hWnd, 0, 0 as LONG);
            return DefWindowProcW(hWnd, uMsg, wParam, lParam);
        }

        WM_ERASEBKGND => {
            let mut rect: RECT = core::mem::zeroed();
            GetClientRect(hWnd, core::ptr::addr_of_mut!(rect));
            FillRect(wParam as HDC, core::ptr::addr_of_mut!(rect) as LPCRECT, GetStockObject((BLACK_BRUSH as i32)) as HBRUSH);
            return 1;
        }

        WM_PAINT => {
            let mut wma: *mut WINE_MCIAVI = mciGetDriverData(GetWindowLongW(hWnd, 0) as UINT) as *mut WINE_MCIAVI;

            if wma.is_null() {
                return DefWindowProcW(hWnd, uMsg, wParam, lParam);
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

            /* the animation isn't playing, don't paint */
            if (*wma).dwStatus == MCI_MODE_NOT_READY {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                /* default paint handling */
                return DefWindowProcW(hWnd, uMsg, wParam, lParam);
            }

            if wParam != 0 {
                MCIAVI_PaintFrame(wma, wParam as HDC);
            } else {
                let mut ps: PAINTSTRUCT = core::mem::zeroed();
                BeginPaint(hWnd, core::ptr::addr_of_mut!(ps));
                MCIAVI_PaintFrame(wma, ps.hdc);
                EndPaint(hWnd, core::ptr::addr_of_mut!(ps));
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            return 1;
        }

        WM_SIZE => {
            let mut wma: *mut WINE_MCIAVI = mciGetDriverData(GetWindowLongW(hWnd, 0) as UINT) as *mut WINE_MCIAVI;

            if wma.is_null() {
                return DefWindowProcW(hWnd, uMsg, wParam, lParam);
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            (*wma).dest.right = LOWORD!(lParam as DWORD) as LONG;
            (*wma).dest.bottom = HIWORD!(lParam as DWORD) as LONG;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            return DefWindowProcW(hWnd, uMsg, wParam, lParam);
        }

        _ => {
            return DefWindowProcW(hWnd, uMsg, wParam, lParam);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_UnregisterClass() -> BOOL {
    return UnregisterClassW(RUSTCONV_WSTR_9F162BF901B0.as_ptr(), MCIAVI_hInstance);
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_RegisterClass() -> BOOL {
    let mut wndClass: WNDCLASSW = core::mem::zeroed();

    ZeroMemory!(
        &raw mut wndClass as *mut core::ffi::c_void,
        core::mem::size_of::<WNDCLASSW>(),
    );
    wndClass.style = CS_DBLCLKS as UINT;
    wndClass.lpfnWndProc =
        Some(MCIAVI_WindowProc);
    wndClass.cbWndExtra = core::mem::size_of::<MCIDEVICEID>() as core::ffi::c_int;
    wndClass.hInstance = MCIAVI_hInstance;
    wndClass.hCursor = LoadCursorW(
        0 as HINSTANCE,
        IDC_ARROW as LPCWSTR,
    );
    wndClass.hbrBackground =
        (COLOR_3DFACE + 1) as HBRUSH;
    wndClass.lpszClassName = RUSTCONV_WSTR_9F162BF901B0.as_ptr();

    if RegisterClassW(&raw mut wndClass) != 0 {
        return (TRUE) as BOOL;
    }
    if GetLastError() == ERROR_CLASS_ALREADY_EXISTS as DWORD {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_CreateWindow(
    mut wma: *mut WINE_MCIAVI,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_DGV_OPEN_PARMSW,
) -> BOOL {
    let mut hParent: HWND = core::ptr::null_mut();
    let mut dwStyle: DWORD = WS_OVERLAPPEDWINDOW;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    /* what should be done ? */
    if !(*wma).hWnd.is_null() {
        return (TRUE) as BOOL;
    }

    if (dwFlags & MCI_DGV_OPEN_PARENT) != 0 {
        hParent = (*lpParms).hWndParent;
    }
    if (dwFlags & MCI_DGV_OPEN_WS) != 0 {
        dwStyle = (*lpParms).dwStyle;
    }

    if !(*wma).hic.is_null() {
        SetRect(
            &raw mut rc,
            0,
            0,
            (*(*wma).outbih).biWidth,
            (*(*wma).outbih).biHeight,
        );
    } else {
        SetRect(
            &raw mut rc,
            0,
            0,
            (*(*wma).inbih).biWidth,
            (*(*wma).inbih).biHeight,
        );
    }

    AdjustWindowRect(&raw mut rc, dwStyle, (FALSE) as BOOL);
    if (dwStyle & (WS_CHILD | WS_POPUP)) == 0 {
        /* overlapped window ? */
        rc.right -= rc.left;
        rc.bottom -= rc.top;
        rc.top = CW_USEDEFAULT;
        rc.left = rc.top;
    }

    (*wma).hWnd = CreateWindowW!(
        RUSTCONV_WSTR_9F162BF901B0.as_ptr(),
        RUSTCONV_WSTR_50F427EB7D65.as_ptr(),
        dwStyle,
        rc.left,
        rc.top,
        rc.right,
        rc.bottom,
        hParent,
        0,
        MCIAVI_hInstance,
        ULongToPtr!((*wma).wDevID as ::core::ffi::c_ulong),
    );
    (*wma).hWndPaint = (*wma).hWnd;

    return ((*wma).hWnd != core::ptr::null_mut()) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciPut(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_DGV_PUT_PARMS,
) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    WINE_TRACE!("(%04x, %08lX, %p)\n", wDevID, dwFlags, lpParms);
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if dwFlags & MCI_TEST as DWORD != 0 {
        return 0 as DWORD;
    }
    EnterCriticalSection(&raw mut (*wma).cs);
    if dwFlags & MCI_DGV_RECT as DWORD != 0 {
        SetRect(
            &raw mut rc,
            (*lpParms).rc.left as ::core::ffi::c_int,
            (*lpParms).rc.top as ::core::ffi::c_int,
            ((*lpParms).rc.left + (*lpParms).rc.right) as ::core::ffi::c_int,
            ((*lpParms).rc.top + (*lpParms).rc.bottom) as ::core::ffi::c_int,
        );
    } else {
        GetClientRect((*wma).hWndPaint, &raw mut rc);
    }
    if dwFlags & MCI_DGV_PUT_CLIENT as DWORD != 0 {
        WINE_FIXME!("PUT_CLIENT %s\n", wine_dbgstr_rect(&raw mut rc));
        LeaveCriticalSection(&raw mut (*wma).cs);
        return MCIERR_UNRECOGNIZED_COMMAND as DWORD;
    }
    if dwFlags & MCI_DGV_PUT_DESTINATION as DWORD != 0 {
        WINE_TRACE!("PUT_DESTINATION %s\n", wine_dbgstr_rect(&raw mut rc));
        (*wma).dest = rc;
    }
    if dwFlags & MCI_DGV_PUT_FRAME as DWORD != 0 {
        WINE_FIXME!("PUT_FRAME %s\n", wine_dbgstr_rect(&raw mut rc));
        LeaveCriticalSection(&raw mut (*wma).cs);
        return MCIERR_UNRECOGNIZED_COMMAND as DWORD;
    }
    if dwFlags & MCI_DGV_PUT_SOURCE as DWORD != 0 {
        WINE_TRACE!("PUT_SOURCE %s\n", wine_dbgstr_rect(&raw mut rc));
        (*wma).source = rc;
    }
    if dwFlags & MCI_DGV_PUT_VIDEO as DWORD != 0 {
        WINE_FIXME!("PUT_VIDEO %s\n", wine_dbgstr_rect(&raw mut rc));
        LeaveCriticalSection(&raw mut (*wma).cs);
        return MCIERR_UNRECOGNIZED_COMMAND as DWORD;
    }
    if dwFlags & MCI_DGV_PUT_WINDOW as DWORD != 0 {
        WINE_TRACE!("PUT_WINDOW %s\n", wine_dbgstr_rect(&raw mut rc));
        SetWindowPos(
            (*wma).hWndPaint,
            ::core::ptr::null_mut::<HWND__>(),
            rc.left as ::core::ffi::c_int,
            rc.top as ::core::ffi::c_int,
            (rc.right - rc.left) as ::core::ffi::c_int,
            (rc.bottom - rc.top) as ::core::ffi::c_int,
            SWP_NOZORDER as UINT,
        );
    }
    LeaveCriticalSection(&raw mut (*wma).cs);
    return 0 as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciWhere(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_RECT_PARMS) -> DWORD {
    let wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);
    let mut rc: RECT = core::mem::zeroed();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    /* Ignore MCI_TEST flag. */

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (dwFlags & MCI_DGV_WHERE_DESTINATION) != 0 {
        if (dwFlags & MCI_DGV_WHERE_MAX) != 0 {
            GetClientRect((*wma).hWndPaint, core::ptr::addr_of_mut!(rc));
        } else {
            rc = (*wma).dest;
        }
    }
    if (dwFlags & MCI_DGV_WHERE_FRAME) != 0 {
        if (dwFlags & MCI_DGV_WHERE_MAX) != 0 {
            FIXME!("MCI_DGV_WHERE_FRAME_MAX\n");
        } else {
            FIXME!("MCI_DGV_WHERE_FRAME\n");
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_UNRECOGNIZED_COMMAND;
    }
    if (dwFlags & MCI_DGV_WHERE_SOURCE) != 0 {
        if (dwFlags & MCI_DGV_WHERE_MAX) != 0 {
            SetRect(
                core::ptr::addr_of_mut!(rc),
                0,
                0,
                (*(*wma).inbih).biWidth,
                (*(*wma).inbih).biHeight,
            );
        } else {
            rc = (*wma).source;
        }
    }
    if (dwFlags & MCI_DGV_WHERE_VIDEO) != 0 {
        if (dwFlags & MCI_DGV_WHERE_MAX) != 0 {
            FIXME!("WHERE_VIDEO_MAX\n");
        } else {
            FIXME!("WHERE_VIDEO\n");
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_UNRECOGNIZED_COMMAND;
    }
    if (dwFlags & MCI_DGV_WHERE_WINDOW) != 0 {
        if (dwFlags & MCI_DGV_WHERE_MAX) != 0 {
            GetWindowRect(GetDesktopWindow(), core::ptr::addr_of_mut!(rc));
        } else {
            GetWindowRect((*wma).hWndPaint, core::ptr::addr_of_mut!(rc));
        }
    }

    /* In MCI, RECT structure is used differently: rc.right = width & rc.bottom = height
     * So convert the normal RECT into a MCI RECT before returning */
    SetRect(
        core::ptr::addr_of_mut!((*lpParms).rc),
        rc.left,
        rc.top,
        rc.right - rc.left,
        rc.bottom - rc.top,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciWindow(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_WINDOW_PARMSW) -> DWORD {
    let wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (dwFlags & (MCI_TEST as DWORD)) != 0 {
        return 0 as DWORD;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (dwFlags & (MCI_DGV_WINDOW_HWND as DWORD)) != 0 {
        if IsWindow((*lpParms).hWnd) != 0 {
            if !(*wma).hWnd.is_null() {
                ShowWindow((*wma).hWnd, SW_HIDE as i32);
            }
            (*wma).hWndPaint = if (*lpParms).hWnd == core::ptr::null_mut() {
                (*wma).hWnd
            } else {
                (*lpParms).hWnd
            };
        }
    }
    if (dwFlags & (MCI_DGV_WINDOW_STATE as DWORD)) != 0 {
        ShowWindow((*wma).hWndPaint, (*lpParms).nCmdShow as i32);
    }
    if (dwFlags & (MCI_DGV_WINDOW_TEXT as DWORD)) != 0 {
        SetWindowTextW((*wma).hWndPaint, (*lpParms).lpstrText as LPCWSTR);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return 0 as DWORD;
}
