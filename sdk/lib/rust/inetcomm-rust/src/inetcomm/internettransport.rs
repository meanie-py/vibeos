use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut wszClassName: [WCHAR; 17] = unsafe {
    ::core::mem::transmute::<[u8; 34], [WCHAR; 17]>(
        *b"T\0h\0o\0r\0C\0o\0n\0n\0W\0n\0d\0C\0l\0a\0s\0s\0\0\0",
    )
};

pub const IX_READ: u32 = WM_USER + 0;

pub const IX_READLINE: u32 = WM_USER + 1;

pub const IX_WRITE: u32 = WM_USER + 2;
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_Init(This: *mut InternetTransport) -> HRESULT {
    (*This).pCallback = core::ptr::null_mut();
    (*This).Status = IXP_DISCONNECTED;
    (*This).Socket = !(0 as SOCKET); // C: `= -1` into the unsigned SOCKET, i.e. INVALID_SOCKET
    (*This).fCommandLogging = (FALSE as u8);
    (*This).fnCompletion = None;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_GetServerInfo(This: *mut InternetTransport, pInetServer: LPINETSERVER) -> HRESULT {
    if (*This).Status == IXP_DISCONNECTED {
        return IXP_E_NOT_CONNECTED;
    }

    *pInetServer = (*This).ServerInfo;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn InternetTransport_InetServerFromAccount(This: *mut InternetTransport, pAccount: *mut IImnAccount, pInetServer: LPINETSERVER) -> HRESULT {
    // FIXME("(%p, %p): stub\n", pAccount, pInetServer);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_Connect(This: *mut InternetTransport, pInetServer: LPINETSERVER, fAuthenticate: boolean, fCommandLogging: boolean) -> HRESULT {
    let mut ai: *mut addrinfo = core::ptr::null_mut();
    let mut ai_cur: *mut addrinfo = core::ptr::null_mut();
    let mut hints: addrinfo = addrinfo {
        ai_flags: 0,
        ai_family: 0,
        ai_socktype: 0,
        ai_protocol: 0,
        ai_addrlen: 0,
        ai_canonname: core::ptr::null_mut(),
        ai_addr: core::ptr::null_mut(),
        ai_next: core::ptr::null_mut(),
    };
    let mut ret: i32;
    let mut szPort: [i8; 10] = [0; 10];

    if (*This).Status as u32 != IXP_DISCONNECTED as u32 {
        return IXP_E_ALREADY_CONNECTED;
    }

    (*This).ServerInfo = *pInetServer;
    (*This).fCommandLogging = fCommandLogging;

    (*This).hwnd = CreateWindowW!(
        core::ptr::addr_of!(wszClassName) as LPCWSTR,
        core::ptr::addr_of!(wszClassName) as LPCWSTR,
        0,
        0,
        0,
        0,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0 as *mut core::ffi::c_void,
    );
    if (*This).hwnd.is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    SetWindowLongPtrW((*This).hwnd, GWLP_USERDATA, This as LONG_PTR);

    hints.ai_flags = 0;
    hints.ai_family = (PF_UNSPEC as i32);
    hints.ai_socktype = (SOCK_STREAM as i32);
    hints.ai_protocol = (IPPROTO_TCP) as i32;
    hints.ai_addrlen = 0 as size_t;
    hints.ai_addr = core::ptr::null_mut();
    hints.ai_canonname = core::ptr::null_mut();
    hints.ai_next = core::ptr::null_mut();

    snprintf(
        szPort.as_mut_ptr(),
        core::mem::size_of::<[i8; 10]>() as size_t,
        b"%d\0".as_ptr() as *const i8,
        (*pInetServer).dwPort as u16 as i32,
    );

    InternetTransport_ChangeStatus(This, IXP_FINDINGHOST);

    ret = getaddrinfo(
        (*pInetServer).szServerName.as_ptr(),
        szPort.as_ptr(),
        &mut hints,
        &mut ai,
    );
    if ret != 0 {
        ERR!("getaddrinfo failed: %d\n", ret);
        return IXP_E_CANT_FIND_HOST;
    }

    ai_cur = ai;
    while !ai_cur.is_null() {
        let mut so: i32;

        if ((TRACE_ON!(__wine_dbch_inetcomm)) != 0) {
            let mut host: [i8; 256] = [0; 256];
            let mut service: [i8; 256] = [0; 256];
            getnameinfo(
                (*ai_cur).ai_addr,
                ((*ai_cur).ai_addrlen) as i32,
                host.as_mut_ptr(),
                core::mem::size_of::<[i8; 256]>() as u32,
                service.as_mut_ptr(),
                core::mem::size_of::<[i8; 256]>() as u32,
                (NI_NUMERICHOST | NI_NUMERICSERV) as INT,
            );
        }

        InternetTransport_ChangeStatus(This, IXP_CONNECTING);

        so = (socket(
            (*ai_cur).ai_family,
            (*ai_cur).ai_socktype,
            (*ai_cur).ai_protocol,
        )) as i32;
        if so == -1 {
            WARN!("socket() failed\n");
            ai_cur = (*ai_cur).ai_next;
            continue;
        }
        (*This).Socket = so as SOCKET;

        if 0 > connect(
            (*This).Socket,
            (*ai_cur).ai_addr,
            ((*ai_cur).ai_addrlen) as i32,
        ) {
            WARN!("connect() failed\n");
            closesocket((*This).Socket);
            ai_cur = (*ai_cur).ai_next;
            continue;
        }
        InternetTransport_ChangeStatus(This, IXP_CONNECTED);

        freeaddrinfo(ai);
        return S_OK;
    }

    freeaddrinfo(ai);

    return IXP_E_CANT_FIND_HOST;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_HandsOffCallback(This: *mut InternetTransport) -> HRESULT {
    if (*This).pCallback.is_null() {
        return S_FALSE;
    }

    ITransportCallback_Release((*This).pCallback);
    (*This).pCallback = core::ptr::null_mut();

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_DropConnection(This: *mut InternetTransport) -> HRESULT {
    if (*This).Status == IXP_DISCONNECTED {
        return IXP_E_NOT_CONNECTED;
    }

    shutdown((*This).Socket, (SD_BOTH as i32));

    closesocket((*This).Socket);

    DestroyWindow((*This).hwnd);
    (*This).hwnd = core::ptr::null_mut();

    InternetTransport_ChangeStatus(This, IXP_DISCONNECTED);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_GetStatus(This: *mut InternetTransport, pCurrentStatus: *mut IXPSTATUS) -> HRESULT {
    *pCurrentStatus = (*This).Status;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_ChangeStatus(This: *mut InternetTransport, Status: IXPSTATUS) -> HRESULT {
    (*This).Status = Status;
    if !(*This).pCallback.is_null() {
        ITransportCallback_OnStatus(
            (*This).pCallback,
            Status,
            core::ptr::addr_of_mut!((*This).u.vtbl) as *mut IInternetTransport,
        );
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_ReadLine(This: *mut InternetTransport, fnCompletion: INETXPORT_COMPLETION_FUNCTION) -> HRESULT {
    if (*This).Status == IXP_DISCONNECTED {
        return IXP_E_NOT_CONNECTED;
    }

    if (*This).fnCompletion.is_some() {
        return IXP_E_BUSY;
    }

    (*This).fnCompletion = fnCompletion;

    (*This).cbBuffer = 1024;
    (*This).pBuffer = HeapAlloc(GetProcessHeap(), 0, (*This).cbBuffer as SIZE_T) as *mut ::core::ffi::c_char;
    (*This).iCurrentBufferOffset = 0;

    if WSAAsyncSelect((*This).Socket, (*This).hwnd, IX_READLINE as u_int, FD_READ as ::core::ffi::c_long) == SOCKET_ERROR {
        ERR!("WSAAsyncSelect failed with error %d\n", WSAGetLastError());
        /* FIXME: handle error */
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_Write(This: *mut InternetTransport, pvData: *const ::core::ffi::c_char, cbSize: ::core::ffi::c_int, fnCompletion: INETXPORT_COMPLETION_FUNCTION) -> HRESULT {
    let mut ret: i32;

    if (*This).Status == IXP_DISCONNECTED {
        return IXP_E_NOT_CONNECTED;
    }

    if (*This).fnCompletion.is_some() {
        return IXP_E_BUSY;
    }

    /* FIXME: do this asynchronously */
    ret = send((*This).Socket, pvData, cbSize, 0);
    if ret == SOCKET_ERROR {
        ERR!("send failed with error %d\n", WSAGetLastError());
        /* FIXME: handle error */
    }

    (fnCompletion.unwrap_unchecked())(
        core::ptr::addr_of_mut!((*This).u.vtbl) as *mut IInternetTransport,
        core::ptr::null_mut(),
        0,
    );

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_DoCommand(This: *mut InternetTransport, pszCommand: LPCSTR, fnCompletion: INETXPORT_COMPLETION_FUNCTION) -> HRESULT {
    if (*This).Status == IXP_DISCONNECTED {
        return IXP_E_NOT_CONNECTED;
    }

    if (*This).fnCompletion.is_some() {
        return IXP_E_BUSY;
    }

    if !(*This).pCallback.is_null() && (*This).fCommandLogging != 0 {
        ITransportCallback_OnCommand(
            (*This).pCallback,
            CMD_SEND,
            pszCommand as LPSTR,
            0,
            &raw mut (*This).u.vtbl as *mut IInternetTransport,
        );
    }
    return InternetTransport_Write(
        This,
        pszCommand,
        strlen(pszCommand as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        fnCompletion,
    );
}
unsafe extern "system" fn InternetTransport_WndProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    if uMsg == IX_READ {
        let mut This: *mut InternetTransport = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut InternetTransport;

        /* no work to do */
        if (*This).fnCompletion.is_none() {
            return 0;
        }

        while (*This).iCurrentBufferOffset < (*This).cbBuffer {
            if recv((*This).Socket, (*This).pBuffer.offset((*This).iCurrentBufferOffset as isize) as *mut ::core::ffi::c_char, 1, 0) <= 0 {
                if WSAGetLastError() as ::core::ffi::c_long == (WSAEWOULDBLOCK as i32) {
                    break;
                }

                ERR!("recv failed with error %d\n", WSAGetLastError());
                /* FIXME: handle error */
            }

            (*This).iCurrentBufferOffset += 1;
        }
        if (*This).iCurrentBufferOffset == (*This).cbBuffer {
            let mut fnCompletion: INETXPORT_COMPLETION_FUNCTION = (*This).fnCompletion;
            let mut pBuffer: *mut ::core::ffi::c_char;

            (*This).fnCompletion = None;
            pBuffer = (*This).pBuffer;
            (*This).pBuffer = core::ptr::null_mut();
            (fnCompletion.unwrap_unchecked())(&raw mut (*This).u.vtbl as *mut IInternetTransport, pBuffer, (*This).iCurrentBufferOffset);
            HeapFree(GetProcessHeap(), 0, pBuffer as PVOID);
            return 0;
        }

        if WSAAsyncSelect((*This).Socket, hwnd, uMsg as u_int, FD_READ as ::core::ffi::c_long) == SOCKET_ERROR {
            ERR!("WSAAsyncSelect failed with error %d\n", WSAGetLastError());
            /* FIXME: handle error */
        }
        return 0;
    } else if uMsg == IX_READLINE {
        let mut This: *mut InternetTransport = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut InternetTransport;

        /* no work to do */
        if (*This).fnCompletion.is_none() {
            return 0;
        }

        while (*This).iCurrentBufferOffset < (*This).cbBuffer - 1 {
            let mut infd: fd_set = fd_set { fd_count: 0, fd_array: [0; 64] };

            if recv((*This).Socket, (*This).pBuffer.offset((*This).iCurrentBufferOffset as isize) as *mut ::core::ffi::c_char, 1, 0) <= 0 {
                if WSAGetLastError() as ::core::ffi::c_long == (WSAEWOULDBLOCK as i32) {
                    break;
                }

                ERR!("recv failed with error %d\n", WSAGetLastError());
                /* FIXME: handle error */
                return 0;
            }

            if *(*This).pBuffer.offset((*This).iCurrentBufferOffset as isize) == '\n' as ::core::ffi::c_char {
                let mut fnCompletion: INETXPORT_COMPLETION_FUNCTION = (*This).fnCompletion;
                let mut pBuffer: *mut ::core::ffi::c_char;

                (*This).fnCompletion = None;
                let fresh = (*This).iCurrentBufferOffset;
                (*This).iCurrentBufferOffset += 1;
                *(*This).pBuffer.offset(fresh as isize) = '\0' as ::core::ffi::c_char;
                pBuffer = (*This).pBuffer;
                (*This).pBuffer = core::ptr::null_mut();

                (fnCompletion.unwrap_unchecked())(&raw mut (*This).u.vtbl as *mut IInternetTransport, pBuffer, (*This).iCurrentBufferOffset);

                HeapFree(GetProcessHeap(), 0, pBuffer as PVOID);
                return 0;
            }
            if *(*This).pBuffer.offset((*This).iCurrentBufferOffset as isize) != '\r' as ::core::ffi::c_char {
                (*This).iCurrentBufferOffset += 1;
            }

            FD_ZERO!(&mut infd);
            FD_SET!((*This).Socket, &mut infd);
        }
        if (*This).iCurrentBufferOffset == (*This).cbBuffer - 1 {
            return 0;
        }

        if WSAAsyncSelect((*This).Socket, hwnd, uMsg as u_int, FD_READ as ::core::ffi::c_long) == SOCKET_ERROR {
            ERR!("WSAAsyncSelect failed with error %d\n", WSAGetLastError());
            /* FIXME: handle error */
        }
        return 0;
    } else {
        return DefWindowProcW(hwnd, uMsg, wParam, lParam);
    }
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_RegisterClass(hInstance: HINSTANCE) -> BOOL {
    let mut cls: WNDCLASSW = core::mem::zeroed();
    let mut wsadata: WSADATA = core::mem::zeroed();

    if WSAStartup(MAKEWORD!(2, 2), &mut wsadata) != 0 {
        return (FALSE) as BOOL;
    }

    memset(&mut cls as *mut WNDCLASSW as *mut core::ffi::c_void, 0, core::mem::size_of::<WNDCLASSW>());
    cls.hInstance = hInstance;
    cls.lpfnWndProc = Some(InternetTransport_WndProc);
    cls.lpszClassName = wszClassName.as_ptr();

    RegisterClassW(&mut cls) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn InternetTransport_UnregisterClass(hInstance: HINSTANCE) {
    UnregisterClassW(core::ptr::addr_of!(wszClassName) as LPCWSTR, hInstance);
    WSACleanup();
}
