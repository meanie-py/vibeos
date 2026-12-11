use crate::inetcomm::mimeole::MimeMessage_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut mhtml_prefixW: [WCHAR; 7] =
    unsafe { ::core::mem::transmute::<[u8; 14], [WCHAR; 7]>(*b"m\0h\0t\0m\0l\0:\0\0\0") };

static mut mhtml_separatorW: [WCHAR; 8] =
    unsafe { ::core::mem::transmute::<[u8; 16], [WCHAR; 8]>(*b"!\0x\0-\0u\0s\0c\0:\0\0\0") };

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MimeHtmlProtocol {
    pub IUnknown_inner: IUnknown,
    pub IInternetProtocol_iface: IInternetProtocol,
    pub IInternetProtocolInfo_iface: IInternetProtocolInfo,
    pub ref_: LONG,
    pub outer_unk: *mut IUnknown,
    pub location: *mut WCHAR,
    pub stream: *mut IStream,
    pub sink: *mut IInternetProtocolSink,
}
pub type PMimeHtmlProtocol = *mut MimeHtmlProtocol;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhtml_url_t {
    pub mhtml: *const WCHAR,
    pub mhtml_len: usize,
    pub location: *const WCHAR,
}
pub type Pmhtml_url_t = *mut mhtml_url_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MimeHtmlBinding {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub ref_: LONG,
    pub protocol: *mut MimeHtmlProtocol,
    pub status: HRESULT,
    pub stream: *mut IStream,
    pub url: [WCHAR; 1],
}
pub type PMimeHtmlBinding = *mut MimeHtmlBinding;
unsafe extern "C" fn parse_mhtml_url(url: *const WCHAR, r: *mut mhtml_url_t) -> HRESULT {
    let mut p: *const WCHAR = core::ptr::null();
    if wcsnicmp(url as *const wchar_t, &raw const mhtml_prefixW as *const wchar_t, lstrlenW(&raw const mhtml_prefixW as LPCWSTR) as size_t) != 0 {
        return E_FAIL;
    }

    (*r).mhtml = url.offset(lstrlenW(&raw const mhtml_prefixW as LPCWSTR) as isize);
    p = wcschr((*r).mhtml as *const wchar_t, '!' as i32 as wchar_t);
    if !p.is_null() {
        (*r).mhtml_len = p.offset_from((*r).mhtml) as core::ffi::c_longlong as size_t;
        if wcsncmp(p as *const wchar_t, &raw const mhtml_separatorW as *const wchar_t, lstrlenW(&raw const mhtml_separatorW as LPCWSTR) as size_t) == 0 {
            p = p.offset(lstrlenW(&raw const mhtml_separatorW as LPCWSTR) as isize);
        } else {
            p = p.offset(1);
        }
    } else {
        (*r).mhtml_len = lstrlenW((*r).mhtml as LPCWSTR) as size_t;
    }

    (*r).location = p;
    return S_OK;
}

unsafe extern "C" fn report_result(protocol: *mut MimeHtmlProtocol, result: HRESULT) -> HRESULT {
    if !(*protocol).sink.is_null() {
        IInternetProtocolSink_ReportResult((*protocol).sink, result, ERROR_SUCCESS, core::ptr::null::<WCHAR>());
        IInternetProtocolSink_Release((*protocol).sink);
        (*protocol).sink = core::ptr::null_mut();
    }

    result
}

unsafe extern "C" fn on_mime_message_available(
    protocol: *mut MimeHtmlProtocol,
    mime_message: *mut IMimeMessage,
) -> HRESULT {
    let mut find: FINDBODY = tagFINDBODY {
        pszPriType: core::ptr::null_mut::<CHAR>(),
        pszSubType: core::ptr::null_mut::<CHAR>(),
        dwReserved: 0,
    };
    let mut mime_body: *mut IMimeBody = core::ptr::null_mut::<IMimeBody>();
    let mut value: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    let mut body: HBODY = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hres: HRESULT = 0;

    hres = IMimeMessage_FindFirst(mime_message, &raw mut find, &raw mut body);
    if hres < 0 as HRESULT {
        return report_result(protocol, hres);
    }

    if !(*protocol).location.is_null() {
        let mut found: BOOL = (FALSE) as BOOL;
        loop {
            loop {
                hres = IMimeMessage_FindNext(mime_message, &raw mut find, &raw mut body);
                if hres < 0 as HRESULT {
                    WINE_WARN!("location %s not found\n", debugstr_w((*protocol).location));
                    return report_result(protocol, hres);
                }

                value.vt = VT_LPWSTR as core::ffi::c_int as VARTYPE;
                hres = IMimeMessage_GetBodyProp(
                    mime_message,
                    body,
                    b"content-location\0" as *const u8 as LPCSTR,
                    0,
                    &raw mut value,
                );
                if (hres) as u32 == MIME_E_NOT_FOUND {
                    break;
                }
                if hres < 0 as HRESULT {
                    return report_result(protocol, hres);
                }

                found = (lstrcmpW((*protocol).location, value.__bindgen_anon_1.pwszVal) == 0) as BOOL;
                PropVariantClear(&raw mut value);
                if false {
                    continue;
                }
                break;
            }
            if found != 0 {
                break;
            }
        }
    } else {
        hres = IMimeMessage_FindNext(mime_message, &raw mut find, &raw mut body);
        if hres < 0 as HRESULT {
            WINE_WARN!("location %s not found\n", debugstr_w((*protocol).location));
            return report_result(protocol, hres);
        }
    }

    hres = IMimeMessage_BindToObject(
        mime_message,
        body,
        &raw const IID_IMimeBody,
        &raw mut mime_body as *mut *mut core::ffi::c_void,
    );
    if hres < 0 as HRESULT {
        return report_result(protocol, hres);
    }

    value.vt = VT_LPWSTR as core::ffi::c_int as VARTYPE;
    hres = IMimeBody_GetProp(
        mime_body,
        b"content-type\0" as *const u8 as LPCSTR,
        0,
        &raw mut value,
    );
    if hres >= 0 {
        hres = IInternetProtocolSink_ReportProgress(
            (*protocol).sink,
            BINDSTATUS_MIMETYPEAVAILABLE,
            value.__bindgen_anon_1.pwszVal as LPCWSTR,
        );
        PropVariantClear(&raw mut value);
    }

    /* FIXME: Create and report cache file. */

    hres = IMimeBody_GetData(mime_body, (IET_DECODED) as ENCODINGTYPE, &raw mut (*protocol).stream);
    if hres < 0 {
        return report_result(protocol, hres);
    }

    IInternetProtocolSink_ReportData(
        (*protocol).sink,
        (BSCF_FIRSTDATANOTIFICATION
            | BSCF_INTERMEDIATEDATANOTIFICATION
            | BSCF_LASTDATANOTIFICATION
            | BSCF_DATAFULLYAVAILABLE
            | BSCF_AVAILABLEDATASIZEUNKNOWN) as DWORD,
        0,
        0,
    );

    return report_result(protocol, S_OK);
}

unsafe extern "C" fn load_mime_message(stream: *mut IStream, ret: *mut *mut IMimeMessage) -> HRESULT {
    let mut mime_message: *mut IMimeMessage = core::ptr::null_mut::<IMimeMessage>();
    let mut hres: HRESULT;

    hres = MimeMessage_create(core::ptr::null_mut::<IUnknown>(), &raw mut mime_message as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    IMimeMessage_InitNew(mime_message);

    hres = IMimeMessage_Load(mime_message, stream as LPSTREAM);
    if hres < 0 {
        IMimeMessage_Release(mime_message);
        return hres;
    }

    *ret = mime_message;
    return S_OK;
}

unsafe extern "C" fn impl_from_IBindStatusCallback(iface: *mut IBindStatusCallback) -> *mut MimeHtmlBinding {
    CONTAINING_RECORD!(iface, MimeHtmlBinding, IBindStatusCallback_iface)
}

unsafe extern "system" fn BindStatusCallback_QueryInterface(iface: *mut IBindStatusCallback, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IBindStatusCallback, riid) != false {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BindStatusCallback_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        if !(*This).protocol.is_null() {
            IInternetProtocol_Release(core::ptr::addr_of_mut!((*(*This).protocol).IInternetProtocol_iface));
        }
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_OnStartBinding(
    iface: *mut IBindStatusCallback,
    dwReserved: DWORD,
    pib: *mut IBinding,
) -> HRESULT {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);

    assert!((*This).stream.is_null());
    return CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, core::ptr::addr_of_mut!((*This).stream));
}
unsafe extern "system" fn BindStatusCallback_GetPriority(
    iface: *mut IBindStatusCallback,
    pnPriority: *mut LONG,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn BindStatusCallback_OnLowResource(
    iface: *mut IBindStatusCallback,
    dwReserved: DWORD,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn BindStatusCallback_OnProgress(iface: *mut IBindStatusCallback, ulProgress: ULONG, ulProgressMax: ULONG, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT {
    let mut This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);
    return S_OK;
}

unsafe extern "system" fn BindStatusCallback_OnStopBinding(iface: *mut IBindStatusCallback, mut hresult: HRESULT, szError: LPCWSTR) -> HRESULT {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);
    let mut mime_message: *mut IMimeMessage = core::ptr::null_mut();

    if hresult >= 0 {
        hresult = load_mime_message((*This).stream, &mut mime_message);
        IStream_Release((*This).stream);
        (*This).stream = core::ptr::null_mut();
    }

    (*This).status = hresult;

    if !mime_message.is_null() {
        on_mime_message_available((*This).protocol, mime_message);
    } else {
        report_result((*This).protocol, hresult);
    }

    if !mime_message.is_null() {
        IMimeMessage_Release(mime_message);
    }
    IInternetProtocol_Release(core::ptr::addr_of_mut!((*(*This).protocol).IInternetProtocol_iface));
    (*This).protocol = core::ptr::null_mut();
    return S_OK;
}
unsafe extern "system" fn BindStatusCallback_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);

    *grfBINDF = BINDF_ASYNCHRONOUS;
    return S_OK;
}
unsafe extern "system" fn BindStatusCallback_OnDataAvailable(iface: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT {
    let This: *mut MimeHtmlBinding = impl_from_IBindStatusCallback(iface);
    let mut buf: [BYTE; 4 * 1024] = [0; 4 * 1024];
    let mut read: DWORD = 0;
    let mut hres: HRESULT;

    assert!((*pstgmed).tymed == TYMED_ISTREAM);

    while true {
        hres = IStream_Read((*pstgmed).__bindgen_anon_1.pstm, buf.as_mut_ptr() as *mut core::ffi::c_void, core::mem::size_of::<[BYTE; 4 * 1024]>() as ULONG, &mut read);
        if hres < 0 {
            return hres;
        }
        if read == 0 {
            break;
        }
        hres = IStream_Write((*This).stream, buf.as_ptr() as *const core::ffi::c_void, read as ULONG, core::ptr::null_mut::<ULONG>());
        if hres < 0 {
            return hres;
        }
    }
    return S_OK;
}
unsafe extern "system" fn BindStatusCallback_OnObjectAvailable(
    iface: *mut IBindStatusCallback,
    riid: REFIID,
    punk: *mut IUnknown,
) -> HRESULT {
    ERR!("\n");
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut MimeHtmlProtocol {
    return CONTAINING_RECORD!(iface, MimeHtmlProtocol, IUnknown_inner);
}
unsafe extern "system" fn MimeHtmlProtocol_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IUnknown(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IInternetProtocol_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IInternetProtocolRoot, riid) != false {
        *ppv = &raw mut (*This).IInternetProtocol_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IInternetProtocol, riid) != false {
        *ppv = &raw mut (*This).IInternetProtocol_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IInternetProtocolInfo, riid) != false {
        *ppv = &raw mut (*This).IInternetProtocolInfo_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn MimeHtmlProtocol_AddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut MimeHtmlProtocol = impl_from_IUnknown(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    return ref_;
}

unsafe extern "system" fn MimeHtmlProtocol_Release(iface: *mut IUnknown) -> ULONG {
    let This: *mut MimeHtmlProtocol = impl_from_IUnknown(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_) as ULONG;

    if ref_ == 0 {
        if !(*This).sink.is_null() {
            IInternetProtocolSink_Release((*This).sink);
        }
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free((*This).location as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    ref_
}

unsafe extern "C" fn impl_from_IInternetProtocol(iface: *mut IInternetProtocol) -> *mut MimeHtmlProtocol {
    return CONTAINING_RECORD!(iface, MimeHtmlProtocol, IInternetProtocol_iface);
}

unsafe extern "system" fn InternetProtocol_QueryInterface(iface: *mut IInternetProtocol, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn InternetProtocol_AddRef(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return IUnknown_AddRef((*This).outer_unk);
}

unsafe extern "system" fn InternetProtocol_Release(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn MimeHtmlProtocol_Start(iface: *mut IInternetProtocol, szUrl: *const WCHAR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT {
    let mut This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as u32;
    let mut binding: *mut MimeHtmlBinding;
    let mut bind_ctx: *mut IBindCtx = core::mem::zeroed();
    let mut stream: *mut IStream = core::mem::zeroed();
    let mut url: mhtml_url_t = core::mem::zeroed();
    let mut bindf: DWORD = 0;
    let mut mon: *mut IMoniker = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = parse_mhtml_url(szUrl, &mut url);
    if (hres < 0) {
        return hres;
    }

    if !url.location.is_null() && {
        (*This).location = wcsdup(url.location);
        (*This).location.is_null()
    } {
        return E_OUTOFMEMORY;
    }

    hres = IInternetBindInfo_GetBindInfo(pOIBindInfo, &mut bindf, &mut bindinfo);
    if (hres < 0) {
        WARN!("GetBindInfo failed: %08lx\n", hres);
        return hres;
    }
    if (bindf & (BINDF_ASYNCHRONOUS | BINDF_FROMURLMON | BINDF_NEEDFILE)) != (BINDF_ASYNCHRONOUS | BINDF_FROMURLMON | BINDF_NEEDFILE) {
        FIXME!("unsupported bindf %lx\n", bindf);
    }

    (*This).sink = pOIProtSink;
    IInternetProtocolSink_AddRef((*This).sink);

    binding = malloc((FIELD_OFFSET!(MimeHtmlBinding, url[url.mhtml_len + 1])) as usize) as *mut MimeHtmlBinding;
    if binding.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy((*binding).url.as_mut_ptr() as *mut c_void, url.mhtml as *const c_void, url.mhtml_len * core::mem::size_of::<WCHAR>());
    *(*binding).url.as_mut_ptr().add(url.mhtml_len) = 0;

    hres = CreateURLMoniker(core::ptr::null_mut(), (*binding).url.as_ptr(), &mut mon);
    if (hres < 0) {
        free(binding as *mut c_void);
        return hres;
    }

    (*binding).IBindStatusCallback_iface.lpVtbl = &BindStatusCallbackVtbl;
    (*binding).ref_ = 1;
    (*binding).status = E_PENDING;
    (*binding).stream = core::ptr::null_mut();
    (*binding).protocol = core::ptr::null_mut();

    hres = CreateAsyncBindCtx(0, &mut (*binding).IBindStatusCallback_iface, core::ptr::null_mut(), &mut bind_ctx);
    if (hres < 0) {
        IMoniker_Release(mon);
        IBindStatusCallback_Release(&mut (*binding).IBindStatusCallback_iface);
        return hres;
    }

    IInternetProtocol_AddRef(&mut (*This).IInternetProtocol_iface);
    (*binding).protocol = This;

    hres = IMoniker_BindToStorage(mon, bind_ctx, core::ptr::null_mut(), &IID_IStream, &mut stream as *mut *mut IStream as *mut *mut c_void);
    IBindCtx_Release(bind_ctx);
    IMoniker_Release(mon);
    if !stream.is_null() {
        IStream_Release(stream);
    }
    hres = (*binding).status;
    IBindStatusCallback_Release(&mut (*binding).IBindStatusCallback_iface);
    if (hres < 0) && hres != E_PENDING {
        report_result(This, hres);
    }
    return hres;
}

unsafe extern "system" fn MimeHtmlProtocol_Continue(iface: *mut IInternetProtocol, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    let _ = pProtocolData;
    E_NOTIMPL
}

unsafe extern "system" fn MimeHtmlProtocol_Abort(iface: *mut IInternetProtocol, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeHtmlProtocol_Terminate(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    S_OK
}
unsafe extern "system" fn MimeHtmlProtocol_Suspend(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeHtmlProtocol_Resume(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeHtmlProtocol_Read(iface: *mut IInternetProtocol, pv: *mut core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    let mut read: ULONG = 0;
    let mut hres: HRESULT;

    hres = IStream_Read((*This).stream, pv, cb, &mut read);
    if !pcbRead.is_null() {
        *pcbRead = read;
    }
    if hres != S_OK {
        return hres;
    }

    return if read != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn MimeHtmlProtocol_Seek(iface: *mut IInternetProtocol, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    ERR!("(%p)->(%ld %ld %p)\n", This, dlibMove.__bindgen_anon_1.LowPart, dwOrigin, plibNewPosition);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeHtmlProtocol_LockRequest(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    return S_OK;
}
unsafe extern "system" fn MimeHtmlProtocol_UnlockRequest(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocol(iface);
    S_OK
}
unsafe extern "C" fn impl_from_IInternetProtocolInfo(iface: *mut IInternetProtocolInfo) -> *mut MimeHtmlProtocol {
    CONTAINING_RECORD!(iface, MimeHtmlProtocol, IInternetProtocolInfo_iface)
}

unsafe extern "system" fn MimeHtmlProtocolInfo_QueryInterface(iface: *mut IInternetProtocolInfo, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn MimeHtmlProtocolInfo_AddRef(iface: *mut IInternetProtocolInfo) -> ULONG {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    IUnknown_AddRef((*This).outer_unk)
}

unsafe extern "system" fn MimeHtmlProtocolInfo_Release(iface: *mut IInternetProtocolInfo) -> ULONG {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn MimeHtmlProtocolInfo_ParseUrl(iface: *mut IInternetProtocolInfo, pwzUrl: LPCWSTR, ParseAction: PARSEACTION, dwParseFlags: DWORD, pwzResult: LPWSTR, cchResult: DWORD, pcchResult: *mut DWORD, dwReserved: DWORD) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    WINE_FIXME!("(%p)->(%s %d %lx %p %ld %p %ld)\n", This, debugstr_w(pwzUrl as *const WCHAR), ParseAction as u32, dwParseFlags, pwzResult, cchResult, pcchResult, dwReserved);
    return INET_E_DEFAULT_ACTION;
}

unsafe extern "system" fn MimeHtmlProtocolInfo_CombineUrl(
    iface: *mut IInternetProtocolInfo,
    pwzBaseUrl: LPCWSTR,
    pwzRelativeUrl: LPCWSTR,
    dwCombineFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    let mut len: usize = lstrlenW(&raw const mhtml_prefixW as LPCWSTR) as usize;
    let mut url: mhtml_url_t = mhtml_url_t {
        mhtml: core::ptr::null::<WCHAR>(),
        mhtml_len: 0,
        location: core::ptr::null::<WCHAR>(),
    };
    let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT;

    hres = parse_mhtml_url(pwzBaseUrl, &raw mut url);
    if hres < 0 {
        return hres;
    }

    if wcsnicmp(pwzRelativeUrl, &raw const mhtml_prefixW as LPCWSTR, len) == 0 {
        return INET_E_USE_DEFAULT_PROTOCOLHANDLER;
    }

    len += url.mhtml_len;
    if *pwzRelativeUrl != 0 {
        len += lstrlenW(pwzRelativeUrl) as usize
            + lstrlenW(&raw const mhtml_separatorW as LPCWSTR) as usize;
    }
    if len >= cchResult as usize {
        *pcchResult = 0;
        return E_FAIL;
    }

    lstrcpyW(pwzResult, &raw const mhtml_prefixW as LPCWSTR);
    p = pwzResult.offset(lstrlenW(&raw const mhtml_prefixW as LPCWSTR) as isize);
    memcpy(
        p as *mut core::ffi::c_void,
        url.mhtml as *const core::ffi::c_void,
        url.mhtml_len * core::mem::size_of::<WCHAR>(),
    );
    p = p.offset(url.mhtml_len as isize);
    if *pwzRelativeUrl != 0 {
        lstrcpyW(p, &raw const mhtml_separatorW as LPCWSTR);
        lstrcatW(p, pwzRelativeUrl);
    } else {
        *p = 0;
    }

    *pcchResult = len as DWORD;
    return S_OK;
}

unsafe extern "system" fn MimeHtmlProtocolInfo_CompareUrl(
    iface: *mut IInternetProtocolInfo,
    pwzUrl1: LPCWSTR,
    pwzUrl2: LPCWSTR,
    dwCompareFlags: DWORD,
) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeHtmlProtocolInfo_QueryInfo(iface: *mut IInternetProtocolInfo, pwzUrl: LPCWSTR, QueryOption: QUERYOPTION, dwQueryFlags: DWORD, pBuffer: LPVOID, cbBuffer: DWORD, pcbBuf: *mut DWORD, dwReserved: DWORD) -> HRESULT {
    let This: *mut MimeHtmlProtocol = impl_from_IInternetProtocolInfo(iface);
    return INET_E_USE_DEFAULT_PROTOCOLHANDLER;
}
#[no_mangle]
pub unsafe extern "C" fn MimeHtmlProtocol_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut protocol: *mut MimeHtmlProtocol;
    protocol = malloc(core::mem::size_of::<MimeHtmlProtocol>()) as *mut MimeHtmlProtocol;
    if protocol.is_null() {
        return E_OUTOFMEMORY;
    }

    (*protocol).IUnknown_inner.lpVtbl = core::ptr::addr_of!(MimeHtmlProtocolInnerVtbl);
    (*protocol).IInternetProtocol_iface.lpVtbl = core::ptr::addr_of!(MimeHtmlProtocolVtbl);
    (*protocol).IInternetProtocolInfo_iface.lpVtbl = core::ptr::addr_of!(MimeHtmlProtocolInfoVtbl);
    (*protocol).ref_ = 1;
    (*protocol).outer_unk = if !outer.is_null() {
        outer
    } else {
        core::ptr::addr_of_mut!((*protocol).IUnknown_inner)
    };
    (*protocol).location = core::ptr::null_mut();
    (*protocol).stream = core::ptr::null_mut();
    (*protocol).sink = core::ptr::null_mut();

    *obj = core::ptr::addr_of_mut!((*protocol).IUnknown_inner) as *mut core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from protocol.c by vtbl_gen.py
/// protocol.c:337 `static const IBindStatusCallbackVtbl BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(BindStatusCallback_QueryInterface),
    AddRef: Some(BindStatusCallback_AddRef),
    Release: Some(BindStatusCallback_Release),
    OnStartBinding: Some(BindStatusCallback_OnStartBinding),
    GetPriority: Some(BindStatusCallback_GetPriority),
    OnLowResource: Some(BindStatusCallback_OnLowResource),
    OnProgress: Some(BindStatusCallback_OnProgress),
    OnStopBinding: Some(BindStatusCallback_OnStopBinding),
    GetBindInfo: Some(BindStatusCallback_GetBindInfo),
    OnDataAvailable: Some(BindStatusCallback_OnDataAvailable),
    OnObjectAvailable: Some(BindStatusCallback_OnObjectAvailable),
};

/// protocol.c:411 `static const IUnknownVtbl MimeHtmlProtocolInnerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MimeHtmlProtocolInnerVtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(MimeHtmlProtocol_QueryInterface),
    AddRef: Some(MimeHtmlProtocol_AddRef),
    Release: Some(MimeHtmlProtocol_Release),
};

/// protocol.c:587 `static const IInternetProtocolVtbl MimeHtmlProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MimeHtmlProtocolVtbl: IInternetProtocolVtbl = IInternetProtocolVtbl {
    QueryInterface: Some(InternetProtocol_QueryInterface),
    AddRef: Some(InternetProtocol_AddRef),
    Release: Some(InternetProtocol_Release),
    Start: Some(MimeHtmlProtocol_Start),
    Continue: Some(MimeHtmlProtocol_Continue),
    Abort: Some(MimeHtmlProtocol_Abort),
    Terminate: Some(MimeHtmlProtocol_Terminate),
    Suspend: Some(MimeHtmlProtocol_Suspend),
    Resume: Some(MimeHtmlProtocol_Resume),
    Read: Some(MimeHtmlProtocol_Read),
    Seek: Some(MimeHtmlProtocol_Seek),
    LockRequest: Some(MimeHtmlProtocol_LockRequest),
    UnlockRequest: Some(MimeHtmlProtocol_UnlockRequest),
};

/// protocol.c:700 `static const IInternetProtocolInfoVtbl MimeHtmlProtocolInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MimeHtmlProtocolInfoVtbl: IInternetProtocolInfoVtbl = IInternetProtocolInfoVtbl {
    QueryInterface: Some(MimeHtmlProtocolInfo_QueryInterface),
    AddRef: Some(MimeHtmlProtocolInfo_AddRef),
    Release: Some(MimeHtmlProtocolInfo_Release),
    ParseUrl: Some(MimeHtmlProtocolInfo_ParseUrl),
    CombineUrl: Some(MimeHtmlProtocolInfo_CombineUrl),
    CompareUrl: Some(MimeHtmlProtocolInfo_CompareUrl),
    QueryInfo: Some(MimeHtmlProtocolInfo_QueryInfo),
};
