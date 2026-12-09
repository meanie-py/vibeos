use crate::prelude::*;
use crate::urlmon::urlmon_main::ReleaseBindInfo;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut internet_session: HINTERNET =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

unsafe extern "C" fn report_progress(
    mut protocol: *mut Protocol,
    mut status_code: ULONG,
    mut status_text: LPCWSTR,
) -> HRESULT {
    return IInternetProtocolSink_ReportProgress((*protocol).protocol_sink, status_code, status_text);
}

unsafe extern "C" fn report_result(protocol: *mut Protocol, hres: HRESULT) -> HRESULT {
    if ((*protocol).flags & (FLAG_RESULT_REPORTED as DWORD)) == 0 && !(*protocol).protocol_sink.is_null() {
        (*protocol).flags |= FLAG_RESULT_REPORTED as DWORD;
        IInternetProtocolSink_ReportResult((*protocol).protocol_sink, hres, 0 as DWORD, core::ptr::null_mut());
    }

    return hres;
}

unsafe extern "C" fn report_data(protocol: *mut Protocol) {
    let mut bscf: DWORD;

    if (*protocol).flags & FLAG_LAST_DATA_REPORTED != 0 || (*protocol).protocol_sink.is_null() {
        return;
    }

    if (*protocol).flags & FLAG_FIRST_DATA_REPORTED != 0 {
        bscf = BSCF_INTERMEDIATEDATANOTIFICATION;
    } else {
        (*protocol).flags |= FLAG_FIRST_DATA_REPORTED;
        bscf = BSCF_FIRSTDATANOTIFICATION;
    }

    if (*protocol).flags & FLAG_ALL_DATA_READ != 0 && !((*protocol).flags & FLAG_LAST_DATA_REPORTED != 0) {
        (*protocol).flags |= FLAG_LAST_DATA_REPORTED;
        bscf |= BSCF_LASTDATANOTIFICATION;
    }

    IInternetProtocolSink_ReportData(
        (*protocol).protocol_sink,
        bscf,
        (*protocol).current_position.wrapping_add((*protocol).available_bytes),
        (*protocol).content_length,
    );
}

unsafe extern "C" fn all_data_read(protocol: *mut Protocol) {
    (*protocol).flags |= FLAG_ALL_DATA_READ as DWORD;

    report_data(protocol);
    report_result(protocol, S_OK);
}

unsafe extern "C" fn start_downloading(protocol: *mut Protocol) -> HRESULT {
    let mut hres: HRESULT = 0;
    hres = (*(*protocol).vtbl)
        .start_downloading
        .unwrap_unchecked()(protocol);
    if hres < 0 {
        if hres == INET_E_REDIRECT_FAILED {
            return S_OK;
        }
        protocol_close_connection(protocol);
        report_result(protocol, hres);
        return hres;
    }
    if ((*protocol).bindf & BINDF_NEEDFILE as DWORD) != 0 {
        let mut cache_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut buflen: DWORD = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        if InternetQueryOptionW(
            (*protocol).request,
            INTERNET_OPTION_DATAFILE_NAME as DWORD,
            core::ptr::addr_of_mut!(cache_file) as *mut WCHAR as LPVOID,
            core::ptr::addr_of_mut!(buflen),
        ) != 0
        {
            report_progress(
                protocol,
                BINDSTATUS_CACHEFILENAMEAVAILABLE as ULONG,
                core::ptr::addr_of_mut!(cache_file) as *mut WCHAR as LPCWSTR,
            );
        } else { WINE_FIXME!("Could not get cache file\n"); }
    }
    (*protocol).flags |= FLAG_FIRST_CONTINUE_COMPLETE as DWORD;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn protocol_syncbinding(protocol: *mut Protocol) -> HRESULT {
    let mut res: BOOL = 0;
    let mut hres: HRESULT = 0;

    (*protocol).flags |= (FLAG_SYNC_READ as DWORD);

    hres = start_downloading(protocol);
    if hres < (0 as HRESULT) {
        return hres;
    }

    res = InternetQueryDataAvailable(
        (*protocol).request,
        core::ptr::addr_of_mut!((*protocol).query_available),
        (0 as DWORD),
        (0 as DWORD_PTR),
    );
    if res != 0 {
        (*protocol).available_bytes = (*protocol).query_available;
    } else {
        WARN!("InternetQueryDataAvailable failed: %lu\n", GetLastError());
    }

    (*protocol).flags |= ((FLAG_FIRST_DATA_REPORTED as DWORD) | (FLAG_LAST_DATA_REPORTED as DWORD));
    IInternetProtocolSink_ReportData(
        (*protocol).protocol_sink,
        ((BSCF_LASTDATANOTIFICATION as DWORD) | (BSCF_DATAFULLYAVAILABLE as DWORD)),
        (*protocol).available_bytes,
        (*protocol).content_length,
    );
    return S_OK as HRESULT;
}

unsafe extern "C" fn request_complete(protocol: *mut Protocol, ar: *mut INTERNET_ASYNC_RESULT) {
    let mut data: PROTOCOLDATA = core::mem::zeroed();

    /* PROTOCOLDATA same as native */
    memset(
        &raw mut data as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<PROTOCOLDATA>() as usize,
    );
    data.dwState = 0xf1000000 as DWORD;

    if (*ar).dwResult != 0 {
        (*protocol).flags |= FLAG_REQUEST_COMPLETE as DWORD;

        if (*protocol).request.is_null() {
            /* setting request handle */
            (*protocol).request = (*ar).dwResult as HINTERNET;
        }

        if ((*protocol).flags & (FLAG_FIRST_CONTINUE_COMPLETE as DWORD)) != 0 {
            data.pData = UlongToPtr!(BINDSTATUS_ENDDOWNLOADCOMPONENTS as core::ffi::c_ulong) as LPVOID;
        } else {
            data.pData = UlongToPtr!(BINDSTATUS_DOWNLOADINGDATA as core::ffi::c_ulong) as LPVOID;
        }
    } else {
        (*protocol).flags |= FLAG_ERROR as DWORD;
        data.pData = UlongToPtr!((*ar).dwError as core::ffi::c_ulong) as LPVOID;
    }

    if ((*protocol).bindf & (BINDF_FROMURLMON as DWORD)) != 0 {
        IInternetProtocolSink_Switch((*protocol).protocol_sink, &raw mut data);
    } else {
        protocol_continue(protocol, &raw mut data);
    }
}

unsafe extern "system" fn internet_status_callback(
    internet: HINTERNET,
    context: DWORD_PTR,
    internet_status: DWORD,
    status_info: LPVOID,
    status_info_len: DWORD,
) {
    let protocol: *mut Protocol = context as *mut Protocol;

    match internet_status {
        INTERNET_STATUS_RESOLVING_NAME => {
            TRACE!("%p INTERNET_STATUS_RESOLVING_NAME\n", protocol);
            report_progress(protocol, BINDSTATUS_FINDINGRESOURCE as ULONG, status_info as LPWSTR as LPCWSTR);
        }

        INTERNET_STATUS_CONNECTING_TO_SERVER => {
            let mut info: *mut WCHAR;

            info = strdupAtoW(status_info as *const core::ffi::c_char);
            if info.is_null() {
                return;
            }

            report_progress(protocol, BINDSTATUS_CONNECTING as ULONG, info as LPCWSTR);
            free(info as *mut core::ffi::c_void);
        }

        INTERNET_STATUS_SENDING_REQUEST => {
            TRACE!("%p INTERNET_STATUS_SENDING_REQUEST\n", protocol);
            report_progress(protocol, BINDSTATUS_SENDINGREQUEST as ULONG, status_info as LPWSTR as LPCWSTR);
        }

        INTERNET_STATUS_REDIRECT => {
            TRACE!("%p INTERNET_STATUS_REDIRECT\n", protocol);
            report_progress(protocol, BINDSTATUS_REDIRECTING as ULONG, status_info as LPWSTR as LPCWSTR);
        }

        INTERNET_STATUS_REQUEST_COMPLETE => {
            request_complete(protocol, status_info as *mut INTERNET_ASYNC_RESULT);
        }

        INTERNET_STATUS_HANDLE_CREATED => {
            TRACE!("%p INTERNET_STATUS_HANDLE_CREATED\n", protocol);
            IInternetProtocol_AddRef((*protocol).protocol);
        }

        INTERNET_STATUS_HANDLE_CLOSING => {
            TRACE!("%p INTERNET_STATUS_HANDLE_CLOSING\n", protocol);

            if *(status_info as *mut HINTERNET) == (*protocol).request {
                (*protocol).request = core::ptr::null_mut();
                if !(*protocol).protocol_sink.is_null() {
                    IInternetProtocolSink_Release((*protocol).protocol_sink);
                    (*protocol).protocol_sink = core::ptr::null_mut();
                }

                if (*protocol).bind_info.cbSize != 0 {
                    ReleaseBindInfo(core::ptr::addr_of_mut!((*protocol).bind_info));
                    memset(
                        core::ptr::addr_of_mut!((*protocol).bind_info) as *mut core::ffi::c_void,
                        0 as core::ffi::c_int,
                        core::mem::size_of::<BINDINFO>() as usize,
                    );
                }
            } else if *(status_info as *mut HINTERNET) == (*protocol).connection {
                (*protocol).connection = core::ptr::null_mut();
            }

            IInternetProtocol_Release((*protocol).protocol);
        }

        _ => {
            WARN!("Unhandled Internet status callback %ld\n", internet_status);
        }
    }
}

unsafe extern "C" fn write_post_stream(mut protocol: *mut Protocol) -> HRESULT {
    let mut buf: [BYTE; 0x20000] = [0; 0x20000];
    let mut written: DWORD = 0;
    let mut size: ULONG = 0;
    let mut res: BOOL = 0;
    let mut hres: HRESULT = 0;

    (*protocol).flags &= !FLAG_REQUEST_COMPLETE as DWORD;

    while 1 != 0 {
        size = 0 as ULONG;
        hres = IStream_Read(
            (*protocol).post_stream,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *mut core::ffi::c_void,
            core::mem::size_of::<[BYTE; 0x20000]>() as ULONG,
            core::ptr::addr_of_mut!(size),
        );
        if hres < 0 as HRESULT || size == 0 {
            break;
        }
        res = InternetWriteFile(
            (*protocol).request,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as LPCVOID,
            size as DWORD,
            core::ptr::addr_of_mut!(written),
        );
        if !(res == 0) {
            continue;
        }
        WARN!(
            "InternetWriteFile failed: %lu\n",
            GetLastError()
        );
        hres = E_FAIL as HRESULT;
        break;
    }

    if hres >= 0 as HRESULT {
        IStream_Release((*protocol).post_stream);
        (*protocol).post_stream = core::ptr::null_mut();

        hres = (*(*protocol).vtbl)
            .end_request
            .unwrap_unchecked()(protocol);
    }

    if hres < 0 as HRESULT {
        return report_result(protocol, hres);
    }

    return S_OK as HRESULT;
}

unsafe extern "C" fn create_internet_session(bind_info: *mut IInternetBindInfo) -> HINTERNET {
    let mut global_user_agent: LPWSTR = core::ptr::null_mut();
    let mut user_agent: LPOLESTR = core::ptr::null_mut();
    let mut size: ULONG = 0;
    let mut ret: HINTERNET;
    let mut hres: HRESULT;

    hres = IInternetBindInfo_GetBindString(
        bind_info,
        BINDSTRING_USER_AGENT,
        core::ptr::addr_of_mut!(user_agent),
        1,
        core::ptr::addr_of_mut!(size),
    );
    if hres != S_OK || size == 0 {
        global_user_agent = get_useragent() as LPWSTR;
    }

    ret = InternetOpenW(
        (if !user_agent.is_null() {
            user_agent as LPCWSTR
        } else {
            global_user_agent as LPCWSTR
        }),
        0,
        core::ptr::null(),
        core::ptr::null(),
        INTERNET_FLAG_ASYNC,
    );
    free(global_user_agent as *mut core::ffi::c_void);
    CoTaskMemFree(user_agent as LPVOID);
    if ret.is_null() {
        WARN!("InternetOpen failed: %ld\n", GetLastError());
        return core::ptr::null_mut();
    }

    InternetSetStatusCallbackW(
        ret,
        Some(
            internet_status_callback,
        ),
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn get_internet_session(bind_info: *mut IInternetBindInfo) -> HINTERNET {
    let mut new_session: HINTERNET;
    if !(*core::ptr::addr_of_mut!(internet_session)).is_null() {
        return *core::ptr::addr_of_mut!(internet_session);
    }
    if bind_info.is_null() {
        return core::ptr::null_mut();
    }
    new_session = create_internet_session(bind_info);
    if !new_session.is_null()
        && !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(internet_session) as *mut *mut core::ffi::c_void,
            new_session,
            core::ptr::null_mut(),
        )
        .is_null()
    {
        InternetCloseHandle(new_session);
    }
    *core::ptr::addr_of_mut!(internet_session)
}
#[no_mangle]
pub unsafe extern "C" fn update_user_agent(mut user_agent: *mut WCHAR) {
    if !internet_session.is_null() {
        InternetSetOptionW(
            internet_session,
            INTERNET_OPTION_USER_AGENT as DWORD,
            user_agent as LPVOID,
            lstrlenW(user_agent as LPCWSTR) as DWORD,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn protocol_start(
    protocol: *mut Protocol,
    prot: *mut IInternetProtocol,
    uri: *mut IUri,
    protocol_sink: *mut IInternetProtocolSink,
    bind_info: *mut IInternetBindInfo,
) -> HRESULT {
    let mut request_flags: DWORD;
    let mut hres: HRESULT;

    (*protocol).protocol = prot;

    IInternetProtocolSink_AddRef(protocol_sink);
    (*protocol).protocol_sink = protocol_sink;

    memset(
        &raw mut (*protocol).bind_info as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<BINDINFO>() as size_t,
    );
    (*protocol).bind_info.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;
    hres = IInternetBindInfo_GetBindInfo(
        bind_info,
        &raw mut (*protocol).bindf,
        &raw mut (*protocol).bind_info,
    );
    if hres != S_OK {
        WARN!("GetBindInfo failed: %08lx\n", hres);
        return report_result(protocol, hres);
    }

    if (*protocol).bindf & (BINDF_FROMURLMON as DWORD) == 0 {
        report_progress(protocol, BINDSTATUS_DIRECTBIND as ULONG, core::ptr::null_mut());
    }

    if get_internet_session(bind_info).is_null() {
        return report_result(protocol, INET_E_NO_SESSION);
    }

    request_flags = INTERNET_FLAG_KEEP_CONNECTION as DWORD;
    if (*protocol).bindf & (BINDF_NOWRITECACHE as DWORD) != 0 {
        request_flags |= INTERNET_FLAG_NO_CACHE_WRITE as DWORD;
    }
    if (*protocol).bindf & (BINDF_NEEDFILE as DWORD) != 0 {
        request_flags |= INTERNET_FLAG_NEED_FILE as DWORD;
    }
    if (*protocol).bind_info.dwOptions & (BINDINFO_OPTIONS_DISABLEAUTOREDIRECTS as DWORD) != 0 {
        request_flags |= INTERNET_FLAG_NO_AUTO_REDIRECT as DWORD;
    }

    hres = (((*(*protocol).vtbl).open_request).unwrap_unchecked())(
        protocol,
        uri,
        request_flags,
        internet_session,
        bind_info,
    );
    if hres < 0 {
        protocol_close_connection(protocol);
        return report_result(protocol, hres);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn protocol_continue(
    protocol: *mut Protocol,
    data: *mut PROTOCOLDATA,
) -> HRESULT {
    let mut is_start: BOOL = 0;
    let mut hres: HRESULT = 0;

    is_start = (data.is_null()
        || (*data).pData == UlongToPtr!(BINDSTATUS_DOWNLOADINGDATA)) as BOOL;

    if (*protocol).request.is_null() {
        WARN!("Expected request to be non-NULL\n");
        return S_OK;
    }

    if (*protocol).protocol_sink.is_null() {
        WARN!("Expected IInternetProtocolSink pointer to be non-NULL\n");
        return S_OK;
    }

    if ((*protocol).flags & FLAG_ERROR) != 0 {
        (*protocol).flags &= !FLAG_ERROR;
        (((*(*protocol).vtbl).on_error).unwrap_unchecked())(protocol, PtrToUlong!((*data).pData as *const core::ffi::c_void) as DWORD);
        return S_OK;
    }

    if !(*protocol).post_stream.is_null() {
        return write_post_stream(protocol);
    }

    if is_start != 0 {
        hres = start_downloading(protocol);
        if hres < 0 {
            return S_OK;
        }
    }

    if data.is_null() || (*data).pData >= UlongToPtr!(BINDSTATUS_DOWNLOADINGDATA) {
        if (*protocol).available_bytes == 0 {
            if (*protocol).query_available != 0 {
                (*protocol).available_bytes = (*protocol).query_available;
            } else {
                let mut res: BOOL = 0;

                /* InternetQueryDataAvailable may immediately fork and perform its asynchronous
                 * read, so clear the flag _before_ calling so it does not incorrectly get cleared
                 * after the status callback is called */
                (*protocol).flags &= !FLAG_REQUEST_COMPLETE;
                res = InternetQueryDataAvailable(
                    (*protocol).request,
                    core::ptr::addr_of_mut!((*protocol).query_available),
                    0 as DWORD,
                    0 as DWORD_PTR,
                );
                if res != 0 {
                    if (*protocol).query_available == 0 {
                        all_data_read(protocol);
                        return S_OK;
                    }
                    (*protocol).available_bytes = (*protocol).query_available;
                } else if GetLastError() != ERROR_IO_PENDING as DWORD {
                    (*protocol).flags |= FLAG_REQUEST_COMPLETE;
                    WARN!("InternetQueryDataAvailable failed: %ld\n", GetLastError());
                    report_result(protocol, INET_E_DATA_NOT_AVAILABLE);
                    return S_OK;
                }
            }

            (*protocol).flags |= FLAG_REQUEST_COMPLETE;
        }

        report_data(protocol);
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn protocol_read(protocol: *mut Protocol, buf: *mut core::ffi::c_void, size: ULONG, read_ret: *mut ULONG) -> HRESULT {
    let mut read: ULONG = 0;
    let mut res: BOOL = 0;
    let mut hres: HRESULT = S_FALSE;

    if (*protocol).flags & FLAG_ALL_DATA_READ != 0 {
        *read_ret = 0;
        return S_FALSE;
    }

    if (((*protocol).flags & FLAG_SYNC_READ) == 0)
        && (((*protocol).flags & FLAG_REQUEST_COMPLETE) == 0 || (*protocol).available_bytes == 0)
    {
        *read_ret = 0;
        return E_PENDING;
    }

    while read < size && (*protocol).available_bytes != 0 {
        let mut len: ULONG = 0;

        res = InternetReadFile(
            (*protocol).request,
            (buf as *mut BYTE).offset(read as isize) as LPVOID,
            if (*protocol).available_bytes > size.wrapping_sub(read) {
                size.wrapping_sub(read)
            } else {
                (*protocol).available_bytes
            },
            core::ptr::addr_of_mut!(len),
        );
        if res == 0 {
            WARN!("InternetReadFile failed: %ld\n", GetLastError());
            hres = INET_E_DOWNLOAD_FAILURE;
            report_result(protocol, hres);
            break;
        }

        if len == 0 {
            all_data_read(protocol);
            break;
        }

        read = read.wrapping_add(len);
        (*protocol).current_position = (*protocol).current_position.wrapping_add(len);
        (*protocol).available_bytes = (*protocol).available_bytes.wrapping_sub(len);

        if (*protocol).available_bytes == 0 {
            /* InternetQueryDataAvailable may immediately fork and perform its asynchronous
             * read, so clear the flag _before_ calling so it does not incorrectly get cleared
             * after the status callback is called */
            (*protocol).flags &= !FLAG_REQUEST_COMPLETE;
            res = InternetQueryDataAvailable(
                (*protocol).request,
                core::ptr::addr_of_mut!((*protocol).query_available),
                0,
                0,
            );
            if res == 0 {
                if GetLastError() == ERROR_IO_PENDING {
                    hres = E_PENDING;
                } else {
                    WARN!("InternetQueryDataAvailable failed: %ld\n", GetLastError());
                    hres = INET_E_DATA_NOT_AVAILABLE;
                    report_result(protocol, hres);
                }
                break;
            }

            if (*protocol).query_available == 0 {
                all_data_read(protocol);
                break;
            }

            (*protocol).available_bytes = (*protocol).query_available;
        }
    }

    *read_ret = read;

    if hres != E_PENDING {
        (*protocol).flags |= FLAG_REQUEST_COMPLETE;
    }
    if hres < 0 {
        return hres;
    }

    return if read != 0 { S_OK } else { S_FALSE };
}
#[no_mangle]
pub unsafe extern "C" fn protocol_lock_request(protocol: *mut Protocol) -> HRESULT {
    if InternetLockRequestFile((*protocol).request, core::ptr::addr_of_mut!((*protocol).lock)) == 0 {
        WARN!("InternetLockRequestFile failed: %ld\n", GetLastError());
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn protocol_unlock_request(protocol: *mut Protocol) -> HRESULT {
    if (*protocol).lock.is_null() {
        return S_OK;
    }
    if InternetUnlockRequestFile((*protocol).lock) == 0 {
        WARN!("InternetUnlockRequestFile failed: %ld\n", GetLastError());
    }
    (*protocol).lock = core::ptr::null_mut();

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn protocol_abort(mut protocol: *mut Protocol, mut reason: HRESULT) -> HRESULT {
    if (*protocol).protocol_sink.is_null() {
        return S_OK;
    }

    /* NOTE: IE10 returns S_OK here */
    if ((*protocol).flags & FLAG_RESULT_REPORTED) != 0 {
        return INET_E_RESULT_DISPATCHED;
    }

    report_result(protocol, reason);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn protocol_close_connection(protocol: *mut Protocol) {
    (*(*protocol).vtbl)
        .close_connection
        .unwrap_unchecked()(protocol);

    if !(*protocol).request.is_null() {
        InternetCloseHandle((*protocol).request);
    }

    if !(*protocol).connection.is_null() {
        InternetCloseHandle((*protocol).connection);
    }

    if !(*protocol).post_stream.is_null() {
        IStream_Release((*protocol).post_stream);
        (*protocol).post_stream = ::core::ptr::null_mut();
    }

    (*protocol).flags = 0;
}
