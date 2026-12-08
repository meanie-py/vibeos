use crate::mshtml::ipwindow::create_ip_frame;
use crate::mshtml::ipwindow::create_ip_window;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut install_list: list = unsafe {
    list {
        next: &raw const install_list as *mut list,
        prev: &raw const install_list as *mut list,
    }
};

static mut cs_install_list_dbg: CRITICAL_SECTION_DEBUG = _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs_install_list,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cs_install_list_dbg.ProcessLocksList,
            Blink: &raw mut cs_install_list_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        c2rust_unnamed: C2RustUnnamed_3 {
            WineDebugString: b"dll/win32/mshtml/pluginhost.c: install_list\0"
                as *const u8 as *const ::core::ffi::c_char as DWORD_PTR,
        },
    };

static mut cs_install_list: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cs_install_list_dbg as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

#[repr(C)]
pub struct sink_entry_t {
    pub id: DISPID,
    pub disp: *mut IDispatch,
}

#[repr(C)]
pub struct PHEventSink {
    pub IDispatch_iface: IDispatch,
    pub ref_: i32,
    pub host: *mut PluginHost,
    pub typeinfo: *mut ITypeInfo,
    pub iid: GUID,
    pub cookie: u32,
    pub is_dispiface: i32,
    pub handlers: *mut sink_entry_t,
    pub handlers_cnt: u32,
    pub handlers_size: u32,
}

#[repr(C)]
pub struct InstallCallback {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub IWindowForBindingUI_iface: IWindowForBindingUI,
    pub ref_: i32,
}

#[repr(C)]
pub struct install_entry_t {
    pub entry: _LIST_ENTRY,
    pub uri: *mut IUri,
}
unsafe extern "C" fn check_load_safety(host: *mut PluginHost) -> BOOL {
    let mut policy_size: DWORD = 0;
    let mut policy: DWORD = 0;
    let mut cs: CONFIRMSAFETY = core::mem::zeroed();
    let mut ppolicy: *mut BYTE = core::ptr::null_mut();
    let hres: HRESULT;

    cs.clsid = (*host).clsid;
    cs.pUnk = (*host).plugin_unk;
    cs.dwFlags = CONFIRMSAFETYACTION_LOADOBJECT as DWORD;

    hres = IInternetHostSecurityManager_QueryCustomPolicy(
        core::ptr::addr_of_mut!((*(*host).doc).IInternetHostSecurityManager_iface),
        &GUID_CUSTOM_CONFIRMOBJECTSAFETY as *const _,
        &mut ppolicy,
        &mut policy_size,
        &mut cs as *mut CONFIRMSAFETY as *mut BYTE,
        core::mem::size_of::<CONFIRMSAFETY>() as DWORD,
        0 as DWORD,
    );
    if hres < 0 {
        return FALSE;
    }

    policy = *(ppolicy as *const DWORD);
    CoTaskMemFree(ppolicy as LPVOID);
    (policy == URLPOLICY_ALLOW as DWORD) as BOOL
}
unsafe extern "C" fn check_script_safety(host: *mut PluginHost) -> BOOL {
    let mut params: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0 as UINT,
        cNamedArgs: 0 as UINT,
    };
    let mut policy_size: DWORD = 0;
    let mut policy: DWORD = 0;
    let mut cs: CONFIRMSAFETY = core::mem::zeroed();
    let mut ppolicy: *mut BYTE = core::ptr::null_mut();
    let mut err: ULONG = 0 as ULONG;
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    cs.clsid = (*host).clsid;
    cs.pUnk = (*host).plugin_unk;
    cs.dwFlags = 0 as DWORD;

    hres = IInternetHostSecurityManager_QueryCustomPolicy(
        &raw mut (*(*host).doc).IInternetHostSecurityManager_iface,
        &raw const GUID_CUSTOM_CONFIRMOBJECTSAFETY,
        &raw mut ppolicy,
        &raw mut policy_size,
        &raw mut cs as *mut BYTE,
        core::mem::size_of::<CONFIRMSAFETY>() as DWORD,
        0 as DWORD,
    );
    if hres < 0 {
        return FALSE;
    }

    policy = *(ppolicy as *mut DWORD);
    CoTaskMemFree(ppolicy as LPVOID);

    if policy != URLPOLICY_ALLOW {
        return FALSE;
    }

    *V_VT(&raw mut v) = VT_EMPTY as VARTYPE;
    hres = IDispatch_Invoke(
        (*host).disp,
        DISPID_SECURITYCTX,
        &raw const IID_NULL,
        0 as LCID,
        DISPATCH_PROPERTYGET as WORD,
        &raw mut params,
        &raw mut v,
        core::ptr::null_mut::<EXCEPINFO>(),
        &raw mut err,
    );
    if hres >= 0 {
        return FALSE;
    }

    return TRUE;
}
unsafe extern "C" fn update_readystate(host: *mut PluginHost) {
    let mut params: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0 as UINT,
        cNamedArgs: 0 as UINT,
    };
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut err: ULONG = 0 as ULONG;
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IDispatchEx,
        &raw mut dispex as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IDispatchEx_Release(dispex);
    }

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IDispatch,
        &raw mut disp as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return;
    }

    hres = IDispatch_Invoke(
        disp,
        DISPID_READYSTATE,
        &IID_NULL,
        0 as LCID,
        DISPATCH_PROPERTYGET as WORD,
        &raw mut params,
        &raw mut v,
        core::ptr::null_mut::<EXCEPINFO>(),
        &raw mut err,
    );
    IDispatch_Release(disp);
    if hres >= 0 {
        VariantClear(&raw mut v);
    }
}
unsafe extern "C" fn get_pos_rect(host: *mut PluginHost, ret: *mut RECT) {
    (*ret).top = 0 as LONG;
    (*ret).left = 0 as LONG;
    (*ret).bottom = (*host).rect.bottom - (*host).rect.top;
    (*ret).right = (*host).rect.right - (*host).rect.left;
}
unsafe extern "C" fn load_prop_bag(host: *mut PluginHost, persist_prop_bag: *mut IPersistPropertyBag) {
    let mut prop_bag: *mut IPropertyBag = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_param_prop_bag((*(*host).element).element.nselem, core::ptr::addr_of_mut!(prop_bag));
    if hres < 0 {
        return;
    }

    if !prop_bag.is_null() && check_load_safety(host) == 0 {
        IPropertyBag_Release(prop_bag);
        prop_bag = core::ptr::null_mut();
    }

    if !prop_bag.is_null() {
        hres = IPersistPropertyBag_Load(persist_prop_bag, prop_bag, core::ptr::null_mut());
        IPropertyBag_Release(prop_bag);
        if hres < 0 {
            WARN!(b"Load failed: %08x\n\0".as_ptr() as PCHAR, hres);
        }
    } else {
        hres = IPersistPropertyBag_InitNew(persist_prop_bag);
        if hres < 0 {
            WARN!(b"InitNew failed: %08x\n\0".as_ptr() as PCHAR, hres);
        }
    }
}
unsafe extern "C" fn load_plugin(host: *mut PluginHost) {
    let mut persist_prop_bag2: *mut IPersistPropertyBag2 = core::ptr::null_mut();
    let mut persist_prop_bag: *mut IPersistPropertyBag = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IPersistPropertyBag2,
        &raw mut persist_prop_bag2 as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IPersistPropertyBag2_Release(persist_prop_bag2);
        return;
    }

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IPersistPropertyBag,
        &raw mut persist_prop_bag as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        load_prop_bag(host, persist_prop_bag);
        IPersistPropertyBag_Release(persist_prop_bag);
        return;
    }
}
unsafe extern "C" fn initialize_plugin_object(host: *mut PluginHost) {
    let mut client_security: *mut IClientSecurity = core::ptr::null_mut();
    let mut quick_activate: *mut IQuickActivate = core::ptr::null_mut();
    let mut ole_obj: *mut IOleObject = core::ptr::null_mut();
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut view_obj: *mut IViewObjectEx = core::ptr::null_mut();
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IClientSecurity,
        &raw mut client_security as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IClientSecurity_Release(client_security);
        return;
    }

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IQuickActivate,
        &raw mut quick_activate as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut container: QACONTAINER = core::mem::zeroed();
        container.cbSize = core::mem::size_of::<QACONTAINER>() as ULONG;
        let mut control: QACONTROL = core::mem::zeroed();
        control.cbSize = core::mem::size_of::<QACONTROL>() as ULONG;

        container.pClientSite = core::ptr::addr_of_mut!((*host).IOleClientSite_iface);
        container.dwAmbientFlags = QACONTAINER_SUPPORTSMNEMONICS | QACONTAINER_MESSAGEREFLECT | QACONTAINER_USERMODE;
        container.pAdviseSink = core::ptr::addr_of_mut!((*host).IAdviseSinkEx_iface);
        container.pPropertyNotifySink = core::ptr::addr_of_mut!((*host).IPropertyNotifySink_iface);

        hres = IQuickActivate_QuickActivate(quick_activate, &raw mut container, &raw mut control);
        IQuickActivate_Release(quick_activate);
        if hres < 0 {
            FIXME!(b"QuickActivate failed: %08x\n\0".as_ptr() as PCHAR, hres);
        }
    } else {
        let mut status: DWORD = 0;

        hres = IUnknown_QueryInterface(
            (*host).plugin_unk,
            &raw const IID_IOleObject,
            &raw mut ole_obj as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IOleObject_GetMiscStatus(ole_obj, DVASPECT_CONTENT, &raw mut status);
            TRACE!(b"GetMiscStatus returned %08x %x\n\0".as_ptr() as PCHAR, hres, status);

            hres = IOleObject_SetClientSite(ole_obj, core::ptr::addr_of_mut!((*host).IOleClientSite_iface));
            IOleObject_Release(ole_obj);
            if hres < 0 {
                FIXME!(b"SetClientSite failed: %08x\n\0".as_ptr() as PCHAR, hres);
                return;
            }
        } else {
            TRACE!(b"Plugin does not support IOleObject\n\0".as_ptr() as PCHAR);
        }
    }

    load_plugin(host);

    if !ole_obj.is_null() {
        hres = IUnknown_QueryInterface(
            (*host).plugin_unk,
            &raw const IID_IViewObjectEx,
            &raw mut view_obj as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            let mut view_status: DWORD = 0;

            hres = IViewObjectEx_SetAdvise(
                view_obj,
                DVASPECT_CONTENT,
                0,
                core::ptr::addr_of_mut!((*host).IAdviseSinkEx_iface) as *mut IAdviseSink,
            );
            if hres < 0 {
                WARN!(b"SetAdvise failed: %08x\n\0".as_ptr() as PCHAR, hres);
            }

            hres = IViewObjectEx_GetViewStatus(view_obj, &raw mut view_status);
            IViewObjectEx_Release(view_obj);
            TRACE!(b"GetViewStatus returned %08x %x\n\0".as_ptr() as PCHAR, hres, view_status);
        }
    }

    update_readystate(host);

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IDispatchEx,
        &raw mut dispex as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        FIXME!(b"Use IDispatchEx\n\0".as_ptr() as PCHAR);
        (*host).disp = dispex as *mut IDispatch;
    } else {
        hres = IUnknown_QueryInterface(
            (*host).plugin_unk,
            &raw const IID_IDispatch,
            &raw mut disp as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            (*host).disp = disp;
        } else {
            TRACE!(b"no IDispatch iface\n\0".as_ptr() as PCHAR);
        }
    }

    hres = IUnknown_QueryInterface(
        (*host).plugin_unk,
        &raw const IID_IOleCommandTarget,
        &raw mut cmdtrg as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        FIXME!(b"Use IOleCommandTarget\n\0".as_ptr() as PCHAR);
        IOleCommandTarget_Release(cmdtrg);
    }
}
unsafe extern "C" fn embed_plugin_object(host: *mut PluginHost) {
    let mut ole_obj: *mut IOleObject = core::ptr::null_mut();
    let mut rect: RECT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = IUnknown_QueryInterface((*host).plugin_unk, &raw const IID_IOleObject, &raw mut ole_obj as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return;
    }

    get_pos_rect(host, &raw mut rect);
    hres = IOleObject_DoVerb(
        ole_obj,
        OLEIVERB_INPLACEACTIVATE,
        core::ptr::null_mut(),
        &raw mut (*host).IOleClientSite_iface,
        0,
        (*host).hwnd,
        &raw mut rect,
    );
    IOleObject_Release(ole_obj);
    if hres < 0 {
        WARN!(b"DoVerb failed: %08x\n\0".as_ptr() as PCHAR, hres);
    }

    if !(*host).ip_object.is_null() {
        let mut hwnd: HWND = core::ptr::null_mut();

        hres = IOleInPlaceObject_GetWindow((*host).ip_object, &raw mut hwnd);
        if hres >= 0 {
            TRACE!(b"hwnd %p\n\0".as_ptr() as PCHAR, hwnd);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn update_plugin_window(host: *mut PluginHost, hwnd: HWND, rect: *const RECT) {
    let mut rect_changed: BOOL = FALSE;

    if hwnd.is_null() || (!(*host).hwnd.is_null() && (*host).hwnd != hwnd) {
        return;
    }

    if memcmp(
        rect as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*host).rect) as *const core::ffi::c_void,
        core::mem::size_of::<RECT>(),
    ) != 0
    {
        (*host).rect = *rect;
        rect_changed = TRUE;
    }

    if (*host).hwnd.is_null() {
        (*host).hwnd = hwnd;
        embed_plugin_object(host);
    }

    if rect_changed != 0 && !(*host).ip_object.is_null() {
        IOleInPlaceObject_SetObjectRects(
            (*host).ip_object,
            core::ptr::addr_of_mut!((*host).rect) as LPCRECT,
            core::ptr::addr_of_mut!((*host).rect) as LPCRECT,
        );
    }
}
unsafe extern "C" fn notif_enabled(plugin_host: *mut PluginHost) {
    let mut args: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0 as UINT,
        cNamedArgs: 0 as UINT,
    };
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut err: ULONG = 0 as ULONG;
    let mut res: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(
        (*plugin_host).plugin_unk,
        &IID_IDispatch,
        &mut disp as *mut *mut IDispatch as *mut *mut core::ffi::c_void,
    );
    if hres < 0 as HRESULT {
        return;
    }

    *V_VT(&mut res) = VT_EMPTY as VARTYPE;
    hres = IDispatch_Invoke(
        disp,
        DISPID_ENABLED as DISPID,
        &IID_NULL,
        0 as LCID,
        DISPATCH_PROPERTYGET as WORD,
        &mut args,
        &mut res,
        core::ptr::null_mut(),
        &mut err,
    );
    IDispatch_Release(disp);
    if hres >= 0 as HRESULT {
        VariantClear(&mut res);
    }
}
#[no_mangle]
pub unsafe extern "C" fn notif_container_change(plugin_container: *mut HTMLPluginContainer, dispid: DISPID) {
    let mut ole_control: *mut IOleControl = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*plugin_container).plugin_host.is_null() || (*(*plugin_container).plugin_host).plugin_unk.is_null() {
        return;
    }

    notif_enabled((*plugin_container).plugin_host);

    hres = IUnknown_QueryInterface(
        (*(*plugin_container).plugin_host).plugin_unk,
        &raw const IID_IOleControl,
        &raw mut ole_control as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IOleControl_OnAmbientPropertyChange(ole_control, dispid);
        IOleControl_Release(ole_control);
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_plugin_disp(plugin_container: *mut HTMLPluginContainer, ret: *mut *mut IDispatch) -> HRESULT {
    let mut host: *mut PluginHost = core::ptr::null_mut();

    host = (*plugin_container).plugin_host;
    if host.is_null() {
        ERR!("No plugin host\n");
        return E_UNEXPECTED;
    }

    if (*host).disp.is_null() {
        *ret = core::ptr::null_mut();
        return S_OK;
    }

    if check_script_safety(host) == 0 {
        return E_FAIL;
    }

    IDispatch_AddRef((*host).disp);
    *ret = (*host).disp;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_plugin_dispid(
    plugin_container: *mut HTMLPluginContainer,
    name: *mut WCHAR,
    ret: *mut DISPID,
) -> HRESULT {
    let mut disp: *mut IDispatch;
    let mut id: DISPID = 0;
    let mut i: DWORD;
    let mut hres: HRESULT;

    if (*plugin_container).plugin_host.is_null() {
        WARN!("no plugin host\n");
        return DISP_E_UNKNOWNNAME;
    }

    disp = (*(*plugin_container).plugin_host).disp;
    if disp.is_null() {
        return DISP_E_UNKNOWNNAME;
    }

    hres = IDispatch_GetIDsOfNames(
        disp,
        &raw const IID_NULL,
        &raw mut name,
        1 as UINT,
        0 as LCID,
        &raw mut id,
    );
    if hres < 0 {
        return DISP_E_UNKNOWNNAME;
    }

    i = 0 as DWORD;
    while i < (*plugin_container).props_len {
        if id == *(*plugin_container).props.offset(i as isize) {
            *ret = (MSHTML_DISPID_CUSTOM_MIN as DWORD).wrapping_add(i) as DISPID;
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    if (*plugin_container).props.is_null() {
        (*plugin_container).props = heap_alloc(
            (8 as size_t)
                .wrapping_mul(::core::mem::size_of::<DISPID>() as size_t),
        ) as *mut DISPID;
        if (*plugin_container).props.is_null() {
            return E_OUTOFMEMORY;
        }
        (*plugin_container).props_size = 8 as DWORD;
    } else if (*plugin_container).props_len == (*plugin_container).props_size {
        let mut new_props: *mut DISPID;

        new_props = heap_realloc(
            (*plugin_container).props as *mut ::core::ffi::c_void,
            ((*plugin_container).props_size.wrapping_mul(2 as DWORD) as size_t)
                .wrapping_mul(::core::mem::size_of::<DISPID>() as size_t),
        ) as *mut DISPID;
        if new_props.is_null() {
            return E_OUTOFMEMORY;
        }

        (*plugin_container).props = new_props;
        (*plugin_container).props_size =
            (*plugin_container).props_size.wrapping_mul(2 as DWORD);
    }

    *(*plugin_container)
        .props
        .offset((*plugin_container).props_len as isize) = id;
    *ret = (MSHTML_DISPID_CUSTOM_MIN as DWORD).wrapping_add((*plugin_container).props_len) as DISPID;
    (*plugin_container).props_len = (*plugin_container).props_len.wrapping_add(1);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn invoke_plugin_prop(plugin_container: *mut HTMLPluginContainer, id: DISPID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, res: *mut VARIANT, ei: *mut EXCEPINFO) -> HRESULT {
    let mut host: *mut PluginHost;

    host = (*plugin_container).plugin_host;
    if host.is_null() || (*host).disp.is_null() {
        return E_UNEXPECTED;
    }

    if check_script_safety(host) == 0 {
        return E_FAIL;
    }

    if id < MSHTML_DISPID_CUSTOM_MIN || id as DWORD > (MSHTML_DISPID_CUSTOM_MIN as DWORD).wrapping_add((*plugin_container).props_len) {
        ERR!(b"Invalid id\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    return IDispatch_Invoke(
        (*host).disp,
        *(*plugin_container).props.offset((id - MSHTML_DISPID_CUSTOM_MIN) as isize),
        &raw const IID_NULL,
        lcid,
        flags,
        params,
        res,
        ei,
        core::ptr::null_mut::<UINT>(),
    );
}
unsafe extern "C" fn find_sink_entry(sink: *mut PHEventSink, id: DISPID) -> *mut sink_entry_t {
    let mut iter: *mut sink_entry_t = (*sink).handlers;
    while iter < (*sink).handlers.add((*sink).handlers_cnt as usize) {
        if (*iter).id == id {
            return iter;
        }
        iter = iter.add(1);
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn add_sink_handler(sink: *mut PHEventSink, id: DISPID, disp: *mut IDispatch) {
    let mut entry: *mut sink_entry_t = find_sink_entry(sink, id);

    if !entry.is_null() {
        if !(*entry).disp.is_null() {
            IDispatch_Release((*entry).disp);
        }
    } else {
        if (*sink).handlers_size == 0 {
            (*sink).handlers = heap_alloc(
                (4 as size_t)
                    .wrapping_mul(::core::mem::size_of::<sink_entry_t>() as size_t),
            ) as *mut sink_entry_t;
            if (*sink).handlers.is_null() {
                return;
            }
            (*sink).handlers_size = 4 as DWORD;
        } else if (*sink).handlers_cnt == (*sink).handlers_size {
            let mut new_handlers: *mut sink_entry_t = core::ptr::null_mut::<sink_entry_t>();

            new_handlers = heap_realloc(
                (*sink).handlers as *mut core::ffi::c_void,
                ((2 as DWORD).wrapping_mul((*sink).handlers_size) as size_t)
                    .wrapping_mul(::core::mem::size_of::<sink_entry_t>() as size_t),
            ) as *mut sink_entry_t;
            if new_handlers.is_null() {
                return;
            }
            (*sink).handlers = new_handlers;
            (*sink).handlers_size =
                (*sink).handlers_size.wrapping_mul(2 as DWORD);
        }
        let idx = (*sink).handlers_cnt;
        (*sink).handlers_cnt = (*sink).handlers_cnt.wrapping_add(1);
        entry = (*sink).handlers.offset(idx as isize);
        (*entry).id = id;
    }

    IDispatch_AddRef(disp);
    (*entry).disp = disp;
}
unsafe extern "C" fn PHEventSink_from_IDispatch(iface: *mut IDispatch) -> *mut PHEventSink {
    (iface as *mut u8).sub(core::mem::offset_of!(PHEventSink, IDispatch_iface)) as *mut PHEventSink
}

unsafe extern "system" fn PHEventSink_QueryInterface(iface: *mut IDispatch, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);

    if IsEqualGUID(riid, &IID_IUnknown) != 0 {
        *ppv = &raw mut (*This).IDispatch_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &IID_IDispatch) != 0 {
        *ppv = &raw mut (*This).IDispatch_iface as *mut core::ffi::c_void;
    } else if (*This).is_dispiface != 0 && IsEqualGUID(riid, &(*This).iid) != 0 {
        *ppv = &raw mut (*This).IDispatch_iface as *mut core::ffi::c_void;
    } else {
        WARN!(
            b"(%p)->(%s %p)\n\0".as_ptr() as PCHAR,
            This,
            debugstr_guid(riid),
            ppv,
        );
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn PHEventSink_AddRef(iface: *mut IDispatch) -> ULONG {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}
unsafe extern "system" fn PHEventSink_Release(iface: *mut IDispatch) -> ULONG {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);
    let ref_0: LONG = InterlockedDecrement(&mut (*This).ref_);

    if ref_0 == 0 {
        let mut i: u32 = 0;

        assert((*This).host.is_null());

        while i < (*This).handlers_cnt {
            if !(*(*This).handlers.add(i as usize)).disp.is_null() {
                IDispatch_Release((*(*This).handlers.add(i as usize)).disp);
            }
            i = i.wrapping_add(1);
        }
        heap_free((*This).handlers as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    ref_0 as ULONG
}

unsafe extern "system" fn PHEventSink_GetTypeInfoCount(iface: *mut IDispatch, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);
    let _ = This;
    let _ = pctinfo;
    E_NOTIMPL
}

unsafe extern "system" fn PHEventSink_GetTypeInfo(iface: *mut IDispatch, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);
    E_NOTIMPL
}

unsafe extern "system" fn PHEventSink_GetIDsOfNames(iface: *mut IDispatch, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/pluginhost.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"PHEventSink_GetIDsOfNames\0" as *const u8 as *const ::core::ffi::c_char,
            596 as ::core::ffi::c_int,
            b"(%p)->(%s %p %u %d %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_guid(riid as *const _GUID),
            rgszNames,
            cNames,
            lcid,
            rgDispId,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn PHEventSink_Invoke(iface: *mut IDispatch, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut PHEventSink = PHEventSink_from_IDispatch(iface);
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut entry: *mut sink_entry_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*This).host.is_null() {
        WARN!(b"No host\n\0".as_ptr() as PCHAR);
        return E_UNEXPECTED;
    }

    entry = find_sink_entry(This, dispIdMember);
    if entry.is_null() || (*entry).disp.is_null() {
        WARN!(b"No handler %d\n\0".as_ptr() as PCHAR, dispIdMember);
        if !pVarResult.is_null() {
            (*pVarResult).n1.n2.vt = VT_EMPTY as VARTYPE;
        }
        return S_OK;
    }

    hres = IDispatch_QueryInterface((*entry).disp, &IID_IDispatchEx, &mut dispex as *mut *mut IDispatchEx as *mut *mut core::ffi::c_void);

    if hres >= 0 {
        hres = IDispatchEx_InvokeEx(dispex, DISPID_VALUE, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, core::ptr::null_mut());
        IDispatchEx_Release(dispex);
    } else {
        hres = IDispatch_Invoke((*entry).disp, DISPID_VALUE, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
    }
    if hres >= 0 {
        TRACE!(b"(%p) %d <<<\n\0".as_ptr() as PCHAR, This, (*entry).id);
    } else {
        WARN!(b"(%p) %d <<< %08x\n\0".as_ptr() as PCHAR, This, (*entry).id, hres);
    }
    return hres;
}
unsafe extern "C" fn create_event_sink(plugin_host: PluginHost_ptr_placeholder, typeinfo: *mut ITypeInfo) -> *mut PHEventSink {
    let mut cp_container: *mut IConnectionPointContainer = core::ptr::null_mut();
    let mut ret: *mut PHEventSink;
    let mut cp: *mut IConnectionPoint = core::ptr::null_mut();
    let mut typeattr: *mut TYPEATTR = core::ptr::null_mut();
    let mut typekind: TYPEKIND;
    let mut guid: GUID;
    let mut hres: HRESULT;

    hres = ITypeInfo_GetTypeAttr(typeinfo, &raw mut typeattr);
    if hres < 0 {
        return core::ptr::null_mut();
    }

    typekind = (*typeattr).typekind;
    guid = (*typeattr).guid;
    ITypeInfo_ReleaseTypeAttr(typeinfo, typeattr);

    if typekind != TKIND_INTERFACE && typekind != TKIND_DISPATCH {
        WARN!(b"invalid typekind %d\n\0".as_ptr() as PCHAR, typekind);
        return core::ptr::null_mut();
    }

    hres = IUnknown_QueryInterface(
        (*plugin_host).plugin_unk,
        &raw const IID_IConnectionPointContainer,
        &raw mut cp_container as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        WARN!(b"Could not get IConnectionPointContainer iface: %08x\n\0".as_ptr() as PCHAR, hres);
        return core::ptr::null_mut();
    }

    hres = IConnectionPointContainer_FindConnectionPoint(cp_container, &raw mut guid, &raw mut cp);
    IConnectionPointContainer_Release(cp_container);
    if hres < 0 {
        WARN!(
            b"Could not find %s connection point\n\0".as_ptr() as PCHAR,
            debugstr_guid(&raw mut guid),
        );
        return core::ptr::null_mut();
    }

    ret = heap_alloc_zero(core::mem::size_of::<PHEventSink>() as SIZE_T) as *mut PHEventSink;
    if !ret.is_null() {
        (*ret).IDispatch_iface.lpVtbl = &raw const PHCPDispatchVtbl;
        (*ret).ref_ = 1 as LONG;
        (*ret).host = plugin_host;
        (*ret).iid = guid;
        (*ret).is_dispiface = (typekind == TKIND_DISPATCH) as BOOL;

        ITypeInfo_AddRef(typeinfo);
        (*ret).typeinfo = typeinfo;

        hres = IConnectionPoint_Advise(
            cp,
            &raw mut (*ret).IDispatch_iface as *mut IUnknown,
            &raw mut (*ret).cookie,
        );
    } else {
        hres = E_OUTOFMEMORY;
    }

    IConnectionPoint_Release(cp);
    if hres < 0 {
        WARN!(b"Advise failed: %08x\n\0".as_ptr() as PCHAR, hres);
        return core::ptr::null_mut();
    }

    ret
}
unsafe extern "C" fn get_eventiface_info(
    plugin_container: *mut HTMLPluginContainer,
    class_info: *mut ITypeInfo,
) -> *mut ITypeInfo {
    let mut impl_types: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut impl_flags: ::core::ffi::c_int = 0;
    let mut ret: *mut ITypeInfo = core::ptr::null_mut();
    let mut typeattr: *mut TYPEATTR = core::ptr::null_mut();
    let mut r#ref: HREFTYPE = 0;
    let mut hres: HRESULT = 0;

    hres = ITypeInfo_GetTypeAttr(class_info, &raw mut typeattr);
    if hres < 0 {
        return core::ptr::null_mut();
    }

    if (*typeattr).typekind as ::core::ffi::c_uint != TKIND_COCLASS {
        WARN!(b"not coclass\n\0".as_ptr() as PCHAR);
        ITypeInfo_ReleaseTypeAttr(class_info, typeattr);
        return core::ptr::null_mut();
    }

    impl_types = (*typeattr).cImplTypes as ::core::ffi::c_int;
    ITypeInfo_ReleaseTypeAttr(class_info, typeattr);

    i = 0;
    while i < impl_types {
        'body: {
            hres = ITypeInfo_GetImplTypeFlags(class_info, i as UINT, &raw mut impl_flags);
            if hres < 0 {
                break 'body;
            }

            if (impl_flags & IMPLTYPEFLAG_FSOURCE) != 0 {
                if (impl_flags & IMPLTYPEFLAG_FDEFAULT) == 0 {
                    break 'body;
                }

                hres = ITypeInfo_GetRefTypeOfImplType(class_info, i as UINT, &raw mut r#ref);
                if hres < 0 {
                    break 'body;
                }

                hres = ITypeInfo_GetRefTypeInfo(class_info, r#ref, &raw mut ret);
                if hres < 0 {
                    ret = core::ptr::null_mut();
                }
            }
        }
        i += 1;
    }

    ret
}
#[no_mangle]
pub unsafe extern "C" fn bind_activex_event(mut doc: *mut HTMLDocumentNode, plugin_container: *mut HTMLPluginContainer, mut event: *mut WCHAR, disp: *mut IDispatch) {
    let plugin_host: *mut PluginHost = (*plugin_container).plugin_host;
    let mut class_info: *mut ITypeInfo = core::ptr::null_mut();
    let mut source_info: *mut ITypeInfo = core::ptr::null_mut();
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;

    if plugin_host.is_null() || (*plugin_host).plugin_unk.is_null() {
        WARN!("detached element %p\n", plugin_host);
        return;
    }

    if !(*plugin_host).sink.is_null() {
        source_info = (*(*plugin_host).sink).typeinfo;
        ITypeInfo_AddRef(source_info);
    } else {
        let mut provide_ci: *mut IProvideClassInfo = core::ptr::null_mut();

        hres = IUnknown_QueryInterface(
            (*plugin_host).plugin_unk,
            &raw const IID_IProvideClassInfo,
            &raw mut provide_ci as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            return;
        }

        hres = IProvideClassInfo_GetClassInfo(provide_ci, &raw mut class_info);
        IProvideClassInfo_Release(provide_ci);
        if hres < 0 || class_info.is_null() {
            WARN!("GetClassInfo failed: %08x\n", hres);
            return;
        }

        source_info = get_eventiface_info(plugin_container, class_info);
        ITypeInfo_Release(class_info);
        if source_info.is_null() {
            return;
        }
    }

    hres = ITypeInfo_GetIDsOfNames(source_info, &raw mut event, 1, &raw mut id);
    if hres < 0 {
        WARN!("Could not get disp id: %08x\n", hres);
    } else if (*plugin_host).sink.is_null() {
        (*plugin_host).sink = create_event_sink(plugin_host, source_info);
    }

    ITypeInfo_Release(source_info);
    if hres < 0 || (*plugin_host).sink.is_null() {
        return;
    }

    add_sink_handler((*plugin_host).sink, id, disp);
}
unsafe extern "C" fn impl_from_IOleClientSite(iface: *mut IOleClientSite) -> *mut PluginHost {
    (iface as *mut u8).sub(core::mem::offset_of!(PluginHost, IOleClientSite_iface)) as *mut PluginHost
}

unsafe extern "system" fn PHClientSite_QueryInterface(iface: *mut IOleClientSite, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOleClientSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleClientSite, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOleClientSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IAdviseSink, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IAdviseSinkEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IAdviseSinkEx, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IAdviseSinkEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPropertyNotifySink, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IPropertyNotifySink_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IDispatch_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleWindow, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOleInPlaceSiteEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleInPlaceSite, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOleInPlaceSiteEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleInPlaceSiteEx, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOleInPlaceSiteEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleControlSite, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOleControlSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IBindHost, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IBindHost_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IServiceProvider, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("Unsupported interface %s\n", debugstr_guid(riid as *const _GUID));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn PHClientSite_AddRef(iface: *mut IOleClientSite) -> ULONG {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    ref_ as ULONG
}
unsafe extern "C" fn release_plugin_ifaces(This: *mut PluginHost) {
    if !(*This).disp.is_null() {
        IDispatch_Release((*This).disp);
        (*This).disp = core::ptr::null_mut();
    }

    if !(*This).ip_object.is_null() {
        IOleInPlaceObject_Release((*This).ip_object);
        (*This).ip_object = core::ptr::null_mut();
    }

    if !(*This).plugin_unk.is_null() {
        let unk: *mut IUnknown = (*This).plugin_unk;
        let ref_: LONG;

        (*This).plugin_unk = core::ptr::null_mut();
        ref_ = IUnknown_Release(unk) as LONG;
    }
}

unsafe extern "system" fn PHClientSite_Release(iface: *mut IOleClientSite) -> ULONG {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        release_plugin_ifaces(This);
        if !(*This).sink.is_null() {
            (*(*This).sink).host = core::ptr::null_mut();
            IDispatch_Release(core::ptr::addr_of_mut!((*(*This).sink).IDispatch_iface));
            (*This).sink = core::ptr::null_mut();
        }
        list_remove(core::ptr::addr_of_mut!((*This).entry));
        if !(*This).element.is_null() {
            (*(*This).element).plugin_host = core::ptr::null_mut();
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn PHClientSite_SaveObject(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHClientSite_GetMoniker(iface: *mut IOleClientSite, dwAssign: DWORD, dwWhichMoniker: DWORD, ppmk: *mut *mut IMoniker) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);

    match dwWhichMoniker {
        OLEWHICHMK_CONTAINER => {
            if (*This).doc.is_null() || (*(*This).doc).window.is_null() || (*(*(*This).doc).window).mon.is_null() {
                return E_UNEXPECTED;
            }

            *ppmk = (*(*(*This).doc).window).mon;
            IMoniker_AddRef(*ppmk);
        }
        _ => {
            return E_NOTIMPL;
        }
    }

    S_OK
}

unsafe extern "system" fn PHClientSite_GetContainer(iface: *mut IOleClientSite, ppContainer: *mut *mut IOleContainer) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);

    if (*This).doc.is_null() {
        ERR!("Called on detached object\n");
        return E_UNEXPECTED;
    }

    *ppContainer = core::ptr::addr_of_mut!((*(*This).doc).basedoc.IOleContainer_iface);
    IOleContainer_AddRef(*ppContainer);
    return S_OK;
}

unsafe extern "system" fn PHClientSite_ShowObject(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);
    return S_OK;
}

unsafe extern "system" fn PHClientSite_OnShowWindow(iface: *mut IOleClientSite, fShow: BOOL) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);
    let _ = (This, fShow);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHClientSite_RequestNewObjectLayout(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleClientSite(iface);
    let _ = This;
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IAdviseSinkEx(iface: *mut IAdviseSinkEx) -> *mut PluginHost {
    (iface as *mut u8).sub(core::mem::offset_of!(PluginHost, IAdviseSinkEx_iface)) as *mut PluginHost
}

unsafe extern "system" fn PHAdviseSinkEx_QueryInterface(iface: *mut IAdviseSinkEx, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}
unsafe extern "system" fn PHAdviseSinkEx_AddRef(iface: *mut IAdviseSinkEx) -> ULONG {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHAdviseSinkEx_Release(iface: *mut IAdviseSinkEx) -> ULONG {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface))
}
unsafe extern "system" fn PHAdviseSinkEx_OnDataChange(iface: *mut IAdviseSinkEx, pFormatetc: *mut FORMATETC, pStgMedium: *mut STGMEDIUM) {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    let _ = (This, pFormatetc, pStgMedium);
}

unsafe extern "system" fn PHAdviseSinkEx_OnViewChange(iface: *mut IAdviseSinkEx, dwAspect: DWORD, lindex: LONG) {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    let _ = (dwAspect, lindex, This);
}

unsafe extern "system" fn PHAdviseSinkEx_OnRename(iface: *mut IAdviseSinkEx, pmk: *mut IMoniker) {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    let _ = (This, pmk);
}

unsafe extern "system" fn PHAdviseSinkEx_OnSave(iface: *mut IAdviseSinkEx) {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    let _ = This;
}

unsafe extern "system" fn PHAdviseSinkEx_OnClose(iface: *mut IAdviseSinkEx) {
    let mut This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    let _ = This;
}
unsafe extern "system" fn PHAdviseSinkEx_OnViewStatusChange(iface: *mut IAdviseSinkEx, dwViewStatus: DWORD) {
    let This: *mut PluginHost = impl_from_IAdviseSinkEx(iface);
    if (*__wine_dbch___default).flags as u32 & (1u32 << __WINE_DBCL_FIXME as u32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/pluginhost.c\0".as_ptr() as *const core::ffi::c_char,
            b"PHAdviseSinkEx_OnViewStatusChange\0".as_ptr() as *const core::ffi::c_char,
            1060 as core::ffi::c_int,
            b"(%p)->(%d)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            dwViewStatus,
        );
    }
}
unsafe extern "C" fn impl_from_IPropertyNotifySink(iface: *mut IPropertyNotifySink) -> *mut PluginHost {
    (iface as *mut u8).sub(core::mem::offset_of!(PluginHost, IPropertyNotifySink_iface)) as *mut PluginHost
}

unsafe extern "system" fn PHPropertyNotifySink_QueryInterface(iface: *mut IPropertyNotifySink, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IPropertyNotifySink(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn PHPropertyNotifySink_AddRef(iface: *mut IPropertyNotifySink) -> ULONG {
    let This: *mut PluginHost = impl_from_IPropertyNotifySink(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHPropertyNotifySink_Release(iface: *mut IPropertyNotifySink) -> ULONG {
    let This: *mut PluginHost = impl_from_IPropertyNotifySink(iface);
    IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface))
}

unsafe extern "system" fn PHPropertyNotifySink_OnChanged(iface: *mut IPropertyNotifySink, dispID: DISPID) -> HRESULT {
    let This: *mut PluginHost = impl_from_IPropertyNotifySink(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/pluginhost.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"PHPropertyNotifySink_OnChanged\0" as *const u8 as *const ::core::ffi::c_char,
            1102 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            dispID,
        );
    }
    match dispID {
        DISPID_READYSTATE => {
            update_readystate(This);
        }
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/pluginhost.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"PHPropertyNotifySink_OnChanged\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1109 as ::core::ffi::c_int,
                    b"Unimplemented dispID %d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    dispID,
                );
            }
            return E_NOTIMPL;
        }
    }
    return S_OK;
}

unsafe extern "system" fn PHPropertyNotifySink_OnRequestEdit(iface: *mut IPropertyNotifySink, dispID: DISPID) -> HRESULT {
    let This: *mut PluginHost = impl_from_IPropertyNotifySink(iface);
    let _ = (This, dispID);
    return E_NOTIMPL;
}
unsafe extern "C" fn impl_from_IDispatch(iface: *mut IDispatch) -> *mut PluginHost {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(PluginHost, IDispatch_iface)) as *mut PluginHost
}
unsafe extern "system" fn PHDispatch_QueryInterface(iface: *mut IDispatch, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn PHDispatch_AddRef(iface: *mut IDispatch) -> ULONG {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHDispatch_Release(iface: *mut IDispatch) -> ULONG {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHDispatch_GetTypeInfoCount(iface: *mut IDispatch, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHDispatch_GetTypeInfo(
    iface: *mut IDispatch,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/pluginhost.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"PHDispatch_GetTypeInfo\0" as *const u8 as *const ::core::ffi::c_char,
            1165 as ::core::ffi::c_int,
            b"(%p)->(%d %d %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            iTInfo,
            lcid,
            ppTInfo,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn PHDispatch_GetIDsOfNames(iface: *mut IDispatch, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHDispatch_Invoke(iface: *mut IDispatch, dispid: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut PluginHost = impl_from_IDispatch(iface);
    let _ = (This, dispid, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
    return E_NOTIMPL;
}
unsafe extern "C" fn impl_from_IOleInPlaceSiteEx(iface: *mut IOleInPlaceSiteEx) -> *mut PluginHost {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(PluginHost, IOleInPlaceSiteEx_iface)) as *mut PluginHost
}

unsafe extern "system" fn PHInPlaceSite_QueryInterface(iface: *mut IOleInPlaceSiteEx, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn PHInPlaceSite_AddRef(iface: *mut IOleInPlaceSiteEx) -> ULONG {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface))
}

unsafe extern "system" fn PHInPlaceSite_Release(iface: *mut IOleInPlaceSiteEx) -> ULONG {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHInPlaceSite_GetWindow(iface: *mut IOleInPlaceSiteEx, phwnd: *mut HWND) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);

    *phwnd = (*This).hwnd;
    return S_OK;
}

unsafe extern "system" fn PHInPlaceSite_ContextSensitiveHelp(iface: *mut IOleInPlaceSiteEx, fEnterMode: BOOL) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = fEnterMode;
    return E_NOTIMPL;
}

unsafe extern "system" fn PHInPlaceSite_CanInPlaceActivate(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);

    return S_OK;
}

unsafe extern "system" fn PHInPlaceSite_OnInPlaceActivate(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHInPlaceSite_OnUIActivate(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);

    if (*This).plugin_unk.is_null() {
        ERR!(b"No plugin object\n\0".as_ptr() as PCHAR);
        return E_UNEXPECTED;
    }

    (*This).ui_active = TRUE;

    notif_enabled(This);
    S_OK
}

unsafe extern "system" fn PHInPlaceSite_GetWindowContext(iface: *mut IOleInPlaceSiteEx, ppFrame: *mut *mut IOleInPlaceFrame, ppDoc: *mut *mut IOleInPlaceUIWindow, lprcPosRect: *mut RECT, lprcClipRect: *mut RECT, frame_info: *mut OLEINPLACEFRAMEINFO) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let mut ip_window: *mut IOleInPlaceUIWindow = core::ptr::null_mut();
    let mut ip_frame: *mut IOleInPlaceFrame = core::ptr::null_mut();
    let mut pr: RECT = core::mem::zeroed();
    let mut cr: RECT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    if (*This).doc.is_null() || (*(*This).doc).basedoc.doc_obj.is_null() || (*(*(*This).doc).basedoc.doc_obj).ipsite.is_null() {
        return E_UNEXPECTED;
    }

    hres = IOleInPlaceSite_GetWindowContext((*(*(*This).doc).basedoc.doc_obj).ipsite, &raw mut ip_frame, &raw mut ip_window, &raw mut pr, &raw mut cr, frame_info);
    if hres < 0 {
        WARN!("GetWindowContext failed: %08x\n", hres);
        return hres;
    }

    if !ip_window.is_null() {
        IOleInPlaceUIWindow_Release(ip_window);
    }
    if !ip_frame.is_null() {
        IOleInPlaceFrame_Release(ip_frame);
    }

    hres = create_ip_frame(&raw mut ip_frame);
    if hres < 0 {
        return hres;
    }

    hres = create_ip_window(ppDoc);
    if hres < 0 {
        IOleInPlaceFrame_Release(ip_frame);
        return hres;
    }

    *ppFrame = ip_frame;
    *lprcPosRect = (*This).rect;
    *lprcClipRect = (*This).rect;
    return S_OK;
}

unsafe extern "system" fn PHInPlaceSite_Scroll(iface: *mut IOleInPlaceSiteEx, scrollExtent: SIZE) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = scrollExtent;
    return E_NOTIMPL;
}
unsafe extern "system" fn PHInPlaceSite_OnUIDeactivate(iface: *mut IOleInPlaceSiteEx, fUndoable: BOOL) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = (This, fUndoable);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHInPlaceSite_OnInPlaceDeactivate(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    if !(*This).ip_object.is_null() {
        IOleInPlaceObject_Release((*This).ip_object);
        (*This).ip_object = core::ptr::null_mut();
    }
    return S_OK;
}

unsafe extern "system" fn PHInPlaceSite_DiscardUndoState(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = This;
    return E_NOTIMPL;
}
unsafe extern "system" fn PHInPlaceSite_DeactivateAndUndo(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = This;
    E_NOTIMPL
}

unsafe extern "system" fn PHInPlaceSite_OnPosRectChange(iface: *mut IOleInPlaceSiteEx, lprcPosRect: LPCRECT) -> HRESULT {
    let _This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = lprcPosRect;
    return E_NOTIMPL;
}

unsafe extern "system" fn PHInPlaceSiteEx_OnInPlaceActivateEx(iface: *mut IOleInPlaceSiteEx, pfNoRedraw: *mut BOOL, dwFlags: DWORD) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*This).ip_object.is_null() {
        return S_OK;
    }

    hres = IUnknown_QueryInterface((*This).plugin_unk, &raw const IID_IOleInPlaceObject, &raw mut (*This).ip_object as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    hres = IOleInPlaceObject_GetWindow((*This).ip_object, &raw mut hwnd);
    if hres >= 0 {
        FIXME!(b"Use hwnd %p\n\0" as *const u8 as *const core::ffi::c_char, hwnd);
    }

    *pfNoRedraw = FALSE;
    return S_OK;
}

unsafe extern "system" fn PHInPlaceSiteEx_OnInPlaceDeactivateEx(iface: *mut IOleInPlaceSiteEx, fNoRedraw: BOOL) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    E_NOTIMPL
}

unsafe extern "system" fn PHInPlaceSiteEx_RequestUIActivate(iface: *mut IOleInPlaceSiteEx) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleInPlaceSiteEx(iface);
    let _ = This;
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IOleControlSite(iface: *mut IOleControlSite) -> *mut PluginHost {
    (iface as *mut u8).sub(core::mem::offset_of!(PluginHost, IOleControlSite_iface)) as *mut PluginHost
}

unsafe extern "system" fn PHControlSite_QueryInterface(iface: *mut IOleControlSite, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv)
}

unsafe extern "system" fn PHControlSite_AddRef(iface: *mut IOleControlSite) -> ULONG {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHControlSite_Release(iface: *mut IOleControlSite) -> ULONG {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHControlSite_OnControlInfoChanged(iface: *mut IOleControlSite) -> HRESULT {
    let _This: *mut PluginHost = impl_from_IOleControlSite(iface);
    E_NOTIMPL
}

unsafe extern "system" fn PHControlSite_LockInPlaceActive(iface: *mut IOleControlSite, fLock: BOOL) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    E_NOTIMPL
}

unsafe extern "system" fn PHControlSite_GetExtendedControl(iface: *mut IOleControlSite, ppDisp: *mut *mut IDispatch) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    let _ = This;
    let _ = ppDisp;
    E_NOTIMPL
}

unsafe extern "system" fn PHControlSite_TransformCoords(iface: *mut IOleControlSite, pPtlHimetric: *mut POINTL, pPtfContainer: *mut POINTF, dwFlags: DWORD) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    let _ = (This, pPtlHimetric, pPtfContainer, dwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHControlSite_TranslateAccelerator(iface: *mut IOleControlSite, pMsg: *mut MSG, grfModifiers: DWORD) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    let _ = (pMsg, grfModifiers, This);
    return E_NOTIMPL;
}
unsafe extern "system" fn PHControlSite_OnFocus(iface: *mut IOleControlSite, fGotFocus: BOOL) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    let _ = This;
    let _ = fGotFocus;
    return E_NOTIMPL;
}
unsafe extern "system" fn PHControlSite_ShowPropertyFrame(iface: *mut IOleControlSite) -> HRESULT {
    let This: *mut PluginHost = impl_from_IOleControlSite(iface);
    let _ = This;
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IBindHost(iface: *mut IBindHost) -> *mut PluginHost {
    (iface as *mut u8).sub(core::mem::offset_of!(PluginHost, IBindHost_iface)) as *mut PluginHost
}

unsafe extern "system" fn PHBindHost_QueryInterface(iface: *mut IBindHost, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IBindHost(iface);
    IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv)
}
unsafe extern "system" fn PHBindHost_AddRef(iface: *mut IBindHost) -> ULONG {
    let This: *mut PluginHost = impl_from_IBindHost(iface);
    IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface))
}

unsafe extern "system" fn PHBindHost_Release(iface: *mut IBindHost) -> ULONG {
    let This: *mut PluginHost = impl_from_IBindHost(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHBindHost_CreateMoniker(iface: *mut IBindHost, szName: LPOLESTR, pBC: *mut IBindCtx, ppmk: *mut *mut IMoniker, dwReserved: DWORD) -> HRESULT {
    let This: *mut PluginHost = impl_from_IBindHost(iface);
    if (*This).doc.is_null() || (*(*This).doc).window.is_null() || (*(*(*This).doc).window).mon.is_null() {
        return E_UNEXPECTED;
    }
    return CreateURLMoniker((*(*(*This).doc).window).mon, szName as LPCWSTR, ppmk);
}

unsafe extern "system" fn PHBindHost_MonikerBindToStorage(iface: *mut IBindHost, pMk: *mut IMoniker, pBC: *mut IBindCtx, pBSC: *mut IBindStatusCallback, riid: *const GUID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IBindHost(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PHBindHost_MonikerBindToObject(iface: *mut IBindHost, pMk: *mut IMoniker, pBC: *mut IBindCtx, pBSC: *mut IBindStatusCallback, riid: *const GUID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IBindHost(iface);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut PluginHost {
    CONTAINING_RECORD(iface, PluginHost, IServiceProvider_iface)
}

unsafe extern "system" fn PHServiceProvider_QueryInterface(iface: *mut IServiceProvider, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IServiceProvider(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn PHServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut PluginHost = impl_from_IServiceProvider(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PHServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut PluginHost = impl_from_IServiceProvider(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}
unsafe extern "system" fn PHServiceProvider_QueryService(iface: *mut IServiceProvider, guidService: *const GUID, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PluginHost = impl_from_IServiceProvider(iface);

    if IsEqualGUID(guidService, &SID_SBindHost) != 0 {
        return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
    }

    if (*This).doc.is_null() || (*(*This).doc).basedoc.window.is_null() {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IServiceProvider_QueryService(
        core::ptr::addr_of_mut!((*(*(*This).doc).basedoc.window).base.IServiceProvider_iface),
        guidService,
        riid,
        ppv,
    )
}
unsafe extern "C" fn parse_classid(classid: *const PRUnichar, clsid: *mut CLSID) -> BOOL {
    let mut ptr: *const WCHAR;
    let mut len: u32;
    let mut hres: HRESULT;

    static clsidW: [PRUnichar; 6] = [
        'c' as PRUnichar,
        'l' as PRUnichar,
        's' as PRUnichar,
        'i' as PRUnichar,
        'd' as PRUnichar,
        ':' as PRUnichar,
    ];

    if strncmpiW(classid, clsidW.as_ptr(), clsidW.len()) != 0 {
        return FALSE;
    }

    ptr = classid.add(clsidW.len()) as *const WCHAR;
    len = strlenW(ptr) as u32;

    if len == 38 {
        hres = CLSIDFromString(ptr, clsid);
    } else if len == 36 {
        let mut buf = [0 as WCHAR; 39];

        buf[0] = '{' as WCHAR;
        memcpy(
            buf.as_mut_ptr().add(1) as *mut core::ffi::c_void,
            ptr as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        buf[37] = '}' as WCHAR;
        buf[38] = 0;
        hres = CLSIDFromString(buf.as_ptr(), clsid);
    } else {
        return FALSE;
    }

    ((hres) >= 0) as BOOL
}
unsafe extern "C" fn get_elem_clsid(elem: *mut nsIDOMHTMLElement, clsid: *mut CLSID) -> BOOL {
    let mut val: *const PRUnichar = core::ptr::null();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;
    let mut ret: BOOL = FALSE;

    static mut classidW: [PRUnichar; 8] = [
        'c' as PRUnichar,
        'l' as PRUnichar,
        'a' as PRUnichar,
        's' as PRUnichar,
        's' as PRUnichar,
        'i' as PRUnichar,
        'd' as PRUnichar,
        0,
    ];

    nsres = get_elem_attr_value(
        elem,
        core::ptr::addr_of!(classidW) as *const PRUnichar,
        &mut val_str,
        &mut val,
    );
    if NS_SUCCEEDED(nsres) {
        if *val != 0 {
            ret = parse_classid(val, clsid);
        }
        nsAString_Finish(&mut val_str);
    }

    return ret;
}
unsafe extern "C" fn impl_from_IBindStatusCallback(iface: *mut IBindStatusCallback) -> *mut InstallCallback {
    let offset = core::ptr::addr_of!((*core::ptr::null_mut::<InstallCallback>()).IBindStatusCallback_iface) as usize;
    (iface as usize).wrapping_sub(offset) as *mut InstallCallback
}

unsafe extern "system" fn InstallCallback_QueryInterface(iface: *mut IBindStatusCallback, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IBindStatusCallback, riid) != 0 {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IWindowForBindingUI, riid) != 0 {
        *ppv = &raw mut (*This).IWindowForBindingUI_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn InstallCallback_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn InstallCallback_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }
    ref_0 as ULONG
}

unsafe extern "system" fn InstallCallback_OnStartBinding(iface: *mut IBindStatusCallback, dwReserved: DWORD, pib: *mut IBinding) -> HRESULT {
    let mut This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    return S_OK;
}

unsafe extern "system" fn InstallCallback_GetPriority(iface: *mut IBindStatusCallback, pnPriority: *mut LONG) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    let _ = This;
    let _ = pnPriority;
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallCallback_OnLowResource(iface: *mut IBindStatusCallback, dwReserved: DWORD) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    S_OK
}

unsafe extern "system" fn InstallCallback_OnProgress(iface: *mut IBindStatusCallback, ulProgress: ULONG, ulProgressMax: ULONG, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    let _ = (This, ulProgress, ulProgressMax, ulStatusCode, szStatusText);
    return S_OK;
}

unsafe extern "system" fn InstallCallback_OnStopBinding(iface: *mut IBindStatusCallback, hresult: HRESULT, szError: LPCWSTR) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    return S_OK;
}

unsafe extern "system" fn InstallCallback_GetBindInfo(iface: *mut IBindStatusCallback, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);

    *grfBINDF = BINDF_ASYNCHRONOUS;
    return S_OK;
}

unsafe extern "system" fn InstallCallback_OnDataAvailable(iface: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    ERR!(b"(%p)\n\0".as_ptr() as PCHAR, This);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallCallback_OnObjectAvailable(iface: *mut IBindStatusCallback, riid: *const GUID, punk: *mut IUnknown) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IBindStatusCallback(iface);
    ERR!(b"(%p)\n\0".as_ptr() as PCHAR, This);
    return E_NOTIMPL;
}
unsafe extern "C" fn impl_from_IWindowForBindingUI(iface: *mut IWindowForBindingUI) -> *mut InstallCallback {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(InstallCallback, IWindowForBindingUI_iface)) as *mut InstallCallback
}
unsafe extern "system" fn WindowForBindingUI_QueryInterface(iface: *mut IWindowForBindingUI, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IWindowForBindingUI(iface);
    return IBindStatusCallback_QueryInterface(&raw mut (*This).IBindStatusCallback_iface, riid, ppv);
}

unsafe extern "system" fn WindowForBindingUI_AddRef(iface: *mut IWindowForBindingUI) -> ULONG {
    let This: *mut InstallCallback = impl_from_IWindowForBindingUI(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn WindowForBindingUI_Release(iface: *mut IWindowForBindingUI) -> ULONG {
    let This: *mut InstallCallback = impl_from_IWindowForBindingUI(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn WindowForBindingUI_GetWindow(iface: *mut IWindowForBindingUI, rguidReason: *const GUID, phwnd: *mut HWND) -> HRESULT {
    let This: *mut InstallCallback = impl_from_IWindowForBindingUI(iface);
    *phwnd = core::ptr::null_mut();
    return S_OK;
}
unsafe extern "C" fn install_codebase(url: *const WCHAR) {
    let callback: *mut InstallCallback = heap_alloc(core::mem::size_of::<InstallCallback>() as _) as *mut InstallCallback;
    let mut bctx: *mut IBindCtx = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    if callback.is_null() {
        return;
    }
    (*callback).IBindStatusCallback_iface.lpVtbl = core::ptr::addr_of_mut!(InstallCallbackVtbl);
    (*callback).IWindowForBindingUI_iface.lpVtbl = core::ptr::addr_of!(WindowForBindingUIVtbl);
    (*callback).ref_ = 1;
    hres = CreateAsyncBindCtx(
        0,
        core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(bctx),
    );
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface));
    if hres < 0 {
        return;
    }
    hres = AsyncInstallDistributionUnit(
        core::ptr::null::<WCHAR>(),
        core::ptr::null::<WCHAR>(),
        core::ptr::null::<WCHAR>(),
        0,
        0,
        url,
        bctx,
        core::ptr::null_mut(),
        0,
    );
    IBindCtx_Release(bctx);
    if hres < 0 {
        WARN!(b"FAILED: %08x\n\0".as_ptr() as PCHAR, hres);
    }
}
unsafe extern "C" fn check_codebase(window: *mut HTMLInnerWindow, nselem: *mut nsIDOMHTMLElement) {
    let mut is_on_list: BOOL = FALSE;
    let mut iter: *mut install_entry_t = core::ptr::null_mut::<install_entry_t>();
    let mut val: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    static codebaseW: [PRUnichar; 9] = [
        'c' as u16,
        'o' as u16,
        'd' as u16,
        'e' as u16,
        'b' as u16,
        'a' as u16,
        's' as u16,
        'e' as u16,
        0,
    ];

    nsres = get_elem_attr_value(nselem, codebaseW.as_ptr(), &raw mut val_str, &raw mut val);
    if NS_SUCCEEDED(nsres) {
        if *val != 0 {
            hres = CoInternetCombineUrlEx(
                (*(*window).base.outer_window).uri,
                val,
                0,
                &raw mut uri,
                0,
            );
            if hres < 0 {
                uri = core::ptr::null_mut::<IUri>();
            }
        }
        nsAString_Finish(&raw mut val_str);
    }

    if uri.is_null() {
        return;
    }

    EnterCriticalSection(&raw mut cs_install_list);

    iter = (install_list.next as *mut u8)
        .sub(core::mem::offset_of!(install_entry_t, entry)) as *mut install_entry_t;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(install_list) {
        let mut eq: BOOL = 0;

        hres = IUri_IsEqual(uri, (*iter).uri, &raw mut eq);
        if hres >= 0 && eq != 0 {
            is_on_list = TRUE;
            break;
        } else {
            iter = ((*iter).entry.next as *mut u8)
                .sub(core::mem::offset_of!(install_entry_t, entry)) as *mut install_entry_t;
        }
    }

    if is_on_list == 0 {
        iter = heap_alloc(core::mem::size_of::<install_entry_t>()) as *mut install_entry_t;
        if !iter.is_null() {
            IUri_AddRef(uri);
            (*iter).uri = uri;

            list_add_tail(&raw mut install_list, &raw mut (*iter).entry);
        }
    }

    LeaveCriticalSection(&raw mut cs_install_list);

    if is_on_list == 0 {
        let mut display_uri: BSTR = core::ptr::null_mut::<OLECHAR>();

        hres = IUri_GetDisplayUri(uri, &raw mut display_uri);
        if hres >= 0 {
            install_codebase(display_uri as *const WCHAR);
            SysFreeString(display_uri);
        }
    }

    IUri_Release(uri);
}
unsafe extern "C" fn create_activex_object(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, clsid: *mut CLSID) -> *mut IUnknown {
    let mut cfex: *mut IClassFactoryEx = core::ptr::null_mut();
    let mut cf: *mut IClassFactory = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut policy: DWORD;
    let mut hres: HRESULT;

    if get_elem_clsid(nselem, clsid) == 0 {
        WARN!("Could not determine element CLSID\n");
        return core::ptr::null_mut();
    }

    policy = 0;
    hres = IInternetHostSecurityManager_ProcessUrlAction(
        core::ptr::addr_of_mut!((*doc).IInternetHostSecurityManager_iface),
        URLACTION_ACTIVEX_RUN,
        core::ptr::addr_of_mut!(policy) as *mut BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
        clsid as *mut BYTE,
        core::mem::size_of::<GUID>() as DWORD,
        0,
        0,
    );
    if hres < 0 || policy != URLPOLICY_ALLOW {
        WARN!("ProcessUrlAction returned %08x %x\n", hres, policy);
        return core::ptr::null_mut();
    }

    hres = CoGetClassObject(
        clsid,
        (CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER) as DWORD,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IClassFactory),
        core::ptr::addr_of_mut!(cf) as *mut LPVOID,
    );
    if hres == REGDB_E_CLASSNOTREG {
        check_codebase((*doc).window, nselem);
    }
    if hres < 0 {
        return core::ptr::null_mut();
    }

    hres = IClassFactory_QueryInterface(
        cf,
        core::ptr::addr_of!(IID_IClassFactoryEx),
        core::ptr::addr_of_mut!(cfex) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IClassFactoryEx_Release(cfex);
    }

    hres = IClassFactory_CreateInstance(
        cf,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(obj) as *mut *mut core::ffi::c_void,
    );
    IClassFactory_Release(cf);
    if hres < 0 {
        return core::ptr::null_mut();
    }

    obj
}
#[no_mangle]
pub unsafe extern "C" fn detach_plugin_host(host: *mut PluginHost) {
    let mut hres: HRESULT = 0;

    if (*host).doc.is_null() {
        return;
    }

    if !(*host).ip_object.is_null() {
        if (*host).ui_active != 0 {
            IOleInPlaceObject_UIDeactivate((*host).ip_object);
        }
        IOleInPlaceObject_InPlaceDeactivate((*host).ip_object);
    }

    if !(*host).plugin_unk.is_null() {
        let mut ole_obj: *mut IOleObject = core::ptr::null_mut();

        hres = IUnknown_QueryInterface(
            (*host).plugin_unk,
            &raw const IID_IOleObject,
            &raw mut ole_obj as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            if (*host).ip_object.is_null() {
                IOleObject_Close(ole_obj, OLECLOSE_NOSAVE);
            }
            IOleObject_SetClientSite(ole_obj, core::ptr::null_mut());
            IOleObject_Release(ole_obj);
        }
    }

    if !(*host).sink.is_null() {
        let mut cp_container: *mut IConnectionPointContainer = core::ptr::null_mut();
        let mut cp: *mut IConnectionPoint = core::ptr::null_mut();

        assert!(!(*host).plugin_unk.is_null());

        hres = IUnknown_QueryInterface(
            (*host).plugin_unk,
            &raw const IID_IConnectionPointContainer,
            &raw mut cp_container as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IConnectionPointContainer_FindConnectionPoint(
                cp_container,
                core::ptr::addr_of_mut!((*(*host).sink).iid),
                &raw mut cp,
            );
            IConnectionPointContainer_Release(cp_container);
            if hres >= 0 {
                IConnectionPoint_Unadvise(cp, (*(*host).sink).cookie);
                IConnectionPoint_Release(cp);
            }
        }

        (*(*host).sink).host = core::ptr::null_mut();
        IDispatch_Release(core::ptr::addr_of_mut!((*(*host).sink).IDispatch_iface));
        (*host).sink = core::ptr::null_mut();
    }

    release_plugin_ifaces(host);

    if !(*host).element.is_null() {
        (*(*host).element).plugin_host = core::ptr::null_mut();
        (*host).element = core::ptr::null_mut();
    }

    list_remove(core::ptr::addr_of_mut!((*host).entry));
    list_init(core::ptr::addr_of_mut!((*host).entry));
    (*host).doc = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn create_plugin_host(doc: *mut HTMLDocumentNode, container: *mut HTMLPluginContainer) -> HRESULT {
    let mut host: *mut PluginHost = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut clsid: CLSID = core::mem::zeroed();

    assert((*container).plugin_host.is_null());

    unk = create_activex_object(doc, (*container).element.nselem, &raw mut clsid);
    if unk.is_null() {
        return E_FAIL;
    }

    host = heap_alloc_zero(core::mem::size_of::<PluginHost>()) as *mut PluginHost;
    if host.is_null() {
        IUnknown_Release(unk);
        return E_OUTOFMEMORY;
    }

    (*host).IOleClientSite_iface.lpVtbl = &raw const OleClientSiteVtbl;
    (*host).IAdviseSinkEx_iface.lpVtbl = &raw const AdviseSinkExVtbl;
    (*host).IPropertyNotifySink_iface.lpVtbl = &raw const PropertyNotifySinkVtbl;
    (*host).IDispatch_iface.lpVtbl = &raw const DispatchVtbl;
    (*host).IOleInPlaceSiteEx_iface.lpVtbl = &raw const OleInPlaceSiteExVtbl;
    (*host).IOleControlSite_iface.lpVtbl = &raw const OleControlSiteVtbl;
    (*host).IBindHost_iface.lpVtbl = &raw const BindHostVtbl;
    (*host).IServiceProvider_iface.lpVtbl = &raw const ServiceProviderVtbl;

    (*host).ref_ = 1;

    (*host).plugin_unk = unk;
    (*host).clsid = clsid;

    (*host).doc = doc;
    list_add_tail(core::ptr::addr_of_mut!((*doc).plugin_hosts), core::ptr::addr_of_mut!((*host).entry));

    (*container).plugin_host = host;
    (*host).element = container;

    initialize_plugin_object(host);

    return S_OK;
}

// COM vtable tables — generated from pluginhost.c by vtbl_gen.py
/// pluginhost.c:640 `static const IDispatchVtbl PHCPDispatchVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PHCPDispatchVtbl: IDispatchVtbl = IDispatchVtbl {
    QueryInterface: Some(PHEventSink_QueryInterface),
    AddRef: Some(PHEventSink_AddRef),
    Release: Some(PHEventSink_Release),
    GetTypeInfoCount: Some(PHEventSink_GetTypeInfoCount),
    GetTypeInfo: Some(PHEventSink_GetTypeInfo),
    GetIDsOfNames: Some(PHEventSink_GetIDsOfNames),
    Invoke: Some(PHEventSink_Invoke),
};

/// pluginhost.c:992 `static const IOleClientSiteVtbl OleClientSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleClientSiteVtbl: IOleClientSiteVtbl = IOleClientSiteVtbl {
    QueryInterface: Some(PHClientSite_QueryInterface),
    AddRef: Some(PHClientSite_AddRef),
    Release: Some(PHClientSite_Release),
    SaveObject: Some(PHClientSite_SaveObject),
    GetMoniker: Some(PHClientSite_GetMoniker),
    GetContainer: Some(PHClientSite_GetContainer),
    ShowObject: Some(PHClientSite_ShowObject),
    OnShowWindow: Some(PHClientSite_OnShowWindow),
    RequestNewObjectLayout: Some(PHClientSite_RequestNewObjectLayout),
};

/// pluginhost.c:1063 `static const IAdviseSinkExVtbl AdviseSinkExVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AdviseSinkExVtbl: IAdviseSinkExVtbl = IAdviseSinkExVtbl {
    QueryInterface: Some(PHAdviseSinkEx_QueryInterface),
    AddRef: Some(PHAdviseSinkEx_AddRef),
    Release: Some(PHAdviseSinkEx_Release),
    OnDataChange: Some(PHAdviseSinkEx_OnDataChange),
    OnViewChange: Some(PHAdviseSinkEx_OnViewChange),
    OnRename: Some(PHAdviseSinkEx_OnRename),
    OnSave: Some(PHAdviseSinkEx_OnSave),
    OnClose: Some(PHAdviseSinkEx_OnClose),
    OnViewStatusChange: Some(PHAdviseSinkEx_OnViewStatusChange),
};

/// pluginhost.c:1123 `static const IPropertyNotifySinkVtbl PropertyNotifySinkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PropertyNotifySinkVtbl: IPropertyNotifySinkVtbl = IPropertyNotifySinkVtbl {
    QueryInterface: Some(PHPropertyNotifySink_QueryInterface),
    AddRef: Some(PHPropertyNotifySink_AddRef),
    Release: Some(PHPropertyNotifySink_Release),
    OnChanged: Some(PHPropertyNotifySink_OnChanged),
    OnRequestEdit: Some(PHPropertyNotifySink_OnRequestEdit),
};

/// pluginhost.c:1185 `static const IDispatchVtbl DispatchVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DispatchVtbl: IDispatchVtbl = IDispatchVtbl {
    QueryInterface: Some(PHDispatch_QueryInterface),
    AddRef: Some(PHDispatch_AddRef),
    Release: Some(PHDispatch_Release),
    GetTypeInfoCount: Some(PHDispatch_GetTypeInfoCount),
    GetTypeInfo: Some(PHDispatch_GetTypeInfo),
    GetIDsOfNames: Some(PHDispatch_GetIDsOfNames),
    Invoke: Some(PHDispatch_Invoke),
};

/// pluginhost.c:1398 `static const IOleInPlaceSiteExVtbl OleInPlaceSiteExVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceSiteExVtbl: IOleInPlaceSiteExVtbl = IOleInPlaceSiteExVtbl {
    QueryInterface: Some(PHInPlaceSite_QueryInterface),
    AddRef: Some(PHInPlaceSite_AddRef),
    Release: Some(PHInPlaceSite_Release),
    GetWindow: Some(PHInPlaceSite_GetWindow),
    ContextSensitiveHelp: Some(PHInPlaceSite_ContextSensitiveHelp),
    CanInPlaceActivate: Some(PHInPlaceSite_CanInPlaceActivate),
    OnInPlaceActivate: Some(PHInPlaceSite_OnInPlaceActivate),
    OnUIActivate: Some(PHInPlaceSite_OnUIActivate),
    GetWindowContext: Some(PHInPlaceSite_GetWindowContext),
    Scroll: Some(PHInPlaceSite_Scroll),
    OnUIDeactivate: Some(PHInPlaceSite_OnUIDeactivate),
    OnInPlaceDeactivate: Some(PHInPlaceSite_OnInPlaceDeactivate),
    DiscardUndoState: Some(PHInPlaceSite_DiscardUndoState),
    DeactivateAndUndo: Some(PHInPlaceSite_DeactivateAndUndo),
    OnPosRectChange: Some(PHInPlaceSite_OnPosRectChange),
    OnInPlaceActivateEx: Some(PHInPlaceSiteEx_OnInPlaceActivateEx),
    OnInPlaceDeactivateEx: Some(PHInPlaceSiteEx_OnInPlaceDeactivateEx),
    RequestUIActivate: Some(PHInPlaceSiteEx_RequestUIActivate),
};

/// pluginhost.c:1491 `static const IOleControlSiteVtbl OleControlSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleControlSiteVtbl: IOleControlSiteVtbl = IOleControlSiteVtbl {
    QueryInterface: Some(PHControlSite_QueryInterface),
    AddRef: Some(PHControlSite_AddRef),
    Release: Some(PHControlSite_Release),
    OnControlInfoChanged: Some(PHControlSite_OnControlInfoChanged),
    LockInPlaceActive: Some(PHControlSite_LockInPlaceActive),
    GetExtendedControl: Some(PHControlSite_GetExtendedControl),
    TransformCoords: Some(PHControlSite_TransformCoords),
    TranslateAcceleratorA: Some(PHControlSite_TranslateAccelerator),
    OnFocus: Some(PHControlSite_OnFocus),
    ShowPropertyFrame: Some(PHControlSite_ShowPropertyFrame),
};

/// pluginhost.c:1557 `static const IBindHostVtbl BindHostVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindHostVtbl: IBindHostVtbl = IBindHostVtbl {
    QueryInterface: Some(PHBindHost_QueryInterface),
    AddRef: Some(PHBindHost_AddRef),
    Release: Some(PHBindHost_Release),
    CreateMoniker: Some(PHBindHost_CreateMoniker),
    MonikerBindToStorage: Some(PHBindHost_MonikerBindToStorage),
    MonikerBindToObject: Some(PHBindHost_MonikerBindToObject),
};

/// pluginhost.c:1609 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(PHServiceProvider_QueryInterface),
    AddRef: Some(PHServiceProvider_AddRef),
    Release: Some(PHServiceProvider_Release),
    QueryService: Some(PHServiceProvider_QueryService),
};

/// pluginhost.c:1789 `static const IBindStatusCallbackVtbl InstallCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InstallCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(InstallCallback_QueryInterface),
    AddRef: Some(InstallCallback_AddRef),
    Release: Some(InstallCallback_Release),
    OnStartBinding: Some(InstallCallback_OnStartBinding),
    GetPriority: Some(InstallCallback_GetPriority),
    OnLowResource: Some(InstallCallback_OnLowResource),
    OnProgress: Some(InstallCallback_OnProgress),
    OnStopBinding: Some(InstallCallback_OnStopBinding),
    GetBindInfo: Some(InstallCallback_GetBindInfo),
    OnDataAvailable: Some(InstallCallback_OnDataAvailable),
    OnObjectAvailable: Some(InstallCallback_OnObjectAvailable),
};

/// pluginhost.c:1834 `static const IWindowForBindingUIVtbl WindowForBindingUIVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WindowForBindingUIVtbl: IWindowForBindingUIVtbl = IWindowForBindingUIVtbl {
    QueryInterface: Some(WindowForBindingUI_QueryInterface),
    AddRef: Some(WindowForBindingUI_AddRef),
    Release: Some(WindowForBindingUI_Release),
    GetWindow: Some(WindowForBindingUI_GetWindow),
};
