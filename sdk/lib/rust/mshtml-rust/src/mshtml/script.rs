use crate::mshtml::pluginhost::bind_activex_event;
use crate::mshtml::htmlevent::bind_target_event;
use crate::mshtml::htmldoc::get_doc_elem_by_id;
use crate::mshtml::htmldoc::get_document_charset;
use crate::mshtml::task::push_task;
use crate::mshtml::htmlscript::script_elem_from_nsscript;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut documentW: [WCHAR; 9] = [
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windowW: [WCHAR; 7] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut script_endW: [WCHAR; 10] = [
    '<' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    '>' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

#[cfg(target_pointer_width = "64")]
pub type CTXARG_T = DWORDLONG;
#[cfg(not(target_pointer_width = "64"))]
pub type CTXARG_T = DWORD;

#[cfg(target_pointer_width = "64")]
pub type IActiveScriptSiteDebugVtbl = IActiveScriptSiteDebug64Vtbl;
#[cfg(not(target_pointer_width = "64"))]
pub type IActiveScriptSiteDebugVtbl = IActiveScriptSiteDebug32Vtbl;

// script.c:26-43 renames the widl C wrappers per _WIN64 (IActiveScriptParse_Release ->
// IActiveScriptParse{64|32}_Release, ...). The prelude aliases the interface types per
// width, so one widl-shaped wrapper over the alias + CTXARG_T is each of those, on its arch.
#[inline]
unsafe fn IActiveScriptParse_Release(This: *mut IActiveScriptParse) -> ULONG {
    ((*(*This).lpVtbl).Release.unwrap_unchecked())(This)
}
#[inline]
unsafe fn IActiveScriptParse_InitNew(This: *mut IActiveScriptParse) -> HRESULT {
    ((*(*This).lpVtbl).InitNew.unwrap_unchecked())(This)
}
#[inline]
unsafe fn IActiveScriptParse_ParseScriptText(
    This: *mut IActiveScriptParse,
    pstrCode: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    punkContext: *mut IUnknown,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: CTXARG_T,
    ulStartingLineNumber: ULONG,
    dwFlags: DWORD,
    pvarResult: *mut VARIANT,
    pexcepinfo: *mut EXCEPINFO,
) -> HRESULT {
    ((*(*This).lpVtbl).ParseScriptText.unwrap_unchecked())(
        This, pstrCode, pstrItemName, punkContext, pstrDelimiter, dwSourceContextCookie,
        ulStartingLineNumber, dwFlags, pvarResult, pexcepinfo,
    )
}
#[inline]
unsafe fn IActiveScriptParseProcedure2_Release(This: *mut IActiveScriptParseProcedure2) -> ULONG {
    ((*(*This).lpVtbl).Release.unwrap_unchecked())(This)
}
#[inline]
unsafe fn IActiveScriptParseProcedure2_ParseProcedureText(
    This: *mut IActiveScriptParseProcedure2,
    pstrCode: LPCOLESTR,
    pstrFormalParams: LPCOLESTR,
    pstrProcedureName: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    punkContext: *mut IUnknown,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: CTXARG_T,
    ulStartingLineNumber: ULONG,
    dwFlags: DWORD,
    ppdisp: *mut *mut IDispatch,
) -> HRESULT {
    ((*(*This).lpVtbl).ParseProcedureText.unwrap_unchecked())(
        This, pstrCode, pstrFormalParams, pstrProcedureName, pstrItemName, punkContext,
        pstrDelimiter, dwSourceContextCookie, ulStartingLineNumber, dwFlags, ppdisp,
    )
}

#[repr(C)]
pub struct ScriptHost {
    pub IActiveScriptSite_iface: IActiveScriptSite,
    pub IActiveScriptSiteInterruptPoll_iface: IActiveScriptSiteInterruptPoll,
    pub IActiveScriptSiteWindow_iface: IActiveScriptSiteWindow,
    pub IActiveScriptSiteUIControl_iface: IActiveScriptSiteUIControl,
    pub IActiveScriptSiteDebug_iface: IActiveScriptSiteDebug,
    pub IServiceProvider_iface: IServiceProvider,

    pub ref_: i32,

    pub script: *mut IActiveScript,
    pub parse: *mut IActiveScriptParse,
    pub parse_proc: *mut IActiveScriptParseProcedure2,

    pub script_state: SCRIPTSTATE,

    pub window: *mut HTMLInnerWindow,

    pub guid: GUID,
    pub entry: list,
}
pub type PScriptHost = *mut ScriptHost;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fire_readystatechange_task_t {
    pub header: task_t,
    pub elem: *mut HTMLScriptElement,
}
pub type Pfire_readystatechange_task_t = *mut fire_readystatechange_task_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScriptBSC {
    pub bsc: BSCallback,

    pub script_elem: *mut HTMLScriptElement,
    pub scheme: DWORD,

    pub size: DWORD,
    pub buf: *mut i8,
    pub hres: HRESULT,
}
pub type PScriptBSC = *mut ScriptBSC;

unsafe extern "C" fn set_script_prop(script_host: *mut ScriptHost, property: DWORD, val: *mut VARIANT) {
    let mut script_prop: *mut IActiveScriptProperty = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IActiveScript_QueryInterface(
        (*script_host).script,
        core::ptr::addr_of!(IID_IActiveScriptProperty),
        core::ptr::addr_of_mut!(script_prop) as *mut *mut core::ffi::c_void,
    );
    if (hres) < 0 {
        WARN!("Could not get IActiveScriptProperty iface: %08x\n", hres);
        return;
    }

    hres = IActiveScriptProperty_SetProperty(script_prop, property, core::ptr::null_mut(), val);
    IActiveScriptProperty_Release(script_prop);
    if (hres) < 0 {
        WARN!("SetProperty(%x) failed: %08x\n", property, hres);
    }
}

unsafe extern "C" fn init_script_engine(script_host: *mut ScriptHost) -> BOOL {
    let mut safety: *mut IObjectSafety = core::ptr::null_mut();
    let mut state: SCRIPTSTATE = SCRIPTSTATE_UNINITIALIZED;
    let mut supported_opts: DWORD = 0;
    let mut enabled_opts: DWORD = 0;
    let mut var: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = IActiveScript_QueryInterface(
        (*script_host).script,
        core::ptr::addr_of!(IID_IActiveScriptParse),
        core::ptr::addr_of_mut!((*script_host).parse) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        WARN!("Could not get IActiveScriptHost: %08x\n", hres);
        return (FALSE) as BOOL;
    }

    hres = IActiveScript_QueryInterface(
        (*script_host).script,
        core::ptr::addr_of!(IID_IObjectSafety),
        core::ptr::addr_of_mut!(safety) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    hres = IObjectSafety_GetInterfaceSafetyOptions(
        safety,
        core::ptr::addr_of!(IID_IActiveScriptParse),
        core::ptr::addr_of_mut!(supported_opts),
        core::ptr::addr_of_mut!(enabled_opts),
    );
    if hres < 0 {
        // empty branch in C
    } else if (supported_opts & INTERFACE_USES_DISPEX) == 0 {
        // empty branch in C
    } else {
        hres = IObjectSafety_SetInterfaceSafetyOptions(
            safety,
            core::ptr::addr_of!(IID_IActiveScriptParse),
            (INTERFACESAFE_FOR_UNTRUSTED_DATA | INTERFACE_USES_DISPEX | INTERFACE_USES_SECURITY_MANAGER) as DWORD,
            (INTERFACESAFE_FOR_UNTRUSTED_DATA | INTERFACE_USES_DISPEX | INTERFACE_USES_SECURITY_MANAGER) as DWORD,
        );
        if hres < 0 {
            FIXME!("SetInterfaceSafetyOptions failed: %08x\n", hres);
        }
    }

    IObjectSafety_Release(safety);
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    var.n1.n2.vt = VT_I4 as VARTYPE;
    var.n1.n2.n3.lVal = 1 as LONG;
    set_script_prop(
        script_host,
        SCRIPTPROP_INVOKEVERSIONING as DWORD,
        core::ptr::addr_of_mut!(var),
    );

    var.n1.n2.vt = VT_BOOL as VARTYPE;
    var.n1.n2.n3.boolVal = VARIANT_TRUE as VARIANT_BOOL;
    set_script_prop(
        script_host,
        SCRIPTPROP_HACK_TRIDENTEVENTSINK as DWORD,
        core::ptr::addr_of_mut!(var),
    );

    hres = IActiveScriptParse_InitNew((*script_host).parse);
    if hres < 0 {
        WARN!("InitNew failed: %08x\n", hres);
        return (FALSE) as BOOL;
    }

    hres = IActiveScript_SetScriptSite(
        (*script_host).script,
        core::ptr::addr_of_mut!((*script_host).IActiveScriptSite_iface),
    );
    if hres < 0 {
        WARN!("SetScriptSite failed: %08x\n", hres);
        IActiveScript_Close((*script_host).script);
        return (FALSE) as BOOL;
    }

    hres = IActiveScript_GetScriptState(
        (*script_host).script,
        core::ptr::addr_of_mut!(state),
    );
    if hres < 0 {
        WARN!("GetScriptState failed: %08x\n", hres);
    } else if state as u32 != SCRIPTSTATE_INITIALIZED as u32 {
        FIXME!("state = %x\n", state as u32);
    }

    hres = IActiveScript_SetScriptState(
        (*script_host).script,
        SCRIPTSTATE_STARTED as SCRIPTSTATE,
    );
    if hres < 0 {
        WARN!("Starting script failed: %08x\n", hres);
        return (FALSE) as BOOL;
    }

    hres = IActiveScript_AddNamedItem(
        (*script_host).script,
        core::ptr::addr_of!(windowW) as LPCOLESTR,
        (SCRIPTITEM_ISVISIBLE | SCRIPTITEM_ISSOURCE | SCRIPTITEM_GLOBALMEMBERS) as DWORD,
    );
    if hres >= 0 {
        var.n1.n2.vt = VT_BOOL as VARTYPE;
        var.n1.n2.n3.boolVal = VARIANT_TRUE as VARIANT_BOOL;
        set_script_prop(
            script_host,
            SCRIPTPROP_ABBREVIATE_GLOBALNAME_RESOLUTION as DWORD,
            core::ptr::addr_of_mut!(var),
        );
    } else {
        WARN!("AddNamedItem failed: %08x\n", hres);
    }

    hres = IActiveScript_QueryInterface(
        (*script_host).script,
        core::ptr::addr_of!(IID_IActiveScriptParseProcedure2),
        core::ptr::addr_of_mut!((*script_host).parse_proc) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        // FIXME: QI for IActiveScriptParseProcedure
        WARN!("Could not get IActiveScriptParseProcedure iface: %08x\n", hres);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn release_script_engine(mut This: *mut ScriptHost) {
    if (*This).script.is_null() {
        return;
    }
    match (*This).script_state as ::core::ffi::c_uint {
        SCRIPTSTATE_CONNECTED => {
            IActiveScript_SetScriptState((*This).script, SCRIPTSTATE_DISCONNECTED);
            IActiveScript_Close((*This).script);
        }
        SCRIPTSTATE_STARTED | SCRIPTSTATE_DISCONNECTED | SCRIPTSTATE_INITIALIZED => {
            IActiveScript_Close((*This).script);
        }
        _ => {}
    }
    if !(*This).parse_proc.is_null() {
        IActiveScriptParseProcedure2_Release((*This).parse_proc);
        (*This).parse_proc = ::core::ptr::null_mut();
    }
    if !(*This).parse.is_null() {
        IActiveScriptParse_Release((*This).parse);
        (*This).parse = ::core::ptr::null_mut();
    }
    IActiveScript_Release((*This).script);
    (*This).script = ::core::ptr::null_mut();
    (*This).script_state = SCRIPTSTATE_UNINITIALIZED;
}
#[no_mangle]
pub unsafe extern "C" fn connect_scripts(window: *mut HTMLInnerWindow) {
    let mut iter: *mut ScriptHost = ((*window).script_hosts.next as *mut u8)
        .sub(core::mem::offset_of!(ScriptHost, entry)) as *mut ScriptHost;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*window).script_hosts) {
        if (*iter).script_state as u32 == SCRIPTSTATE_STARTED as u32 {
            IActiveScript_SetScriptState((*iter).script, SCRIPTSTATE_CONNECTED);
        }
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(ScriptHost, entry)) as *mut ScriptHost;
    }
}

unsafe extern "C" fn impl_from_IActiveScriptSite(
    iface: *mut IActiveScriptSite,
) -> *mut ScriptHost {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptHost, IActiveScriptSite_iface)) as *mut ScriptHost
}
unsafe extern "system" fn ActiveScriptSite_QueryInterface(
    mut iface: *mut IActiveScriptSite,
    riid: *const GUID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = &raw mut (*This).IActiveScriptSite_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IActiveScriptSite, riid) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptSite %p)\n", This, ppv);
        *ppv = &raw mut (*This).IActiveScriptSite_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IActiveScriptSiteInterruptPoll, riid) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptSiteInterruprtPoll %p)\n", This, ppv);
        *ppv = &raw mut (*This).IActiveScriptSiteInterruptPoll_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IActiveScriptSiteWindow, riid) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptSiteWindow %p)\n", This, ppv);
        *ppv = &raw mut (*This).IActiveScriptSiteWindow_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IActiveScriptSiteUIControl, riid) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptSiteUIControl %p)\n", This, ppv);
        *ppv = &raw mut (*This).IActiveScriptSiteUIControl_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IActiveScriptSiteDebug, riid) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptSiteDebug %p)\n", This, ppv);
        *ppv = &raw mut (*This).IActiveScriptSiteDebug_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IServiceProvider, riid) != false {
        WINE_TRACE!("(%p)->(IID_IServiceProvider %p)\n", This, ppv);
        *ppv = &raw mut (*This).IServiceProvider_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_ICanHandleException, riid) != false {
        WINE_TRACE!("(%p)->(IID_ICanHandleException not supported %p)\n", This, ppv);
        return E_NOINTERFACE;
    } else {
        WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ActiveScriptSite_AddRef(iface: *mut IActiveScriptSite) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}
unsafe extern "system" fn ActiveScriptSite_Release(iface: *mut IActiveScriptSite) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    let mut ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%d\n", This, ref_);

    if ref_ == 0 {
        release_script_engine(This);
        if !(*This).window.is_null() {
            list_remove(core::ptr::addr_of_mut!((*This).entry));
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn ActiveScriptSite_GetLCID(
    iface: *mut IActiveScriptSite,
    plcid: *mut LCID,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, plcid);
    *plcid = GetUserDefaultLCID();
    return S_OK;
}

unsafe extern "system" fn ActiveScriptSite_GetItemInfo(iface: *mut IActiveScriptSite, pstrName: LPCOLESTR, dwReturnMask: DWORD, ppiunkItem: *mut *mut IUnknown, ppti: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    if dwReturnMask != SCRIPTINFO_IUNKNOWN {
        return E_NOTIMPL;
    }
    *ppiunkItem = core::ptr::null_mut();
    if strcmpW!(pstrName, core::ptr::addr_of!(windowW) as *const WCHAR) != 0 {
        return DISP_E_MEMBERNOTFOUND;
    }
    if (*This).window.is_null() {
        return E_FAIL;
    }
    *ppiunkItem = core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface) as *mut IUnknown;
    IUnknown_AddRef(*ppiunkItem);
    return S_OK;
}

unsafe extern "system" fn ActiveScriptSite_GetDocVersionString(iface: *mut IActiveScriptSite, pbstrVersion: *mut BSTR) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ActiveScriptSite_OnScriptTerminate(
    mut iface: *mut IActiveScriptSite,
    mut pvarResult: *const VARIANT,
    mut pexcepinfo: *const EXCEPINFO,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, pvarResult, pexcepinfo);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveScriptSite_OnStateChange(iface: *mut IActiveScriptSite, ssScriptState: SCRIPTSTATE) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);

    (*This).script_state = ssScriptState;
    return S_OK;
}

unsafe extern "system" fn ActiveScriptSite_OnScriptError(
    iface: *mut IActiveScriptSite,
    pscripterror: *mut IActiveScriptError,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pscripterror);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveScriptSite_OnEnterScript(iface: *mut IActiveScriptSite) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    WINE_TRACE!("(%p)->()\n", This);
    return S_OK;
}

unsafe extern "system" fn ActiveScriptSite_OnLeaveScript(mut iface: *mut IActiveScriptSite) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSite(iface);
    WINE_TRACE!("(%p)->()\n", This);
    return S_OK;
}

unsafe extern "C" fn impl_from_IActiveScriptSiteInterruptPoll(
    iface: *mut IActiveScriptSiteInterruptPoll,
) -> *mut ScriptHost {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptHost, IActiveScriptSiteInterruptPoll_iface)) as *mut ScriptHost
}
unsafe extern "system" fn ActiveScriptSiteInterruptPoll_QueryInterface(
    iface: *mut IActiveScriptSiteInterruptPoll,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteInterruptPoll(iface);
    return IActiveScriptSite_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface), riid, ppv);
}
unsafe extern "system" fn ActiveScriptSiteInterruptPoll_AddRef(
    iface: *mut IActiveScriptSiteInterruptPoll,
) -> ULONG {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteInterruptPoll(iface);
    return IActiveScriptSite_AddRef(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}
unsafe extern "system" fn ActiveScriptSiteInterruptPoll_Release(
    iface: *mut IActiveScriptSiteInterruptPoll,
) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteInterruptPoll(iface);
    return IActiveScriptSite_Release(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ActiveScriptSiteInterruptPoll_QueryContinue(
    iface: *mut IActiveScriptSiteInterruptPoll,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteInterruptPoll(iface);
    let _ = This;

    return S_OK;
}

unsafe extern "C" fn impl_from_IActiveScriptSiteWindow(
    iface: *mut IActiveScriptSiteWindow,
) -> *mut ScriptHost {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptHost, IActiveScriptSiteWindow_iface)) as *mut ScriptHost
}
unsafe extern "system" fn ActiveScriptSiteWindow_QueryInterface(
    iface: *mut IActiveScriptSiteWindow,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteWindow(iface);
    return IActiveScriptSite_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface), riid, ppv);
}

unsafe extern "system" fn ActiveScriptSiteWindow_AddRef(iface: *mut IActiveScriptSiteWindow) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteWindow(iface);
    return IActiveScriptSite_AddRef(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ActiveScriptSiteWindow_Release(iface: *mut IActiveScriptSiteWindow) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteWindow(iface);
    return IActiveScriptSite_Release(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}
unsafe extern "system" fn ActiveScriptSiteWindow_GetWindow(iface: *mut IActiveScriptSiteWindow, phwnd: *mut HWND) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteWindow(iface);

    if (*This).window.is_null()
        || (*(*This).window).base.outer_window.is_null()
        || (*(*(*This).window).base.outer_window).doc_obj.is_null()
    {
        return E_UNEXPECTED;
    }
    *phwnd = (*(*(*(*This).window).base.outer_window).doc_obj).hwnd;
    return S_OK;
}
unsafe extern "system" fn ActiveScriptSiteWindow_EnableModeless(
    mut iface: *mut IActiveScriptSiteWindow,
    mut fEnable: BOOL,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteWindow(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, fEnable);
    return S_OK;
}

unsafe extern "C" fn impl_from_IActiveScriptSiteUIControl(
    iface: *mut IActiveScriptSiteUIControl,
) -> *mut ScriptHost {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptHost, IActiveScriptSiteUIControl_iface)) as *mut ScriptHost
}
unsafe extern "system" fn ActiveScriptSiteUIControl_QueryInterface(
    iface: *mut IActiveScriptSiteUIControl,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteUIControl(iface);
    return IActiveScriptSite_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface), riid, ppv);
}

unsafe extern "system" fn ActiveScriptSiteUIControl_AddRef(iface: *mut IActiveScriptSiteUIControl) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteUIControl(iface);
    return IActiveScriptSite_AddRef(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ActiveScriptSiteUIControl_Release(iface: *mut IActiveScriptSiteUIControl) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteUIControl(iface);
    return IActiveScriptSite_Release(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ActiveScriptSiteUIControl_GetUIBehavior(iface: *mut IActiveScriptSiteUIControl, UicItem: SCRIPTUICITEM, pUicHandling: *mut SCRIPTUICHANDLING) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteUIControl(iface);

    WARN!("(%p)->(%d %p) semi-stub\n", This, UicItem, pUicHandling);

    *pUicHandling = SCRIPTUICHANDLING_ALLOW;
    return S_OK;
}

unsafe extern "C" fn impl_from_IActiveScriptSiteDebug(
    iface: *mut IActiveScriptSiteDebug,
) -> *mut ScriptHost {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptHost, IActiveScriptSiteDebug_iface)) as *mut ScriptHost
}
unsafe extern "system" fn ActiveScriptSiteDebug_QueryInterface(iface: *mut IActiveScriptSiteDebug, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return IActiveScriptSite_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface), riid, ppv);
}

unsafe extern "system" fn ActiveScriptSiteDebug_AddRef(iface: *mut IActiveScriptSiteDebug) -> ULONG {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return IActiveScriptSite_AddRef(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ActiveScriptSiteDebug_Release(iface: *mut IActiveScriptSiteDebug) -> ULONG {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return IActiveScriptSite_Release(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ActiveScriptSiteDebug_GetDocumentContextFromPosition(
    iface: *mut IActiveScriptSiteDebug,
    dwSourceContext: CTXARG_T,
    uCharacterOffset: ULONG,
    uNumChars: ULONG,
    ppsc: *mut *mut IDebugDocumentContext,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveScriptSiteDebug_GetApplication(iface: *mut IActiveScriptSiteDebug, ppda: *mut *mut IDebugApplication) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ActiveScriptSiteDebug_GetRootApplicationNode(
    iface: *mut IActiveScriptSiteDebug,
    ppdanRoot: *mut *mut IDebugApplicationNode,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveScriptSiteDebug_OnScriptErrorDebug(
    iface: *mut IActiveScriptSiteDebug,
    pErrorDebug: *mut IActiveScriptErrorDebug,
    pfEnterDebugger: *mut BOOL,
    pfCallOnScriptErrorWhenContinuing: *mut BOOL,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IActiveScriptSiteDebug(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IServiceProvider(
    iface: *mut IServiceProvider,
) -> *mut ScriptHost {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptHost, IServiceProvider_iface)) as *mut ScriptHost
}
unsafe extern "system" fn ASServiceProvider_QueryInterface(
    iface: *mut IServiceProvider,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ScriptHost = impl_from_IServiceProvider(iface);
    return IActiveScriptSite_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface), riid, ppv);
}

unsafe extern "system" fn ASServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut ScriptHost = impl_from_IServiceProvider(iface);
    return IActiveScriptSite_AddRef(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ASServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut ScriptHost = impl_from_IServiceProvider(iface);
    return IActiveScriptSite_Release(core::ptr::addr_of_mut!((*This).IActiveScriptSite_iface));
}

unsafe extern "system" fn ASServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut ScriptHost = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(core::ptr::addr_of!(SID_SInternetHostSecurityManager), guidService) != false {
        WINE_TRACE!("(%p)->(SID_SInternetHostSecurityManager)\n", This);

        if (*This).window.is_null() || (*(*This).window).doc.is_null() {
            return E_NOINTERFACE;
        }

        return IInternetHostSecurityManager_QueryInterface(
            core::ptr::addr_of_mut!((*(*(*This).window).doc).IInternetHostSecurityManager_iface),
            riid,
            ppv,
        );
    }

    if IsEqualGUID!(core::ptr::addr_of!(SID_SContainerDispatch), guidService) != false {
        WINE_TRACE!("(%p)->(SID_SContainerDispatch)\n", This);

        if (*This).window.is_null() || (*(*This).window).doc.is_null() {
            return E_NOINTERFACE;
        }

        return IHTMLDocument2_QueryInterface(
            core::ptr::addr_of_mut!((*(*(*This).window).doc).basedoc.IHTMLDocument2_iface),
            riid,
            ppv,
        );
    }

    WINE_FIXME!("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);

    return E_NOINTERFACE;
}

unsafe extern "C" fn create_script_host(window: *mut HTMLInnerWindow, guid: *const GUID) -> *mut ScriptHost {
    let mut ret: *mut ScriptHost;
    let mut hres: HRESULT;

    ret = heap_alloc_zero(core::mem::size_of::<ScriptHost>() as size_t) as *mut ScriptHost;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).IActiveScriptSite_iface.lpVtbl = core::ptr::addr_of!(ActiveScriptSiteVtbl);
    (*ret).IActiveScriptSiteInterruptPoll_iface.lpVtbl = core::ptr::addr_of!(ActiveScriptSiteInterruptPollVtbl);
    (*ret).IActiveScriptSiteWindow_iface.lpVtbl = core::ptr::addr_of!(ActiveScriptSiteWindowVtbl);
    (*ret).IActiveScriptSiteUIControl_iface.lpVtbl = core::ptr::addr_of!(ActiveScriptSiteUIControlVtbl);
    (*ret).IActiveScriptSiteDebug_iface.lpVtbl = core::ptr::addr_of!(ActiveScriptSiteDebugVtbl);
    (*ret).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(ASServiceProviderVtbl);
    (*ret).ref_ = 1;
    (*ret).window = window;
    (*ret).script_state = SCRIPTSTATE_UNINITIALIZED;

    (*ret).guid = *guid;
    list_add_tail(core::ptr::addr_of_mut!((*window).script_hosts), core::ptr::addr_of_mut!((*ret).entry));

    hres = CoCreateInstance(
        core::ptr::addr_of_mut!((*ret).guid),
        core::ptr::null_mut(),
        (CLSCTX_INPROC_SERVER | CLSCTX_INPROC_HANDLER) as DWORD,
        core::ptr::addr_of!(IID_IActiveScript),
        core::ptr::addr_of_mut!((*ret).script) as *mut LPVOID,
    );
    if hres < 0 {
        WARN!("Could not load script engine: %08x\n", hres);
    } else if init_script_engine(ret) == 0 {
        release_script_engine(ret);
    }

    return ret;
}

unsafe extern "C" fn fire_readystatechange_proc(mut _task: *mut task_t) {
    let mut task: *mut fire_readystatechange_task_t = _task as *mut fire_readystatechange_task_t;
    if (*(*task).elem).pending_readystatechange_event == 0 {
        return;
    }
    (*(*task).elem).pending_readystatechange_event = FALSE as BOOL;
    fire_event(
        (*(*task).elem).element.node.doc,
        EVENTID_READYSTATECHANGE,
        FALSE as BOOL,
        (*(*task).elem).element.node.nsnode,
        ::core::ptr::null_mut::<nsIDOMEvent>(),
        ::core::ptr::null_mut::<IDispatch>(),
    );
}

unsafe extern "C" fn fire_readystatechange_task_destr(_task: *mut task_t) {
    let task: *mut fire_readystatechange_task_t = _task as *mut fire_readystatechange_task_t;
    IHTMLScriptElement_Release(core::ptr::addr_of_mut!((*(*task).elem).IHTMLScriptElement_iface));
}

unsafe extern "C" fn set_script_elem_readystate(mut script_elem: *mut HTMLScriptElement, mut readystate: READYSTATE) {
    (*script_elem).readystate = readystate;

    if readystate != READYSTATE_INTERACTIVE {
        if (*(*(*script_elem).element.node.doc).window).parser_callback_cnt == 0 {
            let mut task: *mut fire_readystatechange_task_t = core::ptr::null_mut::<fire_readystatechange_task_t>();
            let mut hres: HRESULT = 0;

            if (*script_elem).pending_readystatechange_event != 0 {
                return;
            }

            task = heap_alloc(core::mem::size_of::<fire_readystatechange_task_t>()) as *mut fire_readystatechange_task_t;
            if task.is_null() {
                return;
            }

            IHTMLScriptElement_AddRef(core::ptr::addr_of_mut!((*script_elem).IHTMLScriptElement_iface));
            (*task).elem = script_elem;

            hres = push_task(
                core::ptr::addr_of_mut!((*task).header),
                Some(fire_readystatechange_proc as unsafe extern "C" fn(*mut task_t) -> ()),
                Some(fire_readystatechange_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
                (*(*(*script_elem).element.node.doc).window).task_magic,
            );
            if hres >= 0 {
                (*script_elem).pending_readystatechange_event = (TRUE as i32);
            }
        } else {
            (*script_elem).pending_readystatechange_event = (FALSE as i32);
            fire_event(
                (*script_elem).element.node.doc,
                EVENTID_READYSTATECHANGE,
                (FALSE) as BOOL,
                (*script_elem).element.node.nsnode,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
        }
    }
}

unsafe extern "C" fn parse_elem_text(script_host: *mut ScriptHost, script_elem: *mut HTMLScriptElement, text: LPCWSTR) {
    let mut excepinfo: EXCEPINFO = core::mem::zeroed();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    TRACE!("%s\n", debugstr_w(text));
    set_script_elem_readystate(script_elem, READYSTATE_INTERACTIVE);

    VariantInit(core::ptr::addr_of_mut!(var));
    memset(core::ptr::addr_of_mut!(excepinfo) as *mut core::ffi::c_void, 0, core::mem::size_of::<EXCEPINFO>());
    TRACE!(">>>\n");
    hres = IActiveScriptParse_ParseScriptText(
        (*script_host).parse,
        text as LPCOLESTR,
        core::ptr::addr_of!(windowW) as LPCOLESTR,
        core::ptr::null_mut::<IUnknown>(),
        core::ptr::addr_of!(script_endW) as LPCOLESTR,
        0 as CTXARG_T,
        0 as ULONG,
        (SCRIPTTEXT_ISVISIBLE | SCRIPTTEXT_HOSTMANAGESSOURCE) as DWORD,
        core::ptr::addr_of_mut!(var),
        core::ptr::addr_of_mut!(excepinfo),
    );
    if hres >= 0 {
        TRACE!("<<<\n");
    } else {
        WARN!("<<< %08x\n", hres);
    }
}

unsafe extern "C" fn impl_from_BSCallback(iface: *mut BSCallback) -> *mut ScriptBSC {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptBSC, bsc)) as *mut ScriptBSC
}

unsafe extern "C" fn ScriptBSC_destroy(bsc: *mut BSCallback) {
    let mut This: *mut ScriptBSC = impl_from_BSCallback(bsc);

    if !(*This).script_elem.is_null() {
        IHTMLScriptElement_Release(core::ptr::addr_of_mut!((*(*This).script_elem).IHTMLScriptElement_iface));
        (*This).script_elem = core::ptr::null_mut();
    }

    heap_free((*This).buf as *mut core::ffi::c_void);
    heap_free(This as *mut core::ffi::c_void);
}

unsafe extern "C" fn ScriptBSC_init_bindinfo(bsc: *mut BSCallback) -> HRESULT {
    S_OK
}

unsafe extern "C" fn ScriptBSC_start_binding(bsc: *mut BSCallback) -> HRESULT {
    let This: *mut ScriptBSC = impl_from_BSCallback(bsc);

    /* FIXME: We should find a better to decide if 'loading' state is supposed to be used by the protocol. */
    if (*This).scheme == (URL_SCHEME_HTTPS) as u32 || (*This).scheme == (URL_SCHEME_HTTP) as u32 {
        set_script_elem_readystate((*This).script_elem, READYSTATE_LOADING);
    }

    return S_OK;
}

unsafe extern "C" fn ScriptBSC_stop_binding(bsc: *mut BSCallback, result: HRESULT) -> HRESULT {
    let This: *mut ScriptBSC = impl_from_BSCallback(bsc);

    (*This).hres = result;

    if result >= 0 {
        if (*(*This).script_elem).readystate == READYSTATE_LOADING {
            set_script_elem_readystate((*This).script_elem, READYSTATE_LOADED);
        }
    } else {
        WINE_FIXME!("binding failed %08x\n", result);
        heap_free((*This).buf as *mut ::core::ffi::c_void);
        (*This).buf = ::core::ptr::null_mut();
        (*This).size = 0;
    }

    IHTMLScriptElement_Release(::core::ptr::addr_of_mut!(
        (*(*This).script_elem).IHTMLScriptElement_iface
    ));
    (*This).script_elem = ::core::ptr::null_mut();
    return S_OK;
}

unsafe extern "C" fn ScriptBSC_read_data(bsc: *mut BSCallback, stream: *mut IStream) -> HRESULT {
    let mut This: *mut ScriptBSC = impl_from_BSCallback(bsc);
    let mut readed: DWORD = 0;
    let mut hres: HRESULT = 0;

    if (*This).buf.is_null() {
        (*This).buf = heap_alloc(128 as size_t) as *mut core::ffi::c_char;
        if (*This).buf.is_null() {
            return E_OUTOFMEMORY;
        }
        (*This).size = 128 as DWORD;
    }

    loop {
        if (*This).bsc.readed >= (*This).size {
            let mut new_buf: *mut core::ffi::c_void = core::ptr::null_mut();
            new_buf = heap_realloc(
                (*This).buf as *mut core::ffi::c_void,
                ((*This).size << 1) as size_t,
            );
            if new_buf.is_null() {
                return E_OUTOFMEMORY;
            }
            (*This).size <<= 1;
            (*This).buf = new_buf as *mut core::ffi::c_char;
        }

        hres = read_stream(
            core::ptr::addr_of_mut!((*This).bsc),
            stream,
            (*This).buf.add((*This).bsc.readed as usize) as *mut core::ffi::c_void,
            (*This).size.wrapping_sub((*This).bsc.readed as DWORD),
            core::ptr::addr_of_mut!(readed),
        );
        if !(hres == S_OK) {
            break;
        }
    }

    return S_OK;
}

unsafe extern "C" fn ScriptBSC_on_progress(
    bsc: *mut BSCallback,
    status_code: ULONG,
    status_text: LPCWSTR,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn ScriptBSC_on_response(
    bsc: *mut BSCallback,
    response_code: DWORD,
    response_headers: LPCWSTR,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn ScriptBSC_beginning_transaction(
    bsc: *mut BSCallback,
    additional_headers: *mut *mut WCHAR,
) -> HRESULT {
    S_FALSE
}

unsafe extern "C" fn bind_script_to_text(
    window: *mut HTMLInnerWindow,
    uri: *mut IUri,
    script_elem: *mut HTMLScriptElement,
    ret: *mut *mut WCHAR,
) -> HRESULT {
    let mut cp: UINT = CP_UTF8 as UINT;
    let mut bsc: *mut ScriptBSC = core::ptr::null_mut::<ScriptBSC>();
    let mut mon: *mut IMoniker = core::ptr::null_mut::<IMoniker>();
    let mut text: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;

    hres = CreateURLMonikerEx2(
        core::ptr::null_mut::<IMoniker>(),
        uri,
        &raw mut mon,
        URL_MK_UNIFORM as DWORD,
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    bsc = heap_alloc_zero(core::mem::size_of::<ScriptBSC>() as size_t) as *mut ScriptBSC;
    if bsc.is_null() {
        IMoniker_Release(mon);
        return E_OUTOFMEMORY as HRESULT;
    }

    init_bscallback(
        &raw mut (*bsc).bsc,
        &raw const ScriptBSCVtbl,
        mon,
        0 as DWORD,
    );
    IMoniker_Release(mon);
    (*bsc).hres = E_FAIL as HRESULT;

    hres = IUri_GetScheme(uri, &raw mut (*bsc).scheme);
    if hres < 0 as HRESULT {
        (*bsc).scheme = URL_SCHEME_UNKNOWN as DWORD;
    }

    IHTMLScriptElement_AddRef(&raw mut (*script_elem).IHTMLScriptElement_iface);
    (*bsc).script_elem = script_elem;

    hres = start_binding(
        window,
        &raw mut (*bsc).bsc,
        core::ptr::null_mut::<IBindCtx>(),
    );
    if hres >= 0 as HRESULT {
        hres = (*bsc).hres;
    }
    if hres < 0 as HRESULT {
        IBindStatusCallback_Release(&raw mut (*bsc).bsc.IBindStatusCallback_iface);
        return hres;
    }

    if (*bsc).bsc.readed == 0 {
        *ret = core::ptr::null_mut::<WCHAR>();
        return S_OK as HRESULT;
    }

    let mut current_block_42: u64;
    match (*bsc).bsc.bom as core::ffi::c_uint {
        BOM_UTF16 => {
            if ((*bsc).bsc.readed as usize).wrapping_rem(core::mem::size_of::<WCHAR>() as usize) != 0
            {
                WINE_FIXME!("The buffer is not a valid utf16 string\n");
                hres = E_FAIL as HRESULT;
            } else {
                text = heap_alloc(
                    ((*bsc).bsc.readed as size_t)
                        .wrapping_add(core::mem::size_of::<WCHAR>() as size_t),
                ) as *mut WCHAR;
                if text.is_null() {
                    hres = E_OUTOFMEMORY as HRESULT;
                } else {
                    memcpy(
                        text as *mut core::ffi::c_void,
                        (*bsc).buf as *const core::ffi::c_void,
                        (*bsc).bsc.readed as size_t,
                    );
                    *text.offset(
                        ((*bsc).bsc.readed as usize)
                            .wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                            as isize,
                    ) = 0 as WCHAR;
                }
            }
            current_block_42 = 980989089337379490;
        }
        BOM_UTF8 => {
            current_block_42 = 17500079516916021833;
        }
        _ => {
            /* FIXME: Try to use charset from HTTP headers first */
            cp = get_document_charset((*window).doc);
            current_block_42 = 17500079516916021833;
        }
    }
    match current_block_42 {
        17500079516916021833 => {
            let mut len: DWORD = 0;
            len = MultiByteToWideChar(
                cp,
                0 as DWORD,
                (*bsc).buf as LPCSTR,
                (*bsc).bsc.readed as core::ffi::c_int,
                core::ptr::null_mut::<WCHAR>(),
                0 as core::ffi::c_int,
            ) as DWORD;
            text = heap_alloc(
                (len.wrapping_add(1 as DWORD) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;
            if text.is_null() {
                hres = E_OUTOFMEMORY as HRESULT;
            } else {
                MultiByteToWideChar(
                    cp,
                    0 as DWORD,
                    (*bsc).buf as LPCSTR,
                    (*bsc).bsc.readed as core::ffi::c_int,
                    text as LPWSTR,
                    len as core::ffi::c_int,
                );
                *text.offset(len as isize) = 0 as WCHAR;
            }
        }
        _ => {}
    }

    IBindStatusCallback_Release(&raw mut (*bsc).bsc.IBindStatusCallback_iface);
    if hres < 0 as HRESULT {
        return hres;
    }

    *ret = text;
    return S_OK as HRESULT;
}

unsafe extern "C" fn parse_extern_script(
    script_host: *mut ScriptHost,
    script_elem: *mut HTMLScriptElement,
    mut src: LPCWSTR,
) {
    let mut text: *mut WCHAR = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT;

    static WINE_SCHEMAW: [WCHAR; 5] = [0x0077u16, 0x0069, 0x006E, 0x0065, 0x003A];

    if strlenW(src) as usize > core::mem::size_of::<[WCHAR; 5]>() / core::mem::size_of::<WCHAR>()
        && memcmp(
            src as *const core::ffi::c_void,
            core::ptr::addr_of!(WINE_SCHEMAW) as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 5]>() as usize,
        ) == 0
    {
        src = src.add(core::mem::size_of::<[WCHAR; 5]>() / core::mem::size_of::<WCHAR>());
    }

    hres = create_uri(
        src as *const WCHAR,
        0 as DWORD,
        core::ptr::addr_of_mut!(uri),
    );
    if hres < 0 {
        return;
    }

    hres = bind_script_to_text(
        (*script_host).window,
        uri,
        script_elem,
        core::ptr::addr_of_mut!(text),
    );
    IUri_Release(uri);
    if hres < 0 || text.is_null() {
        return;
    }

    parse_elem_text(script_host, script_elem, text as LPCWSTR);

    heap_free(text as *mut core::ffi::c_void);
}

unsafe extern "C" fn parse_inline_script(script_host: *mut ScriptHost, script_elem: *mut HTMLScriptElement) {
    let mut text: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_Init(core::ptr::addr_of_mut!(text_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLScriptElement_GetText((*script_elem).nsscript, core::ptr::addr_of_mut!(text_str));
    nsAString_GetData(core::ptr::addr_of_mut!(text_str), core::ptr::addr_of_mut!(text));

    if NS_FAILED!(nsres) {
        ERR!("GetText failed: %08x\n", nsres);
    } else if *text != 0 {
        parse_elem_text(script_host, script_elem, text as LPCWSTR);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(text_str));
}

unsafe extern "C" fn parse_script_elem(script_host: *mut ScriptHost, script_elem: *mut HTMLScriptElement) {
    let mut src_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut event_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut src: *const PRUnichar = core::ptr::null();
    let mut nsres: nsresult = 0;

    nsAString_Init(core::ptr::addr_of_mut!(event_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLScriptElement_GetEvent((*script_elem).nsscript, core::ptr::addr_of_mut!(event_str));
    if NS_SUCCEEDED!(nsres) != false {
        let mut event: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(event_str), core::ptr::addr_of_mut!(event));
        if *event != 0 {
            nsAString_Finish(core::ptr::addr_of_mut!(event_str));
            return;
        }
    } else {
        ERR!("GetEvent failed: %08x\n", nsres);
    }
    nsAString_Finish(core::ptr::addr_of_mut!(event_str));

    nsAString_Init(core::ptr::addr_of_mut!(src_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLScriptElement_GetSrc((*script_elem).nsscript, core::ptr::addr_of_mut!(src_str));
    nsAString_GetData(core::ptr::addr_of_mut!(src_str), core::ptr::addr_of_mut!(src));

    if NS_FAILED!(nsres) != 0 {
        ERR!("GetSrc failed: %08x\n", nsres);
    } else if *src != 0 {
        (*script_elem).parsed = (TRUE as i32);
        parse_extern_script(script_host, script_elem, src);
    } else {
        parse_inline_script(script_host, script_elem);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(src_str));

    set_script_elem_readystate(script_elem, READYSTATE_COMPLETE);
}

unsafe extern "C" fn get_default_script_guid(mut window: *mut HTMLInnerWindow) -> GUID {
    return if list_empty(&raw mut (*window).script_hosts) != 0 {
        GUID {
            Data1: 0xf414c262,
            Data2: 0x6ac0,
            Data3: 0x11cf,
            Data4: [0xb6, 0xd1, 0x00, 0xaa, 0x00, 0xbb, 0xbb, 0x58],
        }
    } else {
        (*((list_head(&raw mut (*window).script_hosts) as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(ScriptHost, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut ScriptHost))
            .guid
    };
}

unsafe extern "C" fn get_guid_from_type(type_: LPCWSTR, guid: *mut GUID) -> BOOL {
    const text_javascriptW: [WCHAR; 16] = [
    0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x006A, 0x0061, 0x0076, 0x0061, 0x0073,
    0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0000,
];
    const text_jscriptW: [WCHAR; 13] = [
    0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x006A, 0x0073, 0x0063, 0x0072, 0x0069,
    0x0070, 0x0074, 0x0000,
];
    const text_vbscriptW: [WCHAR; 14] = [
    0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0076, 0x0062, 0x0073, 0x0063, 0x0072,
    0x0069, 0x0070, 0x0074, 0x0000,
];

    /* FIXME: Handle more types */
    if strcmpiW!(type_, text_javascriptW.as_ptr()) == 0 || strcmpiW!(type_, text_jscriptW.as_ptr()) == 0 {
        *guid = CLSID_JScript;
    } else if strcmpiW!(type_, text_vbscriptW.as_ptr()) == 0 {
        *guid = CLSID_VBScript;
    } else {
        WINE_FIXME!("Unknown type %s\n", debugstr_w(type_ as *const WCHAR));
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_guid_from_language(type_0: LPCWSTR, guid: *mut GUID) -> BOOL {
    let mut hres: HRESULT;

    hres = CLSIDFromProgID(type_0, guid);
    if (hres < 0) {
        return (FALSE) as BOOL;
    }

    /* FIXME: Check CATID_ActiveScriptParse */

    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_script_guid(window: *mut HTMLInnerWindow, nsscript: *mut nsIDOMHTMLScriptElement, guid: *mut GUID) -> BOOL {
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut language: *const PRUnichar = core::ptr::null();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut nsres: nsresult;

    static languageW: [PRUnichar; 9] = [
        'l' as u16,
        'a' as u16,
        'n' as u16,
        'g' as u16,
        'u' as u16,
        'a' as u16,
        'g' as u16,
        'e' as u16,
        0 as PRUnichar,
    ];

    nsAString_Init(core::ptr::addr_of_mut!(val_str), core::ptr::null());

    nsres = nsIDOMHTMLScriptElement_GetType(nsscript, core::ptr::addr_of_mut!(val_str));
    if NS_SUCCEEDED!(nsres) != false {
        let mut type_0: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(val_str), core::ptr::addr_of_mut!(type_0));
        if *type_0 != 0 {
            ret = get_guid_from_type(type_0 as LPCWSTR, guid);
            nsAString_Finish(core::ptr::addr_of_mut!(val_str));
            return ret;
        }
    } else {
        ERR!("GetType failed: %08x\n", nsres);
    }

    nsres = nsIDOMHTMLScriptElement_QueryInterface(
        nsscript,
        core::ptr::addr_of!(IID_nsIDOMHTMLElement),
        core::ptr::addr_of_mut!(nselem) as *mut *mut core::ffi::c_void,
    );
    assert!(nsres == NS_OK);

    nsres = get_elem_attr_value(
        nselem,
        core::ptr::addr_of!(languageW) as *const WCHAR,
        core::ptr::addr_of_mut!(val_str),
        core::ptr::addr_of_mut!(language),
    );
    nsIDOMHTMLElement_Release(nselem);
    if NS_SUCCEEDED!(nsres) != false {
        if *language != 0 {
            ret = get_guid_from_language(language as LPCWSTR, guid);
        } else {
            *guid = get_default_script_guid(window);
            ret = (TRUE) as BOOL;
        }
        nsAString_Finish(core::ptr::addr_of_mut!(val_str));
    }

    return ret;
}

unsafe extern "C" fn get_script_host(window: *mut HTMLInnerWindow, guid: *const GUID) -> *mut ScriptHost {
    let mut iter: *mut ScriptHost = core::ptr::null_mut();
    iter = ((*window).script_hosts.next as *mut u8).sub(core::mem::offset_of!(ScriptHost, entry)) as *mut ScriptHost;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*window).script_hosts) {
        if IsEqualGUID!(guid, core::ptr::addr_of!((*iter).guid)) != false {
            return iter;
        }
        iter = ((*iter).entry.next as *mut u8).sub(core::mem::offset_of!(ScriptHost, entry)) as *mut ScriptHost;
    }
    return create_script_host(window, guid);
}

unsafe extern "C" fn get_elem_script_host(window: *mut HTMLInnerWindow, script_elem: *mut HTMLScriptElement) -> *mut ScriptHost {
    let mut guid: GUID = core::mem::zeroed();

    if get_script_guid(window, (*script_elem).nsscript, &raw mut guid) == 0 {
        WARN!("Could not find script GUID\n");
        return core::ptr::null_mut();
    }

    if IsEqualGUID!(core::ptr::addr_of!(CLSID_JScript), &raw const guid) != false
        && ((*window).base.outer_window.is_null()
            || (*(*window).base.outer_window).scriptmode as ::core::ffi::c_uint != SCRIPTMODE_ACTIVESCRIPT)
    {
        return core::ptr::null_mut();
    }

    return get_script_host(window, &raw const guid);
}
#[no_mangle]
pub unsafe extern "C" fn doc_insert_script(
    window: *mut HTMLInnerWindow,
    script_elem: *mut HTMLScriptElement,
) {
    let mut script_host: *mut ScriptHost = core::ptr::null_mut();
    script_host = get_elem_script_host(window, script_elem);
    if script_host.is_null() {
        return;
    }
    if !(*script_host).parse.is_null() {
        parse_script_elem(script_host, script_elem);
    }
}
#[no_mangle]
pub unsafe extern "C" fn script_parse_event(window: *mut HTMLInnerWindow, text: LPCWSTR) -> *mut IDispatch {
    let mut script_host: *mut ScriptHost = core::ptr::null_mut();
    let mut guid: GUID = core::mem::zeroed();
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    static delimiterW: [u16; 2] = [0x0022u16, 0x0000];

    ptr = text;
    while isalnumW!(*ptr) != 0 {
        ptr = ptr.add(1);
    }
    if *ptr == ':' as WCHAR {
        let mut language: LPWSTR = core::ptr::null_mut();
        let mut b: BOOL = 0;

        language = heap_alloc(
            (ptr.offset_from(text) as usize + 1 as usize)
                * core::mem::size_of::<WCHAR>(),
        ) as LPWSTR;
        if language.is_null() {
            return core::ptr::null_mut();
        }

        memcpy(
            language as *mut core::ffi::c_void,
            text as *const core::ffi::c_void,
            (ptr.offset_from(text) as usize) * core::mem::size_of::<WCHAR>(),
        );
        *language.offset(ptr.offset_from(text)) = 0 as WCHAR;

        b = get_guid_from_language(language as LPCWSTR, core::ptr::addr_of_mut!(guid));

        heap_free(language as *mut core::ffi::c_void);

        if b == 0 {
            WARN!("Could not find language\n");
            return core::ptr::null_mut();
        }

        ptr = ptr.add(1);
    } else {
        ptr = text;
        guid = get_default_script_guid(window);
    }

    if IsEqualGUID!(core::ptr::addr_of!(CLSID_JScript), core::ptr::addr_of!(guid)) != false
        && ((*window).base.outer_window.is_null()
            || (*(*window).base.outer_window).scriptmode as u32 != SCRIPTMODE_ACTIVESCRIPT as u32)
    {
        TRACE!("Ignoring JScript\n");
        return core::ptr::null_mut();
    }

    script_host = get_script_host(window, core::ptr::addr_of_mut!(guid));
    if script_host.is_null() || (*script_host).parse_proc.is_null() {
        return core::ptr::null_mut();
    }

    hres = IActiveScriptParseProcedure2_ParseProcedureText(
        (*script_host).parse_proc,
        ptr,
        core::ptr::null(),
        core::ptr::addr_of!(emptyW) as LPCWSTR,
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(delimiterW) as LPCWSTR,
        0 as CTXARG_T,
        0 as ULONG,
        (SCRIPTPROC_HOSTMANAGESSOURCE | SCRIPTPROC_IMPLICIT_THIS | SCRIPTPROC_IMPLICIT_PARENTS) as DWORD,
        core::ptr::addr_of_mut!(disp),
    );
    if hres < 0 as HRESULT {
        WARN!("ParseProcedureText failed: %08x\n", hres);
        return core::ptr::null_mut();
    }

    TRACE!("ret %p\n", disp);
    disp
}
#[no_mangle]
pub unsafe extern "C" fn exec_script(
    window: *mut HTMLInnerWindow,
    code: *const WCHAR,
    lang: *const WCHAR,
    ret: *mut VARIANT,
) -> HRESULT {
    let mut script_host: *mut ScriptHost;
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut guid: GUID = core::mem::zeroed();
    let mut hres: HRESULT;

    static delimW: [u16; 2] = [0x0022u16, 0x0000];

    if get_guid_from_language(lang as LPCWSTR, &raw mut guid) == 0 {
        WARN!("Could not find script GUID\n");
        return CO_E_CLASSSTRING;
    }

    script_host = get_script_host(window, &raw const guid);
    if script_host.is_null() {
        return E_FAIL;
    }

    if (*script_host).parse.is_null() {
        return E_FAIL;
    }

    memset(
        &raw mut ei as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<EXCEPINFO>() as size_t,
    );

    hres = IActiveScriptParse_ParseScriptText(
        (*script_host).parse,
        code as LPCOLESTR,
        core::ptr::null::<OLECHAR>(),
        core::ptr::null_mut::<IUnknown>(),
        &raw const delimW as LPCOLESTR,
        0 as CTXARG_T,
        0 as ULONG,
        SCRIPTTEXT_ISVISIBLE as DWORD,
        ret,
        &raw mut ei,
    );
    if hres >= 0 {
        TRACE!("<<<\n");
    } else {
        WARN!("<<< %08x\n", hres);
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_script_disp(script_host: *mut ScriptHost) -> *mut IDispatch {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*script_host).script.is_null() {
        return core::ptr::null_mut();
    }

    hres = IActiveScript_GetScriptDispatch(
        (*script_host).script,
        core::ptr::addr_of!(windowW) as LPCWSTR,
        core::ptr::addr_of_mut!(disp) as _,
    );
    if hres < 0 {
        return core::ptr::null_mut();
    }

    return disp;
}

unsafe extern "C" fn find_event_target(doc: *mut HTMLDocumentNode, script_elem: *mut HTMLScriptElement) -> *mut EventTarget {
    let mut event_target: *mut EventTarget = core::ptr::null_mut();
    let mut target_id: *const PRUnichar = core::ptr::null();
    let mut target_id_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsAString_Init(&raw mut target_id_str, core::ptr::null::<u16>());
    nsres = nsIDOMHTMLScriptElement_GetHtmlFor((*script_elem).nsscript, &raw mut target_id_str);
    if NS_FAILED!(nsres) {
        ERR!("GetScriptFor failed: %08x\n", nsres);
        nsAString_Finish(&raw mut target_id_str);
        return core::ptr::null_mut();
    }

    nsAString_GetData(&raw mut target_id_str, &raw mut target_id);
    if *target_id == 0 {
        FIXME!("Empty for attribute\n");
    } else if strcmpW!(target_id, &raw const documentW as *const u16) == 0 {
        event_target = &raw mut (*doc).node.event_target;
        htmldoc_addref(&raw mut (*doc).basedoc);
    } else if strcmpW!(target_id, &raw const windowW as *const u16) == 0 {
        if !(*doc).window.is_null() {
            event_target = &raw mut (*(*doc).window).event_target;
            IDispatchEx_AddRef(&raw mut (*event_target).dispex.IDispatchEx_iface);
        }
    } else {
        let mut target_elem: *mut HTMLElement = core::ptr::null_mut();

        hres = get_doc_elem_by_id(doc, target_id, &raw mut target_elem);
        if (hres >= 0) && !target_elem.is_null() {
            event_target = &raw mut (*target_elem).node.event_target;
        }
    }

    nsAString_Finish(&raw mut target_id_str);
    return event_target;
}

unsafe extern "C" fn parse_event_str(mut event: *mut WCHAR, mut args: *mut *const WCHAR) -> BOOL {
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    TRACE!("%s\n", debugstr_w(event));

    ptr = event;
    while isalnumW!(*ptr) != 0 {
        ptr = ptr.add(1);
    }
    if *ptr == 0 {
        *args = core::ptr::null::<WCHAR>();
        return (TRUE) as BOOL;
    }

    if *ptr != '(' as WCHAR {
        return (FALSE) as BOOL;
    }

    let fresh15 = ptr;
    ptr = ptr.add(1);
    *fresh15 = 0;
    *args = ptr as *const WCHAR;
    while isalnumW!(*ptr) != 0 || isspaceW!(*ptr) != 0 || *ptr == ',' as WCHAR {
        ptr = ptr.add(1);
    }

    if *ptr != ')' as WCHAR {
        return (FALSE) as BOOL;
    }

    let fresh16 = ptr;
    ptr = ptr.add(1);
    *fresh16 = 0;
    return (*ptr == 0) as BOOL;
}

unsafe extern "C" fn parse_event_elem(doc: *mut HTMLDocumentNode, script_elem: *mut HTMLScriptElement, ret_event: *mut *mut WCHAR) -> *mut IDispatch {
    let mut script_host: *mut ScriptHost = core::ptr::null_mut();
    let mut event: *mut WCHAR = core::ptr::null_mut();
    let mut args: *const WCHAR = core::ptr::null();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*script_elem).parsed != 0 {
        return core::ptr::null_mut();
    }

    script_host = get_elem_script_host((*doc).window, script_elem);
    if script_host.is_null() || (*script_host).parse_proc.is_null() {
        return core::ptr::null_mut();
    }

    nsAString_Init(&raw mut nsstr, core::ptr::null());
    nsres = nsIDOMHTMLScriptElement_GetEvent((*script_elem).nsscript, &raw mut nsstr);
    if NS_SUCCEEDED!(nsres) {
        let mut event_val: *const PRUnichar = core::ptr::null();

        nsAString_GetData(&raw mut nsstr, &raw mut event_val);
        event = heap_strdupW(event_val as LPCWSTR) as *mut WCHAR;
    }
    nsAString_Finish(&raw mut nsstr);
    if event.is_null() {
        return core::ptr::null_mut();
    }

    if parse_event_str(event, &raw mut args) == 0 {
        WARN!("parsing %s failed\n", debugstr_w(event));
        heap_free(event as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    nsAString_Init(&raw mut nsstr, core::ptr::null());
    nsres = nsIDOMHTMLScriptElement_GetText((*script_elem).nsscript, &raw mut nsstr);
    if NS_SUCCEEDED!(nsres) {
        let mut text: *const PRUnichar = core::ptr::null();

        nsAString_GetData(&raw mut nsstr, &raw mut text);
        hres = IActiveScriptParseProcedure2_ParseProcedureText(
            (*script_host).parse_proc,
            text as LPCOLESTR,
            args as LPCOLESTR,
            &raw const emptyW as LPCOLESTR,
            core::ptr::null(),
            core::ptr::null_mut(),
            &raw const script_endW as LPCOLESTR,
            0,
            0,
            SCRIPTPROC_HOSTMANAGESSOURCE|SCRIPTPROC_IMPLICIT_THIS|SCRIPTPROC_IMPLICIT_PARENTS,
            &raw mut disp,
        );
        if hres < 0 {
            disp = core::ptr::null_mut();
        }
    } else {
        ERR!("GetText failed: %08x\n", nsres);
        disp = core::ptr::null_mut();
    }
    nsAString_Finish(&raw mut nsstr);
    if disp.is_null() {
        heap_free(event as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    *ret_event = event;
    return disp;
}
#[no_mangle]
pub unsafe extern "C" fn bind_event_scripts(doc: *mut HTMLDocumentNode) {
    let mut plugin_container: *mut HTMLPluginContainer = core::ptr::null_mut();
    let mut nsscript: *mut nsIDOMHTMLScriptElement = core::ptr::null_mut();
    let mut script_elem: *mut HTMLScriptElement = core::ptr::null_mut();
    let mut event_target: *mut EventTarget = core::ptr::null_mut();
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut script_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut selector_str: nsAString = core::mem::zeroed();
    let mut event_disp: *mut IDispatch = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut event: *mut WCHAR = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    static selectorW: [PRUnichar; 14] = [
        's' as u16,
        'c' as u16,
        'r' as u16,
        'i' as u16,
        'p' as u16,
        't' as u16,
        '[' as u16,
        'e' as u16,
        'v' as u16,
        'e' as u16,
        'n' as u16,
        't' as u16,
        ']' as u16,
        0,
    ];

    if (*doc).nsdoc.is_null() {
        return;
    }

    nsAString_InitDepend(
        core::ptr::addr_of_mut!(selector_str),
        core::ptr::addr_of!(selectorW) as *const PRUnichar,
    );
    nsres = nsIDOMHTMLDocument_QuerySelectorAll(
        (*doc).nsdoc,
        core::ptr::addr_of_mut!(selector_str),
        core::ptr::addr_of_mut!(node_list),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(selector_str));
    if NS_FAILED!(nsres) {
        ERR!("QuerySelectorAll failed: %08x\n", nsres);
        return;
    }

    if node_list.is_null() {
        return;
    }

    nsres = nsIDOMNodeList_GetLength(node_list, core::ptr::addr_of_mut!(length));
    assert!(nsres == NS_OK);

    i = 0;
    while i < length {
        'body: {
            nsres = nsIDOMNodeList_Item(node_list, i, core::ptr::addr_of_mut!(script_node));
            if NS_FAILED!(nsres) || script_node.is_null() {
                ERR!("Item(%d) failed: %08x\n", i, nsres);
                break 'body;
            }

            nsres = nsIDOMNode_QueryInterface(
                script_node,
                core::ptr::addr_of!(IID_nsIDOMHTMLScriptElement),
                core::ptr::addr_of_mut!(nsscript) as *mut *mut core::ffi::c_void,
            );
            assert!(nsres == NS_OK);
            nsIDOMNode_Release(script_node);

            hres = script_elem_from_nsscript(doc, nsscript, core::ptr::addr_of_mut!(script_elem));
            if (hres) < 0 {
                break 'body;
            }

            event_disp = parse_event_elem(doc, script_elem, core::ptr::addr_of_mut!(event));
            if !event_disp.is_null() {
                event_target = find_event_target(doc, script_elem);
                if !event_target.is_null() {
                    hres = IDispatchEx_QueryInterface(
                        core::ptr::addr_of_mut!((*event_target).dispex.IDispatchEx_iface),
                        core::ptr::addr_of!(IID_HTMLPluginContainer),
                        core::ptr::addr_of_mut!(plugin_container) as *mut *mut core::ffi::c_void,
                    );
                    if hres >= 0 {
                        bind_activex_event(doc, plugin_container, event, event_disp);
                    } else {
                        bind_target_event(doc, event_target, event, event_disp);
                    }

                    IDispatchEx_Release(core::ptr::addr_of_mut!(
                        (*event_target).dispex.IDispatchEx_iface
                    ));
                    if !plugin_container.is_null() {
                        node_release(core::ptr::addr_of_mut!(
                            (*plugin_container).element.node
                        ));
                    }
                }

                heap_free(event as *mut core::ffi::c_void);
                IDispatch_Release(event_disp);
            }

            IHTMLScriptElement_Release(core::ptr::addr_of_mut!((*script_elem).IHTMLScriptElement_iface));
        }
        i = i.wrapping_add(1);
    }

    nsIDOMNodeList_Release(node_list);
}
#[no_mangle]
pub unsafe extern "C" fn find_global_prop(
    mut window: *mut HTMLInnerWindow,
    mut name: BSTR,
    mut flags: DWORD,
    mut ret_host: *mut *mut ScriptHost,
    mut ret_id: *mut DISPID,
) -> BOOL {
    let mut dispex: *mut IDispatchEx = ::core::ptr::null_mut::<IDispatchEx>();
    let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut iter: *mut ScriptHost = ::core::ptr::null_mut::<ScriptHost>();
    let mut hres: HRESULT = 0;
    iter = ((*window).script_hosts.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(ScriptHost, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut ScriptHost;
    while &raw mut (*iter).entry != &raw mut (*window).script_hosts {
        disp = get_script_disp(iter);
        if !disp.is_null() {
            hres = IDispatch_QueryInterface(
                disp,
                &raw const IID_IDispatchEx,
                &raw mut dispex as *mut *mut ::core::ffi::c_void,
            );
            if hres >= 0 {
                hres = IDispatchEx_GetDispID(
                    dispex,
                    name,
                    (flags as ::core::ffi::c_ulong & !fdexNameEnsure as ::core::ffi::c_ulong)
                        as DWORD,
                    ret_id,
                );
                IDispatchEx_Release(dispex);
            } else {
                WINE_FIXME!("No IDispatchEx\n");
                hres = E_NOTIMPL;
            }
            IDispatch_Release(disp);
            if hres >= 0 {
                *ret_host = iter;
                return (TRUE) as BOOL;
            }
        }
        iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(ScriptHost, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut ScriptHost;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_jscript_available() -> BOOL {
    static mut available: BOOL = 0;
    static mut checked: BOOL = 0;
    if checked == 0 {
        let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
        let hres: HRESULT = CoGetClassObject(
            core::ptr::addr_of!(CLSID_JScript),
            CLSCTX_INPROC_SERVER as DWORD,
            core::ptr::null_mut::<COSERVERINFO>(),
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!(unk) as *mut LPVOID,
        );
        if hres >= 0 {
            available = TRUE as BOOL;
            IUnknown_Release(unk);
        } else {
            available = FALSE as BOOL;
        }
        checked = TRUE as BOOL;
    }
    return available;
}
#[no_mangle]
pub unsafe extern "C" fn set_script_mode(window: *mut HTMLOuterWindow, mode: SCRIPTMODE) {
    let mut setup: *mut nsIWebBrowserSetup = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if mode == SCRIPTMODE_ACTIVESCRIPT && is_jscript_available() == 0 {
        (*window).scriptmode = SCRIPTMODE_GECKO;
        return;
    }

    (*window).scriptmode = mode;

    if (*(*window).doc_obj).nscontainer.is_null()
        || (*(*(*window).doc_obj).nscontainer).webbrowser.is_null()
    {
        return;
    }

    nsres = nsIWebBrowser_QueryInterface(
        (*(*(*window).doc_obj).nscontainer).webbrowser,
        core::ptr::addr_of!(IID_nsIWebBrowserSetup),
        core::ptr::addr_of_mut!(setup) as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        nsres = nsIWebBrowserSetup_SetProperty(
            setup,
            SETUP_ALLOW_JAVASCRIPT,
            ((*window).scriptmode == SCRIPTMODE_GECKO) as i32 as UINT32,
        );

        if NS_SUCCEEDED!(nsres) {
            nsres = nsIWebBrowserSetup_SetProperty(setup, SETUP_DISABLE_NOSCRIPT, TRUE);
        }

        nsIWebBrowserSetup_Release(setup);
    }

    if NS_FAILED!(nsres) {
        ERR!("JavaScript setup failed: %08x\n", nsres);
    }
}
#[no_mangle]
pub unsafe extern "C" fn release_script_hosts(window: *mut HTMLInnerWindow) {
    let mut queue_iter: *mut script_queue_entry_t;
    let mut iter: *mut ScriptHost;

    while list_empty(&raw mut (*window).script_queue) == 0 {
        queue_iter = (list_head(&raw mut (*window).script_queue) as *mut u8)
            .sub(core::mem::offset_of!(script_queue_entry_t, entry)) as *mut script_queue_entry_t;

        list_remove(&raw mut (*queue_iter).entry);
        IHTMLScriptElement_Release(&raw mut (*(*queue_iter).script).IHTMLScriptElement_iface);
        heap_free(queue_iter as *mut core::ffi::c_void);
    }

    while list_empty(&raw mut (*window).script_hosts) == 0 {
        iter = (list_head(&raw mut (*window).script_hosts) as *mut u8)
            .sub(core::mem::offset_of!(ScriptHost, entry)) as *mut ScriptHost;

        release_script_engine(iter);
        list_remove(&raw mut (*iter).entry);
        (*iter).window = core::ptr::null_mut();
        IActiveScriptSite_Release(&raw mut (*iter).IActiveScriptSite_iface);
    }
}

// COM vtable tables — generated from script.c by vtbl_gen.py
/// script.c:381 `static const IActiveScriptSiteVtbl ActiveScriptSiteVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveScriptSiteVtbl: IActiveScriptSiteVtbl = IActiveScriptSiteVtbl {
    QueryInterface: Some(ActiveScriptSite_QueryInterface),
    AddRef: Some(ActiveScriptSite_AddRef),
    Release: Some(ActiveScriptSite_Release),
    GetLCID: Some(ActiveScriptSite_GetLCID),
    GetItemInfo: Some(ActiveScriptSite_GetItemInfo),
    GetDocVersionString: Some(ActiveScriptSite_GetDocVersionString),
    OnScriptTerminate: Some(ActiveScriptSite_OnScriptTerminate),
    OnStateChange: Some(ActiveScriptSite_OnStateChange),
    OnScriptError: Some(ActiveScriptSite_OnScriptError),
    OnEnterScript: Some(ActiveScriptSite_OnEnterScript),
    OnLeaveScript: Some(ActiveScriptSite_OnLeaveScript),
};

/// script.c:428 `static const IActiveScriptSiteInterruptPollVtbl ActiveScriptSiteInterruptPollVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveScriptSiteInterruptPollVtbl: IActiveScriptSiteInterruptPollVtbl = IActiveScriptSiteInterruptPollVtbl {
    QueryInterface: Some(ActiveScriptSiteInterruptPoll_QueryInterface),
    AddRef: Some(ActiveScriptSiteInterruptPoll_AddRef),
    Release: Some(ActiveScriptSiteInterruptPoll_Release),
    QueryContinue: Some(ActiveScriptSiteInterruptPoll_QueryContinue),
};

/// script.c:479 `static const IActiveScriptSiteWindowVtbl ActiveScriptSiteWindowVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveScriptSiteWindowVtbl: IActiveScriptSiteWindowVtbl = IActiveScriptSiteWindowVtbl {
    QueryInterface: Some(ActiveScriptSiteWindow_QueryInterface),
    AddRef: Some(ActiveScriptSiteWindow_AddRef),
    Release: Some(ActiveScriptSiteWindow_Release),
    GetWindow: Some(ActiveScriptSiteWindow_GetWindow),
    EnableModeless: Some(ActiveScriptSiteWindow_EnableModeless),
};

/// script.c:521 `static const IActiveScriptSiteUIControlVtbl ActiveScriptSiteUIControlVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveScriptSiteUIControlVtbl: IActiveScriptSiteUIControlVtbl = IActiveScriptSiteUIControlVtbl {
    QueryInterface: Some(ActiveScriptSiteUIControl_QueryInterface),
    AddRef: Some(ActiveScriptSiteUIControl_AddRef),
    Release: Some(ActiveScriptSiteUIControl_Release),
    GetUIBehavior: Some(ActiveScriptSiteUIControl_GetUIBehavior),
};

/// script.c:584 `static const IActiveScriptSiteDebugVtbl ActiveScriptSiteDebugVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveScriptSiteDebugVtbl: IActiveScriptSiteDebugVtbl = IActiveScriptSiteDebugVtbl {
    QueryInterface: Some(ActiveScriptSiteDebug_QueryInterface),
    AddRef: Some(ActiveScriptSiteDebug_AddRef),
    Release: Some(ActiveScriptSiteDebug_Release),
    GetDocumentContextFromPosition: Some(ActiveScriptSiteDebug_GetDocumentContextFromPosition),
    GetApplication: Some(ActiveScriptSiteDebug_GetApplication),
    GetRootApplicationNode: Some(ActiveScriptSiteDebug_GetRootApplicationNode),
    OnScriptErrorDebug: Some(ActiveScriptSiteDebug_OnScriptErrorDebug),
};

/// script.c:645 `static const IServiceProviderVtbl ASServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ASServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(ASServiceProvider_QueryInterface),
    AddRef: Some(ASServiceProvider_AddRef),
    Release: Some(ASServiceProvider_Release),
    QueryService: Some(ASServiceProvider_QueryService),
};

/// script.c:872 `static const BSCallbackVtbl ScriptBSCVtbl`  (slot order: rust:types_amd64.rs)
pub static ScriptBSCVtbl: BSCallbackVtbl = BSCallbackVtbl {
    destroy: Some(ScriptBSC_destroy),
    init_bindinfo: Some(ScriptBSC_init_bindinfo),
    start_binding: Some(ScriptBSC_start_binding),
    stop_binding: Some(ScriptBSC_stop_binding),
    read_data: Some(ScriptBSC_read_data),
    on_progress: Some(ScriptBSC_on_progress),
    on_response: Some(ScriptBSC_on_response),
    beginning_transaction: Some(ScriptBSC_beginning_transaction),
};
