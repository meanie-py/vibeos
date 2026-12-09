// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
use crate::urlmon::urlmon_main::ReleaseBindInfo;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(urlmon): debug channel is handled by the crate's DPRINT/ERR/WARN macros.

#[repr(C)]
pub struct FileProtocol {
    pub IUnknown_inner: IUnknown,
    pub IInternetProtocolEx_iface: IInternetProtocolEx,
    pub IInternetPriority_iface: IInternetPriority,

    pub outer: *mut IUnknown,

    pub file: HANDLE,
    pub size: ULONG,
    pub priority: LONG,

    pub ref_: LONG,
}
pub type PFileProtocol = *mut FileProtocol;


unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut FileProtocol {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(FileProtocol, IUnknown_inner)) as *mut FileProtocol;
}

unsafe extern "C" fn impl_from_IInternetProtocolEx(mut iface: *mut IInternetProtocolEx) -> *mut FileProtocol {
    return (iface as *mut u8).sub(core::mem::offset_of!(FileProtocol, IInternetProtocolEx_iface)) as *mut FileProtocol;
}

unsafe extern "C" fn impl_from_IInternetPriority(iface: *mut IInternetPriority) -> *mut FileProtocol {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(FileProtocol, IInternetPriority_iface)) as *mut FileProtocol;
}

unsafe extern "system" fn FileProtocolUnk_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IUnknown(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolRoot), riid) {
        TRACE!("(%p)->(IID_IInternetProtocolRoot %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocol), riid) {
        TRACE!("(%p)->(IID_IInternetProtocol %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolEx), riid) {
        TRACE!("(%p)->(IID_IInternetProtocolEx %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetPriority), riid) {
        TRACE!("(%p)->(IID_IInternetPriority %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetPriority_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WARN!("not supported interface %s\n", debugstr_guid(riid as *const GUID));
    return E_NOINTERFACE;
}
unsafe extern "system" fn FileProtocolUnk_AddRef(mut iface: *mut IUnknown) -> ULONG {
    let mut This: *mut FileProtocol = impl_from_IUnknown(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn FileProtocolUnk_Release(iface: *mut IUnknown) -> ULONG {
    let mut This: *mut FileProtocol = impl_from_IUnknown(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        if (*This).file != INVALID_HANDLE_VALUE {
            CloseHandle((*This).file);
        }
        free(This as *mut core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn FileProtocol_QueryInterface(iface: *mut IInternetProtocolEx, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn FileProtocol_AddRef(iface: *mut IInternetProtocolEx) -> ULONG {
    let This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    return IUnknown_AddRef((*This).outer);
}
unsafe extern "system" fn FileProtocol_Release(iface: *mut IInternetProtocolEx) -> ULONG {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)\n", This);
    return IUnknown_Release((*This).outer);
}

unsafe extern "system" fn FileProtocol_Start(
    iface: *mut IInternetProtocolEx,
    szUrl: LPCWSTR,
    pOIProtSink: *mut IInternetProtocolSink,
    pOIBindInfo: *mut IInternetBindInfo,
    grfPI: DWORD,
    dwReserved: HANDLE_PTR,
) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p %p %08lx %Ix)\n", This, debugstr_w(szUrl as *const WCHAR), pOIProtSink, pOIBindInfo, grfPI, dwReserved);

    hres = CreateUri(
        szUrl,
        Uri_CREATE_FILE_USE_DOS_PATH as DWORD,
        0 as DWORD_PTR,
        core::ptr::addr_of_mut!(uri),
    );
    if hres < (0 as HRESULT) {
        return hres;
    }

    hres = IInternetProtocolEx_StartEx(
        core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface),
        uri,
        pOIProtSink,
        pOIBindInfo,
        grfPI,
        dwReserved as *mut HANDLE,
    );

    IUri_Release(uri);
    return hres;
}

unsafe extern "system" fn FileProtocol_Continue(
    iface: *mut IInternetProtocolEx,
    pProtocolData: *mut PROTOCOLDATA,
) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pProtocolData);
    return E_NOTIMPL;
}

unsafe extern "system" fn FileProtocol_Abort(
    iface: *mut IInternetProtocolEx,
    hrReason: HRESULT,
    dwOptions: DWORD,
) -> HRESULT {
    let This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    FIXME!("(%p)->(%08lx %08lx)\n", This, hrReason, dwOptions);
    return E_NOTIMPL;
}

unsafe extern "system" fn FileProtocol_Terminate(iface: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);

    TRACE!("(%p)->(%08lx)\n", This, dwOptions);

    return S_OK;
}

unsafe extern "system" fn FileProtocol_Suspend(iface: *mut IInternetProtocolEx) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn FileProtocol_Resume(iface: *mut IInternetProtocolEx) -> HRESULT {
    let This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn FileProtocol_Read(
    iface: *mut IInternetProtocolEx,
    pv: *mut core::ffi::c_void,
    cb: ULONG,
    pcbRead: *mut ULONG,
) -> HRESULT {
    let This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    let mut read: DWORD = 0;

    if !pcbRead.is_null() {
        *pcbRead = 0;
    }

    if (*This).file == INVALID_HANDLE_VALUE {
        return INET_E_DATA_NOT_AVAILABLE;
    }

    if ReadFile(
        (*This).file,
        pv,
        cb,
        core::ptr::addr_of_mut!(read),
        core::ptr::null_mut(),
    ) == 0
    {
        return INET_E_DOWNLOAD_FAILURE;
    }

    if !pcbRead.is_null() {
        *pcbRead = read;
    }

    return if cb == read { S_OK } else { S_FALSE };
}

unsafe extern "system" fn FileProtocol_Seek(iface: *mut IInternetProtocolEx, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    TRACE!("(%p)->(%ld %ld %p)\n", This, dlibMove.u.LowPart, dwOrigin, plibNewPosition);
    return E_NOTIMPL;
}
unsafe extern "system" fn FileProtocol_LockRequest(
    mut iface: *mut IInternetProtocolEx,
    mut dwOptions: DWORD,
) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)->(%08lx)\n", This, dwOptions);
    return S_OK;
}

unsafe extern "system" fn FileProtocol_UnlockRequest(iface: *mut IInternetProtocolEx) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);

    TRACE!("(%p)\n", This);

    return S_OK;
}

unsafe extern "C" fn report_result(
    protocol_sink: *mut IInternetProtocolSink,
    hres: HRESULT,
    res: DWORD,
) -> HRESULT {
    IInternetProtocolSink_ReportResult(protocol_sink, hres, res, core::ptr::null_mut());
    return hres;
}

unsafe extern "system" fn FileProtocol_StartEx(
    iface: *mut IInternetProtocolEx,
    pUri: *mut IUri,
    pOIProtSink: *mut IInternetProtocolSink,
    pOIBindInfo: *mut IInternetBindInfo,
    grfPI: DWORD,
    dwReserved: *mut HANDLE,
) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetProtocolEx(iface);
    let mut path: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut file_size: LARGE_INTEGER = core::mem::zeroed();
    let mut file_handle: HANDLE = core::ptr::null_mut();
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    let mut grfBINDF: DWORD = 0 as DWORD;
    let mut scheme: DWORD = 0;
    let mut size: DWORD = 0;
    let mut mime: LPWSTR = core::ptr::null_mut();
    let mut ext: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if pUri.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    scheme = 0 as DWORD;
    hres = IUri_GetScheme(pUri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 as HRESULT {
        return hres;
    }
    if scheme != URL_SCHEME_FILE as DWORD {
        return E_INVALIDARG as HRESULT;
    }

    memset(
        core::ptr::addr_of_mut!(bindinfo) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<BINDINFO>() as size_t,
    );
    bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;
    hres = IInternetBindInfo_GetBindInfo(
        pOIBindInfo,
        core::ptr::addr_of_mut!(grfBINDF),
        core::ptr::addr_of_mut!(bindinfo),
    );
    if hres < 0 as HRESULT {
        WARN!("GetBindInfo failed: %08lx\n", hres);
        return hres;
    }

    ReleaseBindInfo(core::ptr::addr_of_mut!(bindinfo));

    if (grfBINDF & (BINDF_FROMURLMON as DWORD)) == 0 {
        IInternetProtocolSink_ReportProgress(
            pOIProtSink,
            BINDSTATUS_DIRECTBIND as ULONG,
            core::ptr::null_mut(),
        );
    }

    if (*This).file != INVALID_HANDLE_VALUE as HANDLE {
        IInternetProtocolSink_ReportData(
            pOIProtSink,
            (BSCF_FIRSTDATANOTIFICATION | BSCF_LASTDATANOTIFICATION) as DWORD,
            (*This).size,
            (*This).size,
        );
        return S_OK as HRESULT;
    }

    IInternetProtocolSink_ReportProgress(
        pOIProtSink,
        BINDSTATUS_SENDINGREQUEST as ULONG,
        RUSTCONV_WSTR_96A296D224F2.as_ptr(),
    );

    size = 0 as DWORD;
    hres = CoInternetParseIUri(
        pUri,
        PARSE_PATH_FROM_URL as DWORD,
        0 as DWORD,
        path.as_mut_ptr() as LPWSTR,
        ARRAY_SIZE!(path) as DWORD,
        core::ptr::addr_of_mut!(size),
        0 as DWORD_PTR,
    );
    if hres < 0 as HRESULT {
        WARN!("CoInternetParseIUri failed: %08lx\n", hres);
        return report_result(pOIProtSink, hres, 0 as DWORD);
    }

    file_handle = CreateFileW(
        path.as_mut_ptr() as LPCWSTR,
        GENERIC_READ as DWORD,
        FILE_SHARE_READ as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if file_handle == INVALID_HANDLE_VALUE as HANDLE && {
        ptr = wcsrchr(path.as_mut_ptr(), '#' as i32 as wchar_t) as *mut WCHAR;
        !ptr.is_null()
    } {
        /* If path contains fragment part, try without it. */
        *ptr = 0 as WCHAR;
        file_handle = CreateFileW(
            path.as_mut_ptr() as LPCWSTR,
            GENERIC_READ as DWORD,
            FILE_SHARE_READ as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            core::ptr::null_mut(),
        );
    }
    if file_handle == INVALID_HANDLE_VALUE as HANDLE {
        return report_result(
            pOIProtSink,
            INET_E_RESOURCE_NOT_FOUND as HRESULT,
            GetLastError(),
        );
    }

    if GetFileSizeEx(file_handle, core::ptr::addr_of_mut!(file_size)) == 0 {
        CloseHandle(file_handle);
        return report_result(
            pOIProtSink,
            INET_E_RESOURCE_NOT_FOUND as HRESULT,
            GetLastError(),
        );
    }

    (*This).file = file_handle;
    (*This).size = file_size.u.LowPart as ULONG;
    IInternetProtocolSink_ReportProgress(
        pOIProtSink,
        BINDSTATUS_CACHEFILENAMEAVAILABLE as ULONG,
        path.as_mut_ptr() as LPCWSTR,
    );

    hres = IUri_GetExtension(pUri, core::ptr::addr_of_mut!(ext));
    if hres >= 0 as HRESULT {
        if hres == S_OK as HRESULT && *ext != 0 {
            ptr = wcschr(ext as *const wchar_t, '#' as i32 as wchar_t) as *mut WCHAR;
            if !ptr.is_null() {
                *ptr = 0 as WCHAR;
            }
            hres = find_mime_from_ext(ext as *const WCHAR, core::ptr::addr_of_mut!(mime));
            if hres >= 0 as HRESULT {
                IInternetProtocolSink_ReportProgress(
                    pOIProtSink,
                    (if (grfBINDF & (BINDF_FROMURLMON as DWORD)) != 0 {
                        BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE as ULONG
                    } else {
                        BINDSTATUS_MIMETYPEAVAILABLE as ULONG
                    }),
                    mime as LPCWSTR,
                );
                CoTaskMemFree(mime as LPVOID);
            }
        }
        SysFreeString(ext);
    }

    IInternetProtocolSink_ReportData(
        pOIProtSink,
        (BSCF_FIRSTDATANOTIFICATION | BSCF_LASTDATANOTIFICATION) as DWORD,
        (*This).size,
        (*This).size,
    );

    return report_result(
        pOIProtSink,
        S_OK as HRESULT,
        0 as DWORD,
    );
}

unsafe extern "system" fn FilePriority_QueryInterface(iface: *mut IInternetPriority, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn FilePriority_AddRef(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut FileProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_AddRef(&raw mut (*This).IInternetProtocolEx_iface);
}

unsafe extern "system" fn FilePriority_Release(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut FileProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn FilePriority_SetPriority(iface: *mut IInternetPriority, nPriority: LONG) -> HRESULT {
    let This: *mut FileProtocol = impl_from_IInternetPriority(iface);

    (*This).priority = nPriority;
    return S_OK;
}

unsafe extern "system" fn FilePriority_GetPriority(iface: *mut IInternetPriority, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut FileProtocol = impl_from_IInternetPriority(iface);

    *pnPriority = (*This).priority;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn FileProtocol_Construct(outer: *mut IUnknown, ppobj: *mut LPVOID) -> HRESULT {
    let mut ret: *mut FileProtocol = core::ptr::null_mut::<FileProtocol>();

    URLMON_LockModule();

    ret = malloc(core::mem::size_of::<FileProtocol>() as usize) as *mut FileProtocol;

    (*ret).IUnknown_inner.lpVtbl = &raw const FileProtocolUnkVtbl;
    (*ret).IInternetProtocolEx_iface.lpVtbl = &raw const FileProtocolExVtbl;
    (*ret).IInternetPriority_iface.lpVtbl = &raw const FilePriorityVtbl;
    (*ret).file = INVALID_HANDLE_VALUE;
    (*ret).priority = 0;
    (*ret).ref_ = 1;
    (*ret).outer = if !outer.is_null() {
        outer
    } else {
        &raw mut (*ret).IUnknown_inner
    };

    *ppobj = &raw mut (*ret).IUnknown_inner as LPVOID;
    return S_OK;
}

// COM vtable tables — generated from file.c by vtbl_gen.py
/// file.c:113 `static const IUnknownVtbl FileProtocolUnkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static FileProtocolUnkVtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(FileProtocolUnk_QueryInterface),
    AddRef: Some(FileProtocolUnk_AddRef),
    Release: Some(FileProtocolUnk_Release),
};

/// file.c:356 `static const IInternetProtocolExVtbl FileProtocolExVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static FileProtocolExVtbl: IInternetProtocolExVtbl = IInternetProtocolExVtbl {
    QueryInterface: Some(FileProtocol_QueryInterface),
    AddRef: Some(FileProtocol_AddRef),
    Release: Some(FileProtocol_Release),
    Start: Some(FileProtocol_Start),
    Continue: Some(FileProtocol_Continue),
    Abort: Some(FileProtocol_Abort),
    Terminate: Some(FileProtocol_Terminate),
    Suspend: Some(FileProtocol_Suspend),
    Resume: Some(FileProtocol_Resume),
    Read: Some(FileProtocol_Read),
    Seek: Some(FileProtocol_Seek),
    LockRequest: Some(FileProtocol_LockRequest),
    UnlockRequest: Some(FileProtocol_UnlockRequest),
    StartEx: Some(FileProtocol_StartEx),
};

/// file.c:412 `static const IInternetPriorityVtbl FilePriorityVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static FilePriorityVtbl: IInternetPriorityVtbl = IInternetPriorityVtbl {
    QueryInterface: Some(FilePriority_QueryInterface),
    AddRef: Some(FilePriority_AddRef),
    Release: Some(FilePriority_Release),
    SetPriority: Some(FilePriority_SetPriority),
    GetPriority: Some(FilePriority_GetPriority),
};
