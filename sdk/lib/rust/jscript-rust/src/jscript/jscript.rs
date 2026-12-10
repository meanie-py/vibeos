// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::compile::compile_script;
use crate::jscript::jsutils::create_jscaller;
use crate::jscript::engine::exec_source;
use crate::jscript::compile::get_location_line;
use crate::jscript::jscript_main::get_thread_data;
use crate::jscript::global::init_global;
use crate::jscript::function::init_host_constructor;
use crate::jscript::dispex::init_host_object;
use crate::jscript::jsstr::jsstr_to_bstr;
use crate::jscript::compile::release_bytecode;
use crate::jscript::lex::release_cc;
use crate::jscript::jscript_main::release_thread_data;
use crate::jscript::jsutils::variant_change_type;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[cfg(target_pointer_width = "64")]
pub type CTXARG_T = DWORDLONG;
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptParseVtbl = IActiveScriptParse64Vtbl;
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptParseProcedure2Vtbl = IActiveScriptParseProcedure2_64Vtbl;

#[cfg(not(target_pointer_width = "64"))]
pub type CTXARG_T = DWORD;
#[cfg(not(target_pointer_width = "64"))]
pub type IActiveScriptParseVtbl = IActiveScriptParse32Vtbl;
#[cfg(not(target_pointer_width = "64"))]
pub type IActiveScriptParseProcedure2Vtbl = IActiveScriptParseProcedure2_32Vtbl;

pub type PJScript = *mut JScript;

#[repr(C)]
pub struct JScriptError {
    pub IActiveScriptError_iface: IActiveScriptError,
    pub ref_: LONG,
    pub ei: jsexcept_t,
}
pub type PJScriptError = *mut JScriptError;

#[repr(C)]
pub struct AXSite {
    pub IServiceProvider_iface: IServiceProvider,

    pub ref_: LONG,

    pub sp: *mut IServiceProvider,
}
pub type PAXSite = *mut AXSite;

// jscript.c: INTERFACESAFE_FOR_UNTRUSTED_DATA (0x2), not the 0x1 (..._FOR_UNTRUSTED_CALLER)
// the port had spelled: GetInterfaceSafetyOptions reported 0xd, and a mask carrying
// _FOR_UNTRUSTED_CALLER was accepted where the C answers E_FAIL.
pub const SUPPORTED_OPTIONS: DWORD = (INTERFACESAFE_FOR_UNTRUSTED_DATA
    | INTERFACE_USES_DISPEX
    | INTERFACE_USES_SECURITY_MANAGER) as DWORD;
#[no_mangle]
pub unsafe extern "C" fn script_release(ctx: *mut script_ctx_t) {
    (*ctx).ref_ -= 1;
    if (*ctx).ref_ != 0 {
        return;
    }

    jsval_release((*ctx).acc);
    if !(*ctx).cc.is_null() {
        release_cc((*ctx).cc);
    }
    heap_pool_free(core::ptr::addr_of_mut!((*ctx).tmp_heap));
    if !(*ctx).last_match.is_null() {
        jsstr_release((*ctx).last_match);
    }
    assert!((*ctx).stack_top == 0);
    free(((*ctx).stack).cast());

    (*(*ctx).jscaller).ctx = core::ptr::null_mut();
    IServiceProvider_Release(core::ptr::addr_of_mut!((*(*ctx).jscaller).IServiceProvider_iface));

    release_thread_data((*ctx).thread_data);
    free((ctx).cast());
}
unsafe extern "C" fn script_globals_release(ctx: *mut script_ctx_t) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!((*ctx).__bindgen_anon_1.global_objects) as usize {
        if !(*ctx).__bindgen_anon_1.global_objects[i as usize].is_null() {
            jsdisp_release((*ctx).__bindgen_anon_1.global_objects[i as usize]);
            (*ctx).__bindgen_anon_1.global_objects[i as usize] = ::core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn change_state(This: *mut JScript, state: SCRIPTSTATE) {
    if (*(*This).ctx).state as ::core::ffi::c_uint == state as ::core::ffi::c_uint {
        return;
    }
    (*(*This).ctx).state = state;
    if !(*This).site.is_null() {
        IActiveScriptSite_OnStateChange((*This).site, state);
    }
}
unsafe extern "C" fn is_started(ctx: *mut script_ctx_t) -> BOOL {
    if (*ctx).state == SCRIPTSTATE_STARTED
        || (*ctx).state == SCRIPTSTATE_CONNECTED
        || (*ctx).state == SCRIPTSTATE_DISCONNECTED
    {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn create_named_item_script_obj(ctx: *mut script_ctx_t, item: *mut named_item_t) -> HRESULT {
    static mut disp_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_GLOBAL,
        call: None,
        props_cnt: 0,
        props: core::ptr::null::<builtin_prop_t>(),
        destructor: None,
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: None,
        next_prop: None,
        prop_get: None,
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: None,
    };
    create_dispex(ctx, &raw const disp_info, core::ptr::null_mut(), &raw mut (*item).script_obj)
}
unsafe extern "C" fn release_named_item_script_obj(item: *mut named_item_t) {
    if (*item).script_obj.is_null() {
        return;
    }
    jsdisp_release((*item).script_obj);
    (*item).script_obj = core::ptr::null_mut();
}
unsafe extern "C" fn retrieve_named_item_disp(site: *mut IActiveScriptSite, item: *mut named_item_t) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if site.is_null() {
        return E_UNEXPECTED;
    }

    hr = IActiveScriptSite_GetItemInfo(
        site,
        (*item).name as LPCOLESTR,
        SCRIPTINFO_IUNKNOWN as DWORD,
        &raw mut unk,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        WARN!("GetItemInfo failed: %08lx\n", hr);
        return hr;
    }

    hr = IUnknown_QueryInterface(
        unk,
        &raw const IID_IDispatch,
        &raw mut (*item).disp as *mut *mut core::ffi::c_void,
    );
    IUnknown_Release(unk);
    if hr < 0 {
        WARN!("object does not implement IDispatch\n");
        return hr;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn lookup_named_item(ctx: *mut script_ctx_t, item_name: *const WCHAR, flags: u32) -> *mut named_item_t {
    let mut item: *mut named_item_t = ((*ctx).named_items.next as *mut u8)
        .sub(core::mem::offset_of!(named_item_t, entry)) as *mut named_item_t;
    let mut hr: HRESULT;

    while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*ctx).named_items) {
        'next: {
            if ((*item).flags & flags) == flags
                && wcscmp((*item).name as *const WCHAR, item_name) == 0
            {
                if (*item).script_obj.is_null()
                    && ((*item).flags & SCRIPTITEM_GLOBALMEMBERS) == 0
                {
                    hr = create_named_item_script_obj(ctx, item);
                    if hr < 0 {
                        return core::ptr::null_mut();
                    }
                }

                if (*item).disp.is_null()
                    && (flags != 0 || ((*item).flags & SCRIPTITEM_CODEONLY) == 0)
                {
                    hr = retrieve_named_item_disp((*ctx).site, item);
                    if hr < 0 {
                        break 'next;
                    }
                }

                return item;
            }
        }

        item = ((*item).entry.next as *mut u8)
            .sub(core::mem::offset_of!(named_item_t, entry)) as *mut named_item_t;
    }

    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn release_named_item(item: *mut named_item_t) {
    (*item).ref_ -= 1;
    if (*item).ref_ != 0 {
        return;
    }
    free((*item).name as *mut core::ffi::c_void);
    free(item as *mut core::ffi::c_void);
}
unsafe extern "C" fn impl_from_IActiveScriptError(iface: *mut IActiveScriptError) -> *mut JScriptError {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(JScriptError, IActiveScriptError_iface)) as *mut JScriptError
}
unsafe extern "system" fn JScriptError_QueryInterface(iface: *mut IActiveScriptError, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScriptError = impl_from_IActiveScriptError(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false {
        *ppv = &raw mut (*This).IActiveScriptError_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptError) != false {
        *ppv = &raw mut (*This).IActiveScriptError_iface as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn JScriptError_AddRef(iface: *mut IActiveScriptError) -> ULONG {
    let This: *mut JScriptError = impl_from_IActiveScriptError(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_0 as ULONG;
}

unsafe extern "system" fn JScriptError_Release(iface: *mut IActiveScriptError) -> ULONG {
    let This: *mut JScriptError = impl_from_IActiveScriptError(iface);
    let ref_: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_);
    if ref_ == 0 {
        reset_ei(&raw mut (*This).ei);
        free(This as *mut ::core::ffi::c_void);
    }
    ref_ as ULONG
}
unsafe extern "system" fn JScriptError_GetExceptionInfo(iface: *mut IActiveScriptError, excepinfo: *mut EXCEPINFO) -> HRESULT {
    let This: *mut JScriptError = impl_from_IActiveScriptError(iface);
    if excepinfo.is_null() {
        return E_POINTER;
    }
    memset(excepinfo as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<EXCEPINFO>() as usize);
    (*excepinfo).scode = (*This).ei.error as SCODE;
    if !(*This).ei.source.is_null() {
        jsstr_to_bstr((*This).ei.source, &raw mut (*excepinfo).bstrSource);
    }
    if !(*This).ei.message.is_null() {
        jsstr_to_bstr((*This).ei.message, &raw mut (*excepinfo).bstrDescription);
    }
    return S_OK;
}

unsafe extern "system" fn JScriptError_GetSourcePosition(iface: *mut IActiveScriptError, source_context: *mut DWORD, line: *mut ULONG, character: *mut LONG) -> HRESULT {
    let This: *mut JScriptError = impl_from_IActiveScriptError(iface);
    let code: *mut bytecode_t = (*This).ei.code;
    let mut line_pos: u32 = 0;
    let mut char_pos: u32 = 0;

    if (*This).ei.code.is_null() {
        WINE_FIXME!("unknown position\n");
        return E_FAIL;
    }

    if !source_context.is_null() {
        *source_context = (*(*This).ei.code).source_context as DWORD;
    }
    if line.is_null() && character.is_null() {
        return S_OK;
    }

    line_pos = get_location_line(code, (*This).ei.loc, &mut char_pos);
    if !line.is_null() {
        *line = line_pos as ULONG;
    }
    if !character.is_null() {
        *character = char_pos as LONG;
    }
    return S_OK;
}

unsafe extern "system" fn JScriptError_GetSourceLineText(iface: *mut IActiveScriptError, source: *mut BSTR) -> HRESULT {
    let This: *mut JScriptError = impl_from_IActiveScriptError(iface);

    if source.is_null() {
        return E_POINTER;
    }

    if (*This).ei.line.is_null() {
        *source = core::ptr::null_mut();
        return E_FAIL;
    }

    jsstr_to_bstr((*This).ei.line, source)
}
#[no_mangle]
pub unsafe extern "C" fn reset_ei(ei: *mut jsexcept_t) {
    (*ei).error = S_OK;
    if (*ei).valid_value != 0 {
        jsval_release((*ei).value);
        (*ei).valid_value = (FALSE as i32);
    }
    if !(*ei).code.is_null() {
        release_bytecode((*ei).code);
        (*ei).code = core::ptr::null_mut();
        (*ei).loc = 0;
    }
    if !(*ei).source.is_null() {
        jsstr_release((*ei).source);
        (*ei).source = core::ptr::null_mut();
    }
    if !(*ei).message.is_null() {
        jsstr_release((*ei).message);
        (*ei).message = core::ptr::null_mut();
    }
    if !(*ei).line.is_null() {
        jsstr_release((*ei).line);
        (*ei).line = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn enter_script(ctx: *mut script_ctx_t, ei: *mut jsexcept_t) {
    memset(
        ei as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<jsexcept_t>() as size_t,
    );
    (*ei).prev = (*ctx).ei;
    (*ctx).ei = ei;
}
#[no_mangle]
pub unsafe extern "C" fn leave_script(ctx: *mut script_ctx_t, mut result: HRESULT) -> HRESULT {
    let mut ei: *mut jsexcept_t = (*ctx).ei;
    let mut enter_notified: BOOL = (*ei).enter_notified;
    let mut error: *mut JScriptError = core::ptr::null_mut::<JScriptError>();
    WINE_TRACE!("ctx %p ei %p prev %p\n", ctx, ei, (*ei).prev);
    (*ctx).ei = (*ei).prev;
    if result == DISP_E_EXCEPTION as HRESULT {
        result = (*ei).error;
    } else {
        reset_ei(ei);
        (*ei).error = result;
    }
    if result < 0 as HRESULT {
        WINE_WARN!("%08lx\n", result);
        if !(*ctx).site.is_null() && {
            error = malloc(core::mem::size_of::<JScriptError>() as size_t) as *mut JScriptError;
            !error.is_null()
        } {
            let mut hres: HRESULT = 0;
            (*error).IActiveScriptError_iface.lpVtbl = &raw const JScriptErrorVtbl;
            (*error).ref_ = 1 as LONG;
            (*error).ei = *ei;
            memset(
                ei as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                core::mem::size_of::<jsexcept_t>() as size_t,
            );
            hres = IActiveScriptSite_OnScriptError(
                (*ctx).site,
                &raw mut (*error).IActiveScriptError_iface,
            );
            IActiveScriptError_Release(&raw mut (*error).IActiveScriptError_iface);
            if hres == S_OK as HRESULT {
                result = SCRIPT_E_REPORTED as HRESULT;
            }
        }
    }
    if enter_notified != 0 && !(*ctx).site.is_null() {
        IActiveScriptSite_OnLeaveScript((*ctx).site);
    }
    reset_ei(ei);
    return result;
}
unsafe extern "C" fn clear_script_queue(This: *mut JScript) {
    while list_empty(core::ptr::addr_of_mut!((*This).queued_code)) == 0 {
        let iter: *mut bytecode_t = LIST_ENTRY!(
            list_head(core::ptr::addr_of_mut!((*This).queued_code)),
            bytecode_t,
            entry,
        );
        list_remove(core::ptr::addr_of_mut!((*iter).entry));
        if (*iter).is_persistent != 0 {
            list_add_tail(
                core::ptr::addr_of_mut!((*This).persistent_code),
                core::ptr::addr_of_mut!((*iter).entry),
            );
        } else {
            release_bytecode(iter);
        }
    }
}
unsafe extern "C" fn clear_persistent_code_list(This: *mut JScript) {
    while list_empty(&raw mut (*This).persistent_code) == 0 {
        let list_ptr = list_head(&raw mut (*This).persistent_code);
        let iter: *mut bytecode_t = (list_ptr as *mut u8)
            .sub(core::mem::offset_of!(bytecode_t, entry)) as *mut bytecode_t;
        list_remove(&raw mut (*iter).entry);
        release_bytecode(iter);
    }
}
unsafe extern "C" fn release_persistent_script_objs(This: *mut JScript) {
    let mut iter: *mut bytecode_t = CONTAINING_RECORD!((*This).persistent_code.next, bytecode_t, entry);
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*This).persistent_code) {
        if !(*iter).named_item.is_null() {
            release_named_item_script_obj((*iter).named_item);
        }
        iter = CONTAINING_RECORD!((*iter).entry.next, bytecode_t, entry);
    }
}
unsafe extern "C" fn release_named_item_list(This: *mut JScript) {
    while list_empty(&raw mut (*(*This).ctx).named_items) == 0 {
        let iter: *mut named_item_t = (list_head(&raw mut (*(*This).ctx).named_items) as *mut u8)
            .sub(core::mem::offset_of!(named_item_t, entry)) as *mut named_item_t;
        list_remove(&raw mut (*iter).entry);
        release_named_item(iter);
    }
}
unsafe extern "C" fn exec_global_code(
    ctx: *mut script_ctx_t,
    code: *mut bytecode_t,
    r: *mut jsval_t,
) -> HRESULT {
    let prev_caller: *mut IServiceProvider = (*(*ctx).jscaller).caller;
    let hres: HRESULT;
    (*(*ctx).jscaller).caller = (usize::MAX as *mut IServiceProvider);
    hres = exec_source(
        ctx,
        EXEC_GLOBAL,
        code,
        &raw mut (*code).global_code,
        core::ptr::null_mut::<scope_chain_t>(),
        core::ptr::null_mut::<IDispatch>(),
        core::ptr::null_mut::<jsdisp_t>(),
        0,
        core::ptr::null_mut::<jsval_t>(),
        r,
    );
    (*(*ctx).jscaller).caller = prev_caller;
    hres
}
unsafe extern "C" fn exec_queued_code(This: *mut JScript) {
    let mut iter: *mut bytecode_t = CONTAINING_RECORD!((*This).queued_code.next, bytecode_t, entry);
    let mut ei: jsexcept_t = core::mem::zeroed();
    let mut hres: HRESULT = S_OK as HRESULT;

    while &raw mut (*iter).entry != &raw mut (*This).queued_code {
        enter_script((*This).ctx, &raw mut ei);
        hres = exec_global_code((*This).ctx, iter, core::ptr::null_mut());
        leave_script((*This).ctx, hres);
        if hres < 0 as HRESULT {
            break;
        }
        iter = CONTAINING_RECORD!((*iter).entry.next, bytecode_t, entry);
    }

    clear_script_queue(This);
}
unsafe extern "C" fn decrease_state(This: *mut JScript, state: SCRIPTSTATE) {
    let mut item: *mut named_item_t = core::ptr::null_mut();
    let mut item_next: *mut named_item_t = core::ptr::null_mut();

    if !(*This).ctx.is_null() {
        let mut fall: u8 = match (*(*This).ctx).state {
            SCRIPTSTATE_CONNECTED => 1,
            SCRIPTSTATE_STARTED | SCRIPTSTATE_DISCONNECTED => 2,
            SCRIPTSTATE_INITIALIZED => 3,
            SCRIPTSTATE_UNINITIALIZED => 4,
            _ => {
                assert!(false);
                5
            }
        };

        if fall == 1 {
            change_state(This, SCRIPTSTATE_DISCONNECTED);
            if state == SCRIPTSTATE_DISCONNECTED {
                return;
            }
            fall = 2;
        }

        if fall == 2 {
            clear_script_queue(This);

            if (*(*This).ctx).state == SCRIPTSTATE_DISCONNECTED {
                change_state(This, SCRIPTSTATE_INITIALIZED);
            }
            if state == SCRIPTSTATE_INITIALIZED {
                return;
            }
            fall = 3;
        }

        if fall == 3 {
            clear_script_queue(This);
            release_persistent_script_objs(This);

            item = ((*(*This).ctx).named_items.next as *mut u8).offset(
                -(core::mem::offset_of!(named_item_t, entry) as isize),
            ) as *mut named_item_t;
            item_next = ((*item).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(named_item_t, entry) as isize),
            ) as *mut named_item_t;

            while core::ptr::addr_of_mut!((*item).entry)
                != core::ptr::addr_of_mut!((*(*This).ctx).named_items)
            {
                if !(*item).disp.is_null() {
                    IDispatch_Release((*item).disp);
                    (*item).disp = core::ptr::null_mut();
                }
                release_named_item_script_obj(item);
                if ((*item).flags & (SCRIPTITEM_ISPERSISTENT)) == 0 {
                    list_remove(core::ptr::addr_of_mut!((*item).entry));
                    release_named_item(item);
                }
                item = item_next;
                item_next = ((*item).entry.next as *mut u8).offset(
                    -(core::mem::offset_of!(named_item_t, entry)
                        as isize),
                ) as *mut named_item_t;
            }

            if !(*(*This).ctx).secmgr.is_null() {
                IInternetHostSecurityManager_Release((*(*This).ctx).secmgr);
                (*(*This).ctx).secmgr = core::ptr::null_mut();
            }

            if !(*(*This).ctx).site.is_null() {
                IActiveScriptSite_Release((*(*This).ctx).site);
                (*(*This).ctx).site = core::ptr::null_mut();
            }

            script_globals_release((*This).ctx);
            gc_run((*This).ctx);
            fall = 4;
        }

        if fall == 4 {
            change_state(This, state);
        }

        change_state(This, state);
    } else if state == SCRIPTSTATE_UNINITIALIZED {
        if !(*This).site.is_null() {
            IActiveScriptSite_OnStateChange((*This).site, state);
        }
    } else {
        WINE_FIXME!("NULL ctx\n");
    }

    if (state == SCRIPTSTATE_UNINITIALIZED || state == SCRIPTSTATE_CLOSED)
        && !(*This).thread_data.is_null()
    {
        release_thread_data((*This).thread_data);
        (*This).thread_data = core::ptr::null_mut();
    }

    if !(*This).site.is_null() {
        IActiveScriptSite_Release((*This).site);
        (*This).site = core::ptr::null_mut();
    }
}
unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut AXSite {
    (iface as *mut u8).sub(core::mem::offset_of!(AXSite, IServiceProvider_iface)) as *mut AXSite
}

unsafe extern "system" fn AXSite_QueryInterface(iface: *mut IServiceProvider, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IServiceProvider, riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn AXSite_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    ref_ as ULONG
}

unsafe extern "system" fn AXSite_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_ == 0 {
        if !(*This).sp.is_null() {
            IServiceProvider_Release((*This).sp);
        }
        free(This as *mut core::ffi::c_void);
    }
    ref_ as ULONG
}

unsafe extern "system" fn AXSite_QueryService(iface: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut AXSite = impl_from_IServiceProvider(iface);

    if (*This).sp.is_null() {
        return E_NOINTERFACE;
    }

    return IServiceProvider_QueryService((*This).sp, guidService, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn create_ax_site(ctx: *mut script_ctx_t) -> *mut IUnknown {
    let mut sp: *mut IServiceProvider = core::ptr::null_mut::<IServiceProvider>();
    let mut ret: *mut AXSite = core::ptr::null_mut::<AXSite>();
    let mut hres: HRESULT;

    hres = IActiveScriptSite_QueryInterface(
        (*ctx).site,
        &raw const IID_IServiceProvider,
        &raw mut sp as *mut *mut core::ffi::c_void,
    );
    if hres < 0 as HRESULT {
    }

    ret = malloc(core::mem::size_of::<AXSite>() as size_t) as *mut AXSite;
    if ret.is_null() {
        IServiceProvider_Release(sp);
        return core::ptr::null_mut::<IUnknown>();
    }

    (*ret).IServiceProvider_iface.lpVtbl = &raw const AXSiteVtbl as *mut _;
    (*ret).ref_ = 1 as LONG;
    (*ret).sp = sp;

    &raw mut (*ret).IServiceProvider_iface as *mut IUnknown
}
unsafe extern "C" fn impl_from_IActiveScript(iface: *mut IActiveScript) -> *mut JScript {
    (iface as *mut u8).sub(core::mem::offset_of!(JScript, IActiveScript_iface)) as *mut JScript
}

unsafe extern "system" fn JScript_QueryInterface(iface: *mut IActiveScript, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScript_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScript) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScript %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScript_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptParse) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptParse %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptParse_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptParseProcedure) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptParseProcedure %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptParseProcedure2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptParseProcedure2) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptParseProcedure2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptParseProcedure2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IActiveScriptProperty) != false {
        WINE_TRACE!("(%p)->(IID_IActiveScriptProperty %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IActiveScriptProperty_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IObjectSafety) != false {
        WINE_TRACE!("(%p)->(IID_IObjectSafety %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IObjectSafety_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVariantChangeType) != false {
        WINE_TRACE!("(%p)->(IID_IVariantChangeType %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IVariantChangeType_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IWineJScript) != false {
        WINE_TRACE!("(%p)->(IID_IWineJScript %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWineJScript_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);

    return E_NOINTERFACE;
}

unsafe extern "system" fn JScript_AddRef(iface: *mut IActiveScript) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as LONG;

    return ref_0 as ULONG;
}
unsafe extern "system" fn JScript_Release(iface: *mut IActiveScript) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", iface, ref_);
    if ref_ == 0 {
        if !(*This).ctx.is_null()
            && (*(*This).ctx).state as ::core::ffi::c_uint != SCRIPTSTATE_CLOSED
        {
            IActiveScript_Close(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
        }
        if !(*This).ctx.is_null() {
            (*(*This).ctx).active_script = core::ptr::null_mut::<IActiveScript>();
            script_release((*This).ctx);
        }
        if !(*This).thread_data.is_null() {
            release_thread_data((*This).thread_data);
        }
        free(This as *mut ::core::ffi::c_void);
        unlock_module();
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn JScript_SetScriptSite(iface: *mut IActiveScript, pass: *mut IActiveScriptSite) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let mut thread_data: *mut thread_data = core::ptr::null_mut::<thread_data>();
    let mut item: *mut named_item_t = core::ptr::null_mut::<named_item_t>();
    let mut lcid: LCID = 0;
    let mut hres: HRESULT = 0;

    if pass.is_null() {
        return E_POINTER;
    }

    if !(*This).site.is_null() {
        return E_UNEXPECTED;
    }

    thread_data = get_thread_data();
    if thread_data.is_null() {
        return E_OUTOFMEMORY;
    }

    if !InterlockedCompareExchangePointer(
        &raw mut (*This).thread_data as *mut *mut core::ffi::c_void,
        thread_data as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        release_thread_data(thread_data);
        return E_UNEXPECTED;
    }

    if (*This).ctx.is_null() {
        let ctx: *mut script_ctx_t = calloc(
            (1 as size_t) as _,
            (core::mem::size_of::<script_ctx_t>() as size_t) as _,
        ) as *mut script_ctx_t;
        if ctx.is_null() {
            return E_OUTOFMEMORY;
        }

        (*ctx).ref_ = 1;
        (*ctx).state = SCRIPTSTATE_UNINITIALIZED;
        (*ctx).active_script = &raw mut (*This).IActiveScript_iface;
        (*ctx).safeopt = (*This).safeopt;
        (*ctx).version = (*This).version;
        (*ctx).html_mode = (*This).html_mode;
        (*ctx).acc = jsval_undefined();
        list_init(&raw mut (*ctx).named_items);
        heap_pool_init(&raw mut (*ctx).tmp_heap);

        hres = create_jscaller(ctx);
        if hres < 0 {
            free(ctx as *mut core::ffi::c_void);
            return hres;
        }

        (*thread_data).ref_ += 1;
        (*ctx).thread_data = thread_data;
        (*ctx).last_match = jsstr_empty();

        (*This).ctx = ctx;
    }

    item = ((*(*This).ctx).named_items.next as *mut u8)
        .sub(core::mem::offset_of!(named_item_t, entry)) as *mut named_item_t;
    while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*(*This).ctx).named_items) {
        if (*item).disp.is_null() {
            hres = retrieve_named_item_disp(pass, item);
            if hres < 0 {
                return hres;
            }
        }

        (*item).flags &= !(SCRIPTITEM_CODEONLY as DWORD);

        item = ((*item).entry.next as *mut u8)
            .sub(core::mem::offset_of!(named_item_t, entry)) as *mut named_item_t;
    }

    (*This).site = pass;
    IActiveScriptSite_AddRef((*This).site);

    hres = IActiveScriptSite_GetLCID((*This).site, &raw mut lcid);
    if hres == S_OK {
        (*This).lcid = lcid;
    }

    (*(*This).ctx).lcid = (*This).lcid;

    hres = init_global((*This).ctx);
    if hres < 0 {
        return hres;
    }

    IActiveScriptSite_AddRef((*This).site);
    (*(*This).ctx).site = (*This).site;

    if (*This).is_initialized != 0 {
        change_state(This, SCRIPTSTATE_INITIALIZED);
    }
    return S_OK;
}
unsafe extern "system" fn JScript_GetScriptSite(
    iface: *mut IActiveScript,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    WINE_FIXME!("(%p)->()\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn JScript_SetScriptState(iface: *mut IActiveScript, ss: SCRIPTSTATE) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    if !(*This).thread_data.is_null()
        && (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId()
    {
        return E_UNEXPECTED;
    }
    if ss == SCRIPTSTATE_UNINITIALIZED {
        if !(*This).ctx.is_null() && (*(*This).ctx).state == SCRIPTSTATE_CLOSED {
            return E_UNEXPECTED;
        }
        decrease_state(This, SCRIPTSTATE_UNINITIALIZED);
        list_move_tail(&raw mut (*This).queued_code, &raw mut (*This).persistent_code);
        return S_OK;
    }
    if (*This).is_initialized == 0 || (*This).ctx.is_null() {
        return E_UNEXPECTED;
    }
    if ss == SCRIPTSTATE_STARTED || ss == SCRIPTSTATE_CONNECTED {
        if (*(*This).ctx).state == SCRIPTSTATE_UNINITIALIZED || (*(*This).ctx).state == SCRIPTSTATE_CLOSED {
            return E_UNEXPECTED;
        }
        exec_queued_code(This);
    } else if ss == SCRIPTSTATE_INITIALIZED {
        WINE_FIXME!("unimplemented SCRIPTSTATE_INITIALIZED\n");
        return S_OK;
    } else {
        WINE_FIXME!("unimplemented state %d\n", ss as ::core::ffi::c_int);
        return E_NOTIMPL;
    }
    change_state(This, ss);
    return S_OK;
}

unsafe extern "system" fn JScript_GetScriptState(iface: *mut IActiveScript, pssState: *mut SCRIPTSTATE) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    if pssState.is_null() {
        return E_POINTER;
    }
    if !(*This).thread_data.is_null() && (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId() {
        return E_UNEXPECTED;
    }
    *pssState = if !(*This).ctx.is_null() {
        (*(*This).ctx).state as SCRIPTSTATE
    } else {
        SCRIPTSTATE_UNINITIALIZED as SCRIPTSTATE
    };
    S_OK
}

unsafe extern "system" fn JScript_Close(iface: *mut IActiveScript) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);

    if !(*This).thread_data.is_null()
        && (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId()
    {
        return E_UNEXPECTED;
    }

    decrease_state(This, SCRIPTSTATE_CLOSED);
    clear_persistent_code_list(This);
    release_named_item_list(This);
    S_OK
}

unsafe extern "system" fn JScript_AddNamedItem(
    mut iface: *mut IActiveScript,
    mut pstrName: LPCOLESTR,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut JScript = impl_from_IActiveScript(iface);
    let mut item: *mut named_item_t = ::core::ptr::null_mut::<named_item_t>();
    let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut hres: HRESULT = 0;
    if (*This).thread_data.is_null()
        || (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId()
        || (*This).ctx.is_null()
        || (*(*This).ctx).state as ::core::ffi::c_uint
            == SCRIPTSTATE_CLOSED as ::core::ffi::c_uint
    {
        return E_UNEXPECTED as HRESULT;
    }
    if dwFlags & (SCRIPTITEM_GLOBALMEMBERS as DWORD) != 0 {
        let mut unk: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();
        hres = IActiveScriptSite_GetItemInfo(
            (*This).site,
            pstrName,
            SCRIPTINFO_IUNKNOWN as DWORD,
            &raw mut unk,
            ::core::ptr::null_mut::<*mut ITypeInfo>(),
        );
        if hres < (0 as HRESULT) {
            WARN!(
                b"GetItemInfo failed: %08lx\n\0".as_ptr() as PCHAR,
                hres,
            );
            return hres;
        }
        hres = IUnknown_QueryInterface(
            unk,
            &raw const IID_IDispatch,
            &raw mut disp as *mut *mut ::core::ffi::c_void,
        );
        IUnknown_Release(unk);
        if hres < (0 as HRESULT) {
            WARN!(b"object does not implement IDispatch\n\0".as_ptr() as PCHAR);
            return hres;
        }
    }
    item = malloc(::core::mem::size_of::<named_item_t>() as size_t)
        as *mut named_item_t;
    if item.is_null() {
        if !disp.is_null() {
            IDispatch_Release(disp);
        }
        return E_OUTOFMEMORY as HRESULT;
    }
    (*item).ref_ = 1 as ::core::ffi::c_uint;
    (*item).disp = disp;
    (*item).flags = dwFlags;
    (*item).script_obj = ::core::ptr::null_mut::<jsdisp_t>();
    (*item).name = wcsdup(pstrName as *const wchar_t) as LPWSTR;
    if (*item).name.is_null() {
        if !disp.is_null() {
            IDispatch_Release(disp);
        }
        free(item as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY as HRESULT;
    }
    list_add_tail(
        &raw mut (*(*This).ctx).named_items,
        &raw mut (*item).entry,
    );
    return S_OK as HRESULT;
}

unsafe extern "system" fn JScript_AddTypeLib(iface: *mut IActiveScript, rguidTypeLib: *const GUID, dwMajor: DWORD, dwMinor: DWORD, dwFlags: DWORD) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let _ = (This, rguidTypeLib, dwMajor, dwMinor, dwFlags);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn JScript_GetScriptDispatch(
    iface: *mut IActiveScript,
    pstrItemName: LPCOLESTR,
    ppdisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let mut script_obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    if ppdisp.is_null() {
        return E_POINTER;
    }
    if (*This).thread_data.is_null()
        || (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId()
        || (*(*This).ctx).__bindgen_anon_1.__bindgen_anon_1.global.is_null()
    {
        *ppdisp = core::ptr::null_mut::<IDispatch>();
        return E_UNEXPECTED;
    }
    script_obj = (*(*This).ctx).__bindgen_anon_1.__bindgen_anon_1.global;
    if !pstrItemName.is_null() {
        let item: *mut named_item_t = lookup_named_item(
            (*This).ctx,
            pstrItemName as *const WCHAR,
            0,
        );
        if item.is_null() {
            return E_INVALIDARG;
        }
        if !(*item).script_obj.is_null() {
            script_obj = (*item).script_obj;
        }
    }
    *ppdisp = to_disp(script_obj);
    IDispatch_AddRef(*ppdisp);
    return S_OK;
}

unsafe extern "system" fn JScript_GetCurrentScriptThreadID(iface: *mut IActiveScript, pstridThread: *mut SCRIPTTHREADID) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn JScript_GetScriptThreadID(iface: *mut IActiveScript, dwWin32ThreadId: DWORD, pstidThread: *mut SCRIPTTHREADID) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let _ = (This, dwWin32ThreadId, pstidThread);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn JScript_GetScriptThreadState(
    iface: *mut IActiveScript,
    stidThread: SCRIPTTHREADID,
    pstsState: *mut SCRIPTTHREADSTATE,
) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let _ = (stidThread, pstsState, This);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn JScript_InterruptScriptThread(iface: *mut IActiveScript, stidThread: SCRIPTTHREADID, pexcepinfo: *const EXCEPINFO, dwFlags: DWORD) -> HRESULT {
    let _ = (stidThread, pexcepinfo, dwFlags);
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let _ = This;
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn JScript_Clone(iface: *mut IActiveScript, ppscript: *mut *mut IActiveScript) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScript(iface);
    let _ = ppscript;
    WINE_FIXME!("(%p)->()\n", This);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IActiveScriptParse(iface: *mut IActiveScriptParse) -> *mut JScript {
    (iface as *mut u8).sub(core::mem::offset_of!(JScript, IActiveScriptParse_iface)) as *mut JScript
}
unsafe extern "system" fn JScriptParse_QueryInterface(iface: *mut IActiveScriptParse, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptParse(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn JScriptParse_AddRef(iface: *mut IActiveScriptParse) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScriptParse(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}
unsafe extern "system" fn JScriptParse_Release(iface: *mut IActiveScriptParse) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScriptParse(iface);
    IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface))
}
unsafe extern "system" fn JScriptParse_InitNew(iface: *mut IActiveScriptParse) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptParse(iface);
    if (*This).is_initialized != 0 {
        return E_UNEXPECTED;
    }
    (*This).is_initialized = TRUE as BOOL;
    if !(*This).site.is_null() {
        change_state(This, SCRIPTSTATE_INITIALIZED);
    }
    return S_OK;
}
unsafe extern "system" fn JScriptParse_AddScriptlet(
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
    let This: *mut JScript = impl_from_IActiveScriptParse(iface);
    let _ = (pstrDefaultName, pstrCode, pstrItemName, pstrSubItemName, pstrEventName, pstrDelimiter, dwSourceContextCookie, ulStartingLineNumber, dwFlags, pbstrName, pexcepinfo, This);
    WINE_FIXME!("(%p)->(%s %s %s %s %s %s %s %lu %lx %p %p)\n", This, debugstr_w(pstrDefaultName), debugstr_w(pstrCode), debugstr_w(pstrItemName), debugstr_w(pstrSubItemName), debugstr_w(pstrEventName), debugstr_w(pstrDelimiter), wine_dbgstr_longlong(dwSourceContextCookie as u64), ulStartingLineNumber as u32, dwFlags as u32, pbstrName, pexcepinfo);
    return E_NOTIMPL;
}

unsafe extern "system" fn JScriptParse_ParseScriptText(
    iface: *mut IActiveScriptParse,
    pstrCode: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    punkContext: *mut IUnknown,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: UINT_PTR,
    ulStartingLine: ULONG,
    dwFlags: DWORD,
    pvarResult: *mut VARIANT,
    pexcepinfo: *mut EXCEPINFO,
) -> HRESULT {
    let mut This: *mut JScript = impl_from_IActiveScriptParse(iface);
    let mut item: *mut named_item_t = core::ptr::null_mut();
    let mut code: *mut bytecode_t = core::ptr::null_mut();
    let mut ei: jsexcept_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    TRACE!(
        b"(%p)->(%s %s %p %s %s %lu %lx %p %p)\n\0".as_ptr() as PCHAR,
        This,
        debugstr_w(pstrCode as *const WCHAR),
        debugstr_w(pstrItemName as *const WCHAR),
        punkContext,
        debugstr_w(pstrDelimiter as *const WCHAR),
        wine_dbgstr_longlong(dwSourceContextCookie as ULONGLONG),
        ulStartingLine,
        dwFlags,
        pvarResult,
        pexcepinfo,
    );

    if (*This).thread_data.is_null()
        || (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId() as DWORD
        || (*(*This).ctx).state as u32 == SCRIPTSTATE_CLOSED as u32
    {
        return E_UNEXPECTED as HRESULT;
    }

    if !pstrItemName.is_null() {
        item = lookup_named_item(
            (*This).ctx,
            pstrItemName as *const WCHAR,
            0 as u32,
        );
        if item.is_null() {
            WARN!(
                b"Unknown context %s\n\0".as_ptr() as PCHAR,
                debugstr_w(pstrItemName as *const WCHAR),
            );
            return E_INVALIDARG as HRESULT;
        }
        if (*item).script_obj.is_null() {
            item = core::ptr::null_mut();
        }
    }

    enter_script((*This).ctx, &raw mut ei);
    hres = compile_script(
        (*This).ctx,
        pstrCode as *const WCHAR,
        dwSourceContextCookie as UINT64,
        ulStartingLine as u32,
        core::ptr::null(),
        pstrDelimiter as *const WCHAR,
        ((dwFlags & SCRIPTTEXT_ISEXPRESSION as DWORD) != 0 as DWORD) as i32,
        (*This).is_encode,
        item,
        &raw mut code,
    );
    if hres < 0 as HRESULT {
        return leave_script((*This).ctx, hres);
    }

    if (dwFlags & SCRIPTTEXT_ISEXPRESSION as DWORD) != 0 {
        let mut r: jsval_t = core::mem::zeroed();

        hres = exec_global_code((*This).ctx, code, &raw mut r);
        if hres >= 0 as HRESULT {
            if !pvarResult.is_null() {
                hres = jsval_to_variant(r, pvarResult);
            }
            jsval_release(r);
        }

        return leave_script((*This).ctx, hres);
    }

    (*code).is_persistent =
        ((dwFlags & SCRIPTTEXT_ISPERSISTENT as DWORD) != 0 as DWORD) as i32 as BOOL;

    if pvarResult.is_null() && is_started((*This).ctx) == 0 as BOOL {
        list_add_tail(&raw mut (*This).queued_code, &raw mut (*code).entry);
    } else {
        hres = exec_global_code((*This).ctx, code, core::ptr::null_mut());
        if (*code).is_persistent != 0 {
            list_add_tail(&raw mut (*This).persistent_code, &raw mut (*code).entry);
        } else {
            release_bytecode(code);
        }
    }

    hres = leave_script((*This).ctx, hres);
    if hres < 0 as HRESULT {
        return hres;
    }

    if !pvarResult.is_null() {
        (*pvarResult).n1.n2.vt = VT_EMPTY as VARTYPE;
    }
    return S_OK as HRESULT;
}
unsafe extern "C" fn impl_from_IActiveScriptParseProcedure2(iface: *mut IActiveScriptParseProcedure2) -> *mut JScript {
    let offset = core::mem::offset_of!(JScript, IActiveScriptParseProcedure2_iface) as usize;
    ((iface as usize).wrapping_sub(offset)) as *mut JScript
}

unsafe extern "system" fn JScriptParseProcedure_QueryInterface(iface: *mut IActiveScriptParseProcedure2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptParseProcedure2(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn JScriptParseProcedure_AddRef(iface: *mut IActiveScriptParseProcedure2) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScriptParseProcedure2(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn JScriptParseProcedure_Release(iface: *mut IActiveScriptParseProcedure2) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScriptParseProcedure2(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}
unsafe extern "system" fn JScriptParseProcedure_ParseProcedureText(iface: *mut IActiveScriptParseProcedure2, pstrCode: LPCOLESTR, pstrFormalParams: LPCOLESTR, pstrProcedureName: LPCOLESTR, pstrItemName: LPCOLESTR, punkContext: *mut IUnknown, pstrDelimiter: LPCOLESTR, dwSourceContextCookie: UINT_PTR, ulStartingLineNumber: ULONG, dwFlags: DWORD, ppdisp: *mut *mut IDispatch) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptParseProcedure2(iface);
    let mut item: *mut named_item_t = core::ptr::null_mut();
    let mut code: *mut bytecode_t = core::ptr::null_mut();
    let mut dispex: *mut jsdisp_t = core::ptr::null_mut();
    let mut ei: jsexcept_t = core::mem::zeroed();
    let mut hres: HRESULT;

    if (*This).thread_data.is_null()
        || (*(*This).thread_data).thread_id as DWORD != GetCurrentThreadId()
        || (*(*This).ctx).state as u32 == SCRIPTSTATE_CLOSED as u32
    {
        return E_UNEXPECTED;
    }

    if !pstrItemName.is_null() {
        item = lookup_named_item((*This).ctx, pstrItemName as *const WCHAR, 0 as u32);
        if item.is_null() {
            WARN!(b"Unknown context %s\n\0".as_ptr() as PCHAR, debugstr_w(pstrItemName as *const WCHAR));
            return E_INVALIDARG;
        }
        if (*item).script_obj.is_null() {
            item = core::ptr::null_mut();
        }
    }

    enter_script((*This).ctx, core::ptr::addr_of_mut!(ei));
    hres = compile_script(
        (*This).ctx,
        pstrCode as *const WCHAR,
        dwSourceContextCookie as UINT64,
        ulStartingLineNumber as u32,
        pstrFormalParams as *const WCHAR,
        pstrDelimiter as *const WCHAR,
        (FALSE) as BOOL,
        (*This).is_encode,
        item,
        core::ptr::addr_of_mut!(code),
    );
    if hres < 0 {
        return leave_script((*This).ctx, hres);
    }

    hres = create_source_function(
        (*This).ctx,
        code,
        core::ptr::addr_of_mut!((*code).global_code),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(dispex),
    );
    release_bytecode(code);

    hres = leave_script((*This).ctx, hres);
    if hres < 0 {
        return hres;
    }

    *ppdisp = to_disp(dispex);
    return S_OK;
}
unsafe extern "C" fn impl_from_IActiveScriptProperty(iface: *mut IActiveScriptProperty) -> *mut JScript {
    (iface as *mut u8).sub(core::mem::offset_of!(JScript, IActiveScriptProperty_iface)) as *mut JScript
}

unsafe extern "system" fn JScriptProperty_QueryInterface(iface: *mut IActiveScriptProperty, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptProperty(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn JScriptProperty_AddRef(iface: *mut IActiveScriptProperty) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScriptProperty(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn JScriptProperty_Release(iface: *mut IActiveScriptProperty) -> ULONG {
    let This: *mut JScript = impl_from_IActiveScriptProperty(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn JScriptProperty_GetProperty(iface: *mut IActiveScriptProperty, dwProperty: DWORD, pvarIndex: *mut VARIANT, pvarValue: *mut VARIANT) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptProperty(iface);
    let _ = (dwProperty, pvarIndex, pvarValue);
    WINE_FIXME!("(%p)->(%lx %p %p)\n", This, dwProperty as u32, pvarIndex, pvarValue);
    return E_NOTIMPL;
}

unsafe extern "system" fn JScriptProperty_SetProperty(iface: *mut IActiveScriptProperty, dwProperty: DWORD, pvarIndex: *mut VARIANT, pvarValue: *mut VARIANT) -> HRESULT {
    let This: *mut JScript = impl_from_IActiveScriptProperty(iface);

    if !pvarIndex.is_null() {
        FIXME!(b"unsupported pvarIndex\n\0".as_ptr() as PCHAR);
    }

    match dwProperty {
        SCRIPTPROP_INVOKEVERSIONING => {
            if V_VT!(pvarValue) != VT_I4
                || V_I4!(pvarValue) < 0
                || (V_I4!(pvarValue) > 15
                    && (V_I4!(pvarValue) & (SCRIPTLANGUAGEVERSION_HTML as i32)) == 0)
            {
                WARN!(b"invalid value %s\n\0".as_ptr() as PCHAR, debugstr_variant(pvarValue));
                return E_INVALIDARG;
            }

            (*This).version = (V_I4!(pvarValue) & 0x1ff) as DWORD;
            (*This).html_mode = ((V_I4!(pvarValue) & (SCRIPTLANGUAGEVERSION_HTML as i32)) != 0) as BOOL;
        }
        _ => {
            FIXME!(b"Unimplemented property %lx\n\0".as_ptr() as PCHAR, dwProperty);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn impl_from_IObjectSafety(iface: *mut IObjectSafety) -> *mut JScript {
    (iface as *mut u8).sub(core::mem::offset_of!(JScript, IObjectSafety_iface)) as *mut JScript
}
unsafe extern "system" fn JScriptSafety_QueryInterface(iface: *mut IObjectSafety, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IObjectSafety(iface);
    return IActiveScript_QueryInterface(&raw mut (*This).IActiveScript_iface, riid, ppv);
}
unsafe extern "system" fn JScriptSafety_AddRef(iface: *mut IObjectSafety) -> ULONG {
    let This: *mut JScript = impl_from_IObjectSafety(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn JScriptSafety_Release(iface: *mut IObjectSafety) -> ULONG {
    let This: *mut JScript = impl_from_IObjectSafety(iface);
    IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface))
}

unsafe extern "system" fn JScriptSafety_GetInterfaceSafetyOptions(
    iface: *mut IObjectSafety,
    riid: *const IID,
    pdwSupportedOptions: *mut DWORD,
    pdwEnabledOptions: *mut DWORD,
) -> HRESULT {
    let This: *mut JScript = impl_from_IObjectSafety(iface);

    if pdwSupportedOptions.is_null() || pdwEnabledOptions.is_null() {
        return E_POINTER;
    }

    *pdwSupportedOptions = SUPPORTED_OPTIONS as DWORD;
    *pdwEnabledOptions = (*This).safeopt;

    return S_OK;
}
unsafe extern "system" fn JScriptSafety_SetInterfaceSafetyOptions(iface: *mut IObjectSafety, riid: REFIID, dwOptionSetMask: DWORD, dwEnabledOptions: DWORD) -> HRESULT {
    let _ = riid;
    let This: *mut JScript = impl_from_IObjectSafety(iface);
    if dwOptionSetMask & !SUPPORTED_OPTIONS != 0 {
        return E_FAIL;
    }
    (*This).safeopt = (dwEnabledOptions & dwOptionSetMask) | ((*This).safeopt & !dwOptionSetMask) | INTERFACE_USES_DISPEX;
    return S_OK;
}
unsafe extern "C" fn impl_from_IVariantChangeType(iface: *mut IVariantChangeType) -> *mut JScript {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(JScript, IVariantChangeType_iface)) as *mut JScript
}
unsafe extern "system" fn VariantChangeType_QueryInterface(iface: *mut IVariantChangeType, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IVariantChangeType(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}

unsafe extern "system" fn VariantChangeType_AddRef(iface: *mut IVariantChangeType) -> ULONG {
    let This: *mut JScript = impl_from_IVariantChangeType(iface);
    return IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VariantChangeType_Release(iface: *mut IVariantChangeType) -> ULONG {
    let This: *mut JScript = impl_from_IVariantChangeType(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn VariantChangeType_ChangeType(iface: *mut IVariantChangeType, dst: *mut VARIANT, src: *mut VARIANT, lcid: LCID, vt: VARTYPE) -> HRESULT {
    let This: *mut JScript = impl_from_IVariantChangeType(iface);
    let mut ei: jsexcept_t = core::mem::zeroed();
    let mut res: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    let _ = lcid;

    if (*This).ctx.is_null() {
        WINE_FIXME!("Object uninitialized\n");
        return E_UNEXPECTED;
    }

    enter_script((*This).ctx, &mut ei);
    hres = variant_change_type((*This).ctx, &mut res, src, vt);
    hres = leave_script((*This).ctx, hres);
    if hres < 0 {
        return hres;
    }

    hres = VariantClear(dst);
    if hres < 0 {
        VariantClear(&mut res);
        return hres;
    }

    *dst = res;
    S_OK
}
unsafe extern "C" fn impl_from_IWineJScript(iface: *mut IWineJScript) -> *mut JScript {
    (iface as usize).wrapping_sub(core::mem::offset_of!(JScript, IWineJScript_iface)) as *mut JScript
}

unsafe extern "system" fn WineJScript_QueryInterface(iface: *mut IWineJScript, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JScript = impl_from_IWineJScript(iface);
    return IActiveScript_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveScript_iface), riid, ppv);
}
unsafe extern "system" fn WineJScript_AddRef(iface: *mut IWineJScript) -> ULONG {
    let This: *mut JScript = impl_from_IWineJScript(iface);
    IActiveScript_AddRef(core::ptr::addr_of_mut!((*This).IActiveScript_iface))
}

unsafe extern "system" fn WineJScript_Release(iface: *mut IWineJScript) -> ULONG {
    let This: *mut JScript = impl_from_IWineJScript(iface);
    return IActiveScript_Release(core::ptr::addr_of_mut!((*This).IActiveScript_iface));
}

unsafe extern "system" fn WineJScript_InitHostObject(iface: *mut IWineJScript, host_obj: *mut IWineJSDispatchHost, prototype: *mut IWineJSDispatch, flags: UINT32, ret: *mut *mut IWineJSDispatch) -> HRESULT {
    let This: *mut JScript = impl_from_IWineJScript(iface);
    return init_host_object((*This).ctx, host_obj, prototype, flags, ret);
}
unsafe extern "system" fn WineJScript_InitHostConstructor(iface: *mut IWineJScript, constr: *mut IWineJSDispatchHost, prototype: *mut IWineJSDispatch, ret: *mut *mut IWineJSDispatch) -> HRESULT {
    let This: *mut JScript = impl_from_IWineJScript(iface);
    return init_host_constructor((*This).ctx, constr, prototype, ret);
}
#[no_mangle]
pub unsafe extern "C" fn create_jscript_object(is_encode: BOOL, riid: REFIID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut ret: *mut JScript = core::ptr::null_mut::<JScript>();
    let mut hres: HRESULT;
    ret = calloc(1, (::core::mem::size_of::<JScript>() as size_t) as _) as *mut JScript;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    lock_module();
    (*ret).IActiveScript_iface.lpVtbl = &raw const JScriptVtbl;
    (*ret).IActiveScriptParse_iface.lpVtbl = &raw const JScriptParseVtbl;
    (*ret).IActiveScriptParseProcedure2_iface.lpVtbl = &raw const JScriptParseProcedureVtbl;
    (*ret).IActiveScriptProperty_iface.lpVtbl = &raw const JScriptPropertyVtbl;
    (*ret).IObjectSafety_iface.lpVtbl = &raw const JScriptSafetyVtbl;
    (*ret).IVariantChangeType_iface.lpVtbl = &raw const VariantChangeTypeVtbl;
    (*ret).IWineJScript_iface.lpVtbl = &raw const WineJScriptVtbl;
    (*ret).ref_ = 1;
    (*ret).safeopt = INTERFACE_USES_DISPEX;
    (*ret).is_encode = is_encode;
    list_init(&raw mut (*ret).persistent_code);
    list_init(&raw mut (*ret).queued_code);
    hres = IActiveScript_QueryInterface(&raw mut (*ret).IActiveScript_iface, riid, ppv);
    IActiveScript_Release(&raw mut (*ret).IActiveScript_iface);
    return hres;
}

// COM vtable tables — generated from jscript.c by vtbl_gen.py
/// jscript.c:305 `static const IActiveScriptErrorVtbl JScriptErrorVtbl`  (slot order: rust:types_amd64.rs)
pub static JScriptErrorVtbl: IActiveScriptErrorVtbl = IActiveScriptErrorVtbl {
    QueryInterface: Some(JScriptError_QueryInterface),
    AddRef: Some(JScriptError_AddRef),
    Release: Some(JScriptError_Release),
    GetExceptionInfo: Some(JScriptError_GetExceptionInfo),
    GetSourcePosition: Some(JScriptError_GetSourcePosition),
    GetSourceLineText: Some(JScriptError_GetSourceLineText),
};

/// jscript.c:607 `static const IServiceProviderVtbl AXSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AXSiteVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(AXSite_QueryInterface),
    AddRef: Some(AXSite_AddRef),
    Release: Some(AXSite_Release),
    QueryService: Some(AXSite_QueryService),
};

/// jscript.c:1015 `static const IActiveScriptVtbl JScriptVtbl`  (slot order: rust:types_amd64.rs)
pub static JScriptVtbl: IActiveScriptVtbl = IActiveScriptVtbl {
    QueryInterface: Some(JScript_QueryInterface),
    AddRef: Some(JScript_AddRef),
    Release: Some(JScript_Release),
    SetScriptSite: Some(JScript_SetScriptSite),
    GetScriptSite: Some(JScript_GetScriptSite),
    SetScriptState: Some(JScript_SetScriptState),
    GetScriptState: Some(JScript_GetScriptState),
    Close: Some(JScript_Close),
    AddNamedItem: Some(JScript_AddNamedItem),
    AddTypeLib: Some(JScript_AddTypeLib),
    GetScriptDispatch: Some(JScript_GetScriptDispatch),
    GetCurrentScriptThreadID: Some(JScript_GetCurrentScriptThreadID),
    GetScriptThreadID: Some(JScript_GetScriptThreadID),
    GetScriptThreadState: Some(JScript_GetScriptThreadState),
    InterruptScriptThread: Some(JScript_InterruptScriptThread),
    Clone: Some(JScript_Clone),
};

/// jscript.c:1156 `static const IActiveScriptParseVtbl JScriptParseVtbl`  (slot order: rust:types_amd64.rs)
pub static JScriptParseVtbl: IActiveScriptParseVtbl = IActiveScriptParseVtbl {
    QueryInterface: Some(JScriptParse_QueryInterface),
    AddRef: Some(JScriptParse_AddRef),
    Release: Some(JScriptParse_Release),
    InitNew: Some(JScriptParse_InitNew),
    AddScriptlet: Some(JScriptParse_AddScriptlet),
    ParseScriptText: Some(JScriptParse_ParseScriptText),
};

/// jscript.c:1233 `static const IActiveScriptParseProcedure2Vtbl JScriptParseProcedureVtbl`  (slot order: rust:types_amd64.rs)
pub static JScriptParseProcedureVtbl: IActiveScriptParseProcedure2Vtbl = IActiveScriptParseProcedure2Vtbl {
    QueryInterface: Some(JScriptParseProcedure_QueryInterface),
    AddRef: Some(JScriptParseProcedure_AddRef),
    Release: Some(JScriptParseProcedure_Release),
    ParseProcedureText: Some(JScriptParseProcedure_ParseProcedureText),
};

/// jscript.c:1300 `static const IActiveScriptPropertyVtbl JScriptPropertyVtbl`  (slot order: rust:types_amd64.rs)
pub static JScriptPropertyVtbl: IActiveScriptPropertyVtbl = IActiveScriptPropertyVtbl {
    QueryInterface: Some(JScriptProperty_QueryInterface),
    AddRef: Some(JScriptProperty_AddRef),
    Release: Some(JScriptProperty_Release),
    GetProperty: Some(JScriptProperty_GetProperty),
    SetProperty: Some(JScriptProperty_SetProperty),
};

/// jscript.c:1363 `static const IObjectSafetyVtbl JScriptSafetyVtbl`  (slot order: rust:types_amd64.rs)
pub static JScriptSafetyVtbl: IObjectSafetyVtbl = IObjectSafetyVtbl {
    QueryInterface: Some(JScriptSafety_QueryInterface),
    AddRef: Some(JScriptSafety_AddRef),
    Release: Some(JScriptSafety_Release),
    GetInterfaceSafetyOptions: Some(JScriptSafety_GetInterfaceSafetyOptions),
    SetInterfaceSafetyOptions: Some(JScriptSafety_SetInterfaceSafetyOptions),
};

/// jscript.c:1424 `static const IVariantChangeTypeVtbl VariantChangeTypeVtbl`  (slot order: rust:types_amd64.rs)
pub static VariantChangeTypeVtbl: IVariantChangeTypeVtbl = IVariantChangeTypeVtbl {
    QueryInterface: Some(VariantChangeType_QueryInterface),
    AddRef: Some(VariantChangeType_AddRef),
    Release: Some(VariantChangeType_Release),
    ChangeType: Some(VariantChangeType_ChangeType),
};

/// jscript.c:1468 `static const IWineJScriptVtbl WineJScriptVtbl`  (slot order: rust:types_amd64.rs)
pub static WineJScriptVtbl: IWineJScriptVtbl = IWineJScriptVtbl {
    QueryInterface: Some(WineJScript_QueryInterface),
    AddRef: Some(WineJScript_AddRef),
    Release: Some(WineJScript_Release),
    InitHostObject: Some(WineJScript_InitHostObject),
    InitHostConstructor: Some(WineJScript_InitHostConstructor),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include <assert.h>
//
// #include "jscript.h"
// #include "engine.h"
// #include "objsafe.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// #ifdef _WIN64
//
// #define CTXARG_T DWORDLONG
// #define IActiveScriptParseVtbl IActiveScriptParse64Vtbl
// #define IActiveScriptParseProcedure2Vtbl IActiveScriptParseProcedure2_64Vtbl
//
// #else
//
// #define CTXARG_T DWORD
// #define IActiveScriptParseVtbl IActiveScriptParse32Vtbl
// #define IActiveScriptParseProcedure2Vtbl IActiveScriptParseProcedure2_32Vtbl
//
// #endif
//
// typedef struct {
//     IActiveScript                IActiveScript_iface;
//     IActiveScriptParse           IActiveScriptParse_iface;
//     IActiveScriptParseProcedure2 IActiveScriptParseProcedure2_iface;
//     IActiveScriptProperty        IActiveScriptProperty_iface;
//     IObjectSafety                IObjectSafety_iface;
//     IVariantChangeType           IVariantChangeType_iface;
//     IWineJScript                 IWineJScript_iface;
//
//     LONG ref;
//
//     DWORD safeopt;
//     struct thread_data *thread_data;
//     script_ctx_t *ctx;
//     LCID lcid;
//     DWORD version;
//     BOOL html_mode;
//     BOOL is_encode;
//     BOOL is_initialized;
//
//     IActiveScriptSite *site;
//
//     struct list persistent_code;
//     struct list queued_code;
// } JScript;
//
// typedef struct {
//     IActiveScriptError IActiveScriptError_iface;
//     LONG ref;
//     jsexcept_t ei;
// } JScriptError;
//
// void script_release(script_ctx_t *ctx)
// {
//     if(--ctx->ref)
//         return;
//
//     jsval_release(ctx->acc);
//     if(ctx->cc)
//         release_cc(ctx->cc);
//     heap_pool_free(&ctx->tmp_heap);
//     if(ctx->last_match)
//         jsstr_release(ctx->last_match);
//     assert(!ctx->stack_top);
//     free(ctx->stack);
//
//     ctx->jscaller->ctx = NULL;
//     IServiceProvider_Release(&ctx->jscaller->IServiceProvider_iface);
//
//     release_thread_data(ctx->thread_data);
//     free(ctx);
// }
//
// static void script_globals_release(script_ctx_t *ctx)
// {
//     unsigned i;
//     for(i = 0; i < ARRAY_SIZE(ctx->global_objects); i++) {
//         if(ctx->global_objects[i]) {
//             jsdisp_release(ctx->global_objects[i]);
//             ctx->global_objects[i] = NULL;
//         }
//     }
// }
//
// static void change_state(JScript *This, SCRIPTSTATE state)
// {
//     if(This->ctx->state == state)
//         return;
//
//     This->ctx->state = state;
//     if(This->site)
//         IActiveScriptSite_OnStateChange(This->site, state);
// }
//
// static inline BOOL is_started(script_ctx_t *ctx)
// {
//     return ctx->state == SCRIPTSTATE_STARTED
//         || ctx->state == SCRIPTSTATE_CONNECTED
//         || ctx->state == SCRIPTSTATE_DISCONNECTED;
// }
//
// HRESULT create_named_item_script_obj(script_ctx_t *ctx, named_item_t *item)
// {
//     static const builtin_info_t disp_info = { .class = JSCLASS_GLOBAL };
//     return create_dispex(ctx, &disp_info, NULL, &item->script_obj);
// }
//
// static void release_named_item_script_obj(named_item_t *item)
// {
//     if(!item->script_obj) return;
//
//     jsdisp_release(item->script_obj);
//     item->script_obj = NULL;
// }
//
// static HRESULT retrieve_named_item_disp(IActiveScriptSite *site, named_item_t *item)
// {
//     IUnknown *unk;
//     HRESULT hr;
//
//     if(!site)
//         return E_UNEXPECTED;
//
//     hr = IActiveScriptSite_GetItemInfo(site, item->name, SCRIPTINFO_IUNKNOWN, &unk, NULL);
//     if(FAILED(hr)) {
//         WARN("GetItemInfo failed: %08lx\n", hr);
//         return hr;
//     }
//
//     hr = IUnknown_QueryInterface(unk, &IID_IDispatch, (void**)&item->disp);
//     IUnknown_Release(unk);
//     if(FAILED(hr)) {
//         WARN("object does not implement IDispatch\n");
//         return hr;
//     }
//
//     return S_OK;
// }
//
// named_item_t *lookup_named_item(script_ctx_t *ctx, const WCHAR *item_name, unsigned flags)
// {
//     named_item_t *item;
//     HRESULT hr;
//
//     LIST_FOR_EACH_ENTRY(item, &ctx->named_items, named_item_t, entry) {
//         if((item->flags & flags) == flags && !wcscmp(item->name, item_name)) {
//             if(!item->script_obj && !(item->flags & SCRIPTITEM_GLOBALMEMBERS)) {
//                 hr = create_named_item_script_obj(ctx, item);
//                 if(FAILED(hr)) return NULL;
//             }
//
//             if(!item->disp && (flags || !(item->flags & SCRIPTITEM_CODEONLY))) {
//                 hr = retrieve_named_item_disp(ctx->site, item);
//                 if(FAILED(hr)) continue;
//             }
//
//             return item;
//         }
//     }
//
//     return NULL;
// }
//
// void release_named_item(named_item_t *item)
// {
//     if(--item->ref) return;
//
//     free(item->name);
//     free(item);
// }
//
// static inline JScriptError *impl_from_IActiveScriptError(IActiveScriptError *iface)
// {
//     return CONTAINING_RECORD(iface, JScriptError, IActiveScriptError_iface);
// }
//
// static HRESULT WINAPI JScriptError_QueryInterface(IActiveScriptError *iface, REFIID riid, void **ppv)
// {
//     JScriptError *This = impl_from_IActiveScriptError(iface);
//
//     if(IsEqualGUID(riid, &IID_IUnknown)) {
//         TRACE("(%p)->(IID_IUnknown %p)\n", This, ppv);
//         *ppv = &This->IActiveScriptError_iface;
//     }else if(IsEqualGUID(riid, &IID_IActiveScriptError)) {
//         TRACE("(%p)->(IID_IActiveScriptError %p)\n", This, ppv);
//         *ppv = &This->IActiveScriptError_iface;
//     }else {
//         FIXME("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//         *ppv = NULL;
//         return E_NOINTERFACE;
//     }
//
//     IUnknown_AddRef((IUnknown*)*ppv);
//     return S_OK;
// }
//
// static ULONG WINAPI JScriptError_AddRef(IActiveScriptError *iface)
// {
//     JScriptError *This = impl_from_IActiveScriptError(iface);
//     LONG ref = InterlockedIncrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     return ref;
// }
//
// static ULONG WINAPI JScriptError_Release(IActiveScriptError *iface)
// {
//     JScriptError *This = impl_from_IActiveScriptError(iface);
//     LONG ref = InterlockedDecrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     if(!ref) {
//         reset_ei(&This->ei);
//         free(This);
//     }
//
//     return ref;
// }
//
// static HRESULT WINAPI JScriptError_GetExceptionInfo(IActiveScriptError *iface, EXCEPINFO *excepinfo)
// {
//     JScriptError *This = impl_from_IActiveScriptError(iface);
//
//     TRACE("(%p)->(%p)\n", This, excepinfo);
//
//     if(!excepinfo)
//         return E_POINTER;
//
//     memset(excepinfo, 0, sizeof(*excepinfo));
//     excepinfo->scode = This->ei.error;
//     if(This->ei.source)
//         jsstr_to_bstr(This->ei.source, &excepinfo->bstrSource);
//     if(This->ei.message)
//         jsstr_to_bstr(This->ei.message, &excepinfo->bstrDescription);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScriptError_GetSourcePosition(IActiveScriptError *iface, DWORD *source_context, ULONG *line, LONG *character)
// {
//     JScriptError *This = impl_from_IActiveScriptError(iface);
//     bytecode_t *code = This->ei.code;
//     unsigned line_pos, char_pos;
//
//     TRACE("(%p)->(%p %p %p)\n", This, source_context, line, character);
//
//     if(!This->ei.code) {
//         FIXME("unknown position\n");
//         return E_FAIL;
//     }
//
//     if(source_context)
//         *source_context = This->ei.code->source_context;
//     if(!line && !character)
//         return S_OK;
//
//     line_pos = get_location_line(code, This->ei.loc, &char_pos);
//     if(line)
//         *line = line_pos;
//     if(character)
//         *character = char_pos;
//     return S_OK;
// }
//
// static HRESULT WINAPI JScriptError_GetSourceLineText(IActiveScriptError *iface, BSTR *source)
// {
//     JScriptError *This = impl_from_IActiveScriptError(iface);
//
//     TRACE("(%p)->(%p)\n", This, source);
//
//     if(!source)
//         return E_POINTER;
//
//     if(!This->ei.line) {
//         *source = NULL;
//         return E_FAIL;
//     }
//
//     return jsstr_to_bstr(This->ei.line, source);
// }
//
// static const IActiveScriptErrorVtbl JScriptErrorVtbl = {
//     JScriptError_QueryInterface,
//     JScriptError_AddRef,
//     JScriptError_Release,
//     JScriptError_GetExceptionInfo,
//     JScriptError_GetSourcePosition,
//     JScriptError_GetSourceLineText
// };
//
// void reset_ei(jsexcept_t *ei)
// {
//     ei->error = S_OK;
//     if(ei->valid_value) {
//         jsval_release(ei->value);
//         ei->valid_value = FALSE;
//     }
//     if(ei->code) {
//         release_bytecode(ei->code);
//         ei->code = NULL;
//         ei->loc = 0;
//     }
//     if(ei->source) {
//         jsstr_release(ei->source);
//         ei->source = NULL;
//     }
//     if(ei->message) {
//         jsstr_release(ei->message);
//         ei->message = NULL;
//     }
//     if(ei->line) {
//         jsstr_release(ei->line);
//         ei->line = NULL;
//     }
// }
//
// void enter_script(script_ctx_t *ctx, jsexcept_t *ei)
// {
//     memset(ei, 0, sizeof(*ei));
//     ei->prev = ctx->ei;
//     ctx->ei = ei;
//     TRACE("ctx %p ei %p prev %p\n", ctx, ei, ei->prev);
// }
//
// HRESULT leave_script(script_ctx_t *ctx, HRESULT result)
// {
//     jsexcept_t *ei = ctx->ei;
//     BOOL enter_notified = ei->enter_notified;
//     JScriptError *error;
//
//     TRACE("ctx %p ei %p prev %p\n", ctx, ei, ei->prev);
//
//     ctx->ei = ei->prev;
//     if(result == DISP_E_EXCEPTION) {
//         result = ei->error;
//     }else {
//         reset_ei(ei);
//         ei->error = result;
//     }
//     if(FAILED(result)) {
//         WARN("%08lx\n", result);
//         if(ctx->site && (error = malloc(sizeof(*error)))) {
//             HRESULT hres;
//
//             error->IActiveScriptError_iface.lpVtbl = &JScriptErrorVtbl;
//             error->ref = 1;
//             error->ei = *ei;
//             memset(ei, 0, sizeof(*ei));
//
//             hres = IActiveScriptSite_OnScriptError(ctx->site, &error->IActiveScriptError_iface);
//             IActiveScriptError_Release(&error->IActiveScriptError_iface);
//             if(hres == S_OK)
//                 result = SCRIPT_E_REPORTED;
//         }
//     }
//     if(enter_notified && ctx->site)
//         IActiveScriptSite_OnLeaveScript(ctx->site);
//     reset_ei(ei);
//     return result;
// }
//
// static void clear_script_queue(JScript *This)
// {
//     while(!list_empty(&This->queued_code))
//     {
//         bytecode_t *iter = LIST_ENTRY!(list_head(&This->queued_code), bytecode_t, entry);
//         list_remove(&iter->entry);
//         if (iter->is_persistent)
//             list_add_tail(&This->persistent_code, &iter->entry);
//         else
//             release_bytecode(iter);
//     }
// }
//
// static void clear_persistent_code_list(JScript *This)
// {
//     while(!list_empty(&This->persistent_code))
//     {
//         bytecode_t *iter = LIST_ENTRY!(list_head(&This->persistent_code), bytecode_t, entry);
//         list_remove(&iter->entry);
//         release_bytecode(iter);
//     }
// }
//
// static void release_persistent_script_objs(JScript *This)
// {
//     bytecode_t *iter;
//
//     LIST_FOR_EACH_ENTRY(iter, &This->persistent_code, bytecode_t, entry)
//         if(iter->named_item)
//             release_named_item_script_obj(iter->named_item);
// }
//
// static void release_named_item_list(JScript *This)
// {
//     while(!list_empty(&This->ctx->named_items)) {
//         named_item_t *iter = LIST_ENTRY!(list_head(&This->ctx->named_items), named_item_t, entry);
//         list_remove(&iter->entry);
//         release_named_item(iter);
//     }
// }
//
// static HRESULT exec_global_code(script_ctx_t *ctx, bytecode_t *code, jsval_t *r)
// {
//     IServiceProvider *prev_caller = ctx->jscaller->caller;
//     HRESULT hres;
//
//     ctx->jscaller->caller = (usize::MAX as *mut IServiceProvider);
//     hres = exec_source(ctx, EXEC_GLOBAL, code, &code->global_code, NULL, NULL, NULL, 0, NULL, r);
//     ctx->jscaller->caller = prev_caller;
//     return hres;
// }
//
// static void exec_queued_code(JScript *This)
// {
//     bytecode_t *iter;
//     jsexcept_t ei;
//     HRESULT hres = S_OK;
//
//     LIST_FOR_EACH_ENTRY(iter, &This->queued_code, bytecode_t, entry) {
//         enter_script(This->ctx, &ei);
//         hres = exec_global_code(This->ctx, iter, NULL);
//         leave_script(This->ctx, hres);
//         if(FAILED(hres))
//             break;
//     }
//
//     clear_script_queue(This);
// }
//
// static void decrease_state(JScript *This, SCRIPTSTATE state)
// {
//     named_item_t *item, *item_next;
//
//     if(This->ctx) {
//         switch(This->ctx->state) {
//         case SCRIPTSTATE_CONNECTED:
//             change_state(This, SCRIPTSTATE_DISCONNECTED);
//             if(state == SCRIPTSTATE_DISCONNECTED)
//                 return;
//             /* FALLTHROUGH */
//         case SCRIPTSTATE_STARTED:
//         case SCRIPTSTATE_DISCONNECTED:
//             clear_script_queue(This);
//
//             if(This->ctx->state == SCRIPTSTATE_DISCONNECTED)
//                 change_state(This, SCRIPTSTATE_INITIALIZED);
//             if(state == SCRIPTSTATE_INITIALIZED)
//                 return;
//             /* FALLTHROUGH */
//         case SCRIPTSTATE_INITIALIZED:
//             clear_script_queue(This);
//             release_persistent_script_objs(This);
//
//             LIST_FOR_EACH_ENTRY_SAFE(item, item_next, &This->ctx->named_items, named_item_t, entry)
//             {
//                 if(item->disp)
//                 {
//                     IDispatch_Release(item->disp);
//                     item->disp = NULL;
//                 }
//                 release_named_item_script_obj(item);
//                 if(!(item->flags & SCRIPTITEM_ISPERSISTENT))
//                 {
//                     list_remove(&item->entry);
//                     release_named_item(item);
//                 }
//             }
//
//             if(This->ctx->secmgr) {
//                 IInternetHostSecurityManager_Release(This->ctx->secmgr);
//                 This->ctx->secmgr = NULL;
//             }
//
//             if(This->ctx->site) {
//                 IActiveScriptSite_Release(This->ctx->site);
//                 This->ctx->site = NULL;
//             }
//
//             script_globals_release(This->ctx);
//             gc_run(This->ctx);
//
//             /* FALLTHROUGH */
//         case SCRIPTSTATE_UNINITIALIZED:
//             change_state(This, state);
//             break;
//         default:
//             assert(0);
//         }
//
//         change_state(This, state);
//     }else if(state == SCRIPTSTATE_UNINITIALIZED) {
//         if(This->site)
//             IActiveScriptSite_OnStateChange(This->site, state);
//     }else {
//         FIXME("NULL ctx\n");
//     }
//
//     if((state == SCRIPTSTATE_UNINITIALIZED || state == SCRIPTSTATE_CLOSED) && This->thread_data) {
//         release_thread_data(This->thread_data);
//         This->thread_data = NULL;
//     }
//
//     if(This->site) {
//         IActiveScriptSite_Release(This->site);
//         This->site = NULL;
//     }
// }
//
// typedef struct {
//     IServiceProvider IServiceProvider_iface;
//
//     LONG ref;
//
//     IServiceProvider *sp;
// } AXSite;
//
// static inline AXSite *impl_from_IServiceProvider(IServiceProvider *iface)
// {
//     return CONTAINING_RECORD(iface, AXSite, IServiceProvider_iface);
// }
//
// static HRESULT WINAPI AXSite_QueryInterface(IServiceProvider *iface, REFIID riid, void **ppv)
// {
//     AXSite *This = impl_from_IServiceProvider(iface);
//
//     if(IsEqualGUID(&IID_IUnknown, riid)) {
//         TRACE("(%p)->(IID_IUnknown %p)\n", This, ppv);
//         *ppv = &This->IServiceProvider_iface;
//     }else if(IsEqualGUID(&IID_IServiceProvider, riid)) {
//         TRACE("(%p)->(IID_IServiceProvider %p)\n", This, ppv);
//         *ppv = &This->IServiceProvider_iface;
//     }else {
//         TRACE("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//         *ppv = NULL;
//         return E_NOINTERFACE;
//     }
//
//     IUnknown_AddRef((IUnknown*)*ppv);
//     return S_OK;
// }
//
// static ULONG WINAPI AXSite_AddRef(IServiceProvider *iface)
// {
//     AXSite *This = impl_from_IServiceProvider(iface);
//     LONG ref = InterlockedIncrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     return ref;
// }
//
// static ULONG WINAPI AXSite_Release(IServiceProvider *iface)
// {
//     AXSite *This = impl_from_IServiceProvider(iface);
//     LONG ref = InterlockedDecrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     if(!ref)
//     {
//         if(This->sp)
//             IServiceProvider_Release(This->sp);
//
//         free(This);
//     }
//
//     return ref;
// }
//
// static HRESULT WINAPI AXSite_QueryService(IServiceProvider *iface,
//         REFGUID guidService, REFIID riid, void **ppv)
// {
//     AXSite *This = impl_from_IServiceProvider(iface);
//
//     TRACE("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService), debugstr_guid(riid), ppv);
//
//     if(!This->sp)
//         return E_NOINTERFACE;
//
//     return IServiceProvider_QueryService(This->sp, guidService, riid, ppv);
// }
//
// static IServiceProviderVtbl AXSiteVtbl = {
//     AXSite_QueryInterface,
//     AXSite_AddRef,
//     AXSite_Release,
//     AXSite_QueryService
// };
//
// IUnknown *create_ax_site(script_ctx_t *ctx)
// {
//     IServiceProvider *sp = NULL;
//     AXSite *ret;
//     HRESULT hres;
//
//     hres = IActiveScriptSite_QueryInterface(ctx->site, &IID_IServiceProvider, (void**)&sp);
//     if(FAILED(hres)) {
//         TRACE("Could not get IServiceProvider iface: %08lx\n", hres);
//     }
//
//     ret = malloc(sizeof(AXSite));
//     if(!ret) {
//         IServiceProvider_Release(sp);
//         return NULL;
//     }
//
//     ret->IServiceProvider_iface.lpVtbl = &AXSiteVtbl;
//     ret->ref = 1;
//     ret->sp = sp;
//
//     return (IUnknown*)&ret->IServiceProvider_iface;
// }
//
// static inline JScript *impl_from_IActiveScript(IActiveScript *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IActiveScript_iface);
// }
//
// static HRESULT WINAPI JScript_QueryInterface(IActiveScript *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//
//     *ppv = NULL;
//
//     if(IsEqualGUID(riid, &IID_IUnknown)) {
//         TRACE("(%p)->(IID_IUnknown %p)\n", This, ppv);
//         *ppv = &This->IActiveScript_iface;
//     }else if(IsEqualGUID(riid, &IID_IActiveScript)) {
//         TRACE("(%p)->(IID_IActiveScript %p)\n", This, ppv);
//         *ppv = &This->IActiveScript_iface;
//     }else if(IsEqualGUID(riid, &IID_IActiveScriptParse)) {
//         TRACE("(%p)->(IID_IActiveScriptParse %p)\n", This, ppv);
//         *ppv = &This->IActiveScriptParse_iface;
//     }else if(IsEqualGUID(riid, &IID_IActiveScriptParseProcedure)) {
//         TRACE("(%p)->(IID_IActiveScriptParseProcedure %p)\n", This, ppv);
//         *ppv = &This->IActiveScriptParseProcedure2_iface;
//     }else if(IsEqualGUID(riid, &IID_IActiveScriptParseProcedure2)) {
//         TRACE("(%p)->(IID_IActiveScriptParseProcedure2 %p)\n", This, ppv);
//         *ppv = &This->IActiveScriptParseProcedure2_iface;
//     }else if(IsEqualGUID(riid, &IID_IActiveScriptProperty)) {
//         TRACE("(%p)->(IID_IActiveScriptProperty %p)\n", This, ppv);
//         *ppv = &This->IActiveScriptProperty_iface;
//     }else if(IsEqualGUID(riid, &IID_IObjectSafety)) {
//         TRACE("(%p)->(IID_IObjectSafety %p)\n", This, ppv);
//         *ppv = &This->IObjectSafety_iface;
//     }else if(IsEqualGUID(riid, &IID_IVariantChangeType)) {
//         TRACE("(%p)->(IID_IVariantChangeType %p)\n", This, ppv);
//         *ppv = &This->IVariantChangeType_iface;
//     }else if(IsEqualGUID(riid, &IID_IWineJScript)) {
//         TRACE("(%p)->(IID_IWineJScript %p)\n", This, ppv);
//         *ppv = &This->IWineJScript_iface;
//     }
//
//     if(*ppv) {
//         IUnknown_AddRef((IUnknown*)*ppv);
//         return S_OK;
//     }
//
//     FIXME("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI JScript_AddRef(IActiveScript *iface)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     LONG ref = InterlockedIncrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     return ref;
// }
//
// static ULONG WINAPI JScript_Release(IActiveScript *iface)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     LONG ref = InterlockedDecrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", iface, ref);
//
//     if(!ref) {
//         if(This->ctx && This->ctx->state != SCRIPTSTATE_CLOSED)
//             IActiveScript_Close(&This->IActiveScript_iface);
//         if(This->ctx) {
//             This->ctx->active_script = NULL;
//             script_release(This->ctx);
//         }
//         if(This->thread_data)
//             release_thread_data(This->thread_data);
//         free(This);
//         unlock_module();
//     }
//
//     return ref;
// }
//
// static HRESULT WINAPI JScript_SetScriptSite(IActiveScript *iface,
//                                             IActiveScriptSite *pass)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     struct thread_data *thread_data;
//     named_item_t *item;
//     LCID lcid;
//     HRESULT hres;
//
//     TRACE("(%p)->(%p)\n", This, pass);
//
//     if(!pass)
//         return E_POINTER;
//
//     if(This->site)
//         return E_UNEXPECTED;
//
//     if(!(thread_data = get_thread_data()))
//         return E_OUTOFMEMORY;
//
//     if(InterlockedCompareExchangePointer((void**)&This->thread_data, thread_data, NULL)) {
//         release_thread_data(thread_data);
//         return E_UNEXPECTED;
//     }
//
//     if(!This->ctx) {
//         script_ctx_t *ctx = calloc(1, sizeof(script_ctx_t));
//         if(!ctx)
//             return E_OUTOFMEMORY;
//
//         ctx->ref = 1;
//         ctx->state = SCRIPTSTATE_UNINITIALIZED;
//         ctx->active_script = &This->IActiveScript_iface;
//         ctx->safeopt = This->safeopt;
//         ctx->version = This->version;
//         ctx->html_mode = This->html_mode;
//         ctx->acc = jsval_undefined();
//         list_init(&ctx->named_items);
//         heap_pool_init(&ctx->tmp_heap);
//
//         hres = create_jscaller(ctx);
//         if(FAILED(hres)) {
//             free(ctx);
//             return hres;
//         }
//
//         thread_data->ref++;
//         ctx->thread_data = thread_data;
//         ctx->last_match = jsstr_empty();
//
//         This->ctx = ctx;
//     }
//
//     /* Retrieve new dispatches for persistent named items */
//     LIST_FOR_EACH_ENTRY(item, &This->ctx->named_items, named_item_t, entry)
//     {
//         if(!item->disp)
//         {
//             hres = retrieve_named_item_disp(pass, item);
//             if(FAILED(hres)) return hres;
//         }
//
//         /* For some reason, CODEONLY flag is lost in re-initialized scripts */
//         item->flags &= ~SCRIPTITEM_CODEONLY;
//     }
//
//     This->site = pass;
//     IActiveScriptSite_AddRef(This->site);
//
//     hres = IActiveScriptSite_GetLCID(This->site, &lcid);
//     if(hres == S_OK)
//         This->lcid = lcid;
//
//     This->ctx->lcid = This->lcid;
//
//     hres = init_global(This->ctx);
//     if(FAILED(hres))
//         return hres;
//
//     IActiveScriptSite_AddRef(This->site);
//     This->ctx->site = This->site;
//
//     if(This->is_initialized)
//         change_state(This, SCRIPTSTATE_INITIALIZED);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScript_GetScriptSite(IActiveScript *iface, REFIID riid,
//                                             void **ppvObject)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScript_SetScriptState(IActiveScript *iface, SCRIPTSTATE ss)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//
//     TRACE("(%p)->(%d)\n", This, ss);
//
//     if(This->thread_data && This->thread_data->thread_id != GetCurrentThreadId())
//         return E_UNEXPECTED;
//
//     if(ss == SCRIPTSTATE_UNINITIALIZED) {
//         if(This->ctx && This->ctx->state == SCRIPTSTATE_CLOSED)
//             return E_UNEXPECTED;
//
//         decrease_state(This, SCRIPTSTATE_UNINITIALIZED);
//         list_move_tail(&This->queued_code, &This->persistent_code);
//         return S_OK;
//     }
//
//     if(!This->is_initialized || !This->ctx)
//         return E_UNEXPECTED;
//
//     switch(ss) {
//     case SCRIPTSTATE_STARTED:
//     case SCRIPTSTATE_CONNECTED: /* FIXME */
//         if(This->ctx->state == SCRIPTSTATE_UNINITIALIZED || This->ctx->state == SCRIPTSTATE_CLOSED)
//             return E_UNEXPECTED;
//
//         exec_queued_code(This);
//         break;
//     case SCRIPTSTATE_INITIALIZED:
//         FIXME("unimplemented SCRIPTSTATE_INITIALIZED\n");
//         return S_OK;
//     default:
//         FIXME("unimplemented state %d\n", ss);
//         return E_NOTIMPL;
//     }
//
//     change_state(This, ss);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScript_GetScriptState(IActiveScript *iface, SCRIPTSTATE *pssState)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//
//     TRACE("(%p)->(%p)\n", This, pssState);
//
//     if(!pssState)
//         return E_POINTER;
//
//     if(This->thread_data && This->thread_data->thread_id != GetCurrentThreadId())
//         return E_UNEXPECTED;
//
//     *pssState = This->ctx ? This->ctx->state : SCRIPTSTATE_UNINITIALIZED;
//     return S_OK;
// }
//
// static HRESULT WINAPI JScript_Close(IActiveScript *iface)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//
//     TRACE("(%p)->()\n", This);
//
//     if(This->thread_data && This->thread_data->thread_id != GetCurrentThreadId())
//         return E_UNEXPECTED;
//
//     decrease_state(This, SCRIPTSTATE_CLOSED);
//     clear_persistent_code_list(This);
//     release_named_item_list(This);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScript_AddNamedItem(IActiveScript *iface,
//                                            LPCOLESTR pstrName, DWORD dwFlags)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     named_item_t *item;
//     IDispatch *disp = NULL;
//     HRESULT hres;
//
//     TRACE("(%p)->(%s %lx)\n", This, debugstr_w(pstrName), dwFlags);
//
//     if(!This->thread_data || This->thread_data->thread_id != GetCurrentThreadId() || !This->ctx || This->ctx->state == SCRIPTSTATE_CLOSED)
//         return E_UNEXPECTED;
//
//     if(dwFlags & SCRIPTITEM_GLOBALMEMBERS) {
//         IUnknown *unk;
//
//         hres = IActiveScriptSite_GetItemInfo(This->site, pstrName, SCRIPTINFO_IUNKNOWN, &unk, NULL);
//         if(FAILED(hres)) {
//             WARN("GetItemInfo failed: %08lx\n", hres);
//             return hres;
//         }
//
//         hres = IUnknown_QueryInterface(unk, &IID_IDispatch, (void**)&disp);
//         IUnknown_Release(unk);
//         if(FAILED(hres)) {
//             WARN("object does not implement IDispatch\n");
//             return hres;
//         }
//     }
//
//     item = malloc(sizeof(*item));
//     if(!item) {
//         if(disp)
//             IDispatch_Release(disp);
//         return E_OUTOFMEMORY;
//     }
//
//     item->ref = 1;
//     item->disp = disp;
//     item->flags = dwFlags;
//     item->script_obj = NULL;
//     item->name = wcsdup(pstrName);
//     if(!item->name) {
//         if(disp)
//             IDispatch_Release(disp);
//         free(item);
//         return E_OUTOFMEMORY;
//     }
//
//     list_add_tail(&This->ctx->named_items, &item->entry);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScript_AddTypeLib(IActiveScript *iface, REFGUID rguidTypeLib,
//                                          DWORD dwMajor, DWORD dwMinor, DWORD dwFlags)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScript_GetScriptDispatch(IActiveScript *iface, LPCOLESTR pstrItemName,
//                                                 IDispatch **ppdisp)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     jsdisp_t *script_obj;
//
//     TRACE("(%p)->(%s %p)\n", This, debugstr_w(pstrItemName), ppdisp);
//
//     if(!ppdisp)
//         return E_POINTER;
//
//     if(!This->thread_data || This->thread_data->thread_id != GetCurrentThreadId() || !This->ctx->global) {
//         *ppdisp = NULL;
//         return E_UNEXPECTED;
//     }
//
//     script_obj = This->ctx->global;
//     if(pstrItemName) {
//         named_item_t *item = lookup_named_item(This->ctx, pstrItemName, 0);
//         if(!item) return E_INVALIDARG;
//         if(item->script_obj) script_obj = item->script_obj;
//     }
//
//     *ppdisp = to_disp(script_obj);
//     IDispatch_AddRef(*ppdisp);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScript_GetCurrentScriptThreadID(IActiveScript *iface,
//                                                        SCRIPTTHREADID *pstridThread)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScript_GetScriptThreadID(IActiveScript *iface,
//                                                 DWORD dwWin32ThreadId, SCRIPTTHREADID *pstidThread)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScript_GetScriptThreadState(IActiveScript *iface,
//         SCRIPTTHREADID stidThread, SCRIPTTHREADSTATE *pstsState)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScript_InterruptScriptThread(IActiveScript *iface,
//         SCRIPTTHREADID stidThread, const EXCEPINFO *pexcepinfo, DWORD dwFlags)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScript_Clone(IActiveScript *iface, IActiveScript **ppscript)
// {
//     JScript *This = impl_from_IActiveScript(iface);
//     FIXME("(%p)->()\n", This);
//     return E_NOTIMPL;
// }
//
// static const IActiveScriptVtbl JScriptVtbl = {
//     JScript_QueryInterface,
//     JScript_AddRef,
//     JScript_Release,
//     JScript_SetScriptSite,
//     JScript_GetScriptSite,
//     JScript_SetScriptState,
//     JScript_GetScriptState,
//     JScript_Close,
//     JScript_AddNamedItem,
//     JScript_AddTypeLib,
//     JScript_GetScriptDispatch,
//     JScript_GetCurrentScriptThreadID,
//     JScript_GetScriptThreadID,
//     JScript_GetScriptThreadState,
//     JScript_InterruptScriptThread,
//     JScript_Clone
// };
//
// static inline JScript *impl_from_IActiveScriptParse(IActiveScriptParse *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IActiveScriptParse_iface);
// }
//
// static HRESULT WINAPI JScriptParse_QueryInterface(IActiveScriptParse *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IActiveScriptParse(iface);
//     return IActiveScript_QueryInterface(&This->IActiveScript_iface, riid, ppv);
// }
//
// static ULONG WINAPI JScriptParse_AddRef(IActiveScriptParse *iface)
// {
//     JScript *This = impl_from_IActiveScriptParse(iface);
//     return IActiveScript_AddRef(&This->IActiveScript_iface);
// }
//
// static ULONG WINAPI JScriptParse_Release(IActiveScriptParse *iface)
// {
//     JScript *This = impl_from_IActiveScriptParse(iface);
//     return IActiveScript_Release(&This->IActiveScript_iface);
// }
//
// static HRESULT WINAPI JScriptParse_InitNew(IActiveScriptParse *iface)
// {
//     JScript *This = impl_from_IActiveScriptParse(iface);
//
//     TRACE("(%p)\n", This);
//
//     if(This->is_initialized)
//         return E_UNEXPECTED;
//     This->is_initialized = TRUE;
//
//     if(This->site)
//         change_state(This, SCRIPTSTATE_INITIALIZED);
//     return S_OK;
// }
//
// static HRESULT WINAPI JScriptParse_AddScriptlet(IActiveScriptParse *iface,
//         LPCOLESTR pstrDefaultName, LPCOLESTR pstrCode, LPCOLESTR pstrItemName,
//         LPCOLESTR pstrSubItemName, LPCOLESTR pstrEventName, LPCOLESTR pstrDelimiter,
//         CTXARG_T dwSourceContextCookie, ULONG ulStartingLineNumber, DWORD dwFlags,
//         BSTR *pbstrName, EXCEPINFO *pexcepinfo)
// {
//     JScript *This = impl_from_IActiveScriptParse(iface);
//     FIXME("(%p)->(%s %s %s %s %s %s %s %lu %lx %p %p)\n", This, debugstr_w(pstrDefaultName),
//           debugstr_w(pstrCode), debugstr_w(pstrItemName), debugstr_w(pstrSubItemName),
//           debugstr_w(pstrEventName), debugstr_w(pstrDelimiter), wine_dbgstr_longlong(dwSourceContextCookie),
//           ulStartingLineNumber, dwFlags, pbstrName, pexcepinfo);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScriptParse_ParseScriptText(IActiveScriptParse *iface,
//         LPCOLESTR pstrCode, LPCOLESTR pstrItemName, IUnknown *punkContext,
//         LPCOLESTR pstrDelimiter, CTXARG_T dwSourceContextCookie, ULONG ulStartingLine,
//         DWORD dwFlags, VARIANT *pvarResult, EXCEPINFO *pexcepinfo)
// {
//     JScript *This = impl_from_IActiveScriptParse(iface);
//     named_item_t *item = NULL;
//     bytecode_t *code;
//     jsexcept_t ei;
//     HRESULT hres;
//
//     TRACE("(%p)->(%s %s %p %s %s %lu %lx %p %p)\n", This, debugstr_w(pstrCode),
//           debugstr_w(pstrItemName), punkContext, debugstr_w(pstrDelimiter),
//           wine_dbgstr_longlong(dwSourceContextCookie), ulStartingLine, dwFlags, pvarResult, pexcepinfo);
//
//     if(!This->thread_data || This->thread_data->thread_id != GetCurrentThreadId() || This->ctx->state == SCRIPTSTATE_CLOSED)
//         return E_UNEXPECTED;
//
//     if(pstrItemName) {
//         item = lookup_named_item(This->ctx, pstrItemName, 0);
//         if(!item) {
//             WARN("Unknown context %s\n", debugstr_w(pstrItemName));
//             return E_INVALIDARG;
//         }
//         if(!item->script_obj) item = NULL;
//     }
//
//     enter_script(This->ctx, &ei);
//     hres = compile_script(This->ctx, pstrCode, dwSourceContextCookie, ulStartingLine, NULL, pstrDelimiter,
//             (dwFlags & SCRIPTTEXT_ISEXPRESSION) != 0, This->is_encode, item, &code);
//     if(FAILED(hres))
//         return leave_script(This->ctx, hres);
//
//     if(dwFlags & SCRIPTTEXT_ISEXPRESSION) {
//         jsval_t r;
//
//         hres = exec_global_code(This->ctx, code, &r);
//         if(SUCCEEDED(hres)) {
//             if(pvarResult)
//                 hres = jsval_to_variant(r, pvarResult);
//             jsval_release(r);
//         }
//
//         return leave_script(This->ctx, hres);
//     }
//
//     code->is_persistent = (dwFlags & SCRIPTTEXT_ISPERSISTENT) != 0;
//
//     /*
//      * Although pvarResult is not really used without SCRIPTTEXT_ISEXPRESSION flag, if it's not NULL,
//      * script is executed immediately, even if it's not in started state yet.
//      */
//     if(!pvarResult && !is_started(This->ctx)) {
//         list_add_tail(&This->queued_code, &code->entry);
//     }else {
//         hres = exec_global_code(This->ctx, code, NULL);
//         if(code->is_persistent)
//             list_add_tail(&This->persistent_code, &code->entry);
//         else
//             release_bytecode(code);
//     }
//
//     if(FAILED(hres = leave_script(This->ctx, hres)))
//         return hres;
//
//     if(pvarResult)
//         V_VT(pvarResult) = VT_EMPTY;
//     return S_OK;
// }
//
// static const IActiveScriptParseVtbl JScriptParseVtbl = {
//     JScriptParse_QueryInterface,
//     JScriptParse_AddRef,
//     JScriptParse_Release,
//     JScriptParse_InitNew,
//     JScriptParse_AddScriptlet,
//     JScriptParse_ParseScriptText
// };
//
// static inline JScript *impl_from_IActiveScriptParseProcedure2(IActiveScriptParseProcedure2 *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IActiveScriptParseProcedure2_iface);
// }
//
// static HRESULT WINAPI JScriptParseProcedure_QueryInterface(IActiveScriptParseProcedure2 *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IActiveScriptParseProcedure2(iface);
//     return IActiveScript_QueryInterface(&This->IActiveScript_iface, riid, ppv);
// }
//
// static ULONG WINAPI JScriptParseProcedure_AddRef(IActiveScriptParseProcedure2 *iface)
// {
//     JScript *This = impl_from_IActiveScriptParseProcedure2(iface);
//     return IActiveScript_AddRef(&This->IActiveScript_iface);
// }
//
// static ULONG WINAPI JScriptParseProcedure_Release(IActiveScriptParseProcedure2 *iface)
// {
//     JScript *This = impl_from_IActiveScriptParseProcedure2(iface);
//     return IActiveScript_Release(&This->IActiveScript_iface);
// }
//
// static HRESULT WINAPI JScriptParseProcedure_ParseProcedureText(IActiveScriptParseProcedure2 *iface,
//         LPCOLESTR pstrCode, LPCOLESTR pstrFormalParams, LPCOLESTR pstrProcedureName,
//         LPCOLESTR pstrItemName, IUnknown *punkContext, LPCOLESTR pstrDelimiter,
//         CTXARG_T dwSourceContextCookie, ULONG ulStartingLineNumber, DWORD dwFlags, IDispatch **ppdisp)
// {
//     JScript *This = impl_from_IActiveScriptParseProcedure2(iface);
//     named_item_t *item = NULL;
//     bytecode_t *code;
//     jsdisp_t *dispex;
//     jsexcept_t ei;
//     HRESULT hres;
//
//     TRACE("(%p)->(%s %s %s %s %p %s %s %lu %lx %p)\n", This, debugstr_w(pstrCode), debugstr_w(pstrFormalParams),
//           debugstr_w(pstrProcedureName), debugstr_w(pstrItemName), punkContext, debugstr_w(pstrDelimiter),
//           wine_dbgstr_longlong(dwSourceContextCookie), ulStartingLineNumber, dwFlags, ppdisp);
//
//     if(!This->thread_data || This->thread_data->thread_id != GetCurrentThreadId() || This->ctx->state == SCRIPTSTATE_CLOSED)
//         return E_UNEXPECTED;
//
//     if(pstrItemName) {
//         item = lookup_named_item(This->ctx, pstrItemName, 0);
//         if(!item) {
//             WARN("Unknown context %s\n", debugstr_w(pstrItemName));
//             return E_INVALIDARG;
//         }
//         if(!item->script_obj) item = NULL;
//     }
//
//     enter_script(This->ctx, &ei);
//     hres = compile_script(This->ctx, pstrCode, dwSourceContextCookie, ulStartingLineNumber, pstrFormalParams,
//                           pstrDelimiter, FALSE, This->is_encode, item, &code);
//     if(FAILED(hres))
//         return leave_script(This->ctx, hres);
//
//     hres = create_source_function(This->ctx, code, &code->global_code, NULL, &dispex);
//     release_bytecode(code);
//
//     hres = leave_script(This->ctx, hres);
//     if(FAILED(hres))
//         return hres;
//
//     *ppdisp = to_disp(dispex);
//     return S_OK;
// }
//
// static const IActiveScriptParseProcedure2Vtbl JScriptParseProcedureVtbl = {
//     JScriptParseProcedure_QueryInterface,
//     JScriptParseProcedure_AddRef,
//     JScriptParseProcedure_Release,
//     JScriptParseProcedure_ParseProcedureText,
// };
//
// static inline JScript *impl_from_IActiveScriptProperty(IActiveScriptProperty *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IActiveScriptProperty_iface);
// }
//
// static HRESULT WINAPI JScriptProperty_QueryInterface(IActiveScriptProperty *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IActiveScriptProperty(iface);
//     return IActiveScript_QueryInterface(&This->IActiveScript_iface, riid, ppv);
// }
//
// static ULONG WINAPI JScriptProperty_AddRef(IActiveScriptProperty *iface)
// {
//     JScript *This = impl_from_IActiveScriptProperty(iface);
//     return IActiveScript_AddRef(&This->IActiveScript_iface);
// }
//
// static ULONG WINAPI JScriptProperty_Release(IActiveScriptProperty *iface)
// {
//     JScript *This = impl_from_IActiveScriptProperty(iface);
//     return IActiveScript_Release(&This->IActiveScript_iface);
// }
//
// static HRESULT WINAPI JScriptProperty_GetProperty(IActiveScriptProperty *iface, DWORD dwProperty,
//         VARIANT *pvarIndex, VARIANT *pvarValue)
// {
//     JScript *This = impl_from_IActiveScriptProperty(iface);
//     FIXME("(%p)->(%lx %p %p)\n", This, dwProperty, pvarIndex, pvarValue);
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI JScriptProperty_SetProperty(IActiveScriptProperty *iface, DWORD dwProperty,
//         VARIANT *pvarIndex, VARIANT *pvarValue)
// {
//     JScript *This = impl_from_IActiveScriptProperty(iface);
//
//     TRACE("(%p)->(%lx %s %s)\n", This, dwProperty, debugstr_variant(pvarIndex), debugstr_variant(pvarValue));
//
//     if(pvarIndex)
//         FIXME("unsupported pvarIndex\n");
//
//     switch(dwProperty) {
//     case SCRIPTPROP_INVOKEVERSIONING:
//         if(V_VT(pvarValue) != VT_I4 || V_I4(pvarValue) < 0
//            || (V_I4(pvarValue) > 15 && !(V_I4(pvarValue) & SCRIPTLANGUAGEVERSION_HTML))) {
//             WARN("invalid value %s\n", debugstr_variant(pvarValue));
//             return E_INVALIDARG;
//         }
//
//         This->version = V_I4(pvarValue) & 0x1ff;
//         This->html_mode = (V_I4(pvarValue) & SCRIPTLANGUAGEVERSION_HTML) != 0;
//         break;
//     default:
//         FIXME("Unimplemented property %lx\n", dwProperty);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static const IActiveScriptPropertyVtbl JScriptPropertyVtbl = {
//     JScriptProperty_QueryInterface,
//     JScriptProperty_AddRef,
//     JScriptProperty_Release,
//     JScriptProperty_GetProperty,
//     JScriptProperty_SetProperty
// };
//
// static inline JScript *impl_from_IObjectSafety(IObjectSafety *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IObjectSafety_iface);
// }
//
// static HRESULT WINAPI JScriptSafety_QueryInterface(IObjectSafety *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IObjectSafety(iface);
//     return IActiveScript_QueryInterface(&This->IActiveScript_iface, riid, ppv);
// }
//
// static ULONG WINAPI JScriptSafety_AddRef(IObjectSafety *iface)
// {
//     JScript *This = impl_from_IObjectSafety(iface);
//     return IActiveScript_AddRef(&This->IActiveScript_iface);
// }
//
// static ULONG WINAPI JScriptSafety_Release(IObjectSafety *iface)
// {
//     JScript *This = impl_from_IObjectSafety(iface);
//     return IActiveScript_Release(&This->IActiveScript_iface);
// }
//
// #define SUPPORTED_OPTIONS (INTERFACESAFE_FOR_UNTRUSTED_DATA|INTERFACE_USES_DISPEX|INTERFACE_USES_SECURITY_MANAGER)
//
// static HRESULT WINAPI JScriptSafety_GetInterfaceSafetyOptions(IObjectSafety *iface, REFIID riid,
//         DWORD *pdwSupportedOptions, DWORD *pdwEnabledOptions)
// {
//     JScript *This = impl_from_IObjectSafety(iface);
//
//     TRACE("(%p)->(%s %p %p)\n", This, debugstr_guid(riid), pdwSupportedOptions, pdwEnabledOptions);
//
//     if(!pdwSupportedOptions || !pdwEnabledOptions)
//         return E_POINTER;
//
//     *pdwSupportedOptions = SUPPORTED_OPTIONS;
//     *pdwEnabledOptions = This->safeopt;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI JScriptSafety_SetInterfaceSafetyOptions(IObjectSafety *iface, REFIID riid,
//         DWORD dwOptionSetMask, DWORD dwEnabledOptions)
// {
//     JScript *This = impl_from_IObjectSafety(iface);
//
//     TRACE("(%p)->(%s %lx %lx)\n", This, debugstr_guid(riid), dwOptionSetMask, dwEnabledOptions);
//
//     if(dwOptionSetMask & ~SUPPORTED_OPTIONS)
//         return E_FAIL;
//
//     This->safeopt = (dwEnabledOptions & dwOptionSetMask) | (This->safeopt & ~dwOptionSetMask) | INTERFACE_USES_DISPEX;
//     return S_OK;
// }
//
// static const IObjectSafetyVtbl JScriptSafetyVtbl = {
//     JScriptSafety_QueryInterface,
//     JScriptSafety_AddRef,
//     JScriptSafety_Release,
//     JScriptSafety_GetInterfaceSafetyOptions,
//     JScriptSafety_SetInterfaceSafetyOptions
// };
//
// static inline JScript *impl_from_IVariantChangeType(IVariantChangeType *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IVariantChangeType_iface);
// }
//
// static HRESULT WINAPI VariantChangeType_QueryInterface(IVariantChangeType *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IVariantChangeType(iface);
//     return IActiveScript_QueryInterface(&This->IActiveScript_iface, riid, ppv);
// }
//
// static ULONG WINAPI VariantChangeType_AddRef(IVariantChangeType *iface)
// {
//     JScript *This = impl_from_IVariantChangeType(iface);
//     return IActiveScript_AddRef(&This->IActiveScript_iface);
// }
//
// static ULONG WINAPI VariantChangeType_Release(IVariantChangeType *iface)
// {
//     JScript *This = impl_from_IVariantChangeType(iface);
//     return IActiveScript_Release(&This->IActiveScript_iface);
// }
//
// static HRESULT WINAPI VariantChangeType_ChangeType(IVariantChangeType *iface, VARIANT *dst, VARIANT *src, LCID lcid, VARTYPE vt)
// {
//     JScript *This = impl_from_IVariantChangeType(iface);
//     jsexcept_t ei;
//     VARIANT res;
//     HRESULT hres;
//
//     TRACE("(%p)->(%p %s %lx %s)\n", This, dst, debugstr_variant(src), lcid, debugstr_vt(vt));
//
//     if(!This->ctx) {
//         FIXME("Object uninitialized\n");
//         return E_UNEXPECTED;
//     }
//
//     enter_script(This->ctx, &ei);
//     hres = variant_change_type(This->ctx, &res, src, vt);
//     hres = leave_script(This->ctx, hres);
//     if(FAILED(hres))
//         return hres;
//
//     hres = VariantClear(dst);
//     if(FAILED(hres)) {
//         VariantClear(&res);
//         return hres;
//     }
//
//     *dst = res;
//     return S_OK;
// }
//
// static const IVariantChangeTypeVtbl VariantChangeTypeVtbl = {
//     VariantChangeType_QueryInterface,
//     VariantChangeType_AddRef,
//     VariantChangeType_Release,
//     VariantChangeType_ChangeType
// };
//
// static inline JScript *impl_from_IWineJScript(IWineJScript *iface)
// {
//     return CONTAINING_RECORD(iface, JScript, IWineJScript_iface);
// }
//
// static HRESULT WINAPI WineJScript_QueryInterface(IWineJScript *iface, REFIID riid, void **ppv)
// {
//     JScript *This = impl_from_IWineJScript(iface);
//     return IActiveScript_QueryInterface(&This->IActiveScript_iface, riid, ppv);
// }
//
// static ULONG WINAPI WineJScript_AddRef(IWineJScript *iface)
// {
//     JScript *This = impl_from_IWineJScript(iface);
//     return IActiveScript_AddRef(&This->IActiveScript_iface);
// }
//
// static ULONG WINAPI WineJScript_Release(IWineJScript *iface)
// {
//     JScript *This = impl_from_IWineJScript(iface);
//     return IActiveScript_Release(&This->IActiveScript_iface);
// }
//
// static HRESULT WINAPI WineJScript_InitHostObject(IWineJScript *iface, IWineJSDispatchHost *host_obj,
//                                                  IWineJSDispatch *prototype, UINT32 flags, IWineJSDispatch **ret)
// {
//     JScript *This = impl_from_IWineJScript(iface);
//     return init_host_object(This->ctx, host_obj, prototype, flags, ret);
// }
//
// static HRESULT WINAPI WineJScript_InitHostConstructor(IWineJScript *iface, IWineJSDispatchHost *constr,
//                                                       IWineJSDispatch *prototype, IWineJSDispatch **ret)
// {
//     JScript *This = impl_from_IWineJScript(iface);
//     return init_host_constructor(This->ctx, constr, prototype, ret);
// }
//
// static const IWineJScriptVtbl WineJScriptVtbl = {
//     WineJScript_QueryInterface,
//     WineJScript_AddRef,
//     WineJScript_Release,
//     WineJScript_InitHostObject,
//     WineJScript_InitHostConstructor,
// };
//
// HRESULT create_jscript_object(BOOL is_encode, REFIID riid, void **ppv)
// {
//     JScript *ret;
//     HRESULT hres;
//
//     ret = calloc(1, sizeof(*ret));
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     lock_module();
//
//     ret->IActiveScript_iface.lpVtbl = &JScriptVtbl;
//     ret->IActiveScriptParse_iface.lpVtbl = &JScriptParseVtbl;
//     ret->IActiveScriptParseProcedure2_iface.lpVtbl = &JScriptParseProcedureVtbl;
//     ret->IActiveScriptProperty_iface.lpVtbl = &JScriptPropertyVtbl;
//     ret->IObjectSafety_iface.lpVtbl = &JScriptSafetyVtbl;
//     ret->IVariantChangeType_iface.lpVtbl = &VariantChangeTypeVtbl;
//     ret->IWineJScript_iface.lpVtbl = &WineJScriptVtbl;
//     ret->ref = 1;
//     ret->safeopt = INTERFACE_USES_DISPEX;
//     ret->is_encode = is_encode;
//     list_init(&ret->persistent_code);
//     list_init(&ret->queued_code);
//
//     hres = IActiveScript_QueryInterface(&ret->IActiveScript_iface, riid, ppv);
//     IActiveScript_Release(&ret->IActiveScript_iface);
//     return hres;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// VARENUM values, typed VARTYPE (u16) as the Variant fields are. sdk/include/psdk/wtypes.idl:729-776.
// These shadow the prelude's `i32` clang-facts VT_* (a `match` on a u16 can only take u16 patterns).
#[allow(dead_code)] pub const VT_EMPTY: u16 = 0;
#[allow(dead_code)] pub const VT_NULL: u16 = 1;
#[allow(dead_code)] pub const VT_I2: u16 = 2;
#[allow(dead_code)] pub const VT_I4: u16 = 3;
#[allow(dead_code)] pub const VT_R4: u16 = 4;
#[allow(dead_code)] pub const VT_R8: u16 = 5;
#[allow(dead_code)] pub const VT_CY: u16 = 6;
#[allow(dead_code)] pub const VT_DATE: u16 = 7;
#[allow(dead_code)] pub const VT_BSTR: u16 = 8;
#[allow(dead_code)] pub const VT_DISPATCH: u16 = 9;
#[allow(dead_code)] pub const VT_BOOL: u16 = 11;
#[allow(dead_code)] pub const VT_VARIANT: u16 = 12;
#[allow(dead_code)] pub const VT_UNKNOWN: u16 = 13;
#[allow(dead_code)] pub const VT_I1: u16 = 16;
#[allow(dead_code)] pub const VT_UI1: u16 = 17;
#[allow(dead_code)] pub const VT_UI2: u16 = 18;
#[allow(dead_code)] pub const VT_UI4: u16 = 19;
#[allow(dead_code)] pub const VT_UI8: u16 = 21;
#[allow(dead_code)] pub const VT_INT: u16 = 22;
#[allow(dead_code)] pub const VT_ARRAY: u16 = 0x2000;
#[allow(dead_code)] pub const VT_BYREF: u16 = 0x4000;
