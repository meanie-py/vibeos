// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
use crate::urlmon::urlmon_main::{debugstr_bindstatus, get_tls_data};
pub static RUSTCONV_WSTR_BC64E468C6E5: [u16; 32] = [
    0x0055u16, 0x0052, 0x004C, 0x0020, 0x004D, 0x006F, 0x006E, 0x0069, 0x006B, 0x0065,
    0x0072, 0x0020, 0x004E, 0x006F, 0x0074, 0x0069, 0x0066, 0x0069, 0x0063, 0x0061,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0020, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F,
    0x0077, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut notif_wnd_class: ATOM = 0;

pub type task_proc_t = Option<unsafe extern "C" fn(*mut BindProtocol, *mut task_header_t)>;

pub const BUFFER_SIZE: usize = 2048;

pub const MIME_TEST_SIZE: usize = 255;

pub const WM_MK_CONTINUE: u32 = 0x0400 + 101; // WM_USER+101

pub const WM_MK_RELEASE: u32 = 0x0400 + 102; // WM_USER+102

#[repr(C)]
pub struct switch_task_t {
    pub header: task_header_t,
    pub data: *mut PROTOCOLDATA,
}

#[repr(C)]
pub struct on_progress_task_t {
    pub header: task_header_t,
    pub status_code: ULONG,
    pub status_text: LPWSTR,
}

#[repr(C)]
pub struct report_data_task_t {
    pub header: task_header_t,
    pub bscf: DWORD,
    pub progress: ULONG,
    pub progress_max: ULONG,
}

#[repr(C)]
pub struct report_result_task_t {
    pub header: task_header_t,
    pub hres: HRESULT,
    pub err: DWORD,
    pub str: LPWSTR,
}

static mut wndclass: WNDCLASSEXW = WNDCLASSEXW {
    cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
    style: 0,
    lpfnWndProc: Some(notif_wnd_proc),
    cbClsExtra: 0,
    cbWndExtra: 0,
    hInstance: core::ptr::null_mut(),
    hIcon: core::ptr::null_mut(),
    hCursor: core::ptr::null_mut(),
    hbrBackground: core::ptr::null_mut(),
    lpszMenuName: core::ptr::null(),
    lpszClassName: RUSTCONV_WSTR_BC64E468C6E5.as_ptr(),
    hIconSm: core::ptr::null_mut(),
};


unsafe extern "C" fn process_tasks(This: *mut BindProtocol) {
    let mut task: *mut task_header_t = core::ptr::null_mut::<task_header_t>();
    while true {
        EnterCriticalSection(core::ptr::addr_of_mut!((*This).section));

        task = (*This).task_queue_head;
        if !task.is_null() {
            (*This).task_queue_head = (*task).next;
            if (*This).task_queue_head.is_null() {
                (*This).task_queue_tail = core::ptr::null_mut::<task_header_t>();
            }
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).section));

        if task.is_null() {
            break;
        }

        (*This).continue_call += 1;
        (*task).proc_0.unwrap_unchecked()(This, task);
        (*This).continue_call -= 1;
    }
}

unsafe extern "system" fn notif_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MK_CONTINUE => {
            let This: *mut BindProtocol = lParam as *mut BindProtocol;

            process_tasks(This);

            IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
            return 0 as LRESULT;
        }
        WM_MK_RELEASE => {
            let data: *mut tls_data_t = get_tls_data();

            (*data).notif_hwnd_cnt = (*data).notif_hwnd_cnt.wrapping_sub(1);
            if (*data).notif_hwnd_cnt == 0 {
                DestroyWindow(hwnd);
                (*data).notif_hwnd = core::ptr::null_mut();
            }
        }
        _ => {}
    }

    return DefWindowProcW(hwnd, msg, wParam, lParam);
}
unsafe extern "system" fn register_notif_wnd_class(once: *mut INIT_ONCE, param: *mut core::ffi::c_void, context: *mut *mut core::ffi::c_void) -> BOOL {
    wndclass.hInstance = hProxyDll;
    notif_wnd_class = RegisterClassExW(core::ptr::addr_of_mut!(wndclass));
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn unregister_notif_wnd_class() {
    if notif_wnd_class != 0 {
        UnregisterClassW(MAKEINTRESOURCEW!(notif_wnd_class), hProxyDll);
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_notif_hwnd() -> HWND {
    let mut tls_data: *mut tls_data_t = core::ptr::null_mut();

    static mut init_once: INIT_ONCE = INIT_ONCE_STATIC_INIT;

    tls_data = get_tls_data();
    if tls_data.is_null() {
        return core::ptr::null_mut();
    }

    if (*tls_data).notif_hwnd_cnt != 0 {
        (*tls_data).notif_hwnd_cnt = (*tls_data).notif_hwnd_cnt.wrapping_add(1);
        return (*tls_data).notif_hwnd;
    }

    InitOnceExecuteOnce(
        core::ptr::addr_of_mut!(init_once),
        Some(
            register_notif_wnd_class,
        ),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if notif_wnd_class == 0 {
        return core::ptr::null_mut();
    }

    (*tls_data).notif_hwnd = CreateWindowExW(
        0,
        MAKEINTRESOURCEW!(notif_wnd_class),
        RUSTCONV_WSTR_BC64E468C6E5.as_ptr(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        core::ptr::null_mut(),
        hProxyDll,
        core::ptr::null_mut(),
    );
    if !(*tls_data).notif_hwnd.is_null() {
        (*tls_data).notif_hwnd_cnt = (*tls_data).notif_hwnd_cnt.wrapping_add(1);
    }

    return (*tls_data).notif_hwnd;
}
#[no_mangle]
pub unsafe extern "C" fn release_notif_hwnd(hwnd: HWND) {
    let data: *mut tls_data_t = get_tls_data();

    if data.is_null() {
        return;
    }

    if (*data).notif_hwnd != hwnd {
        PostMessageW(
            (*data).notif_hwnd,
            WM_MK_RELEASE as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
        return;
    }

    (*data).notif_hwnd_cnt = (*data).notif_hwnd_cnt.wrapping_sub(1);
    if (*data).notif_hwnd_cnt == 0 {
        DestroyWindow((*data).notif_hwnd);
        (*data).notif_hwnd = core::ptr::null_mut();
    }
}

unsafe extern "C" fn push_task(This: *mut BindProtocol, task: *mut task_header_t, proc: task_proc_t) {
    let mut do_post: BOOL = (FALSE) as BOOL;

    (*task).proc_0 = proc;
    (*task).next = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).section));

    if !(*This).task_queue_tail.is_null() {
        (*(*This).task_queue_tail).next = task;
        (*This).task_queue_tail = task;
    } else {
        (*This).task_queue_tail = task;
        (*This).task_queue_head = task;
        do_post = if (*This).continue_call == 0 { 1 } else { 0 };
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).section));

    if do_post != 0 {
        IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
        PostMessageW(
            (*This).notif_hwnd,
            WM_MK_CONTINUE as UINT,
            0 as WPARAM,
            This as LPARAM,
        );
    }
}

unsafe extern "C" fn is_apartment_thread(This: *mut BindProtocol) -> BOOL {
    return ((*This).apartment_thread == GetCurrentThreadId()) as BOOL;
}

unsafe extern "C" fn do_direct_notif(This: *mut BindProtocol) -> BOOL {
    return (((*This).pi & (PI_APARTMENTTHREADED as DWORD)) == 0
        || (is_apartment_thread(This) != 0 && (*This).continue_call == 0)) as BOOL;
}

unsafe extern "C" fn handle_mime_filter(This: *mut BindProtocol, mime_filter: *mut IInternetProtocol) -> HRESULT {
    let mut filter_data: PROTOCOLFILTERDATA = PROTOCOLFILTERDATA {
        cbSize: core::mem::size_of::<PROTOCOLFILTERDATA>() as DWORD,
        pProtocolSink: core::ptr::null_mut(),
        pProtocol: core::ptr::null_mut(),
        pUnk: core::ptr::null_mut(),
        dwFilterFlags: 0 as DWORD,
    };
    let mut hres: HRESULT;

    hres = IInternetProtocol_QueryInterface(
        mime_filter,
        &raw const IID_IInternetProtocolSink,
        &raw mut (*This).protocol_sink_handler as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        (*This).protocol_sink_handler = &raw mut (*This).default_protocol_handler.IInternetProtocolSink_iface;
        return hres;
    }

    IInternetProtocol_AddRef(mime_filter);
    (*This).protocol_handler = mime_filter;

    filter_data.pProtocol = &raw mut (*This).default_protocol_handler.IInternetProtocol_iface;
    hres = IInternetProtocol_Start(
        mime_filter,
        (*This).mime as LPCWSTR,
        &raw mut (*This).default_protocol_handler.IInternetProtocolSink_iface,
        &raw mut (*This).IInternetBindInfo_iface,
        (PI_FILTER_MODE | PI_FORCE_ASYNC) as DWORD,
        &raw mut filter_data as HANDLE_PTR,
    );
    if hres < 0 {
        IInternetProtocolSink_Release((*This).protocol_sink_handler);
        IInternetProtocol_Release((*This).protocol_handler);
        (*This).protocol_sink_handler = &raw mut (*This).default_protocol_handler.IInternetProtocolSink_iface;
        (*This).protocol_handler = &raw mut (*This).default_protocol_handler.IInternetProtocol_iface;
        return hres;
    }

    /* NOTE: IE9 calls it on the new protocol_sink. It doesn't make sense so it seems to be a bug there. */
    IInternetProtocolSink_ReportProgress(
        (*This).protocol_sink,
        BINDSTATUS_LOADINGMIMEHANDLER as ULONG,
        core::ptr::null::<WCHAR>(),
    );

    return S_OK;
}

unsafe extern "C" fn mime_available(This: *mut BindProtocol, mime: LPCWSTR, verified: BOOL) {
    let mut mime_filter: *mut IInternetProtocol = core::ptr::null_mut::<IInternetProtocol>();
    let mut hres: HRESULT;

    free((*This).mime as *mut core::ffi::c_void);
    (*This).mime = wcsdup(mime as *const u16) as LPWSTR;

    if (*This).protocol_handler == core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface)
        && {
            mime_filter = get_mime_filter(mime);
            !mime_filter.is_null()
        }
    {
        hres = handle_mime_filter(This, mime_filter);
        IInternetProtocol_Release(mime_filter);
        if hres < 0 {
            FIXME!("MIME filter failed: %08lx\n", hres);
        }
    }

    if (*This).reported_mime != 0
        || verified != 0
        || ((*This).pi & PI_MIMEVERIFICATION) == 0
    {
        (*This).reported_mime = (TRUE as i32);
        IInternetProtocolSink_ReportProgress((*This).protocol_sink, BINDSTATUS_MIMETYPEAVAILABLE, mime);
    }
}

unsafe extern "C" fn impl_from_IInternetProtocolEx(iface: *mut IInternetProtocolEx) -> *mut BindProtocol {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(BindProtocol, IInternetProtocolEx_iface)) as *mut BindProtocol;
}

unsafe extern "system" fn BindProtocol_QueryInterface(iface: *mut IInternetProtocolEx, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolRoot), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocol), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolEx), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetBindInfo), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetBindInfo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetPriority), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetPriority_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IAuthenticate), riid) != false {
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IServiceProvider), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolSink), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolSink_iface) as *mut core::ffi::c_void;
    } else if !(*This).protocol_unk.is_null() {
        let mut hres: HRESULT = 0;
        hres = IUnknown_QueryInterface((*This).protocol_unk, riid, ppv);
        return hres;
    } else {
        WARN!("not supported interface %s\n", debugstr_guid(riid));
    }

    if (*ppv).is_null() {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BindProtocol_AddRef(iface: *mut IInternetProtocolEx) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "C" fn release_protocol_handler(This: *mut BindProtocol) {
    if !(*This).protocol.is_null() {
        IInternetProtocol_Release((*This).protocol);
        (*This).protocol = core::ptr::null_mut();
    }
    if !(*This).protocol_handler.is_null()
        && (*This).protocol_handler
            != core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface)
    {
        IInternetProtocol_Release((*This).protocol_handler);
        (*This).protocol_handler =
            core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface);
    }
    if !(*This).protocol_sink_handler.is_null()
        && (*This).protocol_sink_handler
            != core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocolSink_iface)
    {
        IInternetProtocolSink_Release((*This).protocol_sink_handler);
        (*This).protocol_sink_handler =
            core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocolSink_iface);
    }
    if !(*This).protocol_unk.is_null() {
        IUnknown_Release((*This).protocol_unk);
        (*This).protocol_unk = core::ptr::null_mut();
    }
}

unsafe extern "system" fn BindProtocol_Release(iface: *mut IInternetProtocolEx) -> ULONG {
    let This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        release_protocol_handler(This);
        if !(*This).redirect_callback.is_null() {
            IBindCallbackRedirect_Release((*This).redirect_callback);
        }
        if !(*This).bind_info.is_null() {
            IInternetBindInfo_Release((*This).bind_info);
        }
        if !(*This).uri.is_null() {
            IUri_Release((*This).uri);
        }
        SysFreeString((*This).display_uri);

        set_binding_sink(
            This,
            core::ptr::null_mut::<IInternetProtocolSink>(),
            core::ptr::null_mut::<IInternetBindInfo>(),
        );

        if !(*This).notif_hwnd.is_null() {
            release_notif_hwnd((*This).notif_hwnd);
        }
        (*(*This).section.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).section));

        free((*This).mime as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn BindProtocol_Start(iface: *mut IInternetProtocolEx, szUrl: LPCWSTR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p %p %08lx %Ix)\n", This, debugstr_w(szUrl as *const WCHAR), pOIProtSink, pOIBindInfo, grfPI, dwReserved);

    hres = CreateUri(szUrl, Uri_CREATE_FILE_USE_DOS_PATH as DWORD, 0 as DWORD_PTR, core::ptr::addr_of_mut!(uri));
    if hres < 0 as HRESULT {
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

unsafe extern "system" fn BindProtocol_Continue(
    iface: *mut IInternetProtocolEx,
    pProtocolData: *mut PROTOCOLDATA,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pProtocolData);
    return IInternetProtocol_Continue((*This).protocol_handler, pProtocolData);
}

unsafe extern "system" fn BindProtocol_Abort(
    iface: *mut IInternetProtocolEx,
    hrReason: HRESULT,
    dwOptions: DWORD,
) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)->(%08lx %08lx)\n", This, hrReason, dwOptions);
    return IInternetProtocol_Abort((*This).protocol_handler, hrReason, dwOptions);
}

unsafe extern "system" fn BindProtocol_Terminate(iface: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)->(%08lx)\n", This, dwOptions);
    return IInternetProtocol_Terminate((*This).protocol_handler, dwOptions);
}

unsafe extern "system" fn BindProtocol_Suspend(iface: *mut IInternetProtocolEx) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn BindProtocol_Resume(iface: *mut IInternetProtocolEx) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn BindProtocol_Read(iface: *mut IInternetProtocolEx, pv: *mut core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);

    if !pcbRead.is_null() {
        *pcbRead = 0;
    }
    return IInternetProtocol_Read((*This).protocol_handler, pv, cb, pcbRead);
}

unsafe extern "system" fn BindProtocol_Seek(iface: *mut IInternetProtocolEx, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn BindProtocol_LockRequest(iface: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);

    return IInternetProtocol_LockRequest((*This).protocol_handler, dwOptions);
}
unsafe extern "system" fn BindProtocol_UnlockRequest(iface: *mut IInternetProtocolEx) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)\n", This);
    return IInternetProtocol_UnlockRequest((*This).protocol_handler);
}

unsafe extern "system" fn BindProtocol_StartEx(
    iface: *mut IInternetProtocolEx,
    pUri: *mut IUri,
    pOIProtSink: *mut IInternetProtocolSink,
    pOIBindInfo: *mut IInternetBindInfo,
    grfPI: DWORD,
    dwReserved: *mut HANDLE,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolEx(iface);
    let mut protocol: *mut IInternetProtocol = core::ptr::null_mut::<IInternetProtocol>();
    let mut protocolex: *mut IInternetProtocolEx = core::ptr::null_mut::<IInternetProtocolEx>();
    let mut priority: *mut IInternetPriority = core::ptr::null_mut::<IInternetPriority>();
    let mut service_provider: *mut IServiceProvider = core::ptr::null_mut::<IServiceProvider>();
    let mut clsid: CLSID = IID_NULL;
    let mut protocol_unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut clsid_str: LPOLESTR = core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("(%p)->(%p %p %p %08lx %p)\n", This, pUri, pOIProtSink, pOIBindInfo, grfPI, dwReserved);

    if pUri.is_null() || pOIProtSink.is_null() || pOIBindInfo.is_null() {
        return E_INVALIDARG;
    }

    (*This).pi = grfPI;

    if !(*This).uri.is_null() {
        SysFreeString((*This).display_uri);
        IUri_Release((*This).uri);
    }
    IUri_AddRef(pUri);
    (*This).uri = pUri;

    hres = IInternetProtocolSink_QueryInterface(
        pOIProtSink,
        core::ptr::addr_of!(IID_IServiceProvider),
        core::ptr::addr_of_mut!(service_provider) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IServiceProvider_QueryService(
            service_provider,
            core::ptr::addr_of!(IID_IInternetProtocol),
            core::ptr::addr_of!(IID_IInternetProtocol),
            core::ptr::addr_of_mut!(protocol) as *mut *mut core::ffi::c_void,
        );
        IServiceProvider_Release(service_provider);
    }

    if protocol.is_null() {
        let mut cf: *mut IClassFactory = core::ptr::null_mut::<IClassFactory>();

        hres = get_protocol_handler(
            pUri,
            core::ptr::addr_of_mut!(clsid),
            core::ptr::addr_of_mut!(cf),
        );
        if hres < 0 {
            return hres;
        }

        hres = IClassFactory_CreateInstance(
            cf,
            core::ptr::addr_of_mut!((*This).IInternetBindInfo_iface) as *mut IUnknown,
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!(protocol_unk) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IUnknown_QueryInterface(
                protocol_unk,
                core::ptr::addr_of!(IID_IInternetProtocol),
                core::ptr::addr_of_mut!(protocol) as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                (*This).protocol_unk = protocol_unk;
            } else {
                IUnknown_Release(protocol_unk);
            }
        } else if hres == CLASS_E_NOAGGREGATION {
            hres = IClassFactory_CreateInstance(
                cf,
                core::ptr::null_mut::<IUnknown>(),
                core::ptr::addr_of!(IID_IInternetProtocol),
                core::ptr::addr_of_mut!(protocol) as *mut *mut core::ffi::c_void,
            );
        }

        IClassFactory_Release(cf);
        if hres < 0 {
            return hres;
        }
    }

    StringFromCLSID(
        core::ptr::addr_of_mut!(clsid),
        core::ptr::addr_of_mut!(clsid_str),
    );
    IInternetProtocolSink_ReportProgress(
        pOIProtSink,
        BINDSTATUS_PROTOCOLCLASSID,
        clsid_str as LPCWSTR,
    );
    CoTaskMemFree(clsid_str as LPVOID);

    (*This).protocol_unk = protocol_unk;
    (*This).protocol = protocol;

    if protocol_unk.is_null() {
        protocol_unk = protocol as *mut IUnknown;
    }

    set_binding_sink(This, pOIProtSink, pOIBindInfo);

    hres = IUnknown_QueryInterface(
        protocol_unk,
        core::ptr::addr_of!(IID_IInternetPriority),
        core::ptr::addr_of_mut!(priority) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IInternetPriority_SetPriority(priority, (*This).priority);
        IInternetPriority_Release(priority);
    }

    hres = IUnknown_QueryInterface(
        protocol_unk,
        core::ptr::addr_of!(IID_IInternetProtocolEx),
        core::ptr::addr_of_mut!(protocolex) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IInternetProtocolEx_StartEx(
            protocolex,
            pUri,
            core::ptr::addr_of_mut!((*This).IInternetProtocolSink_iface),
            core::ptr::addr_of_mut!((*This).IInternetBindInfo_iface),
            0,
            core::ptr::null_mut::<HANDLE>(),
        );
        IInternetProtocolEx_Release(protocolex);
    } else {
        hres = IUri_GetDisplayUri(
            pUri,
            core::ptr::addr_of_mut!((*This).display_uri),
        );
        if hres < 0 {
            return hres;
        }

        hres = IInternetProtocol_Start(
            protocol,
            (*This).display_uri as LPCWSTR,
            core::ptr::addr_of_mut!((*This).IInternetProtocolSink_iface),
            core::ptr::addr_of_mut!((*This).IInternetBindInfo_iface),
            0,
            0,
        );
    }

    if hres >= 0 {
        process_tasks(This);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn set_binding_sink(
    mut This: *mut BindProtocol,
    mut sink: *mut IInternetProtocolSink,
    mut bind_info: *mut IInternetBindInfo,
) {
    let mut prev_sink: *mut IInternetProtocolSink = core::ptr::null_mut();
    let mut service_provider: *mut IServiceProvider = core::ptr::null_mut();

    if !sink.is_null() {
        IInternetProtocolSink_AddRef(sink);
    }
    prev_sink = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*This).protocol_sink) as *mut *mut core::ffi::c_void,
        sink as *mut core::ffi::c_void,
    ) as *mut IInternetProtocolSink;
    if !prev_sink.is_null() {
        IInternetProtocolSink_Release(prev_sink);
    }

    if !sink.is_null() {
        IInternetProtocolSink_QueryInterface(
            sink,
            core::ptr::addr_of!(IID_IServiceProvider),
            core::ptr::addr_of_mut!(service_provider) as *mut *mut core::ffi::c_void,
        );
    }
    service_provider = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*This).service_provider) as *mut *mut core::ffi::c_void,
        service_provider as *mut core::ffi::c_void,
    ) as *mut IServiceProvider;
    if !service_provider.is_null() {
        IServiceProvider_Release(service_provider);
    }

    if !bind_info.is_null() {
        IInternetBindInfo_AddRef(bind_info);
    }
    bind_info = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*This).bind_info) as *mut *mut core::ffi::c_void,
        bind_info as *mut core::ffi::c_void,
    ) as *mut IInternetBindInfo;
    if !bind_info.is_null() {
        IInternetBindInfo_Release(bind_info);
    }
}

unsafe extern "C" fn impl_from_IInternetProtocol(iface: *mut IInternetProtocol) -> *mut BindProtocol {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(BindProtocol, default_protocol_handler.IInternetProtocol_iface),
    ) as *mut BindProtocol;
}

unsafe extern "system" fn ProtocolHandler_QueryInterface(iface: *mut IInternetProtocol, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocol(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolRoot), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocol), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolSink), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocolSink_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IInternetProtocol_AddRef(iface);
        return S_OK;
    }

    WARN!("not supported interface %s\n", debugstr_guid(riid as *const _GUID));
    return E_NOINTERFACE;
}

unsafe extern "system" fn ProtocolHandler_AddRef(iface: *mut IInternetProtocol) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn ProtocolHandler_Release(iface: *mut IInternetProtocol) -> ULONG {
    let This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}
unsafe extern "system" fn ProtocolHandler_Start(
    iface: *mut IInternetProtocol,
    szUrl: LPCWSTR,
    pOIProtSink: *mut IInternetProtocolSink,
    pOIBindInfo: *mut IInternetBindInfo,
    grfPI: DWORD,
    dwReserved: HANDLE_PTR,
) -> HRESULT {
    ERR!("Should not be called\n");
    E_NOTIMPL
}

unsafe extern "system" fn ProtocolHandler_Continue(iface: *mut IInternetProtocol, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    let mut protocol: *mut IInternetProtocol = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    /* FIXME: This should not be needed. */
    if (*This).protocol.is_null() {
        if (*This).protocol_unk.is_null() {
            return E_FAIL;
        }
        hres = IUnknown_QueryInterface(
            (*This).protocol_unk,
            &raw const IID_IInternetProtocol,
            &raw mut protocol as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            return E_FAIL;
        }
    }

    hres = IInternetProtocol_Continue(
        if !protocol.is_null() { protocol } else { (*This).protocol },
        pProtocolData,
    );

    free(pProtocolData as *mut core::ffi::c_void);
    if !protocol.is_null() {
        IInternetProtocol_Release(protocol);
    }
    return hres;
}

unsafe extern "system" fn ProtocolHandler_Abort(
    iface: *mut IInternetProtocol,
    hrReason: HRESULT,
    dwOptions: DWORD,
) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocol(iface);

    if !(*This).protocol.is_null() && (*This).reported_result == 0 {
        return IInternetProtocol_Abort((*This).protocol, hrReason, dwOptions);
    }

    return S_OK;
}

unsafe extern "system" fn ProtocolHandler_Terminate(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocol(iface);

    if (*This).reported_result == 0 {
        return E_FAIL;
    }

    /* This may get released in Terminate call. */
    IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));

    if !(*This).protocol.is_null() {
        IInternetProtocol_Terminate((*This).protocol, 0);

        if !(*This).protocol_unk.is_null() {
            IInternetProtocol_Release((*This).protocol);
            (*This).protocol = core::ptr::null_mut();
        }
    }

    set_binding_sink(This, core::ptr::null_mut(), core::ptr::null_mut());

    if !(*This).bind_info.is_null() {
        IInternetBindInfo_Release((*This).bind_info);
        (*This).bind_info = core::ptr::null_mut();
    }

    if !(*This).redirect_callback.is_null() {
        IBindCallbackRedirect_Release((*This).redirect_callback);
        (*This).redirect_callback = core::ptr::null_mut();
    }

    IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
    return S_OK;
}

unsafe extern "system" fn ProtocolHandler_Suspend(mut iface: *mut IInternetProtocol) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolHandler_Resume(iface: *mut IInternetProtocol) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolHandler_Read(iface: *mut IInternetProtocol, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    let mut read: ULONG = 0;
    let mut hres: HRESULT = S_OK;

    if (*This).buf_size != 0 {
        read = min!(cb, (*This).buf_size);
        memcpy(pv, (*This).buf as *const ::core::ffi::c_void, read as usize);

        if read == (*This).buf_size {
            free((*This).buf as *mut ::core::ffi::c_void);
            (*This).buf = core::ptr::null_mut();
        } else {
            memmove(
                (*This).buf as *mut ::core::ffi::c_void,
                (*This).buf.add(cb as usize) as *const ::core::ffi::c_void,
                ((*This).buf_size - cb) as usize,
            );
        }

        (*This).buf_size -= read;
    }

    if read < cb {
        let mut protocol: *mut IInternetProtocol = core::ptr::null_mut();
        let mut cread: ULONG = 0;

        /* FIXME: We shouldn't need it, but out binding code currently depends on it. */
        if (*This).protocol.is_null() && !(*This).protocol_unk.is_null() {
            hres = IUnknown_QueryInterface(
                (*This).protocol_unk,
                core::ptr::addr_of!(IID_IInternetProtocol),
                core::ptr::addr_of_mut!(protocol) as *mut *mut ::core::ffi::c_void,
            );
            if hres < 0 {
                return E_ABORT;
            }
        } else {
            protocol = (*This).protocol;
        }

        if is_apartment_thread(This) != 0 {
            (*This).continue_call += 1;
        }
        hres = IInternetProtocol_Read(
            protocol,
            (pv as *mut BYTE).add(read as usize) as *mut ::core::ffi::c_void,
            cb - read,
            core::ptr::addr_of_mut!(cread),
        );
        if is_apartment_thread(This) != 0 {
            (*This).continue_call -= 1;
        }
        read += cread;

        if (*This).protocol.is_null() {
            IInternetProtocol_Release(protocol);
        }
    }

    *pcbRead = read;
    return hres;
}

unsafe extern "system" fn ProtocolHandler_Seek(
    iface: *mut IInternetProtocol,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    WINE_FIXME!("(%p)->(%ld %ld %p)\n", This, dlibMove.u.LowPart, dwOrigin, plibNewPosition);
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolHandler_LockRequest(iface: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocol(iface);
    TRACE!("(%p)->(%08lx)\n", This, dwOptions);
    return IInternetProtocol_LockRequest((*This).protocol, dwOptions);
}

unsafe extern "system" fn ProtocolHandler_UnlockRequest(iface: *mut IInternetProtocol) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocol(iface);

    if !(*This).protocol.is_null() {
        return IInternetProtocol_UnlockRequest((*This).protocol);
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_IInternetProtocolSinkHandler(
    iface: *mut IInternetProtocolSink,
) -> *mut BindProtocol {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(BindProtocol, default_protocol_handler.IInternetProtocolSink_iface),
    ) as *mut BindProtocol;
}

unsafe extern "system" fn ProtocolSinkHandler_QueryInterface(iface: *mut IInternetProtocolSink, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);
    return IInternetProtocol_QueryInterface(core::ptr::addr_of_mut!((*This).default_protocol_handler.IInternetProtocol_iface), riid, ppvObject);
}

unsafe extern "system" fn ProtocolSinkHandler_AddRef(iface: *mut IInternetProtocolSink) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn ProtocolSinkHandler_Release(iface: *mut IInternetProtocolSink) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn ProtocolSinkHandler_Switch(iface: *mut IInternetProtocolSink, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);

    if (*This).protocol_sink.is_null() {
        IInternetProtocol_Continue((*This).protocol_handler, pProtocolData);
        return S_OK;
    }

    return IInternetProtocolSink_Switch((*This).protocol_sink, pProtocolData);
}

unsafe extern "system" fn ProtocolSinkHandler_ReportProgress(iface: *mut IInternetProtocolSink, status_code: ULONG, status_text: LPCWSTR) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);
    TRACE!("(%p)->(%s %s)\n", This, debugstr_bindstatus(status_code), debugstr_w(status_text));

    if (*This).protocol_sink.is_null() {
        return S_OK;
    }

    if status_code == BINDSTATUS_FINDINGRESOURCE
        || status_code == BINDSTATUS_CONNECTING
        || status_code == BINDSTATUS_REDIRECTING
        || status_code == BINDSTATUS_SENDINGREQUEST
        || status_code == BINDSTATUS_CACHEFILENAMEAVAILABLE
        || status_code == BINDSTATUS_DIRECTBIND
        || status_code == BINDSTATUS_ACCEPTRANGES
        || status_code == BINDSTATUS_DECODING
    {
        IInternetProtocolSink_ReportProgress((*This).protocol_sink, status_code, status_text);
    } else if status_code == BINDSTATUS_BEGINDOWNLOADDATA {
        IInternetProtocolSink_ReportData((*This).protocol_sink, (*This).bscf, (*This).progress, (*This).progress_max);
    } else if status_code == BINDSTATUS_MIMETYPEAVAILABLE {
        mime_available(This, status_text, (FALSE as i32));
    } else if status_code == BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE {
        mime_available(This, status_text, (TRUE as i32));
    } else {
        FIXME!("unsupported ulStatusCode %lu\n", status_code);
    }

    return S_OK;
}

unsafe extern "C" fn report_data(This: *mut BindProtocol) -> HRESULT {
    let mut bscf: DWORD = (*This).bscf;
    let mut hres: HRESULT = 0;

    if ((*This).pi & PI_MIMEVERIFICATION) != 0 && (*This).reported_mime == 0 {
        let mut buf: [BYTE; BUFFER_SIZE] = [0; BUFFER_SIZE];
        let mut read: DWORD = 0;
        let mut mime: LPWSTR = core::ptr::null_mut();

        loop {
            read = 0;
            hres = IInternetProtocol_Read(
                (*This).protocol,
                core::ptr::addr_of_mut!(buf) as *mut BYTE as *mut core::ffi::c_void,
                (core::mem::size_of::<[BYTE; BUFFER_SIZE]>() as DWORD)
                    .wrapping_sub((*This).buf_size),
                core::ptr::addr_of_mut!(read),
            );
            if (hres < 0) && hres != E_PENDING {
                return hres;
            }

            if (*This).buf.is_null() {
                (*This).buf = malloc(BUFFER_SIZE) as *mut BYTE;
                if (*This).buf.is_null() {
                    return E_OUTOFMEMORY;
                }
            } else if read.wrapping_add((*This).buf_size) > (BUFFER_SIZE as u32) {
                let mut tmp: *mut BYTE = core::ptr::null_mut();

                tmp = realloc(
                    (*This).buf as *mut core::ffi::c_void,
                    read.wrapping_add((*This).buf_size) as size_t,
                ) as *mut BYTE;
                if tmp.is_null() {
                    return E_OUTOFMEMORY;
                }
                (*This).buf = tmp;
            }

            memcpy(
                (*This).buf.offset((*This).buf_size as isize) as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(buf) as *const core::ffi::c_void,
                read as size_t,
            );
            (*This).buf_size = (*This).buf_size.wrapping_add(read);

            if !(((*This).buf_size < (MIME_TEST_SIZE as u32)) && hres == S_OK) {
                break;
            }
        }

        if ((*This).buf_size < (MIME_TEST_SIZE as u32)) && hres != S_FALSE {
            return S_OK;
        }

        bscf = BSCF_FIRSTDATANOTIFICATION;
        if hres == S_FALSE {
            bscf |= BSCF_LASTDATANOTIFICATION | BSCF_DATAFULLYAVAILABLE;
        }

        if (*This).reported_mime == 0 {
            let mut raw_uri: BSTR = core::ptr::null_mut();

            hres = IUri_GetRawUri((*This).uri, core::ptr::addr_of_mut!(raw_uri));
            if hres < 0 {
                return hres;
            }

            hres = FindMimeFromData(
                core::ptr::null_mut(),
                raw_uri,
                (*This).buf as LPVOID,
                if (*This).buf_size < MIME_TEST_SIZE as DWORD {
                    (*This).buf_size
                } else {
                    MIME_TEST_SIZE as DWORD
                },
                (*This).mime,
                0,
                core::ptr::addr_of_mut!(mime),
                0,
            );
            SysFreeString(raw_uri);
            if hres < 0 {
                return hres;
            }

            free((*This).mime as *mut core::ffi::c_void);
            (*This).mime = wcsdup(mime as *const WCHAR) as LPWSTR;
            CoTaskMemFree(mime as LPVOID);
            (*This).reported_mime = (TRUE as i32);
            if !(*This).protocol_sink.is_null() {
                IInternetProtocolSink_ReportProgress(
                    (*This).protocol_sink,
                    BINDSTATUS_MIMETYPEAVAILABLE,
                    (*This).mime as LPCWSTR,
                );
            }
        }
    }

    if (*This).protocol_sink.is_null() {
        return S_OK;
    }

    return IInternetProtocolSink_ReportData(
        (*This).protocol_sink,
        bscf,
        (*This).progress,
        (*This).progress_max,
    );
}

unsafe extern "system" fn ProtocolSinkHandler_ReportData(
    iface: *mut IInternetProtocolSink,
    bscf: DWORD,
    progress: ULONG,
    progress_max: ULONG,
) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);
    let mut hres: HRESULT;

    (*This).bscf = bscf;
    (*This).progress = progress;
    (*This).progress_max = progress_max;

    if (*This).protocol_sink.is_null() {
        return S_OK;
    }

    if is_apartment_thread(This) != 0 {
        (*This).continue_call = (*This).continue_call.wrapping_add(1);
    }

    hres = report_data(This);

    if is_apartment_thread(This) != 0 {
        (*This).continue_call = (*This).continue_call.wrapping_sub(1);
        process_tasks(This);
    }
    return hres;
}

unsafe extern "C" fn handle_redirect(This: *mut BindProtocol, url: *const WCHAR) -> HRESULT {
    let mut hres: HRESULT = 0;

    if !(*This).redirect_callback.is_null() {
        let mut cancel: VARIANT_BOOL = VARIANT_FALSE;
        IBindCallbackRedirect_Redirect((*This).redirect_callback, url as LPCWSTR, &raw mut cancel);
        if cancel != 0 {
            return INET_E_REDIRECT_FAILED;
        }
    }

    if !(*This).protocol_sink.is_null() {
        hres = IInternetProtocolSink_ReportProgress(
            (*This).protocol_sink,
            BINDSTATUS_REDIRECTING as ::core::ffi::c_int as ULONG,
            url as LPCWSTR,
        );
        if hres < 0 {
            return hres;
        }
    }

    // should this be done in StartEx?
    IInternetProtocol_Terminate((*This).protocol, 0);
    release_protocol_handler(This);

    return IInternetProtocolEx_Start(
        &raw mut (*This).IInternetProtocolEx_iface,
        url as LPCWSTR,
        (*This).protocol_sink,
        (*This).bind_info,
        (*This).pi,
        0,
    );
}

unsafe extern "system" fn ProtocolSinkHandler_ReportResult(
    iface: *mut IInternetProtocolSink,
    mut hrResult: HRESULT,
    dwError: DWORD,
    mut szResult: LPCWSTR,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSinkHandler(iface);

    if hrResult == INET_E_REDIRECT_FAILED {
        hrResult = handle_redirect(This, szResult);
        if hrResult == S_OK {
            return S_OK;
        }
        szResult = core::ptr::null();
    }

    if !(*This).protocol_sink.is_null() {
        return IInternetProtocolSink_ReportResult((*This).protocol_sink, hrResult, dwError, szResult);
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_IInternetBindInfo(iface: *mut IInternetBindInfo) -> *mut BindProtocol {
    return CONTAINING_RECORD!(iface, BindProtocol, IInternetBindInfo_iface);
}

unsafe extern "system" fn BindInfo_QueryInterface(iface: *mut IInternetBindInfo, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetBindInfo(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn BindInfo_AddRef(iface: *mut IInternetBindInfo) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetBindInfo(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn BindInfo_Release(iface: *mut IInternetBindInfo) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetBindInfo(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn BindInfo_GetBindInfo(
    iface: *mut IInternetBindInfo,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetBindInfo(iface);
    let mut hres: HRESULT;

    hres = IInternetBindInfo_GetBindInfo((*This).bind_info, grfBINDF, pbindinfo);
    if hres < 0 {
        WARN!("GetBindInfo failed: %08lx\n", hres);
        return hres;
    }

    if ((*pbindinfo).dwOptions & (BINDINFO_OPTIONS_DISABLEAUTOREDIRECTS as DWORD) != 0) && (*This).redirect_callback.is_null() {
        let mut service_provider: *mut IServiceProvider = core::ptr::null_mut::<IServiceProvider>();

        hres = IInternetProtocolSink_QueryInterface(
            (*This).protocol_sink,
            &raw const IID_IServiceProvider,
            &raw mut service_provider as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IServiceProvider_QueryService(
                service_provider,
                &raw const IID_IBindCallbackRedirect,
                &raw const IID_IBindCallbackRedirect,
                &raw mut (*This).redirect_callback as *mut *mut core::ffi::c_void,
            );
            IServiceProvider_Release(service_provider);
        }
    }

    *grfBINDF |= BINDF_FROMURLMON as DWORD;
    return hres;
}

unsafe extern "system" fn BindInfo_GetBindString(iface: *mut IInternetBindInfo, ulStringType: ULONG, ppwzStr: *mut LPOLESTR, cEl: ULONG, pcElFetched: *mut ULONG) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetBindInfo(iface);

    return IInternetBindInfo_GetBindString((*This).bind_info, ulStringType, ppwzStr, cEl, pcElFetched);
}

unsafe extern "C" fn impl_from_IInternetPriority(iface: *mut IInternetPriority) -> *mut BindProtocol {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BindProtocol, IInternetPriority_iface)) as *mut BindProtocol;
}

unsafe extern "system" fn InternetPriority_QueryInterface(iface: *mut IInternetPriority, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn InternetPriority_AddRef(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn InternetPriority_Release(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn InternetPriority_SetPriority(iface: *mut IInternetPriority, nPriority: LONG) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetPriority(iface);

    (*This).priority = nPriority;
    return S_OK;
}

unsafe extern "system" fn InternetPriority_GetPriority(iface: *mut IInternetPriority, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetPriority(iface);

    *pnPriority = (*This).priority;
    return S_OK;
}

unsafe extern "C" fn impl_from_IInternetProtocolSink(
    iface: *mut IInternetProtocolSink,
) -> *mut BindProtocol {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(BindProtocol, IInternetProtocolSink_iface),
    ) as *mut BindProtocol;
}

unsafe extern "system" fn BPInternetProtocolSink_QueryInterface(iface: *mut IInternetProtocolSink, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn BPInternetProtocolSink_AddRef(iface: *mut IInternetProtocolSink) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn BPInternetProtocolSink_Release(iface: *mut IInternetProtocolSink) -> ULONG {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "C" fn switch_proc(bind: *mut BindProtocol, t: *mut task_header_t) {
    let mut task: *mut switch_task_t = t as *mut switch_task_t;

    IInternetProtocol_Continue((*bind).protocol_handler, (*task).data);

    free(task as *mut core::ffi::c_void);
}

unsafe extern "system" fn BPInternetProtocolSink_Switch(
    iface: *mut IInternetProtocolSink,
    pProtocolData: *mut PROTOCOLDATA,
) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);
    let mut data: *mut PROTOCOLDATA;

    data = malloc(core::mem::size_of::<PROTOCOLDATA>() as usize) as *mut PROTOCOLDATA;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        data as *mut core::ffi::c_void,
        pProtocolData as *const core::ffi::c_void,
        core::mem::size_of::<PROTOCOLDATA>() as usize,
    );

    if ((*This).pi & PI_APARTMENTTHREADED != 0 && (*pProtocolData).grfFlags & PI_FORCE_ASYNC != 0)
        || do_direct_notif(This) == 0
    {
        let mut task: *mut switch_task_t;

        task = malloc(core::mem::size_of::<switch_task_t>() as usize) as *mut switch_task_t;
        if task.is_null() {
            free(data as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }

        (*task).data = data;

        push_task(This, core::ptr::addr_of_mut!((*task).header), Some(switch_proc));
        return S_OK;
    }

    return IInternetProtocolSink_Switch((*This).protocol_sink_handler, data);
}

unsafe extern "C" fn on_progress_proc(This: *mut BindProtocol, t: *mut task_header_t) {
    let task: *mut on_progress_task_t = t as *mut on_progress_task_t;

    IInternetProtocolSink_ReportProgress((*This).protocol_sink_handler, (*task).status_code, (*task).status_text as LPCWSTR);

    free((*task).status_text as *mut ::core::ffi::c_void);
    free(task as *mut ::core::ffi::c_void);
}
unsafe extern "system" fn BPInternetProtocolSink_ReportProgress(
    mut iface: *mut IInternetProtocolSink,
    mut ulStatusCode: ULONG,
    mut szStatusText: LPCWSTR,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);
    if do_direct_notif(This) != 0 {
        IInternetProtocolSink_ReportProgress(
            (*This).protocol_sink_handler,
            ulStatusCode,
            szStatusText,
        );
    } else {
        let mut task: *mut on_progress_task_t = ::core::ptr::null_mut::<on_progress_task_t>();
        task = malloc(::core::mem::size_of::<on_progress_task_t>() as size_t)
            as *mut on_progress_task_t;
        (*task).status_code = ulStatusCode;
        (*task).status_text = wcsdup(szStatusText as *const wchar_t) as LPWSTR;
        push_task(
            This,
            core::ptr::addr_of_mut!((*task).header),
            Some(
                on_progress_proc
                    as unsafe extern "C" fn(*mut BindProtocol, *mut task_header_t) -> (),
            ),
        );
    }
    return S_OK;
}

unsafe extern "C" fn report_data_proc(This: *mut BindProtocol, t: *mut task_header_t) {
    let task: *mut report_data_task_t = t as *mut report_data_task_t;

    IInternetProtocolSink_ReportData(
        (*This).protocol_sink_handler,
        (*task).bscf,
        (*task).progress,
        (*task).progress_max,
    );

    free(task as *mut core::ffi::c_void);
}

unsafe extern "system" fn BPInternetProtocolSink_ReportData(iface: *mut IInternetProtocolSink, grfBSCF: DWORD, ulProgress: ULONG, ulProgressMax: ULONG) -> HRESULT {
    let This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);

    if (*This).protocol_sink.is_null() {
        return S_OK;
    }

    if do_direct_notif(This) == 0 {
        let mut task: *mut report_data_task_t;

        task = malloc(core::mem::size_of::<report_data_task_t>() as size_t) as *mut report_data_task_t;
        if task.is_null() {
            return E_OUTOFMEMORY;
        }

        (*task).bscf = grfBSCF;
        (*task).progress = ulProgress;
        (*task).progress_max = ulProgressMax;

        push_task(This, core::ptr::addr_of_mut!((*task).header), Some(report_data_proc as unsafe extern "C" fn(*mut BindProtocol, *mut task_header_t) -> ()));
        return S_OK;
    }

    return IInternetProtocolSink_ReportData((*This).protocol_sink_handler, grfBSCF, ulProgress, ulProgressMax);
}

unsafe extern "C" fn report_result_proc(This: *mut BindProtocol, t: *mut task_header_t) {
    let task: *mut report_result_task_t = t as *mut report_result_task_t;

    IInternetProtocolSink_ReportResult((*This).protocol_sink_handler, (*task).hres, (*task).err, (*task).str as LPCWSTR);

    free((*task).str as *mut ::core::ffi::c_void);
    free(task as *mut ::core::ffi::c_void);
}
unsafe extern "system" fn BPInternetProtocolSink_ReportResult(
    mut iface: *mut IInternetProtocolSink,
    mut hrResult: HRESULT,
    mut dwError: DWORD,
    mut szResult: LPCWSTR,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IInternetProtocolSink(iface);
    WINE_TRACE!("(%p)->(%08lx %ld %s)\n", This, hrResult, dwError, debugstr_w(szResult as *const WCHAR));
    if (*This).protocol_sink.is_null() {
        return E_FAIL;
    }
    (*This).reported_result = (TRUE as i32);
    if do_direct_notif(This) == 0 {
        let mut task: *mut report_result_task_t = core::ptr::null_mut::<report_result_task_t>();
        task = malloc(core::mem::size_of::<report_result_task_t>() as size_t)
            as *mut report_result_task_t;
        if task.is_null() {
            return E_OUTOFMEMORY;
        }
        (*task).hres = hrResult;
        (*task).err = dwError;
        (*task).str = wcsdup(szResult as *const wchar_t) as LPWSTR;
        push_task(
            This,
            &raw mut (*task).header,
            Some(
                report_result_proc
                    as unsafe extern "C" fn(*mut BindProtocol, *mut task_header_t) -> (),
            ),
        );
        return S_OK;
    }
    return IInternetProtocolSink_ReportResult(
        (*This).protocol_sink_handler,
        hrResult,
        dwError,
        szResult,
    );
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut BindProtocol {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(BindProtocol, IServiceProvider_iface))
        as *mut BindProtocol;
}

unsafe extern "system" fn BPServiceProvider_QueryInterface(iface: *mut IServiceProvider, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IServiceProvider(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn BPServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut BindProtocol = impl_from_IServiceProvider(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn BPServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut BindProtocol = impl_from_IServiceProvider(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn BPServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: REFGUID,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BindProtocol = impl_from_IServiceProvider(iface);
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);
    if (*This).service_provider.is_null() {
        return E_NOINTERFACE;
    }
    return IServiceProvider_QueryService((*This).service_provider, guidService, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn create_binding_protocol(protocol: *mut *mut BindProtocol) -> HRESULT {
    let mut ret: *mut BindProtocol = calloc((1 as usize) as _, (core::mem::size_of::<BindProtocol>() as usize) as _) as *mut BindProtocol;

    (*ret).IInternetProtocolEx_iface.lpVtbl = core::ptr::addr_of!(BindProtocolVtbl);
    (*ret).IInternetBindInfo_iface.lpVtbl = core::ptr::addr_of!(InternetBindInfoVtbl);
    (*ret).IInternetPriority_iface.lpVtbl = core::ptr::addr_of!(InternetPriorityVtbl);
    (*ret).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(ServiceProviderVtbl);
    (*ret).IInternetProtocolSink_iface.lpVtbl = core::ptr::addr_of!(InternetProtocolSinkVtbl);

    (*ret).default_protocol_handler.IInternetProtocol_iface.lpVtbl = core::ptr::addr_of!(InternetProtocolHandlerVtbl);
    (*ret).default_protocol_handler.IInternetProtocolSink_iface.lpVtbl = core::ptr::addr_of!(InternetProtocolSinkHandlerVtbl);

    (*ret).ref_ = 1 as LONG;
    (*ret).apartment_thread = GetCurrentThreadId();
    (*ret).notif_hwnd = get_notif_hwnd();
    (*ret).protocol_handler = core::ptr::addr_of_mut!((*ret).default_protocol_handler.IInternetProtocol_iface);
    (*ret).protocol_sink_handler = core::ptr::addr_of_mut!((*ret).default_protocol_handler.IInternetProtocolSink_iface);
    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*ret).section), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*ret).section.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = concat!(file!(), ": BindProtocol.section\0").as_ptr() as DWORD_PTR;

    URLMON_LockModule();

    *protocol = ret;
    return S_OK;
}

// COM vtable tables — generated from bindprot.c by vtbl_gen.py
/// bindprot.c:584 `static const IInternetProtocolExVtbl BindProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindProtocolVtbl: IInternetProtocolExVtbl = IInternetProtocolExVtbl {
    QueryInterface: Some(BindProtocol_QueryInterface),
    AddRef: Some(BindProtocol_AddRef),
    Release: Some(BindProtocol_Release),
    Start: Some(BindProtocol_Start),
    Continue: Some(BindProtocol_Continue),
    Abort: Some(BindProtocol_Abort),
    Terminate: Some(BindProtocol_Terminate),
    Suspend: Some(BindProtocol_Suspend),
    Resume: Some(BindProtocol_Resume),
    Read: Some(BindProtocol_Read),
    Seek: Some(BindProtocol_Seek),
    LockRequest: Some(BindProtocol_LockRequest),
    UnlockRequest: Some(BindProtocol_UnlockRequest),
    StartEx: Some(BindProtocol_StartEx),
};

/// bindprot.c:823 `static const IInternetProtocolVtbl InternetProtocolHandlerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetProtocolHandlerVtbl: IInternetProtocolVtbl = IInternetProtocolVtbl {
    QueryInterface: Some(ProtocolHandler_QueryInterface),
    AddRef: Some(ProtocolHandler_AddRef),
    Release: Some(ProtocolHandler_Release),
    Start: Some(ProtocolHandler_Start),
    Continue: Some(ProtocolHandler_Continue),
    Abort: Some(ProtocolHandler_Abort),
    Terminate: Some(ProtocolHandler_Terminate),
    Suspend: Some(ProtocolHandler_Suspend),
    Resume: Some(ProtocolHandler_Resume),
    Read: Some(ProtocolHandler_Read),
    Seek: Some(ProtocolHandler_Seek),
    LockRequest: Some(ProtocolHandler_LockRequest),
    UnlockRequest: Some(ProtocolHandler_UnlockRequest),
};

/// bindprot.c:1058 `static const IInternetProtocolSinkVtbl InternetProtocolSinkHandlerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetProtocolSinkHandlerVtbl: IInternetProtocolSinkVtbl = IInternetProtocolSinkVtbl {
    QueryInterface: Some(ProtocolSinkHandler_QueryInterface),
    AddRef: Some(ProtocolSinkHandler_AddRef),
    Release: Some(ProtocolSinkHandler_Release),
    Switch: Some(ProtocolSinkHandler_Switch),
    ReportProgress: Some(ProtocolSinkHandler_ReportProgress),
    ReportData: Some(ProtocolSinkHandler_ReportData),
    ReportResult: Some(ProtocolSinkHandler_ReportResult),
};

/// bindprot.c:1131 `static const IInternetBindInfoVtbl InternetBindInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetBindInfoVtbl: IInternetBindInfoVtbl = IInternetBindInfoVtbl {
    QueryInterface: Some(BindInfo_QueryInterface),
    AddRef: Some(BindInfo_AddRef),
    Release: Some(BindInfo_Release),
    GetBindInfo: Some(BindInfo_GetBindInfo),
    GetBindString: Some(BindInfo_GetBindString),
};

/// bindprot.c:1183 `static const IInternetPriorityVtbl InternetPriorityVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetPriorityVtbl: IInternetPriorityVtbl = IInternetPriorityVtbl {
    QueryInterface: Some(InternetPriority_QueryInterface),
    AddRef: Some(InternetPriority_AddRef),
    Release: Some(InternetPriority_Release),
    SetPriority: Some(InternetPriority_SetPriority),
    GetPriority: Some(InternetPriority_GetPriority),
};

/// bindprot.c:1399 `static const IInternetProtocolSinkVtbl InternetProtocolSinkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetProtocolSinkVtbl: IInternetProtocolSinkVtbl = IInternetProtocolSinkVtbl {
    QueryInterface: Some(BPInternetProtocolSink_QueryInterface),
    AddRef: Some(BPInternetProtocolSink_AddRef),
    Release: Some(BPInternetProtocolSink_Release),
    Switch: Some(BPInternetProtocolSink_Switch),
    ReportProgress: Some(BPInternetProtocolSink_ReportProgress),
    ReportData: Some(BPInternetProtocolSink_ReportData),
    ReportResult: Some(BPInternetProtocolSink_ReportResult),
};

/// bindprot.c:1446 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(BPServiceProvider_QueryInterface),
    AddRef: Some(BPServiceProvider_AddRef),
    Release: Some(BPServiceProvider_Release),
    QueryService: Some(BPServiceProvider_QueryService),
};
