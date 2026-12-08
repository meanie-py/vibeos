use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut AboutProtocolFactory: ProtocolFactory = unsafe {
    ProtocolFactory {
        IInternetProtocolInfo_iface: IInternetProtocolInfo {
            lpVtbl: &raw const AboutProtocolInfoVtbl,
        },
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const AboutProtocolFactoryVtbl,
        },
    }
};

static mut ResProtocolFactory: ProtocolFactory = unsafe {
    ProtocolFactory {
        IInternetProtocolInfo_iface: IInternetProtocolInfo {
            lpVtbl: &raw const ResProtocolInfoVtbl,
        },
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ResProtocolFactoryVtbl,
        },
    }
};

static mut JSProtocolFactory: ProtocolFactory = unsafe {
    ProtocolFactory {
        IInternetProtocolInfo_iface: IInternetProtocolInfo {
            lpVtbl: &raw const JSProtocolInfoVtbl,
        },
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const JSProtocolFactoryVtbl,
        },
    }
};

#[repr(C)]
pub struct ProtocolFactory {
    pub IInternetProtocolInfo_iface: IInternetProtocolInfo,
    pub IClassFactory_iface: IClassFactory,
}
pub type PProtocolFactory = *mut ProtocolFactory;

#[repr(C)]
pub struct AboutProtocol {
    pub IInternetProtocol_iface: IInternetProtocol,
    pub ref_: LONG,
    pub data: *mut BYTE,
    pub data_len: ULONG,
    pub cur: ULONG,
    pub pUnkOuter: *mut IUnknown,
}
pub type PAboutProtocol = *mut AboutProtocol;

#[repr(C)]
pub struct ResProtocol {
    pub IInternetProtocol_iface: IInternetProtocol,
    pub ref_: LONG,
    pub data: *mut BYTE,
    pub data_len: ULONG,
    pub cur: ULONG,
    pub pUnkOuter: *mut IUnknown,
}
pub type PResProtocol = *mut ResProtocol;

#[allow(non_upper_case_globals)]
static WSZ_RES: [u16; 6] = [0x0072u16, 0x0065, 0x0073, 0x003A, 0x002F, 0x002F];
unsafe extern "C" fn impl_from_IInternetProtocolInfo(iface: *mut IInternetProtocolInfo) -> *mut ProtocolFactory {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ProtocolFactory, IInternetProtocolInfo_iface)) as *mut ProtocolFactory
}

unsafe extern "system" fn InternetProtocolInfo_QueryInterface(iface: *mut IInternetProtocolInfo, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ProtocolFactory = impl_from_IInternetProtocolInfo(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolInfo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IInternetProtocolInfo, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolInfo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IClassFactory, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IClassFactory_iface) as *mut core::ffi::c_void;
    }

    if (*ppv).is_null() {
        WARN!(b"unknown interface %s\n\0".as_ptr() as PCHAR, debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IInternetProtocolInfo_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn InternetProtocolInfo_AddRef(
    iface: *mut IInternetProtocolInfo,
) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}
unsafe extern "system" fn InternetProtocolInfo_Release(
    iface: *mut IInternetProtocolInfo,
) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}
unsafe extern "system" fn InternetProtocolInfo_CombineUrl(
    iface: *mut IInternetProtocolInfo,
    pwzBaseUrl: LPCWSTR,
    pwzRelativeUrl: LPCWSTR,
    dwCombineFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    // TRACE("%p)->(%s %s %08x %p %d %p %d)\n", iface, debugstr_w(pwzBaseUrl), debugstr_w(pwzRelativeUrl), dwCombineFlags, pwzResult, cchResult, pcchResult, dwReserved);
    INET_E_USE_DEFAULT_PROTOCOLHANDLER
}
unsafe extern "system" fn InternetProtocolInfo_CompareUrl(
    iface: *mut IInternetProtocolInfo,
    pwzUrl1: LPCWSTR,
    pwzUrl2: LPCWSTR,
    dwCompareFlags: DWORD,
) -> HRESULT {
    // TRACE("%p)->(%s %s %08x)\n", iface, debugstr_w(pwzUrl1), debugstr_w(pwzUrl2), dwCompareFlags);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut ProtocolFactory {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ProtocolFactory, IClassFactory_iface)) as *mut ProtocolFactory
}
unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ProtocolFactory = impl_from_IClassFactory(iface);
    return IInternetProtocolInfo_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolInfo_iface), riid, ppv);
}

unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    let This: *mut ProtocolFactory = impl_from_IClassFactory(iface);
    return IInternetProtocolInfo_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolInfo_iface));
}

unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    let This: *mut ProtocolFactory = impl_from_IClassFactory(iface);
    return IInternetProtocolInfo_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolInfo_iface));
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, dolock);
    S_OK
}
unsafe extern "C" fn AboutProtocol_from_IInternetProtocol(iface: *mut IInternetProtocol) -> *mut AboutProtocol {
    let offset = core::ptr::addr_of_mut!((*core::ptr::null_mut::<AboutProtocol>()).IInternetProtocol_iface) as usize;
    (iface as usize).wrapping_sub(offset) as *mut AboutProtocol
}

unsafe extern "system" fn AboutProtocol_QueryInterface(iface: *mut IInternetProtocol, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/protocol.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"AboutProtocol_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                147 as ::core::ffi::c_int,
                b"(%p)->(IID_IUnknown %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                iface,
                ppv,
            );
        }
        if !(*This).pUnkOuter.is_null() {
            return IUnknown_QueryInterface((*This).pUnkOuter, riid, ppv);
        }
        *ppv = &raw mut (*This).IInternetProtocol_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IInternetProtocolRoot, riid) {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/protocol.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"AboutProtocol_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                152 as ::core::ffi::c_int,
                b"(%p)->(IID_IInternetProtocolRoot %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                iface,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IInternetProtocol_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IInternetProtocol, riid) {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/protocol.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"AboutProtocol_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                155 as ::core::ffi::c_int,
                b"(%p)->(IID_IInternetProtocol %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                iface,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IInternetProtocol_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IServiceProvider, riid) {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
            let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_2: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_2,
                __dbch_2,
                b"dll/win32/mshtml/protocol.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"AboutProtocol_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                158 as ::core::ffi::c_int,
                b"IServiceProvider is not implemented\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_NOINTERFACE;
    }

    if (*ppv).is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
            let __dbch_3: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_3: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_3,
                __dbch_3,
                b"dll/win32/mshtml/protocol.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"AboutProtocol_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                163 as ::core::ffi::c_int,
                b"unknown interface %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debugstr_guid(riid as *const _GUID),
            );
        }
        return E_NOINTERFACE;
    }

    IInternetProtocol_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn AboutProtocol_AddRef(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    if !(*This).pUnkOuter.is_null() {
        IUnknown_AddRef((*This).pUnkOuter)
    } else {
        ref_
    }
}

unsafe extern "system" fn AboutProtocol_Release(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let pUnkOuter: *mut IUnknown = (*This).pUnkOuter;
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;

    if ref_ == 0 {
        heap_free((*This).data as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    if !pUnkOuter.is_null() {
        IUnknown_Release(pUnkOuter)
    } else {
        ref_
    }
}

unsafe extern "system" fn AboutProtocol_Start(iface: *mut IInternetProtocol, szUrl: LPCWSTR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT {
    let mut This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    let mut grfBINDF: DWORD = 0;
    let mut text: LPCWSTR = core::ptr::null();
    let mut data_len: DWORD;
    let mut data: *mut BYTE;
    let mut hres: HRESULT;

    static html_begin: [u16; 8] = [0xFEFFu16, 0x003C, 0x0048, 0x0054, 0x004D, 0x004C, 0x003E, 0x0000];
    static html_end: [u16; 8] = [0x003Cu16, 0x002F, 0x0048, 0x0054, 0x004D, 0x004C, 0x003E, 0x0000];
    static wszBlank: [u16; 6] = [0x0062u16, 0x006C, 0x0061, 0x006E, 0x006B, 0x0000];
    static wszAbout: [u16; 6] = [0x0061u16, 0x0062, 0x006F, 0x0075, 0x0074, 0x003A];
    static wszTextHtml: [u16; 10] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0068, 0x0074, 0x006D, 0x006C, 0x0000];

    memset(&mut bindinfo as *mut BINDINFO as *mut core::ffi::c_void, 0, core::mem::size_of::<BINDINFO>() as size_t);
    bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;
    hres = IInternetBindInfo_GetBindInfo(pOIBindInfo, &mut grfBINDF, &mut bindinfo);
    if hres < 0 {
        return hres;
    }
    ReleaseBindInfo(&mut bindinfo);

    if (strlenW(szUrl) as usize) >= (core::mem::size_of::<[u16; 6]>() / core::mem::size_of::<u16>())
        && memcmp(wszAbout.as_ptr() as *const core::ffi::c_void, szUrl as *const core::ffi::c_void, core::mem::size_of::<[u16; 6]>() as size_t) == 0
    {
        text = szUrl.add(core::mem::size_of::<[u16; 6]>() / core::mem::size_of::<u16>());
        if strcmpW(wszBlank.as_ptr(), text) == 0 {
            text = core::ptr::null();
        }
    }

    data_len = (core::mem::size_of::<[u16; 8]>() + core::mem::size_of::<[u16; 8]>() - core::mem::size_of::<u16>()
        + (if !text.is_null() {
            (strlenW(text) as usize) * core::mem::size_of::<u16>()
        } else {
            0
        })) as DWORD;
    data = heap_alloc(data_len as size_t) as *mut BYTE;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }

    heap_free((*This).data as *mut core::ffi::c_void);
    (*This).data = data;
    (*This).data_len = data_len as ULONG;

    memcpy((*This).data as *mut core::ffi::c_void, html_begin.as_ptr() as *const core::ffi::c_void, core::mem::size_of::<[u16; 8]>() as size_t);
    if !text.is_null() {
        strcatW((*This).data as LPWSTR, text);
    }
    strcatW((*This).data as LPWSTR, html_end.as_ptr());

    (*This).cur = 0;

    IInternetProtocolSink_ReportProgress(pOIProtSink, BINDSTATUS_MIMETYPEAVAILABLE, wszTextHtml.as_ptr());

    IInternetProtocolSink_ReportData(pOIProtSink,
        BSCF_FIRSTDATANOTIFICATION | BSCF_LASTDATANOTIFICATION | BSCF_DATAFULLYAVAILABLE,
        (*This).data_len, (*This).data_len);

    IInternetProtocolSink_ReportResult(pOIProtSink, S_OK, 0, core::ptr::null());

    return S_OK;
}

unsafe extern "system" fn AboutProtocol_Continue(iface: *mut IInternetProtocol, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn AboutProtocol_Abort(iface: *mut IInternetProtocol, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let _ = (This, hrReason, dwOptions);
    E_NOTIMPL
}

unsafe extern "system" fn AboutProtocol_Terminate(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let _ = This;
    let _ = dwOptions;
    return S_OK;
}
unsafe extern "system" fn AboutProtocol_Suspend(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn AboutProtocol_Resume(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn AboutProtocol_Read(iface: *mut IInternetProtocol, pv: *mut core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);

    if (*This).data.is_null() {
        return E_FAIL;
    }

    *pcbRead = if cb > (*This).data_len.wrapping_sub((*This).cur) {
        (*This).data_len.wrapping_sub((*This).cur)
    } else {
        cb
    };

    if *pcbRead == 0 {
        return S_FALSE;
    }

    memcpy(pv, (*This).data.add((*This).cur as usize) as *const core::ffi::c_void, *pcbRead as usize);
    (*This).cur = (*This).cur.wrapping_add(*pcbRead);

    return S_OK;
}

unsafe extern "system" fn AboutProtocol_Seek(iface: *mut IInternetProtocol, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let _ = (dlibMove, dwOrigin, plibNewPosition, This);
    return E_NOTIMPL;
}

unsafe extern "system" fn AboutProtocol_LockRequest(iface: *mut IInternetProtocol, dwOptions: u32) -> HRESULT {
    let This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    let _ = This;
    let _ = dwOptions;
    return S_OK;
}
unsafe extern "system" fn AboutProtocol_UnlockRequest(iface: *mut IInternetProtocol) -> HRESULT {
    let _This: *mut AboutProtocol = AboutProtocol_from_IInternetProtocol(iface);
    S_OK
}
unsafe extern "system" fn AboutProtocolFactory_CreateInstance(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut ret: *mut AboutProtocol;
    let mut hres: HRESULT = S_OK;

    ret = heap_alloc(core::mem::size_of::<AboutProtocol>() as size_t) as *mut AboutProtocol;
    (*ret).IInternetProtocol_iface.lpVtbl = &raw const AboutProtocolVtbl;
    (*ret).ref_ = 0;

    (*ret).data = core::ptr::null_mut();
    (*ret).data_len = 0;
    (*ret).cur = 0;
    (*ret).pUnkOuter = pUnkOuter;

    if !pUnkOuter.is_null() {
        (*ret).ref_ = 1;
        if IsEqualGUID(&IID_IUnknown, riid) != 0 {
            *ppv = core::ptr::addr_of_mut!((*ret).IInternetProtocol_iface) as *mut core::ffi::c_void;
        } else {
            hres = E_INVALIDARG;
        }
    } else {
        hres = IInternetProtocol_QueryInterface(core::ptr::addr_of_mut!((*ret).IInternetProtocol_iface), riid, ppv);
    }

    if hres < 0 {
        heap_free(ret as *mut core::ffi::c_void);
    }

    hres
}

unsafe extern "system" fn AboutProtocolInfo_ParseUrl(
    iface: *mut IInternetProtocolInfo,
    pwzUrl: LPCWSTR,
    ParseAction: PARSEACTION,
    dwParseFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    if ParseAction as ::core::ffi::c_uint == PARSE_SECURITY_URL as ::core::ffi::c_uint {
        let len: ::core::ffi::c_uint = (strlenW(pwzUrl) + 1) as ::core::ffi::c_uint;

        *pcchResult = len as DWORD;
        if len > cchResult {
            return S_FALSE;
        }

        memcpy(
            pwzResult as *mut ::core::ffi::c_void,
            pwzUrl as *const ::core::ffi::c_void,
            (len as usize) * ::core::mem::size_of::<WCHAR>(),
        );
        return S_OK;
    }

    if ParseAction as ::core::ffi::c_uint == PARSE_DOMAIN as ::core::ffi::c_uint {
        if pcchResult.is_null() {
            return E_POINTER;
        }

        if !pwzUrl.is_null() {
            *pcchResult = (strlenW(pwzUrl) + 1) as DWORD;
        } else {
            *pcchResult = 1 as DWORD;
        }
        return E_FAIL;
    }

    INET_E_DEFAULT_ACTION
}

unsafe extern "system" fn AboutProtocolInfo_QueryInfo(
    iface: *mut IInternetProtocolInfo,
    pwzUrl: LPCWSTR,
    QueryOption: QUERYOPTION,
    dwQueryFlags: DWORD,
    pBuffer: LPVOID,
    cbBuffer: DWORD,
    pcbBuf: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/protocol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"AboutProtocolInfo_QueryInfo\0" as *const u8 as *const ::core::ffi::c_char,
            434 as ::core::ffi::c_int,
            b"%p)->(%s %08x %08x %p %d %p %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            debugstr_w(pwzUrl as *const WCHAR),
            QueryOption as ::core::ffi::c_uint,
            dwQueryFlags,
            pBuffer,
            cbBuffer,
            pcbBuf,
            dwReserved,
        );
    }

    match QueryOption {
        QUERY_CAN_NAVIGATE => return INET_E_USE_DEFAULT_PROTOCOLHANDLER,
        QUERY_USES_NETWORK => {
            if pBuffer.is_null() || (cbBuffer as usize) < core::mem::size_of::<DWORD>() {
                return E_FAIL;
            }
            *(pBuffer as *mut DWORD) = 0;
            if !pcbBuf.is_null() {
                *pcbBuf = core::mem::size_of::<DWORD>() as DWORD;
            }
        }
        QUERY_IS_CACHED => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    451 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_IS_CACHED\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        QUERY_IS_INSTALLEDENTRY => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    454 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_IS_INSTALLEDENTRY\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        QUERY_IS_CACHED_OR_MAPPED => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_2: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_2,
                    __dbch_2,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    457 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_IS_CACHED_OR_MAPPED\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        QUERY_IS_SECURE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_3: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_3: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_3,
                    __dbch_3,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    460 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_IS_SECURE\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        QUERY_IS_SAFE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_4: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_4: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_4,
                    __dbch_4,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    463 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_IS_SAFE\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        QUERY_USES_HISTORYFOLDER => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_5: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_5: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_5,
                    __dbch_5,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    466 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_USES_HISTORYFOLDER\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_FAIL;
        }
        QUERY_IS_CACHED_AND_USABLE_OFFLINE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_6: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_6: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_6,
                    __dbch_6,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"AboutProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    469 as ::core::ffi::c_int,
                    b"Unsupported option QUERY_IS_CACHED_AND_USABLE_OFFLINE\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        _ => return E_FAIL,
    }
    return S_OK;
}
unsafe extern "C" fn ResProtocol_from_IInternetProtocol(iface: *mut IInternetProtocol) -> *mut ResProtocol {
    (iface as *mut u8).sub(core::mem::offset_of!(ResProtocol, IInternetProtocol_iface)) as *mut ResProtocol
}

unsafe extern "system" fn ResProtocol_QueryInterface(iface: *mut IInternetProtocol, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        if !(*This).pUnkOuter.is_null() {
            return IUnknown_QueryInterface((*This).pUnkOuter, &raw const IID_IUnknown, ppv);
        }
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IInternetProtocolRoot, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IInternetProtocol, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IServiceProvider, riid) != 0 {
        return E_NOINTERFACE;
    }

    if (*ppv).is_null() {
        return E_NOINTERFACE;
    }

    IInternetProtocol_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn ResProtocol_AddRef(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    return if !(*This).pUnkOuter.is_null() {
        IUnknown_AddRef((*This).pUnkOuter)
    } else {
        ref_
    };
}
unsafe extern "system" fn ResProtocol_Release(iface: *mut IInternetProtocol) -> ULONG {
    let This = iface as *mut ResProtocol;
    let pUnkOuter = (*This).pUnkOuter;
    let ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        heap_free((*This).data as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    if !pUnkOuter.is_null() {
        IUnknown_Release(pUnkOuter)
    } else {
        ref_
    }
}

unsafe extern "system" fn ResProtocol_Start(
    iface: *mut IInternetProtocol,
    szUrl: LPCWSTR,
    pOIProtSink: *mut IInternetProtocolSink,
    pOIBindInfo: *mut IInternetBindInfo,
    grfPI: DWORD,
    dwReserved: HANDLE_PTR,
) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let mut url_dll: *mut WCHAR = core::ptr::null_mut();
    let mut url_file: *mut WCHAR = core::ptr::null_mut();
    let mut url: *mut WCHAR = core::ptr::null_mut();
    let mut mime: *mut WCHAR = core::ptr::null_mut();
    let mut res_type: *mut WCHAR = RT_HTML as *mut WCHAR;
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut grfBINDF: DWORD = 0;
    let mut len: DWORD = 0;
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    let mut hdll: HMODULE = core::ptr::null_mut();
    let mut src: HRSRC = core::ptr::null_mut();
    let mut hres: HRESULT;

    memset(
        &raw mut bindinfo as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<BINDINFO>() as size_t,
    );
    bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;
    hres = IInternetBindInfo_GetBindInfo(pOIBindInfo, &raw mut grfBINDF, &raw mut bindinfo);
    if hres < 0 {
        return hres;
    }
    ReleaseBindInfo(&raw mut bindinfo);

    len = strlenW(szUrl) + 16;
    url = heap_alloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    hres = CoInternetParseUrl(
        szUrl,
        PARSE_ENCODE,
        0,
        url,
        len,
        &raw mut len,
        0,
    );
    if hres < 0 {
        WARN!(b"CoInternetParseUrl failed: %08x\n\0".as_ptr() as PCHAR, hres);
        heap_free(url as *mut core::ffi::c_void);
        IInternetProtocolSink_ReportResult(pOIProtSink, hres, 0, core::ptr::null_mut());
        return hres;
    }

    if (len as usize)
        < (core::mem::size_of::<[WCHAR; 6]>() / core::mem::size_of_val(&WSZ_RES[0 as usize]))
        || memcmp(
            url as *const core::ffi::c_void,
            &raw const WSZ_RES as *const WCHAR as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 6]>() as size_t,
        ) != 0
    {
        WARN!(b"Wrong protocol of url: %s\n\0".as_ptr() as PCHAR, debugstr_w(url));
        IInternetProtocolSink_ReportResult(pOIProtSink, E_INVALIDARG, 0, core::ptr::null_mut());
        heap_free(url as *mut core::ffi::c_void);
        return E_INVALIDARG;
    }

    url_dll = url.offset(
        (core::mem::size_of::<[WCHAR; 6]>() / core::mem::size_of_val(&WSZ_RES[0 as usize])) as isize,
    );
    res_type = strchrW(url_dll, '/' as WCHAR);
    if res_type.is_null() {
        WARN!(b"wrong url: %s\n\0".as_ptr() as PCHAR, debugstr_w(url));
        IInternetProtocolSink_ReportResult(pOIProtSink, MK_E_SYNTAX, 0, core::ptr::null_mut());
        heap_free(url as *mut core::ffi::c_void);
        return MK_E_SYNTAX;
    }

    let fresh15 = res_type;
    res_type = res_type.offset(1);
    *fresh15 = 0;
    url_file = strchrW(res_type, '/' as WCHAR);
    if !url_file.is_null() {
        let fresh16 = url_file;
        url_file = url_file.offset(1);
        *fresh16 = 0;
    } else {
        url_file = res_type;
        res_type = RT_HTML as *mut WCHAR;
    }

    /* Ignore query and hash parts. */
    ptr = strchrW(url_file, '?' as WCHAR);
    if !ptr.is_null() {
        *ptr = 0;
    }
    if *url_file != 0 && {
        ptr = strchrW(url_file.offset(1 as isize), '#' as WCHAR);
        !ptr.is_null()
    } {
        *ptr = 0;
    }

    hdll = LoadLibraryExW(url_dll, core::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE) as HMODULE;
    if hdll.is_null() {
        WARN!(b"Could not open dll: %s\n\0".as_ptr() as PCHAR, debugstr_w(url_dll));
        IInternetProtocolSink_ReportResult(
            pOIProtSink,
            HRESULT_FROM_WIN32(GetLastError()),
            0,
            core::ptr::null_mut(),
        );
        heap_free(url as *mut core::ffi::c_void);
        return HRESULT_FROM_WIN32(GetLastError());
    }

    src = FindResourceW(hdll, url_file, res_type);
    if src.is_null() {
        let mut endpoint: LPWSTR = core::ptr::null_mut();
        let file_id: DWORD = strtolW(url_file, &raw mut endpoint, 10);
        if endpoint == url_file.offset(strlenW(url_file) as isize) {
            src = FindResourceW(hdll, MAKEINTRESOURCEW(file_id), res_type);
        }

        if src.is_null() {
            WARN!(b"Could not find resource\n\0".as_ptr() as PCHAR);
            IInternetProtocolSink_ReportResult(
                pOIProtSink,
                HRESULT_FROM_WIN32(GetLastError()),
                0,
                core::ptr::null_mut(),
            );
            heap_free(url as *mut core::ffi::c_void);
            return HRESULT_FROM_WIN32(GetLastError());
        }
    }

    if !(*This).data.is_null() {
        WARN!(b"data already loaded\n\0".as_ptr() as PCHAR);
        heap_free((*This).data as *mut core::ffi::c_void);
    }

    (*This).data_len = SizeofResource(hdll as HINSTANCE, src) as ULONG;
    (*This).data = heap_alloc((*This).data_len as size_t) as *mut BYTE;
    memcpy(
        (*This).data as *mut core::ffi::c_void,
        LoadResource(hdll as HINSTANCE, src) as *const core::ffi::c_void,
        (*This).data_len as size_t,
    );
    (*This).cur = 0;

    FreeLibrary(hdll);

    hres = FindMimeFromData(
        core::ptr::null_mut(),
        url_file as LPCWSTR,
        (*This).data as LPVOID,
        (*This).data_len as DWORD,
        core::ptr::null(),
        0,
        &raw mut mime,
        0,
    );
    heap_free(url as *mut core::ffi::c_void);
    if hres >= 0 {
        IInternetProtocolSink_ReportProgress(pOIProtSink, BINDSTATUS_MIMETYPEAVAILABLE, mime as LPCWSTR);
        CoTaskMemFree(mime as LPVOID);
    }

    IInternetProtocolSink_ReportData(
        pOIProtSink,
        BSCF_FIRSTDATANOTIFICATION | BSCF_LASTDATANOTIFICATION | BSCF_DATAFULLYAVAILABLE,
        (*This).data_len,
        (*This).data_len,
    );

    IInternetProtocolSink_ReportResult(pOIProtSink, S_OK, 0, core::ptr::null());

    return S_OK;
}

unsafe extern "system" fn ResProtocol_Continue(iface: *mut IInternetProtocol, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let _This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = pProtocolData;
    return E_NOTIMPL;
}

unsafe extern "system" fn ResProtocol_Abort(iface: *mut IInternetProtocol, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = (This, hrReason, dwOptions);
    E_NOTIMPL
}

unsafe extern "system" fn ResProtocol_Terminate(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = (This, dwOptions);
    return S_OK;
}

unsafe extern "system" fn ResProtocol_Suspend(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = This;
    E_NOTIMPL
}

unsafe extern "system" fn ResProtocol_Resume(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn ResProtocol_Read(iface: *mut IInternetProtocol, pv: *mut core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);

    if (*This).data.is_null() {
        return E_FAIL;
    }

    *pcbRead = if cb > (*This).data_len.wrapping_sub((*This).cur) {
        (*This).data_len.wrapping_sub((*This).cur)
    } else {
        cb
    };

    if *pcbRead == 0 {
        return S_FALSE;
    }

    memcpy(
        pv,
        (*This).data.add((*This).cur as usize) as *const core::ffi::c_void,
        *pcbRead as usize,
    );
    (*This).cur = (*This).cur.wrapping_add(*pcbRead);

    return S_OK;
}
unsafe extern "system" fn ResProtocol_Seek(iface: *mut IInternetProtocol, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ResProtocol_LockRequest(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = This;
    let _ = dwOptions;
    return S_OK;
}

unsafe extern "system" fn ResProtocol_UnlockRequest(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut ResProtocol = ResProtocol_from_IInternetProtocol(iface);
    let _ = This;
    return S_OK;
}

unsafe extern "system" fn ResProtocolFactory_CreateInstance(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut ret: *mut ResProtocol = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    ret = heap_alloc(core::mem::size_of::<ResProtocol>() as size_t) as *mut ResProtocol;
    (*ret).IInternetProtocol_iface.lpVtbl = core::ptr::addr_of!(ResProtocolVtbl);
    (*ret).ref_ = 0;
    (*ret).data = core::ptr::null_mut();
    (*ret).data_len = 0;
    (*ret).cur = 0;
    (*ret).pUnkOuter = pUnkOuter;

    if !pUnkOuter.is_null() {
        (*ret).ref_ = 1;
        if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
            *ppv = core::ptr::addr_of_mut!((*ret).IInternetProtocol_iface) as *mut core::ffi::c_void;
        } else {
            hres = E_FAIL;
        }
    } else {
        hres = IInternetProtocol_QueryInterface(core::ptr::addr_of_mut!((*ret).IInternetProtocol_iface), riid, ppv);
    }

    if hres < 0 {
        heap_free(ret as *mut core::ffi::c_void);
    }

    return hres;
}

unsafe extern "system" fn ResProtocolInfo_ParseUrl(
    iface: *mut IInternetProtocolInfo,
    pwzUrl: LPCWSTR,
    ParseAction: PARSEACTION,
    dwParseFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    if ParseAction == PARSE_SECURITY_URL {
        let mut file_part: [WCHAR; MAX_PATH] = [0; MAX_PATH];
        let mut full_path: [WCHAR; MAX_PATH] = [0; MAX_PATH];
        let mut ptr: *mut WCHAR;
        let mut size: DWORD;
        let mut len: DWORD;

        static wszFile: [WCHAR; 7] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x003A, 0x002F, 0x002F];
        static wszRes: [WCHAR; 6] = [0x0072u16, 0x0065, 0x0073, 0x003A, 0x002F, 0x002F];

        if strlenW(pwzUrl) as usize <= wszRes.len()
            || memcmp(
                pwzUrl as *const core::ffi::c_void,
                wszRes.as_ptr() as *const core::ffi::c_void,
                core::mem::size_of_val(&wszRes),
            ) != 0
        {
            return E_INVALIDARG;
        }

        ptr = strchrW(pwzUrl.add(wszRes.len()), '/' as WCHAR) as *mut WCHAR;
        if ptr.is_null() {
            return E_INVALIDARG;
        }

        len = ptr.offset_from(pwzUrl.add(wszRes.len())) as DWORD;
        if len as usize >= file_part.len() {
            return MK_E_SYNTAX;
        }

        memcpy(
            file_part.as_mut_ptr() as *mut core::ffi::c_void,
            pwzUrl.add(wszRes.len()) as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        file_part[len as usize] = 0;

        len = SearchPathW(
            core::ptr::null(),
            file_part.as_ptr(),
            core::ptr::null(),
            full_path.len() as DWORD,
            full_path.as_mut_ptr(),
            core::ptr::null_mut(),
        );
        if len == 0 {
            let mut module: HMODULE = core::ptr::null_mut();

            module = LoadLibraryExW(
                file_part.as_ptr(),
                core::ptr::null_mut(),
                LOAD_LIBRARY_AS_DATAFILE,
            ) as HMODULE;
            if module.is_null() {
                WARN!(
                    b"Could not find file %s\n\0".as_ptr() as PCHAR,
                    debugstr_w(file_part.as_ptr()),
                );
                return MK_E_SYNTAX;
            }

            len = GetModuleFileNameW(module, full_path.as_mut_ptr(), full_path.len() as DWORD);
            FreeLibrary(module);
            if len == 0 {
                return E_FAIL;
            }
        }

        size = (wszFile.len() as DWORD) + len + 1;
        if !pcchResult.is_null() {
            *pcchResult = size;
        }
        if size > cchResult {
            return S_FALSE;
        }

        memcpy(
            pwzResult as *mut core::ffi::c_void,
            wszFile.as_ptr() as *const core::ffi::c_void,
            core::mem::size_of_val(&wszFile),
        );
        memcpy(
            pwzResult.add(wszFile.len()) as *mut core::ffi::c_void,
            full_path.as_ptr() as *const core::ffi::c_void,
            (len as usize + 1) * core::mem::size_of::<WCHAR>(),
        );
        return S_OK;
    }

    if ParseAction == PARSE_DOMAIN {
        if pcchResult.is_null() {
            return E_POINTER;
        }

        if !pwzUrl.is_null() {
            *pcchResult = (strlenW(pwzUrl) as DWORD) + 1;
        } else {
            *pcchResult = 1;
        }
        return E_FAIL;
    }

    return INET_E_DEFAULT_ACTION;
}

unsafe extern "system" fn ResProtocolInfo_QueryInfo(
    mut iface: *mut IInternetProtocolInfo,
    mut pwzUrl: LPCWSTR,
    mut QueryOption: QUERYOPTION,
    mut dwQueryFlags: DWORD,
    mut pBuffer: LPVOID,
    mut cbBuffer: DWORD,
    mut pcbBuf: *mut DWORD,
    mut dwReserved: DWORD,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/protocol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ResProtocolInfo_QueryInfo\0" as *const u8 as *const ::core::ffi::c_char,
            907 as ::core::ffi::c_int,
            b"%p)->(%s %08x %08x %p %d %p %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            debugstr_w(pwzUrl as *const WCHAR),
            QueryOption as ::core::ffi::c_uint,
            dwQueryFlags,
            pBuffer,
            cbBuffer,
            pcbBuf,
            dwReserved,
        );
    }
    match QueryOption as ::core::ffi::c_uint {
        QUERY_USES_NETWORK => {
            if pBuffer.is_null() || (cbBuffer as usize) < ::core::mem::size_of::<DWORD>() as usize {
                return E_FAIL;
            }
            *(pBuffer as *mut DWORD) = 0;
            if !pcbBuf.is_null() {
                *pcbBuf = ::core::mem::size_of::<DWORD>() as DWORD;
            }
        }
        QUERY_IS_SECURE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"ResProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    920 as ::core::ffi::c_int,
                    b"QUERY_IS_SECURE not supported\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        QUERY_IS_SAFE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"ResProtocolInfo_QueryInfo\0" as *const u8
                        as *const ::core::ffi::c_char,
                    923 as ::core::ffi::c_int,
                    b"QUERY_IS_SAFE not supported\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        _ => return INET_E_USE_DEFAULT_PROTOCOLHANDLER,
    }
    return S_OK;
}
unsafe extern "system" fn JSProtocolFactory_CreateInstance(
    iface: *mut IClassFactory,
    pUnkOuter: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p)->(%p %s %p)\n", iface, pUnkOuter, debugstr_guid(riid), ppv);
    E_NOTIMPL
}

unsafe extern "system" fn JSProtocolInfo_ParseUrl(
    iface: *mut IInternetProtocolInfo,
    pwzUrl: LPCWSTR,
    ParseAction: PARSEACTION,
    dwParseFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/protocol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"JSProtocolInfo_ParseUrl\0" as *const u8 as *const ::core::ffi::c_char,
            971 as ::core::ffi::c_int,
            b"%p)->(%s %d %x %p %d %p %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            debugstr_w(pwzUrl as *const WCHAR),
            ParseAction as ::core::ffi::c_uint,
            dwParseFlags,
            pwzResult,
            cchResult,
            pcchResult,
            dwReserved,
        );
    }
    match ParseAction as ::core::ffi::c_uint {
        PARSE_SECURITY_URL => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"JSProtocolInfo_ParseUrl\0" as *const u8 as *const ::core::ffi::c_char,
                    975 as ::core::ffi::c_int,
                    b"PARSE_SECURITY_URL\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        PARSE_DOMAIN => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"JSProtocolInfo_ParseUrl\0" as *const u8 as *const ::core::ffi::c_char,
                    978 as ::core::ffi::c_int,
                    b"PARSE_DOMAIN\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        _ => return INET_E_DEFAULT_ACTION,
    }
    return S_OK;
}

unsafe extern "system" fn JSProtocolInfo_QueryInfo(
    iface: *mut IInternetProtocolInfo,
    pwzUrl: LPCWSTR,
    QueryOption: QUERYOPTION,
    dwQueryFlags: DWORD,
    pBuffer: LPVOID,
    cbBuffer: DWORD,
    pcbBuf: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/protocol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"JSProtocolInfo_QueryInfo\0" as *const u8 as *const ::core::ffi::c_char,
            992 as ::core::ffi::c_int,
            b"%p)->(%s %08x %08x %p %d %p %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            debugstr_w(pwzUrl as *const WCHAR),
            QueryOption as ::core::ffi::c_uint,
            dwQueryFlags,
            pBuffer,
            cbBuffer,
            pcbBuf,
            dwReserved,
        );
    }
    match QueryOption as ::core::ffi::c_uint {
        QUERY_USES_NETWORK => {
            if pBuffer.is_null() || (cbBuffer as usize) < ::core::mem::size_of::<DWORD>() as usize {
                return E_FAIL;
            }
            *(pBuffer as *mut DWORD) = 0 as DWORD;
            if !pcbBuf.is_null() {
                *pcbBuf = ::core::mem::size_of::<DWORD>() as DWORD;
            }
        }
        QUERY_IS_SECURE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/protocol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"JSProtocolInfo_QueryInfo\0" as *const u8 as *const ::core::ffi::c_char,
                    1005 as ::core::ffi::c_int,
                    b"QUERY_IS_SECURE not supported\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return E_NOTIMPL;
        }
        _ => return INET_E_USE_DEFAULT_PROTOCOLHANDLER,
    }
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn ProtocolFactory_Create(rclsid: *const CLSID, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut cf: *mut ProtocolFactory = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(CLSID_AboutProtocol), rclsid) != 0 {
        cf = core::ptr::addr_of_mut!(AboutProtocolFactory);
    } else if IsEqualGUID(core::ptr::addr_of!(CLSID_ResProtocol), rclsid) != 0 {
        cf = core::ptr::addr_of_mut!(ResProtocolFactory);
    } else if IsEqualGUID(core::ptr::addr_of!(CLSID_JSProtocol), rclsid) != 0 {
        cf = core::ptr::addr_of_mut!(JSProtocolFactory);
    }

    if cf.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    IInternetProtocolInfo_QueryInterface(core::ptr::addr_of_mut!((*cf).IInternetProtocolInfo_iface), riid, ppv)
}

// COM vtable tables — generated from protocol.c by vtbl_gen.py
/// protocol.c:348 `static const IInternetProtocolVtbl AboutProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AboutProtocolVtbl: IInternetProtocolVtbl = IInternetProtocolVtbl {
    QueryInterface: Some(AboutProtocol_QueryInterface),
    AddRef: Some(AboutProtocol_AddRef),
    Release: Some(AboutProtocol_Release),
    Start: Some(AboutProtocol_Start),
    Continue: Some(AboutProtocol_Continue),
    Abort: Some(AboutProtocol_Abort),
    Terminate: Some(AboutProtocol_Terminate),
    Suspend: Some(AboutProtocol_Suspend),
    Resume: Some(AboutProtocol_Resume),
    Read: Some(AboutProtocol_Read),
    Seek: Some(AboutProtocol_Seek),
    LockRequest: Some(AboutProtocol_LockRequest),
    UnlockRequest: Some(AboutProtocol_UnlockRequest),
};

/// protocol.c:478 `static const IInternetProtocolInfoVtbl AboutProtocolInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AboutProtocolInfoVtbl: IInternetProtocolInfoVtbl = IInternetProtocolInfoVtbl {
    QueryInterface: Some(InternetProtocolInfo_QueryInterface),
    AddRef: Some(InternetProtocolInfo_AddRef),
    Release: Some(InternetProtocolInfo_Release),
    ParseUrl: Some(AboutProtocolInfo_ParseUrl),
    CombineUrl: Some(InternetProtocolInfo_CombineUrl),
    CompareUrl: Some(InternetProtocolInfo_CompareUrl),
    QueryInfo: Some(AboutProtocolInfo_QueryInfo),
};

/// protocol.c:488 `static const IClassFactoryVtbl AboutProtocolFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AboutProtocolFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(AboutProtocolFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// protocol.c:780 `static const IInternetProtocolVtbl ResProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ResProtocolVtbl: IInternetProtocolVtbl = IInternetProtocolVtbl {
    QueryInterface: Some(ResProtocol_QueryInterface),
    AddRef: Some(ResProtocol_AddRef),
    Release: Some(ResProtocol_Release),
    Start: Some(ResProtocol_Start),
    Continue: Some(ResProtocol_Continue),
    Abort: Some(ResProtocol_Abort),
    Terminate: Some(ResProtocol_Terminate),
    Suspend: Some(ResProtocol_Suspend),
    Resume: Some(ResProtocol_Resume),
    Read: Some(ResProtocol_Read),
    Seek: Some(ResProtocol_Seek),
    LockRequest: Some(ResProtocol_LockRequest),
    UnlockRequest: Some(ResProtocol_UnlockRequest),
};

/// protocol.c:932 `static const IInternetProtocolInfoVtbl ResProtocolInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ResProtocolInfoVtbl: IInternetProtocolInfoVtbl = IInternetProtocolInfoVtbl {
    QueryInterface: Some(InternetProtocolInfo_QueryInterface),
    AddRef: Some(InternetProtocolInfo_AddRef),
    Release: Some(InternetProtocolInfo_Release),
    ParseUrl: Some(ResProtocolInfo_ParseUrl),
    CombineUrl: Some(InternetProtocolInfo_CombineUrl),
    CompareUrl: Some(InternetProtocolInfo_CompareUrl),
    QueryInfo: Some(ResProtocolInfo_QueryInfo),
};

/// protocol.c:942 `static const IClassFactoryVtbl ResProtocolFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ResProtocolFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ResProtocolFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// protocol.c:1015 `static const IInternetProtocolInfoVtbl JSProtocolInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static JSProtocolInfoVtbl: IInternetProtocolInfoVtbl = IInternetProtocolInfoVtbl {
    QueryInterface: Some(InternetProtocolInfo_QueryInterface),
    AddRef: Some(InternetProtocolInfo_AddRef),
    Release: Some(InternetProtocolInfo_Release),
    ParseUrl: Some(JSProtocolInfo_ParseUrl),
    CombineUrl: Some(InternetProtocolInfo_CombineUrl),
    CompareUrl: Some(InternetProtocolInfo_CompareUrl),
    QueryInfo: Some(JSProtocolInfo_QueryInfo),
};

/// protocol.c:1025 `static const IClassFactoryVtbl JSProtocolFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static JSProtocolFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(JSProtocolFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
