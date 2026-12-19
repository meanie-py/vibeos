use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const COBJMACROS: () = ();

#[repr(C)]
#[derive(Copy, Clone)]
pub struct DebugProcess {
    pub ICorDebugProcess_iface: ICorDebugProcess,
    pub cordebug: *mut CorDebug,
    pub dwProcessID: DWORD,
    pub handle: HANDLE,
    pub thread: HANDLE,
    pub ref_: LONG,
}
pub type PDebugProcess = *mut DebugProcess;

unsafe extern "C" fn impl_from_ICorDebug(iface: *mut ICorDebug) -> *mut CorDebug {
    return CONTAINING_RECORD!(iface, CorDebug, ICorDebug_iface);
}

unsafe extern "C" fn impl_from_ICorDebugProcessEnum(iface: *mut ICorDebugProcessEnum) -> *mut CorDebug {
    return CONTAINING_RECORD!(iface, CorDebug, ICorDebugProcessEnum_iface);
}

unsafe extern "C" fn impl_from_ICorDebugProcess(iface: *mut ICorDebugProcess) -> *mut DebugProcess {
    return CONTAINING_RECORD!(iface, DebugProcess, ICorDebugProcess_iface);
}

unsafe extern "system" fn cordebugprocess_QueryInterface(
    iface: *mut ICorDebugProcess,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);

    if IsEqualGUID!(riid, &IID_ICorDebugProcess)
        || IsEqualGUID!(riid, &IID_ICorDebugController)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).ICorDebugProcess_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    ICorDebugProcess_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn cordebugprocess_AddRef(iface: *mut ICorDebugProcess) -> ULONG {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn cordebugprocess_Release(iface: *mut ICorDebugProcess) -> ULONG {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        if !(*This).handle.is_null() {
            CloseHandle((*This).handle);
        }

        if !(*This).thread.is_null() {
            CloseHandle((*This).thread);
        }

        if !(*This).cordebug.is_null() {
            ICorDebug_Release(core::ptr::addr_of_mut!((*(*This).cordebug).ICorDebug_iface));
        }

        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}
unsafe extern "system" fn cordebugprocess_Stop(
    iface: *mut ICorDebugProcess,
    dwTimeoutIgnored: DWORD,
) -> HRESULT {
    let mut This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    E_NOTIMPL
}
unsafe extern "system" fn cordebugprocess_Continue(iface: *mut ICorDebugProcess, fIsOutOfBand: BOOL) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);

    if !(*This).thread.is_null() {
        ResumeThread((*This).thread);
    }

    return S_OK;
}

unsafe extern "system" fn cordebugprocess_IsRunning(iface: *mut ICorDebugProcess, pbRunning: *mut BOOL) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    FIXME!("stub %p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_HasQueuedCallbacks(
    iface: *mut ICorDebugProcess,
    pThread: *mut ICorDebugThread,
    pbQueued: *mut BOOL,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_EnumerateThreads(
    iface: *mut ICorDebugProcess,
    ppThreads: *mut *mut ICorDebugThreadEnum,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    let _ = ppThreads;
    E_NOTIMPL
}
unsafe extern "system" fn cordebugprocess_SetAllThreadsDebugState(
    iface: *mut ICorDebugProcess,
    state: CorDebugThreadState,
    pExceptThisThread: *mut ICorDebugThread,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    E_NOTIMPL
}
unsafe extern "system" fn cordebugprocess_Detach(iface: *mut ICorDebugProcess) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    let _ = This;
    E_NOTIMPL
}

unsafe extern "system" fn cordebugprocess_Terminate(iface: *mut ICorDebugProcess, exitCode: UINT) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    let mut ret: BOOL = (TRUE) as BOOL;

    if !(*This).handle.is_null() {
        ret = TerminateProcess((*This).handle, exitCode);
        CloseHandle((*This).handle);
        (*This).handle = core::ptr::null_mut();
    }
    if ret != 0 { S_OK } else { E_FAIL }
}

unsafe extern "system" fn cordebugprocess_CanCommitChanges(
    iface: *mut ICorDebugProcess,
    cSnapshots: ULONG,
    pSnapshots: *mut *mut ICorDebugEditAndContinueSnapshot,
    pError: *mut *mut ICorDebugErrorInfoEnum,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    E_NOTIMPL
}

unsafe extern "system" fn cordebugprocess_CommitChanges(iface: *mut ICorDebugProcess, cSnapshots: ULONG, pSnapshots: *mut *mut ICorDebugEditAndContinueSnapshot, pError: *mut *mut ICorDebugErrorInfoEnum) -> HRESULT {
    let mut This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_GetID(
    iface: *mut ICorDebugProcess,
    pdwProcessId: *mut DWORD,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);

    if pdwProcessId.is_null() {
        return E_INVALIDARG;
    }

    *pdwProcessId = (*This).dwProcessID;

    return S_OK;
}
unsafe extern "system" fn cordebugprocess_GetHandle(
    iface: *mut ICorDebugProcess,
    phProcessHandle: *mut HPROCESS,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);

    if phProcessHandle.is_null() {
        return E_INVALIDARG;
    }

    *phProcessHandle = (*This).handle as HPROCESS;

    return S_OK;
}

unsafe extern "system" fn cordebugprocess_GetThread(iface: *mut ICorDebugProcess, dwThreadId: DWORD, ppThread: *mut *mut ICorDebugThread) -> HRESULT {
    let mut This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_EnumerateObjects(
    iface: *mut ICorDebugProcess,
    ppObjects: *mut *mut ICorDebugObjectEnum,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    E_NOTIMPL
}

unsafe extern "system" fn cordebugprocess_IsTransitionStub(
    iface: *mut ICorDebugProcess,
    address: CORDB_ADDRESS,
    pbTransitionStub: *mut BOOL,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    FIXME!("stub %p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_IsOSSuspended(iface: *mut ICorDebugProcess, threadID: DWORD, pbSuspended: *mut BOOL) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_GetThreadContext(
    iface: *mut ICorDebugProcess,
    threadID: DWORD,
    contextSize: ULONG32,
    context: *mut BYTE,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    WINE_FIXME!("stub %p\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn cordebugprocess_SetThreadContext(
    iface: *mut ICorDebugProcess,
    threadID: DWORD,
    contextSize: ULONG32,
    context: *mut BYTE,
) -> HRESULT {
    let mut This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    FIXME!("stub %p\n", This);
    E_NOTIMPL
}
unsafe extern "system" fn cordebugprocess_ReadMemory(
    iface: *mut ICorDebugProcess,
    address: CORDB_ADDRESS,
    size: DWORD,
    buffer: *mut BYTE,
    read: *mut SIZE_T,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn cordebugprocess_WriteMemory(
    iface: *mut ICorDebugProcess,
    address: CORDB_ADDRESS,
    size: DWORD,
    buffer: *mut BYTE,
    written: *mut SIZE_T,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn cordebugprocess_ClearCurrentException(iface: *mut ICorDebugProcess, threadID: DWORD) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    E_NOTIMPL
}

unsafe extern "system" fn cordebugprocess_EnableLogMessages(
    iface: *mut ICorDebugProcess,
    fOnOff: BOOL,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    E_NOTIMPL
}
unsafe extern "system" fn cordebugprocess_ModifyLogSwitch(
    iface: *mut ICorDebugProcess,
    pLogSwitchName: *mut WCHAR,
    lLevel: LONG,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn cordebugprocess_EnumerateAppDomains(
    iface: *mut ICorDebugProcess,
    ppAppDomains: *mut *mut ICorDebugAppDomainEnum,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    WINE_FIXME!("stub %p\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn cordebugprocess_GetObject(iface: *mut ICorDebugProcess, ppObject: *mut *mut ICorDebugValue) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn cordebugprocess_ThreadForFiberCookie(
    iface: *mut ICorDebugProcess,
    fiberCookie: DWORD,
    ppThread: *mut *mut ICorDebugThread,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    WINE_FIXME!("stub %p\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn cordebugprocess_GetHelperThreadID(
    iface: *mut ICorDebugProcess,
    pThreadID: *mut DWORD,
) -> HRESULT {
    let This: *mut DebugProcess = impl_from_ICorDebugProcess(iface);
    WINE_FIXME!("stub %p\n", This);
    E_NOTIMPL
}
unsafe extern "C" fn CorDebugProcess_Create(
    cordebug: *mut CorDebug,
    ppUnk: *mut *mut IUnknown,
    lpProcessInformation: LPPROCESS_INFORMATION,
) -> HRESULT {
    let mut This: *mut DebugProcess = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<DebugProcess>()) as *mut DebugProcess;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    if DuplicateHandle(
        GetCurrentProcess(),
        (*lpProcessInformation).hProcess,
        GetCurrentProcess(),
        core::ptr::addr_of_mut!((*This).handle),
        0,
        (FALSE) as BOOL,
        DUPLICATE_SAME_ACCESS,
    ) == 0
    {
        ERR!("Failed to duplicate process handle\n");
        free(This as *mut core::ffi::c_void);
        return E_FAIL;
    }
    if DuplicateHandle(
        GetCurrentProcess(),
        (*lpProcessInformation).hThread,
        GetCurrentProcess(),
        core::ptr::addr_of_mut!((*This).thread),
        0,
        (FALSE) as BOOL,
        DUPLICATE_SAME_ACCESS,
    ) == 0
    {
        CloseHandle((*This).handle);

        ERR!("Failed to duplicate thread handle\n");
        free(This as *mut core::ffi::c_void);
        return E_FAIL;
    }

    (*This).ICorDebugProcess_iface.lpVtbl = core::ptr::addr_of!(cordebugprocessVtbl);
    (*This).ref_ = 1;
    (*This).cordebug = cordebug;
    (*This).dwProcessID = (*lpProcessInformation).dwProcessId;

    if !(*This).cordebug.is_null() {
        ICorDebug_AddRef(core::ptr::addr_of_mut!((*(*This).cordebug).ICorDebug_iface));
    }

    *ppUnk = core::ptr::addr_of_mut!((*This).ICorDebugProcess_iface) as *mut IUnknown;

    return S_OK;
}

unsafe extern "system" fn process_enum_QueryInterface(iface: *mut ICorDebugProcessEnum, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);

    if IsEqualGUID!(riid, &raw const IID_ICorDebugProcessEnum)
        || IsEqualGUID!(riid, &raw const IID_ICorDebugEnum)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = &raw mut (*This).ICorDebugProcessEnum_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    ICorDebugProcessEnum_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn process_enum_AddRef(iface: *mut ICorDebugProcessEnum) -> ULONG {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);

    return ICorDebug_AddRef(core::ptr::addr_of_mut!((*This).ICorDebug_iface));
}

unsafe extern "system" fn process_enum_Release(iface: *mut ICorDebugProcessEnum) -> ULONG {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);

    return ICorDebug_Release(core::ptr::addr_of_mut!((*This).ICorDebug_iface));
}
unsafe extern "system" fn process_enum_Skip(iface: *mut ICorDebugProcessEnum, celt: ULONG) -> HRESULT {
    let mut This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);
    WINE_FIXME!("stub %p\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn process_enum_Reset(iface: *mut ICorDebugProcessEnum) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn process_enum_Clone(iface: *mut ICorDebugProcessEnum, ppEnum: *mut *mut ICorDebugEnum) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);
    E_NOTIMPL
}
unsafe extern "system" fn process_enum_GetCount(iface: *mut ICorDebugProcessEnum, pcelt: *mut ULONG) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);

    if pcelt.is_null() {
        return E_INVALIDARG;
    }

    *pcelt = list_count(&raw mut (*This).processes) as ULONG;

    return S_OK;
}
unsafe extern "system" fn process_enum_Next(
    iface: *mut ICorDebugProcessEnum,
    celt: ULONG,
    processes: *mut *mut ICorDebugProcess,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebugProcessEnum(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn CorDebug_QueryInterface(iface: *mut ICorDebug, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);

    if IsEqualGUID!(riid, &raw const IID_ICorDebug) != false ||
       IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = &raw mut (*This).ICorDebug_iface as *mut core::ffi::c_void;
    }
    else
    {
        return E_NOINTERFACE;
    }

    ICorDebug_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn CorDebug_AddRef(iface: *mut ICorDebug) -> ULONG {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn CorDebug_Release(iface: *mut ICorDebug) -> ULONG {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_) as ULONG;

    if ref_ == 0 {
        if list_empty(&raw mut (*This).processes) == 0 {
            ERR!("Processes haven't been removed Correctly\n");
        }

        if !(*This).runtimehost.is_null() {
            ICLRRuntimeHost_Release((*This).runtimehost);
        }

        if !(*This).pCallback2.is_null() {
            ICorDebugManagedCallback2_Release((*This).pCallback2);
        }

        if !(*This).pCallback.is_null() {
            ICorDebugManagedCallback_Release((*This).pCallback);
        }

        free(This as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn CorDebug_Initialize(iface: *mut ICorDebug) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    return S_OK;
}
unsafe extern "system" fn CorDebug_Terminate(mut iface: *mut ICorDebug) -> HRESULT {
    let mut cursor: *mut CorProcess = core::ptr::null_mut::<CorProcess>();
    let mut cursor2: *mut CorProcess = core::ptr::null_mut::<CorProcess>();
    let mut This: *mut CorDebug = impl_from_ICorDebug(iface);
    cursor = ((*This).processes.next as *mut u8).offset(
        -(core::mem::offset_of!(CorProcess, entry) as isize),
    ) as *mut CorProcess;
    cursor2 = ((*cursor).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(CorProcess, entry) as isize),
    ) as *mut CorProcess;
    while core::ptr::addr_of_mut!((*cursor).entry) != core::ptr::addr_of_mut!((*This).processes) {
        if !(*cursor).pProcess.is_null() {
            ICorDebugProcess_Terminate((*cursor).pProcess, 0);
            ICorDebugProcess_Release((*cursor).pProcess);
        }
        list_remove(core::ptr::addr_of_mut!((*cursor).entry));
        free(cursor as *mut core::ffi::c_void);
        cursor = cursor2;
        cursor2 = ((*cursor).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(CorProcess, entry) as isize),
        ) as *mut CorProcess;
    }
    S_OK
}
unsafe extern "system" fn CorDebug_SetManagedHandler(
    iface: *mut ICorDebug,
    pCallback: *mut ICorDebugManagedCallback,
) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    let mut hr: HRESULT = 0;
    let mut pCallback2: *mut ICorDebugManagedCallback2 = core::ptr::null_mut();

    if pCallback.is_null() {
        return E_INVALIDARG;
    }

    hr = ICorDebugManagedCallback_QueryInterface(
        pCallback,
        core::ptr::addr_of!(IID_ICorDebugManagedCallback2),
        &mut pCallback2 as *mut *mut ICorDebugManagedCallback2 as *mut *mut core::ffi::c_void,
    );
    if hr == S_OK {
        if !(*This).pCallback2.is_null() {
            ICorDebugManagedCallback2_Release((*This).pCallback2);
        }

        if !(*This).pCallback.is_null() {
            ICorDebugManagedCallback_Release((*This).pCallback);
        }

        (*This).pCallback = pCallback;
        (*This).pCallback2 = pCallback2;

        ICorDebugManagedCallback_AddRef((*This).pCallback);
    } else {
        WARN!("Debugging without interface ICorDebugManagedCallback2 is currently not supported.\n");
    }

    return hr;
}

unsafe extern "system" fn CorDebug_SetUnmanagedHandler(
    iface: *mut ICorDebug,
    pCallback: *mut ICorDebugUnmanagedCallback,
) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    E_NOTIMPL
}
unsafe extern "system" fn CorDebug_CreateProcess(
    iface: *mut ICorDebug,
    lpApplicationName: LPCWSTR,
    lpCommandLine: LPWSTR,
    lpProcessAttributes: LPSECURITY_ATTRIBUTES,
    lpThreadAttributes: LPSECURITY_ATTRIBUTES,
    bInheritHandles: BOOL,
    dwCreationFlags: DWORD,
    lpEnvironment: PVOID,
    lpCurrentDirectory: LPCWSTR,
    lpStartupInfo: LPSTARTUPINFOW,
    lpProcessInformation: LPPROCESS_INFORMATION,
    debuggingFlags: CorDebugCreateProcessFlags,
    ppProcess: *mut *mut ICorDebugProcess,
) -> HRESULT {
    let mut This: *mut CorDebug = impl_from_ICorDebug(iface);
    let mut pDebugProcess: *mut ICorDebugProcess = core::ptr::null_mut::<ICorDebugProcess>();
    let mut hr: HRESULT = 0;

    if CreateProcessW(
        lpApplicationName,
        lpCommandLine,
        lpProcessAttributes,
        lpThreadAttributes,
        bInheritHandles,
        dwCreationFlags | CREATE_SUSPENDED as DWORD,
        lpEnvironment,
        lpCurrentDirectory,
        lpStartupInfo,
        lpProcessInformation,
    ) != 0
    {
        hr = CorDebugProcess_Create(
            This,
            &raw mut pDebugProcess as *mut *mut IUnknown,
            lpProcessInformation,
        );
        if hr == S_OK as HRESULT {
            let mut new_process: *mut CorProcess =
                malloc(core::mem::size_of::<CorProcess>() as size_t) as *mut CorProcess;

            (*new_process).pProcess = pDebugProcess;
            list_add_tail(&raw mut (*This).processes, &raw mut (*new_process).entry);

            ICorDebugProcess_AddRef(pDebugProcess);
            *ppProcess = pDebugProcess;

            if !(*This).pCallback.is_null() {
                ICorDebugManagedCallback_CreateProcess((*This).pCallback, pDebugProcess);
            }
        } else {
            TerminateProcess(
                (*lpProcessInformation).hProcess,
                0 as UINT,
            );
        }
    } else {
        hr = E_FAIL as HRESULT;
    }

    return hr;
}

unsafe extern "system" fn CorDebug_DebugActiveProcess(iface: *mut ICorDebug, id: DWORD, win32Attach: BOOL, ppProcess: *mut *mut ICorDebugProcess) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn CorDebug_EnumerateProcesses(iface: *mut ICorDebug, ppProcess: *mut *mut ICorDebugProcessEnum) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);

    if ppProcess.is_null() {
        return E_INVALIDARG;
    }

    *ppProcess = &raw mut (*This).ICorDebugProcessEnum_iface;
    ICorDebugProcessEnum_AddRef(*ppProcess);

    return S_OK;
}
unsafe extern "system" fn CorDebug_GetProcess(iface: *mut ICorDebug, dwProcessId: DWORD, ppProcess: *mut *mut ICorDebugProcess) -> HRESULT {
    let mut This: *mut CorDebug = impl_from_ICorDebug(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn CorDebug_CanLaunchOrAttach(iface: *mut ICorDebug, dwProcessId: DWORD, win32DebuggingEnabled: BOOL) -> HRESULT {
    let This: *mut CorDebug = impl_from_ICorDebug(iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn CorDebug_Create(runtimehost: *mut ICLRRuntimeHost, ppUnk: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut CorDebug = core::ptr::null_mut::<CorDebug>();

    This = malloc(core::mem::size_of::<CorDebug>()) as *mut CorDebug;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).ICorDebug_iface.lpVtbl = &raw const cordebug_vtbl as *const ICorDebugVtbl;
    (*This).ICorDebugProcessEnum_iface.lpVtbl =
        &raw const processenum_vtbl as *const ICorDebugProcessEnumVtbl;
    (*This).ref_ = 1 as LONG;
    (*This).pCallback = core::ptr::null_mut::<ICorDebugManagedCallback>();
    (*This).pCallback2 = core::ptr::null_mut::<ICorDebugManagedCallback2>();
    (*This).runtimehost = runtimehost;

    list_init(&raw mut (*This).processes);

    if !(*This).runtimehost.is_null() {
        ICLRRuntimeHost_AddRef((*This).runtimehost);
    }

    *ppUnk = &raw mut (*This).ICorDebug_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from cordebug.c by vtbl_gen.py
/// cordebug.c:370 `static const ICorDebugProcessVtbl cordebugprocessVtbl`  (slot order: rust:types_amd64.rs)
pub static cordebugprocessVtbl: ICorDebugProcessVtbl = ICorDebugProcessVtbl {
    QueryInterface: Some(cordebugprocess_QueryInterface),
    AddRef: Some(cordebugprocess_AddRef),
    Release: Some(cordebugprocess_Release),
    Stop: Some(cordebugprocess_Stop),
    Continue: Some(cordebugprocess_Continue),
    IsRunning: Some(cordebugprocess_IsRunning),
    HasQueuedCallbacks: Some(cordebugprocess_HasQueuedCallbacks),
    EnumerateThreads: Some(cordebugprocess_EnumerateThreads),
    SetAllThreadsDebugState: Some(cordebugprocess_SetAllThreadsDebugState),
    Detach: Some(cordebugprocess_Detach),
    Terminate: Some(cordebugprocess_Terminate),
    CanCommitChanges: Some(cordebugprocess_CanCommitChanges),
    CommitChanges: Some(cordebugprocess_CommitChanges),
    GetID: Some(cordebugprocess_GetID),
    GetHandle: Some(cordebugprocess_GetHandle),
    GetThread: Some(cordebugprocess_GetThread),
    EnumerateObjects: Some(cordebugprocess_EnumerateObjects),
    IsTransitionStub: Some(cordebugprocess_IsTransitionStub),
    IsOSSuspended: Some(cordebugprocess_IsOSSuspended),
    GetThreadContext: Some(cordebugprocess_GetThreadContext),
    SetThreadContext: Some(cordebugprocess_SetThreadContext),
    ReadMemory: Some(cordebugprocess_ReadMemory),
    WriteMemory: Some(cordebugprocess_WriteMemory),
    ClearCurrentException: Some(cordebugprocess_ClearCurrentException),
    EnableLogMessages: Some(cordebugprocess_EnableLogMessages),
    ModifyLogSwitch: Some(cordebugprocess_ModifyLogSwitch),
    EnumerateAppDomains: Some(cordebugprocess_EnumerateAppDomains),
    GetObject: Some(cordebugprocess_GetObject),
    ThreadForFiberCookie: Some(cordebugprocess_ThreadForFiberCookie),
    GetHelperThreadID: Some(cordebugprocess_GetHelperThreadID),
};

/// cordebug.c:524 `static const ICorDebugProcessEnumVtbl processenum_vtbl`  (slot order: rust:types_amd64.rs)
pub static processenum_vtbl: ICorDebugProcessEnumVtbl = ICorDebugProcessEnumVtbl {
    QueryInterface: Some(process_enum_QueryInterface),
    AddRef: Some(process_enum_AddRef),
    Release: Some(process_enum_Release),
    Skip: Some(process_enum_Skip),
    Reset: Some(process_enum_Reset),
    Clone: Some(process_enum_Clone),
    GetCount: Some(process_enum_GetCount),
    Next: Some(process_enum_Next),
};

/// cordebug.c:747 `static const ICorDebugVtbl cordebug_vtbl`  (slot order: rust:types_amd64.rs)
pub static cordebug_vtbl: ICorDebugVtbl = ICorDebugVtbl {
    QueryInterface: Some(CorDebug_QueryInterface),
    AddRef: Some(CorDebug_AddRef),
    Release: Some(CorDebug_Release),
    Initialize: Some(CorDebug_Initialize),
    Terminate: Some(CorDebug_Terminate),
    SetManagedHandler: Some(CorDebug_SetManagedHandler),
    SetUnmanagedHandler: Some(CorDebug_SetUnmanagedHandler),
    CreateProcess: Some(CorDebug_CreateProcess),
    DebugActiveProcess: Some(CorDebug_DebugActiveProcess),
    EnumerateProcesses: Some(CorDebug_EnumerateProcesses),
    GetProcess: Some(CorDebug_GetProcess),
    CanLaunchOrAttach: Some(CorDebug_CanLaunchOrAttach),
};
