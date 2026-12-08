use crate::mshtml::htmlevent::attach_event;
use crate::mshtml::task::clear_task_timer;
use crate::mshtml::htmldoc::create_doc_from_nsdoc;
use crate::mshtml::htmlevent::detach_event;
use crate::mshtml::htmlevent::detach_events;
use crate::mshtml::pluginhost::detach_plugin_host;
use crate::mshtml::dispex::dispex_get_dynid;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlevent::get_event_handler;
use crate::mshtml::task::get_task_target_magic;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::task::remove_target_tasks;
use crate::mshtml::htmlevent::set_event_handler;
use crate::mshtml::task::set_task_timer;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
    static __wine_dbch___default: *mut __wine_debug_channel;
}
extern "system" {
    fn IHTMLEventObj_AddRef(This: *mut IHTMLEventObj) -> u32;
    fn IsEqualGUID(rguid1: *const GUID, rguid2: *const GUID) -> BOOL;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut window_list: list = unsafe {
    list {
        next: &raw const window_list as *mut list,
        prev: &raw const window_list as *mut list,
    }
};

static mut HTMLWindow_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: None,
        invoke: Some(
            HTMLWindow_invoke
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        populate_props: None,
        get_event_target_ptr: Some(
            HTMLWindow_get_event_target_ptr
                as unsafe extern "C" fn(*mut DispatchEx) -> *mut *mut event_target_t,
        ),
        bind_event: Some(
            HTMLWindow_bind_event
                as unsafe extern "C" fn(*mut DispatchEx, ::core::ffi::c_int) -> (),
        ),
    }
};

static mut HTMLWindow_iface_tids: [tid_t; 5] = [
    IHTMLWindow2_tid,
    IHTMLWindow3_tid,
    IHTMLWindow4_tid,
    IHTMLWindow6_tid,
    NULL_tid,
];

static mut HTMLWindow_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLWindow_dispex_vtbl,
        disp_tid: DispHTMLWindow2_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLWindow_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct prompt_arg {
    pub message: BSTR,
    pub dststr: BSTR,
    pub textdata: *mut VARIANT,
}

pub type Pprompt_arg = *mut prompt_arg;

pub const MAX_MESSAGE_LEN: i32 = 2000;

static HTMLWindow2_get_onresize: () = ();

static HTMLPrivateWindow_SetPICSTarget_DBG_FILE: &[u8] = b"htmlwindow.c\0";

unsafe extern "C" fn release_children(mut This: *mut HTMLOuterWindow) {
    let mut child: *mut HTMLOuterWindow = core::ptr::null_mut::<HTMLOuterWindow>();
    while list_empty(core::ptr::addr_of_mut!((*This).children)) == 0 {
        child = (list_tail(core::ptr::addr_of_mut!((*This).children)) as *mut u8)
            .sub(core::mem::offset_of!(HTMLOuterWindow, sibling_entry)) as *mut HTMLOuterWindow;
        list_remove(core::ptr::addr_of_mut!((*child).sibling_entry));
        (*child).parent = core::ptr::null_mut::<HTMLOuterWindow>();
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*child).base.IHTMLWindow2_iface));
    }
}

unsafe extern "C" fn get_location(
    mut This: *mut HTMLInnerWindow,
    mut ret: *mut *mut HTMLLocation,
) -> HRESULT {
    if !(*This).location.is_null() {
        IHTMLLocation_AddRef(core::ptr::addr_of_mut!((*(*This).location).IHTMLLocation_iface));
    } else {
        let mut hres: HRESULT = 0;
        hres = HTMLLocation_Create(This, core::ptr::addr_of_mut!((*This).location));
        if hres < 0 {
            return hres;
        }
    }
    *ret = (*This).location;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_top_window(
    mut window: *mut HTMLOuterWindow,
    mut ret: *mut *mut HTMLOuterWindow,
) {
    let mut iter: *mut HTMLOuterWindow = core::ptr::null_mut();
    iter = window;
    while !(*iter).parent.is_null() {
        iter = (*iter).parent;
    }
    *ret = iter;
}

unsafe extern "C" fn set_window_event(window: *mut HTMLWindow, eid: eventid_t, var: *mut VARIANT) -> HRESULT {
    if (*(*window).inner_window).doc.is_null() {
        DPRINT1!("No document\n");
        return E_FAIL;
    }
    return set_event_handler(core::ptr::addr_of_mut!((*(*window).inner_window).event_target), eid, var);
}

unsafe extern "C" fn get_window_event(
    window: *mut HTMLWindow,
    eid: eventid_t,
    var: *mut VARIANT,
) -> HRESULT {
    if (*(*window).inner_window).doc.is_null() {
        FIXME!("No document\n");
        return E_FAIL;
    }

    return get_event_handler(
        core::ptr::addr_of_mut!((*(*window).inner_window).event_target),
        eid,
        var,
    );
}

unsafe extern "C" fn detach_inner_window(window: *mut HTMLInnerWindow) {
    let outer_window: *mut HTMLOuterWindow = (*window).base.outer_window;
    if !outer_window.is_null()
        && !(*outer_window).doc_obj.is_null()
        && outer_window == (*(*outer_window).doc_obj).basedoc.window
    {
        (*(*window).doc).basedoc.cp_container.forward_container =
            ::core::ptr::null_mut::<ConnectionPointContainer>();
    }
    if !(*window).doc.is_null() {
        detach_events((*window).doc);
        while list_empty(core::ptr::addr_of_mut!((*(*window).doc).plugin_hosts)) == 0 {
            detach_plugin_host(
                (list_head(core::ptr::addr_of_mut!((*(*window).doc).plugin_hosts))
                    as *mut ::core::ffi::c_char)
                    .offset(
                        -(core::ptr::addr_of_mut!((*::core::ptr::null_mut::<PluginHost>()).entry)
                            as ::core::ffi::c_ulonglong as isize),
                    ) as *mut PluginHost,
            );
        }
    }
    abort_window_bindings(window);
    remove_target_tasks((*window).task_magic);
    release_script_hosts(window);
    (*window).base.outer_window = ::core::ptr::null_mut::<HTMLOuterWindow>();
    if !outer_window.is_null() && (*outer_window).base.inner_window == window {
        (*outer_window).base.inner_window = ::core::ptr::null_mut::<HTMLInnerWindow>();
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    }
}

unsafe extern "C" fn impl_from_IHTMLWindow2(
    iface: *mut IHTMLWindow2,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IHTMLWindow2_iface)) as *mut HTMLWindow
}
unsafe extern "system" fn HTMLWindow2_QueryInterface(
    iface: *mut IHTMLWindow2,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatchEx), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IDispatchEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLFramesCollection2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLWindow2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLWindow3), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLWindow4), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow4_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLWindow5), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow5_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLWindow6), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLWindow6_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLPrivateWindow), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLPrivateWindow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IServiceProvider), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_ITravelLogClient), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).ITravelLogClient_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IObjectIdentity), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IObjectIdentity_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(
        core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex),
        riid,
        ppv,
    ) != 0
    {
        assert((*ppv).is_null());
        return E_NOINTERFACE;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!(
            "(%p)->(%s %p)\n",
            This,
            debugstr_mshtml_guid(riid),
            ppv
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLWindow2_AddRef(iface: *mut IHTMLWindow2) -> ULONG {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_ as ULONG;
}

unsafe extern "C" fn release_outer_window(This: *mut HTMLOuterWindow) {
    if !(*This).pending_window.is_null() {
        abort_window_bindings((*This).pending_window);
        (*(*This).pending_window).base.outer_window = core::ptr::null_mut();
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*(*This).pending_window).base.IHTMLWindow2_iface));
    }

    remove_target_tasks((*This).task_magic);
    set_current_mon(This, core::ptr::null_mut(), 0);
    if !(*This).base.inner_window.is_null() {
        detach_inner_window((*This).base.inner_window);
    }
    release_children(This);

    if !(*This).secmgr.is_null() {
        IInternetSecurityManager_Release((*This).secmgr);
    }

    if !(*This).frame_element.is_null() {
        (*(*This).frame_element).content_window = core::ptr::null_mut();
    }

    (*(*This).window_ref).window = core::ptr::null_mut();
    windowref_release((*This).window_ref);

    if !(*This).nswindow.is_null() {
        nsIDOMWindow_Release((*This).nswindow);
    }

    list_remove(core::ptr::addr_of_mut!((*This).entry));
    heap_free(This as *mut core::ffi::c_void);
}

unsafe extern "C" fn release_inner_window(This: *mut HTMLInnerWindow) {
    let mut i: core::ffi::c_uint = 0;

    detach_inner_window(This);

    if !(*This).doc.is_null() {
        (*(*This).doc).window = core::ptr::null_mut::<HTMLInnerWindow>();
        htmldoc_release(core::ptr::addr_of_mut!((*(*This).doc).basedoc));
    }

    release_dispex(core::ptr::addr_of_mut!((*This).event_target.dispex));

    while i < (*This).global_prop_cnt {
        heap_free((*(*This).global_props.offset(i as isize)).name as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    heap_free((*This).global_props as *mut core::ffi::c_void);

    if !(*This).location.is_null() {
        (*(*This).location).window = core::ptr::null_mut::<HTMLInnerWindow>();
        IHTMLLocation_Release(core::ptr::addr_of_mut!((*(*This).location).IHTMLLocation_iface));
    }

    if !(*This).image_factory.is_null() {
        (*(*This).image_factory).window = core::ptr::null_mut::<HTMLInnerWindow>();
        IHTMLImageElementFactory_Release(core::ptr::addr_of_mut!((*(*This).image_factory).IHTMLImageElementFactory_iface));
    }

    if !(*This).option_factory.is_null() {
        (*(*This).option_factory).window = core::ptr::null_mut::<HTMLInnerWindow>();
        IHTMLOptionElementFactory_Release(core::ptr::addr_of_mut!((*(*This).option_factory).IHTMLOptionElementFactory_iface));
    }

    if !(*This).xhr_factory.is_null() {
        (*(*This).xhr_factory).window = core::ptr::null_mut::<HTMLInnerWindow>();
        IHTMLXMLHttpRequestFactory_Release(core::ptr::addr_of_mut!((*(*This).xhr_factory).IHTMLXMLHttpRequestFactory_iface));
    }

    if !(*This).screen.is_null() {
        IHTMLScreen_Release((*This).screen);
    }

    if !(*This).history.is_null() {
        (*(*This).history).window = core::ptr::null_mut::<HTMLInnerWindow>();
        IOmHistory_Release(core::ptr::addr_of_mut!((*(*This).history).IOmHistory_iface));
    }

    if !(*This).session_storage.is_null() {
        IHTMLStorage_Release((*This).session_storage);
    }

    if !(*This).mon.is_null() {
        IMoniker_Release((*This).mon);
    }

    heap_free(This as *mut core::ffi::c_void);
}

unsafe extern "system" fn HTMLWindow2_Release(iface: *mut IHTMLWindow2) -> ULONG {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if ref_0 == 0 {
        if is_outer_window(This) != 0 {
            release_outer_window((*This).outer_window);
        } else {
            release_inner_window((*This).inner_window);
        }
    }
    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLWindow2_GetTypeInfoCount(iface: *mut IHTMLWindow2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLWindow2_GetTypeInfo(iface: *mut IHTMLWindow2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLWindow2_GetIDsOfNames(iface: *mut IHTMLWindow2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLWindow2_Invoke(iface: *mut IHTMLWindow2, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "C" fn get_frame_by_index(This: *mut HTMLOuterWindow, index: UINT32, ret: *mut *mut HTMLOuterWindow) -> HRESULT {
    let mut nsframes: *mut nsIDOMWindowCollection = core::ptr::null_mut();
    let mut nswindow: *mut nsIDOMWindow = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMWindow_GetFrames((*This).nswindow, core::ptr::addr_of_mut!(nsframes));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsres = nsIDOMWindowCollection_GetLength(nsframes, core::ptr::addr_of_mut!(length));
    assert(nsres == NS_OK);

    if index >= length {
        nsIDOMWindowCollection_Release(nsframes);
        return DISP_E_MEMBERNOTFOUND;
    }

    nsres = nsIDOMWindowCollection_Item(nsframes, index, core::ptr::addr_of_mut!(nswindow));
    nsIDOMWindowCollection_Release(nsframes);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    *ret = nswindow_to_window(nswindow);

    nsIDOMWindow_Release(nswindow);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_frame_by_name(
    This: *mut HTMLOuterWindow,
    name: *const WCHAR,
    deep: BOOL,
    ret: *mut *mut HTMLOuterWindow,
) -> HRESULT {
    let mut nsframes: *mut nsIDOMWindowCollection = core::ptr::null_mut();
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut nswindow: *mut nsIDOMWindow = core::ptr::null_mut();
    let mut name_str: nsAString = core::mem::zeroed();
    let mut length: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut nsres: nsresult;
    let mut hres: HRESULT = S_OK;

    nsres = nsIDOMWindow_GetFrames((*This).nswindow, core::ptr::addr_of_mut!(nsframes));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    if nsframes.is_null() {
        WARN!("nsIDOMWindow_GetFrames returned NULL nsframes: %p\n", (*This).nswindow);
        return DISP_E_MEMBERNOTFOUND;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), name);
    nsres = nsIDOMWindowCollection_NamedItem(
        nsframes,
        core::ptr::addr_of_mut!(name_str),
        core::ptr::addr_of_mut!(nswindow),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) {
        nsIDOMWindowCollection_Release(nsframes);
        return E_FAIL;
    }

    if !nswindow.is_null() {
        *ret = nswindow_to_window(nswindow);
        return S_OK;
    }

    nsres = nsIDOMWindowCollection_GetLength(nsframes, core::ptr::addr_of_mut!(length));
    assert!(nsres == NS_OK);

    i = 0;
    'frames: while i < length && window.is_null() {
        let mut window_iter: *mut HTMLOuterWindow = core::ptr::null_mut();
        let mut id: BSTR = core::ptr::null_mut();

        nsres = nsIDOMWindowCollection_Item(nsframes, i, core::ptr::addr_of_mut!(nswindow));
        if NS_FAILED(nsres) {
            hres = E_FAIL;
            break 'frames;
        }

        window_iter = nswindow_to_window(nswindow);

        nsIDOMWindow_Release(nswindow);

        'body: {
            if window_iter.is_null() {
                WARN!("nsIDOMWindow without HTMLOuterWindow: %p\n", nswindow);
                break 'body;
            }

            hres = IHTMLElement_get_id(
                core::ptr::addr_of_mut!((*(*window_iter).frame_element).element.IHTMLElement_iface),
                core::ptr::addr_of_mut!(id),
            );
            if hres < 0 {
                break 'frames;
            }

            if !id.is_null() && strcmpiW(id as *const WCHAR, name) == 0 {
                window = window_iter;
            }

            SysFreeString(id);

            if window.is_null() && deep != 0 {
                get_frame_by_name(
                    window_iter,
                    name,
                    TRUE,
                    core::ptr::addr_of_mut!(window),
                );
            }
        }
        i = i.wrapping_add(1);
    }

    nsIDOMWindowCollection_Release(nsframes);
    if hres < 0 {
        return hres;
    }

    *ret = window;
    return NS_OK;
}

unsafe extern "system" fn HTMLWindow2_item(
    iface: *mut IHTMLWindow2,
    pvarIndex: *mut VARIANT,
    pvarResult: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p %p)\n", This, pvarIndex, pvarResult);

    match V_VT(pvarIndex) {
        VT_I4 => {
            let mut index: i32 = V_I4(pvarIndex);
            TRACE!("Getting index %d\n", index);
            if index < 0 {
                return DISP_E_MEMBERNOTFOUND;
            }
            hres = get_frame_by_index((*This).outer_window, index as UINT32, core::ptr::addr_of_mut!(window));
        }
        VT_UINT => {
            let mut index_0: u32 = V_UINT(pvarIndex);
            TRACE!("Getting index %u\n", index_0);
            hres = get_frame_by_index((*This).outer_window, index_0 as UINT32, core::ptr::addr_of_mut!(window));
        }
        VT_BSTR => {
            let mut str: BSTR = V_BSTR(pvarIndex);
            TRACE!("Getting name %s\n", wine_dbgstr_w(str as *const WCHAR));
            hres = get_frame_by_name(
                (*This).outer_window,
                str as *const WCHAR,
                FALSE,
                core::ptr::addr_of_mut!(window),
            );
        }
        _ => {
            WARN!("Invalid index %s\n", debugstr_variant(pvarIndex));
            return E_INVALIDARG;
        }
    }

    if hres < 0 {
        return hres;
    }
    if window.is_null() {
        return DISP_E_MEMBERNOTFOUND;
    }

    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    (*pvarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*pvarResult).n1.n2.n3.pdispVal = window as *mut IDispatch;
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_length(iface: *mut IHTMLWindow2, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut nscollection: *mut nsIDOMWindowCollection = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMWindow_GetFrames((*(*This).outer_window).nswindow, &mut nscollection);
    if NS_FAILED(nsres) {
        ERR!("GetFrames failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMWindowCollection_GetLength(nscollection, &mut length);
    nsIDOMWindowCollection_Release(nscollection);
    if NS_FAILED(nsres) {
        ERR!("GetLength failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = length as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_frames(iface: *mut IHTMLWindow2, p: *mut *mut IHTMLFramesCollection2) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    /* FIXME: Should return a separate Window object */
    *p = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface) as *mut IHTMLFramesCollection2;
    HTMLWindow2_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_put_defaultStatus(iface: *mut IHTMLWindow2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0" as *const u8 as *const i8,
            b"HTMLWindow2_put_defaultStatus\0" as *const u8 as *const i8,
            508 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_get_defaultStatus(iface: *mut IHTMLWindow2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_put_status(iface: *mut IHTMLWindow2, v: BSTR) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    WARN!("(%p)->(%s)\n", This, debugstr_w(v));

    /*
     * FIXME: Since IE7, setting status is blocked, but still possible in certain circumstances.
     * Ignoring the call should be enough for us.
     */
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_status(iface: *mut IHTMLWindow2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    /* See put_status */
    *p = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_setTimeout(iface: *mut IHTMLWindow2, expression: BSTR, msec: LONG, language: *mut VARIANT, timerID: *mut LONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut expr_var: VARIANT = core::mem::zeroed();

    *V_VT(core::ptr::addr_of_mut!(expr_var)) = VT_BSTR;
    *V_BSTR(core::ptr::addr_of_mut!(expr_var)) = expression;

    return IHTMLWindow3_setTimeout(core::ptr::addr_of_mut!((*This).IHTMLWindow3_iface), core::ptr::addr_of_mut!(expr_var), msec, language, timerID);
}

unsafe extern "system" fn HTMLWindow2_clearTimeout(
    iface: *mut IHTMLWindow2,
    timerID: LONG,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    return clear_task_timer((*This).inner_window, FALSE, timerID as DWORD);
}

unsafe extern "system" fn HTMLWindow2_alert(iface: *mut IHTMLWindow2, message: BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut title: [WCHAR; 100] = [0; 100];
    let mut msg: *mut WCHAR = message as *mut WCHAR;
    let mut len: DWORD = 0;

    if LoadStringW(
        get_shdoclc(),
        IDS_MESSAGE_BOX_TITLE as u32,
        core::ptr::addr_of_mut!(title) as *mut WCHAR,
        ((core::mem::size_of::<[WCHAR; 100]>()) / (core::mem::size_of::<WCHAR>())) as i32,
    ) == 0 {
        WARN!("Could not load message box title: %d\n", GetLastError());
        return S_OK;
    }

    len = SysStringLen(message) as DWORD;
    if len > MAX_MESSAGE_LEN as DWORD {
        msg = heap_alloc(
            ((MAX_MESSAGE_LEN + 1) as usize)
                * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        if msg.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            msg as *mut core::ffi::c_void,
            message as *const core::ffi::c_void,
            (MAX_MESSAGE_LEN as usize) * core::mem::size_of::<WCHAR>(),
        );
        *msg.offset(MAX_MESSAGE_LEN as isize) = 0 as WCHAR;
    }

    MessageBoxW(
        (*(*(*This).outer_window).doc_obj).hwnd,
        msg as LPCWSTR,
        core::ptr::addr_of_mut!(title) as *mut WCHAR as LPCWSTR,
        MB_ICONWARNING as u32,
    );
    if msg != message {
        heap_free(msg as *mut core::ffi::c_void);
    }
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_confirm(
    iface: *mut IHTMLWindow2,
    message: BSTR,
    confirmed: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut wszTitle: [WCHAR; 100] = [0; 100];

    if confirmed.is_null() {
        return E_INVALIDARG;
    }

    if LoadStringW(
        get_shdoclc(),
        IDS_MESSAGE_BOX_TITLE as UINT,
        core::ptr::addr_of_mut!(wszTitle) as LPWSTR,
        (core::mem::size_of::<[WCHAR; 100]>()
            / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
    ) == 0
    {
        WARN!(
            "Could not load message box title: %d\n",
            GetLastError()
        );
        *confirmed = VARIANT_TRUE;
        return S_OK;
    }

    if MessageBoxW(
        (*(*(*This).outer_window).doc_obj).hwnd,
        message as LPCWSTR,
        core::ptr::addr_of_mut!(wszTitle) as LPCWSTR,
        (MB_OKCANCEL | MB_ICONQUESTION) as UINT,
    ) == IDOK
    {
        *confirmed = VARIANT_TRUE;
    } else {
        *confirmed = VARIANT_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn prompt_dlgproc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> INT_PTR {
    match msg {
        WM_INITDIALOG => {
            let mut arg: *mut prompt_arg = lparam as *mut prompt_arg;
            let mut wszTitle: [WCHAR; 100] = [0; 100];

            if LoadStringW(
                get_shdoclc(),
                IDS_MESSAGE_BOX_TITLE as UINT,
                core::ptr::addr_of_mut!(wszTitle) as LPWSTR,
                (core::mem::size_of::<[WCHAR; 100]>()
                    / core::mem::size_of::<WCHAR>()) as i32,
            ) == 0
            {
                WARN!("Could not load message box title: %d\n", GetLastError());
                EndDialog(hwnd, wparam as INT_PTR);
                return FALSE as INT_PTR;
            }

            SetWindowLongPtrW(hwnd, DWLP_USER, lparam as LONG_PTR);
            SetWindowTextW(hwnd, core::ptr::addr_of_mut!(wszTitle) as *mut WCHAR as LPCWSTR);
            SetWindowTextW(
                GetDlgItem(hwnd, ID_PROMPT_PROMPT),
                (*arg).message as LPCWSTR,
            );
            SetWindowTextW(
                GetDlgItem(hwnd, ID_PROMPT_EDIT),
                (*arg).dststr as LPCWSTR,
            );
            return FALSE as INT_PTR;
        }
        WM_COMMAND => {
            match wparam {
                x if x == MAKEWPARAM(IDCANCEL, BN_CLICKED) => {
                    EndDialog(hwnd, wparam as INT_PTR);
                    return TRUE as INT_PTR;
                }
                x if x == MAKEWPARAM(IDOK, BN_CLICKED) => {
                    let mut arg: *mut prompt_arg =
                        GetWindowLongPtrW(hwnd, DWLP_USER) as *mut prompt_arg;
                    let mut hwndPrompt: HWND = GetDlgItem(hwnd, ID_PROMPT_EDIT);
                    let mut len: INT = GetWindowTextLengthW(hwndPrompt) as INT;

                    if (*arg).textdata.is_null() {
                        EndDialog(hwnd, wparam as INT_PTR);
                        return TRUE as INT_PTR;
                    }

                    (*(*arg).textdata).n1.n2.vt = VT_BSTR as VARTYPE;
                    if len == 0 && (*arg).dststr.is_null() {
                        (*(*arg).textdata).n1.n2.n3.bstrVal = core::ptr::null_mut();
                    } else {
                        (*(*arg).textdata).n1.n2.n3.bstrVal =
                            SysAllocStringLen(core::ptr::null(), len as UINT);
                        GetWindowTextW(
                            hwndPrompt,
                            (*(*arg).textdata).n1.n2.n3.bstrVal as LPWSTR,
                            len + 1,
                        );
                    }
                    EndDialog(hwnd, wparam as INT_PTR);
                    return TRUE as INT_PTR;
                }
                _ => {}
            }
            return FALSE as INT_PTR;
        }
        WM_CLOSE => {
            EndDialog(hwnd, IDCANCEL as INT_PTR);
            return TRUE as INT_PTR;
        }
        _ => {
            return FALSE as INT_PTR;
        }
    }
}
unsafe extern "system" fn HTMLWindow2_prompt(
    mut iface: *mut IHTMLWindow2,
    mut message: BSTR,
    mut dststr: BSTR,
    mut textdata: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut arg: prompt_arg = prompt_arg {
        message: ::core::ptr::null_mut::<OLECHAR>(),
        dststr: ::core::ptr::null_mut::<OLECHAR>(),
        textdata: ::core::ptr::null_mut::<VARIANT>(),
    };
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_prompt\0" as *const u8 as *const ::core::ffi::c_char,
            698 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(message as *const WCHAR),
            debugstr_w(dststr as *const WCHAR),
            textdata,
        );
    }
    if !textdata.is_null() {
        (*textdata).n1.n2.vt = VT_NULL as VARTYPE;
    }
    arg.message = message;
    arg.dststr = dststr;
    arg.textdata = textdata;
    DialogBoxParamW(
        hInst,
        MAKEINTRESOURCEW(ID_PROMPT_DIALOG) as LPCWSTR,
        (*(*(*This).outer_window).doc_obj).hwnd,
        Some(prompt_dlgproc as unsafe extern "C" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
        core::ptr::addr_of_mut!(arg) as LPARAM,
    );
    return S_OK;
}
unsafe extern "system" fn HTMLWindow2_get_Image(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLImageElementFactory,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).image_factory.is_null() {
        let mut hres: HRESULT = 0;

        hres = HTMLImageElementFactory_Create(window, core::ptr::addr_of_mut!((*window).image_factory));
        if hres < 0 {
            return hres;
        }
    }

    *p = core::ptr::addr_of_mut!((*(*window).image_factory).IHTMLImageElementFactory_iface);
    IHTMLImageElementFactory_AddRef(*p);

    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_location(iface: *mut IHTMLWindow2, p: *mut *mut IHTMLLocation) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut location: *mut HTMLLocation = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_location((*This).inner_window, core::ptr::addr_of_mut!(location));
    if hres < 0 {
        return hres;
    }

    *p = core::ptr::addr_of_mut!((*location).IHTMLLocation_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_history(iface: *mut IHTMLWindow2, p: *mut *mut IOmHistory) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).history.is_null() {
        let mut hres: HRESULT;

        hres = create_history(window, core::ptr::addr_of_mut!((*window).history));
        if hres < 0 {
            return hres;
        }
    }

    IOmHistory_AddRef(core::ptr::addr_of_mut!((*(*window).history).IOmHistory_iface));
    *p = core::ptr::addr_of_mut!((*(*window).history).IOmHistory_iface);
    return S_OK;
}

unsafe extern "C" fn notify_webbrowser_close(
    mut window: *mut HTMLOuterWindow,
    mut doc: *mut HTMLDocumentObj,
) -> BOOL {
    let mut cp_container: *mut IConnectionPointContainer =
        ::core::ptr::null_mut::<IConnectionPointContainer>();
    let mut cancel: VARIANT_BOOL = VARIANT_FALSE;
    let mut enum_conn: *mut IEnumConnections = ::core::ptr::null_mut::<IEnumConnections>();
    let mut args: [VARIANT; 2] = core::mem::zeroed();
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: &raw mut args as *mut VARIANT,
        rgdispidNamedArgs: ::core::ptr::null_mut::<DISPID>(),
        cArgs: 2,
        cNamedArgs: 0,
    };
    let mut conn_data: CONNECTDATA = core::mem::zeroed();
    let mut cp: *mut IConnectionPoint = ::core::ptr::null_mut::<IConnectionPoint>();
    let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut fetched: ULONG = 0;
    let mut hres: HRESULT = 0;

    if (*doc).webbrowser.is_null() {
        return TRUE;
    }

    hres = IUnknown_QueryInterface(
        (*doc).webbrowser,
        &raw const IID_IConnectionPointContainer,
        &raw mut cp_container as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return TRUE;
    }

    hres = IConnectionPointContainer_FindConnectionPoint(
        cp_container,
        &raw const DIID_DWebBrowserEvents2,
        &raw mut cp,
    );
    IConnectionPointContainer_Release(cp_container);
    if hres < 0 {
        return TRUE;
    }

    hres = IConnectionPoint_EnumConnections(cp, &raw mut enum_conn);
    IConnectionPoint_Release(cp);
    if hres < 0 {
        return TRUE;
    }

    while cancel == 0 {
        conn_data.pUnk = ::core::ptr::null_mut::<IUnknown>();
        conn_data.dwCookie = 0;
        fetched = 0;
        hres = IEnumConnections_Next(
            enum_conn,
            1,
            &raw mut conn_data,
            &raw mut fetched,
        );
        if hres != S_OK {
            break;
        }

        hres = IUnknown_QueryInterface(
            conn_data.pUnk,
            &raw const IID_IDispatch,
            &raw mut disp as *mut *mut ::core::ffi::c_void,
        );
        IUnknown_Release(conn_data.pUnk);
        if hres < 0 {
            continue;
        }

        (*(&raw mut args as *mut VARIANT)).n1.n2.vt =
            (VT_BYREF | VT_BOOL) as VARTYPE;
        (*(&raw mut args as *mut VARIANT)).n1.n2.n3.pboolVal = &raw mut cancel;
        (*(&raw mut args as *mut VARIANT).offset(1 as isize))
            .n1
            .n2
            .vt = VT_BOOL as VARTYPE;
        (*(&raw mut args as *mut VARIANT).offset(1 as isize))
            .n1
            .n2
            .n3
            .boolVal = (if !(*window).parent.is_null() {
            VARIANT_TRUE
        } else {
            VARIANT_FALSE
        }) as VARIANT_BOOL;

        hres = IDispatch_Invoke(
            disp,
            DISPID_WINDOWCLOSING,
            &raw const IID_NULL,
            0 as LCID,
            DISPATCH_METHOD as WORD,
            &raw mut dp,
            ::core::ptr::null_mut::<VARIANT>(),
            ::core::ptr::null_mut::<EXCEPINFO>(),
            ::core::ptr::null_mut::<UINT>(),
        );
        IDispatch_Release(disp);
        if hres < 0 {
            cancel = VARIANT_FALSE;
        }
    }

    IEnumConnections_Release(enum_conn);
    return (cancel == 0) as BOOL;
}

unsafe extern "system" fn HTMLWindow2_close(iface: *mut IHTMLWindow2) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let window: *mut HTMLOuterWindow = (*This).outer_window;

    TRACE!("(%p)\n", This);

    if (*window).doc_obj.is_null() {
        FIXME!("No document object\n");
        return E_FAIL;
    }

    if notify_webbrowser_close(window, (*window).doc_obj) == 0 {
        return S_OK;
    }

    FIXME!("default action not implemented\n");
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_put_opener(iface: *mut IHTMLWindow2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow2_get_opener(iface: *mut IHTMLWindow2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_opener\0" as *const u8 as *const ::core::ffi::c_char,
            855 as ::core::ffi::c_int,
            b"(%p)->(%p) returning empty\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    *V_VT(p) = VT_EMPTY as VARTYPE;
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_navigator(iface: *mut IHTMLWindow2, p: *mut *mut IOmNavigator) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    *p = OmNavigator_Create();
    return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn HTMLWindow2_put_name(iface: *mut IHTMLWindow2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), v as *const PRUnichar);
    nsres = nsIDOMWindow_SetName((*(*This).outer_window).nswindow, core::ptr::addr_of_mut!(name_str));
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) {
        ERR!("SetName failed: %08x\n", nsres);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLWindow2_get_name(mut iface: *mut IHTMLWindow2, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_name\0" as *const u8 as *const ::core::ffi::c_char,
            894 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut name_str, ::core::ptr::null::<PRUnichar>());
    nsres = nsIDOMWindow_GetName((*(*This).outer_window).nswindow, &raw mut name_str);
    return return_nsstr(nsres, &raw mut name_str, p);
}
unsafe extern "system" fn HTMLWindow2_get_parent(
    mut iface: *mut IHTMLWindow2,
    mut p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut window: *mut HTMLOuterWindow = (*This).outer_window;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_parent\0" as *const u8 as *const ::core::ffi::c_char,
            906 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*window).parent.is_null() {
        return IHTMLWindow2_get_self(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), p);
    }
    *p = core::ptr::addr_of_mut!((*(*window).parent).base.IHTMLWindow2_iface);
    IHTMLWindow2_AddRef(*p);
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_open(
    iface: *mut IHTMLWindow2,
    url: BSTR,
    name: BSTR,
    features: BSTR,
    replace: VARIANT_BOOL,
    pomWindowResult: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let window: *mut HTMLOuterWindow = (*This).outer_window;
    let mut new_window_mgr: *mut INewWindowManager = core::ptr::null_mut();
    let mut uri_str: BSTR = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    static _selfW: [u16; 6] = [0x005Fu16, 0x0073, 0x0065, 0x006C, 0x0066, 0x0000];

    if (*window).doc_obj.is_null() || (*window).uri_nofrag.is_null() {
        return E_UNEXPECTED;
    }

    if !name.is_null() && *name == '_' as WCHAR {
        if strcmpW(name, core::ptr::addr_of!(_selfW) as *const WCHAR) == 0 {
            if (!features.is_null() && *features != 0) || replace != 0 {
                FIXME!("Unsupported arguments for _self target\n");
            }

            hres = IHTMLWindow2_navigate(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), url);
            if hres < 0 {
                return hres;
            }

            if !pomWindowResult.is_null() {
                FIXME!("Returning this window for _self target\n");
                *pomWindowResult = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface);
                IHTMLWindow2_AddRef(*pomWindowResult);
            }

            return S_OK;
        }

        FIXME!("Unsupported name %s\n", debugstr_w(name as *const WCHAR));
        return E_NOTIMPL;
    }

    hres = do_query_service(
        (*(*window).doc_obj).client as *mut IUnknown,
        core::ptr::addr_of!(SID_SNewWindowManager),
        core::ptr::addr_of!(IID_INewWindowManager),
        core::ptr::addr_of_mut!(new_window_mgr) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        FIXME!("No INewWindowManager\n");
        return E_NOTIMPL;
    }

    hres = IUri_GetDisplayUri((*window).uri_nofrag, core::ptr::addr_of_mut!(uri_str));
    if hres >= 0 {
        hres = INewWindowManager_EvaluateNewWindow(
            new_window_mgr,
            url as LPCWSTR,
            name as LPCWSTR,
            uri_str as LPCWSTR,
            features as LPCWSTR,
            (replace != 0) as BOOL,
            (if (*(*window).doc_obj).has_popup != 0 {
                0
            } else {
                NWMF_FIRST
            }) as DWORD,
            0,
        );
        (*(*window).doc_obj).has_popup = TRUE;
        SysFreeString(uri_str);
    }
    INewWindowManager_Release(new_window_mgr);
    if hres < 0 {
        *pomWindowResult = core::ptr::null_mut();
        return S_OK;
    }

    hres = create_relative_uri(window, url, core::ptr::addr_of_mut!(uri));
    if hres < 0 {
        return hres;
    }

    hres = navigate_new_window(window, uri, name, core::ptr::null_mut(), pomWindowResult);
    IUri_Release(uri);
    return hres;
}

unsafe extern "system" fn HTMLWindow2_get_self(iface: *mut IHTMLWindow2, p: *mut *mut IHTMLWindow2) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    /* FIXME: We should return kind of proxy window here. */
    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
    *p = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_top(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_top\0" as *const u8 as *const ::core::ffi::c_char,
            1002 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut top: *mut HTMLOuterWindow = core::ptr::null_mut();

    get_top_window((*This).outer_window, core::ptr::addr_of_mut!(top));
    *p = core::ptr::addr_of_mut!((*top).base.IHTMLWindow2_iface);
    IHTMLWindow2_AddRef(*p);

    return S_OK;
}
unsafe extern "system" fn HTMLWindow2_get_window(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    /* FIXME: We should return kind of proxy window here. */
    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
    *p = core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_navigate(iface: *mut IHTMLWindow2, url: BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return navigate_url(
        (*This).outer_window,
        url as *const u16,
        (*(*This).outer_window).uri,
        BINDING_NAVIGATED as DWORD,
    );
}

unsafe extern "system" fn HTMLWindow2_put_onfocus(iface: *mut IHTMLWindow2, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    return set_window_event(This, EVENTID_FOCUS, &raw mut v);
}

unsafe extern "system" fn HTMLWindow2_get_onfocus(
    mut iface: *mut IHTMLWindow2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow2_get_onfocus\0" as *const u8 as *const i8,
            1045 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_FOCUS, p);
}
unsafe extern "system" fn HTMLWindow2_put_onblur(
    mut iface: *mut IHTMLWindow2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onblur\0" as *const u8 as *const ::core::ffi::c_char,
            1054 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_window_event(This, EVENTID_BLUR, &raw mut v);
}

unsafe extern "system" fn HTMLWindow2_get_onblur(
    mut iface: *mut IHTMLWindow2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_onblur\0" as *const u8 as *const ::core::ffi::c_char,
            1063 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_BLUR, p);
}

unsafe extern "system" fn HTMLWindow2_put_onload(iface: *mut IHTMLWindow2, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onload\0" as *const u8 as *const ::core::ffi::c_char,
            1072 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_window_event(This, EVENTID_LOAD, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLWindow2_get_onload(
    mut iface: *mut IHTMLWindow2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow2_get_onload\0" as *const u8 as *const i8,
            1081 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_LOAD, p);
}

unsafe extern "system" fn HTMLWindow2_put_onbeforeunload(
    mut iface: *mut IHTMLWindow2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onbeforeunload\0" as *const u8 as *const ::core::ffi::c_char,
            1090 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_window_event(This, EVENTID_BEFOREUNLOAD, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLWindow2_get_onbeforeunload(iface: *mut IHTMLWindow2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return get_window_event(This, EVENTID_BEFOREUNLOAD, p);
}

unsafe extern "system" fn HTMLWindow2_put_onunload(iface: *mut IHTMLWindow2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onunload\0" as *const u8 as *const ::core::ffi::c_char,
            1107 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_get_onunload(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_put_onhelp(iface: *mut IHTMLWindow2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onhelp\0" as *const u8 as *const ::core::ffi::c_char,
            1122 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_window_event(This, EVENTID_HELP, &raw mut v);
}

unsafe extern "system" fn HTMLWindow2_get_onhelp(iface: *mut IHTMLWindow2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow2_get_onhelp\0" as *const u8 as *const i8,
            1131 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_HELP, p);
}
unsafe extern "system" fn HTMLWindow2_put_onerror(
    mut iface: *mut IHTMLWindow2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow2_put_onerror\0" as *const u8 as *const i8,
            1140 as i32,
            b"(%p)->(%s) semi-stub\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_window_event(This, EVENTID_ERROR, &raw mut v);
}

unsafe extern "system" fn HTMLWindow2_get_onerror(
    mut iface: *mut IHTMLWindow2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_onerror\0" as *const u8 as *const ::core::ffi::c_char,
            1149 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_ERROR, p);
}

unsafe extern "system" fn HTMLWindow2_put_onresize(
    mut iface: *mut IHTMLWindow2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onresize\0" as *const u8 as *const ::core::ffi::c_char,
            1158 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_window_event(This, EVENTID_RESIZE, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLWindow2_get_onresize(iface: *mut IHTMLWindow2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLWindow2_get_onresize\0" as *const u8 as *const core::ffi::c_char,
            1167 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_RESIZE, p);
}

unsafe extern "system" fn HTMLWindow2_put_onscroll(
    mut iface: *mut IHTMLWindow2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_onscroll\0" as *const u8 as *const ::core::ffi::c_char,
            1176 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_window_event(This, EVENTID_SCROLL, &raw mut v);
}

unsafe extern "system" fn HTMLWindow2_get_onscroll(iface: *mut IHTMLWindow2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0" as *const u8 as *const i8,
            b"HTMLWindow2_get_onscroll\0" as *const u8 as *const i8,
            1185 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_window_event(This, EVENTID_SCROLL, p);
}

unsafe extern "system" fn HTMLWindow2_get_document(iface: *mut IHTMLWindow2, p: *mut *mut IHTMLDocument2) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    if !(*(*This).inner_window).doc.is_null() {
        *p = core::ptr::addr_of_mut!((*(*(*This).inner_window).doc).basedoc.IHTMLDocument2_iface);
        IHTMLDocument2_AddRef(*p);
    } else {
        *p = core::ptr::null_mut();
    }

    return S_OK;
}
unsafe extern "system" fn HTMLWindow2_get_event(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLEventObj,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;
    if (*core::ptr::addr_of_mut!(__wine_dbch___default)).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_event\0" as *const u8 as *const ::core::ffi::c_char,
            1212 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if !(*window).event.is_null() {
        IHTMLEventObj_AddRef((*window).event);
    }
    *p = (*window).event;
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get__newEnum(iface: *mut IHTMLWindow2, p: *mut *mut IUnknown) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_showModalDialog(
    iface: *mut IHTMLWindow2,
    dialog: BSTR,
    varArgIn: *mut VARIANT,
    varOptions: *mut VARIANT,
    varArgOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0".as_ptr() as *const i8,
            b"HTMLWindow2_showModalDialog\0".as_ptr() as *const i8,
            1231i32,
            b"(%p)->(%s %p %p %p)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(dialog as *const WCHAR),
            varArgIn,
            varOptions,
            varArgOut,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_showHelp(
    iface: *mut IHTMLWindow2,
    helpURL: BSTR,
    helpArg: VARIANT,
    features: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_get_screen(iface: *mut IHTMLWindow2, p: *mut *mut IHTMLScreen) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).screen.is_null() {
        let mut hres: HRESULT;

        hres = HTMLScreen_Create(core::ptr::addr_of_mut!((*window).screen));
        if hres < 0 {
            return hres;
        }
    }

    *p = (*window).screen;
    IHTMLScreen_AddRef((*window).screen);
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_Option(iface: *mut IHTMLWindow2, p: *mut *mut IHTMLOptionElementFactory) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).option_factory.is_null() {
        let mut hres: HRESULT = 0;

        hres = HTMLOptionElementFactory_Create(window, core::ptr::addr_of_mut!((*window).option_factory));
        if hres < 0 {
            return hres;
        }
    }

    *p = core::ptr::addr_of_mut!((*(*window).option_factory).IHTMLOptionElementFactory_iface);
    IHTMLOptionElementFactory_AddRef(*p);

    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_focus(iface: *mut IHTMLWindow2) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_focus\0" as *const u8 as *const ::core::ffi::c_char,
            1288 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if !(*(*This).outer_window).doc_obj.is_null() {
        SetFocus((*(*(*This).outer_window).doc_obj).hwnd);
    }
    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_closed(iface: *mut IHTMLWindow2, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_get_closed\0" as *const u8 as *const ::core::ffi::c_char,
            1298 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_blur(iface: *mut IHTMLWindow2) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_blur\0" as *const u8 as *const ::core::ffi::c_char,
            1305 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow2_scroll(iface: *mut IHTMLWindow2, x: LONG, y: LONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMWindow_Scroll((*(*This).outer_window).nswindow, x, y);
    if NS_FAILED(nsres) {
        ERR!("ScrollBy failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_get_clientInformation(iface: *mut IHTMLWindow2, p: *mut *mut IOmNavigator) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_setInterval(
    iface: *mut IHTMLWindow2,
    expression: BSTR,
    msec: LONG,
    language: *mut VARIANT,
    timerID: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut expr: VARIANT = core::mem::zeroed();

    (*core::ptr::addr_of_mut!(expr)).n1.n2.vt = VT_BSTR as VARTYPE;
    (*core::ptr::addr_of_mut!(expr)).n1.n2.n3.bstrVal = expression;
    return IHTMLWindow3_setInterval(
        core::ptr::addr_of_mut!((*This).IHTMLWindow3_iface),
        core::ptr::addr_of_mut!(expr),
        msec,
        language,
        timerID,
    );
}

unsafe extern "system" fn HTMLWindow2_clearInterval(iface: *mut IHTMLWindow2, timerID: LONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return clear_task_timer((*This).inner_window, TRUE, timerID as DWORD);
}
unsafe extern "system" fn HTMLWindow2_put_offscreenBuffering(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_put_offscreenBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            1357 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_get_offscreenBuffering(iface: *mut IHTMLWindow2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_execScript(
    iface: *mut IHTMLWindow2,
    scode: BSTR,
    language: BSTR,
    pvarRet: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    return exec_script((*This).inner_window, scode, language, pvarRet);
}
unsafe extern "system" fn HTMLWindow2_toString(iface: *mut IHTMLWindow2, String: *mut BSTR) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    static objectW: [u16; 9] = [0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x005D, 0x0000];

    if String.is_null() {
        return E_INVALIDARG;
    }

    *String = SysAllocString(core::ptr::addr_of!(objectW) as *const OLECHAR);
    return if !(*String).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn HTMLWindow2_scrollBy(iface: *mut IHTMLWindow2, x: LONG, y: LONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMWindow_ScrollBy((*(*This).outer_window).nswindow, x, y);
    if NS_FAILED(nsres) {
        ERR!("ScrollBy failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_scrollTo(iface: *mut IHTMLWindow2, x: LONG, y: LONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMWindow_ScrollTo((*(*This).outer_window).nswindow, x, y);
    if NS_FAILED(nsres) {
        ERR!("ScrollTo failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLWindow2_moveTo(iface: *mut IHTMLWindow2, x: LONG, y: LONG) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow2_moveTo\0" as *const u8 as *const i8,
            1424i32,
            b"(%p)->(%d %d)\n\0" as *const u8 as *const i8,
            This,
            x,
            y,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_moveBy(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow2_moveBy\0" as *const u8 as *const ::core::ffi::c_char,
            1431 as ::core::ffi::c_int,
            b"(%p)->(%d %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            x,
            y,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow2_resizeTo(iface: *mut IHTMLWindow2, x: LONG, y: LONG) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow2_resizeTo\0" as *const u8 as *const i8,
            1438i32,
            b"(%p)->(%d %d)\n\0" as *const u8 as *const i8,
            This,
            x,
            y,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_resizeBy(iface: *mut IHTMLWindow2, x: LONG, y: LONG) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);
    DPRINT1!("(%p)->(%d %d)\n", This, x, y);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow2_get_external(iface: *mut IHTMLWindow2, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow2(iface);

    *p = core::ptr::null_mut();

    if (*(*(*This).outer_window).doc_obj).hostui.is_null() {
        return S_OK;
    }

    return IDocHostUIHandler_GetExternal((*(*(*This).outer_window).doc_obj).hostui, p);
}

unsafe extern "C" fn impl_from_IHTMLWindow3(
    iface: *mut IHTMLWindow3,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IHTMLWindow3_iface)) as *mut HTMLWindow
}
unsafe extern "system" fn HTMLWindow3_QueryInterface(iface: *mut IHTMLWindow3, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn HTMLWindow3_AddRef(iface: *mut IHTMLWindow3) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}

unsafe extern "system" fn HTMLWindow3_Release(iface: *mut IHTMLWindow3) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindow3_GetTypeInfoCount(iface: *mut IHTMLWindow3, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLWindow3_GetTypeInfo(iface: *mut IHTMLWindow3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLWindow3_GetIDsOfNames(
    iface: *mut IHTMLWindow3,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLWindow3_Invoke(
    iface: *mut IHTMLWindow3,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}
unsafe extern "system" fn HTMLWindow3_get_screenLeft(
    mut iface: *mut IHTMLWindow3,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMWindow_GetScreenX((*(*This).outer_window).nswindow, p);
    if NS_FAILED(nsres) {
        ERR!("GetScreenX failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLWindow3_get_screenTop(iface: *mut IHTMLWindow3, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    let mut nsres: nsresult;

    TRACE!("(%p)->(%p)\n", This, p);

    nsres = nsIDOMWindow_GetScreenY((*(*This).outer_window).nswindow, p);
    if NS_FAILED(nsres) {
        ERR!("GetScreenY failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLWindow3_attachEvent(iface: *mut IHTMLWindow3, event: BSTR, pDisp: *mut IDispatch, pfResult: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).doc.is_null() {
        return E_FAIL;
    }

    return attach_event(&raw mut (*window).event_target, event, pDisp, pfResult);
}

unsafe extern "system" fn HTMLWindow3_detachEvent(iface: *mut IHTMLWindow3, event: BSTR, pDisp: *mut IDispatch) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).doc.is_null() {
        return E_FAIL;
    }

    return detach_event(core::ptr::addr_of_mut!((*window).event_target), event, pDisp);
}

unsafe extern "C" fn window_set_timer(
    This: *mut HTMLInnerWindow,
    expr: *mut VARIANT,
    msec: LONG,
    language: *mut VARIANT,
    interval: BOOL,
    timer_id: *mut LONG,
) -> HRESULT {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    match V_VT(expr) {
        VT_DISPATCH => {
            disp = V_DISPATCH(expr);
            IDispatch_AddRef(disp);
        }

        VT_BSTR => {
            disp = script_parse_event((*This).base.inner_window, V_BSTR(expr));
        }

        _ => {
            FIXME!("unimplemented expr %s\n", debugstr_variant(expr));
            return E_NOTIMPL;
        }
    }

    if disp.is_null() {
        return E_FAIL;
    }

    hres = set_task_timer(This, msec, interval, disp, timer_id);
    IDispatch_Release(disp);

    return hres;
}

unsafe extern "system" fn HTMLWindow3_setTimeout(
    iface: *mut IHTMLWindow3,
    expression: *mut VARIANT,
    msec: LONG,
    language: *mut VARIANT,
    timerID: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow3_setTimeout\0" as *const u8 as *const ::core::ffi::c_char,
            1701 as ::core::ffi::c_int,
            b"(%p)->(%s %d %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(expression),
            msec,
            debugstr_variant(language),
            timerID,
        );
    }
    return window_set_timer(
        (*This).inner_window,
        expression,
        msec,
        language,
        FALSE,
        timerID,
    );
}

unsafe extern "system" fn HTMLWindow3_setInterval(iface: *mut IHTMLWindow3, expression: *mut VARIANT, msec: LONG, language: *mut VARIANT, timerID: *mut LONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);

    return window_set_timer((*This).inner_window, expression, msec, language, TRUE, timerID);
}
unsafe extern "system" fn HTMLWindow3_print(mut iface: *mut IHTMLWindow3) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow3_print\0" as *const u8 as *const i8,
            1719i32,
            b"(%p)\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow3_put_onbeforeprint(
    mut iface: *mut IHTMLWindow3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow3_put_onbeforeprint\0" as *const u8 as *const ::core::ffi::c_char,
            1726 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow3_get_onbeforeprint(iface: *mut IHTMLWindow3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow3_put_onafterprint(
    mut iface: *mut IHTMLWindow3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow3_put_onafterprint\0" as *const u8 as *const ::core::ffi::c_char,
            1740 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow3_get_onafterprint(
    mut iface: *mut IHTMLWindow3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if ((*__wine_dbch___default).flags as i32) & (1i32 << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow3_get_onafterprint\0" as *const u8 as *const i8,
            1747i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow3_get_clipboardData(
    mut iface: *mut IHTMLWindow3,
    mut p: *mut *mut IHTMLDataTransfer,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow3_get_clipboardData\0" as *const u8 as *const ::core::ffi::c_char,
            1754 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow3_showModelessDialog(
    mut iface: *mut IHTMLWindow3,
    mut url: BSTR,
    mut varArgIn: *mut VARIANT,
    mut options: *mut VARIANT,
    mut pDialog: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow3_showModelessDialog\0" as *const u8 as *const ::core::ffi::c_char,
            1762 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(url as *const WCHAR),
            varArgIn,
            options,
            pDialog,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLWindow4(
    iface: *mut IHTMLWindow4,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IHTMLWindow4_iface)) as *mut HTMLWindow
}
unsafe extern "system" fn HTMLWindow4_QueryInterface(iface: *mut IHTMLWindow4, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn HTMLWindow4_AddRef(iface: *mut IHTMLWindow4) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindow4_Release(iface: *mut IHTMLWindow4) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindow4_GetTypeInfoCount(
    iface: *mut IHTMLWindow4,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IDispatchEx_GetTypeInfoCount(&raw mut (*This).IDispatchEx_iface, pctinfo);
}

unsafe extern "system" fn HTMLWindow4_GetTypeInfo(
    iface: *mut IHTMLWindow4,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLWindow4_GetIDsOfNames(
    iface: *mut IHTMLWindow4,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLWindow4_Invoke(
    iface: *mut IHTMLWindow4,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn HTMLWindow4_createPopup(iface: *mut IHTMLWindow4, varArgIn: *mut VARIANT, ppPopup: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow4_get_frameElement(iface: *mut IHTMLWindow4, p: *mut *mut IHTMLFrameBase) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow4(iface);

    if !(*(*This).outer_window).frame_element.is_null() {
        *p = core::ptr::addr_of_mut!((*(*(*This).outer_window).frame_element).IHTMLFrameBase_iface);
        IHTMLFrameBase_AddRef(*p);
    } else {
        *p = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLWindow5(
    iface: *mut IHTMLWindow5,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IHTMLWindow5_iface)) as *mut HTMLWindow
}

unsafe extern "system" fn HTMLWindow5_QueryInterface(iface: *mut IHTMLWindow5, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn HTMLWindow5_AddRef(iface: *mut IHTMLWindow5) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindow5_Release(iface: *mut IHTMLWindow5) -> ULONG {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}

unsafe extern "system" fn HTMLWindow5_GetTypeInfoCount(iface: *mut IHTMLWindow5, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLWindow5_GetTypeInfo(
    iface: *mut IHTMLWindow5,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLWindow5_GetIDsOfNames(
    iface: *mut IHTMLWindow5,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLWindow5_Invoke(
    iface: *mut IHTMLWindow5,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);

    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn HTMLWindow5_put_XMLHttpRequest(
    iface: *mut IHTMLWindow5,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow5_put_XMLHttpRequest\0" as *const u8 as *const i8,
            1947i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow5_get_XMLHttpRequest(
    iface: *mut IHTMLWindow5,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow5(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;

    if (*window).xhr_factory.is_null() {
        let mut hres: HRESULT = 0;

        hres = HTMLXMLHttpRequestFactory_Create(window, core::ptr::addr_of_mut!((*window).xhr_factory));
        if hres < 0 {
            return hres;
        }
    }

    (*p).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*p).n1.n2.n3.pdispVal =
        core::ptr::addr_of_mut!((*(*window).xhr_factory).IHTMLXMLHttpRequestFactory_iface) as *mut IDispatch;
    IDispatch_AddRef((*p).n1.n2.n3.pdispVal);

    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLWindow6(
    iface: *mut IHTMLWindow6,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IHTMLWindow6_iface)) as *mut HTMLWindow
}

unsafe extern "system" fn HTMLWindow6_QueryInterface(iface: *mut IHTMLWindow6, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn HTMLWindow6_AddRef(iface: *mut IHTMLWindow6) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindow6_Release(iface: *mut IHTMLWindow6) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindow6_GetTypeInfoCount(iface: *mut IHTMLWindow6, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLWindow6_GetTypeInfo(
    iface: *mut IHTMLWindow6,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLWindow6_GetIDsOfNames(
    iface: *mut IHTMLWindow6,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLWindow6_Invoke(iface: *mut IHTMLWindow6, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);

    return IDispatchEx_Invoke(&raw mut (*This).IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLWindow6_put_XDomainRequest(
    iface: *mut IHTMLWindow6,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow6_put_XDomainRequest\0" as *const u8 as *const i8,
            2050 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_get_XDomainRequest(iface: *mut IHTMLWindow6, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow6_get_XDomainRequest\0" as *const u8 as *const i8,
            2057 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow6_get_sessionStorage(
    mut iface: *mut IHTMLWindow6,
    mut p: *mut *mut IHTMLStorage,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow6_get_sessionStorage\0" as *const u8 as *const ::core::ffi::c_char,
            2065 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*(*This).inner_window).session_storage.is_null() {
        let mut hres: HRESULT = 0;
        hres = create_storage(&raw mut (*(*This).inner_window).session_storage);
        if hres < 0 {
            return hres;
        }
    }
    IHTMLStorage_AddRef((*(*This).inner_window).session_storage);
    *p = (*(*This).inner_window).session_storage;
    return S_OK;
}

unsafe extern "system" fn HTMLWindow6_get_localStorage(iface: *mut IHTMLWindow6, p: *mut *mut IHTMLStorage) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_put_onhashchange(
    mut iface: *mut IHTMLWindow6,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow6_put_onhashchange\0" as *const u8 as *const ::core::ffi::c_char,
            2090 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow6_get_onhashchange(
    iface: *mut IHTMLWindow6,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLWindow6_get_onhashchange\0" as *const u8 as *const core::ffi::c_char,
            2097 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_get_maxConnectionsPerServer(iface: *mut IHTMLWindow6, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_postMessage(iface: *mut IHTMLWindow6, msg: BSTR, targetOrigin: VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLWindow6_toStaticHTML(
    mut iface: *mut IHTMLWindow6,
    mut bstrHTML: BSTR,
    mut pbstrStaticHTML: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow6_toStaticHTML\0" as *const u8 as *const ::core::ffi::c_char,
            2118 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrHTML as *const WCHAR),
            pbstrStaticHTML,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_put_onmessage(iface: *mut IHTMLWindow6, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLWindow6_put_onmessage\0" as *const u8 as *const i8,
            2125 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_get_onmessage(iface: *mut IHTMLWindow6, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLWindow6_msWriteProfilerMark(
    iface: *mut IHTMLWindow6,
    bstrProfilerMark: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLWindow6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLWindow6_msWriteProfilerMark\0" as *const u8 as *const ::core::ffi::c_char,
            2139 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrProfilerMark as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLPrivateWindow(
    iface: *mut IHTMLPrivateWindow,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IHTMLPrivateWindow_iface)) as *mut HTMLWindow
}
unsafe extern "system" fn HTMLPrivateWindow_QueryInterface(iface: *mut IHTMLPrivateWindow, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn HTMLPrivateWindow_AddRef(iface: *mut IHTMLPrivateWindow) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLPrivateWindow_Release(iface: *mut IHTMLPrivateWindow) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}

unsafe extern "system" fn HTMLPrivateWindow_SuperNavigate(iface: *mut IHTMLPrivateWindow, url: BSTR, arg2: BSTR, arg3: BSTR, arg4: BSTR, post_data_var: *mut VARIANT, headers_var: *mut VARIANT, flags: ULONG) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);
    let window: *mut HTMLOuterWindow = (*This).outer_window;
    let mut translated_url: *mut OLECHAR = core::ptr::null_mut();
    let mut post_data_size: DWORD = 0;
    let mut post_data: *mut BYTE = core::ptr::null_mut();
    let mut headers: *mut WCHAR = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if !(*(*window).doc_obj).hostui.is_null() {
        hres = IDocHostUIHandler_TranslateUrl((*(*window).doc_obj).hostui, 0, url as *mut OLECHAR, core::ptr::addr_of_mut!(translated_url));
        if hres != S_OK {
            translated_url = core::ptr::null_mut();
        }
    }

    hres = create_uri(if !translated_url.is_null() { translated_url } else { url as *mut OLECHAR }, 0, core::ptr::addr_of_mut!(uri));
    CoTaskMemFree(translated_url as LPVOID);
    if hres < 0 {
        return hres;
    }

    if !post_data_var.is_null() {
        if V_VT(post_data_var) == (VT_ARRAY | VT_UI1) {
            SafeArrayAccessData(V_ARRAY(post_data_var), core::ptr::addr_of_mut!(post_data) as *mut *mut core::ffi::c_void);
            post_data_size = (*(*V_ARRAY(post_data_var)).rgsabound.as_ptr().offset(0 as isize)).cElements;
        }
    }

    if !headers_var.is_null() && V_VT(headers_var) != VT_EMPTY && V_VT(headers_var) != VT_ERROR {
        if V_VT(headers_var) != VT_BSTR {
            return E_INVALIDARG;
        }

        headers = V_BSTR(headers_var) as *mut WCHAR;
    }

    hres = super_navigate(window, uri, BINDING_NAVIGATED | BINDING_NOFRAG, headers, post_data, post_data_size);
    IUri_Release(uri);
    if !post_data.is_null() {
        SafeArrayUnaccessData(V_ARRAY(post_data_var));
    }

    return hres;
}

unsafe extern "system" fn HTMLPrivateWindow_GetPendingUrl(iface: *mut IHTMLPrivateWindow, url: *mut BSTR) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLPrivateWindow_SetPICSTarget(
    mut iface: *mut IHTMLPrivateWindow,
    mut cmdtrg: *mut IOleCommandTarget,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLPrivateWindow_SetPICSTarget\0" as *const u8 as *const i8,
            2249 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            cmdtrg,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLPrivateWindow_PICSComplete(iface: *mut IHTMLPrivateWindow, arg: i32) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0" as *const u8 as *const core::ffi::c_char,
            b"HTMLPrivateWindow_PICSComplete\0" as *const u8 as *const core::ffi::c_char,
            2256i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            arg,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLPrivateWindow_FindWindowByName(
    mut iface: *mut IHTMLPrivateWindow,
    mut name: LPCWSTR,
    mut ret: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const i8,
            b"HTMLPrivateWindow_FindWindowByName\0" as *const u8 as *const i8,
            2263 as i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(name as *const WCHAR),
            ret,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLPrivateWindow_GetAddressBarUrl(iface: *mut IHTMLPrivateWindow, url: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IHTMLPrivateWindow(iface);

    if url.is_null() {
        return E_INVALIDARG;
    }
    *url = SysAllocString((*(*This).outer_window).url as *const OLECHAR);
    return S_OK;
}

unsafe extern "C" fn impl_from_ITravelLogClient(
    iface: *mut ITravelLogClient,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, ITravelLogClient_iface)) as *mut HTMLWindow
}

unsafe extern "system" fn TravelLogClient_QueryInterface(
    iface: *mut ITravelLogClient,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_ITravelLogClient(iface);

    return IHTMLWindow2_QueryInterface(&raw mut (*This).IHTMLWindow2_iface, riid, ppv);
}
unsafe extern "system" fn TravelLogClient_AddRef(iface: *mut ITravelLogClient) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_ITravelLogClient(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn TravelLogClient_Release(iface: *mut ITravelLogClient) -> ULONG {
    let This: *mut HTMLWindow = impl_from_ITravelLogClient(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}

unsafe extern "system" fn TravelLogClient_FindWindowByIndex(iface: *mut ITravelLogClient, dwID: DWORD, ppunk: *mut *mut IUnknown) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_ITravelLogClient(iface);

    *ppunk = core::ptr::null_mut();
    return E_FAIL;
}

unsafe extern "system" fn TravelLogClient_GetWindowData(
    iface: *mut ITravelLogClient,
    pStream: *mut IStream,
    pWinData: LPWINDOWDATA,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_ITravelLogClient(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0" as *const u8 as *const i8,
            b"TravelLogClient_GetWindowData\0" as *const u8 as *const i8,
            2330i32,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const i8,
            This,
            pStream,
            pWinData,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn TravelLogClient_LoadHistoryPosition(
    mut iface: *mut ITravelLogClient,
    mut pszUrlLocation: LPWSTR,
    mut dwPosition: DWORD,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_ITravelLogClient(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"TravelLogClient_LoadHistoryPosition\0" as *const u8 as *const ::core::ffi::c_char,
            2337 as ::core::ffi::c_int,
            b"(%p)->(%s %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(pszUrlLocation as *const WCHAR),
            dwPosition,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IObjectIdentity(
    iface: *mut IObjectIdentity,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IObjectIdentity_iface)) as *mut HTMLWindow
}
unsafe extern "system" fn ObjectIdentity_QueryInterface(
    iface: *mut IObjectIdentity,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IObjectIdentity(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn ObjectIdentity_AddRef(iface: *mut IObjectIdentity) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IObjectIdentity(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}

unsafe extern "system" fn ObjectIdentity_Release(iface: *mut IObjectIdentity) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IObjectIdentity(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn ObjectIdentity_IsEqualObject(
    mut iface: *mut IObjectIdentity,
    mut unk: *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IObjectIdentity(iface);
    let mut sp: *mut IServiceProvider = ::core::ptr::null_mut::<IServiceProvider>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ObjectIdentity_IsEqualObject\0" as *const u8 as *const ::core::ffi::c_char,
            2382 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            unk,
        );
    }
    hres = IUnknown_QueryInterface(
        unk,
        &raw const IID_IServiceProvider,
        &raw mut sp as *mut *mut ::core::ffi::c_void,
    );
    if hres != S_OK {
        return hres;
    }
    hres = if &raw mut (*(*This).inner_window).base.IServiceProvider_iface == sp
        || &raw mut (*(*This).outer_window).base.IServiceProvider_iface == sp
    {
        S_OK
    } else {
        S_FALSE
    };
    IServiceProvider_Release(sp);
    return hres;
}

unsafe extern "C" fn impl_from_IDispatchEx(
    iface: *mut IDispatchEx,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IDispatchEx_iface)) as *mut HTMLWindow
}

unsafe extern "system" fn WindowDispEx_QueryInterface(
    iface: *mut IDispatchEx,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}
unsafe extern "system" fn WindowDispEx_AddRef(iface: *mut IDispatchEx) -> ULONG {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn WindowDispEx_Release(iface: *mut IDispatchEx) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}

unsafe extern "system" fn WindowDispEx_GetTypeInfoCount(iface: *mut IDispatchEx, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IDispatchEx(iface);
    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}
unsafe extern "system" fn WindowDispEx_GetTypeInfo(
    iface: *mut IDispatchEx,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn WindowDispEx_GetIDsOfNames(iface: *mut IDispatchEx, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);
    let mut i: UINT;
    let mut hres: HRESULT;

    WARN!("(%p)->(%s %p %u %u %p)\n", This, debugstr_guid(riid), rgszNames, cNames, lcid, rgDispId);

    i = 0;
    while i < cNames {
        /* We shouldn't use script's IDispatchEx here, so we shouldn't use GetDispID */
        hres = IDispatchEx_GetDispID(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), *rgszNames.offset(i as isize), 0, rgDispId.offset(i as isize));
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn WindowDispEx_Invoke(iface: *mut IDispatchEx, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "C" fn alloc_global_prop(
    This: *mut HTMLInnerWindow,
    type_0: global_prop_type_t,
    name: BSTR,
) -> *mut global_prop_t {
    if (*This).global_prop_cnt == (*This).global_prop_size {
        let mut new_props: *mut global_prop_t = core::ptr::null_mut();
        let mut new_size: DWORD = 0;
        if !(*This).global_props.is_null() {
            new_size = (*This).global_prop_size.wrapping_mul(2 as DWORD);
            new_props = heap_realloc(
                (*This).global_props as *mut core::ffi::c_void,
                (new_size as size_t).wrapping_mul(core::mem::size_of::<global_prop_t>() as size_t),
            ) as *mut global_prop_t;
        } else {
            new_size = 16 as DWORD;
            new_props = heap_alloc(
                (new_size as size_t).wrapping_mul(core::mem::size_of::<global_prop_t>() as size_t),
            ) as *mut global_prop_t;
        }
        if new_props.is_null() {
            return core::ptr::null_mut();
        }
        (*This).global_props = new_props;
        (*This).global_prop_size = new_size;
    }

    let ref mut fresh15 = (*(*This).global_props.offset((*This).global_prop_cnt as isize)).name;
    *fresh15 = heap_strdupW(name as LPCWSTR) as *mut WCHAR;
    if (*(*This).global_props.offset((*This).global_prop_cnt as isize))
        .name
        .is_null()
    {
        return core::ptr::null_mut();
    }

    (*(*This).global_props.offset((*This).global_prop_cnt as isize)).type_ = type_0;
    let fresh16 = (*This).global_prop_cnt;
    (*This).global_prop_cnt = (*This).global_prop_cnt.wrapping_add(1);
    return (*This).global_props.offset(fresh16 as isize);
}

unsafe extern "C" fn prop_to_dispid(This: *mut HTMLInnerWindow, prop: *mut global_prop_t) -> DWORD {
    return (MSHTML_DISPID_CUSTOM_MIN as ::core::ffi::c_longlong
        + prop.offset_from((*This).global_props) as ::core::ffi::c_longlong) as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn search_window_props(
    This: *mut HTMLInnerWindow,
    bstrName: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let mut i: DWORD;
    let mut script_host: *mut ScriptHost = core::ptr::null_mut();
    let mut id: DISPID;

    i = 0 as DWORD;
    while i < (*This).global_prop_cnt {
        /* FIXME: case sensitivity */
        if strcmpW((*(*This).global_props.offset(i as isize)).name, bstrName) == 0 {
            *pid = (MSHTML_DISPID_CUSTOM_MIN as DWORD).wrapping_add(i) as DISPID;
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    if find_global_prop(
        (*This).base.inner_window,
        bstrName,
        grfdex,
        core::ptr::addr_of_mut!(script_host),
        core::ptr::addr_of_mut!(id),
    ) != 0
    {
        let mut prop: *mut global_prop_t;

        prop = alloc_global_prop(This, GLOBAL_SCRIPTVAR, bstrName);
        if prop.is_null() {
            return E_OUTOFMEMORY;
        }

        (*prop).script_host = script_host;
        (*prop).id = id;

        *pid = prop_to_dispid(This, prop) as DISPID;
        return S_OK;
    }

    DISP_E_UNKNOWNNAME
}
unsafe extern "system" fn WindowDispEx_GetDispID(
    mut iface: *mut IDispatchEx,
    mut bstrName: BSTR,
    mut grfdex: DWORD,
    mut pid: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IDispatchEx(iface);
    let mut window: *mut HTMLInnerWindow = (*This).inner_window;
    let mut hres: HRESULT = 0;

    hres = search_window_props(window, bstrName, grfdex, pid);
    if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    hres = IDispatchEx_GetDispID(
        &raw mut (*(*window).base.inner_window)
            .event_target
            .dispex
            .IDispatchEx_iface,
        bstrName,
        grfdex,
        pid,
    );
    if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    if !(*This).outer_window.is_null() {
        let mut frame: *mut HTMLOuterWindow = ::core::ptr::null_mut::<HTMLOuterWindow>();

        hres = get_frame_by_name(
            (*This).outer_window,
            bstrName as *const WCHAR,
            FALSE,
            &raw mut frame,
        );
        if hres >= 0 && !frame.is_null() {
            let mut prop: *mut global_prop_t = ::core::ptr::null_mut::<global_prop_t>();

            IHTMLWindow2_Release(&raw mut (*frame).base.IHTMLWindow2_iface);

            prop = alloc_global_prop(window, GLOBAL_FRAMEVAR, bstrName);
            if prop.is_null() {
                return E_OUTOFMEMORY;
            }

            *pid = prop_to_dispid(window, prop) as DISPID;
            return S_OK;
        }
    }

    if !(*window).doc.is_null() {
        let mut prop_0: *mut global_prop_t = ::core::ptr::null_mut::<global_prop_t>();
        let mut elem: *mut IHTMLElement = ::core::ptr::null_mut::<IHTMLElement>();

        hres = IHTMLDocument3_getElementById(
            &raw mut (*(*(*window).base.inner_window).doc)
                .basedoc
                .IHTMLDocument3_iface,
            bstrName,
            &raw mut elem,
        );
        if hres >= 0 && !elem.is_null() {
            IHTMLElement_Release(elem);

            prop_0 = alloc_global_prop(window, GLOBAL_ELEMENTVAR, bstrName);
            if prop_0.is_null() {
                return E_OUTOFMEMORY;
            }

            *pid = prop_to_dispid(window, prop_0) as DISPID;
            return S_OK;
        }
    }

    return DISP_E_UNKNOWNNAME;
}

unsafe extern "system" fn WindowDispEx_InvokeEx(
    iface: *mut IDispatchEx,
    id: DISPID,
    lcid: LCID,
    wFlags: WORD,
    pdp: *mut DISPPARAMS,
    pvarRes: *mut VARIANT,
    pei: *mut EXCEPINFO,
    pspCaller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);
    let window: *mut HTMLInnerWindow = (*This).inner_window;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"WindowDispEx_InvokeEx\0" as *const u8 as *const ::core::ffi::c_char,
            2605 as ::core::ffi::c_int,
            b"(%p)->(%x %x %x %p %p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            id,
            lcid,
            wFlags as ::core::ffi::c_int,
            pdp,
            pvarRes,
            pei,
            pspCaller,
        );
    }
    if id == DISPID_IHTMLWINDOW2_LOCATION
        && ((wFlags as ::core::ffi::c_int & DISPATCH_PROPERTYPUT) != 0)
    {
        let mut location: *mut HTMLLocation = ::core::ptr::null_mut::<HTMLLocation>();
        let mut hres: HRESULT = 0;
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlwindow.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"WindowDispEx_InvokeEx\0" as *const u8 as *const ::core::ffi::c_char,
                2611 as ::core::ffi::c_int,
                b"forwarding to location.href\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        hres = get_location(window, &raw mut location);
        if hres < 0 {
            return hres;
        }
        hres = IDispatchEx_InvokeEx(
            &raw mut (*location).dispex.IDispatchEx_iface,
            DISPID_VALUE,
            lcid,
            wFlags,
            pdp,
            pvarRes,
            pei,
            pspCaller,
        );
        IHTMLLocation_Release(&raw mut (*location).IHTMLLocation_iface);
        return hres;
    }
    return IDispatchEx_InvokeEx(
        &raw mut (*window).event_target.dispex.IDispatchEx_iface,
        id,
        lcid,
        wFlags,
        pdp,
        pvarRes,
        pei,
        pspCaller,
    );
}

unsafe extern "system" fn WindowDispEx_DeleteMemberByName(iface: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_DeleteMemberByName(core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex.IDispatchEx_iface), bstrName, grfdex);
}
unsafe extern "system" fn WindowDispEx_DeleteMemberByDispID(iface: *mut IDispatchEx, id: DISPID) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_DeleteMemberByDispID(&raw mut (*(*This).inner_window).event_target.dispex.IDispatchEx_iface, id);
}
unsafe extern "system" fn WindowDispEx_GetMemberProperties(iface: *mut IDispatchEx, id: DISPID, grfdexFetch: DWORD, pgrfdex: *mut DWORD) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetMemberProperties(
        core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex.IDispatchEx_iface),
        id,
        grfdexFetch,
        pgrfdex,
    );
}

unsafe extern "system" fn WindowDispEx_GetMemberName(iface: *mut IDispatchEx, id: DISPID, pbstrName: *mut BSTR) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetMemberName(core::ptr::addr_of_mut!((*(*This).inner_window).event_target.dispex.IDispatchEx_iface), id, pbstrName);
}

unsafe extern "system" fn WindowDispEx_GetNextDispID(iface: *mut IDispatchEx, grfdex: DWORD, id: DISPID, pid: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetNextDispID(&raw mut (*(*This).inner_window).event_target.dispex.IDispatchEx_iface, grfdex, id, pid);
}

unsafe extern "system" fn WindowDispEx_GetNameSpaceParent(iface: *mut IDispatchEx, ppunk: *mut *mut IUnknown) -> HRESULT {
    let This: *mut HTMLWindow = impl_from_IDispatchEx(iface);

    *ppunk = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "C" fn impl_from_IServiceProvider(
    iface: *mut IServiceProvider,
) -> *mut HTMLWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLWindow, IServiceProvider_iface)) as *mut HTMLWindow
}
unsafe extern "system" fn HTMLWindowSP_QueryInterface(iface: *mut IServiceProvider, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IServiceProvider(iface);
    return IHTMLWindow2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface), riid, ppv);
}

unsafe extern "system" fn HTMLWindowSP_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IServiceProvider(iface);
    return IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindowSP_Release(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut HTMLWindow = impl_from_IServiceProvider(iface);
    return IHTMLWindow2_Release(core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface));
}
unsafe extern "system" fn HTMLWindowSP_QueryService(
    iface: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLWindow = impl_from_IServiceProvider(iface);

    if IsEqualGUID(guidService, core::ptr::addr_of!(IID_IHTMLWindow2)) != 0 {
        return IHTMLWindow2_QueryInterface(
            core::ptr::addr_of_mut!((*This).IHTMLWindow2_iface),
            riid,
            ppv,
        );
    }

    if (*(*This).outer_window).doc_obj.is_null() {
        return E_NOINTERFACE;
    }

    return IServiceProvider_QueryService(
        core::ptr::addr_of_mut!(
            (*(*(*This).outer_window).doc_obj).basedoc.IServiceProvider_iface
        ),
        guidService,
        riid,
        ppv,
    );
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLInnerWindow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLInnerWindow, event_target.dispex)) as *mut HTMLInnerWindow
}

unsafe extern "C" fn HTMLWindow_invoke(
    dispex: *mut DispatchEx,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut This: *mut HTMLInnerWindow = impl_from_DispatchEx(dispex);
    let mut prop: *mut global_prop_t = core::ptr::null_mut();
    let mut idx: DWORD = 0;
    let mut hres: HRESULT = 0;

    idx = (id - MSHTML_DISPID_CUSTOM_MIN) as DWORD;
    if idx >= (*This).global_prop_cnt {
        return DISP_E_MEMBERNOTFOUND;
    }

    prop = (*This).global_props.offset(idx as isize);

    match (*prop).type_ as u32 {
        GLOBAL_SCRIPTVAR => {
            let mut iface: *mut IDispatchEx = core::ptr::null_mut();
            let mut disp: *mut IDispatch = core::ptr::null_mut();

            disp = get_script_disp((*prop).script_host);
            if disp.is_null() {
                return E_UNEXPECTED;
            }

            hres = IDispatch_QueryInterface(
                disp,
                core::ptr::addr_of!(IID_IDispatchEx),
                core::ptr::addr_of_mut!(iface) as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                hres = IDispatchEx_InvokeEx(
                    iface,
                    (*prop).id,
                    lcid,
                    flags,
                    params,
                    res,
                    ei,
                    caller,
                );
                if hres == S_OK {
                    TRACE!("%s <<<\n", debugstr_w((*prop).name));
                } else {
                    WARN!("%s <<< %08x\n", debugstr_w((*prop).name), hres);
                }
                IDispatchEx_Release(iface);
            } else {
            }
            IDispatch_Release(disp);
            // break
        }
        GLOBAL_ELEMENTVAR => match flags as i32 {
            x if x == (DISPATCH_PROPERTYGET | DISPATCH_METHOD) || x == DISPATCH_PROPERTYGET => {
                let mut elem: *mut IHTMLElement = core::ptr::null_mut();

                hres = IHTMLDocument3_getElementById(
                    core::ptr::addr_of_mut!(
                        (*(*(*This).base.inner_window).doc).basedoc.IHTMLDocument3_iface
                    ),
                    (*prop).name,
                    core::ptr::addr_of_mut!(elem),
                );
                if hres < 0 {
                    return hres;
                }

                if elem.is_null() {
                    return DISP_E_MEMBERNOTFOUND;
                }

                (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                (*res).n1.n2.n3.pdispVal = elem as *mut IDispatch;
                return S_OK;
            }
            DISPATCH_PROPERTYPUT => {
                let mut dispex_id: DISPID = 0;

                hres = dispex_get_dynid(
                    core::ptr::addr_of_mut!((*This).event_target.dispex),
                    (*prop).name,
                    core::ptr::addr_of_mut!(dispex_id),
                );
                if hres < 0 {
                    return hres;
                }

                (*prop).type_ = GLOBAL_DISPEXVAR;
                (*prop).id = dispex_id;
                return IDispatchEx_InvokeEx(
                    core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
                    dispex_id,
                    0,
                    flags,
                    params,
                    res,
                    ei,
                    caller,
                );
            }
            _ => {
                FIXME!("Not supported flags: %x\n", flags as i32);
                return E_NOTIMPL;
            }
        },
        GLOBAL_FRAMEVAR => {
            if (*This).base.outer_window.is_null() {
                return E_UNEXPECTED;
            }

            match flags as i32 {
                DISPATCH_PROPERTYGET => {
                    let mut frame: *mut HTMLOuterWindow = core::ptr::null_mut();

                    hres = get_frame_by_name(
                        (*This).base.outer_window,
                        (*prop).name,
                        FALSE,
                        core::ptr::addr_of_mut!(frame),
                    );
                    if hres < 0 {
                        return hres;
                    }

                    if frame.is_null() {
                        return DISP_E_MEMBERNOTFOUND;
                    }

                    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                    (*res).n1.n2.n3.pdispVal = core::ptr::addr_of_mut!(
                        (*(*frame).base.inner_window).base.IHTMLWindow2_iface
                    ) as *mut IDispatch;
                    IDispatch_AddRef((*res).n1.n2.n3.pdispVal);
                    return S_OK;
                }
                _ => {
                    FIXME!("Not supported flags: %x\n", flags as i32);
                    return E_NOTIMPL;
                }
            }
        }
        GLOBAL_DISPEXVAR => {
            return IDispatchEx_InvokeEx(
                core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
                (*prop).id,
                0,
                flags,
                params,
                res,
                ei,
                caller,
            );
        }
        _ => {
            ERR!("invalid type %d\n", (*prop).type_ as u32);
            hres = DISP_E_MEMBERNOTFOUND;
        }
    }

    return hres;
}

unsafe extern "C" fn HTMLWindow_get_event_target_ptr(
    dispex: *mut DispatchEx,
) -> *mut *mut event_target_t {
    let This: *mut HTMLInnerWindow = impl_from_DispatchEx(dispex);
    return core::ptr::addr_of_mut!((*(*This).doc).body_event_target);
}

unsafe extern "C" fn HTMLWindow_bind_event(dispex: *mut DispatchEx, eid: i32) {
    let This: *mut HTMLInnerWindow = impl_from_DispatchEx(dispex);
    (*(*(*(*This).doc).node.event_target.dispex.data).vtbl)
        .bind_event
        .expect("non-null function pointer")(
        core::ptr::addr_of_mut!((*(*This).doc).node.event_target.dispex), eid
    );
}

unsafe extern "C" fn alloc_window(size: size_t) -> *mut core::ffi::c_void {
    let mut window: *mut HTMLWindow = core::ptr::null_mut::<HTMLWindow>();
    window = heap_alloc_zero(size) as *mut HTMLWindow;
    if window.is_null() {
        return core::ptr::null_mut();
    }
    (*window).IHTMLWindow2_iface.lpVtbl = core::ptr::addr_of!(HTMLWindow2Vtbl);
    (*window).IHTMLWindow3_iface.lpVtbl = core::ptr::addr_of!(HTMLWindow3Vtbl);
    (*window).IHTMLWindow4_iface.lpVtbl = core::ptr::addr_of!(HTMLWindow4Vtbl);
    (*window).IHTMLWindow5_iface.lpVtbl = core::ptr::addr_of!(HTMLWindow5Vtbl);
    (*window).IHTMLWindow6_iface.lpVtbl = core::ptr::addr_of!(HTMLWindow6Vtbl);
    (*window).IHTMLPrivateWindow_iface.lpVtbl = core::ptr::addr_of!(HTMLPrivateWindowVtbl);
    (*window).IDispatchEx_iface.lpVtbl = core::ptr::addr_of!(WindowDispExVtbl);
    (*window).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(ServiceProviderVtbl);
    (*window).ITravelLogClient_iface.lpVtbl = core::ptr::addr_of!(TravelLogClientVtbl);
    (*window).IObjectIdentity_iface.lpVtbl = core::ptr::addr_of!(ObjectIdentityVtbl);
    (*window).ref_ = 1;
    return window as *mut core::ffi::c_void;
}

unsafe extern "C" fn create_inner_window(
    mut outer_window: *mut HTMLOuterWindow,
    mut mon: *mut IMoniker,
    mut ret: *mut *mut HTMLInnerWindow,
) -> HRESULT {
    let mut window: *mut HTMLInnerWindow = core::ptr::null_mut::<HTMLInnerWindow>();

    window = alloc_window(core::mem::size_of::<HTMLInnerWindow>() as size_t) as *mut HTMLInnerWindow;
    if window.is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(core::ptr::addr_of_mut!((*window).script_hosts));
    list_init(core::ptr::addr_of_mut!((*window).bindings));
    list_init(core::ptr::addr_of_mut!((*window).script_queue));

    (*window).base.outer_window = outer_window;
    (*window).base.inner_window = window;

    init_dispex(
        core::ptr::addr_of_mut!((*window).event_target.dispex),
        core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLWindow_dispex),
    );

    (*window).task_magic = get_task_target_magic();

    if !mon.is_null() {
        IMoniker_AddRef(mon);
        (*window).mon = mon;
    }

    *ret = window;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLOuterWindow_Create(
    mut doc_obj: *mut HTMLDocumentObj,
    mut nswindow: *mut nsIDOMWindow,
    mut parent: *mut HTMLOuterWindow,
    mut ret: *mut *mut HTMLOuterWindow,
) -> HRESULT {
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut::<HTMLOuterWindow>();
    let mut hres: HRESULT = 0;
    window = alloc_window(core::mem::size_of::<HTMLOuterWindow>() as size_t) as *mut HTMLOuterWindow;
    if window.is_null() {
        return E_OUTOFMEMORY;
    }
    (*window).base.outer_window = window;
    (*window).base.inner_window = core::ptr::null_mut::<HTMLInnerWindow>();
    (*window).window_ref = heap_alloc(core::mem::size_of::<windowref_t>() as size_t) as *mut windowref_t;
    if (*window).window_ref.is_null() {
        heap_free(window as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    (*window).doc_obj = doc_obj;
    (*(*window).window_ref).window = window;
    (*(*window).window_ref).ref_ = 1;
    if !nswindow.is_null() {
        nsIDOMWindow_AddRef(nswindow);
        (*window).nswindow = nswindow;
    }
    (*window).scriptmode = if !parent.is_null() {
        (*parent).scriptmode
    } else {
        SCRIPTMODE_GECKO
    };
    (*window).readystate = READYSTATE_UNINITIALIZED;
    hres = create_pending_window(window, core::ptr::null_mut::<nsChannelBSC>());
    if hres >= 0 {
        hres = update_window_doc((*window).pending_window);
    }
    if hres < 0 {
        IHTMLWindow2_Release(&raw mut (*window).base.IHTMLWindow2_iface);
        return hres;
    }
    hres = CoInternetCreateSecurityManager(
        core::ptr::null_mut::<IServiceProvider>(),
        &raw mut (*window).secmgr,
        0,
    );
    if hres < 0 {
        IHTMLWindow2_Release(&raw mut (*window).base.IHTMLWindow2_iface);
        return hres;
    }
    (*window).task_magic = get_task_target_magic();
    list_init(&raw mut (*window).children);
    list_add_head(&raw mut window_list, &raw mut (*window).entry);
    if !parent.is_null() {
        IHTMLWindow2_AddRef(&raw mut (*window).base.IHTMLWindow2_iface);
        (*window).parent = parent;
        list_add_tail(
            &raw mut (*parent).children,
            &raw mut (*window).sibling_entry,
        );
    }
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlwindow.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLOuterWindow_Create\0" as *const u8 as *const core::ffi::c_char,
            3003 as core::ffi::c_int,
            b"%p inner_window %p\n\0" as *const u8 as *const core::ffi::c_char,
            window,
            (*window).base.inner_window,
        );
    }
    *ret = window;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_pending_window(outer_window: *mut HTMLOuterWindow, channelbsc: *mut nsChannelBSC) -> HRESULT {
    let mut pending_window: *mut HTMLInnerWindow = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_inner_window(outer_window, (*outer_window).mon, core::ptr::addr_of_mut!(pending_window));
    if hres < 0 {
        return hres;
    }

    if !channelbsc.is_null() {
        IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*channelbsc).bsc.IBindStatusCallback_iface));
        (*pending_window).bscallback = channelbsc;
    }

    if !(*outer_window).pending_window.is_null() {
        abort_window_bindings((*outer_window).pending_window);
        (*(*outer_window).pending_window).base.outer_window = core::ptr::null_mut();
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*(*outer_window).pending_window).base.IHTMLWindow2_iface));
    }

    (*outer_window).pending_window = pending_window;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn update_window_doc(window: *mut HTMLInnerWindow) -> HRESULT {
    let mut outer_window: *mut HTMLOuterWindow = (*window).base.outer_window;
    let mut nshtmldoc: *mut nsIDOMHTMLDocument = core::ptr::null_mut();
    let mut nsdoc: *mut nsIDOMDocument = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    assert((*window).doc.is_null());

    if outer_window.is_null() {
        ERR!("NULL outer window\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMWindow_GetDocument((*outer_window).nswindow, &raw mut nsdoc);
    if NS_FAILED(nsres) || nsdoc.is_null() {
        ERR!("GetDocument failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMDocument_QueryInterface(
        nsdoc,
        &raw const IID_nsIDOMHTMLDocument,
        &raw mut nshtmldoc as *mut *mut core::ffi::c_void,
    );
    nsIDOMDocument_Release(nsdoc);
    if NS_FAILED(nsres) {
        ERR!("Could not get nsIDOMHTMLDocument iface: %08x\n", nsres);
        return E_FAIL;
    }

    hres = create_doc_from_nsdoc(
        nshtmldoc,
        (*outer_window).doc_obj,
        window,
        &raw mut (*window).doc,
    );
    nsIDOMHTMLDocument_Release(nshtmldoc);
    if hres < 0 {
        return hres;
    }

    if (*(*outer_window).doc_obj).usermode == EDITMODE {
        let mut mode_str: nsAString = core::mem::zeroed();
        let mut nsres: nsresult = 0;

        static onW: [PRUnichar; 3] = [
            'o' as u16,
            'n' as u16,
            0 as PRUnichar,
        ];

        nsAString_InitDepend(&raw mut mode_str, &raw const onW as *const PRUnichar);
        nsres = nsIDOMHTMLDocument_SetDesignMode((*(*window).doc).nsdoc, &raw mut mode_str);
        nsAString_Finish(&raw mut mode_str);
        if NS_FAILED(nsres) {
            ERR!("SetDesignMode failed: %08x\n", nsres);
        }
    }

    if window != (*outer_window).pending_window {
        ERR!("not current pending window\n");
        return S_OK;
    }

    if !(*outer_window).base.inner_window.is_null() {
        detach_inner_window((*outer_window).base.inner_window);
    }
    (*outer_window).base.inner_window = window;
    (*outer_window).pending_window = core::ptr::null_mut();

    if (*(*outer_window).doc_obj).basedoc.window == outer_window
        || (*(*outer_window).doc_obj).basedoc.window.is_null()
    {
        if !(*(*outer_window).doc_obj).basedoc.doc_node.is_null() {
            htmldoc_release(&raw mut (*(*(*outer_window).doc_obj).basedoc.doc_node).basedoc);
        }
        (*(*outer_window).doc_obj).basedoc.doc_node = (*window).doc;
        htmldoc_addref(&raw mut (*(*window).doc).basedoc);
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn nswindow_to_window(nswindow: *const nsIDOMWindow) -> *mut HTMLOuterWindow {
    let mut iter: *mut HTMLOuterWindow = core::ptr::null_mut::<HTMLOuterWindow>();
    iter = ((*core::ptr::addr_of!(window_list)).next as *mut u8).offset(
        -(core::mem::offset_of!(HTMLOuterWindow, entry) as isize),
    ) as *mut HTMLOuterWindow;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(window_list) {
        if (*iter).nswindow == nswindow as *mut nsIDOMWindow {
            return iter;
        }
        iter = ((*iter).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(HTMLOuterWindow, entry) as isize),
        ) as *mut HTMLOuterWindow;
    }
    return core::ptr::null_mut::<HTMLOuterWindow>();
}

// COM vtable tables — generated from htmlwindow.c by vtbl_gen.py
/// htmlwindow.c:1463 `static const IHTMLWindow2Vtbl HTMLWindow2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLWindow2Vtbl: IHTMLWindow2Vtbl = IHTMLWindow2Vtbl {
    QueryInterface: Some(HTMLWindow2_QueryInterface),
    AddRef: Some(HTMLWindow2_AddRef),
    Release: Some(HTMLWindow2_Release),
    GetTypeInfoCount: Some(HTMLWindow2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLWindow2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLWindow2_GetIDsOfNames),
    Invoke: Some(HTMLWindow2_Invoke),
    item: Some(HTMLWindow2_item),
    get_length: Some(HTMLWindow2_get_length),
    get_frames: Some(HTMLWindow2_get_frames),
    put_defaultStatus: Some(HTMLWindow2_put_defaultStatus),
    get_defaultStatus: Some(HTMLWindow2_get_defaultStatus),
    put_status: Some(HTMLWindow2_put_status),
    get_status: Some(HTMLWindow2_get_status),
    setTimeout: Some(HTMLWindow2_setTimeout),
    clearTimeout: Some(HTMLWindow2_clearTimeout),
    alert: Some(HTMLWindow2_alert),
    confirm: Some(HTMLWindow2_confirm),
    prompt: Some(HTMLWindow2_prompt),
    get_Image: Some(HTMLWindow2_get_Image),
    get_location: Some(HTMLWindow2_get_location),
    get_history: Some(HTMLWindow2_get_history),
    close: Some(HTMLWindow2_close),
    put_opener: Some(HTMLWindow2_put_opener),
    get_opener: Some(HTMLWindow2_get_opener),
    get_navigator: Some(HTMLWindow2_get_navigator),
    put_name: Some(HTMLWindow2_put_name),
    get_name: Some(HTMLWindow2_get_name),
    get_parent: Some(HTMLWindow2_get_parent),
    open: Some(HTMLWindow2_open),
    get_self: Some(HTMLWindow2_get_self),
    get_top: Some(HTMLWindow2_get_top),
    get_window: Some(HTMLWindow2_get_window),
    navigate: Some(HTMLWindow2_navigate),
    put_onfocus: Some(HTMLWindow2_put_onfocus),
    get_onfocus: Some(HTMLWindow2_get_onfocus),
    put_onblur: Some(HTMLWindow2_put_onblur),
    get_onblur: Some(HTMLWindow2_get_onblur),
    put_onload: Some(HTMLWindow2_put_onload),
    get_onload: Some(HTMLWindow2_get_onload),
    put_onbeforeunload: Some(HTMLWindow2_put_onbeforeunload),
    get_onbeforeunload: Some(HTMLWindow2_get_onbeforeunload),
    put_onunload: Some(HTMLWindow2_put_onunload),
    get_onunload: Some(HTMLWindow2_get_onunload),
    put_onhelp: Some(HTMLWindow2_put_onhelp),
    get_onhelp: Some(HTMLWindow2_get_onhelp),
    put_onerror: Some(HTMLWindow2_put_onerror),
    get_onerror: Some(HTMLWindow2_get_onerror),
    put_onresize: Some(HTMLWindow2_put_onresize),
    get_onresize: Some(HTMLWindow2_get_onresize),
    put_onscroll: Some(HTMLWindow2_put_onscroll),
    get_onscroll: Some(HTMLWindow2_get_onscroll),
    get_document: Some(HTMLWindow2_get_document),
    get_event: Some(HTMLWindow2_get_event),
    get__newEnum: Some(HTMLWindow2_get__newEnum),
    showModalDialog: Some(HTMLWindow2_showModalDialog),
    showHelp: Some(HTMLWindow2_showHelp),
    get_screen: Some(HTMLWindow2_get_screen),
    get_Option: Some(HTMLWindow2_get_Option),
    focus: Some(HTMLWindow2_focus),
    get_closed: Some(HTMLWindow2_get_closed),
    blur: Some(HTMLWindow2_blur),
    scroll: Some(HTMLWindow2_scroll),
    get_clientInformation: Some(HTMLWindow2_get_clientInformation),
    setInterval: Some(HTMLWindow2_setInterval),
    clearInterval: Some(HTMLWindow2_clearInterval),
    put_offscreenBuffering: Some(HTMLWindow2_put_offscreenBuffering),
    get_offscreenBuffering: Some(HTMLWindow2_get_offscreenBuffering),
    execScript: Some(HTMLWindow2_execScript),
    toString: Some(HTMLWindow2_toString),
    scrollBy: Some(HTMLWindow2_scrollBy),
    scrollTo: Some(HTMLWindow2_scrollTo),
    moveTo: Some(HTMLWindow2_moveTo),
    moveBy: Some(HTMLWindow2_moveBy),
    resizeTo: Some(HTMLWindow2_resizeTo),
    resizeBy: Some(HTMLWindow2_resizeBy),
    get_external: Some(HTMLWindow2_get_external),
};

/// htmlwindow.c:1766 `static const IHTMLWindow3Vtbl HTMLWindow3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLWindow3Vtbl: IHTMLWindow3Vtbl = IHTMLWindow3Vtbl {
    QueryInterface: Some(HTMLWindow3_QueryInterface),
    AddRef: Some(HTMLWindow3_AddRef),
    Release: Some(HTMLWindow3_Release),
    GetTypeInfoCount: Some(HTMLWindow3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLWindow3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLWindow3_GetIDsOfNames),
    Invoke: Some(HTMLWindow3_Invoke),
    get_screenLeft: Some(HTMLWindow3_get_screenLeft),
    get_screenTop: Some(HTMLWindow3_get_screenTop),
    attachEvent: Some(HTMLWindow3_attachEvent),
    detachEvent: Some(HTMLWindow3_detachEvent),
    setTimeout: Some(HTMLWindow3_setTimeout),
    setInterval: Some(HTMLWindow3_setInterval),
    print: Some(HTMLWindow3_print),
    put_onbeforeprint: Some(HTMLWindow3_put_onbeforeprint),
    get_onbeforeprint: Some(HTMLWindow3_get_onbeforeprint),
    put_onafterprint: Some(HTMLWindow3_put_onafterprint),
    get_onafterprint: Some(HTMLWindow3_get_onafterprint),
    get_clipboardData: Some(HTMLWindow3_get_clipboardData),
    showModelessDialog: Some(HTMLWindow3_showModelessDialog),
};

/// htmlwindow.c:1872 `static const IHTMLWindow4Vtbl HTMLWindow4Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLWindow4Vtbl: IHTMLWindow4Vtbl = IHTMLWindow4Vtbl {
    QueryInterface: Some(HTMLWindow4_QueryInterface),
    AddRef: Some(HTMLWindow4_AddRef),
    Release: Some(HTMLWindow4_Release),
    GetTypeInfoCount: Some(HTMLWindow4_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLWindow4_GetTypeInfo),
    GetIDsOfNames: Some(HTMLWindow4_GetIDsOfNames),
    Invoke: Some(HTMLWindow4_Invoke),
    createPopup: Some(HTMLWindow4_createPopup),
    get_frameElement: Some(HTMLWindow4_get_frameElement),
};

/// htmlwindow.c:1974 `static const IHTMLWindow5Vtbl HTMLWindow5Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLWindow5Vtbl: IHTMLWindow5Vtbl = IHTMLWindow5Vtbl {
    QueryInterface: Some(HTMLWindow5_QueryInterface),
    AddRef: Some(HTMLWindow5_AddRef),
    Release: Some(HTMLWindow5_Release),
    GetTypeInfoCount: Some(HTMLWindow5_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLWindow5_GetTypeInfo),
    GetIDsOfNames: Some(HTMLWindow5_GetIDsOfNames),
    Invoke: Some(HTMLWindow5_Invoke),
    put_XMLHttpRequest: Some(HTMLWindow5_put_XMLHttpRequest),
    get_XMLHttpRequest: Some(HTMLWindow5_get_XMLHttpRequest),
};

/// htmlwindow.c:2143 `static const IHTMLWindow6Vtbl HTMLWindow6Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLWindow6Vtbl: IHTMLWindow6Vtbl = IHTMLWindow6Vtbl {
    QueryInterface: Some(HTMLWindow6_QueryInterface),
    AddRef: Some(HTMLWindow6_AddRef),
    Release: Some(HTMLWindow6_Release),
    GetTypeInfoCount: Some(HTMLWindow6_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLWindow6_GetTypeInfo),
    GetIDsOfNames: Some(HTMLWindow6_GetIDsOfNames),
    Invoke: Some(HTMLWindow6_Invoke),
    put_XDomainRequest: Some(HTMLWindow6_put_XDomainRequest),
    get_XDomainRequest: Some(HTMLWindow6_get_XDomainRequest),
    get_sessionStorage: Some(HTMLWindow6_get_sessionStorage),
    get_localStorage: Some(HTMLWindow6_get_localStorage),
    put_onhashchange: Some(HTMLWindow6_put_onhashchange),
    get_onhashchange: Some(HTMLWindow6_get_onhashchange),
    get_maxConnectionsPerServer: Some(HTMLWindow6_get_maxConnectionsPerServer),
    postMessage: Some(HTMLWindow6_postMessage),
    toStaticHTML: Some(HTMLWindow6_toStaticHTML),
    put_onmessage: Some(HTMLWindow6_put_onmessage),
    get_onmessage: Some(HTMLWindow6_get_onmessage),
    msWriteProfilerMark: Some(HTMLWindow6_msWriteProfilerMark),
};

/// htmlwindow.c:2279 `static const IHTMLPrivateWindowVtbl HTMLPrivateWindowVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLPrivateWindowVtbl: IHTMLPrivateWindowVtbl = IHTMLPrivateWindowVtbl {
    QueryInterface: Some(HTMLPrivateWindow_QueryInterface),
    AddRef: Some(HTMLPrivateWindow_AddRef),
    Release: Some(HTMLPrivateWindow_Release),
    SuperNavigate: Some(HTMLPrivateWindow_SuperNavigate),
    GetPendingUrl: Some(HTMLPrivateWindow_GetPendingUrl),
    SetPICSTarget: Some(HTMLPrivateWindow_SetPICSTarget),
    PICSComplete: Some(HTMLPrivateWindow_PICSComplete),
    FindWindowByName: Some(HTMLPrivateWindow_FindWindowByName),
    GetAddressBarUrl: Some(HTMLPrivateWindow_GetAddressBarUrl),
};

/// htmlwindow.c:2341 `static const ITravelLogClientVtbl TravelLogClientVtbl`  (slot order: rust:types_amd64.rs)
pub static TravelLogClientVtbl: ITravelLogClientVtbl = ITravelLogClientVtbl {
    QueryInterface: Some(TravelLogClient_QueryInterface),
    AddRef: Some(TravelLogClient_AddRef),
    Release: Some(TravelLogClient_Release),
    FindWindowByIndex: Some(TravelLogClient_FindWindowByIndex),
    GetWindowData: Some(TravelLogClient_GetWindowData),
    LoadHistoryPosition: Some(TravelLogClient_LoadHistoryPosition),
};

/// htmlwindow.c:2394 `static const IObjectIdentityVtbl ObjectIdentityVtbl`  (slot order: rust:types_amd64.rs)
pub static ObjectIdentityVtbl: IObjectIdentityVtbl = IObjectIdentityVtbl {
    QueryInterface: Some(ObjectIdentity_QueryInterface),
    AddRef: Some(ObjectIdentity_AddRef),
    Release: Some(ObjectIdentity_Release),
    IsEqualObject: Some(ObjectIdentity_IsEqualObject),
};

/// htmlwindow.c:2682 `static const IDispatchExVtbl WindowDispExVtbl`  (slot order: rust:types_amd64.rs)
pub static WindowDispExVtbl: IDispatchExVtbl = IDispatchExVtbl {
    QueryInterface: Some(WindowDispEx_QueryInterface),
    AddRef: Some(WindowDispEx_AddRef),
    Release: Some(WindowDispEx_Release),
    GetTypeInfoCount: Some(WindowDispEx_GetTypeInfoCount),
    GetTypeInfo: Some(WindowDispEx_GetTypeInfo),
    GetIDsOfNames: Some(WindowDispEx_GetIDsOfNames),
    Invoke: Some(WindowDispEx_Invoke),
    GetDispID: Some(WindowDispEx_GetDispID),
    InvokeEx: Some(WindowDispEx_InvokeEx),
    DeleteMemberByName: Some(WindowDispEx_DeleteMemberByName),
    DeleteMemberByDispID: Some(WindowDispEx_DeleteMemberByDispID),
    GetMemberProperties: Some(WindowDispEx_GetMemberProperties),
    GetMemberName: Some(WindowDispEx_GetMemberName),
    GetNextDispID: Some(WindowDispEx_GetNextDispID),
    GetNameSpaceParent: Some(WindowDispEx_GetNameSpaceParent),
};

/// htmlwindow.c:2741 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(HTMLWindowSP_QueryInterface),
    AddRef: Some(HTMLWindowSP_AddRef),
    Release: Some(HTMLWindowSP_Release),
    QueryService: Some(HTMLWindowSP_QueryService),
};
