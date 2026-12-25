use crate::urlmon::bindctx::RegisterBindStatusCallback;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const __WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "urlmon";

#[repr(C)]
#[allow(non_snake_case)]
pub struct ProxyBindStatusCallback {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub pBSC: *mut IBindStatusCallback,
}

pub type PProxyBindStatusCallback = *mut ProxyBindStatusCallback;

unsafe extern "C" fn impl_from_IBindStatusCallback(
    iface: *mut IBindStatusCallback,
) -> *mut ProxyBindStatusCallback {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(ProxyBindStatusCallback, IBindStatusCallback_iface),
    ) as *mut ProxyBindStatusCallback;
}

unsafe extern "system" fn ProxyBindStatusCallback_QueryInterface(iface: *mut IBindStatusCallback, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(IID_IBindStatusCallback) as *const GUID, riid as *const GUID) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown) as *const GUID, riid as *const GUID) != false
    {
        *ppv = iface as *mut core::ffi::c_void;
        IBindStatusCallback_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn ProxyBindStatusCallback_AddRef(
    iface: *mut IBindStatusCallback,
) -> ULONG {
    2
}
unsafe extern "system" fn ProxyBindStatusCallback_Release(
    iface: *mut IBindStatusCallback,
) -> ULONG {
    1
}

unsafe extern "system" fn ProxyBindStatusCallback_OnStartBinding(iface: *mut IBindStatusCallback, dwReserved: DWORD, pib: *mut IBinding) -> HRESULT {
    let mut This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);
    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_OnStartBinding((*This).pBSC, dwReserved, pib);
    }
    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_GetPriority(iface: *mut IBindStatusCallback, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_GetPriority((*This).pBSC, pnPriority);
    }

    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_OnLowResource(iface: *mut IBindStatusCallback, reserved: DWORD) -> HRESULT {
    let mut This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_OnLowResource((*This).pBSC, reserved);
    }

    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_OnProgress(iface: *mut IBindStatusCallback, ulProgress: ULONG, ulProgressMax: ULONG, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT {
    let mut This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_OnProgress((*This).pBSC, ulProgress, ulProgressMax, ulStatusCode, szStatusText);
    }

    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_OnStopBinding(iface: *mut IBindStatusCallback, hresult: HRESULT, szError: LPCWSTR) -> HRESULT {
    let mut This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_OnStopBinding((*This).pBSC, hresult, szError);
    }

    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let mut size: DWORD = (*pbindinfo).cbSize as DWORD;
    let This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_GetBindInfo((*This).pBSC, grfBINDF, pbindinfo);
    }

    memset(
        pbindinfo as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        size as usize,
    );
    (*pbindinfo).cbSize = size as ULONG;

    *grfBINDF = 0;

    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_OnDataAvailable(iface: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT {
    let This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_OnDataAvailable((*This).pBSC, grfBSCF, dwSize, pformatetc, pstgmed);
    }

    return S_OK;
}

unsafe extern "system" fn ProxyBindStatusCallback_OnObjectAvailable(iface: *mut IBindStatusCallback, riid: *const IID, punk: *mut IUnknown) -> HRESULT {
    let This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);

    if !(*This).pBSC.is_null() {
        return IBindStatusCallback_OnObjectAvailable((*This).pBSC, riid, punk);
    }

    return S_OK;
}
unsafe extern "system" fn BlockingBindStatusCallback_OnDataAvailable(
    iface: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut FORMATETC,
    pstgmed: *mut STGMEDIUM,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn AsyncBindStatusCallback_GetBindInfo(iface: *mut IBindStatusCallback, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT {
    let mut This: *mut ProxyBindStatusCallback = impl_from_IBindStatusCallback(iface);
    let mut hr: HRESULT = S_OK;

    if !(*This).pBSC.is_null() {
        hr = IBindStatusCallback_GetBindInfo((*This).pBSC, grfBINDF, pbindinfo);
    } else {
        let mut size: DWORD = (*pbindinfo).cbSize;
        memset(pbindinfo as *mut core::ffi::c_void, 0, size as usize);
        (*pbindinfo).cbSize = size;

        *grfBINDF = 0;
    }

    *grfBINDF |= BINDF_PULLDATA | BINDF_ASYNCHRONOUS | BINDF_ASYNCSTORAGE;

    return hr;
}

unsafe extern "C" fn URLStartDownload(
    mut szURL: LPCWSTR,
    mut ppStream: *mut LPSTREAM,
    mut pBSC: *mut IBindStatusCallback,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut pMoniker: *mut IMoniker = core::ptr::null_mut();
    let mut pbc: *mut IBindCtx = core::ptr::null_mut();

    *ppStream = core::ptr::null_mut();

    hr = CreateURLMoniker(core::ptr::null_mut(), szURL, core::ptr::addr_of_mut!(pMoniker));
    if hr < 0 {
        return hr;
    }

    hr = CreateBindCtx(0, core::ptr::addr_of_mut!(pbc));
    if hr < 0 {
        IMoniker_Release(pMoniker);
        return hr;
    }

    hr = RegisterBindStatusCallback(pbc, pBSC, core::ptr::null_mut(), 0);
    if hr < 0 {
        IBindCtx_Release(pbc);
        IMoniker_Release(pMoniker);
        return hr;
    }

    hr = IMoniker_BindToStorage(
        pMoniker,
        pbc,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IStream),
        ppStream as *mut *mut core::ffi::c_void,
    );

    /* BindToStorage returning E_PENDING because it's asynchronous is not an error */
    if hr == E_PENDING {
        hr = S_OK;
    }

    IBindCtx_Release(pbc);
    IMoniker_Release(pMoniker);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn URLOpenBlockingStreamA(
    pCaller: LPUNKNOWN,
    szURL: LPCSTR,
    ppStream: *mut LPSTREAM,
    dwReserved: DWORD,
    lpfnCB: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut szURLW: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut len: core::ffi::c_int = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p, %s, %p, 0x%lx, %p)\n", pCaller, szURL, ppStream, dwReserved, lpfnCB);
    if szURL.is_null() || ppStream.is_null() {
        return E_INVALIDARG;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szURL,
        -1,
        core::ptr::null_mut::<WCHAR>(),
        0,
    );
    szURLW = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if szURLW.is_null() {
        *ppStream = core::ptr::null_mut::<IStream>();
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szURL,
        -1,
        szURLW,
        len,
    );

    hr = URLOpenBlockingStreamW(pCaller, szURLW as LPCWSTR, ppStream, dwReserved, lpfnCB);

    free(szURLW as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn URLOpenBlockingStreamW(
    pCaller: LPUNKNOWN,
    szURL: LPCWSTR,
    ppStream: *mut LPSTREAM,
    dwReserved: DWORD,
    lpfnCB: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut blocking_bsc: ProxyBindStatusCallback = ProxyBindStatusCallback {
        IBindStatusCallback_iface: IBindStatusCallback {
            lpVtbl: core::ptr::null::<IBindStatusCallbackVtbl>(),
        },
        pBSC: core::ptr::null_mut::<IBindStatusCallback>(),
    };

    if szURL.is_null() || ppStream.is_null() {
        return E_INVALIDARG;
    }

    blocking_bsc.IBindStatusCallback_iface.lpVtbl = &BlockingBindStatusCallbackVtbl;
    blocking_bsc.pBSC = lpfnCB as *mut IBindStatusCallback;

    return URLStartDownload(
        szURL,
        ppStream,
        core::ptr::addr_of_mut!(blocking_bsc.IBindStatusCallback_iface),
    );
}

#[no_mangle]
pub unsafe extern "system" fn URLOpenStreamA(
    pCaller: LPUNKNOWN,
    szURL: LPCSTR,
    dwReserved: DWORD,
    lpfnCB: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut szURLW: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut len: core::ffi::c_int = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p, %s, 0x%lx, %p)\n", pCaller, szURL, dwReserved, lpfnCB);
    if szURL.is_null() {
        return E_INVALIDARG;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szURL,
        -1,
        core::ptr::null_mut::<WCHAR>(),
        0,
    );
    szURLW = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as size_t,
    ) as LPWSTR;
    if szURLW.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szURL,
        -1,
        szURLW,
        len,
    );

    hr = URLOpenStreamW(pCaller, szURLW as LPCWSTR, dwReserved, lpfnCB);

    free(szURLW as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn URLOpenStreamW(
    mut pCaller: LPUNKNOWN,
    mut szURL: LPCWSTR,
    mut dwReserved: DWORD,
    mut lpfnCB: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut async_bsc: ProxyBindStatusCallback = ProxyBindStatusCallback {
        IBindStatusCallback_iface: IBindStatusCallback {
            lpVtbl: ::core::ptr::null::<IBindStatusCallbackVtbl>(),
        },
        pBSC: ::core::ptr::null_mut::<IBindStatusCallback>(),
    };
    let mut pStream: *mut IStream = ::core::ptr::null_mut::<IStream>();
    WINE_TRACE!("(%p, %s, 0x%lx, %p)\n", pCaller, debugstr_w(szURL as *const WCHAR), dwReserved, lpfnCB);
    if szURL.is_null() {
        return E_INVALIDARG;
    }
    async_bsc.IBindStatusCallback_iface.lpVtbl = &raw const AsyncBindStatusCallbackVtbl;
    async_bsc.pBSC = lpfnCB as *mut IBindStatusCallback;
    hr = URLStartDownload(
        szURL,
        &raw mut pStream,
        &raw mut async_bsc.IBindStatusCallback_iface,
    );
    if hr >= 0 && !pStream.is_null() {
        IStream_Release(pStream);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn URLOpenPullStreamW(
    caller: *mut IUnknown,
    url: *const WCHAR,
    reserved: DWORD,
    callback: *mut IBindStatusCallback,
) -> HRESULT {
    // FIXME("%p %s %lu %p, stub!\n", caller, debugstr_w(url), reserved, callback);
    E_NOTIMPL
}

// COM vtable tables — generated from umstream.c by vtbl_gen.py
/// umstream.c:167 `static const IBindStatusCallbackVtbl BlockingBindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BlockingBindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(ProxyBindStatusCallback_QueryInterface),
    AddRef: Some(ProxyBindStatusCallback_AddRef),
    Release: Some(ProxyBindStatusCallback_Release),
    OnStartBinding: Some(ProxyBindStatusCallback_OnStartBinding),
    GetPriority: Some(ProxyBindStatusCallback_GetPriority),
    OnLowResource: Some(ProxyBindStatusCallback_OnLowResource),
    OnProgress: Some(ProxyBindStatusCallback_OnProgress),
    OnStopBinding: Some(ProxyBindStatusCallback_OnStopBinding),
    GetBindInfo: Some(ProxyBindStatusCallback_GetBindInfo),
    OnDataAvailable: Some(BlockingBindStatusCallback_OnDataAvailable),
    OnObjectAvailable: Some(ProxyBindStatusCallback_OnObjectAvailable),
};

/// umstream.c:202 `static const IBindStatusCallbackVtbl AsyncBindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AsyncBindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(ProxyBindStatusCallback_QueryInterface),
    AddRef: Some(ProxyBindStatusCallback_AddRef),
    Release: Some(ProxyBindStatusCallback_Release),
    OnStartBinding: Some(ProxyBindStatusCallback_OnStartBinding),
    GetPriority: Some(ProxyBindStatusCallback_GetPriority),
    OnLowResource: Some(ProxyBindStatusCallback_OnLowResource),
    OnProgress: Some(ProxyBindStatusCallback_OnProgress),
    OnStopBinding: Some(ProxyBindStatusCallback_OnStopBinding),
    GetBindInfo: Some(AsyncBindStatusCallback_GetBindInfo),
    OnDataAvailable: Some(ProxyBindStatusCallback_OnDataAvailable),
    OnObjectAvailable: Some(ProxyBindStatusCallback_OnObjectAvailable),
};
