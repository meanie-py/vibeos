use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut threadpool_msghandler: PFNDPNMESSAGEHANDLER = None;

static mut threadpool_flags: DWORD = 0 as DWORD;

static mut threadpool_usercontext: *mut ::core::ffi::c_void = NULL;

unsafe extern "C" fn impl_from_IDirectPlay8ThreadPool(
    iface: *mut IDirectPlay8ThreadPool,
) -> *mut IDirectPlay8ThreadPoolImpl {
    return CONTAINING_RECORD!(iface, IDirectPlay8ThreadPoolImpl, IDirectPlay8ThreadPool_iface);
}

unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_QueryInterface(iface: *mut IDirectPlay8ThreadPool, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlay8ThreadPool)) != false {
        IDirectPlay8ThreadPool_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p): not found\n", iface, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}
unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_AddRef(iface: *mut IDirectPlay8ThreadPool) -> ULONG {
    let mut This: *mut IDirectPlay8ThreadPoolImpl = impl_from_IDirectPlay8ThreadPool(iface);
    let mut RefCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return RefCount;
}

unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_Release(iface: *mut IDirectPlay8ThreadPool) -> ULONG {
    let mut This: *mut IDirectPlay8ThreadPoolImpl = impl_from_IDirectPlay8ThreadPool(iface);
    let mut RefCount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    if RefCount == 0 {
        HeapFree(GetProcessHeap(), 0 as DWORD, This as PVOID);
    }

    return RefCount;
}

unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_Initialize(
    mut iface: *mut IDirectPlay8ThreadPool,
    pvUserContext: *mut ::core::ffi::c_void,
    pfn: PFNDPNMESSAGEHANDLER,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ThreadPoolImpl = impl_from_IDirectPlay8ThreadPool(iface);
    WINE_TRACE!("(%p)->(%p,%p,%lx)\n", This, pvUserContext, pfn, dwFlags);
    if pfn.is_none() {
        return DPNERR_INVALIDPARAM;
    }
    if threadpool_msghandler.is_some() {
        return DPNERR_ALREADYINITIALIZED;
    }
    threadpool_msghandler = pfn;
    threadpool_flags = dwFlags;
    threadpool_usercontext = pvUserContext;
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_Close(
    mut iface: *mut IDirectPlay8ThreadPool,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ThreadPoolImpl = impl_from_IDirectPlay8ThreadPool(iface);
    WINE_FIXME!("(%p)->(%lx)\n", This, dwFlags);
    if threadpool_msghandler.is_none() {
        return DPNERR_UNINITIALIZED;
    }
    threadpool_msghandler = None;
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_GetThreadCount(iface: *mut IDirectPlay8ThreadPool, dwProcessorNum: DWORD, pdwNumThreads: *mut DWORD, dwFlags: DWORD) -> HRESULT {
    *pdwNumThreads = 0;
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_SetThreadCount(
    iface: *mut IDirectPlay8ThreadPool,
    dwProcessorNum: DWORD,
    dwNumThreads: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%lx,%lx): stub\n", iface, dwProcessorNum, dwNumThreads, dwFlags);
    DPN_OK
}

unsafe extern "system" fn IDirectPlay8ThreadPoolImpl_DoWork(iface: *mut IDirectPlay8ThreadPool, dwAllowedTimeSlice: DWORD, dwFlags: DWORD) -> HRESULT {
    static mut Run: BOOL = (FALSE as i32);

    if Run == 0 {
        FIXME!("(%p)->(%lx,%lx): stub\n", iface, dwAllowedTimeSlice, dwFlags);
    }

    Run = (TRUE as i32);

    return DPN_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPNET_CreateDirectPlay8ThreadPool(iface: LPCLASSFACTORY, punkOuter: LPUNKNOWN, riid: *const IID, ppobj: *mut LPVOID) -> HRESULT {
    let mut Client: *mut IDirectPlay8ThreadPoolImpl;

    Client = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY as DWORD, core::mem::size_of::<IDirectPlay8ThreadPoolImpl>() as SIZE_T) as *mut IDirectPlay8ThreadPoolImpl;

    if Client.is_null() {
        *ppobj = core::ptr::null_mut();
        WARN!("Not enough memory\n");
        return E_OUTOFMEMORY;
    }

    (*Client).IDirectPlay8ThreadPool_iface.lpVtbl = core::ptr::addr_of!(DirectPlay8ThreadPool_Vtbl) as *const IDirectPlay8ThreadPoolVtbl;
    (*Client).ref_ = 0;

    return IDirectPlay8ThreadPoolImpl_QueryInterface(core::ptr::addr_of_mut!((*Client).IDirectPlay8ThreadPool_iface), riid, ppobj as *mut *mut core::ffi::c_void);
}

// COM vtable tables — generated from threadpool.c by vtbl_gen.py
/// threadpool.c:145 `static const IDirectPlay8ThreadPoolVtbl DirectPlay8ThreadPool_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlay8ThreadPool_Vtbl: IDirectPlay8ThreadPoolVtbl = IDirectPlay8ThreadPoolVtbl {
    QueryInterface: Some(IDirectPlay8ThreadPoolImpl_QueryInterface),
    AddRef: Some(IDirectPlay8ThreadPoolImpl_AddRef),
    Release: Some(IDirectPlay8ThreadPoolImpl_Release),
    Initialize: Some(IDirectPlay8ThreadPoolImpl_Initialize),
    Close: Some(IDirectPlay8ThreadPoolImpl_Close),
    GetThreadCount: Some(IDirectPlay8ThreadPoolImpl_GetThreadCount),
    SetThreadCount: Some(IDirectPlay8ThreadPoolImpl_SetThreadCount),
    DoWork: Some(IDirectPlay8ThreadPoolImpl_DoWork),
};
