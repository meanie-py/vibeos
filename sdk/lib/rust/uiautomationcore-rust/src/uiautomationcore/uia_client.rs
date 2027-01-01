use crate::uiautomationcore::uia_main::UiaGetReservedNotSupportedValue;
use crate::uiautomationcore::uia_ids::UiaLookupId;
use crate::uiautomationcore::uia_provider::create_base_hwnd_provider;
use crate::uiautomationcore::uia_provider::create_msaa_provider;
use crate::uiautomationcore::uia_event::create_serverside_uia_event;
use crate::uiautomationcore::uia_utils::get_interface_in_git;
use crate::uiautomationcore::uia_utils::get_safearray_bounds;
use crate::uiautomationcore::uia_utils::get_safearray_dim_bounds;
use crate::uiautomationcore::uia_utils::register_interface_in_git;
use crate::uiautomationcore::uia_utils::uia_compare_safearrays;
use crate::uiautomationcore::uia_event::uia_event_add_provider_event_adviser;
use crate::uiautomationcore::uia_event::uia_event_add_serverside_event_adviser;
use crate::uiautomationcore::uia_event::uia_event_add_win_event_hwnd;
use crate::uiautomationcore::uia_provider::uia_lresult_from_node;
use crate::uiautomationcore::uia_ids::uia_pattern_info_from_id;
use crate::uiautomationcore::uia_ids::uia_prop_info_from_id;
use crate::uiautomationcore::uia_provider::uia_provider_thread_remove_node;
use crate::uiautomationcore::uia_provider::uia_stop_provider_thread;
use crate::uiautomationcore::uia_utils::unregister_interface_in_git;
use crate::uiautomationcore::uia_utils::write_runtime_id_base;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0599438CAD76: [u16; 3] = [0x003Bu16, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_0639853DD20F: [u16; 8] = [0x004Du16, 0x0065, 0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_091D5939E8F3: [u16; 14] = [
    0x0028u16, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E, 0x0074, 0x0020, 0x006C, 0x0069,
    0x006E, 0x006B, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_32822BD9F824: [u16; 3] = [0x0050u16, 0x0029, 0x0000];
pub static RUSTCONV_WSTR_37A67138F728: [u16; 24] = [
    0x005Bu16, 0x0070, 0x0069, 0x0064, 0x003A, 0x0025, 0x0064, 0x002C, 0x0070, 0x0072,
    0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x0049, 0x0064, 0x003A, 0x0025,
    0x0023, 0x0078, 0x0020, 0x0000,
];
pub static RUSTCONV_WSTR_43844D22F0E2: [u16; 8] = [0x004Eu16, 0x0065, 0x0073, 0x0074, 0x0065, 0x0064, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_49704C87FE97: [u16; 34] = [
    0x0020u16, 0x0028, 0x0075, 0x006E, 0x006D, 0x0061, 0x006E, 0x0061, 0x0067, 0x0065,
    0x0064, 0x003A, 0x0075, 0x0069, 0x0061, 0x0075, 0x0074, 0x006F, 0x006D, 0x0061,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0063, 0x006F, 0x0072, 0x0065, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_4D70F4A881C7: [u16; 2] = [0x003Au16, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_E4A39805F17C: [u16; 22] = [
    0x0055u16, 0x006E, 0x0069, 0x0064, 0x0065, 0x006E, 0x0074, 0x0069, 0x0066, 0x0069,
    0x0065, 0x0064, 0x0020, 0x0070, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_F16013A12CB2: [u16; 2] = [0x005Du16, 0x0000];
pub static RUSTCONV_WSTR_FB47CCC40FE6: [u16; 3] = [0x0025u16, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_027C5F5D6728: [u16; 9] = [0x004Fu16, 0x0076, 0x0065, 0x0072, 0x0072, 0x0069, 0x0064, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_0B2F264995C0: [u16; 10] = [0x004Eu16, 0x006F, 0x006E, 0x0063, 0x006C, 0x0069, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_378E1E35FE32: [u16; 5] = [0x0048u16, 0x0077, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_65AAD0D88944: [u16; 5] = [0x004Du16, 0x0061, 0x0069, 0x006E, 0x0000];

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

static mut UiaFalseCondition: UiaCondition = UiaCondition {
    ConditionType: ConditionType_False,
};

static mut prov_desc_type_str: [*const WCHAR; 4] = unsafe {
    [
        RUSTCONV_C2R_WSTR_027C5F5D6728.as_ptr(),
        RUSTCONV_C2R_WSTR_65AAD0D88944.as_ptr(),
        RUSTCONV_C2R_WSTR_0B2F264995C0.as_ptr(),
        RUSTCONV_C2R_WSTR_378E1E35FE32.as_ptr(),
    ]
};

static mut client_thread: uia_client_thread = uia_client_thread {
    mta_cookie: ::core::ptr::null::<CO_MTA_USAGE_COOKIE__>() as *mut CO_MTA_USAGE_COOKIE__,
    hthread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    hwnd: ::core::ptr::null::<HWND__>() as *mut HWND__,
    ref_: 0,
};

static mut client_thread_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut client_thread_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut client_thread_cs_debug.ProcessLocksList,
            Blink: &raw mut client_thread_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut client_thread_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const client_thread_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut uia_provider_callback: Option<UiaProviderCallback> = unsafe {
    Some(
        default_uia_provider_callback,
    )
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_node_array {
    pub nodes: *mut HUIANODE,
    pub node_count: i32,
    pub node_arr_size: SIZE_T,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_client_thread {
    pub mta_cookie: CO_MTA_USAGE_COOKIE,
    pub hthread: HANDLE,
    pub hwnd: HWND,
    pub ref_: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_get_node_prov_args {
    pub lr: LRESULT,
    pub unwrap: i32,
}

pub const WM_UIA_CLIENT_GET_NODE_PROV: u32 = 0x0400 + 1;

pub const WM_UIA_CLIENT_THREAD_STOP: u32 = 0x0400 + 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_nested_node_provider {
    pub IWineUiaProvider_iface: IWineUiaProvider,
    pub ref_: i32,
    pub nested_node: *mut IWineUiaNode,
}

pub const FRAGMENT_ROOT_NONCLIENT_TYPE_ID: i32 = 0x03;
pub const FRAGMENT_ROOT_MAIN_TYPE_ID: i32 = 0x04;
pub const FRAGMENT_ROOT_OVERRIDE_TYPE_ID: i32 = 0x05;

unsafe extern "C" fn clear_node_array(nodes: *mut uia_node_array) {
    if !(*nodes).nodes.is_null() {
        let mut i: ::core::ffi::c_int = 0;
        while i < (*nodes).node_count {
            UiaNodeRelease(*(*nodes).nodes.offset(i as isize));
            i += 1;
        }
        free((*nodes).nodes as *mut ::core::ffi::c_void);
    }
    memset(
        nodes as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<uia_node_array>() as size_t,
    );
}

unsafe extern "C" fn add_node_to_node_array(out_nodes: *mut uia_node_array, node: HUIANODE) -> HRESULT {
    if uia_array_reserve(
        &raw mut (*out_nodes).nodes as *mut *mut ::core::ffi::c_void,
        &raw mut (*out_nodes).node_arr_size,
        ((*out_nodes).node_count + 1) as SIZE_T,
        ::core::mem::size_of::<HUIANODE__>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    IWineUiaNode_AddRef(node as *mut IWineUiaNode);
    *(*out_nodes).nodes.offset((*out_nodes).node_count as isize) = node;
    (*out_nodes).node_count += 1;

    return S_OK;
}

unsafe extern "C" fn clear_uia_node_ptr_safearray(sa: *mut SAFEARRAY, elems: LONG) {
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: LONG = 0;
    while i < elems {
        hr = SafeArrayGetElement(sa, &mut i, &mut node as *mut HUIANODE as *mut core::ffi::c_void);
        if (hr < 0) {
            break;
        }
        UiaNodeRelease(node);
        i += 1;
    }
}

unsafe extern "C" fn create_uia_node_safearray(in_: *mut VARIANT, out: *mut VARIANT) {
    let mut i: LONG;
    let mut idx: LONG;
    let mut lbound: LONG = 0;
    let mut elems: LONG = 0;
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY;
    let mut hr: HRESULT = core::mem::zeroed();

    if (get_safearray_bounds((*in_).n1.n2.n3.parray, &mut lbound, &mut elems)) < 0 {
        return;
    }

    sa = SafeArrayCreateVector((VT_UINT_PTR) as u16, 0, elems as ULONG);
    if sa.is_null() {
        return;
    }

    i = 0;
    while i < elems {
        let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
        let mut unk: *mut IUnknown = core::ptr::null_mut();

        idx = lbound + i;
        hr = SafeArrayGetElement((*in_).n1.n2.n3.parray, &mut idx, &mut unk as *mut *mut IUnknown as *mut core::ffi::c_void);
        if hr < 0 {
            break;
        }

        hr = (*(*unk).lpVtbl).QueryInterface.unwrap_unchecked()(
            unk,
            &IID_IRawElementProviderSimple,
            &mut elprov as *mut *mut IRawElementProviderSimple as *mut *mut core::ffi::c_void,
        );
        (*(*unk).lpVtbl).Release.unwrap_unchecked()(unk);
        if hr < 0 {
            break;
        }

        hr = UiaNodeFromProvider(elprov, &mut node);
        if hr < 0 {
            break;
        }

        IRawElementProviderSimple_Release(elprov);
        hr = SafeArrayPutElement(sa, &mut i, &mut node as *mut HUIANODE as *mut core::ffi::c_void);
        if hr < 0 {
            break;
        }
        i += 1;
    }

    if hr < 0 {
        clear_uia_node_ptr_safearray(sa, elems);
        SafeArrayDestroy(sa);
        return;
    }

    (*out).n1.n2.vt = (VT_UINT_PTR | VT_ARRAY) as VARTYPE;
    (*out).n1.n2.n3.parray = sa;
}

unsafe extern "C" fn uia_node_ptr_to_unk_safearray(in_0: *mut VARIANT) {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut ubound: LONG = 0;
    let mut i: LONG = 0;
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = SafeArrayGetUBound(V_ARRAY!(in_0), 1, &mut ubound);
    'exit: {
        if hr < 0 {
            break 'exit;
        }

        sa = SafeArrayCreateVector(
            (VT_UNKNOWN) as u16,
            0,
            (ubound + 1) as ULONG,
        );
        if sa.is_null() {
            hr = E_FAIL;
            break 'exit;
        }

        i = 0;
        while i < (ubound + 1) {
            hr = SafeArrayGetElement(V_ARRAY!(in_0), &mut i, &mut node as *mut _ as *mut _);
            if hr < 0 {
                break;
            }

            hr = SafeArrayPutElement(sa, &mut i, node as *mut _);
            if hr < 0 {
                break;
            }

            UiaNodeRelease(node);
            i += 1;
        }
    }

    // exit:
    if hr < 0 {
        clear_uia_node_ptr_safearray(V_ARRAY!(in_0), ubound + 1);
        if !sa.is_null() {
            SafeArrayDestroy(sa);
        }
    }

    VariantClear(in_0);
    if hr >= 0 {
        V_VT!(in_0) = (VT_UNKNOWN | VT_ARRAY) as u16;
        V_ARRAY!(in_0) = sa;
    }
}

unsafe extern "C" fn get_hwnd_from_provider(elprov: *mut IRawElementProviderSimple) -> HWND {
    let mut host_prov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();
    let mut hwnd: HWND;

    hwnd = core::ptr::null_mut();
    VariantInit(core::ptr::addr_of_mut!(v));
    hr = IRawElementProviderSimple_get_HostRawElementProvider(elprov, core::ptr::addr_of_mut!(host_prov));
    if hr >= 0 && !host_prov.is_null() {
        hr = IRawElementProviderSimple_GetPropertyValue(host_prov, (UIA_NativeWindowHandlePropertyId) as PROPERTYID, core::ptr::addr_of_mut!(v));
        if hr >= 0 && (V_VT!(core::ptr::addr_of_mut!(v))) as u32 == VT_I4 {
            hwnd = UlongToHandle!(V_I4!(core::ptr::addr_of_mut!(v))) as HWND;
        }

        VariantClear(core::ptr::addr_of_mut!(v));
        IRawElementProviderSimple_Release(host_prov);
    }

    if IsWindow(hwnd) == 0 {
        hr = IRawElementProviderSimple_GetPropertyValue(elprov, (UIA_NativeWindowHandlePropertyId) as PROPERTYID, core::ptr::addr_of_mut!(v));
        if hr >= 0 && (V_VT!(core::ptr::addr_of_mut!(v))) as u32 == VT_I4 {
            hwnd = UlongToHandle!(V_I4!(core::ptr::addr_of_mut!(v))) as HWND;
        }
        VariantClear(core::ptr::addr_of_mut!(v));
    }

    hwnd
}

unsafe extern "C" fn get_provider_hwnd_fragment_root(
    elprov: *mut IRawElementProviderSimple,
    hwnd: *mut HWND,
) -> *mut IRawElementProviderSimple {
    let mut elroot: *mut IRawElementProviderFragmentRoot = core::ptr::null_mut();
    let mut elroot2: *mut IRawElementProviderFragmentRoot = core::ptr::null_mut();
    let mut elprov2: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut ret: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut depth: i32;

    *hwnd = core::ptr::null_mut();

    hr = IRawElementProviderSimple_QueryInterface(
        elprov,
        core::ptr::addr_of!(IID_IRawElementProviderFragment),
        &mut elfrag as *mut *mut IRawElementProviderFragment as *mut *mut core::ffi::c_void,
    );
    if (hr < 0) || elfrag.is_null() {
        return core::ptr::null_mut();
    }

    depth = 0;
    ret = core::ptr::null_mut();
    elroot = core::ptr::null_mut();
    elroot2 = core::ptr::null_mut();

    while depth < 10 {
        hr = IRawElementProviderFragment_get_FragmentRoot(elfrag, &mut elroot);
        IRawElementProviderFragment_Release(elfrag);
        if (hr < 0) || elroot.is_null() || (elroot == elroot2) {
            break;
        }

        hr = IRawElementProviderFragmentRoot_QueryInterface(
            elroot,
            core::ptr::addr_of!(IID_IRawElementProviderSimple),
            &mut elprov2 as *mut *mut IRawElementProviderSimple as *mut *mut core::ffi::c_void,
        );
        if (hr < 0) || elprov2.is_null() {
            break;
        }

        *hwnd = get_hwnd_from_provider(elprov2);
        if IsWindow(*hwnd) != 0 {
            ret = elprov2;
            break;
        }

        hr = IRawElementProviderSimple_QueryInterface(
            elprov2,
            core::ptr::addr_of!(IID_IRawElementProviderFragment),
            &mut elfrag as *mut *mut IRawElementProviderFragment as *mut *mut core::ffi::c_void,
        );
        IRawElementProviderSimple_Release(elprov2);
        if (hr < 0) || elfrag.is_null() {
            break;
        }

        if !elroot2.is_null() {
            IRawElementProviderFragmentRoot_Release(elroot2);
        }
        elroot2 = elroot;
        elroot = core::ptr::null_mut();
        depth += 1;
    }

    if !elroot.is_null() {
        IRawElementProviderFragmentRoot_Release(elroot);
    }
    if !elroot2.is_null() {
        IRawElementProviderFragmentRoot_Release(elroot2);
    }

    ret
}
#[no_mangle]
pub unsafe extern "C" fn get_node_provider_type_at_idx(node: *mut uia_node, idx: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: core::ffi::c_int;
    let mut prov_idx: core::ffi::c_int;

    prov_idx = 0;
    i = prov_idx;
    while ((i) as u32) < PROV_TYPE_COUNT {
        if !(*node).prov[i as usize].is_null() {
            if prov_idx == idx {
                return i;
            } else {
                prov_idx += 1;
            }
        }
        i += 1;
    }

    ERR!("Node %p has no provider at idx %d\n", node, idx);
    return 0;
}

unsafe extern "C" fn get_prop_val_from_node_provider(
    node: *mut IWineUiaNode,
    prop_info: *const uia_prop_info,
    idx: i32,
    out_val: *mut VARIANT,
) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = core::ptr::null_mut();
    let mut hr: HRESULT;

    VariantInit(out_val);
    hr = IWineUiaNode_get_provider(node, idx, &mut prov);
    if (hr < 0) {
        return hr;
    }

    hr = IWineUiaProvider_get_prop_val(prov, prop_info, out_val);
    IWineUiaProvider_Release(prov);

    return hr;
}

unsafe extern "C" fn get_prov_opts_from_node_provider(
    node: *mut IWineUiaNode,
    idx: i32,
    out_opts: *mut i32,
) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = core::ptr::null_mut();
    let mut hr: HRESULT;

    *out_opts = 0;
    hr = IWineUiaNode_get_provider(node, idx, &mut prov);
    if hr < 0 {
        return hr;
    }

    hr = IWineUiaProvider_get_prov_opts(prov, out_opts);
    IWineUiaProvider_Release(prov);

    hr
}

unsafe extern "C" fn get_has_parent_from_node_provider(
    mut node: *mut IWineUiaNode,
    mut idx: ::core::ffi::c_int,
    mut out_val: *mut BOOL,
) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = ::core::ptr::null_mut::<IWineUiaProvider>();
    let mut hr: HRESULT = 0;
    *out_val = (FALSE as i32);
    hr = IWineUiaNode_get_provider(node, idx, &raw mut prov);
    if ((FAILED!(hr)) != 0) {
        return hr;
    }
    hr = IWineUiaProvider_has_parent(prov, out_val);
    IWineUiaProvider_Release(prov);
    return hr;
}

unsafe extern "C" fn get_navigate_from_node_provider(
    node: *mut IWineUiaNode,
    idx: ::core::ffi::c_int,
    nav_dir: ::core::ffi::c_int,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = core::ptr::null_mut::<IWineUiaProvider>();
    let mut hr: HRESULT = 0;
    VariantInit(ret_val);
    hr = IWineUiaNode_get_provider(node, idx, &raw mut prov);
    if hr < 0 as HRESULT {
        return hr;
    }
    hr = IWineUiaProvider_navigate(prov, nav_dir, ret_val);
    IWineUiaProvider_Release(prov);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn get_focus_from_node_provider(node: *mut IWineUiaNode, idx: ::core::ffi::c_int, flags: LONG, ret_val: *mut VARIANT) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = ::core::ptr::null_mut::<IWineUiaProvider>();
    let mut hr: HRESULT = 0;
    VariantInit(ret_val);
    hr = IWineUiaNode_get_provider(node, idx, &raw mut prov);
    if ((hr) < 0) {
        return hr;
    }
    hr = IWineUiaProvider_get_focus(prov, flags, ret_val);
    IWineUiaProvider_Release(prov);
    return hr;
}

unsafe extern "C" fn attach_event_to_node_provider(
    mut node: *mut IWineUiaNode,
    mut idx: ::core::ffi::c_int,
    mut huiaevent: HUIAEVENT,
) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = ::core::ptr::null_mut::<IWineUiaProvider>();
    let mut hr: HRESULT = 0;
    hr = IWineUiaNode_get_provider(node, idx, &raw mut prov);
    if hr < 0 as HRESULT {
        return hr;
    }
    hr = IWineUiaProvider_attach_event(prov, huiaevent as LONG_PTR);
    IWineUiaProvider_Release(prov);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn respond_to_win_event_on_node_provider(node: *mut IWineUiaNode, idx: ::core::ffi::c_int, win_event: DWORD, hwnd: HWND, obj_id: LONG, child_id: LONG, sink: *mut IProxyProviderWinEventSink) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IWineUiaNode_get_provider(node, idx, &mut prov);
    if ((hr) < 0) {
        return hr;
    }

    hr = IWineUiaProvider_respond_to_win_event(prov, win_event, HandleToUlong!(hwnd), obj_id, child_id, sink);
    IWineUiaProvider_Release(prov);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_node_from_node_provider(node: *mut IWineUiaNode, idx: ::core::ffi::c_int, flags: LONG, ret_val: *mut VARIANT) -> HRESULT {
    let mut prov: *mut IWineUiaProvider = ::core::ptr::null_mut::<IWineUiaProvider>();
    let mut hr: HRESULT = 0;
    VariantInit(ret_val);
    hr = IWineUiaNode_get_provider(node, idx, &raw mut prov);
    if ((hr) < 0) {
        return hr;
    }
    hr = IWineUiaProvider_create_node_from_prov(prov, flags, ret_val);
    IWineUiaProvider_Release(prov);
    return hr;
}

unsafe extern "system" fn uia_node_QueryInterface(iface: *mut IWineUiaNode, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IWineUiaNode) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IWineUiaNode_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_node_AddRef(iface: *mut IWineUiaNode) -> ULONG {
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*node).ref_) as ULONG;
    return ref_;
}
unsafe extern "system" fn uia_node_Release(iface: *mut IWineUiaNode) -> ULONG {
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*node).ref_ as *mut ::core::ffi::c_long) as ULONG;
    WINE_TRACE!("%p, refcount %ld\n", node, ref_0);
    if ref_0 == 0 {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < PROV_TYPE_COUNT as ::core::ffi::c_int {
            if (*node).git_cookie[i as usize] != 0 {
                if unregister_interface_in_git((*node).git_cookie[i as usize]) < 0 as HRESULT {
                    WINE_WARN!("Failed to get revoke provider interface from GIT\n");
                }
            }
            if !(*node).prov[i as usize].is_null() {
                IWineUiaProvider_Release((*node).prov[i as usize]);
            }
            i += 1;
        }
        if list_empty(&raw mut (*node).prov_thread_list_entry) == 0 {
            uia_provider_thread_remove_node(iface as HUIANODE);
        }
        if !((*node).nested_node == 0) {
            uia_stop_provider_thread();
        }
        free(node as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn uia_node_get_provider(iface: *mut IWineUiaNode, idx: i32, out_prov: *mut *mut IWineUiaProvider) -> HRESULT {
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);
    let mut prov_type: i32;

    *out_prov = core::ptr::null_mut();
    if (*node).disconnected != 0 {
        return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
    }

    if idx >= (*node).prov_count {
        return E_INVALIDARG;
    }

    prov_type = get_node_provider_type_at_idx(node, idx);
    if (*node).git_cookie[prov_type as usize] != 0 {
        let mut prov: *mut IWineUiaProvider = core::ptr::null_mut();
        let mut hr: HRESULT;

        hr = get_interface_in_git(&raw const IID_IWineUiaProvider, (*node).git_cookie[prov_type as usize], &raw mut prov as *mut *mut IUnknown);
        if 0 > hr {
            return hr;
        }

        *out_prov = prov;
    } else {
        *out_prov = (*node).prov[prov_type as usize];
        IWineUiaProvider_AddRef((*node).prov[prov_type as usize]);
    }

    return S_OK;
}
unsafe extern "system" fn uia_node_get_prop_val(
    iface: *mut IWineUiaNode,
    prop_guid: *const GUID,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let prop_id: i32 = UiaLookupId(AutomationIdentifierType_Property, prop_guid);
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);
    let hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    if (*node).disconnected != 0 {
        VariantInit(ret_val);
        return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
    }

    hr = UiaGetPropertyValue(iface as HUIANODE, prop_id, &mut v);

    /* VT_UNKNOWN is UiaGetReservedNotSupported value, no need to marshal it. */
    if (V_VT!(&mut v)) as u32 == VT_UNKNOWN {
        V_VT!(ret_val) = (VT_EMPTY) as u16;
    } else {
        *ret_val = v;
    }

    hr
}

unsafe extern "system" fn uia_node_disconnect(iface: *mut IWineUiaNode) -> HRESULT {
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);
    let mut prov_type: i32;

    if (*node).disconnected != 0 {
        ERR!("Attempted to disconnect node which was already disconnected.\n");
        return E_FAIL;
    }

    /* Nested nodes can only have one provider. */
    prov_type = get_node_provider_type_at_idx(node, 0);
    if (*node).git_cookie[prov_type as usize] != 0 {
        if unregister_interface_in_git((*node).git_cookie[prov_type as usize]) < 0 {
            WARN!("Failed to get revoke provider interface from GIT\n");
        }
        (*node).git_cookie[prov_type as usize] = 0;
    }

    IWineUiaProvider_Release((*node).prov[prov_type as usize]);
    (*node).prov[prov_type as usize] = core::ptr::null_mut();

    (*node).disconnected = (TRUE as i32);
    (*node).prov_count = 0;

    S_OK
}
unsafe extern "system" fn uia_node_get_hwnd(
    iface: *mut IWineUiaNode,
    out_hwnd: *mut ULONG,
) -> HRESULT {
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);

    *out_hwnd = HandleToUlong!((*node).hwnd as *const core::ffi::c_void) as ULONG;

    return S_OK;
}

unsafe extern "system" fn uia_node_attach_event(
    iface: *mut IWineUiaNode,
    proc_id: LONG,
    event_cookie: LONG,
    ret_event: *mut *mut IWineUiaEvent,
) -> HRESULT {
    let node: *mut uia_node = impl_from_IWineUiaNode(iface);
    let mut event: *mut uia_event = core::ptr::null_mut();
    let mut old_event_advisers_count: core::ffi::c_int;
    let mut hr: HRESULT;

    *ret_event = core::ptr::null_mut();
    hr = create_serverside_uia_event(&mut event, proc_id, event_cookie);
    if hr < 0 {
        return hr;
    }

    /* Newly created serverside event. */
    if hr == S_OK {
        *ret_event = &mut (*event).IWineUiaEvent_iface;
    }

    old_event_advisers_count = (*event).event_advisers_count;
    hr = attach_event_to_node_provider(iface, 0, event as HUIAEVENT);
    if hr < 0 {
        IWineUiaEvent_Release(&mut (*event).IWineUiaEvent_iface);
        *ret_event = core::ptr::null_mut();
        return hr;
    }

    /*
     * Pre-existing serverside event that has already had its initial
     * advise call and gotten event data - if we've got new advisers, we need
     * to advise them here.
     */
    if (*ret_event).is_null()
        && (*event).event_id != 0
        && (*event).event_advisers_count != old_event_advisers_count
    {
        hr = IWineUiaEvent_advise_events(
            &mut (*event).IWineUiaEvent_iface,
            (TRUE) as BOOL,
            old_event_advisers_count as LONG,
        );
    }

    hr
}

unsafe extern "C" fn unsafe_impl_from_IWineUiaNode(iface: *mut IWineUiaNode) -> *mut uia_node {
    if iface.is_null() || ((*iface).lpVtbl != &raw const uia_node_vtbl) {
        return core::ptr::null_mut();
    }

    return (iface as *mut u8).sub(core::mem::offset_of!(uia_node, IWineUiaNode_iface)) as *mut uia_node;
}

unsafe extern "C" fn create_uia_node(
    out_node: *mut *mut uia_node,
    node_flags: ::core::ffi::c_int,
) -> HRESULT {
    let mut node: *mut uia_node = ::core::ptr::null_mut::<uia_node>();
    *out_node = ::core::ptr::null_mut::<uia_node>();
    node = calloc(1 as size_t, ::core::mem::size_of::<uia_node>() as size_t) as *mut uia_node;
    if node.is_null() {
        return E_OUTOFMEMORY;
    }
    (*node).IWineUiaNode_iface.lpVtbl = &raw const uia_node_vtbl;
    list_init(&raw mut (*node).prov_thread_list_entry);
    list_init(&raw mut (*node).node_map_list_entry);
    (*node).ref_ = 1 as LONG;
    if node_flags & NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS as ::core::ffi::c_int != 0 {
        (*node).ignore_clientside_hwnd_provs = TRUE as BOOL;
    }
    if node_flags & NODE_FLAG_NO_PREPARE as ::core::ffi::c_int != 0 {
        (*node).no_prepare = TRUE as BOOL;
    }
    if node_flags & NODE_FLAG_IGNORE_COM_THREADING as ::core::ffi::c_int != 0 {
        (*node).ignore_com_threading = TRUE as BOOL;
    }
    *out_node = node;
    return S_OK;
}

unsafe extern "C" fn prepare_uia_node(node: *mut uia_node) -> HRESULT {
    let mut i: ::core::ffi::c_int;
    let mut prov_idx: ::core::ffi::c_int;
    let mut hr: HRESULT;

    if (*node).no_prepare != 0 {
        return S_OK;
    }

    /* Get the provider index for the provider that created the node. */
    i = 0;
    prov_idx = 0;
    while ((i) as u32) < PROV_TYPE_COUNT {
        if i == (*node).creator_prov_type {
            (*node).creator_prov_idx = prov_idx;
            break;
        } else if !(*node).prov[i as usize].is_null() {
            prov_idx += 1;
        }
        i += 1;
    }

    /*
     * HUIANODEs can only have one 'parent link' provider, which handles
     * parent and sibling navigation for the entire HUIANODE. Each provider is
     * queried for a parent in descending order, starting with the override
     * provider. The first provider to have a valid parent is made parent
     * link. If no providers return a valid parent, the provider at index 0
     * is made parent link by default.
     */
    i = 0;
    prov_idx = 0;
    while ((i) as u32) < PROV_TYPE_COUNT {
        let mut has_parent: BOOL = core::mem::zeroed();

        if (*node).prov[i as usize].is_null() {
            i += 1;
            continue;
        }

        hr = get_has_parent_from_node_provider(&raw mut (*node).IWineUiaNode_iface, prov_idx, &raw mut has_parent);
        if hr >= 0 && has_parent != 0 {
            (*node).parent_link_idx = prov_idx;
            break;
        }

        prov_idx += 1;
        i += 1;
    }

    if (*node).ignore_com_threading != 0 {
        return S_OK;
    }

    i = 0;
    while ((i) as u32) < PROV_TYPE_COUNT {
        let mut prov_opts: ProviderOptions = core::mem::zeroed();
        let mut prov: *mut uia_provider;
        let mut hr: HRESULT;

        /* Only regular providers need to be queried for UseComThreading. */
        if (*node).prov[i as usize].is_null() || is_nested_node_provider((*node).prov[i as usize]) != 0 {
            i += 1;
            continue;
        }

        prov = impl_from_IWineUiaProvider((*node).prov[i as usize]);
        hr = IRawElementProviderSimple_get_ProviderOptions((*prov).elprov, &raw mut prov_opts);
        if hr < 0 {
            i += 1;
            continue;
        }

        /*
        * If the UseComThreading ProviderOption is specified, all calls to the
        * provided IRawElementProviderSimple need to respect the apartment type
        * of the thread that creates the HUIANODE. i.e, if it's created in an
        * STA, and the HUIANODE is used in an MTA, we need to provide a proxy.
        */
        if prov_opts & ProviderOptions_UseComThreading != 0 {
            hr = register_interface_in_git(
                &raw mut (*prov).IWineUiaProvider_iface as *mut IUnknown,
                &raw const IID_IWineUiaProvider,
                (&raw mut (*node).git_cookie as *mut DWORD).offset(i as isize) as *mut DWORD,
            );
            if hr < 0 {
                return hr;
            }
        }
        i += 1;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn clone_uia_node(in_node: HUIANODE, out_node: *mut HUIANODE) -> HRESULT {
    let in_node_data: *mut uia_node = impl_from_IWineUiaNode(in_node as *mut IWineUiaNode);
    let mut node: *mut uia_node = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut i: i32;

    *out_node = core::ptr::null_mut();
    if (*in_node_data).nested_node != 0 {
        WINE_FIXME!("Cloning of nested nodes currently unimplemented\n");
        return E_NOTIMPL;
    }

    i = 0;
    while ((i) as u32) < PROV_TYPE_COUNT {
        if !(*in_node_data).prov[i as usize].is_null()
            && is_nested_node_provider((*in_node_data).prov[i as usize]) != 0
        {
            return E_NOTIMPL;
        }
        i += 1;
    }

    hr = create_uia_node(&mut node, 0);
    if hr < 0 {
        return hr;
    }

    (*node).hwnd = (*in_node_data).hwnd;
    i = 0;
    while ((i) as u32) < PROV_TYPE_COUNT {
        let mut in_prov_data: *mut uia_provider = core::ptr::null_mut();

        if (*in_node_data).prov[i as usize].is_null() {
            i += 1;
            continue;
        }

        in_prov_data = impl_from_IWineUiaProvider((*in_node_data).prov[i as usize]);
        hr = create_wine_uia_provider(node, (*in_prov_data).elprov, i);
        if hr < 0 {
            // goto exit
            IWineUiaNode_Release(&mut (*node).IWineUiaNode_iface);
            return hr;
        }

        if (*in_node_data).git_cookie[i as usize] != 0 {
            hr = register_interface_in_git(
                (*node).prov[i as usize] as *mut IUnknown,
                &IID_IWineUiaProvider,
                &mut (*node).git_cookie[i as usize],
            );
            if hr < 0 {
                // goto exit
                IWineUiaNode_Release(&mut (*node).IWineUiaNode_iface);
                return hr;
            }
        }
        i += 1;
    }

    (*node).parent_link_idx = (*in_node_data).parent_link_idx;
    (*node).creator_prov_idx = (*in_node_data).creator_prov_idx;
    (*node).creator_prov_type = (*in_node_data).creator_prov_type;

    *out_node = &mut (*node).IWineUiaNode_iface as *mut _ as HUIANODE;
    WINE_TRACE!("Created clone node %p from node %p\n", *out_node, in_node);

    // exit:
    if hr < 0 {
        IWineUiaNode_Release(&mut (*node).IWineUiaNode_iface);
    }
    hr
}

unsafe extern "C" fn node_creator_is_parent_link(node: *mut uia_node) -> BOOL {
    if (*node).creator_prov_idx == (*node).parent_link_idx {
        return (TRUE) as BOOL;
    } else {
        return (FALSE) as BOOL;
    }
}

unsafe extern "C" fn get_sibling_from_node_provider(
    node: *mut uia_node,
    prov_idx: ::core::ffi::c_int,
    nav_dir: ::core::ffi::c_int,
    out_node: *mut VARIANT,
) -> HRESULT {
    let mut tmp_node: HUIANODE = ::core::ptr::null_mut::<HUIANODE__>();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    hr = get_navigate_from_node_provider(
        core::ptr::addr_of_mut!((*node).IWineUiaNode_iface),
        prov_idx,
        nav_dir,
        core::ptr::addr_of_mut!(v),
    );
    if hr < 0 {
        return hr;
    }

    hr = UiaHUiaNodeFromVariant(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(tmp_node));
    if hr < 0 {
        'exit: {
            if !tmp_node.is_null() {
                *out_node = v;
            }
            return S_OK;
        }
    }

    while true {
        let node_data: *mut uia_node = impl_from_IWineUiaNode(tmp_node as *mut IWineUiaNode);

        /*
         * If our sibling provider is the parent link of it's HUIANODE, then
         * it is a valid sibling of this node.
         */
        if node_creator_is_parent_link(node_data) != 0 {
            break;
        }

        /*
         * If our sibling provider is not the parent link of it's HUIANODE, we
         * need to try the next sibling.
         */
        hr = get_navigate_from_node_provider(
            tmp_node as *mut IWineUiaNode,
            (*node_data).creator_prov_idx,
            nav_dir,
            core::ptr::addr_of_mut!(v),
        );
        UiaNodeRelease(tmp_node);
        if hr < 0 {
            return hr;
        }

        tmp_node = ::core::ptr::null_mut::<HUIANODE__>();
        hr = UiaHUiaNodeFromVariant(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(tmp_node));
        if hr < 0 {
            break;
        }
    }

    if !tmp_node.is_null() {
        *out_node = v;
    }

    S_OK
}

unsafe extern "C" fn get_child_for_node(node: *mut uia_node, start_prov_idx: i32, nav_dir: i32, out_node: *mut VARIANT) -> HRESULT {
    let mut prov_idx: i32 = start_prov_idx;
    let mut tmp_node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    while (prov_idx >= 0) && (prov_idx < (*node).prov_count) {
        let mut node_data: *mut uia_node;

        hr = get_navigate_from_node_provider(&raw mut (*node).IWineUiaNode_iface, prov_idx, nav_dir, &raw mut v);
        if hr < 0 {
            return hr;
        }

        if nav_dir == NavigateDirection_FirstChild as i32 {
            prov_idx -= 1;
        } else {
            prov_idx += 1;
        }

        /* If we failed to get a child, try the next provider. */
        hr = UiaHUiaNodeFromVariant(&raw mut v, &raw mut tmp_node);
        if hr < 0 {
            continue;
        }

        node_data = impl_from_IWineUiaNode(tmp_node as *mut IWineUiaNode);

        /* This child is the parent link of its node, so we can return it. */
        if node_creator_is_parent_link(node_data) != 0 {
            break;
        }

        /*
         * If the first child provider isn't the parent link of it's HUIANODE,
         * we need to check the child provider for any valid siblings.
         */
        if nav_dir == NavigateDirection_FirstChild as i32 {
            hr = get_sibling_from_node_provider(node_data, (*node_data).creator_prov_idx,
                    NavigateDirection_NextSibling as i32, &raw mut v);
        } else {
            hr = get_sibling_from_node_provider(node_data, (*node_data).creator_prov_idx,
                    NavigateDirection_PreviousSibling as i32, &raw mut v);
        }

        UiaNodeRelease(tmp_node);
        if hr < 0 {
            return hr;
        }

        /* If we got a valid sibling from the child provider, return it. */
        hr = UiaHUiaNodeFromVariant(&raw mut v, &raw mut tmp_node);
        if hr >= 0 {
            break;
        }
    }

    if !tmp_node.is_null() {
        *out_node = v;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn navigate_uia_node(node: *mut uia_node, nav_dir: ::core::ffi::c_int, out_node: *mut HUIANODE) -> HRESULT {
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    *out_node = core::ptr::null_mut();

    VariantInit(&mut v);
    match nav_dir {
        x if x == NavigateDirection_FirstChild as i32 || x == NavigateDirection_LastChild as i32 => {
            if nav_dir == NavigateDirection_FirstChild as i32 {
                hr = get_child_for_node(node, (*node).prov_count - 1, nav_dir, &mut v);
            } else {
                hr = get_child_for_node(node, 0, nav_dir, &mut v);
            }
            if hr < 0 {
                WARN!("Child navigation failed with hr %#lx\n", hr);
            }
        }
        x if x == NavigateDirection_NextSibling as i32 || x == NavigateDirection_PreviousSibling as i32 => {
            let mut node_data: *mut uia_node;
            let mut parent: HUIANODE = core::mem::zeroed();
            let mut tmp: VARIANT = core::mem::zeroed();

            hr = get_sibling_from_node_provider(node, (*node).parent_link_idx, nav_dir, &mut v);
            if hr < 0 {
                WARN!("Sibling navigation failed with hr %#lx\n", hr);
            } else if (V_VT!(&mut v)) as u32 == VT_EMPTY {
                hr = get_navigate_from_node_provider(&mut (*node).IWineUiaNode_iface, (*node).parent_link_idx,
                        NavigateDirection_Parent as i32, &mut tmp);
                if hr < 0 {
                    WARN!("Parent navigation failed with hr %#lx\n", hr);
                } else {
                    hr = UiaHUiaNodeFromVariant(&mut tmp, &mut parent);
                    if hr >= 0 {
                        node_data = impl_from_IWineUiaNode(parent as *mut IWineUiaNode);
                        if (*node_data).prov_count > 1 {
                            if nav_dir == NavigateDirection_NextSibling as i32 {
                                hr = get_child_for_node(node_data, (*node_data).creator_prov_idx - 1,
                                        NavigateDirection_FirstChild as i32, &mut v);
                            } else {
                                hr = get_child_for_node(node_data, (*node_data).creator_prov_idx + 1,
                                        NavigateDirection_LastChild as i32, &mut v);
                            }
                        }
                        UiaNodeRelease(parent);
                    }
                }
            }
        }
        x if x == NavigateDirection_Parent as i32 => {
            hr = get_navigate_from_node_provider(&mut (*node).IWineUiaNode_iface, (*node).parent_link_idx, nav_dir, &mut v);
            if hr < 0 {
                WARN!("Parent navigation failed with hr %#lx\n", hr);
            }
        }
        _ => {
            WARN!("Invalid NavigateDirection %d\n", nav_dir);
            return E_INVALIDARG;
        }
    }

    if (V_VT!(&mut v)) as u32 != VT_EMPTY {
        hr = UiaHUiaNodeFromVariant(&mut v, out_node);
        if hr < 0 {
            WARN!("UiaHUiaNodeFromVariant failed with hr %#lx\n", hr);
        }
    }

    S_OK
}

unsafe extern "C" fn conditional_navigate_uia_node(node: *mut uia_node, nav_dir: i32, cond: *mut UiaCondition, out_node: *mut HUIANODE) -> HRESULT {
    let mut hr: HRESULT = core::mem::zeroed();
    *out_node = core::ptr::null_mut();
    'sw: {
        match nav_dir {
            x if x == NavigateDirection_Parent as i32 => {
                let mut node_data: *mut uia_node = node;
                let mut parent: HUIANODE = core::ptr::null_mut();
                IWineUiaNode_AddRef(core::ptr::addr_of_mut!((*node_data).IWineUiaNode_iface));
                while true {
                    hr = navigate_uia_node(node_data, NavigateDirection_Parent as i32, &mut parent);
                    if (hr < 0) || parent.is_null() {
                        break;
                    }
                    hr = uia_condition_check(parent, cond);
                    if hr < 0 {
                        UiaNodeRelease(parent);
                        break;
                    }
                    if uia_condition_matched(hr) != 0 {
                        *out_node = parent;
                        break;
                    }
                    IWineUiaNode_Release(core::ptr::addr_of_mut!((*node_data).IWineUiaNode_iface));
                    node_data = unsafe_impl_from_IWineUiaNode(parent as *mut IWineUiaNode);
                }
                IWineUiaNode_Release(core::ptr::addr_of_mut!((*node_data).IWineUiaNode_iface));
                break 'sw;
            }
            x if x == NavigateDirection_NextSibling as i32
                || x == NavigateDirection_PreviousSibling as i32
                || x == NavigateDirection_FirstChild as i32
                || x == NavigateDirection_LastChild as i32 =>
            {
                if (*cond).ConditionType != ConditionType_True {
                    return E_NOTIMPL;
                }
                hr = navigate_uia_node(node, nav_dir, out_node);
                break 'sw;
            }
            _ => {
                WARN!("Invalid NavigateDirection %d\n", nav_dir);
                return E_INVALIDARG;
            }
        }
    }
    hr
}

unsafe extern "C" fn traverse_uia_node_tree_siblings(huianode: HUIANODE, ascending_stop_cond: *mut UiaCondition, dir: i32, at_root_level: BOOL, out_node: *mut HUIANODE) -> HRESULT {
    let mut node: *mut uia_node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut node2: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT = core::mem::zeroed();

    *out_node = core::ptr::null_mut();

    IWineUiaNode_AddRef(core::ptr::addr_of_mut!((*node).IWineUiaNode_iface));
    while true {
        hr = navigate_uia_node(node, dir, &mut node2);
        if hr < 0 || !node2.is_null() || at_root_level == 0 {
            break;
        }

        hr = navigate_uia_node(node, NavigateDirection_Parent as i32, &mut node2);
        if hr < 0 || node2.is_null() {
            break;
        }

        hr = uia_condition_check(node2, ascending_stop_cond);
        if hr < 0 || uia_condition_matched(hr) != 0 {
            UiaNodeRelease(node2);
            node2 = core::ptr::null_mut();
            break;
        }

        IWineUiaNode_Release(core::ptr::addr_of_mut!((*node).IWineUiaNode_iface));
        node = unsafe_impl_from_IWineUiaNode(node2 as *mut IWineUiaNode);
    }

    IWineUiaNode_Release(core::ptr::addr_of_mut!((*node).IWineUiaNode_iface));
    *out_node = node2;

    return hr;
}

unsafe extern "C" fn traverse_uia_node_tree(huianode: HUIANODE, view_cond: *mut UiaCondition, search_cond: *mut UiaCondition, pre_sibling_nav_stop_cond: *mut UiaCondition, ascending_stop_cond: *mut UiaCondition, traversal_opts: i32, at_root_level: BOOL, find_first: BOOL, root_found: *mut BOOL, max_depth: i32, cur_depth: *mut i32, out_nodes: *mut uia_node_array) -> HRESULT {
    let mut node: HUIANODE = huianode;
    let mut hr: HRESULT = core::mem::zeroed();

    while true {
        let node_data: *mut uia_node = unsafe_impl_from_IWineUiaNode(node as *mut IWineUiaNode);
        let mut incr_depth: BOOL = (FALSE) as BOOL;
        let mut node2: HUIANODE = core::ptr::null_mut();

        hr = uia_condition_check(node, view_cond);
        if hr < 0 {
            break;
        }

        if uia_condition_matched(hr) != 0 {
            incr_depth = (TRUE) as BOOL;

            if *root_found != 0 {
                hr = uia_condition_check(node, search_cond);
                if hr < 0 {
                    break;
                }

                if uia_condition_matched(hr) != 0 {
                    hr = add_node_to_node_array(out_nodes, node);
                    if hr < 0 {
                        break;
                    }

                    if find_first != 0 {
                        hr = S_FALSE;
                        break;
                    }
                }
            }

            *root_found = (TRUE as i32);
        }

        if incr_depth != 0 {
            *cur_depth += 1;
        }

        if max_depth < 0 || *cur_depth <= max_depth {
            if traversal_opts & TreeTraversalOptions_LastToFirstOrder as i32 != 0 {
                hr = navigate_uia_node(node_data, NavigateDirection_LastChild as i32, &mut node2);
            } else {
                hr = navigate_uia_node(node_data, NavigateDirection_FirstChild as i32, &mut node2);
            }

            if hr >= 0 && !node2.is_null() {
                hr = traverse_uia_node_tree(node2, view_cond, search_cond, pre_sibling_nav_stop_cond, ascending_stop_cond,
                        traversal_opts, (FALSE) as BOOL, find_first, root_found, max_depth, cur_depth, out_nodes);
            }

            if hr < 0 || hr == S_FALSE {
                break;
            }
        }

        if incr_depth != 0 {
            *cur_depth -= 1;
        }

        hr = uia_condition_check(node, pre_sibling_nav_stop_cond);
        if hr < 0 || uia_condition_matched(hr) != 0 {
            break;
        }

        if traversal_opts & TreeTraversalOptions_LastToFirstOrder as i32 != 0 {
            hr = traverse_uia_node_tree_siblings(node, ascending_stop_cond, NavigateDirection_PreviousSibling as i32,
                    at_root_level, &mut node2);
        } else {
            hr = traverse_uia_node_tree_siblings(node, ascending_stop_cond, NavigateDirection_NextSibling as i32,
                    at_root_level, &mut node2);
        }

        if hr < 0 || node2.is_null() {
            break;
        }

        UiaNodeRelease(node);
        node = node2;
    }

    UiaNodeRelease(node);

    hr
}

unsafe extern "C" fn bstrcat_realloc(bstr: *mut BSTR, cat_str: *const WCHAR) -> HRESULT {
    if SysReAllocStringLen(bstr, core::ptr::null(), SysStringLen(*bstr).wrapping_add(lstrlenW(cat_str as LPCWSTR) as UINT)) == 0
    {
        SysFreeString(*bstr);
        *bstr = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }

    lstrcatW(*bstr, cat_str as LPCWSTR);
    S_OK
}

unsafe extern "C" fn get_node_provider_description_string(node: *mut uia_node, out_desc: *mut VARIANT) -> HRESULT {
    let prop_info: *const uia_prop_info = uia_prop_info_from_id((UIA_ProviderDescriptionPropertyId) as PROPERTYID);
    let mut buf: [WCHAR; 256] = [0; 256];
    let mut hr: HRESULT = S_OK;
    let mut node_desc: BSTR;
    let mut i: ::core::ffi::c_int;

    VariantInit(out_desc);

    /*
     * If we have a single provider, and it's a nested node provider, we just
     * return the string directly from the nested node.
     */
    if ((*node).prov_count == 1)
        && is_nested_node_provider((*node).prov[get_node_provider_type_at_idx(node, 0) as usize]) != 0
    {
        return get_prop_val_from_node_provider(&raw mut (*node).IWineUiaNode_iface, prop_info, 0, out_desc);
    }

    wsprintfW(
        &raw mut buf as LPWSTR,
        RUSTCONV_WSTR_37A67138F728.as_ptr(),
        GetCurrentProcessId(),
        (*node).hwnd,
    );
    node_desc = SysAllocString(&raw mut buf as *mut WCHAR);
    if node_desc.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*node).prov_count {
        let prov_type: ::core::ffi::c_int = get_node_provider_type_at_idx(node, i);
        let mut v: VARIANT = core::mem::zeroed();

        buf[0 as usize] = 0;
        /* There's a provider preceding this one, add a "; " separator. */
        if i != 0 {
            lstrcatW(&raw mut buf as LPWSTR, RUSTCONV_WSTR_0599438CAD76.as_ptr());
        }

        /* Generate the provider type prefix string. */
        lstrcatW(&raw mut buf as LPWSTR, prov_desc_type_str[prov_type as usize]);
        if (*node).parent_link_idx == i {
            lstrcatW(&raw mut buf as LPWSTR, RUSTCONV_WSTR_091D5939E8F3.as_ptr());
        }
        lstrcatW(&raw mut buf as LPWSTR, RUSTCONV_WSTR_4D70F4A881C7.as_ptr());
        if is_nested_node_provider((*node).prov[prov_type as usize]) != 0 {
            lstrcatW(&raw mut buf as LPWSTR, RUSTCONV_WSTR_43844D22F0E2.as_ptr());
        }

        hr = bstrcat_realloc(&raw mut node_desc, &raw mut buf as *mut WCHAR);
        if hr < 0 {
            break;
        }

        VariantInit(&raw mut v);
        hr = get_prop_val_from_node_provider(&raw mut (*node).IWineUiaNode_iface, prop_info, i, &raw mut v);
        if hr < 0 {
            break;
        }

        hr = bstrcat_realloc(&raw mut node_desc, v.n1.n2.n3.bstrVal as *const WCHAR);
        VariantClear(&raw mut v);
        if hr < 0 {
            break;
        }
        i += 1;
    }

    if hr >= 0 && i >= (*node).prov_count {
        hr = bstrcat_realloc(&raw mut node_desc, RUSTCONV_WSTR_F16013A12CB2.as_ptr());
        if hr >= 0 {
            (*out_desc).n1.n2.vt = VT_BSTR as VARTYPE;
            (*out_desc).n1.n2.n3.bstrVal = node_desc;
        }
    }

    if hr < 0 {
        SysFreeString(node_desc);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn attach_event_to_uia_node(node: HUIANODE, event: *mut uia_event) -> HRESULT {
    let node_data: *mut uia_node = impl_from_IWineUiaNode(node as *mut IWineUiaNode);
    let mut hr: HRESULT = S_OK;
    let mut i: core::ffi::c_int;

    i = 0;
    while i < (*node_data).prov_count {
        hr = attach_event_to_node_provider(&raw mut (*node_data).IWineUiaNode_iface, i, event as HUIAEVENT);
        if hr < 0 {
            return hr;
        }
        i += 1;
    }

    hr
}

unsafe extern "system" fn uia_provider_QueryInterface(
    iface: *mut IWineUiaProvider,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IWineUiaProvider)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IWineUiaProvider_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_provider_AddRef(iface: *mut IWineUiaProvider) -> ULONG {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*prov).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_provider_Release(iface: *mut IWineUiaProvider) -> ULONG {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*prov).ref_)) as ULONG;

    if ref_ == 0 {
        IRawElementProviderSimple_Release((*prov).elprov);
        free(prov as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "C" fn get_variant_for_elprov_node(
    elprov: *mut IRawElementProviderSimple,
    out_nested: BOOL,
    refuse_hwnd_providers: BOOL,
    v: *mut VARIANT,
) -> HRESULT {
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    VariantInit(v);

    hr = create_uia_node_from_elprov(
        elprov,
        &mut node,
        (refuse_hwnd_providers == 0) as BOOL,
        0,
    );
    IRawElementProviderSimple_Release(elprov);
    if ((hr) >= 0) {
        if out_nested != 0 {
            let lr: LRESULT = uia_lresult_from_node(node);

            if lr == 0 {
                return E_FAIL;
            }

            (*v).n1.n2.vt = (VT_I4) as u16;
            (*v).n1.n2.n3.lVal = lr as LONG;
        } else {
            get_variant_for_node(node, v);
        }
    }

    return S_OK;
}

unsafe extern "C" fn uia_provider_get_elem_prop_val(
    prov: *mut uia_provider,
    prop_info: *const uia_prop_info,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(&mut v);
    hr = IRawElementProviderSimple_GetPropertyValue((*prov).elprov, (*prop_info).prop_id as PROPERTYID, &mut v);
    'exit: {
        if hr < 0 {
            break 'exit;
        }

        match ((*prop_info).type_) as u32 {
            UIAutomationType_Int => {
                if (V_VT!(&mut v)) as u32 != VT_I4 {
                    WARN!("Invalid vt %d for UIAutomationType_Int\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                *ret_val = v;
            }
            UIAutomationType_IntArray => {
                if (V_VT!(&mut v)) as u32 != (VT_I4 | VT_ARRAY) {
                    WARN!("Invalid vt %d for UIAutomationType_IntArray\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                *ret_val = v;
            }
            UIAutomationType_Double => {
                if (V_VT!(&mut v)) as u32 != VT_R8 {
                    WARN!("Invalid vt %d for UIAutomationType_Double\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                *ret_val = v;
            }
            UIAutomationType_DoubleArray => {
                if (V_VT!(&mut v)) as u32 != (VT_R8 | VT_ARRAY) {
                    WARN!("Invalid vt %d for UIAutomationType_DoubleArray\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                *ret_val = v;
            }
            UIAutomationType_Bool => {
                if (V_VT!(&mut v)) as u32 != VT_BOOL {
                    WARN!("Invalid vt %d for UIAutomationType_Bool\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                *ret_val = v;
            }
            UIAutomationType_String => {
                if (V_VT!(&mut v)) as u32 != VT_BSTR {
                    WARN!("Invalid vt %d for UIAutomationType_String\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                *ret_val = v;
            }
            UIAutomationType_Element => {
                let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();

                if (V_VT!(&mut v)) as u32 != VT_UNKNOWN {
                    WARN!("Invalid vt %d for UIAutomationType_Element\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }

                hr = IUnknown_QueryInterface(V_UNKNOWN!(&mut v), &IID_IRawElementProviderSimple, &mut elprov as *mut _ as *mut *mut core::ffi::c_void);
                VariantClear(&mut v);
                if hr < 0 {
                    break 'exit;
                }

                hr = get_variant_for_elprov_node(elprov, (*prov).return_nested_node, (*prov).refuse_hwnd_node_providers, ret_val);
                if hr < 0 {
                    return hr;
                }
            }
            UIAutomationType_ElementArray => {
                if (V_VT!(&mut v)) as u32 != (VT_UNKNOWN | VT_ARRAY) {
                    WARN!("Invalid vt %d for UIAutomationType_ElementArray\n", V_VT!(&mut v) as c_int);
                    break 'exit;
                }
                create_uia_node_safearray(&mut v, ret_val);
                if ((*ret_val).n1.n2.vt) as u32 == (VT_UINT_PTR | VT_ARRAY) {
                    VariantClear(&mut v);
                }
            }
            _ => {}
        }
    }

    // exit:
    if ((*ret_val).n1.n2.vt) as u32 == VT_EMPTY {
        VariantClear(&mut v);
    }

    S_OK
}

unsafe extern "C" fn uia_provider_get_special_prop_val(
    prov: *mut uia_provider,
    prop_info: *const uia_prop_info,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let mut hr: HRESULT;
    match ((*prop_info).prop_id) as u32 {
        UIA_RuntimeIdPropertyId => {
            let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
            let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
            let mut lbound: LONG;
            let mut val: i32;

            hr = IRawElementProviderSimple_QueryInterface(
                (*prov).elprov,
                &raw const IID_IRawElementProviderFragment,
                &raw mut elfrag as *mut *mut core::ffi::c_void,
            );
            if hr < 0 || elfrag.is_null() {
                // break
            } else {
                hr = IRawElementProviderFragment_GetRuntimeId(elfrag, &raw mut sa);
                IRawElementProviderFragment_Release(elfrag);
                if hr < 0 || sa.is_null() {
                    // break
                } else {
                    lbound = 0;
                    hr = SafeArrayGetLBound(sa, 1, &raw mut lbound);
                    if hr < 0 {
                        SafeArrayDestroy(sa);
                    } else {
                        val = 0;
                        hr = SafeArrayGetElement(
                            sa,
                            &raw mut lbound,
                            &raw mut val as *mut core::ffi::c_void,
                        );
                        if hr < 0 {
                            SafeArrayDestroy(sa);
                        } else {
                            let mut go_ret = true;
                            if val == (UiaAppendRuntimeId as i32) {
                                let mut prov_opts: ProviderOptions = 0;
                                let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
                                let mut hwnd: HWND = core::ptr::null_mut();

                                elprov = get_provider_hwnd_fragment_root((*prov).elprov, &raw mut hwnd);
                                if elprov.is_null() {
                                    SafeArrayDestroy(sa);
                                    return E_FAIL;
                                }

                                hr = IRawElementProviderSimple_get_ProviderOptions(elprov, &raw mut prov_opts);
                                IRawElementProviderSimple_Release(elprov);
                                if hr < 0 {
                                    WARN!(
                                        "get_ProviderOptions for root provider failed with %#lx\n",
                                        hr
                                    );
                                }

                                sa = append_uia_runtime_id(sa, hwnd, prov_opts);
                                if sa.is_null() {
                                    go_ret = false;
                                }
                            }
                            if go_ret {
                                (*ret_val).n1.n2.vt =
                                    (VT_I4 | VT_ARRAY) as VARTYPE;
                                (*ret_val).n1.n2.n3.parray = sa;
                            }
                        }
                    }
                }
            }
        }

        UIA_BoundingRectanglePropertyId => {
            let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
            let mut rect: UiaRect = UiaRect { left: 0.0, top: 0.0, width: 0.0, height: 0.0 };
            let mut rect_vals: [core::ffi::c_double; 4] =
                [0.0; 4];
            let mut sa: *mut SAFEARRAY;
            let mut idx: LONG;

            hr = IRawElementProviderSimple_QueryInterface(
                (*prov).elprov,
                &raw const IID_IRawElementProviderFragment,
                &raw mut elfrag as *mut *mut core::ffi::c_void,
            );
            if hr < 0 || elfrag.is_null() {
                // break
            } else {
                hr = IRawElementProviderFragment_get_BoundingRectangle(elfrag, &raw mut rect);
                IRawElementProviderFragment_Release(elfrag);
                if hr < 0
                    || rect.width <= 0 as core::ffi::c_double
                    || rect.height <= 0 as core::ffi::c_double
                {
                    // break
                } else {
                    sa = SafeArrayCreateVector(
                        (VT_R8) as u16,
                        0,
                        rect_vals.len() as u32,
                    );
                    if !sa.is_null() {
                        rect_vals[0 as usize] = rect.left;
                        rect_vals[1 as usize] = rect.top;
                        rect_vals[2 as usize] = rect.width;
                        rect_vals[3 as usize] = rect.height;
                        idx = 0;
                        while (idx as usize) < rect_vals.len() {
                            hr = SafeArrayPutElement(
                                sa,
                                &raw mut idx,
                                (&raw mut rect_vals[idx as usize]) as *mut core::ffi::c_void,
                            );
                            if hr < 0 {
                                SafeArrayDestroy(sa);
                                break;
                            }
                            idx += 1;
                        }
                        (*ret_val).n1.n2.vt =
                            (VT_R8 | VT_ARRAY) as VARTYPE;
                        (*ret_val).n1.n2.n3.parray = sa;
                    }
                }
            }
        }

        UIA_ProviderDescriptionPropertyId => {
            // FIXME: Get actual name of the executable our provider comes from.
            static mut provider_origin: *const u16 = RUSTCONV_WSTR_49704C87FE97.as_ptr();
            static mut default_desc: *const u16 = RUSTCONV_WSTR_E4A39805F17C.as_ptr();
            let mut prov_desc_str: BSTR;
            let mut v: VARIANT = core::mem::zeroed();

            hr = uia_provider_get_elem_prop_val(prov, prop_info, &raw mut v);
            if hr < 0 {
                return hr;
            }

            if V_VT!(&raw mut v) == VT_BSTR as VARTYPE {
                prov_desc_str = SysAllocStringLen(
                    V_BSTR!(&raw mut v),
                    (lstrlenW(V_BSTR!(&raw mut v))
                        + lstrlenW(provider_origin)) as u32,
                );
            } else {
                prov_desc_str = SysAllocStringLen(
                    default_desc,
                    (lstrlenW(default_desc) + lstrlenW(provider_origin))
                        as u32,
                );
            }

            VariantClear(&raw mut v);
            if prov_desc_str.is_null() {
                return E_OUTOFMEMORY;
            }

            // Append the name of the executable our provider comes from.
            wsprintfW(
                prov_desc_str.add(lstrlenW(prov_desc_str) as usize),
                RUSTCONV_WSTR_FB47CCC40FE6.as_ptr(),
                provider_origin,
            );
            (*ret_val).n1.n2.vt = VT_BSTR as VARTYPE;
            (*ret_val).n1.n2.n3.bstrVal = prov_desc_str;
        }

        _ => {}
    }

    S_OK
}

unsafe extern "C" fn uia_provider_get_pattern_prop_val(
    prov: *mut uia_provider,
    prop_info: *const uia_prop_info,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let pattern_info: *const uia_pattern_info = uia_pattern_info_from_id((*prop_info).pattern_id as PATTERNID);
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut pattern_prov: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT;

    unk = core::ptr::null_mut::<IUnknown>();
    pattern_prov = core::ptr::null_mut::<IUnknown>();
    hr = IRawElementProviderSimple_GetPatternProvider((*prov).elprov, (*prop_info).pattern_id as PATTERNID, core::ptr::addr_of_mut!(unk));
    if hr < 0 || unk.is_null() {
        return S_OK;
    }

    hr = IUnknown_QueryInterface(unk, (*pattern_info).pattern_iid as *const IID, core::ptr::addr_of_mut!(pattern_prov) as *mut *mut core::ffi::c_void);
    IUnknown_Release(unk);
    if hr < 0 || pattern_prov.is_null() {
        WARN!("Failed to get pattern interface from object\n");
        return S_OK;
    }

    match ((*prop_info).prop_id) as u32 {
        UIA_ValueIsReadOnlyPropertyId => {
            let mut val: BOOL = 0;
            hr = IValueProvider_get_IsReadOnly(pattern_prov as *mut IValueProvider, core::ptr::addr_of_mut!(val));
            if hr >= 0 {
                variant_init_bool(ret_val, val);
            }
        }
        UIA_LegacyIAccessibleChildIdPropertyId => {
            let mut val: core::ffi::c_int = 0;
            hr = ILegacyIAccessibleProvider_get_ChildId(pattern_prov as *mut ILegacyIAccessibleProvider, core::ptr::addr_of_mut!(val));
            if hr >= 0 {
                variant_init_i4(ret_val, val);
            }
        }
        UIA_LegacyIAccessibleRolePropertyId => {
            let mut val: DWORD = 0;
            hr = ILegacyIAccessibleProvider_get_Role(pattern_prov as *mut ILegacyIAccessibleProvider, core::ptr::addr_of_mut!(val));
            if hr >= 0 {
                variant_init_i4(ret_val, (val) as i32);
            }
        }
        _ => {}
    }

    IUnknown_Release(pattern_prov);
    S_OK
}
unsafe extern "system" fn uia_provider_get_prop_val(
    iface: *mut IWineUiaProvider,
    prop_info: *const uia_prop_info,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);

    VariantInit(ret_val);
    match ((*prop_info).prop_type) as u32 {
        PROP_TYPE_ELEM_PROP => {
            return uia_provider_get_elem_prop_val(prov, prop_info, ret_val);
        }
        PROP_TYPE_SPECIAL => {
            return uia_provider_get_special_prop_val(prov, prop_info, ret_val);
        }
        PROP_TYPE_PATTERN_PROP => {
            return uia_provider_get_pattern_prop_val(prov, prop_info, ret_val);
        }
        _ => {}
    }

    return S_OK;
}

unsafe extern "system" fn uia_provider_get_prov_opts(iface: *mut IWineUiaProvider, out_opts: *mut i32) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let mut prov_opts: ProviderOptions = 0 as ProviderOptions;
    let mut hr: HRESULT = 0;

    *out_opts = 0;
    hr = IRawElementProviderSimple_get_ProviderOptions((*prov).elprov, &raw mut prov_opts);
    if hr >= 0 {
        *out_opts = prov_opts as i32;
    }

    return S_OK;
}

unsafe extern "system" fn uia_provider_has_parent(iface: *mut IWineUiaProvider, out_val: *mut BOOL) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);

    if (*prov).parent_check_ran == 0 {
        let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
        let mut elfrag2: *mut IRawElementProviderFragment = core::ptr::null_mut();
        let mut hr: HRESULT;

        (*prov).has_parent = (FALSE as i32);
        hr = IRawElementProviderSimple_QueryInterface((*prov).elprov, &IID_IRawElementProviderFragment, &raw mut elfrag as *mut *mut core::ffi::c_void);
        if (hr >= 0) && !elfrag.is_null() {
            hr = IRawElementProviderFragment_Navigate(elfrag, NavigateDirection_Parent, &raw mut elfrag2);
            IRawElementProviderFragment_Release(elfrag);
            if (hr >= 0) && !elfrag2.is_null() {
                (*prov).has_parent = (TRUE as i32);
                IRawElementProviderFragment_Release(elfrag2);
            }
        }

        (*prov).parent_check_ran = (TRUE as i32);
    }

    *out_val = (*prov).has_parent;

    S_OK
}

unsafe extern "system" fn uia_provider_navigate(iface: *mut IWineUiaProvider, nav_dir: i32, out_val: *mut VARIANT) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
    let mut elfrag2: *mut IRawElementProviderFragment = core::ptr::null_mut();
    let mut hr: HRESULT;

    VariantInit(out_val);
    hr = IRawElementProviderSimple_QueryInterface((*prov).elprov, &raw const IID_IRawElementProviderFragment, &raw mut elfrag as *mut *mut core::ffi::c_void);
    if ((hr) < 0) || elfrag.is_null() {
        return S_OK;
    }

    hr = IRawElementProviderFragment_Navigate(elfrag, nav_dir as NavigateDirection, &raw mut elfrag2);
    IRawElementProviderFragment_Release(elfrag);
    if ((hr) >= 0) && !elfrag2.is_null() {
        let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();

        hr = IRawElementProviderFragment_QueryInterface(elfrag2, &raw const IID_IRawElementProviderSimple, &raw mut elprov as *mut *mut core::ffi::c_void);
        IRawElementProviderFragment_Release(elfrag2);
        if ((hr) < 0) || elprov.is_null() {
            return hr;
        }

        hr = get_variant_for_elprov_node(elprov, (*prov).return_nested_node, (*prov).refuse_hwnd_node_providers, out_val);
        if ((hr) < 0) {
            return hr;
        }
    }

    return S_OK;
}
unsafe extern "system" fn uia_provider_get_focus(
    iface: *mut IWineUiaProvider,
    flags: LONG,
    out_val: *mut VARIANT,
) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let mut elroot: *mut IRawElementProviderFragmentRoot = core::ptr::null_mut();
    let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut hr: HRESULT;

    if flags & PROV_METHOD_FLAG_RETURN_NODE_LRES as LONG != 0 {
        FIXME!("PROV_METHOD_FLAG_RETURN_NODE_LRES ignored for normal providers.\n");
    }

    VariantInit(out_val);
    hr = IRawElementProviderSimple_QueryInterface(
        (*prov).elprov,
        &raw const IID_IRawElementProviderFragmentRoot,
        &raw mut elroot as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return S_OK;
    }

    hr = IRawElementProviderFragmentRoot_GetFocus(elroot, &raw mut elfrag);
    IRawElementProviderFragmentRoot_Release(elroot);
    if hr < 0 || elfrag.is_null() {
        return hr;
    }

    hr = IRawElementProviderFragment_QueryInterface(
        elfrag,
        &raw const IID_IRawElementProviderSimple,
        &raw mut elprov as *mut *mut core::ffi::c_void,
    );
    IRawElementProviderFragment_Release(elfrag);
    if hr >= 0 {
        hr = get_variant_for_elprov_node(
            elprov,
            (*prov).return_nested_node,
            (*prov).refuse_hwnd_node_providers,
            out_val,
        );
        if hr < 0 {
            VariantClear(out_val);
        }
    }

    hr
}
unsafe extern "system" fn uia_provider_attach_event(
    iface: *mut IWineUiaProvider,
    huiaevent: LONG_PTR,
) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let event: *mut uia_event = huiaevent as *mut uia_event;
    let mut elroot: *mut IRawElementProviderFragmentRoot = core::ptr::null_mut();
    let mut elfrag: *mut IRawElementProviderFragment = unsafe { core::mem::zeroed() };
    let mut embedded_roots: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IRawElementProviderSimple_QueryInterface((*prov).elprov, &IID_IRawElementProviderFragment, &mut elfrag as *mut _ as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return S_OK;
    }

    'exit: {
        hr = IRawElementProviderFragment_get_FragmentRoot(elfrag, &mut elroot);
        if hr < 0 {
            break 'exit;
        }

        /*
         * For now, we only support embedded fragment roots on providers that
         * don't represent a nested node.
         */
        if (*event).scope & (TreeScope_Descendants | TreeScope_Children) as i32 != 0 && (*prov).return_nested_node == 0 {
            hr = IRawElementProviderFragment_GetEmbeddedFragmentRoots(elfrag, &mut embedded_roots);
            if hr < 0 {
                WARN!("GetEmbeddedFragmentRoots failed with hr %#lx\n", hr);
            }
        }

        if !elroot.is_null() {
            let mut winevent_handler: *mut IProxyProviderWinEventHandler = unsafe { core::mem::zeroed() };
            let mut advise_events: *mut IRawElementProviderAdviseEvents = unsafe { core::mem::zeroed() };

            if (*prov).return_nested_node == 0
                && IRawElementProviderFragmentRoot_QueryInterface(elroot, &IID_IProxyProviderWinEventHandler, &mut winevent_handler as *mut _ as *mut *mut core::ffi::c_void) >= 0
            {
                hr = uia_event_add_win_event_hwnd(event, (*prov).hwnd);
                if hr < 0 {
                    WARN!("Failed to add hwnd for win_event, hr %#lx\n", hr);
                }
                IProxyProviderWinEventHandler_Release(winevent_handler);
            } else if IRawElementProviderFragmentRoot_QueryInterface(elroot, &IID_IRawElementProviderAdviseEvents, &mut advise_events as *mut _ as *mut *mut core::ffi::c_void) >= 0
            {
                hr = uia_event_add_provider_event_adviser(advise_events, event);
                IRawElementProviderAdviseEvents_Release(advise_events);
                if hr < 0 {
                    break 'exit;
                }
            }
        }

        if !embedded_roots.is_null() {
            let mut lbound: LONG = unsafe { core::mem::zeroed() };
            let mut elems: LONG = unsafe { core::mem::zeroed() };
            let mut i: LONG;
            let mut node: HUIANODE = unsafe { core::mem::zeroed() };

            hr = get_safearray_bounds(embedded_roots, &mut lbound, &mut elems);
            if hr < 0 {
                break 'exit;
            }

            i = 0;
            while i < elems {
                let mut elprov: *mut IRawElementProviderSimple = unsafe { core::mem::zeroed() };
                let mut unk: *mut IUnknown = unsafe { core::mem::zeroed() };
                let mut idx: LONG;

                idx = lbound + i;
                hr = SafeArrayGetElement(embedded_roots, &mut idx, &mut unk as *mut _ as *mut core::ffi::c_void);
                if hr < 0 {
                    break 'exit;
                }

                hr = IUnknown_QueryInterface(unk, &IID_IRawElementProviderSimple, &mut elprov as *mut _ as *mut *mut core::ffi::c_void);
                IUnknown_Release(unk);
                if hr < 0 {
                    break 'exit;
                }

                hr = create_uia_node_from_elprov(elprov, &mut node, ((*prov).refuse_hwnd_node_providers == 0) as BOOL, 0);
                IRawElementProviderSimple_Release(elprov);
                if hr >= 0 {
                    hr = attach_event_to_uia_node(node, event);
                    UiaNodeRelease(node);
                    if hr < 0 {
                        WARN!("attach_event_to_uia_node failed with hr %#lx\n", hr);
                        break 'exit;
                    }
                }
                i += 1;
            }
        }
    }

    if !elroot.is_null() {
        IRawElementProviderFragmentRoot_Release(elroot);
    }
    IRawElementProviderFragment_Release(elfrag);
    SafeArrayDestroy(embedded_roots);

    hr
}
unsafe extern "system" fn uia_provider_respond_to_win_event(
    iface: *mut IWineUiaProvider,
    win_event: DWORD,
    hwnd: ULONG,
    obj_id: LONG,
    child_id: LONG,
    sink: *mut IProxyProviderWinEventSink,
) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let mut handler: *mut IProxyProviderWinEventHandler = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IRawElementProviderSimple_QueryInterface(
        (*prov).elprov,
        &raw const IID_IProxyProviderWinEventHandler,
        &raw mut handler as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return S_OK;
    }

    hr = IProxyProviderWinEventHandler_RespondToWinEvent(
        handler,
        win_event,
        UlongToHandle!(hwnd) as HWND,
        obj_id,
        child_id,
        sink,
    );
    IProxyProviderWinEventHandler_Release(handler);

    hr
}
unsafe extern "system" fn uia_provider_create_node_from_prov(
    iface: *mut IWineUiaProvider,
    flags: LONG,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let prov: *mut uia_provider = impl_from_IWineUiaProvider(iface);
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut::<IRawElementProviderSimple>();
    let mut hr: HRESULT;

    if flags & PROV_METHOD_FLAG_RETURN_NODE_LRES as LONG != 0 {
        FIXME!("PROV_METHOD_FLAG_RETURN_NODE_LRES ignored for normal providers.\n");
    }

    VariantInit(ret_val);
    hr = IRawElementProviderSimple_QueryInterface(
        (*prov).elprov,
        &raw const IID_IRawElementProviderSimple,
        &raw mut elprov as *mut *mut core::ffi::c_void,
    );
    if ((hr) < 0) {
        return hr;
    }

    /* get_variant_for_elprov_node will release our provider upon failure. */
    get_variant_for_elprov_node(
        elprov,
        (*prov).return_nested_node,
        (*prov).refuse_hwnd_node_providers,
        ret_val,
    )
}

unsafe extern "C" fn create_wine_uia_provider(
    node: *mut uia_node,
    elprov: *mut IRawElementProviderSimple,
    prov_type: ::core::ffi::c_int,
) -> HRESULT {
    let prov: *mut uia_provider = calloc(
        1 as size_t,
        core::mem::size_of::<uia_provider>() as size_t,
    ) as *mut uia_provider;

    if prov.is_null() {
        return E_OUTOFMEMORY;
    }

    (*prov).IWineUiaProvider_iface.lpVtbl = &raw const uia_provider_vtbl;
    (*prov).elprov = elprov;
    (*prov).ref_ = 1 as LONG;
    (*prov).hwnd = (*node).hwnd;
    (*node).prov[prov_type as usize] = &raw mut (*prov).IWineUiaProvider_iface;
    if (*node).prov_count == 0 {
        (*node).creator_prov_type = prov_type;
    }
    (*node).prov_count += 1;

    IRawElementProviderSimple_AddRef(elprov);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_uia_node_from_elprov(elprov: *mut IRawElementProviderSimple, out_node: *mut HUIANODE, get_hwnd_providers: BOOL, node_flags: ::core::ffi::c_int) -> HRESULT {
    static unsupported_prov_opts: i32 = ProviderOptions_ProviderOwnsSetFocus as i32 | ProviderOptions_HasNativeIAccessible as i32 | ProviderOptions_UseClientCoordinates as i32;
    let mut prov_opts: ProviderOptions = 0 as ProviderOptions;
    let mut node: *mut uia_node = core::ptr::null_mut();
    let mut prov_type: i32 = 0;
    let mut hr: HRESULT = 0;

    *out_node = core::ptr::null_mut();

    hr = IRawElementProviderSimple_get_ProviderOptions(elprov, &raw mut prov_opts);
    if hr < 0 {
        return hr;
    }

    if prov_opts as u32 & unsupported_prov_opts as u32 != 0 {
        ERR!("Ignoring unsupported ProviderOption(s) %#x\n", prov_opts as u32 & unsupported_prov_opts as u32);
    }

    if prov_opts as u32 & ProviderOptions_OverrideProvider as u32 != 0 {
        prov_type = (PROV_TYPE_OVERRIDE) as i32;
    } else if prov_opts as u32 & ProviderOptions_NonClientAreaProvider as u32 != 0 {
        prov_type = (PROV_TYPE_NONCLIENT) as i32;
    } else if prov_opts as u32 & ProviderOptions_ServerSideProvider as u32 != 0 {
        prov_type = (PROV_TYPE_MAIN) as i32;
    } else if prov_opts as u32 & ProviderOptions_ClientSideProvider as u32 != 0 {
        prov_type = (PROV_TYPE_HWND) as i32;
    } else {
        prov_type = (PROV_TYPE_MAIN) as i32;
    }

    hr = create_uia_node(&raw mut node, node_flags);
    if hr < 0 {
        return hr;
    }

    (*node).hwnd = get_hwnd_from_provider(elprov);

    hr = create_wine_uia_provider(node, elprov, prov_type);
    if hr < 0 {
        free(node as *mut core::ffi::c_void);
        return hr;
    }

    if !(*node).hwnd.is_null() && get_hwnd_providers != 0 {
        hr = uia_get_providers_for_hwnd(node);
        if hr < 0 {
            WARN!("uia_get_providers_for_hwnd failed with hr %#lx\n", hr);
        }
    }

    hr = prepare_uia_node(node);
    if hr < 0 {
        IWineUiaNode_Release(&raw mut (*node).IWineUiaNode_iface);
        return hr;
    }

    *out_node = &raw mut (*node).IWineUiaNode_iface as *mut core::ffi::c_void as HUIANODE;

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaNodeFromProvider(
    elprov: *mut IRawElementProviderSimple,
    huianode: *mut HUIANODE,
) -> HRESULT {
    if elprov.is_null() || huianode.is_null() {
        return E_INVALIDARG;
    }

    create_uia_node_from_elprov(elprov, huianode, (TRUE) as BOOL, 0)
}

unsafe extern "system" fn uia_client_thread_msg_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_UIA_CLIENT_GET_NODE_PROV => {
            let args: *mut uia_get_node_prov_args = wparam as *mut uia_get_node_prov_args;
            return create_wine_uia_nested_node_provider(
                lparam as *mut uia_node,
                (*args).lr,
                (*args).unwrap,
            ) as LRESULT;
        }
        _ => {}
    }

    return DefWindowProcW(hwnd, msg, wparam, lparam);
}

unsafe extern "system" fn uia_client_thread_proc(arg: *mut core::ffi::c_void) -> DWORD {
    let initialized_event: HANDLE = arg as HANDLE;
    let mut hwnd: HWND;
    let mut msg: MSG = core::mem::zeroed();

    hwnd = CreateWindowW!(RUSTCONV_WSTR_0639853DD20F.as_ptr(), core::ptr::null_mut(), 0, 0, 0, 0, 0, HWND_MESSAGE, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
    if hwnd.is_null() {
        WARN!("CreateWindow failed: %ld\n", GetLastError());
        FreeLibraryAndExitThread(huia_module, 1);
    }

    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, uia_client_thread_msg_proc as LONG_PTR);
    client_thread.hwnd = hwnd;

    /* Initialization complete, thread can now process window messages. */
    SetEvent(initialized_event);

    while GetMessageW(core::ptr::addr_of_mut!(msg), core::ptr::null_mut(), 0, 0) != 0 {
        if msg.message == WM_UIA_CLIENT_THREAD_STOP {
            break;
        }
        TranslateMessage(core::ptr::addr_of_mut!(msg));
        DispatchMessageW(core::ptr::addr_of_mut!(msg));
    }

    DestroyWindow(hwnd);
    FreeLibraryAndExitThread(huia_module, 0);
    #[allow(unreachable_code)]
    0
}

unsafe extern "C" fn uia_start_client_thread() -> BOOL {
    let mut started: BOOL = (TRUE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!(client_thread_cs));
    client_thread.ref_ += 1;
    if client_thread.ref_ == 1 {
        let mut ready_event: HANDLE = core::ptr::null_mut();
        let mut events: [HANDLE; 2] = [core::ptr::null_mut(); 2];
        let mut hmodule: HMODULE = core::ptr::null_mut();
        let mut wait_obj: DWORD = 0;
        let mut hr: HRESULT = 0;

        /*
         * We use CoIncrementMTAUsage here instead of CoInitialize because it
         * allows us to exit the implicit MTA immediately when the thread
         * reference count hits 0, rather than waiting for the thread to
         * shutdown and call CoUninitialize like the provider thread.
         */
        'exit: {
            hr = CoIncrementMTAUsage(core::ptr::addr_of_mut!(client_thread.mta_cookie));
            if hr < 0 {
                started = (FALSE) as BOOL;
                break 'exit;
            }

            /* Increment DLL reference count. */
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
                uia_start_client_thread as unsafe extern "C" fn() -> BOOL as *const WCHAR,
                core::ptr::addr_of_mut!(hmodule),
            );

            ready_event = CreateEventW(
                core::ptr::null_mut(),
                (FALSE) as BOOL,
                (FALSE) as BOOL,
                core::ptr::null(),
            );
            events[0] = ready_event;
            client_thread.hthread = CreateThread(
                core::ptr::null_mut(),
                0,
                Some(uia_client_thread_proc),
                ready_event as PVOID,
                0,
                core::ptr::null_mut(),
            );
            if client_thread.hthread.is_null() {
                FreeLibrary(hmodule);
                started = (FALSE) as BOOL;
                break 'exit;
            }

            events[1] = client_thread.hthread;
            wait_obj = WaitForMultipleObjects(
                2,
                core::ptr::addr_of_mut!(events) as *mut HANDLE,
                (FALSE) as BOOL,
                INFINITE,
            );
            if wait_obj != WAIT_OBJECT_0 {
                CloseHandle(client_thread.hthread);
                started = (FALSE) as BOOL;
            }
        }

        if !ready_event.is_null() {
            CloseHandle(ready_event);
        }
        if started == 0 {
            WARN!("Failed to start client thread\n");
            if !client_thread.mta_cookie.is_null() {
                CoDecrementMTAUsage(client_thread.mta_cookie);
            }
            memset(
                core::ptr::addr_of_mut!(client_thread) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<uia_client_thread>(),
            );
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(client_thread_cs));
    return started;
}

unsafe extern "C" fn uia_stop_client_thread() {
    EnterCriticalSection(core::ptr::addr_of_mut!(client_thread_cs));
    client_thread.ref_ -= 1;
    if client_thread.ref_ == 0 {
        PostMessageW(client_thread.hwnd, WM_UIA_CLIENT_THREAD_STOP, 0, 0);
        CoDecrementMTAUsage(client_thread.mta_cookie);
        CloseHandle(client_thread.hthread);
        memset(core::ptr::addr_of_mut!(client_thread) as *mut core::ffi::c_void, 0, core::mem::size_of::<uia_client_thread>());
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(client_thread_cs));
}

unsafe extern "C" fn impl_from_nested_node_IWineUiaProvider(
    iface: *mut IWineUiaProvider,
) -> *mut uia_nested_node_provider {
    return CONTAINING_RECORD!(iface, uia_nested_node_provider, IWineUiaProvider_iface);
}

unsafe extern "system" fn uia_nested_node_provider_QueryInterface(iface: *mut IWineUiaProvider, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IWineUiaProvider) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IWineUiaProvider_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_nested_node_provider_AddRef(iface: *mut IWineUiaProvider) -> ULONG {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*prov).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_nested_node_provider_Release(iface: *mut IWineUiaProvider) -> ULONG {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*prov).ref_) as ULONG;

    if ref_ == 0 {
        IWineUiaNode_Release((*prov).nested_node);
        uia_stop_client_thread();
        free(prov as *mut ::core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn uia_nested_node_provider_get_prop_val(iface: *mut IWineUiaProvider, prop_info: *const uia_prop_info, ret_val: *mut VARIANT) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(ret_val);
    if ((*prop_info).type_) as u32 == UIAutomationType_ElementArray {
        return E_NOTIMPL;
    }

    hr = IWineUiaNode_get_prop_val((*prov).nested_node, (*prop_info).guid, &mut v);
    if ((hr) < 0) {
        return hr;
    }

    match ((*prop_info).type_) as u32 {
        UIAutomationType_Element => {
            let mut node: HUIANODE = core::ptr::null_mut();

            hr = uia_node_from_lresult(V_I4!(&v) as LRESULT, &mut node, 0);
            if ((hr) < 0) {
                return hr;
            }

            get_variant_for_node(node, ret_val);
            VariantClear(&mut v);
        }
        _ => {
            *ret_val = v;
        }
    }

    return S_OK;
}

unsafe extern "system" fn uia_nested_node_provider_get_prov_opts(iface: *mut IWineUiaProvider, out_opts: *mut i32) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);

    return get_prov_opts_from_node_provider((*prov).nested_node, 0, out_opts);
}

unsafe extern "system" fn uia_nested_node_provider_has_parent(
    iface: *mut IWineUiaProvider,
    out_val: *mut BOOL,
) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);

    return get_has_parent_from_node_provider((*prov).nested_node, 0, out_val);
}

unsafe extern "system" fn uia_nested_node_provider_navigate(
    iface: *mut IWineUiaProvider,
    nav_dir: i32,
    out_val: *mut VARIANT,
) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(out_val);
    hr = get_navigate_from_node_provider((*prov).nested_node, 0, nav_dir, &mut v);
    if hr < 0 || (V_VT!(&mut v)) as u32 == VT_EMPTY {
        return hr;
    }

    hr = uia_node_from_lresult(V_I4!(&mut v) as LRESULT, &mut node, 0);
    if hr < 0 {
        return hr;
    }

    get_variant_for_node(node, out_val);
    VariantClear(&mut v);

    S_OK
}
unsafe extern "system" fn uia_nested_node_provider_get_focus(
    iface: *mut IWineUiaProvider,
    flags: LONG,
    out_val: *mut VARIANT,
) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(out_val);
    hr = get_focus_from_node_provider((*prov).nested_node, 0, 0, &mut v);
    if (hr < 0) || (V_VT!(&mut v)) as u32 == VT_EMPTY {
        return hr;
    }

    if flags & PROV_METHOD_FLAG_RETURN_NODE_LRES as LONG != 0 {
        *out_val = v;
        return S_OK;
    }

    hr = uia_node_from_lresult(V_I4!(&mut v) as LRESULT, &mut node, 0);
    if hr < 0 {
        return hr;
    }

    get_variant_for_node(node, out_val);
    VariantClear(&mut v);

    S_OK
}

unsafe extern "system" fn uia_nested_node_provider_attach_event(iface: *mut IWineUiaProvider, huiaevent: LONG_PTR) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let event: *mut uia_event = huiaevent as *mut uia_event;
    let mut remote_event: *mut IWineUiaEvent = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IWineUiaNode_attach_event((*prov).nested_node, GetCurrentProcessId() as LONG, (*event).event_cookie, &mut remote_event);
    if 0 > hr || remote_event.is_null() {
        return hr;
    }

    hr = uia_event_add_serverside_event_adviser(remote_event, event);
    IWineUiaEvent_Release(remote_event);

    return hr;
}

unsafe extern "system" fn uia_nested_node_provider_respond_to_win_event(
    iface: *mut IWineUiaProvider,
    win_event: DWORD,
    hwnd: ULONG,
    obj_id: LONG,
    child_id: LONG,
    sink: *mut IProxyProviderWinEventSink,
) -> HRESULT {
    assert!(0);
    return E_FAIL;
}

unsafe extern "system" fn uia_nested_node_provider_create_node_from_prov(iface: *mut IWineUiaProvider, flags: LONG, ret_val: *mut VARIANT) -> HRESULT {
    let prov: *mut uia_nested_node_provider = impl_from_nested_node_IWineUiaProvider(iface);
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(ret_val);
    hr = create_node_from_node_provider((*prov).nested_node, 0, 0, &mut v);
    if (hr < 0) || (V_VT!(&v)) as u32 == VT_EMPTY {
        return hr;
    }

    if flags & PROV_METHOD_FLAG_RETURN_NODE_LRES as LONG != 0 {
        *ret_val = v;
        return S_OK;
    }

    hr = uia_node_from_lresult(V_I4!(&v) as LRESULT, &mut node, 0);
    if hr < 0 {
        return hr;
    }

    get_variant_for_node(node, ret_val);
    VariantClear(&mut v);

    S_OK
}

unsafe extern "C" fn is_nested_node_provider(iface: *mut IWineUiaProvider) -> BOOL {
    if (*iface).lpVtbl == &raw const uia_nested_node_provider_vtbl {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn create_wine_uia_nested_node_provider(
    node: *mut uia_node,
    lr: LRESULT,
    unwrap: BOOL,
) -> HRESULT {
    let mut provider_iface: *mut IWineUiaProvider = core::ptr::null_mut();
    let mut prov: *mut uia_nested_node_provider = core::ptr::null_mut();
    let mut nested_node: *mut IWineUiaNode = core::ptr::null_mut();
    let mut prov_opts: i32 = 0;
    let mut prov_type: i32 = 0;
    let mut git_cookie: DWORD = 0;
    let mut hr: HRESULT;

    hr = ObjectFromLresult(lr, core::ptr::addr_of!(IID_IWineUiaNode), 0, &mut nested_node as *mut *mut IWineUiaNode as *mut *mut core::ffi::c_void);
    if hr < 0 {
        uia_stop_client_thread();
        return hr;
    }

    hr = get_prov_opts_from_node_provider(nested_node, 0, &mut prov_opts);
    if hr < 0 {
        WARN!("Failed to get provider options for node %p with hr %#lx\n", nested_node, hr);
        IWineUiaNode_Release(nested_node);
        uia_stop_client_thread();
        return hr;
    }

    /* Nested nodes can only serve as override or main providers. */
    if prov_opts & ProviderOptions_OverrideProvider as i32 != 0 {
        prov_type = (PROV_TYPE_OVERRIDE) as i32;
    } else {
        prov_type = (PROV_TYPE_MAIN) as i32;
    }

    if !(*node).prov[prov_type as usize].is_null() {
        IWineUiaNode_Release(nested_node);
        uia_stop_client_thread();
        return S_OK;
    }

    /*
     * If we're retrieving a node from an HWND that belongs to the same thread
     * as the client making the request, return a normal provider instead of a
     * nested node provider.
     */
    if unwrap != 0 {
        let node_data: *mut uia_node = unsafe_impl_from_IWineUiaNode(nested_node);
        let mut prov_data: *mut uia_provider;

        if node_data.is_null() {
            ERR!("Failed to get uia_node structure from nested node\n");
            uia_stop_client_thread();
            return E_FAIL;
        }

        provider_iface = (*node_data).prov[get_node_provider_type_at_idx(node_data, 0) as usize];
        git_cookie = 0;

        IWineUiaProvider_AddRef(provider_iface);
        prov_data = impl_from_IWineUiaProvider(provider_iface);
        (*prov_data).refuse_hwnd_node_providers = (FALSE as i32);
        (*prov_data).return_nested_node = (FALSE as i32);
        (*prov_data).parent_check_ran = (FALSE as i32);

        IWineUiaNode_Release(nested_node);
        uia_stop_client_thread();
    } else {
        prov = calloc(1, core::mem::size_of::<uia_nested_node_provider>()) as *mut uia_nested_node_provider;
        if prov.is_null() {
            return E_OUTOFMEMORY;
        }

        (*prov).IWineUiaProvider_iface.lpVtbl = core::ptr::addr_of!(uia_nested_node_provider_vtbl);
        (*prov).nested_node = nested_node;
        (*prov).ref_ = 1;
        provider_iface = core::ptr::addr_of_mut!((*prov).IWineUiaProvider_iface);

        /*
         * We need to use the GIT on all nested node providers so that our
         * IWineUiaNode proxy is used in the correct apartment.
         */
        hr = register_interface_in_git(
            core::ptr::addr_of_mut!((*prov).IWineUiaProvider_iface) as *mut IUnknown,
            core::ptr::addr_of!(IID_IWineUiaProvider),
            &mut git_cookie,
        );
        if hr < 0 {
            IWineUiaProvider_Release(core::ptr::addr_of_mut!((*prov).IWineUiaProvider_iface));
            return hr;
        }

        if (*node).hwnd.is_null() {
            let mut hwnd: ULONG = 0;

            hr = IWineUiaNode_get_hwnd(nested_node, &mut hwnd);
            if hr >= 0 {
                (*node).hwnd = UlongToHandle!(hwnd) as HWND;
            }
        }
    }

    (*node).prov[prov_type as usize] = provider_iface;
    (*node).git_cookie[prov_type as usize] = git_cookie;
    if (*node).prov_count == 0 {
        (*node).creator_prov_type = prov_type;
    }
    (*node).prov_count += 1;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn uia_node_from_lresult(lr: LRESULT, huianode: *mut HUIANODE, node_flags: ::core::ffi::c_int) -> HRESULT {
    let mut node: *mut uia_node = ::core::ptr::null_mut::<uia_node>();
    let mut hr: HRESULT = 0;

    *huianode = ::core::ptr::null_mut::<HUIANODE__>();

    hr = create_uia_node(&raw mut node, node_flags);
    if ((hr) < 0) {
        uia_node_lresult_release(lr);
        return hr;
    }

    uia_start_client_thread();
    hr = create_wine_uia_nested_node_provider(node, lr, (FALSE) as BOOL);
    if ((hr) < 0) {
        free(node as *mut ::core::ffi::c_void);
        return hr;
    }

    if !(*node).hwnd.is_null() {
        hr = uia_get_providers_for_hwnd(node);
        if ((hr) < 0) {
            WARN!("uia_get_providers_for_hwnd failed with hr %#lx\n", hr);
        }
    }

    hr = prepare_uia_node(node);
    if ((hr) < 0) {
        IWineUiaNode_Release(&raw mut (*node).IWineUiaNode_iface);
        return hr;
    }

    *huianode = &raw mut (*node).IWineUiaNode_iface as *mut ::core::ffi::c_void as HUIANODE;

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn uia_node_lresult_release(mut lr: LRESULT) {
    let mut node: *mut IWineUiaNode = ::core::ptr::null_mut::<IWineUiaNode>();
    if lr != 0
        && ObjectFromLresult(
            lr,
            &raw const IID_IWineUiaNode,
            0 as WPARAM,
            &raw mut node as *mut *mut ::core::ffi::c_void,
        ) >= 0 as HRESULT
    {
        IWineUiaNode_Release(node);
    }
}

unsafe extern "C" fn uia_get_provider_from_hwnd(node: *mut uia_node) -> HRESULT {
    let mut args: uia_get_node_prov_args = uia_get_node_prov_args { lr: 0, unwrap: 0 };
    if uia_start_client_thread() == 0 {
        return E_FAIL;
    }

    SetLastError((NOERROR) as DWORD);
    args.lr = SendMessageW(
        (*node).hwnd,
        WM_GETOBJECT,
        0,
        (UiaRootObjectId) as LPARAM,
    );
    if GetLastError() == ERROR_INVALID_WINDOW_HANDLE {
        uia_stop_client_thread();
        return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
    }

    if args.lr == 0 {
        uia_stop_client_thread();
        return S_FALSE;
    }

    args.unwrap = (GetCurrentThreadId()
        == GetWindowThreadProcessId((*node).hwnd, ::core::ptr::null_mut::<DWORD>()))
        as ::core::ffi::c_int as BOOL;
    return SendMessageW(
        client_thread.hwnd,
        WM_UIA_CLIENT_GET_NODE_PROV,
        &raw mut args as WPARAM,
        node as LPARAM,
    ) as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn create_uia_node_from_hwnd(hwnd: HWND, out_node: *mut HUIANODE, node_flags: ::core::ffi::c_int) -> HRESULT {
    let mut node: *mut uia_node = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out_node.is_null() {
        return E_INVALIDARG;
    }

    *out_node = core::ptr::null_mut();

    if ((IsWindow(hwnd)) == 0) {
        return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
    }

    hr = create_uia_node(&mut node, node_flags);
    if hr < 0 {
        return hr;
    }

    (*node).hwnd = hwnd;
    hr = uia_get_providers_for_hwnd(node);
    if hr < 0 {
        free(node as *mut core::ffi::c_void);
        return hr;
    }

    hr = prepare_uia_node(node);
    if hr < 0 {
        IWineUiaNode_Release(core::ptr::addr_of_mut!((*node).IWineUiaNode_iface));
        return hr;
    }

    *out_node = core::ptr::addr_of_mut!((*node).IWineUiaNode_iface) as HUIANODE;

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaNodeFromHandle(hwnd: HWND, huianode: *mut HUIANODE) -> HRESULT {
    create_uia_node_from_hwnd(hwnd, huianode, 0)
}

#[no_mangle]
pub unsafe extern "system" fn UiaGetRootNode(huianode: *mut HUIANODE) -> HRESULT {
    UiaNodeFromHandle(GetDesktopWindow(), huianode)
}

#[no_mangle]
pub unsafe extern "system" fn UiaHasServerSideProvider(hwnd: HWND) -> BOOL {
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = create_uia_node_from_hwnd(hwnd, &mut node, (NODE_FLAG_NO_PREPARE | NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS) as i32);
    UiaNodeRelease(node);

    (hr >= 0) as BOOL
}

unsafe extern "C" fn get_focused_uia_node(in_node: HUIANODE, out_node: *mut HUIANODE) -> HRESULT {
    let node: *mut uia_node = unsafe_impl_from_IWineUiaNode(in_node as *mut IWineUiaNode);
    let desktop_node: BOOL = ((*node).hwnd == GetDesktopWindow()) as i32;
    let mut hr: HRESULT = S_OK;
    let mut v: VARIANT = core::mem::zeroed();
    let mut i: i32;

    *out_node = core::ptr::null_mut();
    VariantInit(&mut v);
    i = 0;
    while i < (*node).prov_count {
        if !(desktop_node == 0
            && ((i == (*node).creator_prov_idx)
                || ((get_node_provider_type_at_idx(node, i)) as u32 == PROV_TYPE_HWND)))
        {
            hr = get_focus_from_node_provider(
                &mut (*node).IWineUiaNode_iface,
                i,
                0,
                &mut v,
            );
            if hr < 0 {
                break;
            }

            if (V_VT!(&mut v)) as u32 != VT_EMPTY {
                hr = UiaHUiaNodeFromVariant(&mut v, out_node);
                if hr < 0 {
                    *out_node = core::ptr::null_mut();
                }
                break;
            }
        }
        i += 1;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn UiaNodeFromFocus(
    cache_req: *mut UiaCacheRequest,
    out_req: *mut *mut SAFEARRAY,
    tree_struct: *mut BSTR,
) -> HRESULT {
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut node2: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if cache_req.is_null() || out_req.is_null() || tree_struct.is_null() {
        return E_INVALIDARG;
    }

    *out_req = core::ptr::null_mut();
    *tree_struct = core::ptr::null_mut();

    hr = UiaGetRootNode(&mut node);
    if hr < 0 {
        return hr;
    }

    'exit: {
        while true {
            hr = get_focused_uia_node(node, &mut node2);
            if hr < 0 {
                break 'exit;
            }

            if node2.is_null() {
                break;
            }

            UiaNodeRelease(node);
            node = node2;
        }

        hr = UiaGetUpdatedCache(
            node,
            cache_req,
            NormalizeState_View,
            core::ptr::null_mut(),
            out_req,
            tree_struct,
        );
        if hr < 0 {
            WARN!("UiaGetUpdatedCache failed with hr %#lx\n", hr);
        }
    }

    UiaNodeRelease(node);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn UiaNodeRelease(huianode: HUIANODE) -> BOOL {
    let node: *mut uia_node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);

    if node.is_null() {
        return (FALSE) as BOOL;
    }

    IWineUiaNode_Release(&raw mut (*node).IWineUiaNode_iface);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_prop_val_from_node(
    node: *mut uia_node,
    prop_info: *const uia_prop_info,
    v: *mut VARIANT,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut i: i32;

    VariantInit(v);
    i = 0;
    while i < (*node).prov_count {
        hr = get_prop_val_from_node_provider(&raw mut (*node).IWineUiaNode_iface, prop_info, i, v);
        if ((hr) < 0) || (V_VT!(v)) as u32 != VT_EMPTY {
            break;
        }
        i += 1;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn UiaGetPropertyValue(
    huianode: HUIANODE,
    prop_id: PROPERTYID,
    out_val: *mut VARIANT,
) -> HRESULT {
    let node: *mut uia_node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut prop_info: *const uia_prop_info;
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    if node.is_null() || out_val.is_null() {
        return E_INVALIDARG;
    }

    (*out_val).n1.n2.vt = VT_UNKNOWN as VARTYPE;
    UiaGetReservedNotSupportedValue(&raw mut (*out_val).n1.n2.n3.punkVal);

    prop_info = uia_prop_info_from_id(prop_id);
    if prop_info.is_null() {
        return E_INVALIDARG;
    }

    if (*prop_info).type_ == 0 {
        return E_NOTIMPL;
    }

    match (prop_id) as u32 {
        UIA_RuntimeIdPropertyId => {
            let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
            hr = UiaGetRuntimeId(huianode, &raw mut sa);
            if hr >= 0 && !sa.is_null() {
                (*out_val).n1.n2.vt = (VT_I4 | VT_ARRAY) as VARTYPE;
                (*out_val).n1.n2.n3.parray = sa;
            }
            return S_OK;
        }

        UIA_ProviderDescriptionPropertyId => {
            hr = get_node_provider_description_string(node, &raw mut v);
            if hr >= 0 && (v.n1.n2.vt as i32) as u32 == VT_BSTR {
                *out_val = v;
            }
            return hr;
        }

        _ => {}
    }

    hr = get_prop_val_from_node(node, prop_info, &raw mut v);
    if hr >= 0 && (v.n1.n2.vt as i32) as u32 != VT_EMPTY {
        // ElementArray types come back as an array of pointers to prevent the
        // HUIANODEs from getting marshaled. We need to convert them to
        // VT_UNKNOWN here.
        if (*prop_info).type_ == UIAutomationType_ElementArray as i32 {
            uia_node_ptr_to_unk_safearray(&raw mut v);
            if (v.n1.n2.vt as i32) as u32 != VT_EMPTY {
                *out_val = v;
            }
        } else {
            *out_val = v;
        }
    }

    hr
}

unsafe extern "C" fn append_uia_runtime_id(
    mut sa: *mut SAFEARRAY,
    mut hwnd: HWND,
    mut root_opts: ProviderOptions,
) -> *mut SAFEARRAY {
    let mut i: LONG;
    let mut idx: LONG;
    let mut lbound: LONG = 0;
    let mut elems: LONG = 0;
    let mut sa2: *mut SAFEARRAY = core::ptr::null_mut();
    let mut ret: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut val: i32;

    'exit: {
        ret = core::ptr::null_mut();
        sa2 = core::ptr::null_mut();
        hr = get_safearray_bounds(sa, &raw mut lbound, &raw mut elems);
        if hr < 0 {
            break 'exit;
        }

        /* elems includes the UiaAppendRuntimeId value, so we only add 2. */
        sa2 = SafeArrayCreateVector(
            VT_I4 as VARTYPE,
            0 as LONG,
            (elems + 2) as ULONG,
        );
        if sa2.is_null() {
            break 'exit;
        }

        hr = write_runtime_id_base(sa2, hwnd);
        if hr < 0 {
            break 'exit;
        }

        if root_opts as u32 & ProviderOptions_NonClientAreaProvider as u32 != 0 {
            val = FRAGMENT_ROOT_NONCLIENT_TYPE_ID as i32;
        } else if root_opts as u32 & ProviderOptions_OverrideProvider as u32 != 0 {
            val = FRAGMENT_ROOT_OVERRIDE_TYPE_ID as i32;
        } else {
            val = FRAGMENT_ROOT_MAIN_TYPE_ID as i32;
        }

        idx = 2 as LONG;
        hr = SafeArrayPutElement(sa2, &raw mut idx, &raw mut val as *mut core::ffi::c_void);
        if hr < 0 {
            break 'exit;
        }

        i = 0 as LONG;
        while i < elems - 1 as LONG {
            idx = (lbound + 1 as LONG) + i;
            hr = SafeArrayGetElement(sa, &raw mut idx, &raw mut val as *mut core::ffi::c_void);
            if hr < 0 {
                break 'exit;
            }

            idx = (3 as LONG + i);
            hr = SafeArrayPutElement(sa2, &raw mut idx, &raw mut val as *mut core::ffi::c_void);
            if hr < 0 {
                break 'exit;
            }
            i += 1;
        }

        ret = sa2;
    }

    // exit:
    if ret.is_null() {
        SafeArrayDestroy(sa2);
    }
    SafeArrayDestroy(sa);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn UiaGetRuntimeId(huianode: HUIANODE, runtime_id: *mut *mut SAFEARRAY) -> HRESULT {
    let prop_info = uia_prop_info_from_id((UIA_RuntimeIdPropertyId) as PROPERTYID);
    let node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut hr: HRESULT;

    if node.is_null() || runtime_id.is_null() {
        return E_INVALIDARG;
    }

    *runtime_id = core::ptr::null_mut();

    /* Provide an HWND based runtime ID if the node has an HWND. */
    if !(*node).hwnd.is_null() {
        let mut sa: *mut SAFEARRAY;

        sa = SafeArrayCreateVector((VT_I4) as u16, 0, 2);
        if sa.is_null() {
            return E_FAIL;
        }

        hr = write_runtime_id_base(sa, (*node).hwnd);
        if hr < 0 {
            SafeArrayDestroy(sa);
            return hr;
        }

        *runtime_id = sa;
        return S_OK;
    } else {
        let mut v: VARIANT = core::mem::zeroed();

        hr = get_prop_val_from_node(node, prop_info, &mut v);
        if hr < 0 {
            VariantClear(&mut v);
            return hr;
        }

        if (V_VT!(&mut v)) as u32 == (VT_I4 | VT_ARRAY) {
            *runtime_id = V_ARRAY!(&mut v);
        }
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaHUiaNodeFromVariant(in_val: *mut VARIANT, huianode: *mut HUIANODE) -> HRESULT {
    let expected_vt: VARTYPE = if core::mem::size_of::<*mut core::ffi::c_void>() == 8 as usize { (VT_I8) as u16 } else { (VT_I4) as u16 };

    if in_val.is_null() || huianode.is_null() {
        return E_INVALIDARG;
    }

    *huianode = core::ptr::null_mut();
    if ((*in_val).n1.n2.vt != expected_vt) && (((*in_val).n1.n2.vt) as u32 != VT_UNKNOWN) {
        WARN!("Invalid vt %d\n", (*in_val).n1.n2.vt as i32);
        return E_INVALIDARG;
    }

    if ((*in_val).n1.n2.vt) as u32 == VT_UNKNOWN {
        if !(*in_val).n1.n2.n3.punkVal.is_null() {
            (((*(*(*in_val).n1.n2.n3.punkVal).lpVtbl).AddRef).unwrap_unchecked())((*in_val).n1.n2.n3.punkVal);
        }
        *huianode = (*in_val).n1.n2.n3.punkVal as HUIANODE;
    } else {
        #[cfg(target_pointer_width = "64")]
        {
            *huianode = (*in_val).n1.n2.n3.llVal as HUIANODE;
        }
        #[cfg(not(target_pointer_width = "64"))]
        {
            *huianode = (*in_val).n1.n2.n3.lVal as HUIANODE;
        }
    }

    S_OK
}

unsafe extern "system" fn default_uia_provider_callback(
    mut hwnd: HWND,
    mut prov_type: ProviderType,
) -> *mut SAFEARRAY {
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    static mut fixme_once: BOOL = 0;
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    match prov_type as u32 {
        1 => {
            let mut acc: *mut IAccessible = core::ptr::null_mut();
            hr = AccessibleObjectFromWindow(
                hwnd,
                OBJID_CLIENT as DWORD,
                &raw const IID_IAccessible,
                &raw mut acc as *mut *mut core::ffi::c_void,
            );
            if !(hr < 0 || acc.is_null()) {
                hr = create_msaa_provider(
                    acc,
                    CHILDID_SELF as LONG,
                    hwnd,
                    (TRUE) as BOOL,
                    (TRUE) as BOOL,
                    &raw mut elprov,
                );
                if hr < 0 {
                    WARN!(
                        "Failed to create MSAA proxy provider with hr %#lx\n",
                        hr
                    );
                }
                IAccessible_Release(acc);
            }
        }
        2 => {
            let fresh = fixme_once;
            fixme_once += 1;
            if fresh == 0 {
                FIXME!("Default ProviderType_NonClientArea provider unimplemented.\n");
            }
        }
        0 => {
            hr = create_base_hwnd_provider(hwnd, &raw mut elprov);
            if hr < 0 {
                WARN!("create_base_hwnd_provider failed with hr %#lx\n", hr);
            }
        }
        _ => {}
    }

    if !elprov.is_null() {
        let mut idx: LONG = 0;
        sa = SafeArrayCreateVector(
            (VT_UNKNOWN) as u16,
            0,
            1,
        );
        if !sa.is_null() {
            SafeArrayPutElement(sa, &raw mut idx, elprov as *mut core::ffi::c_void);
        }
        IRawElementProviderSimple_Release(elprov);
    }

    sa
}

unsafe extern "C" fn uia_get_clientside_provider(
    mut node: *mut uia_node,
    mut prov_type: ::core::ffi::c_int,
    mut node_prov_type: ::core::ffi::c_int,
) -> HRESULT {
    let mut elprov: *mut IRawElementProviderSimple = ::core::ptr::null_mut::<IRawElementProviderSimple>();
    let mut lbound: LONG = 0;
    let mut elems: LONG = 0;
    let mut sa: *mut SAFEARRAY = ::core::ptr::null_mut::<SAFEARRAY>();
    let mut unk: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();
    let mut vt: VARTYPE = 0;
    let mut hr: HRESULT = 0;

    if (*node).ignore_clientside_hwnd_provs != 0 {
        return S_OK;
    }

    sa = (uia_provider_callback.unwrap_unchecked())((*node).hwnd, prov_type as ProviderType);
    if sa.is_null() {
        return S_OK;
    }

    hr = SafeArrayGetVartype(sa, &raw mut vt);
    'exit: {
        if hr < 0 || (vt) as u32 != VT_UNKNOWN {
            break 'exit;
        }

        hr = get_safearray_bounds(sa, &raw mut lbound, &raw mut elems);
        if hr < 0 {
            break 'exit;
        }

        /* Returned SAFEARRAY can only have 1 element. */
        if elems != 1 {
            WARN!("Invalid element count %ld for returned SAFEARRAY\n", elems);
            break 'exit;
        }

        hr = SafeArrayGetElement(sa, &raw mut lbound, &raw mut unk as *mut ::core::ffi::c_void);
        if hr < 0 {
            break 'exit;
        }

        hr = IUnknown_QueryInterface(
            unk,
            &raw const IID_IRawElementProviderSimple,
            &raw mut elprov as *mut *mut ::core::ffi::c_void,
        );
        IUnknown_Release(unk);
        if hr < 0 || elprov.is_null() {
            WARN!("Failed to get IRawElementProviderSimple from returned SAFEARRAY.\n");
            hr = S_OK;
            break 'exit;
        }

        hr = create_wine_uia_provider(node, elprov, node_prov_type);
        IRawElementProviderSimple_Release(elprov);
    }

    if hr < 0 {
        WARN!("Failed to get clientside provider, hr %#lx\n", hr);
    }
    SafeArrayDestroy(sa);
    return hr;
}

unsafe extern "C" fn uia_get_providers_for_hwnd(node: *mut uia_node) -> HRESULT {
    static mut fixme_once: BOOL = 0;
    let mut hr: HRESULT;

    hr = uia_get_provider_from_hwnd(node);
    if hr < 0 {
        return hr;
    }

    if (*node).prov[PROV_TYPE_MAIN as usize].is_null() {
        hr = uia_get_clientside_provider(node, ProviderType_Proxy as _, PROV_TYPE_MAIN as _);
        if hr < 0 {
            return hr;
        }
    }

    if (*node).prov[PROV_TYPE_OVERRIDE as usize].is_null() && {
        let fresh = fixme_once;
        fixme_once = fixme_once + 1;
        fresh == 0
    } {
        WINE_FIXME!("Override provider callback currently unimplemented.\n");
    }

    if (*node).prov[PROV_TYPE_NONCLIENT as usize].is_null() {
        hr = uia_get_clientside_provider(node, ProviderType_NonClientArea as _, PROV_TYPE_NONCLIENT as _);
        if hr < 0 {
            return hr;
        }
    }

    if (*node).prov[PROV_TYPE_HWND as usize].is_null() {
        hr = uia_get_clientside_provider(node, ProviderType_BaseHwnd as _, PROV_TYPE_HWND as _);
        if hr < 0 {
            return hr;
        }
    }

    if (*node).prov_count == 0 {
        if uia_provider_callback
            == Some(default_uia_provider_callback as UiaProviderCallback)
        {
            return E_NOTIMPL;
        } else {
            return E_FAIL;
        }
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn UiaRegisterProviderCallback(callback: Option<UiaProviderCallback>) {
    if !callback.is_none() {
        uia_provider_callback = callback;
    } else {
        uia_provider_callback = Some(default_uia_provider_callback);
    }
}
#[no_mangle]
pub unsafe extern "C" fn uia_condition_matched(hr: HRESULT) -> BOOL {
    if hr == S_FALSE {
        return (FALSE) as BOOL;
    } else {
        return (TRUE) as BOOL;
    }
}

unsafe extern "C" fn uia_property_condition_check(
    node: HUIANODE,
    prop_cond: *mut UiaPropertyCondition,
) -> HRESULT {
    let prop_info: *const uia_prop_info = uia_prop_info_from_id((*prop_cond).PropertyId);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    if prop_info.is_null() {
        return E_INVALIDARG;
    }

    match ((*prop_info).type_) as u32 {
        UIAutomationType_Bool | UIAutomationType_IntArray => {}
        _ => {
            FIXME!("PropertyCondition comparison unimplemented for type %#x\n", (*prop_info).type_);
            return E_NOTIMPL;
        }
    }

    hr = UiaGetPropertyValue(node, (*prop_info).prop_id, &mut v);
    if hr < 0 || (V_VT!(&v)) as u32 == VT_UNKNOWN {
        return S_FALSE;
    }

    if V_VT!(&v) == V_VT!(&(*prop_cond).Value) {
        match ((*prop_info).type_) as u32 {
            UIAutomationType_Bool => {
                if V_BOOL!(&v) == V_BOOL!(&(*prop_cond).Value) {
                    hr = S_OK;
                } else {
                    hr = S_FALSE;
                }
            }
            UIAutomationType_IntArray => {
                if uia_compare_safearrays(
                    V_ARRAY!(&v),
                    V_ARRAY!(&(*prop_cond).Value),
                    (*prop_info).type_,
                ) == 0
                {
                    hr = S_OK;
                } else {
                    hr = S_FALSE;
                }
            }
            _ => {}
        }
    } else {
        hr = S_FALSE;
    }

    VariantClear(&mut v);
    hr
}
#[no_mangle]
pub unsafe extern "C" fn uia_condition_check(node: HUIANODE, condition: *mut UiaCondition) -> HRESULT {
    let mut hr: HRESULT;

    match (*condition).ConditionType as u32 {
        x if x == ConditionType_True as u32 => {
            return S_OK;
        }
        x if x == ConditionType_False as u32 => {
            return S_FALSE;
        }
        x if x == ConditionType_Not as u32 => {
            let not_cond: *mut UiaNotCondition = condition as *mut UiaNotCondition;

            hr = uia_condition_check(node, (*not_cond).pConditions);
            if hr < 0 {
                return hr;
            }

            if uia_condition_matched(hr) != 0 {
                return S_FALSE;
            } else {
                return S_OK;
            }
        }
        x if x == ConditionType_And as u32 || x == ConditionType_Or as u32 => {
            let and_or_cond: *mut UiaAndOrCondition = condition as *mut UiaAndOrCondition;
            let mut i: i32;

            i = 0;
            while i < (*and_or_cond).cConditions {
                hr = uia_condition_check(node, *(*and_or_cond).ppConditions.offset(i as isize));
                if hr < 0 {
                    return hr;
                }

                if (*condition).ConditionType as u32 == ConditionType_And as u32
                    && uia_condition_matched(hr) == 0
                {
                    return S_FALSE;
                } else if (*condition).ConditionType as u32 == ConditionType_Or as u32
                    && uia_condition_matched(hr) != 0
                {
                    return S_OK;
                }
                i += 1;
            }

            if (*condition).ConditionType as u32 == ConditionType_Or as u32 {
                return S_FALSE;
            } else {
                return S_OK;
            }
        }
        x if x == ConditionType_Property as u32 => {
            return uia_property_condition_check(node, condition as *mut UiaPropertyCondition);
        }
        _ => {
            WARN!("Invalid condition type %d\n", (*condition).ConditionType as u32);
            return E_INVALIDARG;
        }
    }
}

unsafe extern "C" fn uia_node_normalize(huianode: HUIANODE, cond: *mut UiaCondition, normalized_node: *mut HUIANODE) -> HRESULT {
    let node: *mut uia_node = impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut hr: HRESULT;

    *normalized_node = core::ptr::null_mut();
    if !cond.is_null() {
        hr = uia_condition_check(huianode, cond);
        if hr < 0 {
            return hr;
        }

        /*
         * If our initial node doesn't match our normalization condition, need
         * to get the nearest ancestor that does.
         */
        if ((uia_condition_matched(hr)) == 0) {
            return conditional_navigate_uia_node(node, NavigateDirection_Parent as i32, cond, normalized_node);
        }
    }

    *normalized_node = huianode;
    IWineUiaNode_AddRef(&raw mut (*node).IWineUiaNode_iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn UiaGetUpdatedCache(
    huianode: HUIANODE,
    cache_req: *mut UiaCacheRequest,
    normalize_state: NormalizeState,
    normalize_cond: *mut UiaCondition,
    out_req: *mut *mut SAFEARRAY,
    tree_struct: *mut BSTR,
) -> HRESULT {
    let mut current_block: u64;
    let node: *mut uia_node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut cond: *mut UiaCondition = core::ptr::null_mut::<UiaCondition>();
    let mut sabound: [SAFEARRAYBOUND; 2] = [tagSAFEARRAYBOUND {
        cElements: 0,
        lLbound: 0,
    }; 2];
    let mut ret_node: HUIANODE = core::ptr::null_mut::<HUIANODE__>();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut idx: [LONG; 2] = [0; 2];
    let mut hr: HRESULT = 0;
    let mut v: VARIANT = core::mem::zeroed();
    let mut i: i32 = 0;

    if node.is_null() || out_req.is_null() || tree_struct.is_null() || cache_req.is_null() {
        return E_INVALIDARG;
    }

    *tree_struct = core::ptr::null_mut::<OLECHAR>();
    *out_req = core::ptr::null_mut::<SAFEARRAY>();

    if (*cache_req).Scope as u32 != TreeScope_Element as u32 {
        return E_NOTIMPL;
    }

    if (*cache_req).cPatterns != 0 && !(*cache_req).pPatterns.is_null() {
        FIXME!("Pattern caching currently unimplemented\n");
    }

    if (*cache_req).cProperties != 0 && !(*cache_req).pProperties.is_null() {
        i = 0;
        while i < (*cache_req).cProperties {
            if uia_prop_info_from_id(*(*cache_req).pProperties.offset(i as isize)).is_null() {
                return E_INVALIDARG;
            }
            i += 1;
        }
    }

    match normalize_state as u32 {
        0 => {
            cond = core::ptr::null_mut::<UiaCondition>();
        }
        1 => {
            cond = (*cache_req).pViewCondition;
        }
        2 => {
            cond = normalize_cond;
        }
        _ => {
            WARN!("Invalid normalize_state %d\n", normalize_state as u32);
            return E_INVALIDARG;
        }
    }

    hr = uia_node_normalize(huianode, cond, &raw mut ret_node);
    if hr < 0 {
        return hr;
    }

    if ret_node.is_null() {
        *tree_struct = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
        return S_OK;
    }

    sabound[0 as usize].cElements = 1;
    sabound[1 as usize].cElements =
        (1 + (*cache_req).cProperties) as ULONG;
    sabound[0 as usize].lLbound = 0;
    sabound[1 as usize].lLbound =
        sabound[0 as usize].lLbound;
    sa = SafeArrayCreate(
        VT_VARIANT as VARTYPE,
        2 as UINT,
        &raw mut sabound as *mut SAFEARRAYBOUND,
    );
    if sa.is_null() {
        WARN!("Failed to create safearray\n");
        hr = E_FAIL;
        // goto exit
    } else {
        get_variant_for_node(ret_node, &raw mut v);
        idx[0 as usize] = 1;
        idx[0 as usize] = 0;

        hr = SafeArrayPutElement(sa, &raw mut idx as *mut LONG, &raw mut v as *mut core::ffi::c_void);
        if hr >= 0 {
            idx[0 as usize] = 0;
            VariantClear(&raw mut v);
            i = 0;
            loop {
                if !(i < (*cache_req).cProperties) {
                    current_block = 12758904613967585247;
                    break;
                }
                hr = UiaGetPropertyValue(
                    ret_node,
                    *(*cache_req).pProperties.offset(i as isize),
                    &raw mut v,
                );
                // Don't fail on unimplemented properties.
                if hr < 0 && hr != E_NOTIMPL {
                    current_block = 10409179138391967185;
                    break;
                }
                idx[1 as usize] = (1 + i) as LONG;
                hr = SafeArrayPutElement(sa, &raw mut idx as *mut LONG, &raw mut v as *mut core::ffi::c_void);
                VariantClear(&raw mut v);
                if hr < 0 {
                    current_block = 10409179138391967185;
                    break;
                }
                i += 1;
            }
            match current_block {
                10409179138391967185 => {}
                _ => {
                    *out_req = sa;
                    *tree_struct = SysAllocString(RUSTCONV_WSTR_32822BD9F824.as_ptr());
                }
            }
        }
    }

    // exit:
    if hr < 0 {
        SafeArrayDestroy(sa);
        UiaNodeRelease(ret_node);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn UiaNavigate(
    huianode: HUIANODE,
    dir: NavigateDirection,
    nav_condition: *mut UiaCondition,
    cache_req: *mut UiaCacheRequest,
    out_req: *mut *mut SAFEARRAY,
    tree_struct: *mut BSTR,
) -> HRESULT {
    let node: *mut uia_node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut node2: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if node.is_null() || nav_condition.is_null() || cache_req.is_null() || out_req.is_null() || tree_struct.is_null() {
        return E_INVALIDARG;
    }

    *out_req = core::ptr::null_mut();
    *tree_struct = core::ptr::null_mut();

    hr = conditional_navigate_uia_node(node, dir as i32, nav_condition, &mut node2 as *mut HUIANODE);
    if (hr >= 0) && !node2.is_null() {
        hr = UiaGetUpdatedCache(
            node2,
            cache_req,
            NormalizeState_None,
            core::ptr::null_mut(),
            out_req,
            tree_struct,
        );
        if hr < 0 {
            WARN!("UiaGetUpdatedCache failed with hr %#lx\n", hr);
        }
        UiaNodeRelease(node2);
    }

    hr
}

unsafe extern "C" fn uia_cache_request_combine(reqs: *mut *mut SAFEARRAY, reqs_count: i32, out_req: *mut SAFEARRAY) -> HRESULT {
    let mut idx: [LONG; 2] = [0; 2];
    let mut lbound: [LONG; 2] = [0; 2];
    let mut elems: [LONG; 2] = [0; 2];
    let mut cur_offset: LONG = 0;
    let mut i: i32;
    let mut x: i32;
    let mut y: i32;
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    i = cur_offset as i32;
    while i < reqs_count {
        if (*reqs.offset(i as isize)).is_null() {
            i += 1;
            continue;
        }

        x = 0;
        while x < 2 {
            hr = get_safearray_dim_bounds(*reqs.offset(i as isize), (1 + x) as UINT, &mut lbound[x as usize], &mut elems[x as usize]);
            if ((hr) < 0) {
                return hr;
            }
            x += 1;
        }

        x = 0;
        while (x as LONG) < elems[0 as usize] {
            y = 0;
            while (y as LONG) < elems[1 as usize] {
                idx[0 as usize] = x as LONG + lbound[0 as usize];
                idx[1 as usize] = y as LONG + lbound[1 as usize];
                hr = SafeArrayGetElement(*reqs.offset(i as isize), idx.as_mut_ptr(), &mut v as *mut VARIANT as *mut core::ffi::c_void);
                if ((hr) < 0) {
                    return hr;
                }

                idx[0 as usize] = x as LONG + cur_offset;
                idx[1 as usize] = y as LONG;
                hr = SafeArrayPutElement(out_req, idx.as_mut_ptr(), &mut v as *mut VARIANT as *mut core::ffi::c_void);
                if ((hr) < 0) {
                    return hr;
                }
                y += 1;
            }
            x += 1;
        }

        cur_offset += elems[0 as usize];
        i += 1;
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaFind(huianode: HUIANODE, find_params: *mut UiaFindParams, cache_req: *mut UiaCacheRequest, out_req: *mut *mut SAFEARRAY, out_offsets: *mut *mut SAFEARRAY, out_tree_structs: *mut *mut SAFEARRAY) -> HRESULT {
    let mut prop_cond = UiaPropertyCondition { ConditionType: ConditionType_Property, PropertyId: (UIA_RuntimeIdPropertyId as i32), Value: core::mem::zeroed(), Flags: PropertyConditionFlags_None };
    let node: *mut uia_node = unsafe_impl_from_IWineUiaNode(huianode as *mut IWineUiaNode);
    let mut runtime_id: *mut SAFEARRAY = unsafe { core::mem::zeroed() };
    let mut req: *mut SAFEARRAY;
    let mut offsets: *mut SAFEARRAY;
    let mut tree_structs: *mut SAFEARRAY;
    let mut tmp_reqs: *mut *mut SAFEARRAY;
    let mut sibling_stop_cond: *mut UiaCondition;
    let mut nodes: uia_node_array = uia_node_array { nodes: core::ptr::null_mut(), node_count: 0, node_arr_size: 0 };
    let mut idx: LONG;
    let mut lbound: LONG = unsafe { core::mem::zeroed() };
    let mut elems: LONG = unsafe { core::mem::zeroed() };
    let mut cur_offset: LONG;
    let mut sabound: [SAFEARRAYBOUND; 2] = core::mem::zeroed();
    let mut i: ::core::ffi::c_int;
    let mut cur_depth: ::core::ffi::c_int = 0;
    let mut tree_struct: BSTR = unsafe { core::mem::zeroed() };
    let mut root_found: BOOL;
    let mut hr: HRESULT;

    if node.is_null() || find_params.is_null() || cache_req.is_null() || out_req.is_null() || out_offsets.is_null() || out_tree_structs.is_null() {
        return E_INVALIDARG;
    }

    *out_tree_structs = core::ptr::null_mut();
    *out_offsets = core::ptr::null_mut();
    *out_req = core::ptr::null_mut();
    tree_structs = core::ptr::null_mut();
    offsets = core::ptr::null_mut();
    req = core::ptr::null_mut();
    tmp_reqs = core::ptr::null_mut();

    hr = UiaGetRuntimeId(huianode, &mut runtime_id);
    if hr >= 0 && !runtime_id.is_null() {
        prop_cond.Value.n1.n2.vt = (VT_I4 | VT_ARRAY) as VARTYPE;
        prop_cond.Value.n1.n2.n3.parray = runtime_id;
        sibling_stop_cond = &mut prop_cond as *mut _ as *mut UiaCondition;
    } else {
        sibling_stop_cond = &UiaFalseCondition as *const _ as *mut UiaCondition;
    }

    if (*find_params).ExcludeRoot != 0 {
        root_found = (FALSE) as BOOL;
    } else {
        root_found = (TRUE) as BOOL;
    }

    IWineUiaNode_AddRef(&mut (*node).IWineUiaNode_iface);
    hr = traverse_uia_node_tree(
        huianode,
        (*cache_req).pViewCondition,
        (*find_params).pFindCondition,
        sibling_stop_cond,
        (*cache_req).pViewCondition,
        (TreeTraversalOptions_Default) as i32,
        (TRUE) as BOOL,
        (*find_params).FindFirst,
        &mut root_found,
        (*find_params).MaxDepth,
        &mut cur_depth,
        &mut nodes,
    );
    if hr < 0 || nodes.node_count == 0 {
        // exit
        VariantClear(&mut prop_cond.Value);
        clear_node_array(&mut nodes);
        if !tmp_reqs.is_null() {
            i = 0;
            while i < nodes.node_count {
                SafeArrayDestroy(*tmp_reqs.offset(i as isize));
                i += 1;
            }
            free((tmp_reqs).cast());
        }
        if hr < 0 {
            SafeArrayDestroy(tree_structs);
            SafeArrayDestroy(offsets);
            SafeArrayDestroy(req);
        }
        return hr;
    }

    offsets = SafeArrayCreateVector(VT_I4 as VARTYPE, 0, nodes.node_count as ULONG);
    if offsets.is_null() {
        hr = E_FAIL;
        // exit
        VariantClear(&mut prop_cond.Value);
        clear_node_array(&mut nodes);
        if !tmp_reqs.is_null() {
            i = 0;
            while i < nodes.node_count {
                SafeArrayDestroy(*tmp_reqs.offset(i as isize));
                i += 1;
            }
            free((tmp_reqs).cast());
        }
        if hr < 0 {
            SafeArrayDestroy(tree_structs);
            SafeArrayDestroy(offsets);
            SafeArrayDestroy(req);
        }
        return hr;
    }

    tree_structs = SafeArrayCreateVector(VT_BSTR as VARTYPE, 0, nodes.node_count as ULONG);
    if tree_structs.is_null() {
        hr = E_FAIL;
        // exit
        VariantClear(&mut prop_cond.Value);
        clear_node_array(&mut nodes);
        if !tmp_reqs.is_null() {
            i = 0;
            while i < nodes.node_count {
                SafeArrayDestroy(*tmp_reqs.offset(i as isize));
                i += 1;
            }
            free((tmp_reqs).cast());
        }
        if hr < 0 {
            SafeArrayDestroy(tree_structs);
            SafeArrayDestroy(offsets);
            SafeArrayDestroy(req);
        }
        return hr;
    }

    tmp_reqs = calloc(nodes.node_count as usize, core::mem::size_of::<*mut SAFEARRAY>()) as *mut *mut SAFEARRAY;
    if tmp_reqs.is_null() {
        hr = E_OUTOFMEMORY;
        // exit
        VariantClear(&mut prop_cond.Value);
        clear_node_array(&mut nodes);
        if !tmp_reqs.is_null() {
            i = 0;
            while i < nodes.node_count {
                SafeArrayDestroy(*tmp_reqs.offset(i as isize));
                i += 1;
            }
            free((tmp_reqs).cast());
        }
        if hr < 0 {
            SafeArrayDestroy(tree_structs);
            SafeArrayDestroy(offsets);
            SafeArrayDestroy(req);
        }
        return hr;
    }

    cur_offset = 0;
    i = cur_offset as ::core::ffi::c_int;
    let mut failed = false;
    while i < nodes.node_count {
        hr = UiaGetUpdatedCache(*nodes.nodes.offset(i as isize), cache_req, NormalizeState_None, core::ptr::null_mut(), tmp_reqs.offset(i as isize), &mut tree_struct);
        if hr < 0 {
            failed = true;
            break;
        }
        idx = i as LONG;
        hr = SafeArrayPutElement(tree_structs, &mut idx, (tree_struct).cast());
        SysFreeString(tree_struct);
        if hr < 0 {
            failed = true;
            break;
        }
        hr = SafeArrayPutElement(offsets, &mut idx, (&raw mut cur_offset).cast());
        if hr < 0 {
            failed = true;
            break;
        }
        if (*tmp_reqs.offset(i as isize)).is_null() {
            i += 1;
            continue;
        }
        hr = get_safearray_dim_bounds(*tmp_reqs.offset(i as isize), 1, &mut lbound, &mut elems);
        if hr < 0 {
            failed = true;
            break;
        }
        cur_offset += elems;
        i += 1;
    }

    if !failed {
        if nodes.node_count == 1 {
            req = *tmp_reqs.offset(0 as isize);
            free((tmp_reqs).cast());
            tmp_reqs = core::ptr::null_mut();
        } else {
            sabound[0 as usize].lLbound = 0;
            sabound[1 as usize].lLbound = sabound[0 as usize].lLbound;
            sabound[0 as usize].cElements = cur_offset as ULONG;
            sabound[1 as usize].cElements = (1 + (*cache_req).cProperties + (*cache_req).cPatterns) as ULONG;
            req = SafeArrayCreate((VT_VARIANT) as u16, 2, sabound.as_mut_ptr());
            if req.is_null() {
                hr = E_FAIL;
                failed = true;
            } else {
                hr = uia_cache_request_combine(tmp_reqs, nodes.node_count, req);
                if hr < 0 {
                    failed = true;
                }
            }
        }
    }

    if !failed {
        *out_tree_structs = tree_structs;
        *out_offsets = offsets;
        *out_req = req;
    }

    // exit
    VariantClear(&mut prop_cond.Value);
    clear_node_array(&mut nodes);

    if !tmp_reqs.is_null() {
        i = 0;
        while i < nodes.node_count {
            SafeArrayDestroy(*tmp_reqs.offset(i as isize));
            i += 1;
        }
        free((tmp_reqs).cast());
    }

    if hr < 0 {
        SafeArrayDestroy(tree_structs);
        SafeArrayDestroy(offsets);
        SafeArrayDestroy(req);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn UiaEventRemoveWindow(
    huiaevent: HUIAEVENT,
    hwnd: HWND,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", huiaevent, hwnd);
    E_NOTIMPL
}

// COM vtable tables — generated from uia_client.c by vtbl_gen.py
/// uia_client.c:613 `static const IWineUiaNodeVtbl uia_node_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_node_vtbl: IWineUiaNodeVtbl = IWineUiaNodeVtbl {
    QueryInterface: Some(uia_node_QueryInterface),
    AddRef: Some(uia_node_AddRef),
    Release: Some(uia_node_Release),
    get_provider: Some(uia_node_get_provider),
    get_prop_val: Some(uia_node_get_prop_val),
    disconnect: Some(uia_node_disconnect),
    get_hwnd: Some(uia_node_get_hwnd),
    attach_event: Some(uia_node_attach_event),
};

/// uia_client.c:2013 `static const IWineUiaProviderVtbl uia_provider_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_provider_vtbl: IWineUiaProviderVtbl = IWineUiaProviderVtbl {
    QueryInterface: Some(uia_provider_QueryInterface),
    AddRef: Some(uia_provider_AddRef),
    Release: Some(uia_provider_Release),
    get_prop_val: Some(uia_provider_get_prop_val),
    get_prov_opts: Some(uia_provider_get_prov_opts),
    has_parent: Some(uia_provider_has_parent),
    navigate: Some(uia_provider_navigate),
    get_focus: Some(uia_provider_get_focus),
    attach_event: Some(uia_provider_attach_event),
    respond_to_win_event: Some(uia_provider_respond_to_win_event),
    create_node_from_prov: Some(uia_provider_create_node_from_prov),
};

/// uia_client.c:2509 `static const IWineUiaProviderVtbl uia_nested_node_provider_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_nested_node_provider_vtbl: IWineUiaProviderVtbl = IWineUiaProviderVtbl {
    QueryInterface: Some(uia_nested_node_provider_QueryInterface),
    AddRef: Some(uia_nested_node_provider_AddRef),
    Release: Some(uia_nested_node_provider_Release),
    get_prop_val: Some(uia_nested_node_provider_get_prop_val),
    get_prov_opts: Some(uia_nested_node_provider_get_prov_opts),
    has_parent: Some(uia_nested_node_provider_has_parent),
    navigate: Some(uia_nested_node_provider_navigate),
    get_focus: Some(uia_nested_node_provider_get_focus),
    attach_event: Some(uia_nested_node_provider_attach_event),
    respond_to_win_event: Some(uia_nested_node_provider_respond_to_win_event),
    create_node_from_prov: Some(uia_nested_node_provider_create_node_from_prov),
};
