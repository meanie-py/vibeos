use crate::itss::chm_lib::chm_close;
use crate::itss::chm_lib::chm_openW;
use crate::itss::chm_lib::chm_resolve_object;
use crate::itss::chm_lib::chm_retrieve_object;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B0F259C3F7B9: [u16; 3] = [0x003Au16, 0x003A, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct ITSProtocol {
    pub IUnknown_inner: IUnknown,
    pub IInternetProtocol_iface: IInternetProtocol,
    pub IInternetProtocolInfo_iface: IInternetProtocolInfo,

    pub ref_: LONG,
    pub outer: *mut IUnknown,

    pub offset: ULONG,
    pub chm_file: *mut chmFile,
    pub chm_object: chmUnitInfo,
}
pub type PITSProtocol = *mut ITSProtocol;

// WINE_DEFAULT_DEBUG_CHANNEL(itss)

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut ITSProtocol {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ITSProtocol, IUnknown_inner)) as *mut ITSProtocol;
}

unsafe extern "C" fn impl_from_IInternetProtocol(iface: *mut IInternetProtocol) -> *mut ITSProtocol {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ITSProtocol, IInternetProtocol_iface)) as *mut ITSProtocol;
}

unsafe extern "C" fn impl_from_IInternetProtocolInfo(
    mut iface: *mut IInternetProtocolInfo,
) -> *mut ITSProtocol {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(ITSProtocol, IInternetProtocolInfo_iface),
    ) as *mut ITSProtocol;
}

unsafe extern "C" fn release_chm(This: *mut ITSProtocol) {
    if !(*This).chm_file.is_null() {
        chm_close((*This).chm_file);
        (*This).chm_file = core::ptr::null_mut();
    }
    (*This).offset = 0;
}

unsafe extern "system" fn ITSProtocol_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IUnknown(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolRoot), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocolRoot %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocol), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocol %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolInfo), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocolInfo %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolInfo_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("not supported interface %s\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ITSProtocol_AddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut ITSProtocol = impl_from_IUnknown(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn ITSProtocol_Release(iface: *mut IUnknown) -> ULONG {
    let This: *mut ITSProtocol = impl_from_IUnknown(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        release_chm(This);
        HeapFree(GetProcessHeap(), 0, This as PVOID);
        ITSS_UnlockModule();
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn ITSInternetProtocol_QueryInterface(iface: *mut IInternetProtocol, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn ITSInternetProtocol_AddRef(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn ITSInternetProtocol_Release(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    return IUnknown_Release((*This).outer);
}

unsafe extern "C" fn skip_schema(url: LPCWSTR) -> LPCWSTR {
    static its_schema: [WCHAR; 5] = [0x0069u16, 0x0074, 0x0073, 0x003A, 0x0000];
    static msits_schema: [WCHAR; 8] = [0x006Du16, 0x0073, 0x002D, 0x0069, 0x0074, 0x0073, 0x003A, 0x0000];
    static mk_schema: [WCHAR; 15] = [
    0x006Du16, 0x006B, 0x003A, 0x0040, 0x004D, 0x0053, 0x0049, 0x0054, 0x0053, 0x0074,
    0x006F, 0x0072, 0x0065, 0x003A, 0x0000,
];

    if wcsnicmp(
        core::ptr::addr_of!(its_schema) as *const WCHAR,
        url as *const WCHAR,
        (ARRAY_SIZE!(its_schema) - 1) as usize,
    ) == 0
    {
        return url.offset((ARRAY_SIZE!(its_schema) - 1) as isize);
    }
    if wcsnicmp(
        core::ptr::addr_of!(msits_schema) as *const WCHAR,
        url as *const WCHAR,
        (ARRAY_SIZE!(msits_schema) - 1) as usize,
    ) == 0
    {
        return url.offset((ARRAY_SIZE!(msits_schema) - 1) as isize);
    }
    if wcsnicmp(
        core::ptr::addr_of!(mk_schema) as *const WCHAR,
        url as *const WCHAR,
        (ARRAY_SIZE!(mk_schema) - 1) as usize,
    ) == 0
    {
        return url.offset((ARRAY_SIZE!(mk_schema) - 1) as isize);
    }

    core::ptr::null()
}

unsafe extern "C" fn remove_dot_segments(mut path: *mut WCHAR) {
    let mut in_0: *const WCHAR = path;
    let mut out: *mut WCHAR = path;
    while 1 != 0 {
        /* Move the first path segment in the input buffer to the end of
         * the output buffer, and any subsequent characters up to, including
         * the next "/" character (if any) or the end of the input buffer.
         */
        while *in_0 as ::core::ffi::c_int != '/' as i32 {
            let fresh15 = in_0;
            in_0 = in_0.offset(1);
            let fresh16 = out;
            out = out.offset(1);
            *fresh16 = *fresh15;
            if *fresh16 == 0 {
                return;
            }
        }
        let fresh17 = in_0;
        in_0 = in_0.offset(1);
        let fresh18 = out;
        out = out.offset(1);
        *fresh18 = *fresh17;
        while *in_0 != 0 {
            if *in_0 as ::core::ffi::c_int != '.' as i32 {
                break;
            }
            /* Handle ending "/." */
            if *in_0.offset(1 as isize) == 0 {
                in_0 = in_0.offset(1);
                break;
            }
            /* Handle "/./" */
            else if *in_0.offset(1 as isize) as ::core::ffi::c_int
                == '/' as i32
            {
                in_0 = in_0.offset(2 as isize);
                continue;
            } else {
                /* If we don't have "/../" or ending "/.." */
                if *in_0.offset(1 as isize) as ::core::ffi::c_int
                    != '.' as i32
                    || *in_0.offset(2 as isize) as ::core::ffi::c_int != 0
                        && *in_0.offset(2 as isize) as ::core::ffi::c_int
                            != '/' as i32
                {
                    break;
                }
                in_0 = in_0.offset(
                    (if *in_0 as ::core::ffi::c_int != 0 {
                        3
                    } else {
                        2
                    }) as isize,
                );
                /* Find the slash preceding out pointer and move out pointer to it */
                if out > path.offset(1 as isize) && {
                    out = out.offset(-1);
                    *out as ::core::ffi::c_int == '/' as i32
                } {
                    out = out.offset(-1);
                }
                while out > path && {
                    out = out.offset(-1);
                    *out as ::core::ffi::c_int != '/' as i32
                } {}
                if *out as ::core::ffi::c_int == '/' as i32 {
                    out = out.offset(1);
                }
            }
        }
    }
}

unsafe extern "C" fn report_result(mut sink: *mut IInternetProtocolSink, mut hres: HRESULT) -> HRESULT {
    IInternetProtocolSink_ReportResult(sink, hres, 0, ::core::ptr::null::<WCHAR>());
    return hres;
}
unsafe extern "system" fn ITSProtocol_Start(iface: *mut IInternetProtocol, szUrl: LPCWSTR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    let mut bindf: DWORD = 0;
    let mut len: DWORD = 0;
    let mut file_name: LPWSTR = core::ptr::null_mut();
    let mut mime: LPWSTR = core::ptr::null_mut();
    let mut object_name: LPWSTR = core::ptr::null_mut();
    let mut p: LPWSTR = core::ptr::null_mut();
    let mut ptr: LPCWSTR = core::ptr::null();
    let mut chm_file: *mut chmFile = core::ptr::null_mut();
    let mut chm_object: chmUnitInfo = core::mem::zeroed();
    let mut res: i32 = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%s %p %p %08lx %Ix)\n", This, debugstr_w(szUrl), pOIProtSink, pOIBindInfo, grfPI, dwReserved);

    ptr = skip_schema(szUrl);
    if ptr.is_null() {
        return INET_E_USE_DEFAULT_PROTOCOLHANDLER;
    }

    memset(core::ptr::addr_of_mut!(bindinfo) as *mut core::ffi::c_void, 0, core::mem::size_of::<BINDINFO>() as size_t);
    bindinfo.cbSize = (core::mem::size_of::<BINDINFO>()) as _;
    hres = IInternetBindInfo_GetBindInfo(pOIBindInfo, core::ptr::addr_of_mut!(bindf), core::ptr::addr_of_mut!(bindinfo));
    if hres < 0 {
        WARN!("GetBindInfo failed: %08lx\n", hres);
        return hres;
    }

    ReleaseBindInfo(core::ptr::addr_of_mut!(bindinfo));

    len = (lstrlenW(ptr) + 3) as DWORD;
    file_name = HeapAlloc(GetProcessHeap(), 0, (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
    memcpy(file_name as *mut core::ffi::c_void, ptr as *const core::ffi::c_void, (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
    hres = UrlUnescapeW(file_name, core::ptr::null_mut(), core::ptr::addr_of_mut!(len), URL_UNESCAPE_INPLACE);
    if hres < 0 {
        WARN!("UrlUnescape failed: %08lx\n", hres);
        HeapFree(GetProcessHeap(), 0, file_name as PVOID);
        return hres;
    }

    p = wcsstr(file_name, RUSTCONV_WSTR_B0F259C3F7B9.as_ptr()) as LPWSTR;
    if p.is_null() {
        WARN!("invalid url\n");
        HeapFree(GetProcessHeap(), 0, file_name as PVOID);
        return report_result(pOIProtSink, STG_E_FILENOTFOUND);
    }

    *p = 0;
    chm_file = chm_openW(file_name as *const WCHAR);
    if chm_file.is_null() {
        WARN!("Could not open chm file\n");
        HeapFree(GetProcessHeap(), 0, file_name as PVOID);
        return report_result(pOIProtSink, STG_E_FILENOTFOUND);
    }

    object_name = p.offset(2 as isize);
    len = lstrlenW(object_name as LPCWSTR) as DWORD;

    if *object_name != '/' as WCHAR && *object_name != '\\' as WCHAR {
        memmove(object_name.offset(1 as isize) as *mut core::ffi::c_void, object_name as *const core::ffi::c_void, ((len + 1) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
        *object_name = '/' as WCHAR;
        len = len.wrapping_add(1);
    }

    if *object_name.offset(len.wrapping_sub(1) as isize) == '/' as WCHAR {
        len = len.wrapping_sub(1);
        *object_name.offset(len as isize) = 0;
    }

    p = object_name;
    while *p != 0 {
        if *p == '\\' as WCHAR {
            *p = '/' as WCHAR;
        }
        p = p.offset(1);
    }

    remove_dot_segments(object_name as *mut WCHAR);

    TRACE!("Resolving %s\n", debugstr_w(object_name as *const WCHAR));

    memset(core::ptr::addr_of_mut!(chm_object) as *mut core::ffi::c_void, 0, core::mem::size_of::<chmUnitInfo>() as size_t);
    res = chm_resolve_object(chm_file, object_name as *const WCHAR, core::ptr::addr_of_mut!(chm_object));
    if res != (CHM_RESOLVE_SUCCESS as i32) {
        WARN!("Could not resolve chm object\n");
        HeapFree(GetProcessHeap(), 0, file_name as PVOID);
        chm_close(chm_file);
        return report_result(pOIProtSink, STG_E_FILENOTFOUND);
    }

    IInternetProtocolSink_ReportProgress(pOIProtSink, BINDSTATUS_SENDINGREQUEST,
        wcsrchr(object_name as *const WCHAR, '/' as WCHAR).offset(1 as isize) as LPCWSTR);

    /* FIXME: Native doesn't use FindMimeFromData */
    hres = FindMimeFromData(core::ptr::null_mut::<IBindCtx>(), object_name as LPCWSTR, core::ptr::null_mut(), 0, core::ptr::null(), 0, core::ptr::addr_of_mut!(mime), 0);
    HeapFree(GetProcessHeap(), 0, file_name as PVOID);
    if hres >= 0 {
        IInternetProtocolSink_ReportProgress(pOIProtSink, BINDSTATUS_MIMETYPEAVAILABLE, mime as LPCWSTR);
        CoTaskMemFree(mime as LPVOID);
    }

    release_chm(This); /* Native leaks handle here */
    (*This).chm_file = chm_file;
    (*This).chm_object = chm_object;

    hres = IInternetProtocolSink_ReportData(pOIProtSink,
        (BSCF_FIRSTDATANOTIFICATION | BSCF_DATAFULLYAVAILABLE) as DWORD,
        chm_object.length as ULONG,
        chm_object.length as ULONG);
    if hres < 0 {
        WARN!("ReportData failed: %08lx\n", hres);
        release_chm(This);
        return report_result(pOIProtSink, hres);
    }

    hres = IInternetProtocolSink_ReportProgress(pOIProtSink, BINDSTATUS_BEGINDOWNLOADDATA, core::ptr::null::<WCHAR>());

    return report_result(pOIProtSink, hres);
}

unsafe extern "system" fn ITSProtocol_Continue(
    iface: *mut IInternetProtocol,
    pProtocolData: *mut PROTOCOLDATA,
) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITSProtocol_Abort(iface: *mut IInternetProtocol, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT {
    let This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    WINE_FIXME!("(%p)->(%08lx %08lx)\n", This, hrReason, dwOptions);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITSProtocol_Terminate(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    let _ = dwOptions;
    let _ = This;

    return S_OK;
}

unsafe extern "system" fn ITSProtocol_Suspend(iface: *mut IInternetProtocol) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITSProtocol_Resume(iface: *mut IInternetProtocol) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITSProtocol_Read(
    mut iface: *mut IInternetProtocol,
    mut pv: *mut ::core::ffi::c_void,
    mut cb: ULONG,
    mut pcbRead: *mut ULONG,
) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    TRACE!("(%p)->(%p %lu %p)\n", This, pv, cb, pcbRead);
    if (*This).chm_file.is_null() {
        return INET_E_DATA_NOT_AVAILABLE;
    }
    *pcbRead = chm_retrieve_object(
        (*This).chm_file,
        &raw mut (*This).chm_object,
        pv as *mut ::core::ffi::c_uchar,
        (*This).offset as LONGUINT64,
        cb as LONGINT64,
    ) as ULONG;
    (*This).offset = (*This).offset.wrapping_add(*pcbRead);
    return if *pcbRead != 0 { S_OK } else { S_FALSE };
}
unsafe extern "system" fn ITSProtocol_Seek(
    mut iface: *mut IInternetProtocol,
    mut dlibMove: LARGE_INTEGER,
    mut dwOrigin: DWORD,
    mut plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    WINE_FIXME!("(%p)->(%ld %ld %p)\n", This, dlibMove.u.LowPart, dwOrigin, plibNewPosition);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITSProtocol_LockRequest(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    TRACE!("(%p)->(%08lx)\n", This, dwOptions);
    return S_OK;
}

unsafe extern "system" fn ITSProtocol_UnlockRequest(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut ITSProtocol = impl_from_IInternetProtocol(iface);
    let _ = This;
    return S_OK;
}

unsafe extern "system" fn ITSProtocolInfo_QueryInterface(
    iface: *mut IInternetProtocolInfo,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);
    return IInternetProtocol_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocol_iface), riid, ppv);
}
unsafe extern "system" fn ITSProtocolInfo_AddRef(mut iface: *mut IInternetProtocolInfo) -> ULONG {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);
    return IInternetProtocol_AddRef(&raw mut (*This).IInternetProtocol_iface);
}

unsafe extern "system" fn ITSProtocolInfo_Release(iface: *mut IInternetProtocolInfo) -> ULONG {
    let This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);
    return IInternetProtocol_Release(core::ptr::addr_of_mut!((*This).IInternetProtocol_iface));
}

unsafe extern "system" fn ITSProtocolInfo_ParseUrl(iface: *mut IInternetProtocolInfo, pwzUrl: LPCWSTR, ParseAction: PARSEACTION, dwParseFlags: DWORD, pwzResult: LPWSTR, cchResult: DWORD, pcchResult: *mut DWORD, dwReserved: DWORD) -> HRESULT {
    #[allow(unused_variables)]
    let This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);

    match ParseAction {
        PARSE_CANONICALIZE => {
            FIXME!("PARSE_CANONICALIZE\n");
            return E_NOTIMPL;
        }
        PARSE_SECURITY_URL => {
            FIXME!("PARSE_SECURITY_URL\n");
            return E_NOTIMPL;
        }
        _ => {
            return INET_E_DEFAULT_ACTION;
        }
    }

    #[allow(unreachable_code)]
    return S_OK;
}

unsafe extern "system" fn ITSProtocolInfo_CombineUrl(
    iface: *mut IInternetProtocolInfo,
    pwzBaseUrl: LPCWSTR,
    pwzRelativeUrl: LPCWSTR,
    dwCombineFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);
    let mut base_end: LPCWSTR = core::ptr::null();
    let mut ptr: LPCWSTR = core::ptr::null();
    let mut rel_len: DWORD = 0;

    base_end = wcsstr(pwzBaseUrl, RUSTCONV_WSTR_B0F259C3F7B9.as_ptr()) as LPCWSTR;
    if base_end.is_null() {
        return 0x80041001u32 as HRESULT;
    }
    base_end = base_end.offset(2 as isize);

    if skip_schema(pwzBaseUrl).is_null() {
        return INET_E_USE_DEFAULT_PROTOCOLHANDLER;
    }

    if !wcschr(pwzRelativeUrl, ':' as u16).is_null() {
        return STG_E_INVALIDNAME;
    }

    if *pwzRelativeUrl.offset(0 as isize) == '#' as u16 {
        base_end = base_end.offset(lstrlenW(base_end) as isize);
    } else if *pwzRelativeUrl.offset(0 as isize) != '/' as u16 {
        ptr = wcsrchr(base_end, '/' as u16) as LPCWSTR;
        if !ptr.is_null() {
            base_end = ptr.offset(1 as isize);
        } else {
            base_end = base_end.offset(lstrlenW(base_end) as isize);
        }
    }

    rel_len = (lstrlenW(pwzRelativeUrl) + 1) as DWORD;

    *pcchResult = rel_len.wrapping_add(base_end.offset_from(pwzBaseUrl) as DWORD);

    if *pcchResult > cchResult {
        return E_OUTOFMEMORY;
    }

    memcpy(
        pwzResult as *mut core::ffi::c_void,
        pwzBaseUrl as *const core::ffi::c_void,
        (base_end.offset_from(pwzBaseUrl) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    lstrcpyW(
        pwzResult.offset(base_end.offset_from(pwzBaseUrl) as isize),
        pwzRelativeUrl,
    );

    return S_OK;
}
unsafe extern "system" fn ITSProtocolInfo_CompareUrl(
    mut iface: *mut IInternetProtocolInfo,
    mut pwzUrl1: LPCWSTR,
    mut pwzUrl2: LPCWSTR,
    mut dwCompareFlags: DWORD,
) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);
    WINE_FIXME!("%p)->(%s %s %08lx)\n", This, debugstr_w(pwzUrl1 as *const WCHAR), debugstr_w(pwzUrl2 as *const WCHAR), dwCompareFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITSProtocolInfo_QueryInfo(
    mut iface: *mut IInternetProtocolInfo,
    mut pwzUrl: LPCWSTR,
    mut QueryOption: QUERYOPTION,
    mut dwQueryFlags: DWORD,
    mut pBuffer: LPVOID,
    mut cbBuffer: DWORD,
    mut pcbBuf: *mut DWORD,
    mut dwReserved: DWORD,
) -> HRESULT {
    let mut This: *mut ITSProtocol = impl_from_IInternetProtocolInfo(iface);
    WINE_FIXME!("(%p)->(%s %08x %08lx %p %ld %p %ld)\n", This, debugstr_w(pwzUrl as *const WCHAR), QueryOption as ::core::ffi::c_uint, dwQueryFlags, pBuffer, cbBuffer, pcbBuf, dwReserved);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn ITSProtocol_create(outer: *mut IUnknown, ppv: *mut LPVOID) -> HRESULT {
    let mut ret: *mut ITSProtocol = core::ptr::null_mut();

    ITSS_LockModule();

    ret = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<ITSProtocol>() as SIZE_T,
    ) as *mut ITSProtocol;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IUnknown_inner.lpVtbl = &raw const ITSProtocolUnkVtbl;
    (*ret).IInternetProtocol_iface.lpVtbl = &raw const ITSProtocolVtbl;
    (*ret).IInternetProtocolInfo_iface.lpVtbl = &raw const ITSProtocolInfoVtbl;
    (*ret).ref_ = 1 as LONG;
    (*ret).outer = if !outer.is_null() {
        outer
    } else {
        &raw mut (*ret).IUnknown_inner
    };

    *ppv = &raw mut (*ret).IUnknown_inner as *mut ::core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from protocol.c by vtbl_gen.py
/// protocol.c:125 `static const IUnknownVtbl ITSProtocolUnkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ITSProtocolUnkVtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(ITSProtocol_QueryInterface),
    AddRef: Some(ITSProtocol_AddRef),
    Release: Some(ITSProtocol_Release),
};

/// protocol.c:415 `static const IInternetProtocolVtbl ITSProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ITSProtocolVtbl: IInternetProtocolVtbl = IInternetProtocolVtbl {
    QueryInterface: Some(ITSInternetProtocol_QueryInterface),
    AddRef: Some(ITSInternetProtocol_AddRef),
    Release: Some(ITSInternetProtocol_Release),
    Start: Some(ITSProtocol_Start),
    Continue: Some(ITSProtocol_Continue),
    Abort: Some(ITSProtocol_Abort),
    Terminate: Some(ITSProtocol_Terminate),
    Suspend: Some(ITSProtocol_Suspend),
    Resume: Some(ITSProtocol_Resume),
    Read: Some(ITSProtocol_Read),
    Seek: Some(ITSProtocol_Seek),
    LockRequest: Some(ITSProtocol_LockRequest),
    UnlockRequest: Some(ITSProtocol_UnlockRequest),
};

/// protocol.c:537 `static const IInternetProtocolInfoVtbl ITSProtocolInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ITSProtocolInfoVtbl: IInternetProtocolInfoVtbl = IInternetProtocolInfoVtbl {
    QueryInterface: Some(ITSProtocolInfo_QueryInterface),
    AddRef: Some(ITSProtocolInfo_AddRef),
    Release: Some(ITSProtocolInfo_Release),
    ParseUrl: Some(ITSProtocolInfo_ParseUrl),
    CombineUrl: Some(ITSProtocolInfo_CombineUrl),
    CompareUrl: Some(ITSProtocolInfo_CompareUrl),
    QueryInfo: Some(ITSProtocolInfo_QueryInfo),
};
