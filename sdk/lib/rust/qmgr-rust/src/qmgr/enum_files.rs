use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(qmgr);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct EnumBackgroundCopyFilesImpl {
    pub IEnumBackgroundCopyFiles_iface: IEnumBackgroundCopyFiles,
    pub ref_: LONG,
    pub files: *mut *mut IBackgroundCopyFile2,
    pub numFiles: ULONG,
    pub indexFiles: ULONG,
}

pub type PEnumBackgroundCopyFilesImpl = *mut EnumBackgroundCopyFilesImpl;
unsafe extern "C" fn impl_from_IEnumBackgroundCopyFiles(iface: *mut IEnumBackgroundCopyFiles) -> *mut EnumBackgroundCopyFilesImpl {
    return CONTAINING_RECORD!(iface, EnumBackgroundCopyFilesImpl, IEnumBackgroundCopyFiles_iface);
}
unsafe extern "system" fn EnumBackgroundCopyFiles_QueryInterface(
    iface: *mut IEnumBackgroundCopyFiles,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) || IsEqualGUID!(riid, &raw const IID_IEnumBackgroundCopyFiles) {
        *ppv = iface as *mut core::ffi::c_void;
        IEnumBackgroundCopyFiles_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn EnumBackgroundCopyFiles_AddRef(iface: *mut IEnumBackgroundCopyFiles) -> ULONG {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn EnumBackgroundCopyFiles_Release(iface: *mut IEnumBackgroundCopyFiles) -> ULONG {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    let mut i: ULONG;

    if ref_ == 0 {
        i = 0;
        while i < (*This).numFiles {
            IBackgroundCopyFile2_Release(*(*This).files.add(i as usize));
            i += 1;
        }
        free((*This).files as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    ref_
}

unsafe extern "system" fn EnumBackgroundCopyFiles_Next(
    iface: *mut IEnumBackgroundCopyFiles,
    celt: ULONG,
    rgelt: *mut *mut IBackgroundCopyFile,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);
    let mut fetched: ULONG;
    let mut i: ULONG;
    let mut file: *mut IBackgroundCopyFile2;

    fetched = min!(celt, (*This).numFiles.wrapping_sub((*This).indexFiles));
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
        let idx = (*This).indexFiles;
        (*This).indexFiles = idx.wrapping_add(1);
        file = *(*This).files.offset(idx as isize);
        IBackgroundCopyFile2_AddRef(file);
        *rgelt.offset(i as isize) = file as *mut IBackgroundCopyFile;
        i = i.wrapping_add(1);
    }
    if fetched == celt { S_OK } else { S_FALSE }
}

unsafe extern "system" fn EnumBackgroundCopyFiles_Skip(iface: *mut IEnumBackgroundCopyFiles, celt: ULONG) -> HRESULT {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);

    if celt > (*This).numFiles.wrapping_sub((*This).indexFiles) {
        (*This).indexFiles = (*This).numFiles;
        return S_FALSE;
    }

    (*This).indexFiles = (*This).indexFiles.wrapping_add(celt);
    return S_OK;
}

unsafe extern "system" fn EnumBackgroundCopyFiles_Reset(iface: *mut IEnumBackgroundCopyFiles) -> HRESULT {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);

    (*This).indexFiles = 0;
    return S_OK;
}
unsafe extern "system" fn EnumBackgroundCopyFiles_Clone(
    iface: *mut IEnumBackgroundCopyFiles,
    ppenum: *mut *mut IEnumBackgroundCopyFiles,
) -> HRESULT {
    let mut This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);
    E_NOTIMPL
}

unsafe extern "system" fn EnumBackgroundCopyFiles_GetCount(
    iface: *mut IEnumBackgroundCopyFiles,
    puCount: *mut ULONG,
) -> HRESULT {
    let This: *mut EnumBackgroundCopyFilesImpl = impl_from_IEnumBackgroundCopyFiles(iface);
    *puCount = (*This).numFiles;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn EnumBackgroundCopyFilesConstructor(job: *mut BackgroundCopyJobImpl, enum_files: *mut *mut IEnumBackgroundCopyFiles) -> HRESULT {
    let mut This: *mut EnumBackgroundCopyFilesImpl = core::ptr::null_mut();
    let mut file: *mut BackgroundCopyFileImpl = core::ptr::null_mut();
    let mut i: ULONG;

    This = malloc(core::mem::size_of::<EnumBackgroundCopyFilesImpl>() as size_t)
        as *mut EnumBackgroundCopyFilesImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IEnumBackgroundCopyFiles_iface.lpVtbl = core::ptr::addr_of!(EnumBackgroundCopyFilesVtbl);
    (*This).ref_ = 1;

    /* Create array of files */
    (*This).indexFiles = 0;
    EnterCriticalSection(core::ptr::addr_of_mut!((*job).cs));
    (*This).numFiles = list_count(core::ptr::addr_of_mut!((*job).files)) as ULONG;
    (*This).files = core::ptr::null_mut();
    if (*This).numFiles > 0 {
        let sizeof_index = 0 as usize;
        (*This).files = malloc(
            ((*This).numFiles as size_t)
                .wrapping_mul(core::mem::size_of::<*mut IBackgroundCopyFile2>() as size_t),
        ) as *mut *mut IBackgroundCopyFile2;
        if (*This).files.is_null() {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));
            free(This as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    }

    i = 0;
    file = ((*job).files.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize),
    ) as *mut BackgroundCopyFileImpl;
    while core::ptr::addr_of_mut!((*file).entryFromJob) != core::ptr::addr_of_mut!((*job).files) {
        IBackgroundCopyFile2_AddRef(core::ptr::addr_of_mut!((*file).IBackgroundCopyFile2_iface));
        *(*This).files.offset(i as isize) =
            core::ptr::addr_of_mut!((*file).IBackgroundCopyFile2_iface);
        i = i.wrapping_add(1);
        file = ((*file).entryFromJob.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(BackgroundCopyFileImpl, entryFromJob) as isize),
        ) as *mut BackgroundCopyFileImpl;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*job).cs));

    *enum_files = core::ptr::addr_of_mut!((*This).IEnumBackgroundCopyFiles_iface);
    return S_OK;
}

// COM vtable tables — generated from enum_files.c by vtbl_gen.py
/// enum_files.c:171 `static const IEnumBackgroundCopyFilesVtbl EnumBackgroundCopyFilesVtbl`  (slot order: rust:types_amd64.rs)
pub static EnumBackgroundCopyFilesVtbl: IEnumBackgroundCopyFilesVtbl = IEnumBackgroundCopyFilesVtbl {
    QueryInterface: Some(EnumBackgroundCopyFiles_QueryInterface),
    AddRef: Some(EnumBackgroundCopyFiles_AddRef),
    Release: Some(EnumBackgroundCopyFiles_Release),
    Next: Some(EnumBackgroundCopyFiles_Next),
    Skip: Some(EnumBackgroundCopyFiles_Skip),
    Reset: Some(EnumBackgroundCopyFiles_Reset),
    Clone: Some(EnumBackgroundCopyFiles_Clone),
    GetCount: Some(EnumBackgroundCopyFiles_GetCount),
};
