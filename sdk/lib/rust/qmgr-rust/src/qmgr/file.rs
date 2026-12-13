use crate::qmgr::job::transitionJobState;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B79C1FA9B08: [u16; 8] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x003A, 0x002F, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_4A7EA1022854: [u16; 4] = [0x0042u16, 0x0049, 0x0054, 0x0000];

use core::ffi::c_void;
unsafe extern "C" fn impl_from_IBackgroundCopyFile2(iface: *mut IBackgroundCopyFile2) -> *mut BackgroundCopyFileImpl {
    CONTAINING_RECORD!(iface, BackgroundCopyFileImpl, IBackgroundCopyFile2_iface)
}
unsafe extern "system" fn BackgroundCopyFile_QueryInterface(
    iface: *mut IBackgroundCopyFile2,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyFile)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyFile2)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IBackgroundCopyFile2_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn BackgroundCopyFile_AddRef(iface: *mut IBackgroundCopyFile2) -> ULONG {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);
    let ref_: ULONG = InterlockedIncrement(&mut (*file).ref_) as ULONG;
    return ref_;
}
unsafe extern "system" fn BackgroundCopyFile_Release(iface: *mut IBackgroundCopyFile2) -> ULONG {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*file).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        IBackgroundCopyJob4_Release(&raw mut (*(*file).owner).IBackgroundCopyJob4_iface);
        free((*file).info.LocalName as *mut ::core::ffi::c_void);
        free((*file).info.RemoteName as *mut ::core::ffi::c_void);
        free(file as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn BackgroundCopyFile_GetRemoteName(
    iface: *mut IBackgroundCopyFile2,
    pVal: *mut LPWSTR,
) -> HRESULT {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);

    return return_strval((*file).info.RemoteName, pVal);
}
unsafe extern "system" fn BackgroundCopyFile_GetLocalName(
    iface: *mut IBackgroundCopyFile2,
    pVal: *mut LPWSTR,
) -> HRESULT {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);

    return return_strval((*file).info.LocalName as *const WCHAR, pVal as *mut *mut WCHAR);
}

unsafe extern "system" fn BackgroundCopyFile_GetProgress(
    iface: *mut IBackgroundCopyFile2,
    pVal: *mut BG_FILE_PROGRESS,
) -> HRESULT {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);

    EnterCriticalSection(&raw mut (*(*file).owner).cs);
    *pVal = (*file).fileProgress;
    LeaveCriticalSection(&raw mut (*(*file).owner).cs);

    S_OK
}

unsafe extern "system" fn BackgroundCopyFile_GetFileRanges(
    iface: *mut IBackgroundCopyFile2,
    RangeCount: *mut DWORD,
    Ranges: *mut *mut BG_FILE_RANGE,
) -> HRESULT {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn BackgroundCopyFile_SetRemoteName(
    iface: *mut IBackgroundCopyFile2,
    Val: LPCWSTR,
) -> HRESULT {
    let file: *mut BackgroundCopyFileImpl = impl_from_IBackgroundCopyFile2(iface);
    FIXME!("(%p)->(%s)\n", file, debugstr_w(Val));
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn BackgroundCopyFileConstructor(owner: *mut BackgroundCopyJobImpl, remoteName: LPCWSTR, localName: LPCWSTR, file: *mut *mut BackgroundCopyFileImpl) -> HRESULT {
    let mut This: *mut BackgroundCopyFileImpl = core::ptr::null_mut::<BackgroundCopyFileImpl>();

    This = calloc(
        1 as size_t,
        core::mem::size_of::<BackgroundCopyFileImpl>() as size_t,
    ) as *mut BackgroundCopyFileImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).info.RemoteName = wcsdup(remoteName as *const u16) as LPWSTR;
    if (*This).info.RemoteName.is_null() {
        free(This as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*This).info.LocalName = wcsdup(localName as *const u16) as LPWSTR;
    if (*This).info.LocalName.is_null() {
        free((*This).info.RemoteName as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*This).IBackgroundCopyFile2_iface.lpVtbl = &raw const BackgroundCopyFile2Vtbl;
    (*This).ref_ = 1;
    (*This).fileProgress.BytesTotal = BG_SIZE_UNKNOWN;
    (*This).owner = owner;
    IBackgroundCopyJob4_AddRef(core::ptr::addr_of_mut!((*owner).IBackgroundCopyJob4_iface));

    *file = This;
    return S_OK;
}

unsafe extern "C" fn hresult_from_http_response(code: DWORD) -> HRESULT {
    match code {
        200 => return S_OK,
        400 => return (BG_E_HTTP_ERROR_400) as i32,
        401 => return (BG_E_HTTP_ERROR_401) as i32,
        404 => return (BG_E_HTTP_ERROR_404) as i32,
        407 => return (BG_E_HTTP_ERROR_407) as i32,
        414 => return (BG_E_HTTP_ERROR_414) as i32,
        501 => return (BG_E_HTTP_ERROR_501) as i32,
        503 => return BG_E_HTTP_ERROR_503 as HRESULT,
        504 => return BG_E_HTTP_ERROR_504 as HRESULT,
        505 => return BG_E_HTTP_ERROR_505 as HRESULT,
        _ => {
            FIXME!("unhandled response code %lu\n", code);
            return S_OK;
        }
    }
}
unsafe extern "system" fn progress_callback_http(
    mut handle: HINTERNET,
    mut context: DWORD_PTR,
    mut status: DWORD,
    mut buf: LPVOID,
    mut buflen: DWORD,
) {
    let mut file: *mut BackgroundCopyFileImpl = context as *mut BackgroundCopyFileImpl;
    let mut job: *mut BackgroundCopyJobImpl = (*file).owner;
    match status {
        WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE => {
            let mut code: DWORD = 0;
            let mut len: DWORD = 0;
            let mut size: DWORD = 0;
            size = ::core::mem::size_of::<DWORD>() as DWORD;
            if WinHttpQueryHeaders(
                handle,
                (WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER) as DWORD,
                ::core::ptr::null::<WCHAR>(),
                &raw mut code as LPVOID,
                &raw mut size,
                ::core::ptr::null_mut::<DWORD>(),
            ) != 0
            {
                (*job).error.code = hresult_from_http_response(code);
                if (*job).error.code != 0 {
                    EnterCriticalSection(&raw mut (*job).cs);
                    (*job).error.context = BG_ERROR_CONTEXT_REMOTE_FILE;
                    if !(*job).error.file.is_null() {
                        IBackgroundCopyFile2_Release((*job).error.file);
                    }
                    (*job).error.file = &raw mut (*file).IBackgroundCopyFile2_iface;
                    IBackgroundCopyFile2_AddRef((*job).error.file);
                    LeaveCriticalSection(&raw mut (*job).cs);
                    transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_ERROR);
                } else {
                    EnterCriticalSection(&raw mut (*job).cs);
                    (*job).error.context = 0;
                    if !(*job).error.file.is_null() {
                        IBackgroundCopyFile2_Release((*job).error.file);
                        (*job).error.file = ::core::ptr::null_mut::<IBackgroundCopyFile2>();
                    }
                    LeaveCriticalSection(&raw mut (*job).cs);
                }
            }
            size = ::core::mem::size_of::<DWORD>() as DWORD;
            if WinHttpQueryHeaders(
                handle,
                (WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER) as DWORD,
                ::core::ptr::null::<WCHAR>(),
                &raw mut len as LPVOID,
                &raw mut size,
                ::core::ptr::null_mut::<DWORD>(),
            ) != 0
            {
                (*file).fileProgress.BytesTotal = len as UINT64;
            }
        }
        WINHTTP_CALLBACK_STATUS_READ_COMPLETE => {
            (*file).read_size = buflen;
        }
        WINHTTP_CALLBACK_STATUS_REQUEST_ERROR => {
            let mut result: *mut WINHTTP_ASYNC_RESULT = buf as *mut WINHTTP_ASYNC_RESULT;
            (*job).error.code = HRESULT_FROM_WIN32!((*result).dwError);
            transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_ERROR);
        }
        _ => {}
    }
    SetEvent((*job).wait);
}

unsafe extern "C" fn wait_for_completion(job: *mut BackgroundCopyJobImpl) -> DWORD {
    let mut handles: [HANDLE; 2] = [(*job).wait, (*job).cancel];
    let mut error: DWORD = ERROR_SUCCESS;

    match WaitForMultipleObjects(2, handles.as_mut_ptr(), (FALSE) as BOOL, INFINITE) {
        WAIT_OBJECT_0 => {}
        x if x == WAIT_OBJECT_0 + 1 => {
            error = ERROR_CANCELLED;
            transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_CANCELLED);
        }
        _ => {
            error = GetLastError();
            transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_ERROR);
        }
    }

    error
}

unsafe extern "C" fn target_from_index(index: UINT) -> UINT {
    match index {
        0 => return WINHTTP_AUTH_TARGET_SERVER,
        1 => return WINHTTP_AUTH_TARGET_PROXY,
        _ => {
            ERR!("unhandled index %u\n", index);
        }
    }
    return 0;
}

unsafe extern "C" fn scheme_from_index(index: UINT) -> UINT {
    match index {
        0 => return WINHTTP_AUTH_SCHEME_BASIC,
        1 => return WINHTTP_AUTH_SCHEME_NTLM,
        2 => return WINHTTP_AUTH_SCHEME_PASSPORT,
        3 => return WINHTTP_AUTH_SCHEME_DIGEST,
        4 => return WINHTTP_AUTH_SCHEME_NEGOTIATE,
        _ => {
            ERR!("unhandled index %u\n", index);
        }
    }
    0
}

unsafe extern "C" fn set_request_credentials(req: HINTERNET, job: *mut BackgroundCopyJobImpl) -> BOOL {
    let mut i: UINT = 0;
    while i < BG_AUTH_TARGET_PROXY {
        let target: UINT = target_from_index(i);
        let mut j: UINT = 0;
        while j < BG_AUTH_SCHEME_PASSPORT {
            let scheme: UINT = scheme_from_index(j);
            let username: *const WCHAR = (*job).http_options.creds[i as usize][j as usize]
                .Credentials
                .Basic
                .UserName as *const WCHAR;
            let password: *const WCHAR = (*job).http_options.creds[i as usize][j as usize]
                .Credentials
                .Basic
                .Password as *const WCHAR;

            if username.is_null() {
                j = j.wrapping_add(1);
                continue;
            }
            if WinHttpSetCredentials(
                req,
                target as DWORD,
                scheme as DWORD,
                username as LPCWSTR,
                password as LPCWSTR,
                core::ptr::null_mut(),
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn transfer_file_http(mut file: *mut BackgroundCopyFileImpl, uc: *mut URL_COMPONENTSW, tmpfile: *const WCHAR) -> BOOL {
    let job: *mut BackgroundCopyJobImpl = (*file).owner;
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut ses: HINTERNET = core::ptr::null_mut();
    let mut con: HINTERNET = core::ptr::null_mut();
    let mut req: HINTERNET = core::ptr::null_mut();
    let flags: DWORD = if (*uc).nScheme == (INTERNET_SCHEME_HTTPS as i32) { WINHTTP_FLAG_SECURE } else { 0 };
    let mut buf: [core::ffi::c_char; 4096] = [0; 4096];
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut written: DWORD = 0;

    transitionJobState(job, BG_JOB_STATE_QUEUED, BG_JOB_STATE_CONNECTING);

    ses = WinHttpOpen(core::ptr::null(), 0, core::ptr::null(), core::ptr::null(), WINHTTP_FLAG_ASYNC);
    if ses.is_null() {
        return (FALSE) as BOOL;
    }
    WinHttpSetStatusCallback(ses, Some(progress_callback_http), WINHTTP_CALLBACK_FLAG_ALL_COMPLETIONS, 0);
    'done: {
        if WinHttpSetOption(ses, WINHTTP_OPTION_CONTEXT_VALUE, &mut file as *mut _ as LPVOID, core::mem::size_of::<*mut BackgroundCopyFileImpl>() as DWORD) == 0 {
            break 'done;
        }

        con = WinHttpConnect(ses, (*uc).lpszHostName, (*uc).nPort, 0);
        if con.is_null() {
            break 'done;
        }
        req = WinHttpOpenRequest(con, core::ptr::null(), (*uc).lpszUrlPath, core::ptr::null(), core::ptr::null(), core::ptr::null_mut(), flags);
        if req.is_null() {
            break 'done;
        }
        if set_request_credentials(req, job) == 0 {
            break 'done;
        }

        if WinHttpSendRequest(req, (*job).http_options.headers, !0, core::ptr::null_mut(), 0, 0, file as DWORD_PTR) == 0 {
            break 'done;
        }
        if wait_for_completion(job) != 0 || ((*job).error.code) < 0 {
            break 'done;
        }

        if WinHttpReceiveResponse(req, core::ptr::null_mut()) == 0 {
            break 'done;
        }
        if wait_for_completion(job) != 0 || ((*job).error.code) < 0 {
            break 'done;
        }

        transitionJobState(job, BG_JOB_STATE_CONNECTING, BG_JOB_STATE_TRANSFERRING);

        handle = CreateFileW(tmpfile, GENERIC_WRITE, 0, core::ptr::null_mut(), CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
        if handle == INVALID_HANDLE_VALUE {
            break 'done;
        }

        loop {
            (*file).read_size = 0;
            ret = WinHttpReadData(req, buf.as_mut_ptr() as LPVOID, core::mem::size_of_val(&buf) as DWORD, core::ptr::null_mut());
            if ret == 0 {
                break;
            }
            if wait_for_completion(job) != 0 || ((*job).error.code) < 0 {
                ret = (FALSE) as BOOL;
                break;
            }
            if (*file).read_size == 0 {
                break;
            }
            ret = WriteFile(handle, buf.as_ptr() as LPCVOID, (*file).read_size, &mut written, core::ptr::null_mut());
            if ret == 0 {
                break;
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));
            (*file).fileProgress.BytesTransferred += (*file).read_size as u64;
            (*job).jobProgress.BytesTransferred += (*file).read_size as u64;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));
        }

        CloseHandle(handle);
    }

    // done:
    WinHttpCloseHandle(req);
    WinHttpCloseHandle(con);
    WinHttpCloseHandle(ses);
    if ret == 0 && transitionJobState(job, BG_JOB_STATE_CONNECTING, BG_JOB_STATE_ERROR) == 0 {
        transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_ERROR);
    }

    SetEvent((*job).done);
    ret
}
unsafe extern "system" fn progress_callback_local(
    totalSize: LARGE_INTEGER,
    totalTransferred: LARGE_INTEGER,
    streamSize: LARGE_INTEGER,
    streamTransferred: LARGE_INTEGER,
    streamNum: DWORD,
    reason: DWORD,
    srcFile: HANDLE,
    dstFile: HANDLE,
    obj: LPVOID,
) -> DWORD {
    let file: *mut BackgroundCopyFileImpl = obj as *mut BackgroundCopyFileImpl;
    let job: *mut BackgroundCopyJobImpl = (*file).owner;
    let mut diff: ULONG64;

    EnterCriticalSection(&raw mut (*job).cs);
    diff = (if (*file).fileProgress.BytesTotal == BG_SIZE_UNKNOWN {
        totalTransferred.QuadPart as ULONG64
    } else {
        (totalTransferred.QuadPart as ULONG64)
            .wrapping_sub((*file).fileProgress.BytesTransferred as ULONG64)
    }) as ULONG64;
    (*file).fileProgress.BytesTotal = totalSize.QuadPart as UINT64;
    (*file).fileProgress.BytesTransferred = totalTransferred.QuadPart as UINT64;
    (*job).jobProgress.BytesTransferred =
        ((*job).jobProgress.BytesTransferred as ULONG64).wrapping_add(diff) as UINT64;
    LeaveCriticalSection(&raw mut (*job).cs);

    return (if (*job).state == BG_JOB_STATE_TRANSFERRING {
        PROGRESS_CONTINUE
    } else {
        PROGRESS_CANCEL
    }) as DWORD;
}

unsafe extern "C" fn transfer_file_local(
    file: *mut BackgroundCopyFileImpl,
    tmpname: *const WCHAR,
) -> BOOL {
    let job: *mut BackgroundCopyJobImpl = (*file).owner;
    let mut ptr: *const WCHAR;
    let mut ret: BOOL;

    transitionJobState(job, BG_JOB_STATE_QUEUED, BG_JOB_STATE_TRANSFERRING);

    if lstrlenW((*file).info.RemoteName) > 7
        && wcsnicmp((*file).info.RemoteName, RUSTCONV_WSTR_1B79C1FA9B08.as_ptr(), 7) == 0
    {
        ptr = (*file).info.RemoteName.offset(7 as isize);
    } else {
        ptr = (*file).info.RemoteName;
    }

    ret = CopyFileExW(
        ptr,
        tmpname,
        Some(progress_callback_local),
        file as LPVOID,
        core::ptr::null_mut(),
        0,
    );
    if ret == 0 {
        WARN!("Local file copy failed: error %lu\n", GetLastError());
        transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_ERROR);
    }

    SetEvent((*job).done);
    ret
}
#[no_mangle]
pub unsafe extern "C" fn processFile(file: *mut BackgroundCopyFileImpl, job: *mut BackgroundCopyJobImpl) -> BOOL {
    let mut tmpDir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut tmpName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut host: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut uc: URL_COMPONENTSW = core::mem::zeroed();
    let mut ret: BOOL;

    if ((GetTempPathW(MAX_PATH, tmpDir.as_mut_ptr())) == 0) {
        ERR!("Couldn't create temp file name: %ld\n", GetLastError());
        /* Guessing on what state this should give us */
        transitionJobState(job, BG_JOB_STATE_QUEUED, BG_JOB_STATE_TRANSIENT_ERROR);
        return (FALSE) as BOOL;
    }

    if ((GetTempFileNameW(tmpDir.as_ptr(), RUSTCONV_WSTR_4A7EA1022854.as_ptr(), 0, tmpName.as_mut_ptr())) == 0) {
        ERR!("Couldn't create temp file: %ld\n", GetLastError());
        /* Guessing on what state this should give us */
        transitionJobState(job, BG_JOB_STATE_QUEUED, BG_JOB_STATE_TRANSIENT_ERROR);
        return (FALSE) as BOOL;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));
    (*file).fileProgress.BytesTotal = BG_SIZE_UNKNOWN;
    (*file).fileProgress.BytesTransferred = 0;
    (*file).fileProgress.Completed = (FALSE as i32);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    uc.nScheme = 0;
    uc.lpszScheme = core::ptr::null_mut();
    uc.dwSchemeLength = 0;
    uc.lpszUserName = core::ptr::null_mut();
    uc.dwUserNameLength = 0;
    uc.lpszPassword = core::ptr::null_mut();
    uc.dwPasswordLength = 0;
    uc.lpszHostName = host.as_mut_ptr();
    uc.dwHostNameLength = ARRAY_SIZE!(host) as DWORD;
    uc.nPort = 0;
    uc.lpszUrlPath = core::ptr::null_mut();
    uc.dwUrlPathLength = !0;
    uc.lpszExtraInfo = core::ptr::null_mut();
    uc.dwExtraInfoLength = 0;
    ret = WinHttpCrackUrl((*file).info.RemoteName, 0, 0, &mut uc);
    if ret == 0 {
        /* */
        if transfer_file_local(file, tmpName.as_mut_ptr()) == 0 {
            WARN!("local transfer failed\n");
        }
    } else if transfer_file_http(file, &mut uc, tmpName.as_mut_ptr()) == 0 {
        WARN!("HTTP transfer failed\n");
    }

    if transitionJobState(job, BG_JOB_STATE_CONNECTING, BG_JOB_STATE_QUEUED) != 0
        || transitionJobState(job, BG_JOB_STATE_TRANSFERRING, BG_JOB_STATE_QUEUED) != 0
    {
        lstrcpyW((*file).tempFileName.as_mut_ptr(), tmpName.as_ptr());

        EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));
        (*file).fileProgress.Completed = (TRUE as i32);
        (*job).jobProgress.FilesTransferred += 1;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

        return (TRUE) as BOOL;
    } else {
        DeleteFileW(tmpName.as_ptr());
        return (FALSE) as BOOL;
    }
}

// COM vtable tables — generated from file.c by vtbl_gen.py
/// file.c:150 `static const IBackgroundCopyFile2Vtbl BackgroundCopyFile2Vtbl`  (slot order: rust:types_amd64.rs)
pub static BackgroundCopyFile2Vtbl: IBackgroundCopyFile2Vtbl = IBackgroundCopyFile2Vtbl {
    QueryInterface: Some(BackgroundCopyFile_QueryInterface),
    AddRef: Some(BackgroundCopyFile_AddRef),
    Release: Some(BackgroundCopyFile_Release),
    GetRemoteName: Some(BackgroundCopyFile_GetRemoteName),
    GetLocalName: Some(BackgroundCopyFile_GetLocalName),
    GetProgress: Some(BackgroundCopyFile_GetProgress),
    GetFileRanges: Some(BackgroundCopyFile_GetFileRanges),
    SetRemoteName: Some(BackgroundCopyFile_SetRemoteName),
};
