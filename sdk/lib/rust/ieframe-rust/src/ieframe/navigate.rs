use crate::ieframe::dochost::abort_dochost_tasks;
use crate::ieframe::dochost::create_doc_view_hwnd;
use crate::ieframe::dochost::deactivate_document;
use crate::ieframe::dochost::dochost_object_available;
use crate::ieframe::dochost::on_commandstate_change;
use crate::ieframe::dochost::push_dochost_task;
use crate::ieframe::dochost::set_doc_state;
use crate::ieframe::dochost::update_navigation_commands;
use crate::ieframe::events::call_sink;
use crate::ieframe::iehtmlwnd::get_window;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0A39EF0CC344: [u16; 17] = [
    0x0045u16, 0x0052, 0x0052, 0x004F, 0x0052, 0x002E, 0x0048, 0x0054, 0x004D, 0x003F, 0x0030,
    0x0078, 0x0025, 0x0030, 0x0038, 0x0078, 0x0000,
];
pub static RUSTCONV_WSTR_1158FD0FC31D: [u16; 27] = [
    0x0072u16, 0x0065, 0x0073, 0x003A, 0x002F, 0x002F, 0x0025, 0x0073, 0x005C, 0x0073, 0x0068,
    0x0064, 0x006F, 0x0063, 0x006C, 0x0063, 0x002E, 0x0064, 0x006C, 0x006C, 0x002F, 0x0025, 0x0073,
    0x0023, 0x0025, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_7993BEF0EA07: [u16; 14] = [
    0x005Cu16, 0x0073, 0x0068, 0x0064, 0x006F, 0x0063, 0x006C, 0x0063, 0x002E, 0x0064, 0x006C,
    0x006C, 0x002F, 0x0000,
];
pub static RUSTCONV_WSTR_C7C79B8573FF: [u16; 18] = [
    0x0045u16, 0x0052, 0x0052, 0x004F, 0x0052, 0x002E, 0x0048, 0x0054, 0x004D, 0x003F, 0x0048,
    0x0054, 0x0054, 0x0050, 0x0020, 0x0025, 0x0075, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static SZ_HTML_CLIENTSITE_OBJECTPARAM: [WCHAR; 39] = [
    '{' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '4' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    '6' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    '}' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct BindStatusCallback {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub IHttpNegotiate_iface: IHttpNegotiate,
    pub IHttpSecurity_iface: IHttpSecurity,

    pub ref_: LONG,

    pub doc_host: *mut DocHost,
    pub binding: *mut IBinding,

    pub url: BSTR,
    pub post_data: HGLOBAL,
    pub headers: BSTR,
    pub post_data_len: ULONG,
}
pub type PBindStatusCallback = *mut BindStatusCallback;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct task_doc_navigate_t {
    pub header: task_header_t,
    pub url: BSTR,
    pub headers: BSTR,
    pub post_data: *mut SAFEARRAY,
    pub async_notif: BOOL,
}
pub type Ptask_doc_navigate_t = *mut task_doc_navigate_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct task_navigate_bsc_t {
    pub header: task_header_t,
    pub bsc: *mut BindStatusCallback,
}
pub type Ptask_navigate_bsc_t = *mut task_navigate_bsc_t;
unsafe extern "C" fn dump_BINDINFO(bi: *mut BINDINFO) {
    static mut BINDINFOF_str: [*const i8; 3] = [
        b"#0\0".as_ptr() as *const i8,
        b"BINDINFOF_URLENCODESTGMEDDATA\0".as_ptr() as *const i8,
        b"BINDINFOF_URLENCODEDEXTRAINFO\0".as_ptr() as *const i8,
    ];
    static mut BINDVERB_str: [*const i8; 4] = [
        b"BINDVERB_GET\0".as_ptr() as *const i8,
        b"BINDVERB_POST\0".as_ptr() as *const i8,
        b"BINDVERB_PUT\0".as_ptr() as *const i8,
        b"BINDVERB_CUSTOM\0".as_ptr() as *const i8,
    ];
    WINE_TRACE!("\nBINDINFO = {\n    %ld, %s,\n    {%ld, %p, %p},\n    %s,\n    %s,\n    %s,\n    %ld, %08lx, %ld, %ld\n    {%ld %p %x},\n    %s\n    %p, %ld\n}\n", (*bi).cbSize, debugstr_w((*bi).szExtraInfo as *const WCHAR), (*bi).stgmedData.tymed, (*bi).stgmedData.__bindgen_anon_1.hGlobal, (*bi).stgmedData.pUnkForRelease, if (*bi).grfBindInfoF > BINDINFOF_URLENCODEDEXTRAINFO as i32 as DWORD { b"unknown\0".as_ptr() as *const i8 } else { BINDINFOF_str[(*bi).grfBindInfoF as usize] }, if (*bi).dwBindVerb > BINDVERB_CUSTOM as i32 as DWORD { b"unknown\0".as_ptr() as *const i8 } else { BINDVERB_str[(*bi).dwBindVerb as usize] }, debugstr_w((*bi).szCustomVerb as *const WCHAR), (*bi).cbstgmedData, (*bi).dwOptions, (*bi).dwOptionsFlags, (*bi).dwCodePage, (*bi).securityAttributes.nLength, (*bi).securityAttributes.lpSecurityDescriptor, (*bi).securityAttributes.bInheritHandle, debugstr_guid(core::ptr::addr_of_mut!((*bi).iid)), (*bi).pUnk, (*bi).dwReserved);
}

unsafe extern "C" fn set_status_text(
    This: *mut BindStatusCallback,
    statuscode: ULONG,
    str: LPCWSTR,
) {
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };
    let mut fmt: [WCHAR; (IDS_STATUSFMT_MAXLEN) as _] = [0; (IDS_STATUSFMT_MAXLEN) as _];
    let mut buffer: [WCHAR; (IDS_STATUSFMT_MAXLEN + INTERNET_MAX_URL_LENGTH) as _] =
        [0; (IDS_STATUSFMT_MAXLEN + INTERNET_MAX_URL_LENGTH) as _];

    if (*This).doc_host.is_null() {
        return;
    }

    buffer[0] = 0;
    if statuscode != 0 && !str.is_null() && *str != 0 {
        fmt[0] = 0;
        /* the format string must have one "%s" for the str */
        LoadStringW(
            ieframe_instance,
            (IDS_STATUSFMT_FIRST as ULONG).wrapping_add(statuscode) as UINT,
            fmt.as_mut_ptr(),
            (IDS_STATUSFMT_MAXLEN as i32),
        );
        swprintf(
            buffer.as_mut_ptr(),
            (ARRAY_SIZE!(&buffer)) as _,
            fmt.as_ptr(),
            str,
        );
    }

    V_VT!(&raw mut arg) = VT_BSTR as VARTYPE;
    V_BSTR!(&raw mut arg) = if !str.is_null() {
        SysAllocString(buffer.as_ptr())
    } else {
        SysAllocString(emptyW.as_ptr())
    };

    call_sink(
        (*(*This).doc_host).cps.wbe2,
        (DISPID_STATUSTEXTCHANGE) as DISPID,
        &mut dispparams,
    );

    if !(*(*This).doc_host).frame.is_null() {
        IOleInPlaceFrame_SetStatusText((*(*This).doc_host).frame, buffer.as_ptr());
    }

    VariantClear(&mut arg);
}
#[no_mangle]
pub unsafe extern "C" fn set_dochost_url(This: *mut DocHost, url: *const WCHAR) -> HRESULT {
    let mut new_url: *mut WCHAR;
    if !url.is_null() {
        new_url = wcsdup(url as *const wchar_t) as *mut WCHAR;
        if new_url.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        new_url = core::ptr::null_mut::<WCHAR>();
    }

    free((*This).url as *mut core::ffi::c_void);
    (*This).url = new_url as LPOLESTR;

    (*(*This).container_vtbl).set_url.unwrap_unchecked()(This, (*This).url as *const WCHAR);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn notify_download_state(dochost: *mut DocHost, is_downloading: BOOL) {
    TRACE!("(%x)\n", is_downloading);
    let mut dwl_dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    (*dochost).busy = if is_downloading != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    call_sink(
        (*dochost).cps.wbe2,
        if is_downloading != 0 {
            (DISPID_DOWNLOADBEGIN as i32)
        } else {
            (DISPID_DOWNLOADCOMPLETE as i32)
        },
        &mut dwl_dp,
    );
}

unsafe extern "C" fn impl_from_IBindStatusCallback(
    iface: *mut IBindStatusCallback,
) -> *mut BindStatusCallback {
    CONTAINING_RECORD!(iface, BindStatusCallback, IBindStatusCallback_iface)
}

unsafe extern "system" fn BindStatusCallback_QueryInterface(
    iface: *mut IBindStatusCallback,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IBindStatusCallback, riid) {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IHttpNegotiate, riid) {
        *ppv = &raw mut (*This).IHttpNegotiate_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IWindowForBindingUI, riid) {
        *ppv = &raw mut (*This).IHttpSecurity_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IHttpSecurity, riid) {
        *ppv = &raw mut (*This).IHttpSecurity_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BindStatusCallback_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_ == 0 {
        if !(*This).doc_host.is_null() {
            IOleClientSite_Release(core::ptr::addr_of_mut!(
                (*(*This).doc_host).IOleClientSite_iface
            ));
        }
        if !(*This).binding.is_null() {
            IBinding_Release((*This).binding);
        }
        if !(*This).post_data.is_null() {
            GlobalFree((*This).post_data);
        }
        SysFreeString((*This).headers);
        SysFreeString((*This).url);
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_OnStartBinding(
    iface: *mut IBindStatusCallback,
    dwReserved: DWORD,
    pbind: *mut IBinding,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%ld %p)\n", This, dwReserved, pbind);

    (*This).binding = pbind;
    IBinding_AddRef((*This).binding);

    return S_OK;
}

unsafe extern "system" fn BindStatusCallback_GetPriority(
    iface: *mut IBindStatusCallback,
    pnPriority: *mut LONG,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    FIXME!("(%p)->(%p)\n", This, pnPriority);
    E_NOTIMPL
}
unsafe extern "system" fn BindStatusCallback_OnLowResource(
    iface: *mut IBindStatusCallback,
    reserved: DWORD,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, reserved);
    E_NOTIMPL
}

unsafe extern "C" fn get_http_status_code(binding: *mut IBinding) -> DWORD {
    let mut http_info: *mut IWinInetHttpInfo = core::ptr::null_mut();
    let mut status: DWORD = 0;
    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut hres: HRESULT;

    hres = IBinding_QueryInterface(
        binding,
        core::ptr::addr_of!(IID_IWinInetHttpInfo),
        &mut http_info as *mut *mut IWinInetHttpInfo as *mut *mut core::ffi::c_void,
    );
    if 0 > hres {
        return HTTP_STATUS_OK;
    }

    hres = IWinInetHttpInfo_QueryInfo(
        http_info,
        (HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER) as DWORD,
        core::ptr::addr_of_mut!(status) as LPVOID,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    IWinInetHttpInfo_Release(http_info);

    if 0 > hres {
        return HTTP_STATUS_OK;
    }
    status
}
unsafe extern "system" fn BindStatusCallback_OnProgress(
    iface: *mut IBindStatusCallback,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
    ulStatusCode: ULONG,
    szStatusText: LPCWSTR,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let mut status_code: DWORD = 0;
    WINE_TRACE!(
        "(%p)->(%ld %ld %ld %s)\n",
        This,
        ulProgress,
        ulProgressMax,
        ulStatusCode,
        debugstr_w(szStatusText as *const WCHAR)
    );
    match ulStatusCode {
        BINDSTATUS_REDIRECTING => {
            return set_dochost_url((*This).doc_host, szStatusText as *const WCHAR)
        }
        BINDSTATUS_BEGINDOWNLOADDATA => {
            set_status_text(This, ulStatusCode, szStatusText);
            status_code = get_http_status_code((*This).binding);
            if status_code != HTTP_STATUS_OK as DWORD {
                handle_navigation_error(
                    (*This).doc_host,
                    status_code as HRESULT,
                    (*This).url,
                    ::core::ptr::null_mut::<IHTMLWindow2>(),
                );
            }
            return S_OK;
        }
        BINDSTATUS_FINDINGRESOURCE | BINDSTATUS_ENDDOWNLOADDATA | BINDSTATUS_SENDINGREQUEST => {
            set_status_text(This, ulStatusCode, szStatusText);
            return S_OK;
        }
        BINDSTATUS_CONNECTING
        | BINDSTATUS_CACHEFILENAMEAVAILABLE
        | BINDSTATUS_CLASSIDAVAILABLE
        | BINDSTATUS_MIMETYPEAVAILABLE
        | BINDSTATUS_BEGINSYNCOPERATION
        | BINDSTATUS_ENDSYNCOPERATION => {
            return S_OK;
        }
        _ => {
            WINE_FIXME!("status code %lu\n", ulStatusCode);
        }
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn handle_navigation_error(
    doc_host: *mut DocHost,
    status_code: HRESULT,
    url: BSTR,
    win2: *mut IHTMLWindow2,
) {
    let mut var_status_code: VARIANT = core::mem::zeroed();
    let mut var_frame_name: VARIANT = core::mem::zeroed();
    let mut var_url: VARIANT = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = core::mem::zeroed();
    let mut params: [VARIANTARG; 5] = core::mem::zeroed();
    let mut cancel: VARIANT_BOOL = VARIANT_FALSE;
    let mut hres: HRESULT;

    dispparams.cArgs = 5;
    dispparams.cNamedArgs = 0;
    dispparams.rgdispidNamedArgs = core::ptr::null_mut();
    dispparams.rgvarg = params.as_mut_ptr();

    (*params.as_mut_ptr()).n1.n2.vt = (VT_BOOL | (VT_BYREF as u16)) as VARTYPE;
    (*params.as_mut_ptr()).n1.n2.n3.pboolVal = &mut cancel;

    (*params.as_mut_ptr().offset(1)).n1.n2.vt = (VT_VARIANT | (VT_BYREF as u16)) as VARTYPE;
    (*params.as_mut_ptr().offset(1)).n1.n2.n3.pvarVal = &mut var_status_code;
    var_status_code.n1.n2.vt = VT_I4 as VARTYPE;
    var_status_code.n1.n2.n3.lVal = status_code as LONG;

    (*params.as_mut_ptr().offset(2)).n1.n2.vt = (VT_VARIANT | (VT_BYREF as u16)) as VARTYPE;
    (*params.as_mut_ptr().offset(2)).n1.n2.n3.pvarVal = &mut var_frame_name;
    var_frame_name.n1.n2.vt = VT_BSTR as VARTYPE;
    if !win2.is_null() {
        hres = IHTMLWindow2_get_name(win2, &mut var_frame_name.n1.n2.n3.bstrVal);
        if hres < 0 {
            var_frame_name.n1.n2.n3.bstrVal = core::ptr::null_mut();
        }
    } else {
        var_frame_name.n1.n2.n3.bstrVal = core::ptr::null_mut();
    }

    (*params.as_mut_ptr().offset(3)).n1.n2.vt = (VT_VARIANT | (VT_BYREF as u16)) as VARTYPE;
    (*params.as_mut_ptr().offset(3)).n1.n2.n3.pvarVal = &mut var_url;
    var_url.n1.n2.vt = VT_BSTR as VARTYPE;
    var_url.n1.n2.n3.bstrVal = url;

    (*params.as_mut_ptr().offset(4)).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*params.as_mut_ptr().offset(4)).n1.n2.n3.pdispVal = (*doc_host).wb as *mut IDispatch;

    call_sink(
        (*doc_host).cps.wbe2,
        (DISPID_NAVIGATEERROR) as DISPID,
        &mut dispparams,
    );
    SysFreeString(var_frame_name.n1.n2.n3.bstrVal);

    if cancel == 0 {
        let mut priv_window: *mut IHTMLPrivateWindow = core::ptr::null_mut();
        let mut tmp: *mut IHTMLWindow2 = core::ptr::null_mut();

        if !win2.is_null() {
            hres = IHTMLWindow2_QueryInterface(
                win2,
                &IID_IHTMLPrivateWindow,
                &mut priv_window as *mut _ as *mut *mut core::ffi::c_void,
            );
        } else {
            hres = get_window(doc_host, &mut tmp);
            if hres >= 0 {
                if tmp.is_null() {
                    hres = E_UNEXPECTED;
                } else {
                    hres = IHTMLWindow2_QueryInterface(
                        tmp,
                        &IID_IHTMLPrivateWindow,
                        &mut priv_window as *mut _ as *mut *mut core::ffi::c_void,
                    );
                    IHTMLWindow2_Release(tmp);
                }
            }
        }
        if hres >= 0 {
            let mut buf: [WCHAR; 32] = [0; 32];
            let mut sysdirbuf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut nav_url: BSTR;
            let mut len: UINT;

            if status_code >= 0 {
                len = (swprintf(
                    buf.as_mut_ptr(),
                    buf.len() as usize,
                    RUSTCONV_WSTR_C7C79B8573FF.as_ptr(),
                    status_code,
                )) as UINT;
            } else {
                len = (swprintf(
                    buf.as_mut_ptr(),
                    buf.len() as usize,
                    RUSTCONV_WSTR_0A39EF0CC344.as_ptr(),
                    status_code,
                )) as UINT;
            }

            len = 6 /* res:// */
                + GetSystemDirectoryW(sysdirbuf.as_mut_ptr(), sysdirbuf.len() as UINT)
                + (RUSTCONV_WSTR_7993BEF0EA07.len() as UINT) - 1
                + len + 1 /* # */
                + (wcslen(url)) as u32;

            nav_url = SysAllocStringLen(core::ptr::null(), len);
            if !nav_url.is_null() {
                swprintf(
                    nav_url,
                    (len + 1) as _,
                    RUSTCONV_WSTR_1158FD0FC31D.as_ptr(),
                    sysdirbuf.as_ptr(),
                    buf.as_ptr(),
                    url,
                );
                IHTMLPrivateWindow_SuperNavigate(
                    priv_window,
                    nav_url,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    2,
                );
                SysFreeString(nav_url);
            }
            IHTMLPrivateWindow_Release(priv_window);
        }
    }
}

unsafe extern "system" fn BindStatusCallback_OnStopBinding(
    iface: *mut IBindStatusCallback,
    hresult: HRESULT,
    szError: LPCWSTR,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    WINE_TRACE!(
        "(%p)->(%08lx %s)\n",
        This,
        hresult,
        debugstr_w(szError as *const u16)
    );
    set_status_text(This, 0 as u32, &raw const emptyW as LPCWSTR);
    if (*This).doc_host.is_null() {
        return S_OK;
    }
    if (*(*This).doc_host).olecmd.is_null() {
        notify_download_state((*This).doc_host, (FALSE) as BOOL);
    }
    if hresult < 0 as HRESULT {
        handle_navigation_error(
            (*This).doc_host,
            hresult,
            (*This).url,
            core::ptr::null_mut::<IHTMLWindow2>(),
        );
    }
    IOleClientSite_Release(&raw mut (*(*This).doc_host).IOleClientSite_iface);
    (*This).doc_host = core::ptr::null_mut::<DocHost>();
    IBinding_Release((*This).binding);
    (*This).binding = core::ptr::null_mut::<IBinding>();
    return S_OK;
}
unsafe extern "system" fn BindStatusCallback_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%p %p)\n", This, grfBINDF, pbindinfo);

    *grfBINDF = BINDF_ASYNCHRONOUS;

    if !(*This).post_data.is_null() {
        (*pbindinfo).dwBindVerb = BINDVERB_POST;

        (*pbindinfo).stgmedData.tymed = TYMED_HGLOBAL;
        (*pbindinfo).stgmedData.__bindgen_anon_1.hGlobal = (*This).post_data;
        (*pbindinfo).cbstgmedData = (*This).post_data_len;
        (*pbindinfo).stgmedData.pUnkForRelease =
            &raw mut (*This).IBindStatusCallback_iface as *mut IUnknown;
        IBindStatusCallback_AddRef(&raw mut (*This).IBindStatusCallback_iface);
    }

    return S_OK;
}

unsafe extern "system" fn BindStatusCallback_OnDataAvailable(
    iface: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut FORMATETC,
    pstgmed: *mut STGMEDIUM,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    FIXME!(
        "(%p)->(%08lx %ld %p %p)\n",
        This,
        grfBSCF,
        dwSize,
        pformatetc,
        pstgmed
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn BindStatusCallback_OnObjectAvailable(
    iface: *mut IBindStatusCallback,
    riid: *const IID,
    punk: *mut IUnknown,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), punk);

    return dochost_object_available((*This).doc_host, punk);
}

unsafe extern "C" fn impl_from_IHttpNegotiate(
    iface: *mut IHttpNegotiate,
) -> *mut BindStatusCallback {
    CONTAINING_RECORD!(iface, BindStatusCallback, IHttpNegotiate_iface)
}

unsafe extern "system" fn HttpNegotiate_QueryInterface(
    iface: *mut IHttpNegotiate,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    return IBindStatusCallback_QueryInterface(
        core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HttpNegotiate_AddRef(iface: *mut IHttpNegotiate) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn HttpNegotiate_Release(iface: *mut IHttpNegotiate) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn HttpNegotiate_BeginningTransaction(
    iface: *mut IHttpNegotiate,
    szURL: LPCWSTR,
    szHeaders: LPCWSTR,
    dwReserved: DWORD,
    pszAdditionalHeaders: *mut LPWSTR,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    TRACE!(
        "(%p)->(%s %s %ld %p)\n",
        This,
        debugstr_w(szURL),
        debugstr_w(szHeaders),
        dwReserved,
        pszAdditionalHeaders
    );

    if !(*This).headers.is_null() {
        let size: i32 =
            ((lstrlenW((*This).headers) + 1) as usize * core::mem::size_of::<WCHAR>()) as i32;
        *pszAdditionalHeaders = CoTaskMemAlloc((size) as SIZE_T) as LPWSTR;
        memcpy(
            *pszAdditionalHeaders as *mut core::ffi::c_void,
            (*This).headers as *const core::ffi::c_void,
            size as usize,
        );
    }

    return S_OK;
}

unsafe extern "system" fn HttpNegotiate_OnResponse(
    iface: *mut IHttpNegotiate,
    dwResponseCode: DWORD,
    szResponseHeaders: LPCWSTR,
    szRequestHeaders: LPCWSTR,
    pszAdditionalRequestHeaders: *mut LPWSTR,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    TRACE!(
        "(%p)->(%ld %s %s %p)\n",
        This,
        dwResponseCode,
        debugstr_w(szResponseHeaders),
        debugstr_w(szRequestHeaders),
        pszAdditionalRequestHeaders
    );
    S_OK
}

unsafe extern "C" fn impl_from_IHttpSecurity(iface: *mut IHttpSecurity) -> *mut BindStatusCallback {
    return CONTAINING_RECORD!(iface, BindStatusCallback, IHttpSecurity_iface);
}
unsafe extern "system" fn HttpSecurity_QueryInterface(
    iface: *mut IHttpSecurity,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpSecurity(iface);
    return IBindStatusCallback_QueryInterface(
        core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HttpSecurity_AddRef(iface: *mut IHttpSecurity) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IHttpSecurity(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn HttpSecurity_Release(iface: *mut IHttpSecurity) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IHttpSecurity(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn HttpSecurity_GetWindow(
    iface: *mut IHttpSecurity,
    rguidReason: *const GUID,
    phwnd: *mut HWND,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpSecurity(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(rguidReason), phwnd);

    if (*This).doc_host.is_null() {
        return E_FAIL;
    }

    *phwnd = (*(*This).doc_host).frame_hwnd;
    return S_OK;
}

unsafe extern "system" fn HttpSecurity_OnSecurityProblem(
    iface: *mut IHttpSecurity,
    dwProblem: DWORD,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpSecurity(iface);
    FIXME!("(%p)->(%lu)\n", This, dwProblem);
    return S_FALSE;
}

unsafe extern "C" fn create_callback(
    doc_host: *mut DocHost,
    url: LPCWSTR,
    post_data: PBYTE,
    post_data_len: ULONG,
    headers: LPCWSTR,
) -> *mut BindStatusCallback {
    let ret: *mut BindStatusCallback =
        malloc(::core::mem::size_of::<BindStatusCallback>() as usize) as *mut BindStatusCallback;

    (*ret).IBindStatusCallback_iface.lpVtbl = &raw const BindStatusCallbackVtbl;
    (*ret).IHttpNegotiate_iface.lpVtbl = &raw const HttpNegotiateVtbl;
    (*ret).IHttpSecurity_iface.lpVtbl = &raw const HttpSecurityVtbl;

    (*ret).ref_ = 1 as LONG;
    (*ret).url = SysAllocString(url as *const OLECHAR);
    (*ret).post_data = ::core::ptr::null_mut::<core::ffi::c_void>() as HGLOBAL;
    (*ret).post_data_len = post_data_len;
    (*ret).headers = if !headers.is_null() {
        SysAllocString(headers as *const OLECHAR)
    } else {
        ::core::ptr::null_mut::<OLECHAR>()
    };

    (*ret).doc_host = doc_host;
    IOleClientSite_AddRef(&raw mut (*doc_host).IOleClientSite_iface);

    (*ret).binding = ::core::ptr::null_mut::<IBinding>();

    if !post_data.is_null() {
        (*ret).post_data = GlobalAlloc(0 as UINT, post_data_len as SIZE_T);
        memcpy(
            (*ret).post_data as *mut ::core::ffi::c_void,
            post_data as *const ::core::ffi::c_void,
            post_data_len as usize,
        );
    }

    return ret;
}

unsafe extern "C" fn on_before_navigate2(
    This: *mut DocHost,
    url: LPCWSTR,
    post_data: *mut SAFEARRAY,
    headers: LPWSTR,
    cancel: *mut VARIANT_BOOL,
) {
    let mut var_url: VARIANT = core::mem::zeroed();
    let mut var_flags: VARIANT = core::mem::zeroed();
    let mut var_frame_name: VARIANT = core::mem::zeroed();
    let mut var_post_data: VARIANT = core::mem::zeroed();
    let mut var_post_data2: VARIANT = core::mem::zeroed();
    let mut var_headers: VARIANT = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = core::mem::zeroed();
    let mut params: [VARIANTARG; 7] = core::mem::zeroed();
    let mut file_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut file_path_len: DWORD =
        (core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() / core::mem::size_of::<WCHAR>()) as DWORD;

    dispparams.cArgs = 7 as UINT;
    dispparams.cNamedArgs = 0 as UINT;
    dispparams.rgdispidNamedArgs = core::ptr::null_mut::<DISPID>();
    dispparams.rgvarg = params.as_mut_ptr();

    V_VT!(params.as_mut_ptr()) = (VT_BOOL | (VT_BYREF as u16)) as VARTYPE;
    V_BOOLREF!(params.as_mut_ptr()) = cancel;

    V_VT!(params.as_mut_ptr().add(1)) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(params.as_mut_ptr().add(1)) = &mut var_headers;
    V_VT!(&mut var_headers) = VT_BSTR as VARTYPE;
    V_BSTR!(&mut var_headers) = headers as BSTR;

    V_VT!(params.as_mut_ptr().add(2)) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(params.as_mut_ptr().add(2)) = &mut var_post_data2;
    V_VT!(&mut var_post_data2) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(&mut var_post_data2) = &mut var_post_data;

    if !post_data.is_null() {
        V_VT!(&mut var_post_data) = (VT_UI1 | (VT_ARRAY as i32)) as VARTYPE;
        V_ARRAY!(&mut var_post_data) = post_data;
    } else {
        V_VT!(&mut var_post_data) = VT_EMPTY as VARTYPE;
    }

    V_VT!(params.as_mut_ptr().add(3)) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(params.as_mut_ptr().add(3)) = &mut var_frame_name;
    V_VT!(&mut var_frame_name) = VT_BSTR as VARTYPE;
    V_BSTR!(&mut var_frame_name) = core::ptr::null_mut();

    V_VT!(params.as_mut_ptr().add(4)) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(params.as_mut_ptr().add(4)) = &mut var_flags;
    V_VT!(&mut var_flags) = VT_I4 as VARTYPE;
    V_I4!(&mut var_flags) = 0 as LONG;

    V_VT!(params.as_mut_ptr().add(5)) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(params.as_mut_ptr().add(5)) = &mut var_url;
    V_VT!(&mut var_url) = VT_BSTR as VARTYPE;
    if PathCreateFromUrlW(url, file_path.as_mut_ptr(), &mut file_path_len, 0) == S_OK {
        V_BSTR!(&mut var_url) = SysAllocString(file_path.as_mut_ptr());
    } else {
        V_BSTR!(&mut var_url) = SysAllocString(url);
    }

    V_VT!(params.as_mut_ptr().add(6)) = VT_DISPATCH as VARTYPE;
    V_DISPATCH!(params.as_mut_ptr().add(6)) = (*This).wb as *mut IDispatch;

    call_sink(
        (*This).cps.wbe2,
        DISPID_BEFORENAVIGATE2 as DISPID,
        &mut dispparams,
    );

    SysFreeString(V_BSTR!(&mut var_url));
}

unsafe extern "C" fn try_application_url(url: LPCWSTR) -> BOOL {
    let mut exec_info: SHELLEXECUTEINFOW = core::mem::zeroed();
    let mut app: [WCHAR; 64] = [0; 64];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: DWORD;
    let mut type_: DWORD = 0;
    let mut hres: HRESULT;

    static wszURLProtocol: [u16; 13] = [
        0x0055u16, 0x0052, 0x004C, 0x0020, 0x0050, 0x0072, 0x006F, 0x0074, 0x006F, 0x0063, 0x006F,
        0x006C, 0x0000,
    ];

    hres = CoInternetParseUrl(
        url,
        PARSE_SCHEMA,
        0,
        app.as_mut_ptr(),
        ARRAY_SIZE!(&app) as DWORD,
        core::ptr::null_mut(),
        0,
    );
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    res = RegOpenKeyW(HKEY_CLASSES_ROOT, app.as_ptr(), &mut hkey) as DWORD;
    if res != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }

    res = RegQueryValueExW(
        hkey,
        wszURLProtocol.as_ptr(),
        core::ptr::null_mut(),
        &mut type_,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) as DWORD;
    RegCloseKey(hkey);
    if res != ERROR_SUCCESS || type_ != REG_SZ {
        return (FALSE) as BOOL;
    }

    memset(
        &mut exec_info as *mut _ as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SHELLEXECUTEINFOW>(),
    );
    exec_info.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
    exec_info.lpFile = url;
    exec_info.nShow = (SW_SHOW as i32);

    return ShellExecuteExW(&mut exec_info);
}

unsafe extern "C" fn create_moniker(url: LPCWSTR, mon: *mut *mut IMoniker) -> HRESULT {
    let mut new_url: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut size: DWORD;
    let mut hres: HRESULT;

    if PathIsURLW(url) != 0 {
        return CreateURLMoniker(core::ptr::null_mut::<IMoniker>(), url, mon);
    }

    size = (core::mem::size_of::<[WCHAR; (INTERNET_MAX_URL_LENGTH) as _]>()
        / core::mem::size_of::<WCHAR>()) as DWORD;
    hres = UrlApplySchemeW(
        url,
        new_url.as_mut_ptr() as LPWSTR,
        &raw mut size,
        (URL_APPLY_GUESSSCHEME | URL_APPLY_GUESSFILE | URL_APPLY_DEFAULT) as DWORD,
    );

    if hres < 0 {
        WARN!("UrlApplyScheme failed: %08lx\n", hres);
        return hres;
    }

    CreateURLMoniker(
        core::ptr::null_mut::<IMoniker>(),
        new_url.as_ptr() as LPCWSTR,
        mon,
    )
}

unsafe extern "C" fn bind_to_object(
    This: *mut DocHost,
    mut mon: *mut IMoniker,
    url: LPCWSTR,
    bindctx: *mut IBindCtx,
    callback: *mut IBindStatusCallback,
) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut display_name: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !mon.is_null() {
        IMoniker_AddRef(mon);
    } else {
        hres = create_moniker(url, &mut mon);
        if hres < 0 {
            return hres;
        }
    }

    hres = IMoniker_GetDisplayName(
        mon,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &mut display_name,
    );
    if hres < 0 {
        FIXME!("GetDisplayName failed: %08lx\n", hres);
        IMoniker_Release(mon);
        return hres;
    }

    hres = set_dochost_url(This, display_name);
    CoTaskMemFree(display_name as *mut core::ffi::c_void);
    if hres < 0 {
        IMoniker_Release(mon);
        return hres;
    }

    IBindCtx_RegisterObjectParam(
        bindctx,
        SZ_HTML_CLIENTSITE_OBJECTPARAM.as_ptr() as LPOLESTR,
        core::ptr::addr_of_mut!((*This).IOleClientSite_iface) as *mut IUnknown,
    );

    hres = IMoniker_BindToObject(
        mon,
        bindctx,
        core::ptr::null_mut(),
        &IID_IUnknown,
        &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = S_OK;
        if !unk.is_null() {
            IUnknown_Release(unk);
        }
    } else if try_application_url(url) != 0 {
        hres = S_OK;
    } else {
        FIXME!("BindToObject failed: %08lx\n", hres);
    }

    IMoniker_Release(mon);
    S_OK
}

unsafe extern "C" fn html_window_navigate(
    This: *mut DocHost,
    window: *mut IHTMLPrivateWindow,
    url: BSTR,
    headers: BSTR,
    post_data: *mut SAFEARRAY,
) {
    let mut headers_var: VARIANT = core::mem::zeroed();
    let mut post_data_var: VARIANT = core::mem::zeroed();
    let mut empty_str: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = set_dochost_url(This, url as *const WCHAR);
    if hres < 0 {
        return;
    }

    empty_str = SysAllocStringLen(core::ptr::null(), 0);

    if !headers.is_null() {
        V_VT!(&mut headers_var) = (VT_BSTR as u16);
        V_BSTR!(&mut headers_var) = headers;
    } else {
        V_VT!(&mut headers_var) = VT_EMPTY;
    }

    if !post_data.is_null() {
        V_VT!(&mut post_data_var) = (VT_UI1 | (VT_ARRAY as i32)) as u16;
        V_ARRAY!(&mut post_data_var) = post_data;
    } else {
        V_VT!(&mut post_data_var) = VT_EMPTY;
    }

    set_doc_state(This, READYSTATE_LOADING);
    hres = IHTMLPrivateWindow_SuperNavigate(
        window,
        url,
        empty_str,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &mut post_data_var,
        &mut headers_var,
        0,
    );
    SysFreeString(empty_str);
    if hres < 0 {
        WARN!("SuprtNavigate failed: %08lx\n", hres);
    }
}

unsafe extern "C" fn doc_navigate_task_destr(t: *mut task_header_t) {
    let task: *mut task_doc_navigate_t = t as *mut task_doc_navigate_t;

    SysFreeString((*task).url);
    SysFreeString((*task).headers);
    if !(*task).post_data.is_null() {
        SafeArrayDestroy((*task).post_data);
    }
    free(task as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn doc_navigate_proc(This: *mut DocHost, t: *mut task_header_t) {
    let task: *mut task_doc_navigate_t = t as *mut task_doc_navigate_t;
    let mut priv_window: *mut IHTMLPrivateWindow = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*This).doc_navigate.is_null() {
        ERR!("Skip nav\n");
        return;
    }

    if (*task).async_notif != 0 {
        let mut cancel: VARIANT_BOOL = VARIANT_FALSE;
        on_before_navigate2(
            This,
            (*task).url as LPCWSTR,
            (*task).post_data,
            (*task).headers as LPWSTR,
            &mut cancel,
        );
        if cancel != 0 {
            return;
        }
    }

    hres = (((*(*(*This).doc_navigate).lpVtbl).QueryInterface).unwrap_unchecked())(
        (*This).doc_navigate,
        &raw const IID_IHTMLPrivateWindow,
        &mut priv_window as *mut *mut IHTMLPrivateWindow as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        html_window_navigate(
            This,
            priv_window,
            (*task).url,
            (*task).headers,
            (*task).post_data,
        );
        IHTMLPrivateWindow_Release(priv_window);
    } else {
        WARN!("Could not get IHTMLPrivateWindow iface: %08lx\n", hres);
    }
}

unsafe extern "C" fn async_doc_navigate(
    This: *mut DocHost,
    url: LPCWSTR,
    headers: LPCWSTR,
    post_data: PBYTE,
    post_data_size: ULONG,
    async_notif: BOOL,
) -> HRESULT {
    TRACE!("%s\n", debugstr_w(url));
    let mut task: *mut task_doc_navigate_t = core::ptr::null_mut::<task_doc_navigate_t>();

    task = calloc(1, core::mem::size_of::<task_doc_navigate_t>()) as *mut task_doc_navigate_t;
    if task.is_null() {
        return E_OUTOFMEMORY;
    }

    (*task).url = SysAllocString(url);
    if (*task).url.is_null() {
        doc_navigate_task_destr(core::ptr::addr_of_mut!((*task).header));
        return E_OUTOFMEMORY;
    }

    if !headers.is_null() {
        (*task).headers = SysAllocString(headers);
        if (*task).headers.is_null() {
            doc_navigate_task_destr(core::ptr::addr_of_mut!((*task).header));
            return E_OUTOFMEMORY;
        }
    }

    if !post_data.is_null() {
        (*task).post_data = SafeArrayCreateVector((VT_UI1 as u16), 0, post_data_size);
        if (*task).post_data.is_null() {
            doc_navigate_task_destr(core::ptr::addr_of_mut!((*task).header));
            return E_OUTOFMEMORY;
        }

        memcpy(
            (*(*task).post_data).pvData,
            post_data as *const core::ffi::c_void,
            post_data_size as usize,
        );
    }

    if async_notif == 0 {
        let mut cancel: VARIANT_BOOL = VARIANT_FALSE;

        on_before_navigate2(
            This,
            (*task).url as LPCWSTR,
            (*task).post_data,
            (*task).headers as LPWSTR,
            &mut cancel,
        );
        if cancel != 0 {
            doc_navigate_task_destr(core::ptr::addr_of_mut!((*task).header));
            return S_OK;
        }
    }

    (*task).async_notif = async_notif;
    abort_dochost_tasks(
        This,
        Some(doc_navigate_proc as unsafe extern "C" fn(*mut DocHost, *mut task_header_t) -> ()),
    );
    push_dochost_task(
        This,
        core::ptr::addr_of_mut!((*task).header),
        Some(doc_navigate_proc as unsafe extern "C" fn(*mut DocHost, *mut task_header_t) -> ()),
        Some(doc_navigate_task_destr as unsafe extern "C" fn(*mut task_header_t) -> ()),
        (FALSE) as BOOL,
    );
    return S_OK;
}

unsafe extern "C" fn navigate_bsc(
    This: *mut DocHost,
    bsc: *mut BindStatusCallback,
    mon: *mut IMoniker,
) -> HRESULT {
    let mut cancel: VARIANT_BOOL = VARIANT_FALSE;
    let mut post_data: *mut SAFEARRAY = core::ptr::null_mut();
    let mut bindctx: *mut IBindCtx = core::ptr::null_mut();
    let hres: HRESULT;

    set_doc_state(This, READYSTATE_LOADING);

    if !(*bsc).post_data.is_null() {
        post_data = SafeArrayCreateVector((VT_UI1 as u16), 0, (*bsc).post_data_len);
        memcpy(
            (*post_data).pvData,
            post_data as *const core::ffi::c_void,
            (*bsc).post_data_len as usize,
        );
    }

    on_before_navigate2(This, (*bsc).url, post_data, (*bsc).headers, &mut cancel);
    if !post_data.is_null() {
        SafeArrayDestroy(post_data);
    }
    if cancel != 0 {
        return S_OK;
    }

    notify_download_state(This, (TRUE) as BOOL);
    (*This).busy = VARIANT_FALSE;

    on_commandstate_change(This, CSC_NAVIGATEBACK, (FALSE) as BOOL);
    on_commandstate_change(This, CSC_NAVIGATEFORWARD, (FALSE) as BOOL);

    if !(*This).document.is_null() {
        deactivate_document(This);
    }

    CreateAsyncBindCtx(
        0,
        &mut (*bsc).IBindStatusCallback_iface,
        core::ptr::null_mut(),
        &mut bindctx,
    );

    if !(*This).frame.is_null() {
        IOleInPlaceFrame_EnableModeless((*This).frame, (FALSE) as BOOL);
    }

    hres = bind_to_object(
        This,
        mon,
        (*bsc).url,
        bindctx,
        &mut (*bsc).IBindStatusCallback_iface,
    );

    if !(*This).frame.is_null() {
        IOleInPlaceFrame_EnableModeless((*This).frame, (TRUE) as BOOL);
    }

    IBindCtx_Release(bindctx);

    hres
}

unsafe extern "C" fn navigate_bsc_task_destr(t: *mut task_header_t) {
    let task: *mut task_navigate_bsc_t = t as *mut task_navigate_bsc_t;
    IBindStatusCallback_Release(core::ptr::addr_of_mut!(
        (*(*task).bsc).IBindStatusCallback_iface
    ));
    free(task as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn navigate_bsc_proc(this: *mut DocHost, t: *mut task_header_t) {
    let task: *mut task_navigate_bsc_t = t as *mut task_navigate_bsc_t;

    if (*this).hwnd.is_null() {
        create_doc_view_hwnd(this);
    }

    navigate_bsc(this, (*task).bsc, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "C" fn navigate_url(
    This: *mut DocHost,
    url: LPCWSTR,
    Flags: *const VARIANT,
    TargetFrameName: *const VARIANT,
    PostData: *mut VARIANT,
    Headers: *mut VARIANT,
) -> HRESULT {
    TRACE!("navigating to %s\n", debugstr_w(url));
    let mut post_array: *mut SAFEARRAY = core::ptr::null_mut();
    let mut post_data: PBYTE = core::ptr::null_mut();
    let mut post_data_len: ULONG = 0;
    let mut headers: LPWSTR = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    if (!Flags.is_null() && V_VT!(Flags) != VT_EMPTY && V_VT!(Flags) != VT_ERROR)
        || (!TargetFrameName.is_null()
            && V_VT!(TargetFrameName) != VT_EMPTY
            && V_VT!(TargetFrameName) != VT_ERROR)
    {
        FIXME!(
            "Unsupported args (Flags %s; TargetFrameName %s)\n",
            debugstr_variant(Flags),
            debugstr_variant(TargetFrameName)
        );
    }

    if !PostData.is_null() {
        if V_VT!(PostData) & VT_ARRAY != 0 {
            post_array = if ((V_VT!(PostData) as i32 & VT_BYREF) != 0) {
                *V_ARRAYREF!(PostData)
            } else {
                V_ARRAY!(PostData)
            };
        } else {
            WARN!("Invalid post data %s\n", debugstr_variant(PostData));
        }
    }

    if !post_array.is_null() {
        let mut elem_max: LONG = 0;
        SafeArrayAccessData(
            post_array,
            &mut post_data as *mut PBYTE as *mut *mut core::ffi::c_void,
        );
        SafeArrayGetUBound(post_array, 1, &mut elem_max);
        post_data_len = ((elem_max + 1) as ULONG).wrapping_mul(SafeArrayGetElemsize(post_array));
    }

    if !Headers.is_null() && V_VT!(Headers) == (VT_BSTR as u16) {
        headers = V_BSTR!(Headers);
    }

    set_doc_state(This, READYSTATE_LOADING);
    (*This).ready_state = READYSTATE_LOADING;

    if !(*This).doc_navigate.is_null() {
        let mut new_url: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] =
            [0; (INTERNET_MAX_URL_LENGTH) as _];

        if PathIsURLW(url) != 0 {
            new_url[0] = 0;
        } else {
            let mut size: DWORD;
            size = ARRAY_SIZE!(new_url);
            hres = UrlApplySchemeW(
                url,
                new_url.as_mut_ptr(),
                &mut size,
                URL_APPLY_GUESSSCHEME | URL_APPLY_GUESSFILE | URL_APPLY_DEFAULT,
            );
            if hres < 0 {
                WARN!("UrlApplyScheme failed: %08lx\n", hres);
                new_url[0] = 0;
            }
        }

        hres = async_doc_navigate(
            This,
            if new_url[0] != 0 {
                new_url.as_ptr()
            } else {
                url
            },
            headers,
            post_data,
            post_data_len,
            (TRUE) as BOOL,
        );
    } else {
        let task: *mut task_navigate_bsc_t =
            malloc(core::mem::size_of::<task_navigate_bsc_t>()) as *mut task_navigate_bsc_t;
        (*task).bsc = create_callback(This, url, post_data, post_data_len, headers);
        push_dochost_task(
            This,
            &mut (*task).header,
            Some(navigate_bsc_proc),
            Some(navigate_bsc_task_destr),
            ((*This).url.is_null()) as i32,
        );
    }

    if !post_data.is_null() {
        SafeArrayUnaccessData(post_array);
    }

    hres
}

unsafe extern "C" fn navigate_hlink(
    This: *mut DocHost,
    mon: *mut IMoniker,
    bindctx: *mut IBindCtx,
    callback: *mut IBindStatusCallback,
) -> HRESULT {
    TRACE!("\n");
    let mut http_negotiate: *mut IHttpNegotiate = core::ptr::null_mut();
    let mut bsc: *mut BindStatusCallback = core::ptr::null_mut();
    let mut post_data: PBYTE = core::ptr::null_mut();
    let mut post_data_len: ULONG = 0;
    let mut headers: LPWSTR = core::ptr::null_mut();
    let mut url: LPWSTR = core::ptr::null_mut();
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    let mut bindf: DWORD = 0;
    let mut hres: HRESULT;

    hres = IMoniker_GetDisplayName(mon, core::ptr::null_mut(), core::ptr::null_mut(), &mut url);
    if hres < 0 {
        FIXME!("GetDisplayName failed: %08lx\n", hres);
    }

    hres = IBindStatusCallback_QueryInterface(
        callback,
        &IID_IHttpNegotiate,
        &mut http_negotiate as *mut *mut IHttpNegotiate as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        static null_string: [u16; 1] = [0];

        IHttpNegotiate_BeginningTransaction(
            http_negotiate,
            null_string.as_ptr(),
            null_string.as_ptr(),
            0,
            &mut headers,
        );
        IHttpNegotiate_Release(http_negotiate);
    }

    memset(
        &mut bindinfo as *mut BINDINFO as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<BINDINFO>(),
    );
    bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;

    hres = IBindStatusCallback_GetBindInfo(callback, &mut bindf, &mut bindinfo);
    dump_BINDINFO(&mut bindinfo);
    if bindinfo.dwBindVerb == BINDVERB_POST {
        post_data_len = bindinfo.cbstgmedData;
        if post_data_len != 0 {
            post_data = bindinfo.stgmedData.__bindgen_anon_1.hGlobal as PBYTE;
        }
    }

    if !(*This).doc_navigate.is_null() {
        hres = async_doc_navigate(
            This,
            url,
            headers,
            post_data,
            post_data_len,
            (FALSE) as BOOL,
        );
    } else {
        bsc = create_callback(This, url, post_data, post_data_len, headers);
        hres = navigate_bsc(This, bsc, mon);
        IBindStatusCallback_Release(&mut (*bsc).IBindStatusCallback_iface);
    }

    CoTaskMemFree((url).cast());
    CoTaskMemFree((headers).cast());
    ReleaseBindInfo(&mut bindinfo);

    hres
}
#[no_mangle]
pub unsafe extern "C" fn go_home(This: *mut DocHost) -> HRESULT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: DWORD;
    let mut type_: DWORD = 0;
    let mut size: DWORD;
    let mut wszPageName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    static wszAboutBlank: [u16; 12] = [
        0x0061u16, 0x0062, 0x006F, 0x0075, 0x0074, 0x003A, 0x0062, 0x006C, 0x0061, 0x006E, 0x006B,
        0x0000,
    ];
    static wszStartPage: [u16; 11] = [
        0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0020, 0x0050, 0x0061, 0x0067, 0x0065, 0x0000,
    ];
    static wszSubKey: [u16; 42] = [
        0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069,
        0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049, 0x006E, 0x0074,
        0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F,
        0x0072, 0x0065, 0x0072, 0x005C, 0x004D, 0x0061, 0x0069, 0x006E, 0x0000,
    ];

    res = RegOpenKeyW(HKEY_CURRENT_USER, wszSubKey.as_ptr(), &mut hkey) as DWORD;
    if res != ERROR_SUCCESS as DWORD {
        return navigate_url(
            This,
            wszAboutBlank.as_ptr(),
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }

    size = core::mem::size_of_val(&wszPageName) as DWORD;
    res = RegQueryValueExW(
        hkey,
        wszStartPage.as_ptr(),
        core::ptr::null_mut(),
        &mut type_,
        wszPageName.as_mut_ptr() as LPBYTE,
        &mut size,
    ) as DWORD;
    RegCloseKey(hkey);
    if res != ERROR_SUCCESS as DWORD || type_ != REG_SZ as DWORD {
        return navigate_url(
            This,
            wszAboutBlank.as_ptr(),
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }

    navigate_url(
        This,
        wszPageName.as_ptr(),
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    )
}

unsafe extern "C" fn navigate_history(
    This: *mut DocHost,
    travellog_pos: ::core::ffi::c_uint,
) -> HRESULT {
    let mut persist_history: *mut IPersistHistory = ::core::ptr::null_mut::<IPersistHistory>();
    let mut entry: *mut travellog_entry_t = ::core::ptr::null_mut::<travellog_entry_t>();
    let mut li: LARGE_INTEGER = core::mem::zeroed();
    let mut hres: HRESULT;

    if (*This).doc_navigate.is_null() {
        return E_NOTIMPL;
    }

    (*This).travellog.loading_pos = travellog_pos as ::core::ffi::c_int;
    entry = (*This)
        .travellog
        .log
        .offset((*This).travellog.loading_pos as isize);

    update_navigation_commands(This);

    if (*entry).stream.is_null() {
        return async_doc_navigate(
            This,
            (*entry).url as LPCWSTR,
            ::core::ptr::null::<WCHAR>(),
            ::core::ptr::null_mut::<BYTE>(),
            0 as ULONG,
            (FALSE) as BOOL,
        );
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &raw const IID_IPersistHistory,
        &raw mut persist_history as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    li.QuadPart = 0;
    IStream_Seek(
        (*entry).stream,
        li,
        STREAM_SEEK_SET as DWORD,
        ::core::ptr::null_mut::<ULARGE_INTEGER>(),
    );

    hres = IPersistHistory_LoadHistory(
        persist_history,
        (*entry).stream,
        ::core::ptr::null_mut::<IBindCtx>(),
    );
    IPersistHistory_Release(persist_history);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn go_back(This: *mut DocHost) -> HRESULT {
    if (*This).travellog.position == 0 {
        WARN!("No history available\n");
        return E_FAIL;
    }

    return navigate_history(This, (*This).travellog.position - 1);
}
#[no_mangle]
pub unsafe extern "C" fn go_forward(This: *mut DocHost) -> HRESULT {
    if (*This).travellog.position >= (*This).travellog.length {
        WARN!("No history available\n");
        return E_FAIL;
    }

    return navigate_history(This, (*This).travellog.position.wrapping_add(1));
}
#[no_mangle]
pub unsafe extern "C" fn get_location_url(This: *mut DocHost, ret: *mut BSTR) -> HRESULT {
    FIXME!("semi-stub\n");
    *ret = if !(*This).url.is_null() {
        SysAllocString((*This).url as *const OLECHAR)
    } else {
        SysAllocStringLen(::core::ptr::null::<OLECHAR>(), 0 as UINT)
    };
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }
    return if !(*This).url.is_null() {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "C" fn impl_from_IHlinkFrame(iface: *mut IHlinkFrame) -> *mut HlinkFrame {
    CONTAINING_RECORD!(iface, HlinkFrame, IHlinkFrame_iface)
}

unsafe extern "system" fn HlinkFrame_QueryInterface(
    iface: *mut IHlinkFrame,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn HlinkFrame_AddRef(iface: *mut IHlinkFrame) -> ULONG {
    let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn HlinkFrame_Release(iface: *mut IHlinkFrame) -> ULONG {
    let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    return IUnknown_Release((*This).outer);
}

unsafe extern "system" fn HlinkFrame_SetBrowseContext(
    iface: *mut IHlinkFrame,
    pihlbc: *mut IHlinkBrowseContext,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    FIXME!("(%p)->(%p)\n", This, pihlbc);
    E_NOTIMPL
}

unsafe extern "system" fn HlinkFrame_GetBrowseContext(
    iface: *mut IHlinkFrame,
    ppihlbc: *mut *mut IHlinkBrowseContext,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    FIXME!("(%p)->(%p)\n", This, ppihlbc);
    E_NOTIMPL
}
unsafe extern "system" fn HlinkFrame_Navigate(
    iface: *mut IHlinkFrame,
    grfHLNF: DWORD,
    pbc: LPBC,
    pibsc: *mut IBindStatusCallback,
    pihlNavigate: *mut IHlink,
) -> HRESULT {
    unsafe {
        let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
        let mut mon: *mut IMoniker = core::ptr::null_mut();
        let mut location: LPWSTR = core::ptr::null_mut();

        if grfHLNF != 0 {
            FIXME!("unsupported grfHLNF=%08lx\n", grfHLNF);
        }

        IHlink_GetMonikerReference(pihlNavigate, 1, &mut mon, &mut location);

        if !location.is_null() {
            CoTaskMemFree((location).cast());
        }

        if grfHLNF & HLNF_OPENINNEWWINDOW != 0 {
            return E_NOTIMPL;
        }

        return navigate_hlink((*This).doc_host, mon, pbc, pibsc);
    }
}

unsafe extern "system" fn HlinkFrame_OnNavigate(
    iface: *mut IHlinkFrame,
    grfHLNF: DWORD,
    pimkTarget: *mut IMoniker,
    pwzLocation: LPCWSTR,
    pwzFriendlyName: LPCWSTR,
    dwreserved: DWORD,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    FIXME!(
        "(%p)->(%08lx %p %s %s %ld)\n",
        This,
        grfHLNF,
        pimkTarget,
        debugstr_w(pwzLocation),
        debugstr_w(pwzFriendlyName),
        dwreserved
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn HlinkFrame_UpdateHlink(
    iface: *mut IHlinkFrame,
    uHLID: ULONG,
    pimkTarget: *mut IMoniker,
    pwzLocation: LPCWSTR,
    pwzFriendlyName: LPCWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_IHlinkFrame(iface);
    FIXME!(
        "(%p)->(%lu %p %s %s)\n",
        This,
        uHLID,
        pimkTarget,
        debugstr_w(pwzLocation),
        debugstr_w(pwzFriendlyName)
    );
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_ITargetFrame(iface: *mut ITargetFrame) -> *mut HlinkFrame {
    CONTAINING_RECORD!(iface, HlinkFrame, ITargetFrame_iface)
}

unsafe extern "system" fn TargetFrame_QueryInterface(
    iface: *mut ITargetFrame,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn TargetFrame_AddRef(iface: *mut ITargetFrame) -> ULONG {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn TargetFrame_Release(iface: *mut ITargetFrame) -> ULONG {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    return IUnknown_Release((*This).outer);
}
unsafe extern "system" fn TargetFrame_SetFrameName(
    mut iface: *mut ITargetFrame,
    mut pszFrameName: LPCWSTR,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(pszFrameName));
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame_GetFrameName(
    iface: *mut ITargetFrame,
    ppszFrameName: *mut LPWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, ppszFrameName);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame_GetParentFrame(
    iface: *mut ITargetFrame,
    ppunkParent: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, ppunkParent);
    E_NOTIMPL
}

unsafe extern "system" fn TargetFrame_FindFrame(
    iface: *mut ITargetFrame,
    pszTargetName: LPCWSTR,
    ppunkContextFrame: *mut IUnknown,
    dwFlags: DWORD,
    ppunkTargetFrame: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!(
        "(%p)->(%s %p %lx %p)\n",
        This,
        debugstr_w(pszTargetName),
        ppunkContextFrame,
        dwFlags,
        ppunkTargetFrame
    );
    E_NOTIMPL
}
unsafe extern "system" fn TargetFrame_SetFrameSrc(
    iface: *mut ITargetFrame,
    pszFrameSrc: LPCWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(pszFrameSrc));
    E_NOTIMPL
}

unsafe extern "system" fn TargetFrame_GetFrameSrc(
    iface: *mut ITargetFrame,
    ppszFrameSrc: *mut LPWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, ppszFrameSrc);
    E_NOTIMPL
}

unsafe extern "system" fn TargetFrame_GetFramesContainer(
    iface: *mut ITargetFrame,
    ppContainer: *mut *mut IOleContainer,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, ppContainer);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame_SetFrameOptions(
    iface: *mut ITargetFrame,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%lx)\n", This, dwFlags);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame_GetFrameOptions(
    iface: *mut ITargetFrame,
    pdwFlags: *mut DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, pdwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame_SetFrameMargins(
    iface: *mut ITargetFrame,
    dwWidth: DWORD,
    dwHeight: DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, dwWidth, dwHeight);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame_GetFrameMargins(
    iface: *mut ITargetFrame,
    pdwWidth: *mut DWORD,
    pdwHeight: *mut DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p %p)\n", This, pdwWidth, pdwHeight);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame_RemoteNavigate(
    iface: *mut ITargetFrame,
    cLength: ULONG,
    pulData: *mut ULONG,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%lu %p)\n", This, cLength, pulData);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame_OnChildFrameActivate(
    iface: *mut ITargetFrame,
    pUnkChildFrame: *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, pUnkChildFrame);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame_OnChildFrameDeactivate(
    iface: *mut ITargetFrame,
    pUnkChildFrame: *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame(iface);
    FIXME!("(%p)->(%p)\n", This, pUnkChildFrame);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_ITargetFrame2(iface: *mut ITargetFrame2) -> *mut HlinkFrame {
    CONTAINING_RECORD!(iface, HlinkFrame, ITargetFrame2_iface)
}

unsafe extern "system" fn TargetFrame2_QueryInterface(
    iface: *mut ITargetFrame2,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn TargetFrame2_AddRef(iface: *mut ITargetFrame2) -> ULONG {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn TargetFrame2_Release(iface: *mut ITargetFrame2) -> ULONG {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    return IUnknown_Release((*This).outer);
}
unsafe extern "system" fn TargetFrame2_SetFrameName(
    iface: *mut ITargetFrame2,
    pszFrameName: LPCWSTR,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(pszFrameName));
    E_NOTIMPL
}
unsafe extern "system" fn TargetFrame2_GetFrameName(
    iface: *mut ITargetFrame2,
    ppszFrameName: *mut LPWSTR,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%p)\n", This, ppszFrameName);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame2_GetParentFrame(
    iface: *mut ITargetFrame2,
    ppunkParent: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%p)\n", This, ppunkParent);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame2_SetFrameSrc(
    iface: *mut ITargetFrame2,
    pszFrameSrc: LPCWSTR,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(pszFrameSrc));
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame2_GetFrameSrc(
    iface: *mut ITargetFrame2,
    ppszFrameSrc: *mut LPWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->()\n", This);
    E_NOTIMPL
}
unsafe extern "system" fn TargetFrame2_GetFramesContainer(
    iface: *mut ITargetFrame2,
    ppContainer: *mut *mut IOleContainer,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%p)\n", This, ppContainer);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame2_SetFrameOptions(
    iface: *mut ITargetFrame2,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%lx)\n", This, dwFlags);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame2_GetFrameOptions(
    iface: *mut ITargetFrame2,
    pdwFlags: *mut DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%p)\n", This, pdwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame2_SetFrameMargins(
    iface: *mut ITargetFrame2,
    dwWidth: DWORD,
    dwHeight: DWORD,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, dwWidth, dwHeight);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame2_GetFrameMargins(
    iface: *mut ITargetFrame2,
    pdwWidth: *mut DWORD,
    pdwHeight: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!("(%p)->(%p %p)\n", This, pdwWidth, pdwHeight);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFrame2_FindFrame(
    iface: *mut ITargetFrame2,
    pszTargetName: LPCWSTR,
    dwFlags: DWORD,
    ppunkTargetFrame: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!(
        "(%p)->(%s %lx %p)\n",
        This,
        debugstr_w(pszTargetName),
        dwFlags,
        ppunkTargetFrame
    );
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFrame2_GetTargetAlias(
    iface: *mut ITargetFrame2,
    pszTargetName: LPCWSTR,
    ppszTargetAlias: *mut LPWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFrame2(iface);
    FIXME!(
        "(%p)->(%s %p)\n",
        This,
        debugstr_w(pszTargetName),
        ppszTargetAlias
    );
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_ITargetFramePriv2(iface: *mut ITargetFramePriv2) -> *mut HlinkFrame {
    CONTAINING_RECORD!(iface, HlinkFrame, ITargetFramePriv2_iface)
}

unsafe extern "system" fn TargetFramePriv2_QueryInterface(
    iface: *mut ITargetFramePriv2,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn TargetFramePriv2_AddRef(iface: *mut ITargetFramePriv2) -> ULONG {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn TargetFramePriv2_Release(iface: *mut ITargetFramePriv2) -> ULONG {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    return IUnknown_Release((*This).outer);
}
unsafe extern "system" fn TargetFramePriv2_FindFrameDownwards(
    iface: *mut ITargetFramePriv2,
    pszTargetName: LPCWSTR,
    dwFlags: DWORD,
    ppunkTargetFrame: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    FIXME!(
        "(%p)->(%s %lx %p)\n",
        This,
        debugstr_w(pszTargetName),
        dwFlags,
        ppunkTargetFrame
    );
    E_NOTIMPL
}

unsafe extern "system" fn TargetFramePriv2_FindFrameInContext(
    iface: *mut ITargetFramePriv2,
    pszTargetName: LPCWSTR,
    punkContextFrame: *mut IUnknown,
    dwFlags: DWORD,
    ppunkTargetFrame: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    FIXME!(
        "(%p)->(%s %p %lx %p)\n",
        This,
        debugstr_w(pszTargetName),
        punkContextFrame,
        dwFlags,
        ppunkTargetFrame
    );
    E_NOTIMPL
}

unsafe extern "system" fn TargetFramePriv2_OnChildFrameActivate(
    iface: *mut ITargetFramePriv2,
    pUnkChildFrame: *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    FIXME!("(%p)->(%p)\n", This, pUnkChildFrame);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFramePriv2_OnChildFrameDeactivate(
    iface: *mut ITargetFramePriv2,
    pUnkChildFrame: *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    FIXME!("(%p)->(%p)\n", This, pUnkChildFrame);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetFramePriv2_NavigateHack(
    iface: *mut ITargetFramePriv2,
    grfHLNF: DWORD,
    pbc: LPBC,
    pibsc: *mut IBindStatusCallback,
    pszTargetName: LPCWSTR,
    pszUrl: LPCWSTR,
    pszLocation: LPCWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    FIXME!(
        "(%p)->(%lx %p %p %s %s %s)\n",
        This,
        grfHLNF,
        pbc,
        pibsc,
        debugstr_w(pszTargetName),
        debugstr_w(pszUrl),
        debugstr_w(pszLocation)
    );
    E_NOTIMPL
}

unsafe extern "system" fn TargetFramePriv2_FindBrowserByIndex(
    iface: *mut ITargetFramePriv2,
    dwID: DWORD,
    ppunkBrowser: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    FIXME!("(%p)->(%ld %p)\n", This, dwID, ppunkBrowser);
    return E_NOTIMPL;
}
unsafe extern "system" fn TargetFramePriv2_AggregatedNavigation2(
    iface: *mut ITargetFramePriv2,
    grfHLNF: DWORD,
    pbc: LPBC,
    pibsc: *mut IBindStatusCallback,
    pszTargetName: LPCWSTR,
    pUri: *mut IUri,
    pszLocation: LPCWSTR,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_ITargetFramePriv2(iface);
    TRACE!(
        "(%p)->(%lx %p %p %s %p %s)\n",
        This,
        grfHLNF,
        pbc,
        pibsc,
        debugstr_w(pszTargetName),
        pUri,
        debugstr_w(pszLocation)
    );
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = CreateURLMonikerEx2(core::ptr::null_mut(), pUri, &mut mon, 0);
    if hres < 0 {
        return hres;
    }

    hres = navigate_hlink((*This).doc_host, mon, pbc, pibsc);
    IMoniker_Release(mon);
    return hres;
}
unsafe extern "C" fn impl_from_IWebBrowserPriv2IE9(
    iface: *mut IWebBrowserPriv2IE9,
) -> *mut HlinkFrame {
    return CONTAINING_RECORD!(iface, HlinkFrame, IWebBrowserPriv2IE9_iface);
}
unsafe extern "system" fn WebBrowserPriv2IE9_QueryInterface(
    iface: *mut IWebBrowserPriv2IE9,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_IWebBrowserPriv2IE9(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn WebBrowserPriv2IE9_AddRef(iface: *mut IWebBrowserPriv2IE9) -> ULONG {
    let This: *mut HlinkFrame = impl_from_IWebBrowserPriv2IE9(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn WebBrowserPriv2IE9_Release(iface: *mut IWebBrowserPriv2IE9) -> ULONG {
    let This: *mut HlinkFrame = impl_from_IWebBrowserPriv2IE9(iface);
    return IUnknown_Release((*This).outer);
}
unsafe extern "system" fn WebBrowserPriv2IE9_NavigateWithBindCtx2(
    iface: *mut IWebBrowserPriv2IE9,
    uri: *mut IUri,
    flags: *mut VARIANT,
    target_frame: *mut VARIANT,
    post_data: *mut VARIANT,
    headers: *mut VARIANT,
    bind_ctx: *mut IBindCtx,
    url_fragment: LPOLESTR,
    unused: DWORD,
) -> HRESULT {
    let This: *mut HlinkFrame = impl_from_IWebBrowserPriv2IE9(iface);
    FIXME!(
        "(%p)->(%p %s %s %s %s %p %s)\n",
        This,
        uri,
        debugstr_variant(flags),
        debugstr_variant(target_frame),
        debugstr_variant(post_data),
        debugstr_variant(headers),
        bind_ctx,
        debugstr_w(url_fragment)
    );
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HlinkFrame_QI(
    This: *mut HlinkFrame,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> BOOL {
    if IsEqualGUID!(&raw const IID_IHlinkFrame, riid) != false {
        *ppv = &raw mut (*This).IHlinkFrame_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_ITargetFrame, riid) != false {
        *ppv = &raw mut (*This).ITargetFrame_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_ITargetFrame2, riid) != false {
        *ppv = &raw mut (*This).ITargetFrame2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_ITargetFramePriv, riid) != false {
        *ppv = &raw mut (*This).ITargetFramePriv2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_ITargetFramePriv2, riid) != false {
        *ppv = &raw mut (*This).ITargetFramePriv2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWebBrowserPriv2IE9, riid) != false {
        *ppv = &raw mut (*This).IWebBrowserPriv2IE9_iface as *mut core::ffi::c_void;
    } else {
        return (FALSE) as BOOL;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn HlinkFrame_Init(
    This: *mut HlinkFrame,
    outer: *mut IUnknown,
    doc_host: *mut DocHost,
) {
    (*This).IHlinkFrame_iface.lpVtbl = core::ptr::addr_of!(HlinkFrameVtbl);
    (*This).ITargetFrame_iface.lpVtbl = core::ptr::addr_of!(TargetFrameVtbl);
    (*This).ITargetFrame2_iface.lpVtbl = core::ptr::addr_of!(TargetFrame2Vtbl);
    (*This).ITargetFramePriv2_iface.lpVtbl = core::ptr::addr_of!(TargetFramePriv2Vtbl);
    (*This).IWebBrowserPriv2IE9_iface.lpVtbl = core::ptr::addr_of!(WebBrowserPriv2IE9Vtbl);

    (*This).outer = outer;
    (*This).doc_host = doc_host;
}

// COM vtable tables — generated from navigate.c by vtbl_gen.py
/// navigate.c:465 `static const IBindStatusCallbackVtbl BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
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

/// navigate.c:530 `static const IHttpNegotiateVtbl HttpNegotiateVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HttpNegotiateVtbl: IHttpNegotiateVtbl = IHttpNegotiateVtbl {
    QueryInterface: Some(HttpNegotiate_QueryInterface),
    AddRef: Some(HttpNegotiate_AddRef),
    Release: Some(HttpNegotiate_Release),
    BeginningTransaction: Some(HttpNegotiate_BeginningTransaction),
    OnResponse: Some(HttpNegotiate_OnResponse),
};

/// navigate.c:581 `static const IHttpSecurityVtbl HttpSecurityVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HttpSecurityVtbl: IHttpSecurityVtbl = IHttpSecurityVtbl {
    QueryInterface: Some(HttpSecurity_QueryInterface),
    AddRef: Some(HttpSecurity_AddRef),
    Release: Some(HttpSecurity_Release),
    GetWindow: Some(HttpSecurity_GetWindow),
    OnSecurityProblem: Some(HttpSecurity_OnSecurityProblem),
};

/// navigate.c:1280 `static const IHlinkFrameVtbl HlinkFrameVtbl`  (slot order: rust:types_amd64.rs)
pub static HlinkFrameVtbl: IHlinkFrameVtbl = IHlinkFrameVtbl {
    QueryInterface: Some(HlinkFrame_QueryInterface),
    AddRef: Some(HlinkFrame_AddRef),
    Release: Some(HlinkFrame_Release),
    SetBrowseContext: Some(HlinkFrame_SetBrowseContext),
    GetBrowseContext: Some(HlinkFrame_GetBrowseContext),
    Navigate: Some(HlinkFrame_Navigate),
    OnNavigate: Some(HlinkFrame_OnNavigate),
    UpdateHlink: Some(HlinkFrame_UpdateHlink),
};

/// navigate.c:1414 `static const ITargetFrameVtbl TargetFrameVtbl`  (slot order: rust:types_amd64.rs)
pub static TargetFrameVtbl: ITargetFrameVtbl = ITargetFrameVtbl {
    QueryInterface: Some(TargetFrame_QueryInterface),
    AddRef: Some(TargetFrame_AddRef),
    Release: Some(TargetFrame_Release),
    SetFrameName: Some(TargetFrame_SetFrameName),
    GetFrameName: Some(TargetFrame_GetFrameName),
    GetParentFrame: Some(TargetFrame_GetParentFrame),
    FindFrame: Some(TargetFrame_FindFrame),
    SetFrameSrc: Some(TargetFrame_SetFrameSrc),
    GetFrameSrc: Some(TargetFrame_GetFrameSrc),
    GetFramesContainer: Some(TargetFrame_GetFramesContainer),
    SetFrameOptions: Some(TargetFrame_SetFrameOptions),
    GetFrameOptions: Some(TargetFrame_GetFrameOptions),
    SetFrameMargins: Some(TargetFrame_SetFrameMargins),
    GetFrameMargins: Some(TargetFrame_GetFrameMargins),
    RemoteNavigate: Some(TargetFrame_RemoteNavigate),
    OnChildFrameActivate: Some(TargetFrame_OnChildFrameActivate),
    OnChildFrameDeactivate: Some(TargetFrame_OnChildFrameDeactivate),
};

/// navigate.c:1541 `static const ITargetFrame2Vtbl TargetFrame2Vtbl`  (slot order: rust:types_amd64.rs)
pub static TargetFrame2Vtbl: ITargetFrame2Vtbl = ITargetFrame2Vtbl {
    QueryInterface: Some(TargetFrame2_QueryInterface),
    AddRef: Some(TargetFrame2_AddRef),
    Release: Some(TargetFrame2_Release),
    SetFrameName: Some(TargetFrame2_SetFrameName),
    GetFrameName: Some(TargetFrame2_GetFrameName),
    GetParentFrame: Some(TargetFrame2_GetParentFrame),
    SetFrameSrc: Some(TargetFrame2_SetFrameSrc),
    GetFrameSrc: Some(TargetFrame2_GetFrameSrc),
    GetFramesContainer: Some(TargetFrame2_GetFramesContainer),
    SetFrameOptions: Some(TargetFrame2_SetFrameOptions),
    GetFrameOptions: Some(TargetFrame2_GetFrameOptions),
    SetFrameMargins: Some(TargetFrame2_SetFrameMargins),
    GetFrameMargins: Some(TargetFrame2_GetFrameMargins),
    FindFrame: Some(TargetFrame2_FindFrame),
    GetTargetAlias: Some(TargetFrame2_GetTargetAlias),
};

/// navigate.c:1653 `static const ITargetFramePriv2Vtbl TargetFramePriv2Vtbl`  (slot order: rust:types_amd64.rs)
pub static TargetFramePriv2Vtbl: ITargetFramePriv2Vtbl = ITargetFramePriv2Vtbl {
    QueryInterface: Some(TargetFramePriv2_QueryInterface),
    AddRef: Some(TargetFramePriv2_AddRef),
    Release: Some(TargetFramePriv2_Release),
    FindFrameDownwards: Some(TargetFramePriv2_FindFrameDownwards),
    FindFrameInContext: Some(TargetFramePriv2_FindFrameInContext),
    OnChildFrameActivate: Some(TargetFramePriv2_OnChildFrameActivate),
    OnChildFrameDeactivate: Some(TargetFramePriv2_OnChildFrameDeactivate),
    NavigateHack: Some(TargetFramePriv2_NavigateHack),
    FindBrowserByIndex: Some(TargetFramePriv2_FindBrowserByIndex),
    AggregatedNavigation2: Some(TargetFramePriv2_AggregatedNavigation2),
};

/// navigate.c:1698 `static const IWebBrowserPriv2IE9Vtbl WebBrowserPriv2IE9Vtbl`  (slot order: rust:types_amd64.rs)
pub static WebBrowserPriv2IE9Vtbl: IWebBrowserPriv2IE9Vtbl = IWebBrowserPriv2IE9Vtbl {
    QueryInterface: Some(WebBrowserPriv2IE9_QueryInterface),
    AddRef: Some(WebBrowserPriv2IE9_AddRef),
    Release: Some(WebBrowserPriv2IE9_Release),
    NavigateWithBindCtx2: Some(WebBrowserPriv2IE9_NavigateWithBindCtx2),
};
