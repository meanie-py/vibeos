use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut LOCALUI_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut cmd_AddPortW: [WCHAR; 8] = [
    'A' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cmd_ConfigureLPTPortCommandOKW: [WCHAR; 26] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'K' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cmd_DeletePortW: [WCHAR; 11] = [
    'D' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cmd_GetDefaultCommConfigW: [WCHAR; 21] = [
    'G' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cmd_GetTransmissionRetryTimeoutW: [WCHAR; 28] = [
    'G' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cmd_PortIsValidW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cmd_SetDefaultCommConfigW: [WCHAR; 21] = [
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut fmt_uW: [WCHAR; 3] = [
    '%' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut portname_LPT: [WCHAR; 4] = [
    'L' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut portname_COM: [WCHAR; 4] = [
    'C' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut portname_FILE: [WCHAR; 6] = [
    'F' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut portname_CUPS: [WCHAR; 6] = [
    'C' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut portname_LPR: [WCHAR; 5] = [
    'L' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut XcvMonitorW: [WCHAR; 13] = [
    ',' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut XcvPortW: [WCHAR; 10] = [
    ',' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

// WINE_DEFAULT_DEBUG_CHANNEL(localui): debug channel is handled by the crate's DPRINT macros.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct addportui_t {
    pub portname: LPWSTR,
    pub hXcv: HANDLE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct lptconfig_t {
    pub hXcv: HANDLE,
    pub value: DWORD,
}

unsafe extern "C" fn strdupWW(pPrefix: LPCWSTR, pSuffix: LPCWSTR) -> LPWSTR {
    let mut ptr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    len = (lstrlenW(pPrefix)
        + (if !pSuffix.is_null() {
            lstrlenW(pSuffix)
        } else {
            0
        })
        + 1) as DWORD;
    ptr = HeapAlloc(
        GetProcessHeap(),
        0,
        (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if !ptr.is_null() {
        lstrcpyW(ptr, pPrefix);
        if !pSuffix.is_null() {
            lstrcatW(ptr, pSuffix);
        }
    }
    return ptr;
}

unsafe extern "C" fn dlg_configure_com(hXcv: HANDLE, hWnd: HWND, pPortName: PCWSTR) -> BOOL {
    let mut cfg: COMMCONFIG = core::mem::zeroed();
    let mut shortname: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut status: DWORD = 0;
    let mut dummy: DWORD = 0;
    let mut len: DWORD = 0;
    let mut res: BOOL = 0;

    /* strip the colon (pPortName is never empty here) */
    len = lstrlenW(pPortName as LPCWSTR) as DWORD;
    shortname = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if !shortname.is_null() {
        memcpy(
            shortname as *mut core::ffi::c_void,
            pPortName as *const core::ffi::c_void,
            ((len.wrapping_sub(1 as DWORD)) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        );
        *shortname.offset(len.wrapping_sub(1 as DWORD) as isize) = 0 as WCHAR;

        /* get current settings */
        len = FIELD_OFFSET!(COMMCONFIG, wcProviderData[1]) as DWORD;
        status = ERROR_SUCCESS as DWORD;
        res = XcvDataW(
            hXcv,
            core::ptr::addr_of!(cmd_GetDefaultCommConfigW) as PCWSTR,
            shortname as PBYTE,
            (((lstrlenW(shortname as LPCWSTR) + 1 as i32) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)) as DWORD,
            core::ptr::addr_of_mut!(cfg) as PBYTE,
            len,
            core::ptr::addr_of_mut!(len),
            core::ptr::addr_of_mut!(status),
        ) as BOOL;

        if res != 0 && status == ERROR_SUCCESS as DWORD {
            /* display the Dialog */
            res = CommConfigDialogW(
                pPortName as LPCWSTR,
                hWnd,
                core::ptr::addr_of_mut!(cfg),
            );
            if res != 0 {
                status = ERROR_SUCCESS as DWORD;
                /* set new settings */
                res = XcvDataW(
                    hXcv,
                    core::ptr::addr_of!(cmd_SetDefaultCommConfigW) as PCWSTR,
                    core::ptr::addr_of_mut!(cfg) as PBYTE,
                    len,
                    core::ptr::addr_of_mut!(dummy) as PBYTE,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(len),
                    core::ptr::addr_of_mut!(status),
                ) as BOOL;
            }
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            shortname as PVOID,
        );
        return res;
    }
    return FALSE as BOOL;
}

unsafe extern "C" fn dlg_configure_lpt(hXcv: HANDLE, hWnd: HWND) -> BOOL {
    let mut data: lptconfig_t = lptconfig_t {
        hXcv: core::ptr::null_mut(),
        value: 0,
    };
    let mut res: BOOL = 0;

    data.hXcv = hXcv;

    res = DialogBoxParamW(
        LOCALUI_hInstance,
        MAKEINTRESOURCEW!(LPTCONFIG_DIALOG) as LPCWSTR,
        hWnd,
        Some(dlgproc_lptconfig),
        core::ptr::addr_of_mut!(data) as LPARAM,
    ) as BOOL;

    if res == 0 {
        SetLastError(ERROR_CANCELLED as DWORD);
    }
    return res;
}

unsafe extern "C" fn dlg_port_already_exists(hWnd: HWND, portname: LPCWSTR) {
    let mut res_PortW: [WCHAR; (IDS_LOCALPORT_MAXLEN as _)] = [0; (IDS_LOCALPORT_MAXLEN as _)];
    let mut res_PortExistsW: [WCHAR; (IDS_PORTEXISTS_MAXLEN as _)] = [0; (IDS_PORTEXISTS_MAXLEN as _)];
    let mut message: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;

    res_PortW[0 as usize] = 0 as WCHAR;
    res_PortExistsW[0 as usize] = 0 as WCHAR;
    LoadStringW(
        LOCALUI_hInstance,
        IDS_LOCALPORT as UINT,
        res_PortW.as_mut_ptr(),
        (IDS_LOCALPORT_MAXLEN as i32),
    );
    LoadStringW(
        LOCALUI_hInstance,
        IDS_PORTEXISTS as UINT,
        res_PortExistsW.as_mut_ptr(),
        (IDS_PORTEXISTS_MAXLEN as i32),
    );

    len = (lstrlenW(portname) + (IDS_PORTEXISTS_MAXLEN as i32) + 1) as DWORD;
    message = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if !message.is_null() {
        *message.offset(0 as isize) = 0 as WCHAR;
        _swprintf(
            message as *mut wchar_t,
            res_PortExistsW.as_mut_ptr(),
            portname,
        );
        MessageBoxW(
            hWnd,
            message as LPCWSTR,
            res_PortW.as_mut_ptr() as LPCWSTR,
            (MB_OK | MB_ICONERROR) as UINT,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            message as PVOID,
        );
    }
}

unsafe extern "C" fn dlg_invalid_portname(hWnd: HWND, portname: LPCWSTR) {
    let mut res_PortW: [WCHAR; (IDS_LOCALPORT_MAXLEN as _)] = [0; (IDS_LOCALPORT_MAXLEN as _)];
    let mut res_InvalidNameW: [WCHAR; (IDS_INVALIDNAME_MAXLEN as _)] = [0; (IDS_INVALIDNAME_MAXLEN as _)];
    let mut message: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    res_PortW[0 as usize] = '\0' as WCHAR;
    res_InvalidNameW[0 as usize] = '\0' as WCHAR;
    LoadStringW(
        LOCALUI_hInstance,
        IDS_LOCALPORT as UINT,
        core::ptr::addr_of_mut!(res_PortW) as LPWSTR,
        (IDS_LOCALPORT_MAXLEN as i32),
    );
    LoadStringW(
        LOCALUI_hInstance,
        IDS_INVALIDNAME as UINT,
        core::ptr::addr_of_mut!(res_InvalidNameW) as LPWSTR,
        (IDS_INVALIDNAME_MAXLEN as i32),
    );

    len = (lstrlenW(portname) + (IDS_INVALIDNAME_MAXLEN as i32)) as DWORD;
    message = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if !message.is_null() {
        *message.offset(0 as isize) = '\0' as WCHAR;
        _swprintf(
            message as *mut WCHAR,
            core::ptr::addr_of_mut!(res_InvalidNameW) as *mut WCHAR,
            portname,
        );
        MessageBoxW(
            hWnd,
            message as LPCWSTR,
            core::ptr::addr_of_mut!(res_PortW) as *mut WCHAR as LPCWSTR,
            (MB_OK | MB_ICONERROR) as UINT,
        );
        HeapFree(GetProcessHeap(), 0 as DWORD, message as PVOID);
    }
}

unsafe extern "C" fn dlg_nothingtoconfig(hWnd: HWND) {
    let mut res_PortW: [WCHAR; (IDS_LOCALPORT_MAXLEN as _)] = [0; (IDS_LOCALPORT_MAXLEN as _)];
    let mut res_nothingW: [WCHAR; (IDS_NOTHINGTOCONFIG_MAXLEN as _)] = [0; (IDS_NOTHINGTOCONFIG_MAXLEN as _)];

    res_PortW[0 as usize] = '\0' as i32 as WCHAR;
    res_nothingW[0 as usize] = '\0' as i32 as WCHAR;
    LoadStringW(
        LOCALUI_hInstance,
        IDS_LOCALPORT as UINT,
        core::ptr::addr_of_mut!(res_PortW) as LPWSTR,
        (IDS_LOCALPORT_MAXLEN as i32),
    );
    LoadStringW(
        LOCALUI_hInstance,
        IDS_NOTHINGTOCONFIG as UINT,
        core::ptr::addr_of_mut!(res_nothingW) as LPWSTR,
        (IDS_NOTHINGTOCONFIG_MAXLEN as i32),
    );

    MessageBoxW(
        hWnd,
        core::ptr::addr_of_mut!(res_nothingW) as *mut WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!(res_PortW) as *mut WCHAR as LPCWSTR,
        (MB_OK | MB_ICONINFORMATION) as UINT,
    );
}

unsafe extern "C" fn dlg_win32error(hWnd: HWND, lasterror: DWORD) {
    let mut res_PortW: [WCHAR; (IDS_LOCALPORT_MAXLEN as _)] = [0; (IDS_LOCALPORT_MAXLEN as _)];
    let mut message: LPWSTR = core::ptr::null_mut();
    let mut res: DWORD = 0;

    res_PortW[0] = '\0' as WCHAR;
    LoadStringW(
        LOCALUI_hInstance,
        IDS_LOCALPORT as UINT,
        core::ptr::addr_of_mut!(res_PortW) as *mut WCHAR as LPWSTR,
        (IDS_LOCALPORT_MAXLEN as i32),
    );

    res = FormatMessageW(
        (FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_SYSTEM) as DWORD,
        core::ptr::null(),
        lasterror,
        0 as DWORD,
        core::ptr::addr_of_mut!(message) as LPWSTR,
        0 as DWORD,
        core::ptr::null_mut(),
    );

    if res > 0 as DWORD {
        MessageBoxW(
            hWnd,
            message as LPCWSTR,
            core::ptr::addr_of_mut!(res_PortW) as *mut WCHAR as LPCWSTR,
            (MB_OK | MB_ICONERROR) as UINT,
        );
        LocalFree(message as HLOCAL);
    }
}
unsafe extern "system" fn dlgproc_addport(mut hwnd: HWND, mut msg: UINT, mut wparam: WPARAM, mut lparam: LPARAM) -> INT_PTR {
    let mut data: *mut addportui_t = core::ptr::null_mut();
    let mut status: DWORD = 0;
    let mut dummy: DWORD = 0;
    let mut len: DWORD = 0;
    let mut res: DWORD = 0;

    match msg {
        WM_INITDIALOG => {
            SetWindowLongPtrW(hwnd, DWLP_USER as ::core::ffi::c_int, lparam as LONG_PTR);
            return TRUE as INT_PTR;
        }

        WM_COMMAND => {
            if wparam == MAKEWPARAM!(IDOK as WORD, BN_CLICKED as WORD) as WPARAM {
                data = GetWindowLongPtrW(hwnd, DWLP_USER as ::core::ffi::c_int) as *mut addportui_t;
                /* length in WCHAR, without the '\0' */
                len = SendDlgItemMessageW(
                    hwnd,
                    ADDPORT_EDIT as ::core::ffi::c_int,
                    WM_GETTEXTLENGTH as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                ) as DWORD;
                (*data).portname = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    (len.wrapping_add(1 as DWORD) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                ) as LPWSTR;

                if (*data).portname.is_null() {
                    EndDialog(hwnd, FALSE as INT_PTR);
                    return TRUE as INT_PTR;
                }
                /* length is in WCHAR, including the '\0' */
                GetDlgItemTextW(
                    hwnd,
                    ADDPORT_EDIT as ::core::ffi::c_int,
                    (*data).portname,
                    len.wrapping_add(1 as DWORD) as ::core::ffi::c_int,
                );
                status = ERROR_SUCCESS as DWORD;
                res = XcvDataW(
                    (*data).hXcv,
                    &raw const cmd_PortIsValidW as PCWSTR,
                    (*data).portname as PBYTE,
                    ((lstrlenW((*data).portname as LPCWSTR) + 1 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD,
                    &raw mut dummy as PBYTE,
                    0 as DWORD,
                    &raw mut len,
                    &raw mut status,
                ) as DWORD;

                if res != 0 && status == ERROR_SUCCESS as DWORD {
                    /* The caller must free data->portname */
                    EndDialog(hwnd, TRUE as INT_PTR);
                    return TRUE as INT_PTR;
                }

                if res != 0 && status == ERROR_INVALID_NAME as DWORD {
                    dlg_invalid_portname(hwnd, (*data).portname as LPCWSTR);
                    HeapFree(GetProcessHeap(), 0 as DWORD, (*data).portname as PVOID);
                    (*data).portname = core::ptr::null_mut::<WCHAR>();
                    return TRUE as INT_PTR;
                }

                dlg_win32error(hwnd, status);
                HeapFree(GetProcessHeap(), 0 as DWORD, (*data).portname as PVOID);
                (*data).portname = core::ptr::null_mut::<WCHAR>();
                return TRUE as INT_PTR;
            }

            if wparam == MAKEWPARAM!(IDCANCEL as WORD, BN_CLICKED as WORD) as WPARAM {
                EndDialog(hwnd, FALSE as INT_PTR);
                return TRUE as INT_PTR;
            }
            return FALSE as INT_PTR;
        }

        _ => {}
    }
    return FALSE as INT_PTR;
}

unsafe extern "system" fn dlgproc_lptconfig(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> INT_PTR {
    let mut data: *mut lptconfig_t = core::ptr::null_mut();
    let mut bufferW: [WCHAR; 16] = [0; 16];
    let mut status: DWORD = 0;
    let mut dummy: DWORD = 0;
    let mut len: DWORD = 0;
    let mut res: DWORD = 0;

    match msg {
        WM_INITDIALOG => {
            SetWindowLongPtrW(hwnd, DWLP_USER, lparam);
            data = lparam as *mut lptconfig_t;

            /* Get current setting */
            (*data).value = 45 as DWORD;
            status = ERROR_SUCCESS as DWORD;
            res = XcvDataW(
                (*data).hXcv,
                &raw const cmd_GetTransmissionRetryTimeoutW as PCWSTR,
                &raw mut dummy as PBYTE,
                0 as DWORD,
                &raw mut (*data).value as PBYTE,
                ::core::mem::size_of::<DWORD>() as DWORD,
                &raw mut len,
                &raw mut status,
            ) as DWORD;

            /* Set current setting as the initial value in the Dialog */
            SetDlgItemInt(hwnd, (LPTCONFIG_EDIT as i32), (*data).value as UINT, (FALSE) as BOOL);
            return TRUE as INT_PTR;
        }

        WM_COMMAND => {
            if wparam == MAKEWPARAM!(IDOK, BN_CLICKED) as WPARAM {
                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut lptconfig_t;

                status = FALSE as DWORD;
                res = GetDlgItemInt(
                    hwnd,
                    (LPTCONFIG_EDIT as i32),
                    &raw mut status as *mut BOOL,
                    (FALSE) as BOOL,
                ) as DWORD;
                /* length is in WCHAR, including the '\0' */
                GetDlgItemTextW(
                    hwnd,
                    (LPTCONFIG_EDIT as i32),
                    &raw mut bufferW as *mut WCHAR as LPWSTR,
                    (::core::mem::size_of::<[WCHAR; 16]>() / ::core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
                );

                /* native localui.dll use the same limits */
                if (res > 0 as DWORD) && (res < 1000000 as DWORD) && status != 0 {
                    _swprintf(
                        &raw mut bufferW as *mut WCHAR,
                        &raw const fmt_uW as PCWSTR,
                        res,
                    );
                    res = XcvDataW(
                        (*data).hXcv,
                        &raw const cmd_ConfigureLPTPortCommandOKW as PCWSTR,
                        &raw mut bufferW as *mut WCHAR as PBYTE,
                        ((lstrlenW(&raw mut bufferW as *mut WCHAR as LPCWSTR)
                            + 1) as usize)
                            .wrapping_mul(::core::mem::size_of::<WCHAR>()) as DWORD,
                        &raw mut dummy as PBYTE,
                        0 as DWORD,
                        &raw mut len,
                        &raw mut status,
                    ) as DWORD;

                    EndDialog(hwnd, (TRUE) as INT_PTR);
                    return TRUE as INT_PTR;
                }

                /* Set initial value and rerun the Dialog */
                SetDlgItemInt(hwnd, (LPTCONFIG_EDIT as i32), (*data).value as UINT, (FALSE) as BOOL);
                return TRUE as INT_PTR;
            }

            if wparam == MAKEWPARAM!(IDCANCEL, BN_CLICKED) as WPARAM {
                EndDialog(hwnd, (FALSE) as INT_PTR);
                return TRUE as INT_PTR;
            }
            return FALSE as INT_PTR;
        }

        _ => {}
    }
    return FALSE as INT_PTR;
}

unsafe extern "C" fn get_type_from_name(name: LPCWSTR) -> DWORD {
    let mut hfile: HANDLE;
    if _wcsnicmp(name, core::ptr::addr_of!(portname_LPT) as LPCWSTR, (ARRAY_SIZE!(portname_LPT) - 1) as _) == 0 {
        return PORT_IS_LPT;
    }
    if _wcsnicmp(name, core::ptr::addr_of!(portname_COM) as LPCWSTR, (ARRAY_SIZE!(portname_COM) - 1) as _) == 0 {
        return PORT_IS_COM;
    }
    if _wcsicmp(name, core::ptr::addr_of!(portname_FILE) as LPCWSTR) == 0 {
        return PORT_IS_FILE;
    }
    if *name.offset(0 as isize) == '/' as u16 {
        return PORT_IS_UNIXNAME;
    }
    if *name.offset(0 as isize) == '|' as u16 {
        return PORT_IS_PIPE;
    }
    if wcsncmp(name, core::ptr::addr_of!(portname_CUPS) as LPCWSTR, (ARRAY_SIZE!(portname_CUPS) - 1) as _) == 0 {
        return PORT_IS_CUPS;
    }
    if wcsncmp(name, core::ptr::addr_of!(portname_LPR) as LPCWSTR, (ARRAY_SIZE!(portname_LPR) - 1) as _) == 0 {
        return PORT_IS_LPR;
    }
    /* Must be a file or a directory. Does the file exist ? */
    hfile = CreateFileW(name, GENERIC_WRITE, 0, core::ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());

    if hfile == INVALID_HANDLE_VALUE {
        /* Can we create the file? */
        hfile = CreateFileW(name, GENERIC_WRITE, 0, core::ptr::null_mut(), OPEN_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, core::ptr::null_mut());
    }
    if hfile != INVALID_HANDLE_VALUE {
        CloseHandle(hfile);
        return PORT_IS_FILENAME;
    }
    /* We can't use the name. use GetLastError() for the reason */
    return PORT_IS_UNKNOWN;
}

unsafe extern "C" fn open_monitor_by_name(pPrefix: LPCWSTR, pPort: LPCWSTR, phandle: *mut HANDLE) -> BOOL {
    let mut pd: PRINTER_DEFAULTSW = core::mem::zeroed();
    let mut fullname: LPWSTR = core::ptr::null_mut();
    let mut res: BOOL = 0;
    *phandle = core::ptr::null_mut();
    TRACE!("(%s,%s)\n", debugstr_w(pPrefix), debugstr_w(pPort));
    fullname = strdupWW(pPrefix, pPort);
    pd.pDatatype = core::ptr::null_mut();
    pd.pDevMode = core::ptr::null_mut();
    pd.DesiredAccess = SERVER_ACCESS_ADMINISTER;
    res = OpenPrinterW(fullname, phandle, core::ptr::addr_of_mut!(pd));
    HeapFree(GetProcessHeap(), 0, fullname as LPVOID);
    return res;
}

unsafe extern "system" fn localui_AddPortUI(pName: PCWSTR, hWnd: HWND, pMonitorName: PCWSTR, ppPortName: *mut PWSTR) -> BOOL {
    let mut data: addportui_t = core::mem::zeroed();
    let mut hXcv: HANDLE = core::ptr::null_mut();
    let mut needed: DWORD = 0;
    let mut dummy: DWORD = 0;
    let mut status: DWORD = 0;
    let mut res: DWORD = FALSE;

    if open_monitor_by_name(core::ptr::addr_of!(XcvMonitorW) as LPCWSTR, pMonitorName as LPCWSTR, core::ptr::addr_of_mut!(hXcv)) != 0 {

        ZeroMemory!(core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void, core::mem::size_of::<addportui_t>());
        data.hXcv = hXcv;
        res = DialogBoxParamW(LOCALUI_hInstance, MAKEINTRESOURCEW!(ADDPORT_DIALOG) as LPCWSTR, hWnd,
                               Some(dlgproc_addport),
                               core::ptr::addr_of_mut!(data) as LPARAM) as DWORD;

        if !ppPortName.is_null() {
            *ppPortName = core::ptr::null_mut();
        }

        if res != 0 {
            res = XcvDataW(hXcv, core::ptr::addr_of!(cmd_AddPortW) as PCWSTR, data.portname as PBYTE,
                            ((lstrlenW(data.portname as LPCWSTR) + 1) as usize
                                * core::mem::size_of::<WCHAR>()) as DWORD,
                            core::ptr::addr_of_mut!(dummy) as PBYTE, 0, core::ptr::addr_of_mut!(needed), core::ptr::addr_of_mut!(status)) as DWORD;

            if res != 0 && status == ERROR_SUCCESS && !ppPortName.is_null() {
                /* Native localui uses GlobalAlloc also.
                   The caller must GlobalFree the buffer */
                *ppPortName = GlobalAlloc(GPTR as UINT,
                    ((lstrlenW(data.portname as LPCWSTR) + 1) as usize
                        * core::mem::size_of::<WCHAR>()) as SIZE_T) as PWSTR;
                if !(*ppPortName).is_null() {
                    lstrcpyW(*ppPortName, data.portname as LPCWSTR);
                }
            }

            if res != 0 && status == ERROR_ALREADY_EXISTS {
                dlg_port_already_exists(hWnd, data.portname as LPCWSTR);
                /* Native localui also return "TRUE" from AddPortUI in this case */
            }

            HeapFree(GetProcessHeap(), 0, data.portname as PVOID);
        }
        else
        {
            SetLastError(ERROR_CANCELLED);
        }
        ClosePrinter(hXcv);
    }

    return res as BOOL;
}

unsafe extern "system" fn localui_ConfigurePortUI(
    pName: PCWSTR,
    hWnd: HWND,
    pPortName: PCWSTR,
) -> BOOL {
    let mut hXcv: HANDLE = core::ptr::null_mut();
    let mut res: DWORD = 0;
    if open_monitor_by_name(&raw const XcvPortW as LPCWSTR, pPortName as LPCWSTR, &raw mut hXcv) != 0 {
        res = get_type_from_name(pPortName as LPCWSTR);
        match res {
            PORT_IS_COM => {
                res = dlg_configure_com(hXcv, hWnd, pPortName) as DWORD;
            }
            PORT_IS_LPT => {
                res = dlg_configure_lpt(hXcv, hWnd) as DWORD;
            }
            _ => {
                dlg_nothingtoconfig(hWnd);
                SetLastError(ERROR_CANCELLED as DWORD);
                res = FALSE as DWORD;
            }
        }
        ClosePrinter(hXcv);
        return res as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "system" fn localui_DeletePortUI(pName: PCWSTR, hWnd: HWND, pPortName: PCWSTR) -> BOOL {
    let mut hXcv: HANDLE = core::ptr::null_mut();
    let mut dummy: DWORD = 0;
    let mut needed: DWORD = 0;
    let mut status: DWORD = 0;

    TRACE!(
        "(%s, %p, %s)\n",
        debugstr_w(pName as *const WCHAR),
        hWnd,
        debugstr_w(pPortName as *const WCHAR)
    );

    if (!pPortName.is_null()) == false || *pPortName.offset(0 as isize) == 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    if open_monitor_by_name(
        core::ptr::addr_of!(XcvPortW) as LPCWSTR,
        pPortName as LPCWSTR,
        core::ptr::addr_of_mut!(hXcv),
    ) != 0
    {
        if XcvDataW(
            hXcv,
            core::ptr::addr_of!(cmd_DeletePortW) as PCWSTR,
            pPortName as LPBYTE,
            ((lstrlenW(pPortName as LPCWSTR) + 1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
            core::ptr::addr_of_mut!(dummy) as LPBYTE,
            0 as DWORD,
            core::ptr::addr_of_mut!(needed),
            core::ptr::addr_of_mut!(status),
        ) != 0
        {
            ClosePrinter(hXcv);
            if status != ERROR_SUCCESS as DWORD {
                SetLastError(status);
            }
            return (status == ERROR_SUCCESS as DWORD) as BOOL;
        }
        ClosePrinter(hXcv);
        return (FALSE) as BOOL;
    }
    SetLastError(ERROR_UNKNOWN_PORT as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InitializePrintMonitorUI() -> PMONITORUI {
    static mut mymonitorui: MONITORUI = MONITORUI {
        dwMonitorUISize: core::mem::size_of::<MONITORUI>() as DWORD,
        pfnAddPortUI: Some(localui_AddPortUI),
        pfnConfigurePortUI: Some(localui_ConfigurePortUI),
        pfnDeletePortUI: Some(localui_DeletePortUI),
    };
    WINE_TRACE!("=> %p\n", core::ptr::addr_of_mut!(mymonitorui));
    return core::ptr::addr_of_mut!(mymonitorui);
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            LOCALUI_hInstance = hinstDLL;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
