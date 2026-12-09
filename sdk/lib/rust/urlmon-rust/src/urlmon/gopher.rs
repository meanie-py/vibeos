use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(urlmon)

#[repr(C)]
pub struct GopherProtocol {
    pub base: Protocol,

    pub IInternetProtocol_iface: IInternetProtocol,
    pub IInternetPriority_iface: IInternetPriority,

    pub ref_: LONG,
}

unsafe extern "C" fn impl_from_Protocol(prot: *mut Protocol) -> *mut GopherProtocol {
    return (prot as usize).wrapping_sub(core::mem::offset_of!(GopherProtocol, base)) as *mut GopherProtocol;
}

unsafe extern "C" fn GopherProtocol_open_request(prot: *mut Protocol, uri: *mut IUri, request_flags: DWORD, internet_session: HINTERNET, bind_info: *mut IInternetBindInfo) -> HRESULT {
    let This: *mut GopherProtocol = impl_from_Protocol(prot);
    let mut url: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUri_GetAbsoluteUri(uri, core::ptr::addr_of_mut!(url));
    if hres < 0 {
        return hres;
    }

    (*This).base.request = InternetOpenUrlW(internet_session, url as LPCWSTR, core::ptr::null_mut(), 0, request_flags, core::ptr::addr_of_mut!((*This).base) as DWORD_PTR);
    SysFreeString(url);
    if (*This).base.request.is_null() && GetLastError() != ERROR_IO_PENDING {
        WARN!("InternetOpenUrl failed: %ld\n", GetLastError());
        return INET_E_RESOURCE_NOT_FOUND;
    }

    return S_OK;
}

unsafe extern "C" fn GopherProtocol_end_request(prot: *mut Protocol) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "C" fn GopherProtocol_start_downloading(prot: *mut Protocol) -> HRESULT {
    S_OK
}

unsafe extern "C" fn GopherProtocol_close_connection(prot: *mut Protocol) {}

unsafe extern "C" fn GopherProtocol_on_error(prot: *mut Protocol, error: DWORD) {
    // FIXME("(%p) %ld - stub\n", prot, error);
}

unsafe extern "C" fn impl_from_IInternetProtocol(mut iface: *mut IInternetProtocol) -> *mut GopherProtocol {
    return (iface as *mut u8).sub(core::mem::offset_of!(GopherProtocol, IInternetProtocol_iface)) as *mut GopherProtocol;
}

unsafe extern "system" fn GopherProtocol_QueryInterface(iface: *mut IInternetProtocol, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolRoot), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocolRoot %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocol), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocol %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetPriority), riid) != false {
        TRACE!("(%p)->(IID_IInternetPriority %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetPriority_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IInternetProtocol_AddRef(iface);
        return S_OK;
    }

    WARN!("not supported interface %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn GopherProtocol_AddRef(mut iface: *mut IInternetProtocol) -> ULONG {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn GopherProtocol_Release(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        free(This as *mut ::core::ffi::c_void);
        URLMON_UnlockModule();
    }
    return ref_0 as ULONG;
}
unsafe extern "system" fn GopherProtocol_Start(
    mut iface: *mut IInternetProtocol,
    mut szUrl: LPCWSTR,
    mut pOIProtSink: *mut IInternetProtocolSink,
    mut pOIBindInfo: *mut IInternetBindInfo,
    mut grfPI: DWORD,
    mut dwReserved: HANDLE_PTR,
) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p %p %08lx %Ix)\n", This, debugstr_w(szUrl as *const WCHAR), pOIProtSink, pOIBindInfo, grfPI, dwReserved);
    hres = CreateUri(szUrl, 0, 0, core::ptr::addr_of_mut!(uri));
    if hres < 0 {
        return hres;
    }

    hres = protocol_start(
        core::ptr::addr_of_mut!((*This).base),
        core::ptr::addr_of_mut!((*This).IInternetProtocol_iface),
        uri,
        pOIProtSink,
        pOIBindInfo,
    );

    IUri_Release(uri);
    return hres;
}

unsafe extern "system" fn GopherProtocol_Continue(iface: *mut IInternetProtocol, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);

    return protocol_continue(core::ptr::addr_of_mut!((*This).base), pProtocolData);
}

unsafe extern "system" fn GopherProtocol_Abort(iface: *mut IInternetProtocol, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    TRACE!("(%p)->(%08lx %08lx)\n", This, hrReason, dwOptions);
    return protocol_abort(core::ptr::addr_of_mut!((*This).base), hrReason);
}
unsafe extern "system" fn GopherProtocol_Terminate(
    iface: *mut IInternetProtocol,
    dwOptions: DWORD,
) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    WINE_TRACE!("(%p)->(%08lx)\n", This, dwOptions);
    protocol_close_connection(core::ptr::addr_of_mut!((*This).base));
    return S_OK;
}

unsafe extern "system" fn GopherProtocol_Suspend(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn GopherProtocol_Resume(iface: *mut IInternetProtocol) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn GopherProtocol_Read(iface: *mut IInternetProtocol, pv: *mut core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);

    return protocol_read(core::ptr::addr_of_mut!((*This).base), pv, cb, pcbRead);
}

unsafe extern "system" fn GopherProtocol_Seek(iface: *mut IInternetProtocol, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn GopherProtocol_LockRequest(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    WINE_TRACE!("(%p)->(%08lx)\n", This, dwOptions);
    return protocol_lock_request(core::ptr::addr_of_mut!((*This).base));
}

unsafe extern "system" fn GopherProtocol_UnlockRequest(iface: *mut IInternetProtocol) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetProtocol(iface);
    WINE_TRACE!("(%p)\n", This);
    return protocol_unlock_request(core::ptr::addr_of_mut!((*This).base));
}

unsafe extern "C" fn impl_from_IInternetPriority(iface: *mut IInternetPriority) -> *mut GopherProtocol {
    return CONTAINING_RECORD!(iface, GopherProtocol, IInternetPriority_iface);
}

unsafe extern "system" fn GopherPriority_QueryInterface(iface: *mut IInternetPriority, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocol_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocol_iface), riid, ppv);
}

unsafe extern "system" fn GopherPriority_AddRef(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut GopherProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocol_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocol_iface));
}
unsafe extern "system" fn GopherPriority_Release(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut GopherProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocol_Release(core::ptr::addr_of_mut!((*This).IInternetProtocol_iface));
}

unsafe extern "system" fn GopherPriority_SetPriority(iface: *mut IInternetPriority, nPriority: LONG) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetPriority(iface);

    (*This).base.priority = nPriority;
    return S_OK;
}

unsafe extern "system" fn GopherPriority_GetPriority(iface: *mut IInternetPriority, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut GopherProtocol = impl_from_IInternetPriority(iface);

    *pnPriority = (*This).base.priority;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn GopherProtocol_Construct(pUnkOuter: *mut IUnknown, ppobj: *mut LPVOID) -> HRESULT {
    let mut ret: *mut GopherProtocol = core::ptr::null_mut();

    URLMON_LockModule();

    ret = calloc((1 as usize) as _, (core::mem::size_of::<GopherProtocol>() as usize) as _) as *mut GopherProtocol;

    (*ret).base.vtbl = core::ptr::addr_of!(AsyncProtocolVtbl);
    (*ret).IInternetProtocol_iface.lpVtbl = core::ptr::addr_of!(GopherProtocolVtbl);
    (*ret).IInternetPriority_iface.lpVtbl = core::ptr::addr_of!(GopherPriorityVtbl);
    (*ret).ref_ = 1 as LONG;

    *ppobj = core::ptr::addr_of_mut!((*ret).IInternetProtocol_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from gopher.c by vtbl_gen.py
/// gopher.c:79 `static const ProtocolVtbl AsyncProtocolVtbl`  (slot order: rust:types_amd64.rs)
pub static AsyncProtocolVtbl: ProtocolVtbl = ProtocolVtbl {
    open_request: Some(GopherProtocol_open_request),
    end_request: Some(GopherProtocol_end_request),
    start_downloading: Some(GopherProtocol_start_downloading),
    close_connection: Some(GopherProtocol_close_connection),
    on_error: Some(GopherProtocol_on_error),
};

/// gopher.c:245 `static const IInternetProtocolVtbl GopherProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static GopherProtocolVtbl: IInternetProtocolVtbl = IInternetProtocolVtbl {
    QueryInterface: Some(GopherProtocol_QueryInterface),
    AddRef: Some(GopherProtocol_AddRef),
    Release: Some(GopherProtocol_Release),
    Start: Some(GopherProtocol_Start),
    Continue: Some(GopherProtocol_Continue),
    Abort: Some(GopherProtocol_Abort),
    Terminate: Some(GopherProtocol_Terminate),
    Suspend: Some(GopherProtocol_Suspend),
    Resume: Some(GopherProtocol_Resume),
    Read: Some(GopherProtocol_Read),
    Seek: Some(GopherProtocol_Seek),
    LockRequest: Some(GopherProtocol_LockRequest),
    UnlockRequest: Some(GopherProtocol_UnlockRequest),
};

/// gopher.c:304 `static const IInternetPriorityVtbl GopherPriorityVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static GopherPriorityVtbl: IInternetPriorityVtbl = IInternetPriorityVtbl {
    QueryInterface: Some(GopherPriority_QueryInterface),
    AddRef: Some(GopherPriority_AddRef),
    Release: Some(GopherPriority_Release),
    SetPriority: Some(GopherPriority_SetPriority),
    GetPriority: Some(GopherPriority_GetPriority),
};
