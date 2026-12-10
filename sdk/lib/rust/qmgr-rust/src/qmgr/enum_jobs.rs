use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EnumBackgroundCopyJobsImpl {
    pub IEnumBackgroundCopyJobs_iface: IEnumBackgroundCopyJobs,
    pub ref_: LONG,
    pub jobs: *mut *mut IBackgroundCopyJob4,
    pub numJobs: ULONG,
    pub indexJobs: ULONG,
}

pub type PEnumBackgroundCopyJobsImpl = *mut EnumBackgroundCopyJobsImpl;

unsafe extern "C" fn impl_from_IEnumBackgroundCopyJobs(iface: *mut IEnumBackgroundCopyJobs) -> *mut EnumBackgroundCopyJobsImpl {
    CONTAINING_RECORD!(iface, EnumBackgroundCopyJobsImpl, IEnumBackgroundCopyJobs_iface)
}
unsafe extern "system" fn EnumBackgroundCopyJobs_QueryInterface(
    iface: *mut IEnumBackgroundCopyJobs,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumBackgroundCopyJobs)) != false
    {
        *ppv = iface as *mut core::ffi::c_void;
        IEnumBackgroundCopyJobs_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn EnumBackgroundCopyJobs_AddRef(iface: *mut IEnumBackgroundCopyJobs) -> ULONG {
    let This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_;
}
unsafe extern "system" fn EnumBackgroundCopyJobs_Release(iface: *mut IEnumBackgroundCopyJobs) -> ULONG {
    let This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    let mut i: ULONG;

    if ref_ == 0 {
        i = 0;
        while i < (*This).numJobs {
            IBackgroundCopyJob4_Release(*(*This).jobs.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*This).jobs as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn EnumBackgroundCopyJobs_Next(
    iface: *mut IEnumBackgroundCopyJobs,
    celt: ULONG,
    rgelt: *mut *mut IBackgroundCopyJob,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);
    let mut fetched: ULONG;
    let mut i: ULONG;

    fetched = if celt < (*This).numJobs.wrapping_sub((*This).indexJobs) {
        celt
    } else {
        (*This).numJobs.wrapping_sub((*This).indexJobs)
    };
    if !pceltFetched.is_null() {
        *pceltFetched = fetched;
    } else {
        i = 0;
        while i < celt {
            *rgelt.offset(i as isize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
        }
        if celt != 1 {
            return E_INVALIDARG;
        }
    }

    i = 0;
    while i < fetched {
        let fresh = (*This).indexJobs;
        (*This).indexJobs = (*This).indexJobs.wrapping_add(1);
        *rgelt.offset(i as isize) = *(*This).jobs.offset(fresh as isize) as *mut IBackgroundCopyJob;
        IBackgroundCopyJob_AddRef(*rgelt.offset(i as isize));
        i = i.wrapping_add(1);
    }

    if fetched == celt {
        S_OK
    } else {
        S_FALSE
    }
}

unsafe extern "system" fn EnumBackgroundCopyJobs_Skip(iface: *mut IEnumBackgroundCopyJobs, celt: ULONG) -> HRESULT {
    let This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);

    if (*This).numJobs.wrapping_sub((*This).indexJobs) < celt {
        (*This).indexJobs = (*This).numJobs;
        return S_FALSE;
    }

    (*This).indexJobs = (*This).indexJobs.wrapping_add(celt);
    return S_OK;
}

unsafe extern "system" fn EnumBackgroundCopyJobs_Reset(iface: *mut IEnumBackgroundCopyJobs) -> HRESULT {
    let mut This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);

    (*This).indexJobs = 0;
    return S_OK;
}
unsafe extern "system" fn EnumBackgroundCopyJobs_Clone(iface: *mut IEnumBackgroundCopyJobs, ppenum: *mut *mut IEnumBackgroundCopyJobs) -> HRESULT {
    let mut This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn EnumBackgroundCopyJobs_GetCount(
    iface: *mut IEnumBackgroundCopyJobs,
    puCount: *mut ULONG,
) -> HRESULT {
    let This: *mut EnumBackgroundCopyJobsImpl = impl_from_IEnumBackgroundCopyJobs(iface);
    *puCount = (*This).numJobs;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn enum_copy_job_create(qmgr: *mut BackgroundCopyManagerImpl, enumjob: *mut *mut IEnumBackgroundCopyJobs) -> HRESULT {
    let mut This: *mut EnumBackgroundCopyJobsImpl = core::ptr::null_mut();
    let mut job: *mut BackgroundCopyJobImpl = core::ptr::null_mut();
    let mut i: ULONG;

    This = malloc(core::mem::size_of::<EnumBackgroundCopyJobsImpl>() as size_t)
        as *mut EnumBackgroundCopyJobsImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IEnumBackgroundCopyJobs_iface.lpVtbl = &raw const EnumBackgroundCopyJobsVtbl;
    (*This).ref_ = 1;

    /* Create array of jobs */
    (*This).indexJobs = 0;

    EnterCriticalSection(&raw mut (*qmgr).cs);
    (*This).numJobs = list_count(&raw mut (*qmgr).jobs) as ULONG;

    if 0 < (*This).numJobs {
        (*This).jobs = malloc(
            ((*This).numJobs as size_t)
                .wrapping_mul(core::mem::size_of::<*mut IBackgroundCopyJob4>() as size_t),
        ) as *mut *mut IBackgroundCopyJob4;
        if (*This).jobs.is_null() {
            LeaveCriticalSection(&raw mut (*qmgr).cs);
            free(This as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    } else {
        (*This).jobs = core::ptr::null_mut();
    }

    i = 0;
    job = ((*qmgr).jobs.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)
            as core::ffi::c_ulonglong as isize),
    ) as *mut BackgroundCopyJobImpl;
    while &raw mut (*job).entryFromQmgr != &raw mut (*qmgr).jobs {
        IBackgroundCopyJob4_AddRef(&raw mut (*job).IBackgroundCopyJob4_iface);
        let fresh15 = i;
        i = i.wrapping_add(1);
        *(*This).jobs.offset(fresh15 as isize) = &raw mut (*job).IBackgroundCopyJob4_iface;
        job = ((*job).entryFromQmgr.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(BackgroundCopyJobImpl, entryFromQmgr)
                as core::ffi::c_ulonglong as isize),
        ) as *mut BackgroundCopyJobImpl;
    }
    LeaveCriticalSection(&raw mut (*qmgr).cs);

    *enumjob = &raw mut (*This).IEnumBackgroundCopyJobs_iface;
    return S_OK;
}

// COM vtable tables — generated from enum_jobs.c by vtbl_gen.py
/// enum_jobs.c:165 `static const IEnumBackgroundCopyJobsVtbl EnumBackgroundCopyJobsVtbl`  (slot order: rust:types_amd64.rs)
pub static EnumBackgroundCopyJobsVtbl: IEnumBackgroundCopyJobsVtbl = IEnumBackgroundCopyJobsVtbl {
    QueryInterface: Some(EnumBackgroundCopyJobs_QueryInterface),
    AddRef: Some(EnumBackgroundCopyJobs_AddRef),
    Release: Some(EnumBackgroundCopyJobs_Release),
    Next: Some(EnumBackgroundCopyJobs_Next),
    Skip: Some(EnumBackgroundCopyJobs_Skip),
    Reset: Some(EnumBackgroundCopyJobs_Reset),
    Clone: Some(EnumBackgroundCopyJobs_Clone),
    GetCount: Some(EnumBackgroundCopyJobs_GetCount),
};
