use crate::prelude::*;
use crate::qmgr::enum_files::EnumBackgroundCopyFilesConstructor;
use crate::qmgr::file::processFile;
use crate::qmgr::file::BackgroundCopyFileConstructor;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct copy_error {
    pub IBackgroundCopyError_iface: IBackgroundCopyError,
    pub refs: LONG,
    pub context: BG_ERROR_CONTEXT,
    pub code: HRESULT,
    pub file: *mut IBackgroundCopyFile2,
}
#[no_mangle]
pub unsafe extern "C" fn transitionJobState(
    job: *mut BackgroundCopyJobImpl,
    from: BG_JOB_STATE,
    to: BG_JOB_STATE,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!(globalMgr.cs));
    if (*job).state == from {
        (*job).state = to;
        ret = (TRUE) as BOOL;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(globalMgr.cs));
    return ret;
}

unsafe extern "C" fn impl_from_IBackgroundCopyError(
    iface: *mut IBackgroundCopyError,
) -> *mut copy_error {
    return CONTAINING_RECORD!(iface, copy_error, IBackgroundCopyError_iface);
}
unsafe extern "system" fn copy_error_QueryInterface(
    iface: *mut IBackgroundCopyError,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyError)
    {
        *obj = &raw mut (*error).IBackgroundCopyError_iface as *mut core::ffi::c_void;
    } else {
        *obj = core::ptr::null_mut();
        WARN!("interface %s not supported\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IBackgroundCopyError_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn copy_error_AddRef(iface: *mut IBackgroundCopyError) -> ULONG {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);
    let refs: LONG =
        InterlockedIncrement(&raw mut (*error).refs as *mut ::core::ffi::c_long) as LONG;
    return refs as ULONG;
}
unsafe extern "system" fn copy_error_Release(iface: *mut IBackgroundCopyError) -> ULONG {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);
    let refs: LONG =
        InterlockedDecrement(&raw mut (*error).refs as *mut ::core::ffi::c_long) as LONG;

    if refs == 0 {
        if !(*error).file.is_null() {
            IBackgroundCopyFile2_Release((*error).file);
        }
        free(error as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn copy_error_GetError(
    iface: *mut IBackgroundCopyError,
    pContext: *mut BG_ERROR_CONTEXT,
    pCode: *mut HRESULT,
) -> HRESULT {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);

    WINE_TRACE!("(%p)->(%p %p)\n", error, pContext, pCode);
    *pContext = (*error).context;
    *pCode = (*error).code;
    WINE_TRACE!(
        "returning context %u error code 0x%08lx\n",
        (*error).context as u32,
        (*error).code
    );
    return S_OK;
}

unsafe extern "system" fn copy_error_GetFile(
    iface: *mut IBackgroundCopyError,
    pVal: *mut *mut IBackgroundCopyFile,
) -> HRESULT {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);

    if !(*error).file.is_null() {
        IBackgroundCopyFile2_AddRef((*error).file);
        *pVal = (*error).file as *mut IBackgroundCopyFile;
        return S_OK;
    }
    *pVal = core::ptr::null_mut();
    return (BG_E_FILE_NOT_AVAILABLE) as HRESULT;
}
unsafe extern "system" fn copy_error_GetErrorDescription(
    iface: *mut IBackgroundCopyError,
    LanguageId: DWORD,
    pErrorDescription: *mut LPWSTR,
) -> HRESULT {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);
    E_NOTIMPL
}

unsafe extern "system" fn copy_error_GetErrorContextDescription(
    iface: *mut IBackgroundCopyError,
    LanguageId: DWORD,
    pContextDescription: *mut LPWSTR,
) -> HRESULT {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);
    let _ = (LanguageId, pContextDescription);
    E_NOTIMPL
}

unsafe extern "system" fn copy_error_GetProtocol(
    iface: *mut IBackgroundCopyError,
    pProtocol: *mut LPWSTR,
) -> HRESULT {
    let error: *mut copy_error = impl_from_IBackgroundCopyError(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn create_copy_error(
    context: BG_ERROR_CONTEXT,
    code: HRESULT,
    file: *mut IBackgroundCopyFile2,
    obj: *mut *mut IBackgroundCopyError,
) -> HRESULT {
    let mut error: *mut copy_error = core::ptr::null_mut();

    error = malloc(core::mem::size_of::<copy_error>()) as *mut copy_error;
    if error.is_null() {
        return E_OUTOFMEMORY;
    }
    (*error).IBackgroundCopyError_iface.lpVtbl = core::ptr::addr_of!(copy_error_vtbl);
    (*error).refs = 1;
    (*error).context = context;
    (*error).code = code;
    (*error).file = file;
    if !(*error).file.is_null() {
        IBackgroundCopyFile2_AddRef((*error).file);
    }

    *obj = core::ptr::addr_of_mut!((*error).IBackgroundCopyError_iface);
    return S_OK;
}

unsafe extern "C" fn is_job_done(job: *const BackgroundCopyJobImpl) -> BOOL {
    return ((*job).state == BG_JOB_STATE_CANCELLED || (*job).state == BG_JOB_STATE_ACKNOWLEDGED)
        as BOOL;
}

unsafe extern "C" fn impl_from_IBackgroundCopyJob4(
    iface: *mut IBackgroundCopyJob4,
) -> *mut BackgroundCopyJobImpl {
    CONTAINING_RECORD!(iface, BackgroundCopyJobImpl, IBackgroundCopyJob4_iface)
}
unsafe extern "system" fn BackgroundCopyJob_QueryInterface(
    iface: *mut IBackgroundCopyJob4,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyJob)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyJob2)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyJob3)
        || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyJob4)
    {
        *obj = &raw mut (*job).IBackgroundCopyJob4_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IBackgroundCopyJobHttpOptions) {
        *obj = &raw mut (*job).IBackgroundCopyJobHttpOptions_iface as *mut core::ffi::c_void;
    } else {
        WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IBackgroundCopyJob4_AddRef(iface);
    S_OK
}
unsafe extern "system" fn BackgroundCopyJob_AddRef(iface: *mut IBackgroundCopyJob4) -> ULONG {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let refcount: ULONG =
        InterlockedIncrement(&raw mut (*job).ref_ as *mut ::core::ffi::c_long) as ULONG;
    return refcount;
}

unsafe extern "system" fn BackgroundCopyJob_Release(iface: *mut IBackgroundCopyJob4) -> ULONG {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut i: ULONG;
    let mut j: ULONG;
    let ref_: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*job).ref_) as *mut core::ffi::c_long)
            as ULONG;

    // C: `if (!ref)`. `!ref_` in Rust is a bitwise NOT, which never freed the job.
    if ref_ == 0 {
        (*(*job).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*job).cs));
        if !(*job).callback.is_null() {
            IBackgroundCopyCallback2_Release((*job).callback);
        }
        free((*job).displayName as *mut core::ffi::c_void);
        free((*job).description as *mut core::ffi::c_void);
        free((*job).http_options.headers as *mut core::ffi::c_void);
        i = 0 as ULONG;
        while i < BG_AUTH_TARGET_PROXY as ULONG {
            j = 0 as ULONG;
            while j < BG_AUTH_SCHEME_PASSPORT as ULONG {
                let cred: *mut BG_AUTH_CREDENTIALS =
                    (core::ptr::addr_of_mut!((*job).http_options.creds)
                        as *mut BG_AUTH_CREDENTIALS)
                        .offset(i as isize)
                        .offset(j as isize);
                free((*cred).Credentials.Basic.UserName as *mut core::ffi::c_void);
                free((*cred).Credentials.Basic.Password as *mut core::ffi::c_void);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        CloseHandle((*job).wait);
        CloseHandle((*job).cancel);
        CloseHandle((*job).done);
        free(job as *mut core::ffi::c_void);
    }

    ref_
}

unsafe extern "system" fn BackgroundCopyJob_AddFileSet(
    iface: *mut IBackgroundCopyJob4,
    cFileCount: ULONG,
    pFileSet: *mut BG_FILE_INFO,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut hr: HRESULT = S_OK;
    let mut i: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    i = 0;
    while i < cFileCount {
        let mut file: *mut BackgroundCopyFileImpl = core::mem::zeroed();

        hr = BackgroundCopyFileConstructor(
            job,
            (*pFileSet.offset(i as isize)).RemoteName,
            (*pFileSet.offset(i as isize)).LocalName,
            &mut file,
        );
        if hr != S_OK {
            break;
        }

        list_add_head(
            core::ptr::addr_of_mut!((*job).files),
            core::ptr::addr_of_mut!((*file).entryFromJob),
        );
        (*job).jobProgress.BytesTotal = BG_SIZE_UNKNOWN;
        (*job).jobProgress.FilesTotal += 1;
        i += 1;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    return hr;
}

unsafe extern "system" fn BackgroundCopyJob_AddFile(
    iface: *mut IBackgroundCopyJob4,
    RemoteUrl: LPCWSTR,
    LocalName: LPCWSTR,
) -> HRESULT {
    let mut file: BG_FILE_INFO = core::mem::zeroed();
    file.RemoteName = RemoteUrl as LPWSTR;
    file.LocalName = LocalName as LPWSTR;
    return IBackgroundCopyJob4_AddFileSet(iface, 1, &mut file);
}

unsafe extern "system" fn BackgroundCopyJob_EnumFiles(
    iface: *mut IBackgroundCopyJob4,
    enum_files: *mut *mut IEnumBackgroundCopyFiles,
) -> HRESULT {
    let mut job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    return EnumBackgroundCopyFilesConstructor(job, enum_files);
}
unsafe extern "system" fn BackgroundCopyJob_Suspend(iface: *mut IBackgroundCopyJob4) -> HRESULT {
    // FIXME("(%p): stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn BackgroundCopyJob_Resume(iface: *mut IBackgroundCopyJob4) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!(globalMgr.cs));
    if is_job_done(job) != 0 {
        hr = (BG_E_INVALID_STATE) as HRESULT;
    } else if (*job).jobProgress.FilesTransferred == (*job).jobProgress.FilesTotal {
        hr = (BG_E_EMPTY) as HRESULT;
    } else if (*job).state != BG_JOB_STATE_CONNECTING && (*job).state != BG_JOB_STATE_TRANSFERRING {
        (*job).state = BG_JOB_STATE_QUEUED;
        (*job).error.context = 0;
        (*job).error.code = S_OK;
        if !(*job).error.file.is_null() {
            IBackgroundCopyFile2_Release((*job).error.file);
            (*job).error.file = core::ptr::null_mut();
        }
        SetEvent(globalMgr.jobEvent);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(globalMgr.cs));

    hr
}
unsafe extern "system" fn BackgroundCopyJob_Cancel(iface: *mut IBackgroundCopyJob4) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(&raw mut (*job).cs);

    if is_job_done(job) != 0 {
        hr = (BG_E_INVALID_STATE) as HRESULT;
    } else {
        let mut file: *mut BackgroundCopyFileImpl = core::ptr::null_mut::<BackgroundCopyFileImpl>();

        if (*job).state == BG_JOB_STATE_CONNECTING || (*job).state == BG_JOB_STATE_TRANSFERRING {
            (*job).state = BG_JOB_STATE_CANCELLED;
            SetEvent((*job).cancel);

            LeaveCriticalSection(&raw mut (*job).cs);
            WaitForSingleObject((*job).done, INFINITE);
            EnterCriticalSection(&raw mut (*job).cs);
        }

        file = ((*job).files.next as *mut u8)
            .offset(-(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize))
            as *mut BackgroundCopyFileImpl;
        while &raw mut (*file).entryFromJob != &raw mut (*job).files {
            if (*file).tempFileName[0] != 0
                && DeleteFileW(&raw mut (*file).tempFileName as *mut WCHAR) == 0
            {
                WARN!(
                    "Couldn't delete %s (%lu)\n",
                    debugstr_w(&raw mut (*file).tempFileName as *mut WCHAR),
                    GetLastError()
                );
                hr = BG_S_UNABLE_TO_DELETE_FILES;
            }
            if !(*file).info.LocalName.is_null() && DeleteFileW((*file).info.LocalName) == 0 {
                WARN!(
                    "Couldn't delete %s (%lu)\n",
                    debugstr_w((*file).info.LocalName),
                    GetLastError()
                );
                hr = BG_S_UNABLE_TO_DELETE_FILES;
            }
            file = ((*file).entryFromJob.next as *mut u8)
                .offset(-(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize))
                as *mut BackgroundCopyFileImpl;
        }
        (*job).state = BG_JOB_STATE_CANCELLED;
    }

    LeaveCriticalSection(&raw mut (*job).cs);
    hr
}
unsafe extern "system" fn BackgroundCopyJob_Complete(iface: *mut IBackgroundCopyJob4) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    if is_job_done(job) != 0 {
        hr = (BG_E_INVALID_STATE) as HRESULT;
    } else {
        let mut file: *mut BackgroundCopyFileImpl = core::ptr::null_mut();
        file = ((*job).files.next as *mut u8)
            .offset(-(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize))
            as *mut BackgroundCopyFileImpl;
        while core::ptr::addr_of_mut!((*file).entryFromJob) != core::ptr::addr_of_mut!((*job).files)
        {
            if (*file).fileProgress.Completed != 0 {
                if MoveFileExW(
                    core::ptr::addr_of_mut!((*file).tempFileName) as *mut u16 as LPCWSTR,
                    (*file).info.LocalName as LPCWSTR,
                    (MOVEFILE_COPY_ALLOWED | MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)
                        as DWORD,
                ) == 0
                {
                    ERR!(
                        "Couldn't rename file %s -> %s\n",
                        debugstr_w(core::ptr::addr_of_mut!((*file).tempFileName) as *mut u16),
                        debugstr_w((*file).info.LocalName as *const u16)
                    );
                    hr = BG_S_PARTIAL_COMPLETE;
                }
            } else {
                hr = BG_S_PARTIAL_COMPLETE;
            }
            file = ((*file).entryFromJob.next as *mut u8)
                .offset(-(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize))
                as *mut BackgroundCopyFileImpl;
        }
    }

    (*job).state = BG_JOB_STATE_ACKNOWLEDGED;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    hr
}
unsafe extern "system" fn BackgroundCopyJob_GetId(
    iface: *mut IBackgroundCopyJob4,
    id: *mut GUID,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    *id = (*job).jobId;

    return S_OK;
}

unsafe extern "system" fn BackgroundCopyJob_GetType(
    iface: *mut IBackgroundCopyJob4,
    job_type: *mut BG_JOB_TYPE,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if job_type.is_null() {
        return E_INVALIDARG;
    }

    *job_type = (*job).type_;
    return S_OK;
}

unsafe extern "system" fn BackgroundCopyJob_GetProgress(
    iface: *mut IBackgroundCopyJob4,
    progress: *mut BG_JOB_PROGRESS,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if progress.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));
    *progress = (*job).jobProgress;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    return S_OK;
}
unsafe extern "system" fn BackgroundCopyJob_GetTimes(
    iface: *mut IBackgroundCopyJob4,
    pVal: *mut BG_JOB_TIMES,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, pVal);
    E_NOTIMPL
}

unsafe extern "system" fn BackgroundCopyJob_GetState(
    iface: *mut IBackgroundCopyJob4,
    state: *mut BG_JOB_STATE,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if state.is_null() {
        return E_INVALIDARG;
    }

    /* Don't think we need a critical section for this */
    *state = (*job).state;
    return S_OK;
}

unsafe extern "system" fn BackgroundCopyJob_GetError(
    iface: *mut IBackgroundCopyJob4,
    ppError: *mut *mut IBackgroundCopyError,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if (*job).error.context as u64 == 0 {
        return (BG_E_ERROR_INFORMATION_UNAVAILABLE) as HRESULT;
    }

    return create_copy_error(
        (*job).error.context,
        (*job).error.code,
        (*job).error.file,
        ppError,
    );
}
unsafe extern "system" fn BackgroundCopyJob_GetOwner(
    iface: *mut IBackgroundCopyJob4,
    owner: *mut LPWSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, owner);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_SetDisplayName(
    iface: *mut IBackgroundCopyJob4,
    name: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_w(name));
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetDisplayName(
    iface: *mut IBackgroundCopyJob4,
    name: *mut LPWSTR,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    return return_strval((*job).displayName, name);
}

unsafe extern "system" fn BackgroundCopyJob_SetDescription(
    iface: *mut IBackgroundCopyJob4,
    desc: LPCWSTR,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    static mut max_description_len: i32 = 1024;
    let mut hr: HRESULT = S_OK;
    let mut len: i32;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    len = lstrlenW(desc);
    if len > max_description_len {
        return (BG_E_STRING_TOO_LONG) as HRESULT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    if is_job_done(job) != 0 {
        hr = (BG_E_INVALID_STATE) as HRESULT;
    } else {
        free((*job).description as *mut core::ffi::c_void);
        (*job).description = wcsdup(desc);
        if (*job).description.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    return hr;
}

unsafe extern "system" fn BackgroundCopyJob_GetDescription(
    iface: *mut IBackgroundCopyJob4,
    desc: *mut LPWSTR,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    return_strval((*job).description, desc)
}
unsafe extern "system" fn BackgroundCopyJob_SetPriority(
    iface: *mut IBackgroundCopyJob4,
    priority: BG_JOB_PRIORITY,
) -> HRESULT {
    // FIXME("%p, %d: stub\n", iface, priority);
    S_OK
}
unsafe extern "system" fn BackgroundCopyJob_GetPriority(
    iface: *mut IBackgroundCopyJob4,
    priority: *mut BG_JOB_PRIORITY,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, priority);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_SetNotifyFlags(
    iface: *mut IBackgroundCopyJob4,
    flags: ULONG,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    static valid_flags: ULONG = BG_NOTIFY_JOB_TRANSFERRED
        | BG_NOTIFY_JOB_ERROR
        | BG_NOTIFY_DISABLE
        | BG_NOTIFY_JOB_MODIFICATION
        | BG_NOTIFY_FILE_TRANSFERRED;

    if is_job_done(job) != 0 {
        return (BG_E_INVALID_STATE) as HRESULT;
    }
    if flags & !valid_flags != 0 {
        return E_NOTIMPL;
    }
    (*job).notify_flags = flags;
    return S_OK;
}

unsafe extern "system" fn BackgroundCopyJob_GetNotifyFlags(
    iface: *mut IBackgroundCopyJob4,
    flags: *mut ULONG,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if flags.is_null() {
        return E_INVALIDARG;
    }

    *flags = (*job).notify_flags;

    return S_OK;
}
unsafe extern "system" fn BackgroundCopyJob_SetNotifyInterface(
    iface: *mut IBackgroundCopyJob4,
    callback: *mut IUnknown,
) -> HRESULT {
    let mut job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut hr: HRESULT = S_OK;

    if is_job_done(job) != 0 {
        return (BG_E_INVALID_STATE) as HRESULT;
    }

    if !(*job).callback.is_null() {
        IBackgroundCopyCallback2_Release((*job).callback);
        (*job).callback = core::ptr::null_mut();
        (*job).callback2 = (FALSE as i32);
    }

    if !callback.is_null() {
        hr = IUnknown_QueryInterface(
            callback,
            &raw const IID_IBackgroundCopyCallback2,
            &raw mut (*job).callback as *mut *mut core::ffi::c_void,
        );
        if ((hr) < 0) {
            hr = IUnknown_QueryInterface(
                callback,
                &raw const IID_IBackgroundCopyCallback,
                &raw mut (*job).callback as *mut *mut core::ffi::c_void,
            );
        } else {
            (*job).callback2 = (TRUE as i32);
        }
    }

    return hr;
}
unsafe extern "system" fn BackgroundCopyJob_GetNotifyInterface(
    iface: *mut IBackgroundCopyJob4,
    callback: *mut *mut IUnknown,
) -> HRESULT {
    let mut job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);

    if callback.is_null() {
        return E_INVALIDARG;
    }

    *callback = (*job).callback as *mut IUnknown;
    if !(*callback).is_null() {
        IUnknown_AddRef(*callback);
    }

    return S_OK;
}
unsafe extern "system" fn BackgroundCopyJob_SetMinimumRetryDelay(
    iface: *mut IBackgroundCopyJob4,
    delay: ULONG,
) -> HRESULT {
    // FIXME("%p, %lu.\n", iface, delay);
    S_OK
}

unsafe extern "system" fn BackgroundCopyJob_GetMinimumRetryDelay(
    iface: *mut IBackgroundCopyJob4,
    delay: *mut ULONG,
) -> HRESULT {
    *delay = 30;
    return S_OK;
}
unsafe extern "system" fn BackgroundCopyJob_SetNoProgressTimeout(
    iface: *mut IBackgroundCopyJob4,
    timeout: ULONG,
) -> HRESULT {
    // FIXME("%p, %lu.: stub\n", iface, timeout);
    S_OK
}

unsafe extern "system" fn BackgroundCopyJob_GetNoProgressTimeout(
    iface: *mut IBackgroundCopyJob4,
    timeout: *mut ULONG,
) -> HRESULT {
    *timeout = 900;
    return S_OK;
}
unsafe extern "system" fn BackgroundCopyJob_GetErrorCount(
    iface: *mut IBackgroundCopyJob4,
    count: *mut ULONG,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_SetProxySettings(
    iface: *mut IBackgroundCopyJob4,
    proxy_usage: BG_JOB_PROXY_USAGE,
    proxy_list: *const WCHAR,
    proxy_bypass_list: *const WCHAR,
) -> HRESULT {
    // FIXME("%p, %d, %s, %s: stub\n", iface, proxy_usage, debugstr_w(proxy_list), debugstr_w(proxy_bypass_list));
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetProxySettings(
    iface: *mut IBackgroundCopyJob4,
    proxy_usage: *mut BG_JOB_PROXY_USAGE,
    proxy_list: *mut LPWSTR,
    proxy_bypass_list: *mut LPWSTR,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, proxy_usage, proxy_list, proxy_bypass_list);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_TakeOwnership(
    iface: *mut IBackgroundCopyJob4,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_SetNotifyCmdLine(
    iface: *mut IBackgroundCopyJob4,
    prog: LPCWSTR,
    params: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s, %s: stub\n", iface, debugstr_w(prog), debugstr_w(params));
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetNotifyCmdLine(
    iface: *mut IBackgroundCopyJob4,
    prog: *mut LPWSTR,
    params: *mut LPWSTR,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, prog, params);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetReplyProgress(
    iface: *mut IBackgroundCopyJob4,
    progress: *mut BG_JOB_REPLY_PROGRESS,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, progress);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetReplyData(
    iface: *mut IBackgroundCopyJob4,
    buffer: *mut *mut byte,
    length: *mut UINT64,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, buffer, length);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_SetReplyFileName(
    iface: *mut IBackgroundCopyJob4,
    filename: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_w(filename));
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetReplyFileName(
    iface: *mut IBackgroundCopyJob4,
    filename: *mut LPWSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, filename);
    E_NOTIMPL
}

unsafe extern "C" fn index_from_target(target: BG_AUTH_TARGET) -> i32 {
    if target as u64 == 0 || target as u32 > BG_AUTH_TARGET_PROXY as u32 {
        return -1 as i32;
    }
    return (target as u32).wrapping_sub(1 as u32) as i32;
}

unsafe extern "C" fn index_from_scheme(scheme: BG_AUTH_SCHEME) -> i32 {
    if scheme as u64 == 0 || scheme as u32 > BG_AUTH_SCHEME_PASSPORT as u32 {
        return -(1 as i32);
    }
    return (scheme as u32).wrapping_sub(1 as u32) as i32;
}

unsafe extern "system" fn BackgroundCopyJob_SetCredentials(
    iface: *mut IBackgroundCopyJob4,
    cred: *mut BG_AUTH_CREDENTIALS,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let mut new_cred: *mut BG_AUTH_CREDENTIALS;
    let mut idx_target: i32;
    let mut idx_scheme: i32;

    idx_target = index_from_target((*cred).Target);
    if idx_target < 0 {
        return (BG_E_INVALID_AUTH_TARGET) as HRESULT;
    }
    idx_scheme = index_from_scheme((*cred).Scheme);
    if idx_scheme < 0 {
        return (BG_E_INVALID_AUTH_SCHEME) as HRESULT;
    }
    new_cred = &raw mut (*job).http_options.creds[idx_target as usize][idx_scheme as usize];

    EnterCriticalSection(&raw mut (*job).cs);

    (*new_cred).Target = (*cred).Target;
    (*new_cred).Scheme = (*cred).Scheme;

    if !(*cred).Credentials.Basic.UserName.is_null() {
        free(((*new_cred).Credentials.Basic.UserName).cast());
        (*new_cred).Credentials.Basic.UserName = wcsdup((*cred).Credentials.Basic.UserName);
    }
    if !(*cred).Credentials.Basic.Password.is_null() {
        free(((*new_cred).Credentials.Basic.Password).cast());
        (*new_cred).Credentials.Basic.Password = wcsdup((*cred).Credentials.Basic.Password);
    }

    LeaveCriticalSection(&raw mut (*job).cs);
    return S_OK;
}

unsafe extern "system" fn BackgroundCopyJob_RemoveCredentials(
    iface: *mut IBackgroundCopyJob4,
    target: BG_AUTH_TARGET,
    scheme: BG_AUTH_SCHEME,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJob4(iface);
    let new_cred: *mut BG_AUTH_CREDENTIALS;
    let idx_target: ::core::ffi::c_int;
    let idx_scheme: ::core::ffi::c_int;

    idx_target = index_from_target(target);
    if idx_target < 0 as ::core::ffi::c_int {
        return BG_E_INVALID_AUTH_TARGET as HRESULT;
    }
    idx_scheme = index_from_scheme(scheme);
    if idx_scheme < 0 as ::core::ffi::c_int {
        return BG_E_INVALID_AUTH_SCHEME as HRESULT;
    }
    new_cred = (&raw mut (*job).http_options.creds as *mut [BG_AUTH_CREDENTIALS; 5]
        as *mut BG_AUTH_CREDENTIALS)
        .offset(idx_target as isize)
        .offset(idx_scheme as isize);

    EnterCriticalSection(&raw mut (*job).cs);

    (*new_cred).Target = 0 as BG_AUTH_TARGET;
    (*new_cred).Scheme = 0 as BG_AUTH_SCHEME;
    free((*new_cred).Credentials.Basic.UserName as *mut ::core::ffi::c_void);
    (*new_cred).Credentials.Basic.UserName = ::core::ptr::null_mut();
    free((*new_cred).Credentials.Basic.Password as *mut ::core::ffi::c_void);
    (*new_cred).Credentials.Basic.Password = ::core::ptr::null_mut();

    LeaveCriticalSection(&raw mut (*job).cs);
    return S_OK as HRESULT;
}
unsafe extern "system" fn BackgroundCopyJob_ReplaceRemotePrefix(
    iface: *mut IBackgroundCopyJob4,
    OldPrefix: LPCWSTR,
    NewPrefix: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s, %s: stub\n", iface, debugstr_w(OldPrefix), debugstr_w(NewPrefix));
    S_OK
}

unsafe extern "system" fn BackgroundCopyJob_AddFileWithRanges(
    iface: *mut IBackgroundCopyJob4,
    RemoteUrl: LPCWSTR,
    LocalName: LPCWSTR,
    RangeCount: DWORD,
    Ranges: *mut BG_FILE_RANGE,
) -> HRESULT {
    return S_OK;
}
unsafe extern "system" fn BackgroundCopyJob_SetFileACLFlags(
    iface: *mut IBackgroundCopyJob4,
    flags: DWORD,
) -> HRESULT {
    // FIXME("%p, %#lx: stub\n", iface, flags);
    S_OK
}
unsafe extern "system" fn BackgroundCopyJob_GetFileACLFlags(
    iface: *mut IBackgroundCopyJob4,
    flags: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, flags);
    S_OK
}
unsafe extern "system" fn BackgroundCopyJob_SetPeerCachingFlags(
    iface: *mut IBackgroundCopyJob4,
    flags: DWORD,
) -> HRESULT {
    // FIXME("%p, %#lx.\n", iface, flags);
    S_OK
}
unsafe extern "system" fn BackgroundCopyJob_GetPeerCachingFlags(
    iface: *mut IBackgroundCopyJob4,
    flags: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetOwnerIntegrityLevel(
    iface: *mut IBackgroundCopyJob4,
    level: *mut ULONG,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, level);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_GetOwnerElevationState(
    iface: *mut IBackgroundCopyJob4,
    elevated: *mut BOOL,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, elevated);
    E_NOTIMPL
}
unsafe extern "system" fn BackgroundCopyJob_SetMaximumDownloadTime(
    iface: *mut IBackgroundCopyJob4,
    timeout: ULONG,
) -> HRESULT {
    // FIXME("%p, %lu.\n", iface, timeout);
    S_OK
}
unsafe extern "system" fn BackgroundCopyJob_GetMaximumDownloadTime(
    iface: *mut IBackgroundCopyJob4,
    timeout: *mut ULONG,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, timeout);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IBackgroundCopyJobHttpOptions(
    iface: *mut IBackgroundCopyJobHttpOptions,
) -> *mut BackgroundCopyJobImpl {
    CONTAINING_RECORD!(
        iface,
        BackgroundCopyJobImpl,
        IBackgroundCopyJobHttpOptions_iface
    )
}
unsafe extern "system" fn http_options_QueryInterface(
    iface: *mut IBackgroundCopyJobHttpOptions,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);
    return IBackgroundCopyJob4_QueryInterface(
        core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface),
        riid,
        ppvObject,
    );
}

unsafe extern "system" fn http_options_AddRef(iface: *mut IBackgroundCopyJobHttpOptions) -> ULONG {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);
    return IBackgroundCopyJob4_AddRef(core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface));
}
unsafe extern "system" fn http_options_Release(iface: *mut IBackgroundCopyJobHttpOptions) -> ULONG {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);
    return IBackgroundCopyJob4_Release(core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface));
}
unsafe extern "system" fn http_options_SetClientCertificateByID(
    iface: *mut IBackgroundCopyJobHttpOptions,
    StoreLocation: BG_CERT_STORE_LOCATION,
    StoreName: LPCWSTR,
    pCertHashBlob: *mut BYTE,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn http_options_SetClientCertificateByName(
    iface: *mut IBackgroundCopyJobHttpOptions,
    StoreLocation: BG_CERT_STORE_LOCATION,
    StoreName: LPCWSTR,
    SubjectName: LPCWSTR,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn http_options_RemoveClientCertificate(
    iface: *mut IBackgroundCopyJobHttpOptions,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn http_options_GetClientCertificate(
    iface: *mut IBackgroundCopyJobHttpOptions,
    pStoreLocation: *mut BG_CERT_STORE_LOCATION,
    pStoreName: *mut LPWSTR,
    ppCertHashBlob: *mut *mut BYTE,
    pSubjectName: *mut LPWSTR,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "system" fn http_options_SetCustomHeaders(
    iface: *mut IBackgroundCopyJobHttpOptions,
    RequestHeaders: LPCWSTR,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);

    EnterCriticalSection(&raw mut (*job).cs);

    if !RequestHeaders.is_null() {
        let headers: *mut WCHAR = wcsdup(RequestHeaders as *const WCHAR) as *mut WCHAR;
        if headers.is_null() {
            LeaveCriticalSection(&raw mut (*job).cs);
            return E_OUTOFMEMORY;
        }
        free((*job).http_options.headers as *mut ::core::ffi::c_void);
        (*job).http_options.headers = headers;
    } else {
        free((*job).http_options.headers as *mut ::core::ffi::c_void);
        (*job).http_options.headers = core::ptr::null_mut();
    }

    LeaveCriticalSection(&raw mut (*job).cs);
    S_OK
}

unsafe extern "system" fn http_options_GetCustomHeaders(
    iface: *mut IBackgroundCopyJobHttpOptions,
    pRequestHeaders: *mut LPWSTR,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);

    EnterCriticalSection(&raw mut (*job).cs);

    if !(*job).http_options.headers.is_null() {
        let headers: *mut WCHAR = co_strdupW((*job).http_options.headers);
        if headers.is_null() {
            LeaveCriticalSection(&raw mut (*job).cs);
            return E_OUTOFMEMORY;
        }
        *pRequestHeaders = headers as LPWSTR;
        LeaveCriticalSection(&raw mut (*job).cs);
        return S_OK;
    }

    *pRequestHeaders = ::core::ptr::null_mut::<WCHAR>();
    LeaveCriticalSection(&raw mut (*job).cs);
    return S_FALSE;
}

unsafe extern "system" fn http_options_SetSecurityFlags(
    iface: *mut IBackgroundCopyJobHttpOptions,
    Flags: ULONG,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);

    (*job).http_options.flags = Flags;
    return S_OK;
}

unsafe extern "system" fn http_options_GetSecurityFlags(
    iface: *mut IBackgroundCopyJobHttpOptions,
    pFlags: *mut ULONG,
) -> HRESULT {
    let job: *mut BackgroundCopyJobImpl = impl_from_IBackgroundCopyJobHttpOptions(iface);

    *pFlags = (*job).http_options.flags;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn BackgroundCopyJobConstructor(
    displayName: LPCWSTR,
    type_: BG_JOB_TYPE,
    job_id: *mut GUID,
    job: *mut *mut BackgroundCopyJobImpl,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut This: *mut BackgroundCopyJobImpl;

    This = malloc(core::mem::size_of::<BackgroundCopyJobImpl>()) as *mut BackgroundCopyJobImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IBackgroundCopyJob4_iface.lpVtbl = &BackgroundCopyJobVtbl;
    (*This).IBackgroundCopyJobHttpOptions_iface.lpVtbl = &http_options_vtbl;
    InitializeCriticalSectionEx(
        &mut (*This).cs,
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);

    (*This).ref_ = 1;
    (*This).type_ = type_;

    (*This).displayName = wcsdup(displayName);
    if (*This).displayName.is_null() {
        (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(&mut (*This).cs);
        free(This as *mut _);
        return E_OUTOFMEMORY;
    }

    hr = CoCreateGuid(&mut (*This).jobId);
    if hr < 0 {
        (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(&mut (*This).cs);
        free((*This).displayName as *mut _);
        free(This as *mut _);
        return hr;
    }
    *job_id = (*This).jobId;

    list_init(&mut (*This).files);
    (*This).jobProgress.BytesTotal = 0;
    (*This).jobProgress.BytesTransferred = 0;
    (*This).jobProgress.FilesTotal = 0;
    (*This).jobProgress.FilesTransferred = 0;

    (*This).state = BG_JOB_STATE_SUSPENDED;
    (*This).description = core::ptr::null_mut();
    (*This).notify_flags = BG_NOTIFY_JOB_ERROR | BG_NOTIFY_JOB_TRANSFERRED;
    (*This).callback = core::ptr::null_mut();
    (*This).callback2 = (FALSE as i32);

    (*This).error.context = 0;
    (*This).error.code = S_OK;
    (*This).error.file = core::ptr::null_mut();

    memset(
        &mut (*This).http_options as *mut _ as *mut _,
        0,
        core::mem::size_of::<BackgroundCopyJobImpl__bindgen_ty_1>(),
    );

    (*This).wait = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );
    (*This).cancel = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );
    (*This).done = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );

    *job = This;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn processJob(job: *mut BackgroundCopyJobImpl) {
    loop {
        let mut file: *mut BackgroundCopyFileImpl = core::ptr::null_mut::<BackgroundCopyFileImpl>();
        let mut done: BOOL = (TRUE) as BOOL;

        EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));
        file = ((*job).files.next as *mut u8)
            .offset(-(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize))
            as *mut BackgroundCopyFileImpl;
        while core::ptr::addr_of_mut!((*file).entryFromJob) != core::ptr::addr_of_mut!((*job).files)
        {
            if (*file).fileProgress.Completed == 0 {
                done = (FALSE) as BOOL;
                break;
            } else {
                file = ((*file).entryFromJob.next as *mut u8)
                    .offset(-(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize))
                    as *mut BackgroundCopyFileImpl;
            }
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));
        if done != 0 {
            transitionJobState(job, BG_JOB_STATE_QUEUED, BG_JOB_STATE_TRANSFERRED);
            if !(*job).callback.is_null() && ((*job).notify_flags & BG_NOTIFY_JOB_TRANSFERRED) != 0
            {
                IBackgroundCopyCallback2_JobTransferred(
                    (*job).callback,
                    core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface)
                        as *mut IBackgroundCopyJob,
                );
            }
            return;
        }

        if processFile(file, job) == 0 {
            return;
        }
    }
}

// COM vtable tables — generated from job.c by vtbl_gen.py
/// job.c:170 `static const IBackgroundCopyErrorVtbl copy_error_vtbl`  (slot order: rust:types_amd64.rs)
pub static copy_error_vtbl: IBackgroundCopyErrorVtbl = IBackgroundCopyErrorVtbl {
    QueryInterface: Some(copy_error_QueryInterface),
    AddRef: Some(copy_error_AddRef),
    Release: Some(copy_error_Release),
    GetError: Some(copy_error_GetError),
    GetFile: Some(copy_error_GetFile),
    GetErrorDescription: Some(copy_error_GetErrorDescription),
    GetErrorContextDescription: Some(copy_error_GetErrorContextDescription),
    GetProtocol: Some(copy_error_GetProtocol),
};

/// job.c:913 `static const IBackgroundCopyJob4Vtbl BackgroundCopyJobVtbl`  (slot order: rust:types_amd64.rs)
pub static BackgroundCopyJobVtbl: IBackgroundCopyJob4Vtbl = IBackgroundCopyJob4Vtbl {
    QueryInterface: Some(BackgroundCopyJob_QueryInterface),
    AddRef: Some(BackgroundCopyJob_AddRef),
    Release: Some(BackgroundCopyJob_Release),
    AddFileSet: Some(BackgroundCopyJob_AddFileSet),
    AddFile: Some(BackgroundCopyJob_AddFile),
    EnumFiles: Some(BackgroundCopyJob_EnumFiles),
    Suspend: Some(BackgroundCopyJob_Suspend),
    Resume: Some(BackgroundCopyJob_Resume),
    Cancel: Some(BackgroundCopyJob_Cancel),
    Complete: Some(BackgroundCopyJob_Complete),
    GetId: Some(BackgroundCopyJob_GetId),
    GetType: Some(BackgroundCopyJob_GetType),
    GetProgress: Some(BackgroundCopyJob_GetProgress),
    GetTimes: Some(BackgroundCopyJob_GetTimes),
    GetState: Some(BackgroundCopyJob_GetState),
    GetError: Some(BackgroundCopyJob_GetError),
    GetOwner: Some(BackgroundCopyJob_GetOwner),
    SetDisplayName: Some(BackgroundCopyJob_SetDisplayName),
    GetDisplayName: Some(BackgroundCopyJob_GetDisplayName),
    SetDescription: Some(BackgroundCopyJob_SetDescription),
    GetDescription: Some(BackgroundCopyJob_GetDescription),
    SetPriority: Some(BackgroundCopyJob_SetPriority),
    GetPriority: Some(BackgroundCopyJob_GetPriority),
    SetNotifyFlags: Some(BackgroundCopyJob_SetNotifyFlags),
    GetNotifyFlags: Some(BackgroundCopyJob_GetNotifyFlags),
    SetNotifyInterface: Some(BackgroundCopyJob_SetNotifyInterface),
    GetNotifyInterface: Some(BackgroundCopyJob_GetNotifyInterface),
    SetMinimumRetryDelay: Some(BackgroundCopyJob_SetMinimumRetryDelay),
    GetMinimumRetryDelay: Some(BackgroundCopyJob_GetMinimumRetryDelay),
    SetNoProgressTimeout: Some(BackgroundCopyJob_SetNoProgressTimeout),
    GetNoProgressTimeout: Some(BackgroundCopyJob_GetNoProgressTimeout),
    GetErrorCount: Some(BackgroundCopyJob_GetErrorCount),
    SetProxySettings: Some(BackgroundCopyJob_SetProxySettings),
    GetProxySettings: Some(BackgroundCopyJob_GetProxySettings),
    TakeOwnership: Some(BackgroundCopyJob_TakeOwnership),
    SetNotifyCmdLine: Some(BackgroundCopyJob_SetNotifyCmdLine),
    GetNotifyCmdLine: Some(BackgroundCopyJob_GetNotifyCmdLine),
    GetReplyProgress: Some(BackgroundCopyJob_GetReplyProgress),
    GetReplyData: Some(BackgroundCopyJob_GetReplyData),
    SetReplyFileName: Some(BackgroundCopyJob_SetReplyFileName),
    GetReplyFileName: Some(BackgroundCopyJob_GetReplyFileName),
    SetCredentials: Some(BackgroundCopyJob_SetCredentials),
    RemoveCredentials: Some(BackgroundCopyJob_RemoveCredentials),
    ReplaceRemotePrefix: Some(BackgroundCopyJob_ReplaceRemotePrefix),
    AddFileWithRanges: Some(BackgroundCopyJob_AddFileWithRanges),
    SetFileACLFlags: Some(BackgroundCopyJob_SetFileACLFlags),
    GetFileACLFlags: Some(BackgroundCopyJob_GetFileACLFlags),
    SetPeerCachingFlags: Some(BackgroundCopyJob_SetPeerCachingFlags),
    GetPeerCachingFlags: Some(BackgroundCopyJob_GetPeerCachingFlags),
    GetOwnerIntegrityLevel: Some(BackgroundCopyJob_GetOwnerIntegrityLevel),
    GetOwnerElevationState: Some(BackgroundCopyJob_GetOwnerElevationState),
    SetMaximumDownloadTime: Some(BackgroundCopyJob_SetMaximumDownloadTime),
    GetMaximumDownloadTime: Some(BackgroundCopyJob_GetMaximumDownloadTime),
};

/// job.c:1120 `static const IBackgroundCopyJobHttpOptionsVtbl http_options_vtbl`  (slot order: rust:types_amd64.rs)
pub static http_options_vtbl: IBackgroundCopyJobHttpOptionsVtbl =
    IBackgroundCopyJobHttpOptionsVtbl {
        QueryInterface: Some(http_options_QueryInterface),
        AddRef: Some(http_options_AddRef),
        Release: Some(http_options_Release),
        SetClientCertificateByID: Some(http_options_SetClientCertificateByID),
        SetClientCertificateByName: Some(http_options_SetClientCertificateByName),
        RemoveClientCertificate: Some(http_options_RemoveClientCertificate),
        GetClientCertificate: Some(http_options_GetClientCertificate),
        SetCustomHeaders: Some(http_options_SetCustomHeaders),
        GetCustomHeaders: Some(http_options_GetCustomHeaders),
        SetSecurityFlags: Some(http_options_SetSecurityFlags),
        GetSecurityFlags: Some(http_options_GetSecurityFlags),
    };
