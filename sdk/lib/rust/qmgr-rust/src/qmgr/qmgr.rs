use crate::qmgr::job::BackgroundCopyJobConstructor;
use crate::qmgr::enum_jobs::enum_copy_job_create;
use crate::qmgr::job::processJob;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut globalMgr: BackgroundCopyManagerImpl = BackgroundCopyManagerImpl {
        IBackgroundCopyManager_iface: IBackgroundCopyManager {
            lpVtbl: &raw const BackgroundCopyManagerVtbl,
        },
        cs: _RTL_CRITICAL_SECTION {
            DebugInfo: ::core::ptr::null_mut::<_RTL_CRITICAL_SECTION_DEBUG>(),
            LockCount: -(1 as ::core::ffi::c_int) as LONG,
            RecursionCount: 0 as LONG,
            OwningThread: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            LockSemaphore: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            SpinCount: 0 as ULONG_PTR,
        },
        jobEvent: NULL,
        jobs: list {
            next: unsafe { &raw mut globalMgr.jobs },
            prev: unsafe { &raw mut globalMgr.jobs },
        },
    };

// WINE_DEFAULT_DEBUG_CHANNEL(qmgr) -- debug channel declaration, no Rust equivalent needed.
unsafe extern "system" fn BackgroundCopyManager_QueryInterface(
    iface: *mut IBackgroundCopyManager,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false || IsEqualGUID!(riid, &raw const IID_IBackgroundCopyManager) != false {
        *ppv = iface as *mut core::ffi::c_void;
        IBackgroundCopyManager_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn BackgroundCopyManager_AddRef(
    iface: *mut IBackgroundCopyManager,
) -> ULONG {
    2
}
unsafe extern "system" fn BackgroundCopyManager_Release(
    iface: *mut IBackgroundCopyManager,
) -> ULONG {
    1
}
unsafe extern "system" fn BackgroundCopyManager_CreateJob(
    iface: *mut IBackgroundCopyManager,
    DisplayName: LPCWSTR,
    Type: BG_JOB_TYPE,
    pJobId: *mut GUID,
    ppJob: *mut *mut IBackgroundCopyJob,
) -> HRESULT {
    let mut job: *mut BackgroundCopyJobImpl = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = BackgroundCopyJobConstructor(DisplayName, Type, pJobId, &mut job);
    if (hres) < 0 {
        return hres;
    }

    /* Add a reference to the job to job list */
    *ppJob = core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface) as *mut IBackgroundCopyJob;
    IBackgroundCopyJob_AddRef(*ppJob);
    EnterCriticalSection(core::ptr::addr_of_mut!(globalMgr.cs));
    list_add_head(
        core::ptr::addr_of_mut!(globalMgr.jobs),
        core::ptr::addr_of_mut!((*job).entryFromQmgr),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!(globalMgr.cs));
    return S_OK;
}

unsafe extern "system" fn BackgroundCopyManager_GetJob(
    iface: *mut IBackgroundCopyManager,
    jobID: REFGUID,
    job: *mut *mut IBackgroundCopyJob,
) -> HRESULT {
    let qmgr: *mut BackgroundCopyManagerImpl = core::ptr::addr_of_mut!(globalMgr);
    let mut hr: HRESULT = (BG_E_NOT_FOUND) as HRESULT;
    let mut cur: *mut BackgroundCopyJobImpl;

    if job.is_null() || jobID.is_null() {
        return E_INVALIDARG;
    }

    *job = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*qmgr).cs));

    cur = ((*qmgr).jobs.next as *mut u8).offset(
        -(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr) as isize),
    ) as *mut BackgroundCopyJobImpl;
    while core::ptr::addr_of_mut!((*cur).entryFromQmgr) != core::ptr::addr_of_mut!((*qmgr).jobs) {
        if IsEqualGUID!(core::ptr::addr_of_mut!((*cur).jobId), jobID) {
            *job = core::ptr::addr_of_mut!((*cur).IBackgroundCopyJob4_iface) as *mut IBackgroundCopyJob;
            IBackgroundCopyJob_AddRef(*job);
            hr = S_OK;
            break;
        }
        cur = ((*cur).entryFromQmgr.next as *mut u8).offset(
            -(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr) as isize),
        ) as *mut BackgroundCopyJobImpl;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*qmgr).cs));

    hr
}
unsafe extern "system" fn BackgroundCopyManager_EnumJobs(
    iface: *mut IBackgroundCopyManager,
    flags: DWORD,
    ppEnum: *mut *mut IEnumBackgroundCopyJobs,
) -> HRESULT {
    TRACE!("(0x{:x} {:p})\n", flags, ppEnum);
    return enum_copy_job_create(core::ptr::addr_of_mut!(globalMgr), ppEnum);
}
unsafe extern "system" fn BackgroundCopyManager_GetErrorDescription(
    iface: *mut IBackgroundCopyManager,
    hr: HRESULT,
    langid: DWORD,
    error_description: *mut LPWSTR,
) -> HRESULT {
    // FIXME("(0x%08lx 0x%lx %p): stub\n", hr, langid, error_description);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn BackgroundCopyManagerConstructor(ppObj: *mut LPVOID) -> HRESULT {
    *ppObj = core::ptr::addr_of_mut!(globalMgr) as LPVOID;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn fileTransfer(param: *mut ::core::ffi::c_void) -> DWORD {
    let qmgr: *mut BackgroundCopyManagerImpl = core::ptr::addr_of_mut!(globalMgr);
    let mut events: [HANDLE; 2] = [core::ptr::null_mut(); 2];

    events[0] = stop_event;
    events[1] = (*qmgr).jobEvent;

    loop {
        let mut job: *mut BackgroundCopyJobImpl;
        let mut jobCur: *mut BackgroundCopyJobImpl;
        let mut haveJob: BOOL = (FALSE) as BOOL;

        /* Check if it's the stop_event */
        if WaitForMultipleObjects(2, events.as_mut_ptr(), (FALSE) as BOOL, INFINITE) == WAIT_OBJECT_0 {
            job = ((*qmgr).jobs.next as *mut u8).sub(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)) as *mut BackgroundCopyJobImpl;
            jobCur = ((*job).entryFromQmgr.next as *mut u8).sub(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)) as *mut BackgroundCopyJobImpl;
            while core::ptr::addr_of_mut!((*job).entryFromQmgr) != core::ptr::addr_of_mut!((*qmgr).jobs) {
                list_remove(core::ptr::addr_of_mut!((*job).entryFromQmgr));
                IBackgroundCopyJob4_Release(core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface));
                job = jobCur;
                jobCur = ((*job).entryFromQmgr.next as *mut u8).sub(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)) as *mut BackgroundCopyJobImpl;
            }
            return 0;
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*qmgr).cs));

        job = ((*qmgr).jobs.next as *mut u8).sub(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)) as *mut BackgroundCopyJobImpl;
        jobCur = ((*job).entryFromQmgr.next as *mut u8).sub(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)) as *mut BackgroundCopyJobImpl;
        while core::ptr::addr_of_mut!((*job).entryFromQmgr) != core::ptr::addr_of_mut!((*qmgr).jobs) {
            if (*job).state == BG_JOB_STATE_ACKNOWLEDGED || (*job).state == BG_JOB_STATE_CANCELLED {
                list_remove(core::ptr::addr_of_mut!((*job).entryFromQmgr));
                IBackgroundCopyJob4_Release(core::ptr::addr_of_mut!((*job).IBackgroundCopyJob4_iface));
            } else if (*job).state == BG_JOB_STATE_QUEUED {
                haveJob = (TRUE) as BOOL;
                break;
            } else if (*job).state == BG_JOB_STATE_CONNECTING
                || (*job).state == BG_JOB_STATE_TRANSFERRING
            {
                ERR!("Invalid state for job %p: %d\n", job, (*job).state);
            }
            job = jobCur;
            jobCur = ((*job).entryFromQmgr.next as *mut u8).sub(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)) as *mut BackgroundCopyJobImpl;
        }

        if haveJob == 0 {
            ResetEvent((*qmgr).jobEvent);
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*qmgr).cs));

        if haveJob != 0 {
            processJob(job);
        }
    }
}

// COM vtable tables — generated from qmgr.c by vtbl_gen.py
/// qmgr.c:122 `static const IBackgroundCopyManagerVtbl BackgroundCopyManagerVtbl`  (slot order: rust:types_amd64.rs)
pub static BackgroundCopyManagerVtbl: IBackgroundCopyManagerVtbl = IBackgroundCopyManagerVtbl {
    QueryInterface: Some(BackgroundCopyManager_QueryInterface),
    AddRef: Some(BackgroundCopyManager_AddRef),
    Release: Some(BackgroundCopyManager_Release),
    CreateJob: Some(BackgroundCopyManager_CreateJob),
    GetJob: Some(BackgroundCopyManager_GetJob),
    EnumJobs: Some(BackgroundCopyManager_EnumJobs),
    GetErrorDescription: Some(BackgroundCopyManager_GetErrorDescription),
};
