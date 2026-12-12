use crate::vbscript::interp::clear_ei;
use crate::vbscript::vbdisp::collect_objects;
use crate::vbscript::compile::compile_procedure;
use crate::vbscript::compile::compile_script;
use crate::vbscript::vbdisp::create_script_disp;
use crate::vbscript::vbdisp::create_vbdisp;
use crate::vbscript::global::detach_global_objects;
use crate::vbscript::interp::exec_script;
use crate::vbscript::vbscript_main::heap_pool_free;
use crate::vbscript::vbscript_main::heap_pool_init;
use crate::vbscript::global::init_global;
use crate::vbscript::interp::release_dynamic_vars;
use crate::vbscript::compile::release_vbscode;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

#[cfg(target_pointer_width = "64")]
pub type CTXARG_T = DWORDLONG;
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptDebugVtbl = IActiveScriptDebug64Vtbl;
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptParseVtbl = IActiveScriptParse64Vtbl;
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptParseProcedure2Vtbl = IActiveScriptParseProcedure2_64Vtbl;

#[cfg(not(target_pointer_width = "64"))]
pub type CTXARG_T = DWORD;
#[cfg(not(target_pointer_width = "64"))]
pub type IActiveScriptDebugVtbl = IActiveScriptDebug32Vtbl;
#[cfg(not(target_pointer_width = "64"))]
pub type IActiveScriptParseVtbl = IActiveScriptParse32Vtbl;
#[cfg(not(target_pointer_width = "64"))]
pub type IActiveScriptParseProcedure2Vtbl = IActiveScriptParseProcedure2_32Vtbl;

#[repr(C)]
pub struct VBScript {
    pub IActiveScript_iface: IActiveScript,
    pub IActiveScriptDebug_iface: IActiveScriptDebug,
    pub IActiveScriptParse_iface: IActiveScriptParse,
    pub IActiveScriptParseProcedure2_iface: IActiveScriptParseProcedure2,
    pub IObjectSafety_iface: IObjectSafety,

    pub ref_: LONG,

    pub state: SCRIPTSTATE,
    pub ctx: *mut script_ctx_t,
    pub thread_id: LONG,
    pub is_initialized: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct VBScriptError {
    pub IActiveScriptError_iface: IActiveScriptError,
    pub ref_: LONG,
    pub ei: EXCEPINFO,
}
pub type PVBScriptError = *mut VBScriptError;

pub const SUPPORTED_OPTIONS: u32 =
    INTERFACESAFE_FOR_UNTRUSTED_DATA | INTERFACE_USES_DISPEX | INTERFACE_USES_SECURITY_MANAGER;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct AXSite {
    pub IServiceProvider_iface: IServiceProvider,

    pub ref_: LONG,

    pub sp: *mut IServiceProvider,
}
pub type PAXSite = *mut AXSite;

unsafe extern "C" fn change_state(This: *mut VBScript, state: SCRIPTSTATE) {
    if (*This).state as ::core::ffi::c_uint == state as ::core::ffi::c_uint {
        return;
    }
    (*This).state = state;
    if !(*(*This).ctx).site.is_null() {
        IActiveScriptSite_OnStateChange((*(*This).ctx).site, state);
    }
}

unsafe extern "C" fn is_started(This: *mut VBScript) -> BOOL {
    return ((*This).state as ::core::ffi::c_uint == SCRIPTSTATE_STARTED as ::core::ffi::c_uint
        || (*This).state as ::core::ffi::c_uint == SCRIPTSTATE_CONNECTED as ::core::ffi::c_uint
        || (*This).state as ::core::ffi::c_uint == SCRIPTSTATE_DISCONNECTED as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
}

unsafe extern "C" fn exec_global_code(
    mut ctx: *mut script_ctx_t,
    mut code: *mut vbscode_t,
    mut res: *mut VARIANT,
) -> HRESULT {
    (*code).pending_exec = (FALSE as i32);
    return exec_script(
        ctx,
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!((*code).main_code),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        res,
    );
}

unsafe extern "C" fn exec_queued_code(mut ctx: *mut script_ctx_t) {
    let mut iter: *mut vbscode_t = ((*ctx).code_list.next as *mut u8)
        .sub(core::mem::offset_of!(vbscode_t, entry)) as *mut vbscode_t;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*ctx).code_list) {
        if (*iter).pending_exec != 0 {
            exec_global_code(ctx, iter, core::ptr::null_mut());
        }
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(vbscode_t, entry)) as *mut vbscode_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lookup_named_item(ctx: *mut script_ctx_t, name: *const WCHAR, flags: ::core::ffi::c_uint) -> *mut IDispatch {
    let mut item: *mut named_item_t = ((*ctx).named_items.next as *mut u8)
        .offset(-(core::mem::offset_of!(named_item_t, entry) as isize))
        as *mut named_item_t;
    let mut hres: HRESULT = 0;
    while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*ctx).named_items) {
        'cont: {
            if ((*item).flags as ::core::ffi::c_uint & flags) == flags
                && wcsicmp((*item).name as *const wchar_t, name as *const wchar_t) == 0
            {
                if (*item).disp.is_null() {
                    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
                    hres = IActiveScriptSite_GetItemInfo(
                        (*ctx).site,
                        (*item).name as LPCOLESTR,
                        SCRIPTINFO_IUNKNOWN as DWORD,
                        core::ptr::addr_of_mut!(unk),
                        core::ptr::null_mut::<*mut ITypeInfo>(),
                    );
                    if hres < 0 {
                        WARN!("GetItemInfo failed: %08x\n", hres);
                        break 'cont;
                    }

                    hres = IUnknown_QueryInterface(
                        unk,
                        core::ptr::addr_of!(IID_IDispatch),
                        core::ptr::addr_of_mut!((*item).disp) as *mut *mut ::core::ffi::c_void,
                    );
                    IUnknown_Release(unk);
                    if hres < 0 {
                        WARN!("object does not implement IDispatch\n");
                        break 'cont;
                    }
                }

                return (*item).disp;
            }
        }
        item = ((*item).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(named_item_t, entry) as isize))
            as *mut named_item_t;
    }

    return core::ptr::null_mut::<IDispatch>();
}

unsafe extern "C" fn release_script(ctx: *mut script_ctx_t) {
    let mut class_desc: *mut class_desc_t;

    collect_objects(ctx);
    clear_ei(&raw mut (*ctx).ei);

    release_dynamic_vars((*ctx).global_vars);
    (*ctx).global_vars = core::ptr::null_mut();

    while list_empty(&raw mut (*ctx).named_items) == 0 {
        let iter: *mut named_item_t = LIST_ENTRY!(
            list_head(&raw mut (*ctx).named_items),
            named_item_t,
            entry
        );

        list_remove(&raw mut (*iter).entry);
        if !(*iter).disp.is_null() {
            IDispatch_Release((*iter).disp);
        }
        heap_free((*iter).name as *mut core::ffi::c_void);
        heap_free(iter as *mut core::ffi::c_void);
    }

    while !(*ctx).procs.is_null() {
        class_desc = (*ctx).procs;
        (*ctx).procs = (*class_desc).next as *mut class_desc_t;

        heap_free(class_desc as *mut core::ffi::c_void);
    }

    if !(*ctx).host_global.is_null() {
        IDispatch_Release((*ctx).host_global);
        (*ctx).host_global = core::ptr::null_mut();
    }

    if !(*ctx).secmgr.is_null() {
        IInternetHostSecurityManager_Release((*ctx).secmgr);
        (*ctx).secmgr = core::ptr::null_mut();
    }

    if !(*ctx).site.is_null() {
        IActiveScriptSite_Release((*ctx).site);
        (*ctx).site = core::ptr::null_mut();
    }

    if !(*ctx).script_obj.is_null() {
        let script_obj: *mut ScriptDisp = (*ctx).script_obj;

        (*ctx).script_obj = core::ptr::null_mut();
        (*script_obj).ctx = core::ptr::null_mut();
        IDispatchEx_Release(&raw mut (*script_obj).IDispatchEx_iface);
    }

    detach_global_objects(ctx);
    heap_pool_free(&raw mut (*ctx).heap);
    heap_pool_init(&raw mut (*ctx).heap);
}

unsafe extern "C" fn destroy_script(mut ctx: *mut script_ctx_t) {
    while list_empty(core::ptr::addr_of_mut!((*ctx).code_list)) == 0 {
        release_vbscode(
            (list_head(core::ptr::addr_of_mut!((*ctx).code_list)) as *mut u8)
                .sub(core::mem::offset_of!(vbscode_t, entry)) as *mut vbscode_t,
        );
    }

    release_script(ctx);
    heap_free(ctx as *mut core::ffi::c_void);
}

unsafe extern "C" fn decrease_state(This: *mut VBScript, state: SCRIPTSTATE) {
    let mut at: u8 = match (*This).state {
        SCRIPTSTATE_CONNECTED => 0,
        SCRIPTSTATE_STARTED | SCRIPTSTATE_DISCONNECTED => 1,
        SCRIPTSTATE_INITIALIZED | SCRIPTSTATE_UNINITIALIZED => 2,
        SCRIPTSTATE_CLOSED => 3,
        _ => {
            let _ = DEFAULT_UNREACHABLE;
            unreachable!()
        }
    };
    loop {
        match at {
            0 => {
                change_state(This, SCRIPTSTATE_DISCONNECTED);
                if state == SCRIPTSTATE_DISCONNECTED {
                    return;
                }
                at = 1;
                continue;
            }
            1 => {
                if (*This).state == SCRIPTSTATE_DISCONNECTED {
                    change_state(This, SCRIPTSTATE_INITIALIZED);
                }
                if state == SCRIPTSTATE_INITIALIZED {
                    return;
                }
                at = 2;
                continue;
            }
            2 => {
                change_state(This, state);
                release_script((*This).ctx);
                (*This).thread_id = 0;
                return;
            }
            _ => return,
        }
    }
}

unsafe extern "C" fn impl_from_IActiveScriptError(iface: *mut IActiveScriptError) -> *mut VBScriptError {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(VBScriptError, IActiveScriptError_iface)) as *mut VBScriptError;
}

unsafe extern "system" fn VBScriptError_QueryInterface(iface: *mut IActiveScriptError, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut VBScriptError = impl_from_IActiveScriptError(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptError_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IActiveScriptError)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptError_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn VBScriptError_AddRef(iface: *mut IActiveScriptError) -> ULONG {
    let mut This: *mut VBScriptError = impl_from_IActiveScriptError(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn VBScriptError_Release(iface: *mut IActiveScriptError) -> ULONG {
    let This: *mut VBScriptError = impl_from_IActiveScriptError(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn VBScriptError_GetExceptionInfo(
    mut iface: *mut IActiveScriptError,
    mut excepinfo: *mut EXCEPINFO,
) -> HRESULT {
    let mut This: *mut VBScriptError = impl_from_IActiveScriptError(iface);
    TRACE!(
        "(%p)->(%p)\n",
        This,
        excepinfo
    );
    *excepinfo = (*This).ei;
    (*excepinfo).bstrSource = SysAllocString((*This).ei.bstrSource as *const OLECHAR);
    (*excepinfo).bstrDescription = SysAllocString((*This).ei.bstrDescription as *const OLECHAR);
    (*excepinfo).bstrHelpFile = SysAllocString((*This).ei.bstrHelpFile as *const OLECHAR);
    return S_OK;
}

unsafe extern "system" fn VBScriptError_GetSourcePosition(iface: *mut IActiveScriptError, source_context: *mut DWORD, line: *mut ULONG, character: *mut LONG) -> HRESULT {
    let This: *mut VBScriptError = impl_from_IActiveScriptError(iface);
    let _ = This;

    if !source_context.is_null() {
        *source_context = 0;
    }
    if !line.is_null() {
        *line = 0;
    }
    if !character.is_null() {
        *character = 0;
    }
    return S_OK;
}

unsafe extern "system" fn VBScriptError_GetSourceLineText(iface: *mut IActiveScriptError, source: *mut BSTR) -> HRESULT {
    let This: *mut VBScriptError = impl_from_IActiveScriptError(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn report_script_error(ctx: *mut script_ctx_t) -> HRESULT {
    let mut error: *mut VBScriptError = core::ptr::null_mut::<VBScriptError>();
    let mut hres: HRESULT = 0;
    let mut result: HRESULT = 0;
    error = heap_alloc((core::mem::size_of::<VBScriptError>() as SIZE_T) as _) as *mut VBScriptError;
    if error.is_null() {
        return E_OUTOFMEMORY;
    }
    (*error).IActiveScriptError_iface.lpVtbl = &raw const VBScriptErrorVtbl;
    (*error).ref_ = 1;
    (*error).ei = (*ctx).ei;
    memset(
        core::ptr::addr_of_mut!((*ctx).ei) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<EXCEPINFO>() as size_t,
    );
    result = (*error).ei.scode;
    hres = IActiveScriptSite_OnScriptError(
        (*ctx).site,
        core::ptr::addr_of_mut!((*error).IActiveScriptError_iface),
    );
    IActiveScriptError_Release(core::ptr::addr_of_mut!((*error).IActiveScriptError_iface));
    return if hres == S_OK {
        (SCRIPT_E_REPORTED) as i32
    } else {
        result
    };
}

unsafe extern "C" fn impl_from_IActiveScript(iface: *mut IActiveScript) -> *mut VBScript {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(VBScript, IActiveScript_iface)) as *mut VBScript;
}

unsafe extern "system" fn VBScript_QueryInterface(iface: *mut IActiveScript, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut VBScript = impl_from_IActiveScript(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScript_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScript) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScript_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptDebug64) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptDebug_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptParse64) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptParse_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptParseProcedure2_64) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptParseProcedure2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IObjectSafety) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IObjectSafety_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    (*(*(*ppv as *mut IUnknown)).lpVtbl)
        .AddRef
        .unwrap_unchecked()(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn VBScript_AddRef(iface: *mut IActiveScript) -> ULONG {
    let This: *mut VBScript = impl_from_IActiveScript(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));



    return ref_ as ULONG;
}

unsafe extern "system" fn VBScript_Release(iface: *mut IActiveScript) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    let mut ref_0: LONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut LONG,
    ) as LONG;

    TRACE!("(%p) ref=%d\n", iface, ref_0);

    if ref_0 == 0 {
        decrease_state(This, SCRIPTSTATE_CLOSED);
        destroy_script((*This).ctx);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn VBScript_SetScriptSite(iface: *mut IActiveScript, pass: *mut IActiveScriptSite) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    let mut lcid: LCID;
    let mut hres: HRESULT;

    if pass.is_null() {
        return E_POINTER;
    }

    if !(*(*This).ctx).site.is_null() {
        return E_UNEXPECTED;
    }

    if InterlockedCompareExchange(
        core::ptr::addr_of_mut!((*This).thread_id) as *mut core::ffi::c_long,
        GetCurrentThreadId() as core::ffi::c_long,
        0 as core::ffi::c_long,
    ) != 0
    {
        return E_UNEXPECTED;
    }

    hres = create_script_disp((*This).ctx, core::ptr::addr_of_mut!((*(*This).ctx).script_obj));
    if hres < 0 {
        return hres;
    }

    (*(*This).ctx).site = pass;
    IActiveScriptSite_AddRef((*(*This).ctx).site);

    lcid = 0;
    hres = IActiveScriptSite_GetLCID((*(*This).ctx).site, core::ptr::addr_of_mut!(lcid));
    if hres == S_OK {
        (*(*This).ctx).lcid = lcid;
    }

    if (*This).is_initialized != 0 {
        change_state(This, SCRIPTSTATE_INITIALIZED);
    }
    return S_OK;
}

unsafe extern "system" fn VBScript_GetScriptSite(iface: *mut IActiveScript, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn VBScript_SetScriptState(iface: *mut IActiveScript, ss: SCRIPTSTATE) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);

    if (*This).thread_id != 0 && GetCurrentThreadId() as DWORD != (*This).thread_id as DWORD {
        return E_UNEXPECTED;
    }

    if ss == SCRIPTSTATE_UNINITIALIZED {
        if (*This).state == SCRIPTSTATE_CLOSED {
            return E_UNEXPECTED;
        }

        decrease_state(This, SCRIPTSTATE_UNINITIALIZED);
        return S_OK;
    }

    if (*This).is_initialized == 0 {
        return E_UNEXPECTED;
    }

    match ss {
        SCRIPTSTATE_STARTED | SCRIPTSTATE_CONNECTED => {
            if (*This).state == SCRIPTSTATE_CLOSED {
                return E_UNEXPECTED;
            }

            exec_queued_code((*This).ctx);
        }
        SCRIPTSTATE_INITIALIZED => {
            FIXME!("unimplemented SCRIPTSTATE_INITIALIZED\n");
            return S_OK;
        }
        SCRIPTSTATE_DISCONNECTED => {
            FIXME!("unimplemented SCRIPTSTATE_DISCONNECTED\n");
            return S_OK;
        }
        _ => {
            FIXME!("unimplemented state %d\n", ss);
            return E_NOTIMPL;
        }
    }

    change_state(This, ss);
    return S_OK;
}
unsafe extern "system" fn VBScript_GetScriptState(iface: *mut IActiveScript, pssState: *mut SCRIPTSTATE) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pssState);
    if pssState.is_null() {
        return E_POINTER;
    }
    if (*This).thread_id != 0 && (*This).thread_id as DWORD != GetCurrentThreadId() {
        return E_UNEXPECTED;
    }
    *pssState = (*This).state;
    return S_OK;
}

unsafe extern "system" fn VBScript_Close(iface: *mut IActiveScript) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    WINE_TRACE!("(%p)->()\n", This);
    if (*This).thread_id != 0 && (*This).thread_id as DWORD != GetCurrentThreadId() {
        return E_UNEXPECTED;
    }
    decrease_state(This, SCRIPTSTATE_CLOSED);
    return S_OK;
}

unsafe extern "system" fn VBScript_AddNamedItem(iface: *mut IActiveScript, pstrName: LPCOLESTR, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    let mut item: *mut named_item_t = core::ptr::null_mut::<named_item_t>();
    let mut disp: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
    let mut hres: HRESULT;

    TRACE!("(%p)->(%s %x)\n", This, debugstr_w(pstrName as *const WCHAR), dwFlags);

    if (*This).thread_id as DWORD != GetCurrentThreadId() || (*(*This).ctx).site.is_null() {
        return E_UNEXPECTED;
    }

    if (dwFlags & SCRIPTITEM_GLOBALMEMBERS) != 0 {
        let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();

        hres = IActiveScriptSite_GetItemInfo(
            (*(*This).ctx).site,
            pstrName,
            SCRIPTINFO_IUNKNOWN as DWORD,
            core::ptr::addr_of_mut!(unk),
            core::ptr::null_mut::<*mut ITypeInfo>(),
        );
        if hres < 0 {
            WARN!("GetItemInfo failed: %08x\n", hres);
            return hres;
        }

        hres = IUnknown_QueryInterface(
            unk,
            core::ptr::addr_of!(IID_IDispatch),
            core::ptr::addr_of_mut!(disp) as *mut *mut core::ffi::c_void,
        );
        IUnknown_Release(unk);
        if hres < 0 {
            WARN!("object does not implement IDispatch\n");
            return hres;
        }

        if !(*(*This).ctx).host_global.is_null() {
            IDispatch_Release((*(*This).ctx).host_global);
        }
        IDispatch_AddRef(disp);
        (*(*This).ctx).host_global = disp;
    }

    item = heap_alloc((core::mem::size_of::<named_item_t>() as SIZE_T) as _) as *mut named_item_t;
    if item.is_null() {
        if !disp.is_null() {
            IDispatch_Release(disp);
        }
        return E_OUTOFMEMORY;
    }

    (*item).disp = disp;
    (*item).flags = dwFlags;
    (*item).name = heap_strdupW(pstrName as LPCWSTR);
    if (*item).name.is_null() {
        if !disp.is_null() {
            IDispatch_Release(disp);
        }
        heap_free(item as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    list_add_tail(
        core::ptr::addr_of_mut!((*(*This).ctx).named_items),
        core::ptr::addr_of_mut!((*item).entry),
    );
    return S_OK;
}
unsafe extern "system" fn VBScript_AddTypeLib(iface: *mut IActiveScript, rguidTypeLib: *const GUID, dwMajor: DWORD, dwMinor: DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    TRACE!("(%p)->()\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn VBScript_GetScriptDispatch(iface: *mut IActiveScript, pstrItemName: LPCOLESTR, ppdisp: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);

    if ppdisp.is_null() {
        return E_POINTER;
    }

    if (*This).thread_id as DWORD != GetCurrentThreadId() || (*(*This).ctx).script_obj.is_null() {
        *ppdisp = core::ptr::null_mut();
        return E_UNEXPECTED;
    }

    *ppdisp = core::ptr::addr_of_mut!((*(*(*This).ctx).script_obj).IDispatchEx_iface) as *mut IDispatch;
    IDispatch_AddRef(*ppdisp);
    return S_OK;
}

unsafe extern "system" fn VBScript_GetCurrentScriptThreadID(
    iface: *mut IActiveScript,
    pstridThread: *mut SCRIPTTHREADID,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn VBScript_GetScriptThreadID(
    iface: *mut IActiveScript,
    dwWin32ThreadId: DWORD,
    pstidThread: *mut SCRIPTTHREADID,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn VBScript_GetScriptThreadState(
    iface: *mut IActiveScript,
    stidThread: SCRIPTTHREADID,
    pstsState: *mut SCRIPTTHREADSTATE,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn VBScript_InterruptScriptThread(iface: *mut IActiveScript, stidThread: SCRIPTTHREADID, pexcepinfo: *const EXCEPINFO, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn VBScript_Clone(iface: *mut IActiveScript, ppscript: *mut *mut IActiveScript) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScript(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IActiveScriptDebug(iface: *mut IActiveScriptDebug) -> *mut VBScript {
    return (iface as *mut u8).sub(core::mem::offset_of!(VBScript, IActiveScriptDebug_iface)) as *mut VBScript;
}

unsafe extern "system" fn VBScriptDebug_QueryInterface(iface: *mut IActiveScriptDebug, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptDebug(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn VBScriptDebug_AddRef(iface: *mut IActiveScriptDebug) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScriptDebug(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptDebug_Release(iface: *mut IActiveScriptDebug) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScriptDebug(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptDebug_GetScriptTextAttributes(
    iface: *mut IActiveScriptDebug,
    code: LPCOLESTR,
    len: ULONG,
    delimiter: LPCOLESTR,
    flags: DWORD,
    attr: *mut SOURCE_TEXT_ATTR,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptDebug(iface);
    WINE_FIXME!("(%p)->(%s %u %s %#x %p)\n", This, debugstr_w(code as *const WCHAR), len, debugstr_w(delimiter as *const WCHAR), flags, attr);
    return E_NOTIMPL;
}
unsafe extern "system" fn VBScriptDebug_GetScriptletTextAttributes(iface: *mut IActiveScriptDebug, code: LPCOLESTR, len: ULONG, delimiter: LPCOLESTR, flags: DWORD, attr: *mut SOURCE_TEXT_ATTR) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptDebug(iface);
    TRACE!("(%p)->(%s %u %s %#x %p)\n", This, debugstr_w(code as *const WCHAR), len, debugstr_w(delimiter as *const WCHAR), flags, attr);
    return E_NOTIMPL;
}

unsafe extern "system" fn VBScriptDebug_EnumCodeContextsOfPosition(
    iface: *mut IActiveScriptDebug,
    source: CTXARG_T,  // C: CTXARG_T -- DWORD on i386, not DWORDLONG
    offset: ULONG,
    len: ULONG,
    ret: *mut *mut IEnumDebugCodeContexts,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptDebug(iface);
    WINE_FIXME!("(%p)->(%s %u %u %p)\n", This, wine_dbgstr_longlong(source as ULONGLONG), offset, len, ret);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IActiveScriptParse(iface: *mut IActiveScriptParse) -> *mut VBScript {
    return (iface as *mut u8).sub(core::mem::offset_of!(VBScript, IActiveScriptParse_iface)) as *mut VBScript;
}

unsafe extern "system" fn VBScriptParse_QueryInterface(iface: *mut IActiveScriptParse, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptParse(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}
unsafe extern "system" fn VBScriptParse_AddRef(iface: *mut IActiveScriptParse) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScriptParse(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptParse_Release(iface: *mut IActiveScriptParse) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScriptParse(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptParse_InitNew(iface: *mut IActiveScriptParse) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptParse(iface);
    WINE_TRACE!("(%p)\n", This);
    if (*This).is_initialized != 0 {
        return E_UNEXPECTED;
    }
    (*This).is_initialized = (TRUE as i32);
    if !(*(*This).ctx).site.is_null() {
        change_state(This, SCRIPTSTATE_INITIALIZED);
    }
    return S_OK;
}
unsafe extern "system" fn VBScriptParse_AddScriptlet(
    iface: *mut IActiveScriptParse,
    pstrDefaultName: LPCOLESTR,
    pstrCode: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    pstrSubItemName: LPCOLESTR,
    pstrEventName: LPCOLESTR,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: CTXARG_T,
    ulStartingLineNumber: ULONG,
    dwFlags: DWORD,
    pbstrName: *mut BSTR,
    pexcepinfo: *mut EXCEPINFO,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptParse(iface);
    WINE_FIXME!("(%p)->(%s %s %s %s %s %s %s %u %x %p %p)\n", This, debugstr_w(pstrDefaultName as *const WCHAR), debugstr_w(pstrCode as *const WCHAR), debugstr_w(pstrItemName as *const WCHAR), debugstr_w(pstrSubItemName as *const WCHAR), debugstr_w(pstrEventName as *const WCHAR), debugstr_w(pstrDelimiter as *const WCHAR), wine_dbgstr_longlong(dwSourceContextCookie as ULONGLONG), ulStartingLineNumber, dwFlags, pbstrName, pexcepinfo);
    return E_NOTIMPL;
}
unsafe extern "system" fn VBScriptParse_ParseScriptText(
    iface: *mut IActiveScriptParse,
    pstrCode: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    punkContext: *mut IUnknown,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: CTXARG_T,  // C: CTXARG_T -- DWORD on i386, not DWORDLONG
    ulStartingLine: ULONG,
    dwFlags: DWORD,
    pvarResult: *mut VARIANT,
    pexcepinfo: *mut EXCEPINFO,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptParse(iface);
    let mut context: *mut IDispatch = core::ptr::null_mut();
    let mut code: *mut vbscode_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!(
        "(%p)->(%s %s %p %s %s %u %x %p %p)\n",
        This,
        debugstr_w(pstrCode as *const WCHAR),
        debugstr_w(pstrItemName as *const WCHAR),
        punkContext,
        debugstr_w(pstrDelimiter as *const WCHAR),
        wine_dbgstr_longlong(dwSourceContextCookie as ULONGLONG),
        ulStartingLine,
        dwFlags,
        pvarResult,
        pexcepinfo
    );

    if (*This).thread_id as DWORD != GetCurrentThreadId()
        || (*This).state as ::core::ffi::c_uint == SCRIPTSTATE_CLOSED as ::core::ffi::c_uint
    {
        return E_UNEXPECTED;
    }

    if !pstrItemName.is_null() {
        context = lookup_named_item(
            (*This).ctx,
            pstrItemName as *const WCHAR,
            0 as ::core::ffi::c_uint,
        );
        if context.is_null() {
            WARN!("Inknown context %s\n", debugstr_w(pstrItemName as *const WCHAR));
            return E_INVALIDARG;
        }
    }

    hres = compile_script(
        (*This).ctx,
        pstrCode as *const WCHAR,
        pstrDelimiter as *const WCHAR,
        dwFlags,
        core::ptr::addr_of_mut!(code),
    );
    if hres < 0 {
        return hres;
    }

    if !context.is_null() {
        (*code).context = context;
        IDispatch_AddRef((*code).context);
    }

    if (dwFlags & SCRIPTTEXT_ISEXPRESSION as DWORD) == 0 && is_started(This) == 0 {
        (*code).pending_exec = TRUE as BOOL;
        return S_OK;
    }

    return exec_global_code((*This).ctx, code, pvarResult);
}

unsafe extern "C" fn impl_from_IActiveScriptParseProcedure2(
    mut iface: *mut IActiveScriptParseProcedure2,
) -> *mut VBScript {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(VBScript, IActiveScriptParseProcedure2_iface),
    ) as *mut VBScript;
}

unsafe extern "system" fn VBScriptParseProcedure_QueryInterface(iface: *mut IActiveScriptParseProcedure2, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut VBScript = impl_from_IActiveScriptParseProcedure2(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn VBScriptParseProcedure_AddRef(iface: *mut IActiveScriptParseProcedure2) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScriptParseProcedure2(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptParseProcedure_Release(iface: *mut IActiveScriptParseProcedure2) -> ULONG {
    let mut This: *mut VBScript = impl_from_IActiveScriptParseProcedure2(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptParseProcedure_ParseProcedureText(
    iface: *mut IActiveScriptParseProcedure2,
    pstrCode: LPCOLESTR,
    pstrFormalParams: LPCOLESTR,
    pstrProcedureName: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    punkContext: *mut IUnknown,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: CTXARG_T,  // C: CTXARG_T -- DWORD on i386, not DWORDLONG
    ulStartingLineNumber: ULONG,
    dwFlags: DWORD,
    ppdisp: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IActiveScriptParseProcedure2(iface);
    let mut desc: *mut class_desc_t = core::ptr::null_mut::<class_desc_t>();
    let mut vbdisp: *mut vbdisp_t = core::ptr::null_mut::<vbdisp_t>();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("(%p)->(%s %s %s %s %p %s %s %u %x %p)\n", This, debugstr_w(pstrCode as *const WCHAR), debugstr_w(pstrFormalParams as *const WCHAR), debugstr_w(pstrProcedureName as *const WCHAR), debugstr_w(pstrItemName as *const WCHAR), punkContext, debugstr_w(pstrDelimiter as *const WCHAR), wine_dbgstr_longlong(dwSourceContextCookie as ULONGLONG), ulStartingLineNumber, dwFlags, ppdisp);

    if (*This).thread_id as DWORD != GetCurrentThreadId()
        || (*This).state as ::core::ffi::c_uint == SCRIPTSTATE_CLOSED as ::core::ffi::c_uint
    {
        return E_UNEXPECTED;
    }

    hres = compile_procedure(
        (*This).ctx,
        pstrCode as *const WCHAR,
        pstrDelimiter as *const WCHAR,
        dwFlags,
        core::ptr::addr_of_mut!(desc),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_vbdisp(desc, core::ptr::addr_of_mut!(vbdisp));
    if hres < 0 {
        return hres;
    }

    *ppdisp = core::ptr::addr_of_mut!((*vbdisp).IDispatchEx_iface) as *mut IDispatch;
    return S_OK;
}

unsafe extern "C" fn impl_from_IObjectSafety(iface: *mut IObjectSafety) -> *mut VBScript {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(VBScript, IObjectSafety_iface)) as *mut VBScript;
}

unsafe extern "system" fn VBScriptSafety_QueryInterface(iface: *mut IObjectSafety, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut VBScript = impl_from_IObjectSafety(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn VBScriptSafety_AddRef(iface: *mut IObjectSafety) -> ULONG {
    let mut This: *mut VBScript = impl_from_IObjectSafety(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptSafety_Release(iface: *mut IObjectSafety) -> ULONG {
    let This: *mut VBScript = impl_from_IObjectSafety(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VBScriptSafety_GetInterfaceSafetyOptions(
    iface: *mut IObjectSafety,
    riid: REFIID,
    pdwSupportedOptions: *mut DWORD,
    pdwEnabledOptions: *mut DWORD,
) -> HRESULT {
    let This: *mut VBScript = impl_from_IObjectSafety(iface);

    if pdwSupportedOptions.is_null() || pdwEnabledOptions.is_null() {
        return E_POINTER;
    }

    *pdwSupportedOptions = SUPPORTED_OPTIONS as DWORD;
    *pdwEnabledOptions = (*(*This).ctx).safeopt;
    return S_OK;
}

unsafe extern "system" fn VBScriptSafety_SetInterfaceSafetyOptions(iface: *mut IObjectSafety, riid: REFIID, dwOptionSetMask: DWORD, dwEnabledOptions: DWORD) -> HRESULT {
    let This: *mut VBScript = impl_from_IObjectSafety(iface);

    if dwOptionSetMask & !SUPPORTED_OPTIONS != 0 {
        return E_FAIL;
    }

    (*(*This).ctx).safeopt = (dwEnabledOptions & dwOptionSetMask) | ((*(*This).ctx).safeopt & !dwOptionSetMask) | INTERFACE_USES_DISPEX;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn VBScriptFactory_CreateInstance(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut ctx: *mut script_ctx_t = core::ptr::null_mut();
    let mut ret: *mut VBScript = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    TRACE!("(%p %s %p)\n", pUnkOuter, debugstr_guid(riid), ppv);

    ret = heap_alloc_zero((core::mem::size_of::<VBScript>() as SIZE_T) as _) as *mut VBScript;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IActiveScript_iface.lpVtbl = core::ptr::addr_of!(VBScriptVtbl);
    (*ret).IActiveScriptDebug_iface.lpVtbl = core::ptr::addr_of!(VBScriptDebugVtbl);
    (*ret).IActiveScriptParse_iface.lpVtbl = core::ptr::addr_of!(VBScriptParseVtbl);
    (*ret).IActiveScriptParseProcedure2_iface.lpVtbl = core::ptr::addr_of!(VBScriptParseProcedureVtbl);
    (*ret).IObjectSafety_iface.lpVtbl = core::ptr::addr_of!(VBScriptSafetyVtbl);

    (*ret).ref_ = 1;
    (*ret).state = SCRIPTSTATE_UNINITIALIZED;

    (*ret).ctx = heap_alloc_zero((core::mem::size_of::<script_ctx_t>() as SIZE_T) as _) as *mut script_ctx_t;
    ctx = (*ret).ctx;
    if ctx.is_null() {
        heap_free(ret as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*ctx).safeopt = INTERFACE_USES_DISPEX as DWORD;
    heap_pool_init(core::ptr::addr_of_mut!((*ctx).heap));
    list_init(core::ptr::addr_of_mut!((*ctx).objects));
    list_init(core::ptr::addr_of_mut!((*ctx).code_list));
    list_init(core::ptr::addr_of_mut!((*ctx).named_items));

    hres = init_global(ctx);
    if hres < 0 {
        IActiveScript_Release(core::ptr::addr_of_mut!((*ret).IActiveScript_iface));
        return hres;
    }

    hres = IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*ret).IActiveScript_iface), riid, ppv);
    IActiveScript_Release(core::ptr::addr_of_mut!((*ret).IActiveScript_iface));
    return hres;
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut AXSite {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AXSite, IServiceProvider_iface)) as *mut AXSite;
}
unsafe extern "system" fn AXSite_QueryInterface(
    iface: *mut IServiceProvider,
    riid: *const GUID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IServiceProvider), riid) != false {
        WINE_TRACE!("(%p)->(IID_IServiceProvider %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut ::core::ffi::c_void;
    } else {
        WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn AXSite_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);
    let ref_0: LONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as LONG;

    return ref_0 as ULONG;
}

unsafe extern "system" fn AXSite_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn AXSite_QueryService(
    mut iface: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    mut ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut AXSite = impl_from_IServiceProvider(iface);
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);
    return IServiceProvider_QueryService((*This).sp, guidService, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn create_ax_site(mut ctx: *mut script_ctx_t) -> *mut IUnknown {
    let mut sp: *mut IServiceProvider = core::ptr::null_mut::<IServiceProvider>();
    let mut ret: *mut AXSite = core::ptr::null_mut::<AXSite>();
    let mut hres: HRESULT = 0;
    hres = IActiveScriptSite_QueryInterface(
        (*ctx).site,
        core::ptr::addr_of!(IID_IServiceProvider),
        core::ptr::addr_of_mut!(sp) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        ERR!("Could not get IServiceProvider iface: %08x\n", hres);
        return core::ptr::null_mut::<IUnknown>();
    }
    ret = heap_alloc((core::mem::size_of::<AXSite>() as SIZE_T) as _) as *mut AXSite;
    if ret.is_null() {
        IServiceProvider_Release(sp);
        return core::ptr::null_mut::<IUnknown>();
    }
    (*ret).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(AXSiteVtbl) as _;
    (*ret).ref_ = 1;
    (*ret).sp = sp;
    return core::ptr::addr_of_mut!((*ret).IServiceProvider_iface) as *mut IUnknown;
}

// COM vtable tables — generated from vbscript.c by vtbl_gen.py
/// vbscript.c:306 `static const IActiveScriptErrorVtbl VBScriptErrorVtbl`  (slot order: rust:types_amd64.rs)
pub static VBScriptErrorVtbl: IActiveScriptErrorVtbl = IActiveScriptErrorVtbl {
    QueryInterface: Some(VBScriptError_QueryInterface),
    AddRef: Some(VBScriptError_AddRef),
    Release: Some(VBScriptError_Release),
    GetExceptionInfo: Some(VBScriptError_GetExceptionInfo),
    GetSourcePosition: Some(VBScriptError_GetSourcePosition),
    GetSourceLineText: Some(VBScriptError_GetSourceLineText),
};

/// vbscript.c:631 `static const IActiveScriptVtbl VBScriptVtbl`  (slot order: rust:types_amd64.rs)
pub static VBScriptVtbl: IActiveScriptVtbl = IActiveScriptVtbl {
    QueryInterface: Some(VBScript_QueryInterface),
    AddRef: Some(VBScript_AddRef),
    Release: Some(VBScript_Release),
    SetScriptSite: Some(VBScript_SetScriptSite),
    GetScriptSite: Some(VBScript_GetScriptSite),
    SetScriptState: Some(VBScript_SetScriptState),
    GetScriptState: Some(VBScript_GetScriptState),
    Close: Some(VBScript_Close),
    AddNamedItem: Some(VBScript_AddNamedItem),
    AddTypeLib: Some(VBScript_AddTypeLib),
    GetScriptDispatch: Some(VBScript_GetScriptDispatch),
    GetCurrentScriptThreadID: Some(VBScript_GetCurrentScriptThreadID),
    GetScriptThreadID: Some(VBScript_GetScriptThreadID),
    GetScriptThreadState: Some(VBScript_GetScriptThreadState),
    InterruptScriptThread: Some(VBScript_InterruptScriptThread),
    Clone: Some(VBScript_Clone),
};

/// vbscript.c:699 `static const IActiveScriptDebugVtbl VBScriptDebugVtbl`  (slot order: rust:types_amd64.rs)
pub static VBScriptDebugVtbl: IActiveScriptDebugVtbl = IActiveScriptDebugVtbl {
    QueryInterface: Some(VBScriptDebug_QueryInterface),
    AddRef: Some(VBScriptDebug_AddRef),
    Release: Some(VBScriptDebug_Release),
    GetScriptTextAttributes: Some(VBScriptDebug_GetScriptTextAttributes),
    GetScriptletTextAttributes: Some(VBScriptDebug_GetScriptletTextAttributes),
    EnumCodeContextsOfPosition: Some(VBScriptDebug_EnumCodeContextsOfPosition),
};

/// vbscript.c:800 `static const IActiveScriptParseVtbl VBScriptParseVtbl`  (slot order: rust:types_amd64.rs)
pub static VBScriptParseVtbl: IActiveScriptParseVtbl = IActiveScriptParseVtbl {
    QueryInterface: Some(VBScriptParse_QueryInterface),
    AddRef: Some(VBScriptParse_AddRef),
    Release: Some(VBScriptParse_Release),
    InitNew: Some(VBScriptParse_InitNew),
    AddScriptlet: Some(VBScriptParse_AddScriptlet),
    ParseScriptText: Some(VBScriptParse_ParseScriptText),
};

/// vbscript.c:861 `static const IActiveScriptParseProcedure2Vtbl VBScriptParseProcedureVtbl`  (slot order: rust:types_amd64.rs)
pub static VBScriptParseProcedureVtbl: IActiveScriptParseProcedure2Vtbl = IActiveScriptParseProcedure2Vtbl {
    QueryInterface: Some(VBScriptParseProcedure_QueryInterface),
    AddRef: Some(VBScriptParseProcedure_AddRef),
    Release: Some(VBScriptParseProcedure_Release),
    ParseProcedureText: Some(VBScriptParseProcedure_ParseProcedureText),
};

/// vbscript.c:922 `static const IObjectSafetyVtbl VBScriptSafetyVtbl`  (slot order: rust:types_amd64.rs)
pub static VBScriptSafetyVtbl: IObjectSafetyVtbl = IObjectSafetyVtbl {
    QueryInterface: Some(VBScriptSafety_QueryInterface),
    AddRef: Some(VBScriptSafety_AddRef),
    Release: Some(VBScriptSafety_Release),
    GetInterfaceSafetyOptions: Some(VBScriptSafety_GetInterfaceSafetyOptions),
    SetInterfaceSafetyOptions: Some(VBScriptSafety_SetInterfaceSafetyOptions),
};

/// vbscript.c:1040 `static const IServiceProviderVtbl AXSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AXSiteVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(AXSite_QueryInterface),
    AddRef: Some(AXSite_AddRef),
    Release: Some(AXSite_Release),
    QueryService: Some(AXSite_QueryService),
};
