use crate::urlmon::bindctx::CreateAsyncBindCtx;
use crate::urlmon::bindctx::wrap_callback;
use crate::prelude::*;
use crate::urlmon::urlmon_main::ReleaseBindInfo;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[repr(C)]
pub struct DownloadBSC {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub IServiceProvider_iface: IServiceProvider,
    pub ref_: LONG,
    pub callback: *mut IBindStatusCallback,
    pub binding: *mut IBinding,
    pub file_name: LPWSTR,
    pub cache_file: LPWSTR,
    pub bindf: DWORD,
    pub onstop_proc: stop_cache_binding_proc_t,
    pub ctx: *mut core::ffi::c_void,
}

unsafe extern "C" fn impl_from_IBindStatusCallback(iface: *mut IBindStatusCallback) -> *mut DownloadBSC {
    return CONTAINING_RECORD!(iface, DownloadBSC, IBindStatusCallback_iface);
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut DownloadBSC {
    return (iface as *mut u8).sub(core::mem::offset_of!(DownloadBSC, IServiceProvider_iface)) as *mut DownloadBSC;
}

unsafe extern "system" fn DownloadBSC_QueryInterface(
    iface: *mut IBindStatusCallback,
    riid: REFIID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) {
        WINE_TRACE!("(%p)->(IID_IUnknown, %p)\n", This, ppv);
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IBindStatusCallback, riid) {
        WINE_TRACE!("(%p)->(IID_IBindStatusCallback, %p)\n", This, ppv);
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IServiceProvider, riid) {
        WINE_TRACE!("(%p)->(IID_IServiceProvider, %p)\n", This, ppv);
        *ppv = &raw mut (*This).IServiceProvider_iface as *mut ::core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WINE_TRACE!("Unsupported riid = %s\n", debugstr_guid(riid as *const _GUID));
    return E_NOINTERFACE;
}

unsafe extern "system" fn DownloadBSC_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref = %ld\n", This, ref_0);
    return ref_0 as ULONG;
}
unsafe extern "system" fn DownloadBSC_Release(mut iface: *mut IBindStatusCallback) -> ULONG {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).callback.is_null() {
            IBindStatusCallback_Release((*This).callback);
        }
        if !(*This).binding.is_null() {
            IBinding_Release((*This).binding);
        }
        free((*This).file_name as *mut core::ffi::c_void);
        free((*This).cache_file as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn DownloadBSC_OnStartBinding(iface: *mut IBindStatusCallback, dwReserved: DWORD, pbind: *mut IBinding) -> HRESULT {
    let This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    let mut hres: HRESULT = S_OK;

    if !(*This).callback.is_null() {
        hres = IBindStatusCallback_OnStartBinding((*This).callback, dwReserved, pbind);

        IBinding_AddRef(pbind);
        (*This).binding = pbind;
    }

    /* Windows seems to ignore E_NOTIMPL if it's returned from the client. */
    return if hres == E_NOTIMPL { S_OK } else { hres };
}

unsafe extern "system" fn DownloadBSC_GetPriority(
    iface: *mut IBindStatusCallback,
    pnPriority: *mut LONG,
) -> HRESULT {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    FIXME!("(%p)->(%p)\n", This, pnPriority);
    return E_NOTIMPL;
}
unsafe extern "system" fn DownloadBSC_OnLowResource(
    iface: *mut IBindStatusCallback,
    reserved: DWORD,
) -> HRESULT {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%ld)\n", This, reserved);
    return E_NOTIMPL;
}

unsafe extern "C" fn on_progress(
    mut This: *mut DownloadBSC,
    mut progress: ULONG,
    mut progress_max: ULONG,
    mut status_code: ULONG,
    mut status_text: LPCWSTR,
) -> HRESULT {
    let mut hres: HRESULT = 0;
    if (*This).callback.is_null() {
        return S_OK;
    }
    hres = IBindStatusCallback_OnProgress(
        (*This).callback,
        progress,
        progress_max,
        status_code,
        status_text,
    );
    if hres == E_ABORT {
        if !(*This).binding.is_null() {
            IBinding_Abort((*This).binding);
        } else {
            FIXME!("No binding, not sure what to do!\n");
        }
    }
    return hres;
}

unsafe extern "system" fn DownloadBSC_OnProgress(
    iface: *mut IBindStatusCallback,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
    ulStatusCode: ULONG,
    szStatusText: LPCWSTR,
) -> HRESULT {
    let This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    let mut hres: HRESULT = S_OK;
    WINE_TRACE!("%p)->(%lu %lu %lu %s)\n", This, ulProgress, ulProgressMax, ulStatusCode, debugstr_w(szStatusText as *const WCHAR));
    match ulStatusCode {
        BINDSTATUS_CONNECTING
        | BINDSTATUS_BEGINDOWNLOADDATA
        | BINDSTATUS_DOWNLOADINGDATA
        | BINDSTATUS_ENDDOWNLOADDATA
        | BINDSTATUS_SENDINGREQUEST
        | BINDSTATUS_MIMETYPEAVAILABLE => {
            hres = on_progress(This, ulProgress, ulProgressMax, ulStatusCode, szStatusText);
        }
        BINDSTATUS_CACHEFILENAMEAVAILABLE => {
            hres = on_progress(This, ulProgress, ulProgressMax, ulStatusCode, szStatusText);
            (*This).cache_file = wcsdup(szStatusText as *const wchar_t) as LPWSTR;
        }
        BINDSTATUS_FINDINGRESOURCE => {}
        _ => {
            WINE_FIXME!("Unsupported status %lu\n", ulStatusCode);
        }
    }
    return hres;
}

unsafe extern "system" fn DownloadBSC_OnStopBinding(
    iface: *mut IBindStatusCallback,
    hresult: HRESULT,
    szError: LPCWSTR,
) -> HRESULT {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    let mut hres: HRESULT = S_OK;

    TRACE!(
        "(%p)->(%08lx %s)\n",
        This,
        hresult,
        debugstr_w(szError as *const WCHAR)
    );

    if !(*This).file_name.is_null() {
        if !(*This).cache_file.is_null() {
            let mut b: BOOL = 0;
            b = CopyFileW(
                (*This).cache_file as LPCWSTR,
                (*This).file_name as LPCWSTR,
                (FALSE) as BOOL,
            );
            if b == 0 {
                FIXME!("CopyFile failed: %lu\n", GetLastError());
            }
        } else {
            FIXME!("No cache file\n");
        }
    }

    if let Some(onstop_proc) = (*This).onstop_proc {
        hres = onstop_proc(
            (*This).ctx,
            (*This).cache_file as *const WCHAR,
            hresult,
            szError as *const WCHAR,
        );
    } else if !(*This).callback.is_null() {
        IBindStatusCallback_OnStopBinding((*This).callback, hresult, szError);
    }

    if !(*This).binding.is_null() {
        IBinding_Release((*This).binding);
        (*This).binding = core::ptr::null_mut();
    }

    return hres;
}
unsafe extern "system" fn DownloadBSC_GetBindInfo(
    mut iface: *mut IBindStatusCallback,
    mut grfBINDF: *mut DWORD,
    mut pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    let mut bindf: DWORD = 0 as DWORD;
    WINE_TRACE!("(%p)->(%p %p)\n", This, grfBINDF, pbindinfo);
    if !(*This).callback.is_null() {
        let mut bindinfo: BINDINFO = core::mem::zeroed();
        let mut hres: HRESULT = 0;
        memset(
            core::ptr::addr_of_mut!(bindinfo) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<BINDINFO>() as size_t,
        );
        bindinfo.cbSize = ::core::mem::size_of::<BINDINFO>() as ULONG;
        hres = IBindStatusCallback_GetBindInfo(
            (*This).callback,
            core::ptr::addr_of_mut!(bindf),
            core::ptr::addr_of_mut!(bindinfo),
        );
        if hres >= 0 as HRESULT {
            ReleaseBindInfo(core::ptr::addr_of_mut!(bindinfo));
        }
    }
    *grfBINDF = (BINDF_PULLDATA as DWORD) | (BINDF_NEEDFILE as DWORD)
        | (bindf & (BINDF_ENFORCERESTRICTED as DWORD))
        | (*This).bindf;
    return S_OK as HRESULT;
}

unsafe extern "system" fn DownloadBSC_OnDataAvailable(
    iface: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut FORMATETC,
    pstgmed: *mut STGMEDIUM,
) -> HRESULT {
    let This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);

    return S_OK;
}

unsafe extern "system" fn DownloadBSC_OnObjectAvailable(iface: *mut IBindStatusCallback, riid: REFIID, punk: *mut IUnknown) -> HRESULT {
    let mut This: *mut DownloadBSC = impl_from_IBindStatusCallback(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), punk);
    return E_NOTIMPL;
}

unsafe extern "system" fn DwlServiceProvider_QueryInterface(
    iface: *mut IServiceProvider,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DownloadBSC = impl_from_IServiceProvider(iface);
    return IBindStatusCallback_QueryInterface(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface), riid, ppv);
}

unsafe extern "system" fn DwlServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut DownloadBSC = impl_from_IServiceProvider(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn DwlServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut DownloadBSC = impl_from_IServiceProvider(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn DwlServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut DownloadBSC = impl_from_IServiceProvider(iface);
    let mut serv_prov: *mut IServiceProvider = core::ptr::null_mut();
    let mut hres: HRESULT;

    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);

    if (*This).callback.is_null() {
        return E_NOINTERFACE;
    }

    hres = IBindStatusCallback_QueryInterface((*This).callback, riid, ppv);
    if hres >= 0 {
        return S_OK;
    }

    hres = IBindStatusCallback_QueryInterface(
        (*This).callback,
        core::ptr::addr_of!(IID_IServiceProvider),
        core::ptr::addr_of_mut!(serv_prov) as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IServiceProvider_QueryService(serv_prov, guidService, riid, ppv);
        IServiceProvider_Release(serv_prov);
        return hres;
    }

    return E_NOINTERFACE;
}

unsafe extern "C" fn DownloadBSC_Create(mut callback: *mut IBindStatusCallback, mut file_name: LPCWSTR, mut ret_callback: *mut *mut DownloadBSC) -> HRESULT {
    let mut ret: *mut DownloadBSC = core::ptr::null_mut();

    ret = calloc((1 as usize) as _, (core::mem::size_of::<DownloadBSC>()) as _) as *mut DownloadBSC;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IBindStatusCallback_iface.lpVtbl = core::ptr::addr_of!(BindStatusCallbackVtbl);
    (*ret).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(ServiceProviderVtbl);
    (*ret).ref_ = 1 as LONG;

    if !file_name.is_null() {
        (*ret).file_name = wcsdup(file_name as *const u16) as LPWSTR;
        if (*ret).file_name.is_null() {
            free(ret as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    }

    if !callback.is_null() {
        IBindStatusCallback_AddRef(callback);
    }
    (*ret).callback = callback;

    *ret_callback = ret;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_default_callback(ret: *mut *mut IBindStatusCallback) -> HRESULT {
    let mut callback: *mut DownloadBSC = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = DownloadBSC_Create(
        core::ptr::null_mut::<IBindStatusCallback>(),
        core::ptr::null_mut::<WCHAR>(),
        core::ptr::addr_of_mut!(callback),
    );
    if hres < 0 {
        return hres;
    }

    hres = wrap_callback(
        core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface),
        ret,
    );
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface));
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn download_to_cache(
    uri: *mut IUri,
    proc_: stop_cache_binding_proc_t,
    ctx: *mut core::ffi::c_void,
    callback: *mut IBindStatusCallback,
) -> HRESULT {
    let mut dwl_bsc: *mut DownloadBSC = core::ptr::null_mut();
    let mut bindctx: *mut IBindCtx = core::ptr::null_mut();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = DownloadBSC_Create(callback, core::ptr::null::<u16>(), core::ptr::addr_of_mut!(dwl_bsc));
    if hres < 0 {
        return hres;
    }

    (*dwl_bsc).onstop_proc = proc_;
    (*dwl_bsc).ctx = ctx;
    (*dwl_bsc).bindf = BINDF_ASYNCHRONOUS;

    hres = CreateAsyncBindCtx(
        0,
        core::ptr::addr_of_mut!((*dwl_bsc).IBindStatusCallback_iface),
        core::ptr::null_mut::<IEnumFORMATETC>(),
        core::ptr::addr_of_mut!(bindctx),
    );
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*dwl_bsc).IBindStatusCallback_iface));
    if hres < 0 {
        return hres;
    }

    hres = CreateURLMonikerEx2(
        core::ptr::null_mut::<IMoniker>(),
        uri,
        core::ptr::addr_of_mut!(mon),
        0,
    );
    if hres < 0 {
        IBindCtx_Release(bindctx);
        return hres;
    }

    hres = IMoniker_BindToStorage(
        mon,
        bindctx,
        core::ptr::null_mut::<IMoniker>(),
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
    );
    IMoniker_Release(mon);
    IBindCtx_Release(bindctx);
    if (hres >= 0) && !unk.is_null() {
        IUnknown_Release(unk);
    }
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn URLDownloadToFileW(
    pCaller: LPUNKNOWN,
    szURL: LPCWSTR,
    szFileName: LPCWSTR,
    dwReserved: DWORD,
    lpfnCB: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut callback: *mut DownloadBSC = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut bindctx: *mut IBindCtx = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    TRACE!(
        "(%p %s %s %ld %p)\n",
        pCaller,
        debugstr_w(szURL),
        debugstr_w(szFileName),
        dwReserved,
        lpfnCB
    );

    if !pCaller.is_null() {
        FIXME!("pCaller not supported\n");
    }

    hres = DownloadBSC_Create(
        lpfnCB as *mut IBindStatusCallback,
        szFileName,
        core::ptr::addr_of_mut!(callback),
    );
    if hres < 0 {
        return hres;
    }

    hres = CreateAsyncBindCtx(
        0,
        core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(bindctx),
    );
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface));
    if hres < 0 {
        return hres;
    }

    hres = CreateURLMoniker(
        core::ptr::null_mut(),
        szURL,
        core::ptr::addr_of_mut!(mon),
    );
    if hres < 0 {
        IBindCtx_Release(bindctx);
        return hres;
    }

    hres = IMoniker_BindToStorage(
        mon,
        bindctx,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
    );
    IMoniker_Release(mon);
    IBindCtx_Release(bindctx);

    if !unk.is_null() {
        IUnknown_Release(unk);
    }

    return if hres == MK_S_ASYNCHRONOUS {
        S_OK
    } else {
        hres
    };
}

#[no_mangle]
pub unsafe extern "system" fn URLDownloadToFileA(
    pCaller: LPUNKNOWN,
    szURL: LPCSTR,
    szFileName: LPCSTR,
    dwReserved: DWORD,
    lpfnCB: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut urlW: LPWSTR = core::ptr::null_mut();
    let mut file_nameW: LPWSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p %s %s %ld %p)\n", pCaller, debugstr_a(szURL as *const i8), debugstr_a(szFileName as *const i8), dwReserved, lpfnCB);
    urlW = strdupAtoW(szURL as *const i8) as LPWSTR;
    file_nameW = strdupAtoW(szFileName as *const i8) as LPWSTR;
    hres = URLDownloadToFileW(
        pCaller,
        urlW as LPCWSTR,
        file_nameW as LPCWSTR,
        dwReserved,
        lpfnCB,
    );
    free(urlW as *mut core::ffi::c_void);
    free(file_nameW as *mut core::ffi::c_void);
    return hres;
}

// COM vtable tables — generated from download.c by vtbl_gen.py
/// download.c:267 `static const IBindStatusCallbackVtbl BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(DownloadBSC_QueryInterface),
    AddRef: Some(DownloadBSC_AddRef),
    Release: Some(DownloadBSC_Release),
    OnStartBinding: Some(DownloadBSC_OnStartBinding),
    GetPriority: Some(DownloadBSC_GetPriority),
    OnLowResource: Some(DownloadBSC_OnLowResource),
    OnProgress: Some(DownloadBSC_OnProgress),
    OnStopBinding: Some(DownloadBSC_OnStopBinding),
    GetBindInfo: Some(DownloadBSC_GetBindInfo),
    OnDataAvailable: Some(DownloadBSC_OnDataAvailable),
    OnObjectAvailable: Some(DownloadBSC_OnObjectAvailable),
};

/// download.c:326 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(DwlServiceProvider_QueryInterface),
    AddRef: Some(DwlServiceProvider_AddRef),
    Release: Some(DwlServiceProvider_Release),
    QueryService: Some(DwlServiceProvider_QueryService),
};
