use crate::mshtml::htmlevent::call_event_handlers;
use crate::mshtml::nsembed::create_nsxhr;
use crate::mshtml::main::debugstr_mshtml_guid;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlevent::get_event_handler;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::nsembed::nsACString_Finish;
use crate::mshtml::nsembed::nsACString_GetData;
use crate::mshtml::nsembed::nsACString_Init;
use crate::mshtml::nsembed::nsACString_InitDepend;
use crate::mshtml::nsembed::nsAString_Finish;
use crate::mshtml::nsembed::nsAString_Init;
use crate::mshtml::nsembed::nsAString_InitDepend;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::nsembed::return_nsstr;
use crate::mshtml::htmlevent::set_event_handler;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLXMLHttpRequest_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: None,
        invoke: None,
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: Some(
            HTMLXMLHttpRequest_bind_event
                as unsafe extern "C" fn(*mut DispatchEx, ::core::ffi::c_int) -> (),
        ),
    }
};

static mut HTMLXMLHttpRequest_iface_tids: [tid_t; 2] = [IHTMLXMLHttpRequest_tid, NULL_tid];

static mut HTMLXMLHttpRequest_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLXMLHttpRequest_dispex_vtbl as *mut dispex_static_data_vtbl_t,
        disp_tid: DispHTMLXMLHttpRequest_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLXMLHttpRequest_iface_tids as *const tid_t,
    }
};

static mut HTMLXMLHttpRequestFactory_iface_tids: [tid_t; 2] =
    [IHTMLXMLHttpRequestFactory_tid, NULL_tid];

static mut HTMLXMLHttpRequestFactory_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLXMLHttpRequestFactory_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLXMLHttpRequestFactory_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct XMLHttpReqEventListener {
    pub nsIDOMEventListener_iface: nsIDOMEventListener,
    pub ref_: LONG,
    pub xhr: *mut HTMLXMLHttpRequest,
}

#[repr(C)]
pub struct HTMLXMLHttpRequest {
    pub event_target: EventTarget,
    pub IHTMLXMLHttpRequest_iface: IHTMLXMLHttpRequest,
    pub ref_: LONG,
    pub nsxhr: *mut nsIXMLHttpRequest,
    pub event_listener: *mut XMLHttpReqEventListener,
}

pub type PHTMLXMLHttpRequest = *mut HTMLXMLHttpRequest;

unsafe extern "C" fn bstr_to_nsacstr(bstr: BSTR, str: *mut nsACString) -> HRESULT {
    let cstr: *mut core::ffi::c_char = heap_strdupWtoU(bstr as *const WCHAR);
    if cstr.is_null() {
        return E_OUTOFMEMORY;
    }
    nsACString_Init(str, cstr);
    heap_free(cstr as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn variant_to_nsastr(mut var: VARIANT, ret: *mut nsAString) -> HRESULT {
    match (V_VT!(core::ptr::addr_of_mut!(var))) as i32 {
        VT_NULL | VT_ERROR | VT_EMPTY => {
            nsAString_Init(ret, core::ptr::null_mut());
            return S_OK;
        }
        VT_BSTR => {
            nsAString_InitDepend(ret, V_BSTR!(core::ptr::addr_of_mut!(var)));
            return S_OK;
        }
        _ => {
            FIXME!("Unsupported VARIANT: %s\n", debugstr_variant(core::ptr::addr_of_mut!(var)));
            return E_INVALIDARG;
        }
    }
}

unsafe extern "C" fn return_nscstr(mut nsres: nsresult, mut nscstr: *mut nsACString, mut p: *mut BSTR) -> HRESULT {
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut len: ::core::ffi::c_int = 0;
    if NS_FAILED!(nsres) != 0 {
        ERR!("failed: %08x\n", nsres);
        nsACString_Finish(nscstr);
        return E_FAIL;
    }
    nsACString_GetData(nscstr, core::ptr::addr_of_mut!(str));
    if *str != 0 {
        len = MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            str as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        *p = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), len as UINT);
        if (*p).is_null() {
            nsACString_Finish(nscstr);
            return E_OUTOFMEMORY;
        }
        MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            str as LPCSTR,
            -(1 as ::core::ffi::c_int),
            *p,
            len,
        );
    } else {
        *p = ::core::ptr::null_mut::<OLECHAR>();
    }
    nsACString_Finish(nscstr);
    return S_OK;
}

unsafe extern "C" fn detach_xhr_event_listener(event_listener: *mut XMLHttpReqEventListener) {
    let mut event_target: *mut nsIDOMEventTarget = core::ptr::null_mut();
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    static mut readystatechangeW: [u16; 19] = [
    0x006Fu16, 0x006E, 0x0072, 0x0065, 0x0061, 0x0064, 0x0079, 0x0073, 0x0074, 0x0061,
    0x0074, 0x0065, 0x0063, 0x0068, 0x0061, 0x006E, 0x0067, 0x0065, 0x0000,
];

    nsres = nsIXMLHttpRequest_QueryInterface((*(*event_listener).xhr).nsxhr, core::ptr::addr_of!(IID_nsIDOMEventTarget), core::ptr::addr_of_mut!(event_target) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), core::ptr::addr_of!(readystatechangeW) as *const u16);
    nsres = nsIDOMEventTarget_RemoveEventListener(event_target, core::ptr::addr_of_mut!(str), core::ptr::addr_of_mut!((*event_listener).nsIDOMEventListener_iface), FALSE);
    nsAString_Finish(core::ptr::addr_of_mut!(str));
    nsIDOMEventTarget_Release(event_target);

    (*(*event_listener).xhr).event_listener = core::ptr::null_mut();
    (*event_listener).xhr = core::ptr::null_mut();
    nsIDOMEventListener_Release(core::ptr::addr_of_mut!((*event_listener).nsIDOMEventListener_iface));
}

unsafe extern "C" fn impl_from_nsIDOMEventListener(
    iface: *mut nsIDOMEventListener,
) -> *mut XMLHttpReqEventListener {
    (iface as *mut u8).sub(core::mem::offset_of!(XMLHttpReqEventListener, nsIDOMEventListener_iface)) as *mut XMLHttpReqEventListener
}

unsafe extern "system" fn XMLHttpReqEventListener_QueryInterface(
    iface: *mut nsIDOMEventListener,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut XMLHttpReqEventListener = impl_from_nsIDOMEventListener(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIDOMEventListener_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIDOMEventListener), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIDOMEventListener_iface) as *mut core::ffi::c_void;
    } else {
        *result = core::ptr::null_mut();
        return NS_NOINTERFACE;
    }

    nsIDOMEventListener_AddRef(core::ptr::addr_of_mut!((*This).nsIDOMEventListener_iface));
    return NS_OK;
}
unsafe extern "system" fn XMLHttpReqEventListener_AddRef(iface: *mut nsIDOMEventListener) -> nsrefcnt {
    let mut This: *mut XMLHttpReqEventListener = impl_from_nsIDOMEventListener(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn XMLHttpReqEventListener_Release(iface: *mut nsIDOMEventListener) -> nsrefcnt {
    let mut This: *mut XMLHttpReqEventListener = impl_from_nsIDOMEventListener(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        assert((*This).xhr.is_null());
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn XMLHttpReqEventListener_HandleEvent(iface: *mut nsIDOMEventListener, event: *mut nsIDOMEvent) -> nsresult {
    let This: *mut XMLHttpReqEventListener = impl_from_nsIDOMEventListener(iface);

    if (*This).xhr.is_null() {
        return NS_OK;
    }

    call_event_handlers(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw mut (*(*This).xhr).event_target,
        core::ptr::null_mut(),
        EVENTID_READYSTATECHANGE,
        &raw mut (*(*This).xhr).IHTMLXMLHttpRequest_iface as *mut IDispatch,
    );
    return NS_OK;
}

unsafe extern "C" fn impl_from_IHTMLXMLHttpRequest(
    iface: *mut IHTMLXMLHttpRequest,
) -> *mut HTMLXMLHttpRequest {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLXMLHttpRequest, IHTMLXMLHttpRequest_iface)) as *mut HTMLXMLHttpRequest
}

unsafe extern "system" fn HTMLXMLHttpRequest_QueryInterface(iface: *mut IHTMLXMLHttpRequest, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IHTMLXMLHttpRequest_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) != false {
        *ppv = &raw mut (*This).IHTMLXMLHttpRequest_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLXMLHttpRequest, riid) != false {
        *ppv = &raw mut (*This).IHTMLXMLHttpRequest_iface as *mut ::core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).event_target.dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLXMLHttpRequest_AddRef(iface: *mut IHTMLXMLHttpRequest) -> ULONG {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let ref_0: LONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as LONG;
    // TRACE("(%p) ref=%d\n", This, ref); -- debug trace, no effect on the returned value
    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLXMLHttpRequest_Release(mut iface: *mut IHTMLXMLHttpRequest) -> ULONG {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut ref_0: LONG = InterlockedDecrement(
        &raw mut (*This).ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        if !(*This).event_listener.is_null() {
            detach_xhr_event_listener((*This).event_listener);
        }
        release_dispex(&raw mut (*This).event_target.dispex);
        nsIXMLHttpRequest_Release((*This).nsxhr);
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLXMLHttpRequest_GetTypeInfoCount(
    iface: *mut IHTMLXMLHttpRequest,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}

unsafe extern "system" fn HTMLXMLHttpRequest_GetTypeInfo(
    iface: *mut IHTMLXMLHttpRequest,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);

    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLXMLHttpRequest_GetIDsOfNames(
    iface: *mut IHTMLXMLHttpRequest,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLXMLHttpRequest_Invoke(iface: *mut IHTMLXMLHttpRequest, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLXMLHttpRequest_get_readyState(iface: *mut IHTMLXMLHttpRequest, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut val: UINT16 = 0;
    let mut nsres: nsresult;

    if p.is_null() {
        return E_POINTER;
    }
    nsres = nsIXMLHttpRequest_GetReadyState((*This).nsxhr, core::ptr::addr_of_mut!(val));
    if NS_FAILED!(nsres) {
        ERR!("nsIXMLHttpRequest_GetReadyState failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = val as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLXMLHttpRequest_get_responseBody(iface: *mut IHTMLXMLHttpRequest, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLXMLHttpRequest_get_responseText(
    mut iface: *mut IHTMLXMLHttpRequest,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_POINTER;
    }

    nsAString_Init(&raw mut nsstr, core::ptr::null::<PRUnichar>());
    nsres = nsIXMLHttpRequest_GetResponseText((*This).nsxhr, &raw mut nsstr);
    return return_nsstr(nsres, &raw mut nsstr, p);
}

unsafe extern "system" fn HTMLXMLHttpRequest_get_responseXML(mut iface: *mut IHTMLXMLHttpRequest, mut p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLXMLHttpRequest_get_status(iface: *mut IHTMLXMLHttpRequest, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut val: DWORD = 0;
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_POINTER;
    }

    nsres = nsIXMLHttpRequest_GetStatus((*This).nsxhr, core::ptr::addr_of_mut!(val));
    if NS_FAILED!(nsres) {
        ERR!("nsIXMLHttpRequest_GetStatus failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = val as LONG;
    if val == 0 {
        return E_FAIL; /* WinAPI thinks this is an error */
    }

    return S_OK;
}
unsafe extern "system" fn HTMLXMLHttpRequest_get_statusText(iface: *mut IHTMLXMLHttpRequest, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut nscstr: nsACString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    let mut state: LONG = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    if p.is_null() {
        return E_POINTER;
    }

    hres = IHTMLXMLHttpRequest_get_readyState(iface, &raw mut state);
    if hres < 0 {
        return hres;
    }

    if state < 2 {
        *p = core::ptr::null_mut();
        return E_FAIL;
    }

    nsACString_Init(&raw mut nscstr, core::ptr::null());
    nsres = nsIXMLHttpRequest_GetStatusText((*This).nsxhr, &raw mut nscstr);
    return return_nscstr(nsres, &raw mut nscstr, p);
}

unsafe extern "system" fn HTMLXMLHttpRequest_put_onreadystatechange(iface: *mut IHTMLXMLHttpRequest, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);

    return set_event_handler(&raw mut (*This).event_target, EVENTID_READYSTATECHANGE, &raw mut v);
}

unsafe extern "system" fn HTMLXMLHttpRequest_get_onreadystatechange(iface: *mut IHTMLXMLHttpRequest, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return get_event_handler(core::ptr::addr_of_mut!((*This).event_target), EVENTID_READYSTATECHANGE, p);
}
unsafe extern "system" fn HTMLXMLHttpRequest_abort(iface: *mut IHTMLXMLHttpRequest) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->()\n", This);

    nsres = nsIXMLHttpRequest_SlowAbort((*This).nsxhr);
    if NS_FAILED!(nsres) {
        ERR!("nsIXMLHttpRequest_SlowAbort failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLXMLHttpRequest_open(iface: *mut IHTMLXMLHttpRequest, bstrMethod: BSTR, bstrUrl: BSTR, varAsync: VARIANT, varUser: VARIANT, varPassword: VARIANT) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut method: nsACString = core::mem::zeroed();
    let mut url: nsACString = core::mem::zeroed();
    let mut user: nsAString = core::mem::zeroed();
    let mut password: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if V_VT!(&raw mut varAsync) as ::core::ffi::c_int != VT_BOOL {
        return E_FAIL;
    }

    /* Note: Starting with Gecko 30.0 (Firefox 30.0 / Thunderbird 30.0 / SeaMonkey 2.27),
     * synchronous requests on the main thread have been deprecated due to the negative
     * effects to the user experience.
     */
    if V_BOOL(&raw mut varAsync) == 0 {
        return E_FAIL;
    }

    hres = variant_to_nsastr(varUser, &raw mut user);
    if hres < 0 {
        return hres;
    }
    hres = variant_to_nsastr(varPassword, &raw mut password);
    if hres < 0 {
        nsAString_Finish(&raw mut user);
        return hres;
    }

    hres = bstr_to_nsacstr(bstrMethod, &raw mut method);
    if hres < 0 {
        nsAString_Finish(&raw mut user);
        nsAString_Finish(&raw mut password);
        return hres;
    }
    hres = bstr_to_nsacstr(bstrUrl, &raw mut url);
    if hres < 0 {
        nsAString_Finish(&raw mut user);
        nsAString_Finish(&raw mut password);
        nsACString_Finish(&raw mut method);
        return hres;
    }

    nsres = nsIXMLHttpRequest_Open(
        (*This).nsxhr,
        &raw mut method,
        &raw mut url,
        TRUE,
        &raw mut user,
        &raw mut password,
        0,
    );

    nsACString_Finish(&raw mut method);
    nsACString_Finish(&raw mut url);
    nsAString_Finish(&raw mut user);
    nsAString_Finish(&raw mut password);

    if NS_FAILED!(nsres) {
        ERR!("nsIXMLHttpRequest_Open failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLXMLHttpRequest_send(mut iface: *mut IHTMLXMLHttpRequest, mut varBody: VARIANT) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut nsres: nsresult = 0;

    let vt = V_VT!(core::ptr::addr_of_mut!(varBody));
    if !(((vt as i32) == (VT_NULL))
        || ((vt as i32) == (VT_EMPTY))
        || ((vt as i32) == (VT_ERROR)))
    {
        FIXME!("varBody(%s) unsupported\n", debugstr_variant(core::ptr::addr_of_mut!(varBody)));
        return E_FAIL;
    }

    nsres = nsIXMLHttpRequest_Send((*This).nsxhr, core::ptr::null_mut());

    if NS_FAILED!(nsres) {
        ERR!("nsIXMLHttpRequest_Send failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLXMLHttpRequest_getAllResponseHeaders(
    mut iface: *mut IHTMLXMLHttpRequest,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut nscstr: nsACString = __WIDL_nsiface_generated_name_0000000A {
        v: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        d1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        d2: 0,
        d3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    let mut state: LONG = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_POINTER;
    }
    hres = IHTMLXMLHttpRequest_get_readyState(iface, &raw mut state);
    if hres < 0 {
        return hres;
    }
    if state < 2 {
        *p = ::core::ptr::null_mut::<OLECHAR>();
        return E_FAIL;
    }
    nsACString_Init(&raw mut nscstr, ::core::ptr::null::<::core::ffi::c_char>());
    nsres = nsIXMLHttpRequest_GetAllResponseHeaders((*This).nsxhr, &raw mut nscstr);
    return return_nscstr(nsres, &raw mut nscstr, p);
}

unsafe extern "system" fn HTMLXMLHttpRequest_getResponseHeader(
    iface: *mut IHTMLXMLHttpRequest,
    bstrHeader: BSTR,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let mut header: nsACString = nsACString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut ret: nsACString = nsACString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut cstr: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    let mut state: LONG = 0;

    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(bstrHeader as *const WCHAR), p);

    if p.is_null() {
        return E_POINTER;
    }
    if bstrHeader.is_null() {
        return E_INVALIDARG;
    }

    hres = IHTMLXMLHttpRequest_get_readyState(iface, core::ptr::addr_of_mut!(state));
    if hres < 0 {
        return hres;
    }

    if state < 2 {
        *p = core::ptr::null_mut();
        return E_FAIL;
    }

    cstr = heap_strdupWtoU(bstrHeader as *const WCHAR);
    nsACString_InitDepend(core::ptr::addr_of_mut!(header), cstr);
    nsACString_Init(core::ptr::addr_of_mut!(ret), core::ptr::null::<core::ffi::c_char>());

    nsres = nsIXMLHttpRequest_GetResponseHeader(
        (*This).nsxhr,
        core::ptr::addr_of_mut!(header),
        core::ptr::addr_of_mut!(ret),
    );

    nsACString_Finish(core::ptr::addr_of_mut!(header));
    heap_free(cstr as *mut core::ffi::c_void);
    return return_nscstr(nsres, core::ptr::addr_of_mut!(ret), p);
}
unsafe extern "system" fn HTMLXMLHttpRequest_setRequestHeader(iface: *mut IHTMLXMLHttpRequest, bstrHeader: BSTR, bstrValue: BSTR) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_IHTMLXMLHttpRequest(iface);
    let _ = bstrHeader;
    let _ = bstrValue;
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLXMLHttpRequest {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLXMLHttpRequest, event_target.dispex)) as *mut HTMLXMLHttpRequest
}

unsafe extern "C" fn HTMLXMLHttpRequest_bind_event(dispex: *mut DispatchEx, eid: ::core::ffi::c_int) {
    let mut This: *mut HTMLXMLHttpRequest = impl_from_DispatchEx(dispex);
    let mut nstarget: *mut nsIDOMEventTarget = core::ptr::null_mut();
    let mut type_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    static readystatechangeW: [u16; 17] = [
    0x0072u16, 0x0065, 0x0061, 0x0064, 0x0079, 0x0073, 0x0074, 0x0061, 0x0074, 0x0065,
    0x0063, 0x0068, 0x0061, 0x006E, 0x0067, 0x0065, 0x0000,
];

    assert!(eid == (EVENTID_READYSTATECHANGE) as i32);

    if !(*This).event_listener.is_null() {
        return;
    }

    (*This).event_listener = heap_alloc(core::mem::size_of::<XMLHttpReqEventListener>())
        as *mut XMLHttpReqEventListener;
    if (*This).event_listener.is_null() {
        return;
    }

    (*(*This).event_listener).nsIDOMEventListener_iface.lpVtbl =
        core::ptr::addr_of!(XMLHttpReqEventListenerVtbl);
    (*(*This).event_listener).ref_ = 1;
    (*(*This).event_listener).xhr = This;

    nsres = nsIXMLHttpRequest_QueryInterface(
        (*This).nsxhr,
        core::ptr::addr_of!(IID_nsIDOMEventTarget),
        core::ptr::addr_of_mut!(nstarget) as *mut *mut ::core::ffi::c_void,
    );
    assert!(nsres == NS_OK);

    nsAString_InitDepend(
        core::ptr::addr_of_mut!(type_str),
        core::ptr::addr_of!(readystatechangeW) as *const PRUnichar,
    );
    nsres = nsIDOMEventTarget_AddEventListener(
        nstarget,
        core::ptr::addr_of_mut!(type_str),
        core::ptr::addr_of_mut!((*(*This).event_listener).nsIDOMEventListener_iface),
        FALSE,
        TRUE,
        2,
    );
    nsAString_Finish(core::ptr::addr_of_mut!(type_str));
    nsIDOMEventTarget_Release(nstarget);
    if NS_FAILED!(nsres) {
        ERR!("AddEventListener failed: %08x\n", nsres);
    }
}

unsafe extern "C" fn impl_from_IHTMLXMLHttpRequestFactory(
    iface: *mut IHTMLXMLHttpRequestFactory,
) -> *mut HTMLXMLHttpRequestFactory {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLXMLHttpRequestFactory, IHTMLXMLHttpRequestFactory_iface)) as *mut HTMLXMLHttpRequestFactory
}

unsafe extern "system" fn HTMLXMLHttpRequestFactory_QueryInterface(iface: *mut IHTMLXMLHttpRequestFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLXMLHttpRequestFactory_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDispatch), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLXMLHttpRequestFactory_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IHTMLXMLHttpRequestFactory), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLXMLHttpRequestFactory_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLXMLHttpRequestFactory_AddRef(
    mut iface: *mut IHTMLXMLHttpRequestFactory,
) -> ULONG {
    let mut This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLXMLHttpRequestFactory_Release(
    iface: *mut IHTMLXMLHttpRequestFactory,
) -> ULONG {
    let This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLXMLHttpRequestFactory_GetTypeInfoCount(iface: *mut IHTMLXMLHttpRequestFactory, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLXMLHttpRequestFactory_GetTypeInfo(
    iface: *mut IHTMLXMLHttpRequestFactory,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);

    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLXMLHttpRequestFactory_GetIDsOfNames(
    iface: *mut IHTMLXMLHttpRequestFactory,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLXMLHttpRequestFactory_Invoke(iface: *mut IHTMLXMLHttpRequestFactory, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLXMLHttpRequestFactory_create(iface: *mut IHTMLXMLHttpRequestFactory, p: *mut *mut IHTMLXMLHttpRequest) -> HRESULT {
    let mut This: *mut HTMLXMLHttpRequestFactory = impl_from_IHTMLXMLHttpRequestFactory(iface);
    let mut ret: *mut HTMLXMLHttpRequest = core::ptr::null_mut();
    let mut nsxhr: *mut nsIXMLHttpRequest = core::ptr::null_mut();

    nsxhr = create_nsxhr((*(*(*This).window).base.outer_window).nswindow);
    if nsxhr.is_null() {
        return E_FAIL;
    }

    ret = heap_alloc_zero(core::mem::size_of::<HTMLXMLHttpRequest>() as size_t) as *mut HTMLXMLHttpRequest;
    if ret.is_null() {
        nsIXMLHttpRequest_Release(nsxhr);
        return E_OUTOFMEMORY;
    }
    (*ret).nsxhr = nsxhr;

    (*ret).IHTMLXMLHttpRequest_iface.lpVtbl = core::ptr::addr_of!(HTMLXMLHttpRequestVtbl);
    init_dispex(
        core::ptr::addr_of_mut!((*ret).event_target.dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLXMLHttpRequest_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLXMLHttpRequest_dispex),
    );
    (*ret).ref_ = 1 as LONG;

    *p = core::ptr::addr_of_mut!((*ret).IHTMLXMLHttpRequest_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLXMLHttpRequestFactory_Create(
    mut window: *mut HTMLInnerWindow,
    mut ret_ptr: *mut *mut HTMLXMLHttpRequestFactory,
) -> HRESULT {
    let mut ret: *mut HTMLXMLHttpRequestFactory =
        core::ptr::null_mut::<HTMLXMLHttpRequestFactory>();
    ret = heap_alloc(core::mem::size_of::<HTMLXMLHttpRequestFactory>() as size_t)
        as *mut HTMLXMLHttpRequestFactory;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLXMLHttpRequestFactory_iface.lpVtbl =
        core::ptr::addr_of!(HTMLXMLHttpRequestFactoryVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).window = window;
    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLXMLHttpRequestFactory_iface) as *mut IUnknown,
        core::ptr::addr_of!(HTMLXMLHttpRequestFactory_dispex) as *mut _,
    );
    *ret_ptr = ret;
    return S_OK;
}

// COM vtable tables — generated from xmlhttprequest.c by vtbl_gen.py
/// xmlhttprequest.c:181 `static const nsIDOMEventListenerVtbl XMLHttpReqEventListenerVtbl`  (slot order: rust:types_amd64.rs)
pub static XMLHttpReqEventListenerVtbl: nsIDOMEventListenerVtbl = nsIDOMEventListenerVtbl {
    QueryInterface: Some(XMLHttpReqEventListener_QueryInterface),
    AddRef: Some(XMLHttpReqEventListener_AddRef),
    Release: Some(XMLHttpReqEventListener_Release),
    HandleEvent: Some(XMLHttpReqEventListener_HandleEvent),
};

/// xmlhttprequest.c:568 `static const IHTMLXMLHttpRequestVtbl HTMLXMLHttpRequestVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLXMLHttpRequestVtbl: IHTMLXMLHttpRequestVtbl = IHTMLXMLHttpRequestVtbl {
    QueryInterface: Some(HTMLXMLHttpRequest_QueryInterface),
    AddRef: Some(HTMLXMLHttpRequest_AddRef),
    Release: Some(HTMLXMLHttpRequest_Release),
    GetTypeInfoCount: Some(HTMLXMLHttpRequest_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLXMLHttpRequest_GetTypeInfo),
    GetIDsOfNames: Some(HTMLXMLHttpRequest_GetIDsOfNames),
    Invoke: Some(HTMLXMLHttpRequest_Invoke),
    get_readyState: Some(HTMLXMLHttpRequest_get_readyState),
    get_responseBody: Some(HTMLXMLHttpRequest_get_responseBody),
    get_responseText: Some(HTMLXMLHttpRequest_get_responseText),
    get_responseXML: Some(HTMLXMLHttpRequest_get_responseXML),
    get_status: Some(HTMLXMLHttpRequest_get_status),
    get_statusText: Some(HTMLXMLHttpRequest_get_statusText),
    put_onreadystatechange: Some(HTMLXMLHttpRequest_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLXMLHttpRequest_get_onreadystatechange),
    abort: Some(HTMLXMLHttpRequest_abort),
    open: Some(HTMLXMLHttpRequest_open),
    send: Some(HTMLXMLHttpRequest_send),
    getAllResponseHeaders: Some(HTMLXMLHttpRequest_getAllResponseHeaders),
    getResponseHeader: Some(HTMLXMLHttpRequest_getResponseHeader),
    setRequestHeader: Some(HTMLXMLHttpRequest_setRequestHeader),
};

/// xmlhttprequest.c:768 `static const IHTMLXMLHttpRequestFactoryVtbl HTMLXMLHttpRequestFactoryVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLXMLHttpRequestFactoryVtbl: IHTMLXMLHttpRequestFactoryVtbl = IHTMLXMLHttpRequestFactoryVtbl {
    QueryInterface: Some(HTMLXMLHttpRequestFactory_QueryInterface),
    AddRef: Some(HTMLXMLHttpRequestFactory_AddRef),
    Release: Some(HTMLXMLHttpRequestFactory_Release),
    GetTypeInfoCount: Some(HTMLXMLHttpRequestFactory_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLXMLHttpRequestFactory_GetTypeInfo),
    GetIDsOfNames: Some(HTMLXMLHttpRequestFactory_GetIDsOfNames),
    Invoke: Some(HTMLXMLHttpRequestFactory_Invoke),
    create: Some(HTMLXMLHttpRequestFactory_create),
};
