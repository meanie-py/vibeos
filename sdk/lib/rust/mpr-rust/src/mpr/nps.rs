use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const WINE_DEFAULT_DEBUG_CHANNEL_MPR: &str = "mpr";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _CHANGEPWDINFOA {
    pub lpUsername: LPSTR,
    pub lpPassword: LPSTR,
    pub cbPassword: DWORD,
}
pub type CHANGEPWDINFOA = _CHANGEPWDINFOA;
pub type LPCHANGEPWDINFOA = *mut _CHANGEPWDINFOA;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _CHANGEPWDINFOW {
    pub lpUsername: LPWSTR,
    pub lpPassword: LPWSTR,
    pub cbPassword: DWORD,
}
pub type CHANGEPWDINFOW = _CHANGEPWDINFOW;
pub type LPCHANGEPWDINFOW = *mut _CHANGEPWDINFOW;

unsafe extern "system" fn NPS_ProxyPasswordDialog(
    hdlg: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM,
) -> INT_PTR {
    let mut hitem: HWND;
    let mut lpAuthDlgStruct: LPAUTHDLGSTRUCTA;

    if uMsg == WM_INITDIALOG {
        lpAuthDlgStruct = lParam as LPAUTHDLGSTRUCTA;
        SetWindowLongPtrW(hdlg, GWLP_USERDATA, lParam as LONG_PTR);

        if !(*lpAuthDlgStruct).lpExplainText.is_null() {
            hitem = GetDlgItem(hdlg, (IDC_EXPLAIN as i32));
            SetWindowTextA(hitem, (*lpAuthDlgStruct).lpExplainText);
        }

        if !(*lpAuthDlgStruct).lpResource.is_null() {
            hitem = GetDlgItem(hdlg, (IDC_REALM as i32));
            SetWindowTextA(hitem, (*lpAuthDlgStruct).lpResource);
        }

        return (TRUE) as INT_PTR;
    }

    lpAuthDlgStruct = GetWindowLongPtrW(hdlg, GWLP_USERDATA) as LPAUTHDLGSTRUCTA;

    match uMsg {
        WM_COMMAND => {
            if wParam == (IDOK as WPARAM) {
                hitem = GetDlgItem(hdlg, (IDC_USERNAME as i32));
                if !hitem.is_null() {
                    GetWindowTextA(
                        hitem,
                        (*lpAuthDlgStruct).lpUsername,
                        (*lpAuthDlgStruct).cbUsername as core::ffi::c_int,
                    );
                }

                hitem = GetDlgItem(hdlg, (IDC_PASSWORD as i32));
                if !hitem.is_null() {
                    GetWindowTextA(
                        hitem,
                        (*lpAuthDlgStruct).lpPassword,
                        (*lpAuthDlgStruct).cbPassword as core::ffi::c_int,
                    );
                }

                EndDialog(hdlg, WN_SUCCESS as INT_PTR);
                return (TRUE) as INT_PTR;
            }
            if wParam == (IDCANCEL as WPARAM) {
                EndDialog(hdlg, WN_CANCEL as INT_PTR);
                return (TRUE) as INT_PTR;
            }
        }
        _ => {}
    }

    FALSE as INT_PTR
}

#[no_mangle]
pub unsafe extern "system" fn NPSAuthenticationDialogA(lpAuthDlgStruct: LPAUTHDLGSTRUCTA) -> DWORD {
    let hwininet: HMODULE = GetModuleHandleA(b"mpr.dll\0".as_ptr() as LPCSTR);

    if lpAuthDlgStruct.is_null() {
        return WN_BAD_POINTER;
    }
    if ((*lpAuthDlgStruct).cbStructure as usize) < core::mem::size_of::<AUTHDLGSTRUCTA>() {
        return WN_BAD_POINTER;
    }

    return DialogBoxParamW(
        hwininet,
        (IDD_PROXYDLG as WORD) as usize as LPWSTR as LPCWSTR,
        (*lpAuthDlgStruct).hwndOwner,
        Some(NPS_ProxyPasswordDialog),
        lpAuthDlgStruct as LPARAM,
    ) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn NPSGetProviderHandleA(phProvider: PHPROVIDER) -> DWORD {
    FIXME!("(%p): stub\n", phProvider);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSGetProviderNameA(
    hProvider: HPROVIDER,
    lpszProviderName: *mut LPCSTR,
) -> DWORD {
    FIXME!("(%p, %p): stub\n", hProvider, lpszProviderName);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSGetSectionNameA(
    hProvider: HPROVIDER,
    lpszSectionName: *mut LPCSTR,
) -> DWORD {
    FIXME!("(%p, %p): stub\n", hProvider, lpszSectionName);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSSetExtendedErrorA(
    NetSpecificError: DWORD,
    lpExtendedErrorText: LPSTR,
) -> DWORD {
    FIXME!("(%08x, %s): stub\n", NetSpecificError, debugstr_a(lpExtendedErrorText));
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSSetCustomTextA(lpCustomErrorText: LPSTR) {
    FIXME!("(%s): stub\n", debugstr_a(lpCustomErrorText));
}

#[no_mangle]
pub unsafe extern "system" fn NPSCopyStringA(
    lpString: LPCSTR,
    lpBuffer: LPVOID,
    lpdwBufferSize: LPDWORD,
) -> DWORD {
    FIXME!("(%s, %p, %p): stub\n", debugstr_a(lpString), lpBuffer, lpdwBufferSize);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSDeviceGetNumberA(
    lpLocalName: LPSTR,
    lpdwNumber: LPDWORD,
    lpdwType: LPDWORD,
) -> DWORD {
    FIXME!("(%s, %p, %p): stub\n", debugstr_a(lpLocalName), lpdwNumber, lpdwType);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSDeviceGetStringA(
    dwNumber: DWORD,
    dwType: DWORD,
    lpLocalName: LPSTR,
    lpdwBufferSize: LPDWORD,
) -> DWORD {
    FIXME!("(%d, %d, %p, %p): stub\n", dwNumber, dwType, lpLocalName, lpdwBufferSize);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSNotifyRegisterA(
    NotifyType: NOTIFYTYPE,
    pfNotifyCallBack: NOTIFYCALLBACK,
) -> DWORD {
    FIXME!("(%d, %p): stub\n", NotifyType, pfNotifyCallBack);
    WN_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NPSNotifyGetContextA(pfNotifyCallBack: NOTIFYCALLBACK) -> LPVOID {
    FIXME!("(%p): stub\n", pfNotifyCallBack);
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn PwdGetPasswordStatusA(
    lpProvider: LPCSTR,
    dwIndex: DWORD,
    status: LPDWORD,
) -> DWORD {
    FIXME!("%s %d %p\n", debugstr_a(lpProvider), dwIndex, status);
    *status = 0;
    return WN_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PwdGetPasswordStatusW(lpProvider: LPCWSTR, dwIndex: DWORD, status: LPDWORD) -> DWORD {
    WINE_FIXME!("%s %d %p\n", debugstr_w(lpProvider as *const WCHAR), dwIndex, status);
    *status = 0;
    return WN_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PwdSetPasswordStatusA(
    lpProvider: LPCSTR,
    dwIndex: DWORD,
    status: DWORD,
) -> DWORD {
    FIXME!("%s %d %d\n", debugstr_a(lpProvider), dwIndex, status);
    WN_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn PwdSetPasswordStatusW(
    lpProvider: LPCWSTR,
    dwIndex: DWORD,
    status: DWORD,
) -> DWORD {
    FIXME!("%s %d %d\n", debugstr_w(lpProvider), dwIndex, status);
    WN_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn PwdChangePasswordA(
    lpProvider: LPCSTR,
    hWnd: HWND,
    flags: DWORD,
    info: LPCHANGEPWDINFOA,
) -> DWORD {
    FIXME!("%s %p %x %p\n", debugstr_a(lpProvider), hWnd, flags, info);
    WN_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn PwdChangePasswordW(
    lpProvider: LPCWSTR,
    hWnd: HWND,
    flags: DWORD,
    info: LPCHANGEPWDINFOW,
) -> DWORD {
    FIXME!("%s %p %x %p\n", debugstr_w(lpProvider), hWnd, flags, info);
    WN_SUCCESS
}
