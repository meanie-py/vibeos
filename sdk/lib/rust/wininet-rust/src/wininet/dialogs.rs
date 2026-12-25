// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_3560471FDE75: [u16; 7] = [0x0072u16, 0x0065, 0x0061, 0x006C, 0x006D, 0x003D, 0x0000];
pub static RUSTCONV_WSTR_4D70F4A881C7: [u16; 2] = [0x003Au16, 0x0000];
pub static RUSTCONV_WSTR_BCE941D196C2: [u16; 2] = [0x002Fu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const MAX_STRING_LEN: i32 = 1024;

#[repr(C)]
pub struct WININET_ErrorDlgParams {
    pub req: *mut http_request_t,
    pub hWnd: HWND,
    pub dwError: DWORD,
    pub dwFlags: DWORD,
    pub lppvData: *mut LPVOID,
}

unsafe extern "C" fn WININET_GetAuthRealm(
    hRequest: HINTERNET,
    szBuf: LPWSTR,
    mut sz: DWORD,
    proxy: BOOL,
) -> BOOL {
    let mut p: LPWSTR;
    let mut q: LPWSTR;
    let mut index: DWORD;
    let mut query: DWORD;

    if proxy != 0 {
        query = HTTP_QUERY_PROXY_AUTHENTICATE;
    } else {
        query = HTTP_QUERY_WWW_AUTHENTICATE;
    }

    /* extract the Realm from the response and show it */
    index = 0;
    if HttpQueryInfoW(
        hRequest,
        query,
        szBuf as LPVOID,
        core::ptr::addr_of_mut!(sz),
        core::ptr::addr_of_mut!(index),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    /*
     * FIXME: maybe we should check that we're
     * dealing with 'Basic' Authentication
     */
    p = wcschr(szBuf as *const WCHAR, ' ' as WCHAR) as LPWSTR;
    if p.is_null()
        || wcsncmp(
            p.offset(1 as isize) as *const WCHAR,
            RUSTCONV_WSTR_3560471FDE75.as_ptr(),
            lstrlenW(RUSTCONV_WSTR_3560471FDE75.as_ptr()) as usize,
        ) != 0
    {
        ERR!(
            "response wrong? (%s)\n",
            debugstr_w(szBuf as *const WCHAR)
        );
        return (FALSE) as BOOL;
    }

    /* remove quotes */
    p = p.offset(7 as isize);
    if *p == '"' as WCHAR {
        p = p.offset(1);
        q = wcsrchr(p as *const WCHAR, '"' as WCHAR) as LPWSTR;
        if !q.is_null() {
            *q = 0;
        }
    }
    lstrcpyW(szBuf, p as LPCWSTR);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WININET_GetSetPassword(
    hdlg: HWND,
    szServer: LPCWSTR,
    szRealm: LPCWSTR,
    bSet: BOOL,
) -> BOOL {
    let mut szResource: [WCHAR; 0x80] = [0; 0x80];
    let mut szUserPass: [WCHAR; 0x40] = [0; 0x40];
    let mut p: LPWSTR = core::ptr::null_mut();
    let mut hUserItem: HWND = core::ptr::null_mut();
    let mut hPassItem: HWND = core::ptr::null_mut();
    let mut r: DWORD = 0;
    let mut dwMagic: DWORD = 19 as DWORD;
    let mut r_len: UINT = 0;
    let mut u_len: UINT = 0;
    let mut sz: WORD = 0;

    hUserItem = GetDlgItem(hdlg, (IDC_USERNAME as i32));
    hPassItem = GetDlgItem(hdlg, (IDC_PASSWORD as i32));

    /* now try fetch the username and password */
    lstrcpyW(core::ptr::addr_of_mut!(szResource) as LPWSTR, szServer);
    lstrcatW(core::ptr::addr_of_mut!(szResource) as LPWSTR, RUSTCONV_WSTR_BCE941D196C2.as_ptr());
    lstrcatW(core::ptr::addr_of_mut!(szResource) as LPWSTR, szRealm);

    /*
     * WNetCachePassword is only concerned with the length
     * of the data stored (which we tell it) and it does
     * not use strlen() internally so we can add WCHAR data
     * instead of ASCII data and get it back the same way.
     */
    if bSet != 0 {
        szUserPass[0 as usize] = 0 as WCHAR;
        GetWindowTextW(
            hUserItem,
            core::ptr::addr_of_mut!(szUserPass) as LPWSTR,
            (ARRAY_SIZE!(szUserPass) - (1 as usize) as u32) as i32,
        );
        lstrcatW(core::ptr::addr_of_mut!(szUserPass) as LPWSTR, RUSTCONV_WSTR_4D70F4A881C7.as_ptr());
        u_len = lstrlenW(core::ptr::addr_of_mut!(szUserPass) as LPCWSTR) as UINT;
        GetWindowTextW(
            hPassItem,
            (core::ptr::addr_of_mut!(szUserPass) as *mut WCHAR).add(u_len as usize),
            (ARRAY_SIZE!(szUserPass) - (u_len as usize) as u32) as i32,
        );

        r_len = ((lstrlenW(core::ptr::addr_of!(szResource) as LPCWSTR)
            + 1 as i32) as UINT)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as UINT);
        u_len = ((lstrlenW(core::ptr::addr_of!(szUserPass) as LPCWSTR)
            + 1 as i32) as UINT)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as UINT);
        r = WNetCachePassword(
            core::ptr::addr_of_mut!(szResource) as LPSTR,
            r_len as WORD,
            core::ptr::addr_of_mut!(szUserPass) as LPSTR,
            u_len as WORD,
            dwMagic as BYTE,
            0 as WORD,
        );

        return (r == WN_SUCCESS as DWORD) as BOOL;
    }

    sz = core::mem::size_of::<[WCHAR; 0x40]>() as WORD;
    r_len = ((lstrlenW(core::ptr::addr_of!(szResource) as LPCWSTR)
        + 1 as i32) as UINT)
        .wrapping_mul(core::mem::size_of::<WCHAR>() as UINT);
    r = WNetGetCachedPassword(
        core::ptr::addr_of_mut!(szResource) as LPSTR,
        r_len as WORD,
        core::ptr::addr_of_mut!(szUserPass) as LPSTR,
        core::ptr::addr_of_mut!(sz) as LPWORD,
        dwMagic as BYTE,
    );
    if r != WN_SUCCESS as DWORD {
        return FALSE as BOOL;
    }

    p = wcschr(core::ptr::addr_of_mut!(szUserPass) as LPWSTR, ':' as WCHAR) as LPWSTR;
    if !p.is_null() {
        let mut params: *mut WININET_ErrorDlgParams = core::ptr::null_mut();
        let mut hwnd: HWND = core::ptr::null_mut();

        params = GetWindowLongPtrW(hdlg, GWLP_USERDATA) as *mut WININET_ErrorDlgParams;

        *p = 0 as WCHAR;
        SetWindowTextW(hUserItem, core::ptr::addr_of_mut!(szUserPass) as LPCWSTR);

        if (*(*params).req).clear_auth == 0 {
            SetWindowTextW(hPassItem, p.add(1 as usize) as LPCWSTR);

            hwnd = GetDlgItem(hdlg, (IDC_SAVEPASSWORD as i32));
            if !hwnd.is_null() {
                SendMessageW(
                    hwnd,
                    BM_SETCHECK as UINT,
                    BST_CHECKED as WPARAM,
                    0 as LPARAM,
                );
            }
        } else {
            WININET_GetSetPassword(hdlg, szServer, szRealm, TRUE as BOOL);
        }
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn WININET_SetAuthorization(mut request: *mut http_request_t, mut username: LPWSTR, mut password: LPWSTR, mut proxy: BOOL) -> BOOL {
    let mut session: *mut http_session_t = (*request).session;
    let mut p: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut q: LPWSTR = core::ptr::null_mut::<WCHAR>();
    p = wcsdup(username as *const wchar_t) as LPWSTR;
    if p.is_null() {
        return (FALSE) as BOOL;
    }
    q = wcsdup(password as *const wchar_t) as LPWSTR;
    if q.is_null() {
        free(p as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }
    if proxy != 0 {
        let mut hIC: *mut appinfo_t = (*session).appInfo;
        free((*hIC).proxyUsername as *mut ::core::ffi::c_void);
        (*hIC).proxyUsername = p;
        free((*hIC).proxyPassword as *mut ::core::ffi::c_void);
        (*hIC).proxyPassword = q;
    } else {
        free((*session).userName as *mut ::core::ffi::c_void);
        (*session).userName = p;
        free((*session).password as *mut ::core::ffi::c_void);
        (*session).password = q;
    }
    return (TRUE) as BOOL;
}

unsafe extern "system" fn WININET_ProxyPasswordDialog(
    hdlg: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM
) -> INT_PTR {
    let mut hitem: HWND;
    let mut params: *mut WININET_ErrorDlgParams;
    let mut szRealm: [WCHAR; 0x80] = [0; 0x80];

    if uMsg == WM_INITDIALOG {
        /* save the parameter list */
        params = lParam as *mut WININET_ErrorDlgParams;
        SetWindowLongPtrW(hdlg, GWLP_USERDATA, lParam);

        /* extract the Realm from the proxy response and show it */
        if WININET_GetAuthRealm(
            (*(*params).req).hdr.hInternet,
            core::ptr::addr_of_mut!(szRealm) as LPWSTR,
            ARRAY_SIZE!(szRealm) as DWORD,
            (TRUE) as BOOL,
        ) != 0
        {
            hitem = GetDlgItem(hdlg, (IDC_REALM as i32));
            SetWindowTextW(hitem, core::ptr::addr_of_mut!(szRealm) as *mut WCHAR as LPCWSTR);
        }

        hitem = GetDlgItem(hdlg, (IDC_PROXY as i32));
        SetWindowTextW(hitem, (*(*(*(*params).req).session).appInfo).proxy as LPCWSTR);

        WININET_GetSetPassword(
            hdlg,
            (*(*(*(*params).req).session).appInfo).proxy as LPCWSTR,
            core::ptr::addr_of_mut!(szRealm) as *mut WCHAR as LPCWSTR,
            (FALSE) as BOOL,
        );

        return TRUE as INT_PTR;
    }

    params = GetWindowLongPtrW(hdlg, GWLP_USERDATA) as *mut WININET_ErrorDlgParams;

    match uMsg {
        WM_COMMAND => {
            if wParam == IDOK as WPARAM {
                let mut username: [WCHAR; 0x20] = [0; 0x20];
                let mut password: [WCHAR; 0x20] = [0; 0x20];

                username[0 as usize] = 0 as WCHAR;
                hitem = GetDlgItem(hdlg, (IDC_USERNAME as i32));
                if !hitem.is_null() {
                    GetWindowTextW(
                        hitem,
                        core::ptr::addr_of_mut!(username) as LPWSTR,
                        ARRAY_SIZE!(username) as core::ffi::c_int,
                    );
                }

                password[0 as usize] = 0 as WCHAR;
                hitem = GetDlgItem(hdlg, (IDC_PASSWORD as i32));
                if !hitem.is_null() {
                    GetWindowTextW(
                        hitem,
                        core::ptr::addr_of_mut!(password) as LPWSTR,
                        ARRAY_SIZE!(password) as core::ffi::c_int,
                    );
                }

                hitem = GetDlgItem(hdlg, (IDC_SAVEPASSWORD as i32));
                if !hitem.is_null()
                    && SendMessageW(hitem, BM_GETSTATE, 0 as WPARAM, 0 as LPARAM) != 0
                    && WININET_GetAuthRealm(
                        (*(*params).req).hdr.hInternet,
                        core::ptr::addr_of_mut!(szRealm) as LPWSTR,
                        ARRAY_SIZE!(szRealm) as DWORD,
                        (TRUE) as BOOL,
                    ) != 0
                {
                    WININET_GetSetPassword(
                        hdlg,
                        (*(*(*(*params).req).session).appInfo).proxy as LPCWSTR,
                        core::ptr::addr_of_mut!(szRealm) as *mut WCHAR as LPCWSTR,
                        (TRUE) as BOOL,
                    );
                }
                WININET_SetAuthorization(
                    (*params).req,
                    core::ptr::addr_of_mut!(username) as LPWSTR,
                    core::ptr::addr_of_mut!(password) as LPWSTR,
                    (TRUE) as BOOL,
                );

                (*(*params).req).clear_auth = TRUE as BOOL;

                EndDialog(hdlg, ERROR_INTERNET_FORCE_RETRY as INT_PTR);
                return TRUE as INT_PTR;
            }
            if wParam == IDCANCEL as WPARAM {
                EndDialog(hdlg, 0 as INT_PTR);
                return TRUE as INT_PTR;
            }
        }
        _ => {}
    }
    return FALSE as INT_PTR;
}
unsafe extern "system" fn WININET_PasswordDialog(
    hdlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut hitem: HWND;
    let mut params: *mut WININET_ErrorDlgParams;
    let mut szRealm: [WCHAR; 0x80] = [0; 0x80];

    if uMsg == WM_INITDIALOG {
        /* save the parameter list */
        params = lParam as *mut WININET_ErrorDlgParams;
        SetWindowLongPtrW(hdlg, GWLP_USERDATA, lParam);

        /* extract the Realm from the response and show it */
        if WININET_GetAuthRealm(
            (*(*params).req).hdr.hInternet,
            core::ptr::addr_of_mut!(szRealm) as LPWSTR,
            ARRAY_SIZE!(szRealm) as DWORD,
            (FALSE) as BOOL,
        ) != 0
        {
            hitem = GetDlgItem(hdlg, (IDC_REALM as i32));
            SetWindowTextW(hitem, core::ptr::addr_of_mut!(szRealm) as LPCWSTR);
        }

        hitem = GetDlgItem(hdlg, (IDC_SERVER as i32));
        SetWindowTextW(hitem, (*(*(*params).req).session).hostName as LPCWSTR);

        WININET_GetSetPassword(
            hdlg,
            (*(*(*params).req).session).hostName as LPCWSTR,
            core::ptr::addr_of_mut!(szRealm) as LPCWSTR,
            (FALSE) as BOOL,
        );

        return (TRUE) as INT_PTR;
    }

    params = GetWindowLongPtrW(hdlg, GWLP_USERDATA) as *mut WININET_ErrorDlgParams;

    match uMsg {
        WM_COMMAND => {
            if wParam == (IDOK as WPARAM) {
                let mut username: [WCHAR; 0x20] = [0; 0x20];
                let mut password: [WCHAR; 0x20] = [0; 0x20];

                username[0] = 0;
                hitem = GetDlgItem(hdlg, (IDC_USERNAME as i32));
                if !hitem.is_null() {
                    GetWindowTextW(
                        hitem,
                        core::ptr::addr_of_mut!(username) as LPWSTR,
                        ARRAY_SIZE!(username) as core::ffi::c_int,
                    );
                }

                password[0] = 0;
                hitem = GetDlgItem(hdlg, (IDC_PASSWORD as i32));
                if !hitem.is_null() {
                    GetWindowTextW(
                        hitem,
                        core::ptr::addr_of_mut!(password) as LPWSTR,
                        ARRAY_SIZE!(password) as core::ffi::c_int,
                    );
                }

                hitem = GetDlgItem(hdlg, (IDC_SAVEPASSWORD as i32));
                if !hitem.is_null()
                    && SendMessageW(
                        hitem,
                        BM_GETSTATE,
                        0,
                        0,
                    ) != 0
                    && WININET_GetAuthRealm(
                        (*(*params).req).hdr.hInternet,
                        core::ptr::addr_of_mut!(szRealm) as LPWSTR,
                        ARRAY_SIZE!(szRealm) as DWORD,
                        (FALSE) as BOOL,
                    ) != 0
                {
                    WININET_GetSetPassword(
                        hdlg,
                        (*(*(*params).req).session).hostName as LPCWSTR,
                        core::ptr::addr_of_mut!(szRealm) as LPCWSTR,
                        (TRUE) as BOOL,
                    );
                }
                WININET_SetAuthorization(
                    (*params).req,
                    core::ptr::addr_of_mut!(username) as LPWSTR,
                    core::ptr::addr_of_mut!(password) as LPWSTR,
                    (FALSE) as BOOL,
                );
                (*(*params).req).clear_auth = (TRUE as i32);

                EndDialog(hdlg, (ERROR_INTERNET_FORCE_RETRY) as INT_PTR);
                return (TRUE) as INT_PTR;
            }
            if wParam == (IDCANCEL as WPARAM) {
                EndDialog(hdlg, 0);
                return (TRUE) as INT_PTR;
            }
        }
        _ => {}
    }

    return (FALSE) as INT_PTR;
}
unsafe extern "system" fn WININET_InvalidCertificateDialog(
    mut hdlg: HWND,
    mut uMsg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> INT_PTR {
    let mut params: *mut WININET_ErrorDlgParams = core::ptr::null_mut::<WININET_ErrorDlgParams>();
    let mut hitem: HWND = core::ptr::null_mut::<HWND__>();
    let mut buf: [WCHAR; 1024 as usize] = [0; 1024 as usize];

    if uMsg == WM_INITDIALOG as UINT {
        TRACE!("WM_INITDIALOG (%08Ix)\n", lParam);

        /* save the parameter list */
        params = lParam as *mut WININET_ErrorDlgParams;
        SetWindowLongPtrW(hdlg, GWLP_USERDATA as _, lParam as LONG_PTR);

        match (*params).dwError {
            ERROR_INTERNET_INVALID_CA => {
                LoadStringW(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_CA_INVALID as UINT,
                    core::ptr::addr_of_mut!(buf) as LPWSTR,
                    1024 as _,
                );
            }
            ERROR_INTERNET_SEC_CERT_DATE_INVALID => {
                LoadStringW(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_DATE_INVALID as UINT,
                    core::ptr::addr_of_mut!(buf) as LPWSTR,
                    1024 as _,
                );
            }
            ERROR_INTERNET_SEC_CERT_CN_INVALID => {
                LoadStringW(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_CN_INVALID as UINT,
                    core::ptr::addr_of_mut!(buf) as LPWSTR,
                    1024 as _,
                );
            }
            ERROR_INTERNET_SEC_CERT_ERRORS => {
                /* FIXME: We should fetch information about the
                 * certificate here and show all the relevant errors.
                 */
                LoadStringW(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_ERRORS as UINT,
                    core::ptr::addr_of_mut!(buf) as LPWSTR,
                    1024 as _,
                );
            }
            _ => {
                FIXME!("No message for error %ld\n", (*params).dwError);
                buf[0 as usize] = 0;
            }
        }

        hitem = GetDlgItem(hdlg, IDC_CERT_ERROR as _);
        SetWindowTextW(hitem, core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR);

        return TRUE as INT_PTR;
    }

    params = GetWindowLongPtrW(hdlg, GWLP_USERDATA as _) as *mut WININET_ErrorDlgParams;

    match uMsg {
        WM_COMMAND => {
            if wParam == IDOK as WPARAM {
                if ((*params).dwFlags & (FLAGS_ERROR_UI_FLAGS_CHANGE_OPTIONS as DWORD)) != 0 {
                    let mut req: *mut http_request_t = (*params).req;
                    let mut flags: DWORD = 0;
                    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;

                    InternetQueryOptionW(
                        (*req).hdr.hInternet,
                        INTERNET_OPTION_SECURITY_FLAGS as DWORD,
                        core::ptr::addr_of_mut!(flags) as LPVOID,
                        core::ptr::addr_of_mut!(size),
                    );
                    match (*params).dwError {
                        ERROR_INTERNET_INVALID_CA => {
                            flags |= SECURITY_FLAG_IGNORE_UNKNOWN_CA as DWORD;
                        }
                        ERROR_INTERNET_SEC_CERT_DATE_INVALID => {
                            flags |= SECURITY_FLAG_IGNORE_CERT_DATE_INVALID as DWORD;
                        }
                        ERROR_INTERNET_SEC_CERT_CN_INVALID => {
                            flags |= SECURITY_FLAG_IGNORE_CERT_CN_INVALID as DWORD;
                        }
                        ERROR_INTERNET_SEC_CERT_REV_FAILED => {
                            flags |= SECURITY_FLAG_IGNORE_REVOCATION as DWORD;
                        }
                        ERROR_INTERNET_SEC_CERT_ERRORS => {
                            if (flags & (_SECURITY_FLAG_CERT_REV_FAILED as DWORD)) != 0 {
                                flags |= SECURITY_FLAG_IGNORE_REVOCATION as DWORD;
                            }
                            if (flags & (_SECURITY_FLAG_CERT_INVALID_CA as DWORD)) != 0 {
                                flags |= SECURITY_FLAG_IGNORE_UNKNOWN_CA as DWORD;
                            }
                            if (flags & (_SECURITY_FLAG_CERT_INVALID_CN as DWORD)) != 0 {
                                flags |= SECURITY_FLAG_IGNORE_CERT_CN_INVALID as DWORD;
                            }
                            if (flags & (_SECURITY_FLAG_CERT_INVALID_DATE as DWORD)) != 0 {
                                flags |= SECURITY_FLAG_IGNORE_CERT_DATE_INVALID as DWORD;
                            }
                        }
                        _ => {}
                    }
                    /* FIXME: Use helper function */
                    flags |= SECURITY_FLAG_SECURE as DWORD;
                    (*req).security_flags |= flags;
                    if is_valid_netconn((*req).netconn) != 0 {
                        (*(*req).netconn).security_flags |= flags;
                    }
                }

                EndDialog(hdlg, ERROR_SUCCESS as INT_PTR);
                return TRUE as INT_PTR;
            }
            if wParam == IDCANCEL as WPARAM {
                TRACE!("Pressed cancel.\n");

                EndDialog(hdlg, ERROR_CANCELLED as INT_PTR);
                return TRUE as INT_PTR;
            }
        }
        _ => {}
    }

    return FALSE as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn InternetErrorDlg(
    hWnd: HWND,
    hRequest: HINTERNET,
    dwError: DWORD,
    dwFlags: DWORD,
    lppvData: *mut LPVOID,
) -> DWORD {
    let mut params: WININET_ErrorDlgParams = WININET_ErrorDlgParams {
        req: core::ptr::null_mut(),
        hWnd: core::ptr::null_mut(),
        dwError: 0,
        dwFlags: 0,
        lppvData: core::ptr::null_mut(),
    };
    let mut req: *mut http_request_t = core::ptr::null_mut();
    let mut res: DWORD = ERROR_SUCCESS;

    if hWnd.is_null() && (dwFlags & FLAGS_ERROR_UI_FLAGS_NO_UI) == 0 {
        return ERROR_INVALID_HANDLE;
    }

    if !hRequest.is_null() {
        req = get_handle_object(hRequest) as *mut http_request_t;
        if req.is_null() {
            return ERROR_INVALID_HANDLE;
        }
        if (*req).hdr.htype != WH_HHTTPREQ {
            return ERROR_SUCCESS; /* Yes, that was tested */
        }
    }

    params.req = req;
    params.hWnd = hWnd;
    params.dwError = dwError;
    params.dwFlags = dwFlags;
    params.lppvData = lppvData;

    // Lower the C switch(dwError) to a case index so that fall-through
    // between groups can be expressed with sequential guarded blocks.
    let sel: u8 = if dwError == ERROR_SUCCESS || dwError == ERROR_INTERNET_INCORRECT_PASSWORD {
        0
    } else if dwError == ERROR_INTERNET_CLIENT_AUTH_CERT_NEEDED {
        1
    } else if dwError == ERROR_INTERNET_SEC_CERT_ERRORS
        || dwError == ERROR_INTERNET_SEC_CERT_CN_INVALID
        || dwError == ERROR_INTERNET_SEC_CERT_DATE_INVALID
        || dwError == ERROR_INTERNET_INVALID_CA
        || dwError == ERROR_INTERNET_SEC_CERT_REV_FAILED
        || dwError == ERROR_INTERNET_SEC_CERT_WEAK_SIGNATURE
    {
        2
    } else if dwError == ERROR_HTTP_COOKIE_NEEDS_CONFIRMATION {
        3
    } else if dwError == ERROR_INTERNET_INSERT_CDROM {
        4
    } else if dwError == ERROR_HTTP_REDIRECT_NEEDS_CONFIRMATION
        || dwError == ERROR_INTERNET_BAD_AUTO_PROXY_SCRIPT
        || dwError == ERROR_INTERNET_UNABLE_TO_DOWNLOAD_SCRIPT
        || dwError == ERROR_INTERNET_MIXED_SECURITY
        || dwError == ERROR_INTERNET_HTTPS_HTTP_SUBMIT_REDIR
    {
        5
    } else if dwError == ERROR_INTERNET_HTTPS_TO_HTTP_ON_REDIR || dwError == ERROR_INTERNET_CHG_POST_IS_NON_SECURE {
        6
    } else if dwError == ERROR_INTERNET_HTTP_TO_HTTPS_ON_REDIR || dwError == ERROR_INTERNET_POST_IS_NON_SECURE {
        7
    } else {
        8
    };

    'sw: {
        // case COMMENT_TOKEN_ECHO____ / COMMENT_TOKEN_ECHO____
        if sel == 0 {
            if dwError == 0 && (dwFlags & FLAGS_ERROR_UI_FILTER_FOR_ERRORS) == 0 {
                break 'sw;
            }
            if req.is_null() {
                return ERROR_INVALID_PARAMETER;
            }

            let sc: DWORD = (*req).status_code;
            if sc == HTTP_STATUS_PROXY_AUTH_REQ {
                res = DialogBoxParamW(
                    WININET_hModule as HINSTANCE,
                    MAKEINTRESOURCEW!(IDD_PROXYDLG),
                    hWnd,
                    Some(WININET_ProxyPasswordDialog),
                    &raw mut params as LPARAM,
                ) as DWORD;
            } else if sc == HTTP_STATUS_DENIED {
                res = DialogBoxParamW(
                    WININET_hModule as HINSTANCE,
                    MAKEINTRESOURCEW!(IDD_AUTHDLG),
                    hWnd,
                    Some(WININET_PasswordDialog),
                    &raw mut params as LPARAM,
                ) as DWORD;
            } else if sc == HTTP_STATUS_OK {
                (*req).clear_auth = (FALSE as i32);
            } else {
                WARN!("unhandled status %lu\n", (*req).status_code);
            }
            break 'sw;
        }

        // case COMMENT_TOKEN_ECHO____: (checks req, then falls through)
        // case COMMENT_TOKEN_ECHO____ .. COMMENT_TOKEN_ECHO____:
        if sel == 1 || sel == 2 {
            if sel == 1 && req.is_null() {
                return ERROR_INVALID_PARAMETER;
            }

            if (dwFlags & FLAGS_ERROR_UI_FLAGS_NO_UI) != 0 {
                res = ERROR_CANCELLED;
                break 'sw;
            }

            if (dwFlags & !FLAGS_ERROR_UI_FLAGS_CHANGE_OPTIONS) != 0 {
                FIXME!("%08lx contains unsupported flags.\n", dwFlags);
            }

            res = DialogBoxParamW(
                WININET_hModule as HINSTANCE,
                MAKEINTRESOURCEW!(IDD_INVCERTDLG),
                hWnd,
                Some(WININET_InvalidCertificateDialog),
                &raw mut params as LPARAM,
            ) as DWORD;
            break 'sw;
        }

        // case COMMENT_TOKEN_ECHO____:
        if sel == 3 {
            if (dwFlags & FLAGS_ERROR_UI_FLAGS_NO_UI) != 0 {
                res = ERROR_HTTP_COOKIE_DECLINED;
                break 'sw;
            }
            res = ERROR_CANCELLED;
            break 'sw;
        }

        // case COMMENT_TOKEN_ECHO____: (checks req, then falls through)
        // case COMMENT_TOKEN_ECHO____ .. COMMENT_TOKEN_ECHO____:
        if sel == 4 || sel == 5 {
            if sel == 4 && req.is_null() {
                return ERROR_INVALID_PARAMETER;
            }

            if (dwFlags & FLAGS_ERROR_UI_FLAGS_NO_UI) == 0 {
                FIXME!("Need to display dialog for error %ld\n", dwError);
            }
            res = ERROR_CANCELLED;
            break 'sw;
        }

        // case COMMENT_TOKEN_ECHO____: case COMMENT_TOKEN_ECHO____:
        if sel == 6 {
            if (dwFlags & FLAGS_ERROR_UI_FLAGS_NO_UI) != 0 {
                res = ERROR_SUCCESS;
                break 'sw;
            }
            res = ERROR_CANCELLED;
            break 'sw;
        }

        // case COMMENT_TOKEN_ECHO____: case COMMENT_TOKEN_ECHO____:
        if sel == 7 {
            if (dwFlags & FLAGS_ERROR_UI_FLAGS_NO_UI) == 0 {
                FIXME!("Need to display dialog for error %ld\n", dwError);
            }
            res = ERROR_SUCCESS;
            break 'sw;
        }

        // default:
        if sel == 8 {
            if (dwFlags & FLAGS_ERROR_UI_FILTER_FOR_ERRORS) == 0 {
                res = ERROR_CANCELLED;
            }
            break 'sw;
        }
    }

    if !req.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*req).hdr));
    }
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn InternetShowSecurityInfoByURLA(
    url: LPCSTR,
    window: HWND,
) -> BOOL {
    // FIXME("stub: %s %p\n", url, window);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetShowSecurityInfoByURLW(
    url: LPCWSTR,
    window: HWND,
) -> BOOL {
    // FIXME("stub: %s %p\n", debugstr_w(url), window);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn ParseX509EncodedCertificateForListBoxEntry(
    cert: LPBYTE,
    len: DWORD,
    szlistbox: LPSTR,
    listbox: LPDWORD,
) -> DWORD {
    // FIXME("stub: %p %ld %s %p\n", cert, len, debugstr_a(szlistbox), listbox);
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn ShowX509EncodedCertificate(parent: HWND, cert: LPBYTE, len: DWORD) -> DWORD {
    let certContext: PCCERT_CONTEXT = CertCreateCertificateContext(X509_ASN_ENCODING, cert as *const BYTE, len);
    let mut ret: DWORD;

    if !certContext.is_null() {
        let mut view: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();

        memset(core::ptr::addr_of_mut!(view) as *mut core::ffi::c_void, 0, core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>());
        view.hwndParent = parent;
        view.pCertContext = certContext;
        if CryptUIDlgViewCertificateW(core::ptr::addr_of_mut!(view), core::ptr::null_mut()) != 0 {
            ret = ERROR_SUCCESS;
        } else {
            ret = GetLastError();
        }
        CertFreeCertificateContext(certContext);
    } else {
        ret = GetLastError();
    }
    return ret;
}
