use crate::uiautomationcore::uia_client::UiaFind;
use crate::uiautomationcore::uia_client::UiaGetPropertyValue;
use crate::uiautomationcore::uia_main::UiaGetReservedMixedAttributeValue;
use crate::uiautomationcore::uia_main::UiaGetReservedNotSupportedValue;
use crate::uiautomationcore::uia_client::UiaGetRootNode;
use crate::uiautomationcore::uia_client::UiaGetRuntimeId;
use crate::uiautomationcore::uia_client::UiaGetUpdatedCache;
use crate::uiautomationcore::uia_client::UiaHUiaNodeFromVariant;
use crate::uiautomationcore::uia_client::UiaNavigate;
use crate::uiautomationcore::uia_client::UiaNodeFromFocus;
use crate::uiautomationcore::uia_client::UiaNodeFromHandle;
use crate::uiautomationcore::uia_client::UiaNodeRelease;
use crate::uiautomationcore::uia_event::UiaRemoveEvent;
use crate::uiautomationcore::uia_event::create_msaa_provider_from_hwnd;
use crate::uiautomationcore::uia_client::create_node_from_node_provider;
use crate::uiautomationcore::uia_client::create_uia_node_from_elprov;
use crate::uiautomationcore::uia_client::create_uia_node_from_hwnd;
use crate::uiautomationcore::uia_client::get_focus_from_node_provider;
use crate::uiautomationcore::uia_utils::get_interface_in_git;
use crate::uiautomationcore::uia_utils::get_safearray_bounds;
use crate::uiautomationcore::uia_utils::register_interface_in_git;
use crate::uiautomationcore::uia_event::uia_add_clientside_event;
use crate::uiautomationcore::uia_event::uia_clientside_event_start_event_thread;
use crate::uiautomationcore::uia_utils::uia_compare_safearrays;
use crate::uiautomationcore::uia_ids::uia_control_type_info_from_id;
use crate::uiautomationcore::uia_event::uia_event_advise_node;
use crate::uiautomationcore::uia_event::uia_event_check_node_within_event_scope;
use crate::uiautomationcore::uia_event::uia_event_for_each;
use crate::uiautomationcore::uia_event::uia_event_invoke;
use crate::uiautomationcore::uia_utils::uia_hwnd_is_visible;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_add_hwnd;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_check_hwnd;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_destroy;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_init;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_remove_hwnd;
use crate::uiautomationcore::uia_client::uia_node_from_lresult;
use crate::uiautomationcore::uia_client::uia_node_lresult_release;
use crate::uiautomationcore::uia_ids::uia_prop_info_from_id;
use crate::uiautomationcore::uia_utils::unregister_interface_in_git;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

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

static mut com_event_handlers: uia_com_event_handlers = uia_com_event_handlers {
    handler_event_id_map: rb_tree {
        compare: None,
        root: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
    },
    handler_map: rb_tree {
        compare: None,
        root: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
    },
    handler_count: 0,
};

static mut com_event_handlers_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut com_event_handlers_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut com_event_handlers_cs_debug.ProcessLocksList,
            Blink: &raw mut com_event_handlers_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut com_event_handlers_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const com_event_handlers_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

pub type HRESULT_T = i32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_or_condition {
    pub IUIAutomationOrCondition_iface: IUIAutomationOrCondition,
    pub ref_: LONG,
    pub child_ifaces: *mut *mut IUIAutomationCondition,
    pub child_count: i32,
    pub condition: UiaAndOrCondition,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_not_condition {
    pub IUIAutomationNotCondition_iface: IUIAutomationNotCondition,
    pub ref_: LONG,
    pub child_iface: *mut IUIAutomationCondition,
    pub condition: UiaNotCondition,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_property_condition {
    pub IUIAutomationPropertyCondition_iface: IUIAutomationPropertyCondition,
    pub ref_: LONG,
    pub condition: UiaPropertyCondition,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_bool_condition {
    pub IUIAutomationBoolCondition_iface: IUIAutomationBoolCondition,
    pub ref_: LONG,
    pub condition: UiaCondition,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_cache_request {
    pub IUIAutomationCacheRequest_iface: IUIAutomationCacheRequest,
    pub ref_: LONG,
    pub view_condition: *mut IUIAutomationCondition,
    pub cache_req: UiaCacheRequest,
    pub prop_ids: *mut i32,
    pub prop_ids_count: i32,
    pub prop_ids_arr_size: SIZE_T,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_com_event_handlers {
    pub handler_event_id_map: rb_tree,
    pub handler_map: rb_tree,
    pub handler_count: LONG,
}


#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_event_handler_identifier {
    pub handler_iface: *mut IUnknown,
    pub runtime_id: *mut SAFEARRAY,
    pub event_id: i32,
}


#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_com_event {
    pub git_cookie: DWORD,
    pub event: HUIAEVENT,
    pub from_cui8: BOOL,
    pub focus_hwnd_map: rb_tree,
    pub event_handler_map_list_entry: list,
    pub handler_map: *mut uia_event_handler_map_entry,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_element_array {
    pub IUIAutomationElementArray_iface: IUIAutomationElementArray,
    pub ref_: LONG,
    pub elements: *mut *mut IUIAutomationElement,
    pub elements_count: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_cache_property {
    pub prop_id: i32,
    pub prop_val: VARIANT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_element {
    pub IUIAutomationElement9_iface: IUIAutomationElement9,
    pub ref_: LONG,
    pub from_cui8: BOOL,
    pub node: HUIANODE,
    pub cached_props: *mut uia_cache_property,
    pub cached_props_count: i32,
    pub marshal: *mut IUnknown,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_tree_walker {
    pub IUIAutomationTreeWalker_iface: IUIAutomationTreeWalker,
    pub ref_: LONG,
    pub default_cache_req: *mut IUIAutomationCacheRequest,
    pub nav_cond: *mut IUIAutomationCondition,
    pub cond_struct: *mut UiaCondition,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_iface {
    pub IUIAutomation6_iface: IUIAutomation6,
    pub ref_: LONG,
    pub is_cui8: BOOL,
}
unsafe extern "C" fn impl_from_IUIAutomationOrCondition(iface: *mut IUIAutomationOrCondition) -> *mut uia_or_condition {
    return CONTAINING_RECORD!(iface, uia_or_condition, IUIAutomationOrCondition_iface);
}

unsafe extern "system" fn uia_or_condition_QueryInterface(iface: *mut IUIAutomationOrCondition, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IUIAutomationOrCondition) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationCondition) != 0 ||
            IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationOrCondition_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_or_condition_AddRef(iface: *mut IUIAutomationOrCondition) -> ULONG {
    let uia_or_condition: *mut uia_or_condition = impl_from_IUIAutomationOrCondition(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*uia_or_condition).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_or_condition_Release(iface: *mut IUIAutomationOrCondition) -> ULONG {
    let uia_or_condition: *mut uia_or_condition = impl_from_IUIAutomationOrCondition(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*uia_or_condition).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        if !(*uia_or_condition).child_ifaces.is_null() {
            let mut i: ::core::ffi::c_int = 0;
            while i < (*uia_or_condition).child_count {
                if !(*(*uia_or_condition).child_ifaces.offset(i as isize)).is_null() {
                    IUIAutomationCondition_Release(*(*uia_or_condition).child_ifaces.offset(i as isize));
                }
                i += 1;
            }
        }
        free((*uia_or_condition).child_ifaces as *mut ::core::ffi::c_void);
        free((*uia_or_condition).condition.ppConditions as *mut ::core::ffi::c_void);
        free(uia_or_condition as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn uia_or_condition_get_ChildCount(iface: *mut IUIAutomationOrCondition, child_count: *mut i32) -> HRESULT {
    let uia_or_condition: *mut uia_or_condition = impl_from_IUIAutomationOrCondition(iface);

    if child_count.is_null() {
        return E_POINTER;
    }

    *child_count = (*uia_or_condition).child_count;

    return S_OK;
}

unsafe extern "system" fn uia_or_condition_GetChildrenAsNativeArray(
    iface: *mut IUIAutomationOrCondition,
    out_children: *mut *mut *mut IUIAutomationCondition,
    out_children_count: *mut ::core::ffi::c_int,
) -> HRESULT {
    let uia_or_condition: *mut uia_or_condition = impl_from_IUIAutomationOrCondition(iface);
    let mut children: *mut *mut IUIAutomationCondition = ::core::ptr::null_mut();
    let mut i: ::core::ffi::c_int;

    if out_children.is_null() {
        return E_POINTER;
    }

    *out_children = ::core::ptr::null_mut();

    if out_children_count.is_null() {
        return E_POINTER;
    }

    children = CoTaskMemAlloc(
        ((*uia_or_condition).child_count as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<*mut IUIAutomationCondition>() as SIZE_T),
    ) as *mut *mut IUIAutomationCondition;
    if children.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*uia_or_condition).child_count {
        *children.offset(i as isize) = *(*uia_or_condition).child_ifaces.offset(i as isize);
        IUIAutomationCondition_AddRef(*(*uia_or_condition).child_ifaces.offset(i as isize));
        i += 1;
    }

    *out_children = children;
    *out_children_count = (*uia_or_condition).child_count;

    S_OK
}
unsafe extern "system" fn uia_or_condition_GetChildren(
    iface: *mut IUIAutomationOrCondition,
    out_children: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_children);
    E_NOTIMPL
}

unsafe extern "C" fn create_uia_or_condition_iface(
    out_cond: *mut *mut IUIAutomationCondition,
    in_conds: *mut *mut IUIAutomationCondition,
    in_cond_count: ::core::ffi::c_int,
) -> HRESULT {
    let mut uia_or_condition: *mut uia_or_condition = ::core::ptr::null_mut::<uia_or_condition>();
    let mut i: ::core::ffi::c_int = 0;

    if out_cond.is_null() {
        return E_POINTER;
    }

    *out_cond = ::core::ptr::null_mut::<IUIAutomationCondition>();

    uia_or_condition = calloc(
        1 as size_t,
        ::core::mem::size_of::<uia_or_condition>() as size_t,
    ) as *mut uia_or_condition;
    if uia_or_condition.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uia_or_condition).IUIAutomationOrCondition_iface.lpVtbl = &raw const uia_or_condition_vtbl;
    (*uia_or_condition).ref_ = 1 as LONG;

    (*uia_or_condition).child_ifaces = calloc(
        in_cond_count as size_t,
        ::core::mem::size_of::<*mut IUIAutomationCondition>() as size_t,
    ) as *mut *mut IUIAutomationCondition;
    if (*uia_or_condition).child_ifaces.is_null() {
        IUIAutomationOrCondition_Release(&raw mut (*uia_or_condition).IUIAutomationOrCondition_iface);
        return E_OUTOFMEMORY;
    }

    (*uia_or_condition).condition.ppConditions = calloc(
        in_cond_count as size_t,
        ::core::mem::size_of::<*mut UiaCondition>() as size_t,
    ) as *mut *mut UiaCondition;
    if (*uia_or_condition).condition.ppConditions.is_null() {
        IUIAutomationOrCondition_Release(&raw mut (*uia_or_condition).IUIAutomationOrCondition_iface);
        return E_OUTOFMEMORY;
    }

    (*uia_or_condition).condition.ConditionType = ConditionType_Or;
    (*uia_or_condition).condition.cConditions = in_cond_count;
    (*uia_or_condition).child_count = (*uia_or_condition).condition.cConditions;
    i = 0 as ::core::ffi::c_int;
    while i < in_cond_count {
        let mut hr: HRESULT = 0;

        hr = get_uia_condition_struct_from_iface(
            *in_conds.offset(i as isize),
            (*uia_or_condition).condition.ppConditions.offset(i as isize) as *mut *mut UiaCondition,
        );
        if hr < 0 as HRESULT {
            IUIAutomationOrCondition_Release(&raw mut (*uia_or_condition).IUIAutomationOrCondition_iface);
            return hr;
        }

        *(*uia_or_condition).child_ifaces.offset(i as isize) = *in_conds.offset(i as isize);
        IUIAutomationCondition_AddRef(*in_conds.offset(i as isize));
        i += 1;
    }

    *out_cond =
        &raw mut (*uia_or_condition).IUIAutomationOrCondition_iface as *mut IUIAutomationCondition;
    return S_OK as HRESULT;
}

unsafe extern "C" fn impl_from_IUIAutomationNotCondition(
    iface: *mut IUIAutomationNotCondition,
) -> *mut uia_not_condition {
    CONTAINING_RECORD!(iface, uia_not_condition, IUIAutomationNotCondition_iface)
}
unsafe extern "system" fn uia_not_condition_QueryInterface(iface: *mut IUIAutomationNotCondition, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IUIAutomationNotCondition) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationCondition) != 0 ||
            IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationNotCondition_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_not_condition_AddRef(iface: *mut IUIAutomationNotCondition) -> ULONG {
    let uia_not_condition: *mut uia_not_condition = impl_from_IUIAutomationNotCondition(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*uia_not_condition).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_not_condition_Release(iface: *mut IUIAutomationNotCondition) -> ULONG {
    let uia_not_condition: *mut uia_not_condition = impl_from_IUIAutomationNotCondition(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*uia_not_condition).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        IUIAutomationCondition_Release((*uia_not_condition).child_iface);
        free(uia_not_condition as *mut ::core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn uia_not_condition_GetChild(
    iface: *mut IUIAutomationNotCondition,
    child: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    let uia_not_condition: *mut uia_not_condition = impl_from_IUIAutomationNotCondition(iface);

    if child.is_null() {
        return E_POINTER;
    }

    IUIAutomationCondition_AddRef((*uia_not_condition).child_iface);
    *child = (*uia_not_condition).child_iface;

    return S_OK;
}
unsafe extern "C" fn create_uia_not_condition_iface(
    out_cond: *mut *mut IUIAutomationCondition,
    in_cond: *mut IUIAutomationCondition,
) -> HRESULT {
    let mut uia_not_condition: *mut uia_not_condition = core::ptr::null_mut();
    let mut cond_struct: *mut UiaCondition = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out_cond.is_null() {
        return E_POINTER;
    }

    *out_cond = core::ptr::null_mut();
    hr = get_uia_condition_struct_from_iface(in_cond, &mut cond_struct);
    if hr < 0 {
        return hr;
    }

    uia_not_condition = calloc(
        1,
        core::mem::size_of::<uia_not_condition>(),
    ) as *mut uia_not_condition;
    if uia_not_condition.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uia_not_condition).IUIAutomationNotCondition_iface.lpVtbl = &uia_not_condition_vtbl;
    (*uia_not_condition).condition.ConditionType = ConditionType_Not;
    (*uia_not_condition).condition.pConditions = cond_struct;
    (*uia_not_condition).ref_ = 1;
    (*uia_not_condition).child_iface = in_cond;
    IUIAutomationCondition_AddRef(in_cond);

    *out_cond = &raw mut (*uia_not_condition).IUIAutomationNotCondition_iface as *mut IUIAutomationCondition;
    return S_OK;
}

unsafe extern "C" fn impl_from_IUIAutomationPropertyCondition(
    iface: *mut IUIAutomationPropertyCondition,
) -> *mut uia_property_condition {
    CONTAINING_RECORD!(iface, uia_property_condition, IUIAutomationPropertyCondition_iface)
}
unsafe extern "system" fn uia_property_condition_QueryInterface(
    mut iface: *mut IUIAutomationPropertyCondition,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IUIAutomationPropertyCondition) != 0
        || IsEqualIID!(riid, &raw const IID_IUIAutomationCondition) != 0
        || IsEqualIID!(riid, &raw const IID_IUnknown) != 0
    {
        *ppv = iface as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationPropertyCondition_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_property_condition_AddRef(iface: *mut IUIAutomationPropertyCondition) -> ULONG {
    let uia_property_condition: *mut uia_property_condition = impl_from_IUIAutomationPropertyCondition(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*uia_property_condition).ref_) as ULONG;
    return ref_;
}

unsafe extern "system" fn uia_property_condition_Release(iface: *mut IUIAutomationPropertyCondition) -> ULONG {
    let uia_property_condition: *mut uia_property_condition = impl_from_IUIAutomationPropertyCondition(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*uia_property_condition).ref_) as ULONG;

    if ref_ == 0 {
        VariantClear(&raw mut (*uia_property_condition).condition.Value);
        free(uia_property_condition as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn uia_property_condition_get_PropertyId(iface: *mut IUIAutomationPropertyCondition, prop_id: *mut PROPERTYID) -> HRESULT {
    let uia_property_condition: *mut uia_property_condition = impl_from_IUIAutomationPropertyCondition(iface);

    if prop_id.is_null() {
        return E_POINTER;
    }

    *prop_id = (*uia_property_condition).condition.PropertyId;

    return S_OK;
}
unsafe extern "system" fn uia_property_condition_get_PropertyValue(iface: *mut IUIAutomationPropertyCondition, val: *mut VARIANT) -> HRESULT {
    let uia_property_condition: *mut uia_property_condition = impl_from_IUIAutomationPropertyCondition(iface);

    if val.is_null() {
        return E_POINTER;
    }

    VariantCopy(val as *mut VARIANTARG, &raw mut (*uia_property_condition).condition.Value);

    return S_OK;
}
unsafe extern "system" fn uia_property_condition_get_PropertyConditionFlags(
    iface: *mut IUIAutomationPropertyCondition,
    flags: *mut PropertyConditionFlags,
) -> HRESULT {
    let uia_property_condition: *mut uia_property_condition =
        impl_from_IUIAutomationPropertyCondition(iface);

    if flags.is_null() {
        return E_POINTER;
    }

    *flags = (*uia_property_condition).condition.Flags;

    return S_OK;
}

unsafe extern "C" fn create_uia_property_condition_iface(
    out_cond: *mut *mut IUIAutomationCondition,
    prop_id: PROPERTYID,
    mut val: VARIANT,
    prop_flags: PropertyConditionFlags,
) -> HRESULT {
    let prop_info: *const uia_prop_info = uia_prop_info_from_id(prop_id);
    let mut uia_property_condition: *mut uia_property_condition = core::ptr::null_mut();

    if out_cond.is_null() {
        return E_POINTER;
    }

    *out_cond = core::ptr::null_mut();
    if prop_info.is_null() {
        return E_INVALIDARG;
    }

    match ((*prop_info).type_) as u32 {
        UIAutomationType_Bool => {
            if (V_VT!(&mut val)) as u32 != VT_BOOL {
                return E_INVALIDARG;
            }
        }
        UIAutomationType_IntArray => {
            if (V_VT!(&mut val)) as u32 != (VT_I4 | VT_ARRAY) {
                return E_INVALIDARG;
            }
        }
        _ => {
            ERR!(
                "Property condition evaluation for property type %#lx unimplemented\n",
                (*prop_info).type_
            );
            return E_NOTIMPL;
        }
    }

    uia_property_condition = calloc(
        1,
        core::mem::size_of::<uia_property_condition>(),
    ) as *mut uia_property_condition;
    if uia_property_condition.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uia_property_condition)
        .IUIAutomationPropertyCondition_iface
        .lpVtbl = core::ptr::addr_of!(uia_property_condition_vtbl);
    (*uia_property_condition).condition.ConditionType = ConditionType_Property;
    (*uia_property_condition).condition.PropertyId = prop_id;
    VariantCopy(
        core::ptr::addr_of_mut!((*uia_property_condition).condition.Value),
        core::ptr::addr_of_mut!(val),
    );
    (*uia_property_condition).condition.Flags = prop_flags;
    (*uia_property_condition).ref_ = 1;

    *out_cond = core::ptr::addr_of_mut!(
        (*uia_property_condition).IUIAutomationPropertyCondition_iface
    ) as *mut IUIAutomationCondition;
    S_OK
}

unsafe extern "C" fn impl_from_IUIAutomationBoolCondition(
    iface: *mut IUIAutomationBoolCondition,
) -> *mut uia_bool_condition {
    CONTAINING_RECORD!(iface, uia_bool_condition, IUIAutomationBoolCondition_iface)
}

unsafe extern "system" fn uia_bool_condition_QueryInterface(iface: *mut IUIAutomationBoolCondition, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IUIAutomationBoolCondition) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationCondition) != 0 ||
            IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationBoolCondition_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_bool_condition_AddRef(iface: *mut IUIAutomationBoolCondition) -> ULONG {
    let uia_bool_condition: *mut uia_bool_condition = impl_from_IUIAutomationBoolCondition(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*uia_bool_condition).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_bool_condition_Release(iface: *mut IUIAutomationBoolCondition) -> ULONG {
    let uia_bool_condition: *mut uia_bool_condition = impl_from_IUIAutomationBoolCondition(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*uia_bool_condition).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        free(uia_bool_condition as *mut ::core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn uia_bool_condition_get_BooleanValue(iface: *mut IUIAutomationBoolCondition, ret_val: *mut BOOL) -> HRESULT {
    let uia_bool_condition: *mut uia_bool_condition = impl_from_IUIAutomationBoolCondition(iface);

    if ret_val.is_null() {
        return E_POINTER;
    }

    if (*uia_bool_condition).condition.ConditionType == ConditionType_True {
        *ret_val = (TRUE as i32);
    } else {
        *ret_val = (FALSE as i32);
    }

    return S_OK;
}

unsafe extern "C" fn create_uia_bool_condition_iface(
    out_cond: *mut *mut IUIAutomationCondition,
    cond_type: ConditionType,
) -> HRESULT {
    let mut uia_bool_condition: *mut uia_bool_condition = core::ptr::null_mut();

    if out_cond.is_null() {
        return E_POINTER;
    }

    uia_bool_condition = calloc(
        1,
        core::mem::size_of::<uia_bool_condition>(),
    ) as *mut uia_bool_condition;
    if uia_bool_condition.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uia_bool_condition).IUIAutomationBoolCondition_iface.lpVtbl = &raw const uia_bool_condition_vtbl;
    (*uia_bool_condition).condition.ConditionType = cond_type;
    (*uia_bool_condition).ref_ = 1;

    *out_cond = &raw mut (*uia_bool_condition).IUIAutomationBoolCondition_iface
        as *mut IUIAutomationCondition;
    return S_OK;
}

unsafe extern "C" fn get_uia_condition_struct_from_iface(
    condition: *mut IUIAutomationCondition,
    cond_struct: *mut *mut UiaCondition,
) -> HRESULT {
    *cond_struct = core::ptr::null_mut();
    if condition.is_null() {
        return E_POINTER;
    }

    if (*condition).lpVtbl == &raw const uia_bool_condition_vtbl as *mut IUIAutomationConditionVtbl as *const IUIAutomationConditionVtbl {
        let cond: *mut uia_bool_condition;

        cond = impl_from_IUIAutomationBoolCondition(condition as *mut IUIAutomationBoolCondition);
        *cond_struct = &raw mut (*cond).condition;
    } else if (*condition).lpVtbl == &raw const uia_property_condition_vtbl as *mut IUIAutomationConditionVtbl as *const IUIAutomationConditionVtbl {
        let cond: *mut uia_property_condition;

        cond = impl_from_IUIAutomationPropertyCondition(condition as *mut IUIAutomationPropertyCondition);
        *cond_struct = &raw mut (*cond).condition as *mut UiaCondition;
    } else if (*condition).lpVtbl == &raw const uia_not_condition_vtbl as *mut IUIAutomationConditionVtbl as *const IUIAutomationConditionVtbl {
        let cond: *mut uia_not_condition;

        cond = impl_from_IUIAutomationNotCondition(condition as *mut IUIAutomationNotCondition);
        *cond_struct = &raw mut (*cond).condition as *mut UiaCondition;
    } else if (*condition).lpVtbl == &raw const uia_or_condition_vtbl as *mut IUIAutomationConditionVtbl as *const IUIAutomationConditionVtbl {
        let cond: *mut uia_or_condition;

        cond = impl_from_IUIAutomationOrCondition(condition as *mut IUIAutomationOrCondition);
        *cond_struct = &raw mut (*cond).condition as *mut UiaCondition;
    } else {
        return E_FAIL;
    }

    S_OK
}

unsafe extern "C" fn create_control_view_condition_iface(
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    let mut prop_cond: *mut IUIAutomationCondition = core::ptr::null_mut::<IUIAutomationCondition>();
    let mut not_cond: *mut IUIAutomationCondition = core::ptr::null_mut::<IUIAutomationCondition>();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    if out_condition.is_null() {
        return E_POINTER;
    }

    *out_condition = core::ptr::null_mut::<IUIAutomationCondition>();

    VariantInit(&raw mut v);
    V_VT!(&raw mut v) = (VT_BOOL) as u16;
    V_BOOL!(&raw mut v) = VARIANT_FALSE;
    hr = create_uia_property_condition_iface(
        &raw mut prop_cond,
        (UIA_IsControlElementPropertyId) as PROPERTYID,
        v,
        PropertyConditionFlags_None,
    );
    if ((hr) < 0) {
        return hr;
    }

    hr = create_uia_not_condition_iface(&raw mut not_cond, prop_cond);
    if ((hr) < 0) {
        IUIAutomationCondition_Release(prop_cond);
        return hr;
    }

    *out_condition = not_cond;

    S_OK
}

unsafe extern "C" fn impl_from_IUIAutomationCacheRequest(
    iface: *mut IUIAutomationCacheRequest,
) -> *mut uia_cache_request {
    return CONTAINING_RECORD!(iface, uia_cache_request, IUIAutomationCacheRequest_iface);
}

unsafe extern "system" fn uia_cache_request_QueryInterface(iface: *mut IUIAutomationCacheRequest, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUIAutomationCacheRequest)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationCacheRequest_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_cache_request_AddRef(iface: *mut IUIAutomationCacheRequest) -> ULONG {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*uia_cache_request).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_cache_request_Release(iface: *mut IUIAutomationCacheRequest) -> ULONG {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*uia_cache_request).ref_) as ULONG;

    if ref_ == 0 {
        IUIAutomationCondition_Release((*uia_cache_request).view_condition);
        free((*uia_cache_request).prop_ids as *mut ::core::ffi::c_void);
        free(uia_cache_request as *mut ::core::ffi::c_void);
    }

    ref_
}

unsafe extern "system" fn uia_cache_request_AddProperty(iface: *mut IUIAutomationCacheRequest, prop_id: PROPERTYID) -> HRESULT {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);
    let prop_info: *const uia_prop_info = uia_prop_info_from_id(prop_id);
    let mut i: i32;

    if prop_info.is_null() {
        return E_INVALIDARG;
    }

    /* Don't add a duplicate property to the cache request. */
    i = 0;
    while i < (*uia_cache_request).prop_ids_count {
        if *(*uia_cache_request).prop_ids.offset(i as isize) == prop_id {
            return S_OK;
        }
        i += 1;
    }

    if uia_array_reserve(
        &raw mut (*uia_cache_request).prop_ids as *mut *mut core::ffi::c_void,
        &raw mut (*uia_cache_request).prop_ids_arr_size,
        ((*uia_cache_request).prop_ids_count + 1) as SIZE_T,
        core::mem::size_of::<i32>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    *(*uia_cache_request).prop_ids.offset((*uia_cache_request).prop_ids_count as isize) = prop_id as i32;
    (*uia_cache_request).prop_ids_count += 1;

    (*uia_cache_request).cache_req.pProperties = (*uia_cache_request).prop_ids as *mut PROPERTYID;
    (*uia_cache_request).cache_req.cProperties = (*uia_cache_request).prop_ids_count;

    return S_OK;
}
unsafe extern "system" fn uia_cache_request_AddPattern(
    iface: *mut IUIAutomationCacheRequest,
    pattern_id: PATTERNID,
) -> HRESULT {
    // FIXME("%p, %d: stub\n", iface, pattern_id);
    E_NOTIMPL
}
unsafe extern "system" fn uia_cache_request_Clone(
    iface: *mut IUIAutomationCacheRequest,
    out_req: *mut *mut IUIAutomationCacheRequest,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_req);
    E_NOTIMPL
}

unsafe extern "system" fn uia_cache_request_get_TreeScope(iface: *mut IUIAutomationCacheRequest, scope: *mut TreeScope) -> HRESULT {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);

    if scope.is_null() {
        return E_POINTER;
    }

    *scope = (*uia_cache_request).cache_req.Scope;

    return S_OK;
}
unsafe extern "system" fn uia_cache_request_put_TreeScope(
    iface: *mut IUIAutomationCacheRequest,
    scope: TreeScope,
) -> HRESULT {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);

    if scope as u64 == 0 || (scope as ::core::ffi::c_uint & !(TreeScope_Subtree as ::core::ffi::c_uint)) != 0 {
        return E_INVALIDARG;
    }

    if (scope as ::core::ffi::c_uint & TreeScope_Children as ::core::ffi::c_uint) != 0
        || (scope as ::core::ffi::c_uint & TreeScope_Descendants as ::core::ffi::c_uint) != 0
    {
        return E_NOTIMPL;
    }

    (*uia_cache_request).cache_req.Scope = scope;

    return S_OK;
}
unsafe extern "system" fn uia_cache_request_get_TreeFilter(
    mut iface: *mut IUIAutomationCacheRequest,
    mut filter: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    let mut uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);

    if !filter.is_null() {
        // fall through to the body below
    } else {
        return E_POINTER;
    }

    IUIAutomationCondition_AddRef((*uia_cache_request).view_condition);
    *filter = (*uia_cache_request).view_condition;

    return S_OK;
}
unsafe extern "system" fn uia_cache_request_put_TreeFilter(
    iface: *mut IUIAutomationCacheRequest,
    filter: *mut IUIAutomationCondition,
) -> HRESULT {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);
    let mut cond_struct: *mut UiaCondition = core::ptr::null_mut::<UiaCondition>();
    let mut hr: HRESULT;

    if filter.is_null() {
        return E_POINTER;
    }

    hr = get_uia_condition_struct_from_iface(filter, &raw mut cond_struct);
    if hr < 0 {
        return hr;
    }

    (*uia_cache_request).cache_req.pViewCondition = cond_struct;
    IUIAutomationCondition_Release((*uia_cache_request).view_condition);
    (*uia_cache_request).view_condition = filter;
    IUIAutomationCondition_AddRef(filter);

    return S_OK;
}

unsafe extern "system" fn uia_cache_request_get_AutomationElementMode(
    iface: *mut IUIAutomationCacheRequest,
    mode: *mut AutomationElementMode,
) -> HRESULT {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);

    if mode.is_null() {
        return E_POINTER;
    }

    *mode = (*uia_cache_request).cache_req.automationElementMode;

    return S_OK;
}

unsafe extern "system" fn uia_cache_request_put_AutomationElementMode(
    iface: *mut IUIAutomationCacheRequest,
    mode: AutomationElementMode,
) -> HRESULT {
    let uia_cache_request: *mut uia_cache_request = impl_from_IUIAutomationCacheRequest(iface);

    if (mode as u32 != AutomationElementMode_Full as u32) && (mode as u32 != AutomationElementMode_None as u32) {
        return E_INVALIDARG;
    }

    if mode as u32 == AutomationElementMode_None as u32 {
        return E_NOTIMPL;
    }

    (*uia_cache_request).cache_req.automationElementMode = mode;

    return S_OK;
}

unsafe extern "C" fn create_uia_cache_request_iface(
    out_cache_req: *mut *mut IUIAutomationCacheRequest,
) -> HRESULT {
    let mut uia_cache_request: *mut uia_cache_request = core::ptr::null_mut();
    let mut view_condition: *mut IUIAutomationCondition = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out_cache_req.is_null() {
        return E_POINTER;
    }

    *out_cache_req = core::ptr::null_mut();
    hr = create_control_view_condition_iface(&mut view_condition);
    if hr < 0 {
        return hr;
    }

    uia_cache_request = calloc(1, core::mem::size_of::<uia_cache_request>()) as *mut uia_cache_request;
    if uia_cache_request.is_null() {
        IUIAutomationCondition_Release(view_condition);
        return E_OUTOFMEMORY;
    }

    (*uia_cache_request).IUIAutomationCacheRequest_iface.lpVtbl = core::ptr::addr_of!(uia_cache_request_vtbl);
    (*uia_cache_request).ref_ = 1;

    (*uia_cache_request).view_condition = view_condition;
    get_uia_condition_struct_from_iface(view_condition, core::ptr::addr_of_mut!((*uia_cache_request).cache_req.pViewCondition));
    (*uia_cache_request).cache_req.Scope = TreeScope_Element;
    (*uia_cache_request).cache_req.automationElementMode = AutomationElementMode_Full;

    *out_cache_req = core::ptr::addr_of_mut!((*uia_cache_request).IUIAutomationCacheRequest_iface);
    return S_OK;
}

unsafe extern "C" fn get_uia_cache_request_struct_from_iface(
    cache_request: *mut IUIAutomationCacheRequest,
    cache_req_struct: *mut *mut UiaCacheRequest,
) -> HRESULT {
    let mut cache_req_data: *mut uia_cache_request = core::ptr::null_mut::<uia_cache_request>();
    *cache_req_struct = core::ptr::null_mut::<UiaCacheRequest>();
    if cache_request.is_null() {
        return E_POINTER;
    }
    if (*cache_request).lpVtbl != core::ptr::addr_of!(uia_cache_request_vtbl) {
        return E_FAIL;
    }
    cache_req_data = impl_from_IUIAutomationCacheRequest(cache_request);
    *cache_req_struct = core::ptr::addr_of_mut!((*cache_req_data).cache_req);
    return S_OK;
}

unsafe extern "C" fn uia_com_event_handler_event_id_compare(
    key: *const core::ffi::c_void,
    entry: *const rb_entry,
) -> core::ffi::c_int {
    let event_entry: *mut uia_event_handler_event_id_map_entry =
        (entry as *mut core::ffi::c_char).offset(-(core::mem::offset_of!(uia_event_handler_event_id_map_entry, entry) as isize))
            as *mut uia_event_handler_event_id_map_entry;
    let event_id: core::ffi::c_int = *(key as *mut core::ffi::c_int);
    return ((*event_entry).event_id > event_id) as core::ffi::c_int
        - ((*event_entry).event_id < event_id) as core::ffi::c_int;
}

unsafe extern "C" fn uia_com_event_handler_id_compare(
    key: *const core::ffi::c_void,
    entry: *const rb_entry,
) -> core::ffi::c_int {
    let map_entry: *mut uia_event_handler_map_entry = (entry as *mut core::ffi::c_char)
        .offset(-(0 as core::ffi::c_ulonglong as isize))
        as *mut uia_event_handler_map_entry;
    let event_id: *mut uia_event_handler_identifier = key as *mut uia_event_handler_identifier;
    if (*event_id).event_id != (*map_entry).event_id {
        return ((*event_id).event_id > (*map_entry).event_id) as core::ffi::c_int
            - ((*event_id).event_id < (*map_entry).event_id) as core::ffi::c_int;
    } else if (*event_id).handler_iface != (*map_entry).handler_iface {
        return ((*event_id).handler_iface > (*map_entry).handler_iface) as core::ffi::c_int
            - ((*event_id).handler_iface < (*map_entry).handler_iface) as core::ffi::c_int;
    } else if !(*event_id).runtime_id.is_null() && !(*map_entry).runtime_id.is_null() {
        return uia_compare_safearrays(
            (*event_id).runtime_id,
            (*map_entry).runtime_id,
            UIAutomationType_IntArray as core::ffi::c_int,
        );
    } else {
        return ((*event_id).runtime_id > (*map_entry).runtime_id) as core::ffi::c_int
            - ((*event_id).runtime_id < (*map_entry).runtime_id) as core::ffi::c_int;
    }
}

unsafe extern "C" fn uia_com_focus_win_event_callback(
    event: *mut uia_event,
    user_data: *mut core::ffi::c_void,
) -> HRESULT {
    let node: *mut uia_node = impl_from_IWineUiaNode(user_data as *mut IWineUiaNode);
    let mut v: VARIANT = core::mem::zeroed();
    let mut v2: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    /* Only match desktop events. */
    if (*event).desktop_subtree_event == 0 {
        return S_OK;
    }

    VariantInit(&mut v);
    VariantInit(&mut v2);

    hr = create_node_from_node_provider(
        &mut (*node).IWineUiaNode_iface,
        0,
        (PROV_METHOD_FLAG_RETURN_NODE_LRES) as LONG,
        &mut v,
    );
    if hr < 0 {
        WARN!("Failed to create new node lres with hr %#lx\n", hr);
        return hr;
    }

    if (V_VT!(&mut v)) as u32 == VT_I4 {
        hr = IWineUiaEvent_raise_event(&mut (*event).IWineUiaEvent_iface, v, v2);
        if hr < 0 {
            WARN!("raise_event failed with hr %#lx\n", hr);
            uia_node_lresult_release((V_I4!(&mut v)) as LRESULT);
        }
    }
    VariantClear(&mut v);

    return hr;
}

unsafe extern "C" fn uia_com_focus_handler_advise_node(
    event: *mut uia_com_event,
    node: HUIANODE,
    hwnd: HWND,
) -> BOOL {
    let mut hr: HRESULT;

    hr = uia_event_advise_node((*event).event as *mut uia_event, node);
    if hr < 0 {
        WARN!("uia_event_advise_node failed with hr %#lx\n", hr);
        // goto exit;
    } else {
        hr = uia_hwnd_map_add_hwnd(core::ptr::addr_of_mut!((*event).focus_hwnd_map), hwnd);
        if hr < 0 {
            WARN!("Failed to add hwnd for focus winevent, hr %#lx\n", hr);
        }
    }

    // exit:
    (hr >= 0) as BOOL
}

unsafe extern "C" fn uia_com_focus_win_event_handler(
    mut node: HUIANODE,
    mut hwnd: HWND,
    mut event_id_map: *mut uia_event_handler_event_id_map_entry,
) {
    let mut entry: *mut uia_event_handler_map_entry = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut v: VARIANT = core::mem::zeroed();

    entry = ((*event_id_map).handlers_list.next as *mut u8).offset(
        -(core::mem::offset_of!(uia_event_handler_map_entry, handler_event_id_map_list_entry) as isize),
    ) as *mut uia_event_handler_map_entry;
    while &raw mut (*entry).handler_event_id_map_list_entry != &raw mut (*event_id_map).handlers_list {
        let mut event: *mut uia_com_event = core::ptr::null_mut();
        event = ((*entry).handlers_list.next as *mut u8).offset(
            -(core::mem::offset_of!(uia_com_event, event_handler_map_list_entry) as isize),
        ) as *mut uia_com_event;
        while &raw mut (*event).event_handler_map_list_entry != &raw mut (*entry).handlers_list {
            if !(uia_hwnd_map_check_hwnd(&raw mut (*event).focus_hwnd_map, hwnd) != 0
                || uia_com_focus_handler_advise_node(event, node, hwnd) == 0)
            {
                hr = get_focus_from_node_provider(
                    node as *mut IWineUiaNode,
                    0,
                    (PROV_METHOD_FLAG_RETURN_NODE_LRES) as LONG,
                    &raw mut v,
                );
                if (v.n1.n2.vt as i32) as u32 == VT_I4 {
                    let mut focus_node: HUIANODE = core::ptr::null_mut();
                    hr = uia_node_from_lresult(
                        v.n1.n2.n3.lVal as LRESULT,
                        &raw mut focus_node,
                        (NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS) as i32,
                    );
                    if hr >= 0 {
                        hr = uia_event_for_each(
                            (UIA_AutomationFocusChangedEventId as i32),
                            Some(uia_com_focus_win_event_callback),
                            focus_node as *mut core::ffi::c_void,
                            (TRUE) as BOOL,
                        );
                        if hr < 0 {
                            WARN!("uia_event_for_each on focus_node failed with hr %#lx\n", hr);
                        }
                    }
                    UiaNodeRelease(focus_node);
                }
                VariantClear(&raw mut v);
            }
            event = ((*event).event_handler_map_list_entry.next as *mut u8).offset(
                -(core::mem::offset_of!(uia_com_event, event_handler_map_list_entry) as isize),
            ) as *mut uia_com_event;
        }
        entry = ((*entry).handler_event_id_map_list_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(uia_event_handler_map_entry, handler_event_id_map_list_entry) as isize),
        ) as *mut uia_event_handler_map_entry;
    }

    VariantInit(&raw mut v);
    hr = UiaGetPropertyValue(node, (UIA_HasKeyboardFocusPropertyId) as PROPERTYID, &raw mut v);
    if hr >= 0
        && ((v.n1.n2.vt as i32) as u32 == VT_BOOL
            && v.n1.n2.n3.boolVal as i32 == (VARIANT_TRUE) as _)
    {
        hr = uia_event_for_each(
            (UIA_AutomationFocusChangedEventId as i32),
            Some(uia_com_focus_win_event_callback),
            node as *mut core::ffi::c_void,
            (TRUE) as BOOL,
        );
        if hr < 0 {
            WARN!("uia_event_for_each failed with hr %#lx\n", hr);
        }
    }

    VariantClear(&raw mut v);
}

unsafe extern "C" fn uia_com_focus_win_event_msaa_callback(
    event: *mut uia_event,
    user_data: *mut core::ffi::c_void,
) -> HRESULT {
    let mut args: uia_event_args = uia_event_args {
        simple_args: UiaEventArgs {
            Type: EventArgsType_Simple,
            EventId: (UIA_AutomationFocusChangedEventId as i32),
        },
        ref_: 0,
    };
    let node: HUIANODE = user_data as HUIANODE;

    /* Only match desktop events. */
    if (*event).desktop_subtree_event == 0 {
        return S_OK;
    }

    return uia_event_invoke(
        node,
        core::ptr::null_mut::<HUIANODE__>(),
        &raw mut args,
        event,
    );
}

unsafe extern "C" fn uia_com_focus_win_event_msaa_handler(hwnd: HWND, child_id: LONG) {
    let mut elroot: *mut IRawElementProviderFragmentRoot = core::ptr::null_mut();
    let mut elfrag: *mut IRawElementProviderFragment = core::ptr::null_mut();
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    'exit: {
        hr = create_msaa_provider_from_hwnd(hwnd, child_id, &mut elprov);
        if hr < 0 {
            WARN!("create_msaa_provider_from_hwnd failed with hr %#lx\n", hr);
            return;
        }

        hr = IRawElementProviderSimple_QueryInterface(elprov, &IID_IRawElementProviderFragmentRoot, &mut elroot as *mut _ as *mut *mut core::ffi::c_void);
        if hr < 0 {
            break 'exit;
        }

        hr = IRawElementProviderFragmentRoot_GetFocus(elroot, &mut elfrag);
        IRawElementProviderFragmentRoot_Release(elroot);
        if hr < 0 {
            break 'exit;
        }

        if !elfrag.is_null() {
            let mut elprov2: *mut IRawElementProviderSimple = core::ptr::null_mut();

            hr = IRawElementProviderFragment_QueryInterface(elfrag, &IID_IRawElementProviderSimple, &mut elprov2 as *mut _ as *mut *mut core::ffi::c_void);
            IRawElementProviderFragment_Release(elfrag);
            if hr < 0 {
                break 'exit;
            }

            IRawElementProviderSimple_Release(elprov);
            elprov = elprov2;
        }

        VariantInit(&mut v);
        hr = IRawElementProviderSimple_GetPropertyValue(elprov, (UIA_HasKeyboardFocusPropertyId) as PROPERTYID, &mut v);
        if hr < 0 {
            break 'exit;
        }

        if (V_VT!(&v)) as u32 == VT_BOOL && V_BOOL!(&v) == VARIANT_TRUE {
            let mut node: HUIANODE = core::ptr::null_mut();

            hr = create_uia_node_from_elprov(elprov, &mut node, (TRUE) as BOOL, 0);
            if hr >= 0 {
                hr = uia_event_for_each(
                    (UIA_AutomationFocusChangedEventId as i32),
                    Some(uia_com_focus_win_event_msaa_callback as _),
                    node as *mut core::ffi::c_void,
                    (TRUE) as BOOL,
                );
                if hr < 0 {
                    WARN!("uia_event_for_each failed with hr %#lx\n", hr);
                }
                UiaNodeRelease(node);
            }
        }
    }

    IRawElementProviderSimple_Release(elprov);
}
#[no_mangle]
pub unsafe extern "C" fn uia_com_win_event_callback(event_id: DWORD, hwnd: HWND, obj_id: LONG, child_id: LONG, thread_id: DWORD, event_time: DWORD) -> HRESULT {
    let mut handler_count: LONG;

    EnterCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
    handler_count = (*core::ptr::addr_of!(com_event_handlers)).handler_count;
    LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));

    if handler_count == 0 {
        return S_OK;
    }

    match event_id {
        EVENT_OBJECT_SHOW => {
            let mut entry: *mut uia_event_handler_map_entry = core::ptr::null_mut();
            let mut rt_id: *mut SAFEARRAY = core::ptr::null_mut();
            let mut node: HUIANODE = core::ptr::null_mut();
            let mut hr: HRESULT;

            if !(obj_id != OBJID_WINDOW || uia_hwnd_is_visible(hwnd) == 0) {
                hr = UiaNodeFromHandle(hwnd, &mut node);
                if hr < 0 {
                    return hr;
                }

                hr = UiaGetRuntimeId(node, &mut rt_id);
                if hr < 0 {
                    UiaNodeRelease(node);
                    return hr;
                }

                EnterCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));

                entry = RB_ENTRY_VALUE!(rb_head((*core::ptr::addr_of!(com_event_handlers)).handler_map.root), uia_event_handler_map_entry, entry);
                while !entry.is_null() {
                    let mut event: *mut uia_com_event = core::ptr::null_mut();

                    if !(((*entry).event_id) as u32 == (UIA_AutomationFocusChangedEventId as DWORD)
                        && hwnd != GetDesktopWindow())
                    {
                        event = CONTAINING_RECORD!((*entry).handlers_list.next, uia_com_event, event_handler_map_list_entry);
                        while (&mut (*event).event_handler_map_list_entry as *mut _)
                            != (&mut (*entry).handlers_list as *mut _)
                        {
                            hr = uia_event_check_node_within_event_scope((*event).event as *mut uia_event, node, rt_id, core::ptr::null_mut());
                            if hr < 0 {
                                WARN!("uia_event_check_node_within_scope failed with hr %#lx\n", hr);
                            } else if hr == S_OK {
                                hr = uia_event_advise_node((*event).event as *mut uia_event, node);
                                if hr < 0 {
                                    WARN!("uia_event_advise_node failed with hr %#lx\n", hr);
                                }
                            }
                            event = CONTAINING_RECORD!((*event).event_handler_map_list_entry.next, uia_com_event, event_handler_map_list_entry);
                        }
                    }
                    entry = RB_ENTRY_VALUE!(rb_next(&mut (*entry).entry), uia_event_handler_map_entry, entry);
                }

                LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));

                UiaNodeRelease(node);
            }
        }

        EVENT_OBJECT_FOCUS => {
            static uia_event_id: i32 = (UIA_AutomationFocusChangedEventId as i32);
            let mut rb_entry: *mut rb_entry;
            let mut hr: HRESULT;

            if obj_id != OBJID_CLIENT {
                // fallthrough-break: nothing further
            } else {
                EnterCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));

                rb_entry = rb_get(core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(com_event_handlers)).handler_event_id_map), &uia_event_id as *const i32 as *const core::ffi::c_void);
                if !rb_entry.is_null() {
                    let event_id_map: *mut uia_event_handler_event_id_map_entry;
                    let mut node: HUIANODE = core::ptr::null_mut();

                    event_id_map = RB_ENTRY_VALUE!(rb_entry, uia_event_handler_event_id_map_entry, entry);
                    hr = create_uia_node_from_hwnd(hwnd, &mut node, (NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS) as i32);
                    if hr >= 0 {
                        uia_com_focus_win_event_handler(node, hwnd, event_id_map);
                    } else {
                        uia_com_focus_win_event_msaa_handler(hwnd, child_id);
                    }

                    UiaNodeRelease(node);
                }

                LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
            }
        }

        EVENT_OBJECT_DESTROY => {
            static uia_event_id_0: i32 = (UIA_AutomationFocusChangedEventId as i32);
            let mut rb_entry: *mut rb_entry;

            if obj_id != OBJID_WINDOW {
                // fallthrough-break: nothing further
            } else {
                EnterCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));

                rb_entry = rb_get(core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(com_event_handlers)).handler_event_id_map), &uia_event_id_0 as *const i32 as *const core::ffi::c_void);
                if !rb_entry.is_null() {
                    let event_id_map: *mut uia_event_handler_event_id_map_entry;
                    let mut entry: *mut uia_event_handler_map_entry;

                    event_id_map = RB_ENTRY_VALUE!(rb_entry, uia_event_handler_event_id_map_entry, entry);
                    entry = CONTAINING_RECORD!((*event_id_map).handlers_list.next, uia_event_handler_map_entry, handler_event_id_map_list_entry);
                    while (&mut (*entry).handler_event_id_map_list_entry as *mut _)
                        != (&mut (*event_id_map).handlers_list as *mut _)
                    {
                        let mut event: *mut uia_com_event;

                        event = CONTAINING_RECORD!((*entry).handlers_list.next, uia_com_event, event_handler_map_list_entry);
                        while (&mut (*event).event_handler_map_list_entry as *mut _)
                            != (&mut (*entry).handlers_list as *mut _)
                        {
                            uia_hwnd_map_remove_hwnd(core::ptr::addr_of_mut!((*event).focus_hwnd_map), hwnd);
                            event = CONTAINING_RECORD!((*event).event_handler_map_list_entry.next, uia_com_event, event_handler_map_list_entry);
                        }
                        entry = CONTAINING_RECORD!((*entry).handler_event_id_map_list_entry.next, uia_event_handler_map_entry, handler_event_id_map_list_entry);
                    }
                }

                LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
            }
        }

        _ => {}
    }

    return S_OK;
}

unsafe extern "C" fn uia_event_handlers_add_handler_to_event_id_map(
    event_map: *mut uia_event_handler_map_entry,
) -> HRESULT {
    let mut event_id_map: *mut uia_event_handler_event_id_map_entry = core::ptr::null_mut();
    let mut rb_entry: *mut rb_entry = core::ptr::null_mut();

    rb_entry = rb_get(
        core::ptr::addr_of_mut!(com_event_handlers.handler_event_id_map),
        core::ptr::addr_of_mut!((*event_map).event_id) as *const core::ffi::c_void,
    );
    if !rb_entry.is_null() {
        event_id_map = RB_ENTRY_VALUE!(rb_entry, uia_event_handler_event_id_map_entry, entry);
    } else {
        event_id_map = calloc(
            1,
            core::mem::size_of::<uia_event_handler_event_id_map_entry>() as size_t,
        ) as *mut uia_event_handler_event_id_map_entry;
        if event_id_map.is_null() {
            return E_OUTOFMEMORY;
        }

        (*event_id_map).event_id = (*event_map).event_id;
        list_init(core::ptr::addr_of_mut!((*event_id_map).handlers_list));
        rb_put(
            core::ptr::addr_of_mut!(com_event_handlers.handler_event_id_map),
            core::ptr::addr_of_mut!((*event_map).event_id) as *const core::ffi::c_void,
            core::ptr::addr_of_mut!((*event_id_map).entry),
        );
    }

    list_add_tail(
        core::ptr::addr_of_mut!((*event_id_map).handlers_list),
        core::ptr::addr_of_mut!((*event_map).handler_event_id_map_list_entry),
    );
    (*event_map).handler_event_id_map = event_id_map;

    S_OK
}

unsafe extern "C" fn uia_event_handlers_add_handler(
    handler_iface: *mut IUnknown,
    runtime_id: *mut SAFEARRAY,
    event_id: i32,
    event: *mut uia_com_event,
) -> HRESULT {
    let mut event_ident = uia_event_handler_identifier { handler_iface, runtime_id, event_id };
    let mut event_map: *mut uia_event_handler_map_entry = core::ptr::null_mut();
    let mut rb_entry: *mut rb_entry = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(&raw mut com_event_handlers_cs);

    if com_event_handlers.handler_count == 0 {
        rb_init(&raw mut com_event_handlers.handler_map, Some(uia_com_event_handler_id_compare));
        rb_init(&raw mut com_event_handlers.handler_event_id_map, Some(uia_com_event_handler_event_id_compare));
    }

    rb_entry = rb_get(&raw mut com_event_handlers.handler_map, &raw mut event_ident as *const core::ffi::c_void);
    if !rb_entry.is_null() {
        event_map = (rb_entry as *mut core::ffi::c_char).offset(-(0isize)) as *mut uia_event_handler_map_entry;
    } else {
        event_map = calloc(1, core::mem::size_of::<uia_event_handler_map_entry>()) as *mut uia_event_handler_map_entry;
        if event_map.is_null() {
            hr = E_OUTOFMEMORY;
            LeaveCriticalSection(&raw mut com_event_handlers_cs);
            return hr;
        }

        hr = SafeArrayCopy(runtime_id, &raw mut (*event_map).runtime_id);
        if hr < 0 {
            free((event_map).cast());
            LeaveCriticalSection(&raw mut com_event_handlers_cs);
            return hr;
        }

        (*event_map).event_id = event_id;
        hr = uia_event_handlers_add_handler_to_event_id_map(event_map);
        if hr < 0 {
            SafeArrayDestroy((*event_map).runtime_id);
            free((event_map).cast());
            LeaveCriticalSection(&raw mut com_event_handlers_cs);
            return hr;
        }

        (*event_map).handler_iface = handler_iface;
        IUnknown_AddRef((*event_map).handler_iface);

        list_init(&raw mut (*event_map).handlers_list);
        rb_put(&raw mut com_event_handlers.handler_map, &raw mut event_ident as *const core::ffi::c_void, &raw mut (*event_map).entry);
    }

    list_add_tail(&raw mut (*event_map).handlers_list, &raw mut (*event).event_handler_map_list_entry);
    (*event).handler_map = event_map;
    com_event_handlers.handler_count += 1;
    if event_id == (UIA_AutomationFocusChangedEventId as i32) {
        let mut info: GUITHREADINFO = tagGUITHREADINFO {
            cbSize: core::mem::size_of::<GUITHREADINFO>() as DWORD,
            flags: 0,
            hwndActive: core::ptr::null_mut(),
            hwndFocus: core::ptr::null_mut(),
            hwndCapture: core::ptr::null_mut(),
            hwndMenuOwner: core::ptr::null_mut(),
            hwndMoveSize: core::ptr::null_mut(),
            hwndCaret: core::ptr::null_mut(),
            rcCaret: tagRECT { left: 0, top: 0, right: 0, bottom: 0 },
        };

        if GetGUIThreadInfo(0, &raw mut info) != 0 && !info.hwndFocus.is_null() {
            let mut node: HUIANODE = core::ptr::null_mut();
            if create_uia_node_from_hwnd(info.hwndFocus, &raw mut node, (NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS) as i32) >= 0 {
                uia_com_focus_handler_advise_node(event, node, info.hwndFocus);
            }
            UiaNodeRelease(node);
        }
    }

    LeaveCriticalSection(&raw mut com_event_handlers_cs);

    hr
}

unsafe extern "C" fn uia_event_handler_destroy(event: *mut uia_com_event) {
    list_remove(&raw mut (*event).event_handler_map_list_entry);
    uia_hwnd_map_destroy(&raw mut (*event).focus_hwnd_map);
    if !(*event).event.is_null() {
        UiaRemoveEvent((*event).event);
    }
    if (*event).git_cookie != 0 {
        unregister_interface_in_git((*event).git_cookie);
    }
    free(event as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn uia_event_handler_map_entry_destroy(entry: *mut uia_event_handler_map_entry) {
    let mut event: *mut uia_com_event = core::ptr::null_mut::<uia_com_event>();
    let mut event2: *mut uia_com_event = core::ptr::null_mut::<uia_com_event>();
    event = ((*entry).handlers_list.next as *mut u8).offset(
        -(core::mem::offset_of!(uia_com_event, event_handler_map_list_entry) as isize),
    ) as *mut uia_com_event;
    event2 = ((*event).event_handler_map_list_entry.next as *mut u8).offset(
        -(core::mem::offset_of!(uia_com_event, event_handler_map_list_entry) as isize),
    ) as *mut uia_com_event;
    while core::ptr::addr_of_mut!((*event).event_handler_map_list_entry)
        != core::ptr::addr_of_mut!((*entry).handlers_list)
    {
        uia_event_handler_destroy(event);
        com_event_handlers.handler_count -= 1;
        event = event2;
        event2 = ((*event).event_handler_map_list_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(uia_com_event, event_handler_map_list_entry) as isize),
        ) as *mut uia_com_event;
    }
    list_remove(core::ptr::addr_of_mut!((*entry).handler_event_id_map_list_entry));
    if list_empty(core::ptr::addr_of_mut!(
        (*(*entry).handler_event_id_map).handlers_list
    )) != 0
    {
        rb_remove(
            core::ptr::addr_of_mut!(com_event_handlers.handler_event_id_map),
            core::ptr::addr_of_mut!((*(*entry).handler_event_id_map).entry),
        );
        free((*entry).handler_event_id_map as *mut core::ffi::c_void);
    }
    rb_remove(
        core::ptr::addr_of_mut!(com_event_handlers.handler_map),
        core::ptr::addr_of_mut!((*entry).entry),
    );
    IUnknown_Release((*entry).handler_iface);
    SafeArrayDestroy((*entry).runtime_id);
    free(entry as *mut core::ffi::c_void);
}

unsafe extern "C" fn uia_event_handlers_remove_handlers(
    handler_iface: *mut IUnknown,
    runtime_id: *mut SAFEARRAY,
    event_id: core::ffi::c_int,
) {
    let mut event_ident: uia_event_handler_identifier = uia_event_handler_identifier {
        handler_iface: handler_iface,
        runtime_id: runtime_id,
        event_id: event_id,
    };
    let mut rb_entry: *mut rb_entry = core::ptr::null_mut::<rb_entry>();

    EnterCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));

    if com_event_handlers.handler_count != 0 && {
        rb_entry = rb_get(
            core::ptr::addr_of_mut!(com_event_handlers.handler_map),
            core::ptr::addr_of_mut!(event_ident) as *const core::ffi::c_void,
        );
        !rb_entry.is_null()
    } {
        uia_event_handler_map_entry_destroy(
            (rb_entry as *mut core::ffi::c_char).offset(-(0 as core::ffi::c_ulonglong as isize))
                as *mut uia_event_handler_map_entry,
        );
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
}
unsafe extern "C" fn uia_com_event_callback(
    event: *mut uia_event,
    args: *mut uia_event_args,
    cache_req: *mut SAFEARRAY,
    tree_struct: BSTR,
) -> HRESULT {
    let com_event: *mut uia_com_event =
        (*event).u.clientside.callback_data as *mut uia_com_event;
    let mut elem: *mut IUIAutomationElement = core::ptr::null_mut::<IUIAutomationElement>();
    let mut tree_struct2: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hr: HRESULT = 0;

    /* Nothing matches the cache request view condition, do nothing. */
    if cache_req.is_null() {
        return S_OK;
    }

    /* create_uia_element_from_cache_req frees the passed in BSTR. */
    tree_struct2 = SysAllocString(tree_struct as *const OLECHAR);
    hr = create_uia_element_from_cache_req(
        &raw mut elem,
        (*com_event).from_cui8,
        &raw mut (*event).u.clientside.cache_req,
        0 as LONG,
        cache_req,
        tree_struct2,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    match ((*event).event_id) as u32 {
        UIA_AutomationFocusChangedEventId => {
            let mut handler: *mut IUIAutomationFocusChangedEventHandler =
                core::ptr::null_mut::<IUIAutomationFocusChangedEventHandler>();
            hr = get_interface_in_git(
                &raw const IID_IUIAutomationFocusChangedEventHandler,
                (*com_event).git_cookie,
                &raw mut handler as *mut *mut IUnknown,
            );
            if hr >= 0 as HRESULT {
                hr = IUIAutomationFocusChangedEventHandler_HandleFocusChangedEvent(handler, elem);
                IUIAutomationFocusChangedEventHandler_Release(handler);
            }
        }
        _ => {
            let mut handler: *mut IUIAutomationEventHandler =
                core::ptr::null_mut::<IUIAutomationEventHandler>();
            hr = get_interface_in_git(
                &raw const IID_IUIAutomationEventHandler,
                (*com_event).git_cookie,
                &raw mut handler as *mut *mut IUnknown,
            );
            if hr >= 0 as HRESULT {
                hr = IUIAutomationEventHandler_HandleAutomationEvent(handler, elem, (*event).event_id as EVENTID);
                IUIAutomationEventHandler_Release(handler);
            }
        }
    }
    IUIAutomationElement_Release(elem);

    return hr;
}

unsafe extern "C" fn impl_from_IUIAutomationElementArray(
    iface: *mut IUIAutomationElementArray,
) -> *mut uia_element_array {
    return CONTAINING_RECORD!(iface, uia_element_array, IUIAutomationElementArray_iface);
}
unsafe extern "system" fn uia_element_array_QueryInterface(iface: *mut IUIAutomationElementArray, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationElementArray) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationElementArray_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_element_array_AddRef(iface: *mut IUIAutomationElementArray) -> ULONG {
    let element: *mut uia_element_array = impl_from_IUIAutomationElementArray(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*element).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_element_array_Release(iface: *mut IUIAutomationElementArray) -> ULONG {
    let element_arr: *mut uia_element_array = impl_from_IUIAutomationElementArray(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*element_arr).ref_) as *mut ::core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        if (*element_arr).elements_count != 0 {
            let mut i: ::core::ffi::c_int = 0;
            while i < (*element_arr).elements_count {
                if !(*(*element_arr).elements.offset(i as isize)).is_null() {
                    IUIAutomationElement_Release(*(*element_arr).elements.offset(i as isize));
                }
                i += 1;
            }
        }
        free((*element_arr).elements as *mut ::core::ffi::c_void);
        free(element_arr as *mut ::core::ffi::c_void);
    }

    return ref_;
}
unsafe extern "system" fn uia_element_array_get_Length(iface: *mut IUIAutomationElementArray, out_length: *mut i32) -> HRESULT {
    let element_arr: *mut uia_element_array = impl_from_IUIAutomationElementArray(iface);

    if out_length.is_null() {
        return E_POINTER;
    }

    *out_length = (*element_arr).elements_count;

    return S_OK;
}
unsafe extern "system" fn uia_element_array_GetElement(
    iface: *mut IUIAutomationElementArray,
    idx: i32,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let element_arr: *mut uia_element_array = impl_from_IUIAutomationElementArray(iface);

    if out_elem.is_null() {
        return E_POINTER;
    }

    if (idx < 0) || (idx >= (*element_arr).elements_count) {
        return E_INVALIDARG;
    }

    *out_elem = *(*element_arr).elements.offset(idx as isize);
    IUIAutomationElement_AddRef(*(*element_arr).elements.offset(idx as isize));

    return S_OK;
}

unsafe extern "C" fn create_uia_element_array_iface(iface: *mut *mut IUIAutomationElementArray, elements_count: i32) -> HRESULT {
    let element_arr: *mut uia_element_array = calloc(1, core::mem::size_of::<uia_element_array>()) as *mut uia_element_array;

    *iface = core::ptr::null_mut();
    if element_arr.is_null() {
        return E_OUTOFMEMORY;
    }

    (*element_arr).IUIAutomationElementArray_iface.lpVtbl = &raw const uia_element_array_vtbl;
    (*element_arr).ref_ = 1;
    (*element_arr).elements_count = elements_count;
    (*element_arr).elements = calloc(elements_count as usize, core::mem::size_of::<*mut IUIAutomationElement>()) as *mut *mut IUIAutomationElement;
    if (*element_arr).elements.is_null() {
        free(element_arr as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    *iface = &raw mut (*element_arr).IUIAutomationElementArray_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IUIAutomationElement9(
    iface: *mut IUIAutomationElement9,
) -> *mut uia_element {
    return CONTAINING_RECORD!(iface, uia_element, IUIAutomationElement9_iface);
}

unsafe extern "system" fn uia_element_QueryInterface(iface: *mut IUIAutomationElement9, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationElement) != 0 || ((*element).from_cui8 != 0 &&
            (IsEqualIID!(riid, &raw const IID_IUIAutomationElement2) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationElement3) != 0 ||
            IsEqualIID!(riid, &raw const IID_IUIAutomationElement4) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationElement5) != 0 ||
            IsEqualIID!(riid, &raw const IID_IUIAutomationElement6) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationElement7) != 0 ||
            IsEqualIID!(riid, &raw const IID_IUIAutomationElement8) != 0 || IsEqualIID!(riid, &raw const IID_IUIAutomationElement9) != 0))
    {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IMarshal) != 0 {
        return IUnknown_QueryInterface((*element).marshal, riid, ppv);
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationElement9_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_element_AddRef(iface: *mut IUIAutomationElement9) -> ULONG {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*element).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_element_Release(iface: *mut IUIAutomationElement9) -> ULONG {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*element).ref_) as ULONG;

    if ref_ == 0 {
        if (*element).cached_props_count != 0 {
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            while i < (*element).cached_props_count {
                VariantClear(&raw mut (*(*element).cached_props.offset(i as isize)).prop_val);
                i += 1;
            }
        }

        IUnknown_Release((*element).marshal);
        free((*element).cached_props as *mut ::core::ffi::c_void);
        UiaNodeRelease((*element).node);
        free(element as *mut ::core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn uia_element_SetFocus(iface: *mut IUIAutomationElement9) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetRuntimeId(
    iface: *mut IUIAutomationElement9,
    runtime_id: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn uia_element_FindFirst(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    found: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let mut cache_req: *mut IUIAutomationCacheRequest = core::ptr::null_mut();
    let mut hr: HRESULT;

    if found.is_null() {
        return E_POINTER;
    }

    *found = core::ptr::null_mut();
    hr = create_uia_cache_request_iface(&mut cache_req);
    if ((hr) < 0) {
        return hr;
    }

    hr = IUIAutomationElement9_FindFirstBuildCache(iface, scope, condition, cache_req, found);
    IUIAutomationCacheRequest_Release(cache_req);

    hr
}

unsafe extern "system" fn uia_element_FindAll(iface: *mut IUIAutomationElement9, scope: TreeScope, condition: *mut IUIAutomationCondition, found: *mut *mut IUIAutomationElementArray) -> HRESULT {
    let mut cache_req: *mut IUIAutomationCacheRequest = core::ptr::null_mut();
    let mut hr: HRESULT;

    if found.is_null() {
        return E_POINTER;
    }

    *found = core::ptr::null_mut();
    hr = create_uia_cache_request_iface(&mut cache_req);
    if ((hr) < 0) {
        return hr;
    }

    hr = IUIAutomationElement9_FindAllBuildCache(iface, scope, condition, cache_req, found);
    IUIAutomationCacheRequest_Release(cache_req);

    return hr;
}

unsafe extern "C" fn set_find_params_struct(
    params: *mut UiaFindParams,
    cond: *mut IUIAutomationCondition,
    scope: ::core::ffi::c_int,
    find_first: BOOL,
) -> HRESULT {
    let mut hr: HRESULT;
    hr = get_uia_condition_struct_from_iface(cond, &raw mut (*params).pFindCondition);
    if hr < 0 {
        return hr;
    }

    if scope == 0 || scope & !(TreeScope_Subtree as ::core::ffi::c_int) != 0 {
        return E_INVALIDARG;
    }

    (*params).FindFirst = find_first;
    if scope & TreeScope_Element as ::core::ffi::c_int != 0 {
        (*params).ExcludeRoot = (FALSE as i32);
    } else {
        (*params).ExcludeRoot = (TRUE as i32);
    }

    if scope & TreeScope_Descendants as ::core::ffi::c_int != 0 {
        (*params).MaxDepth = -1;
    } else if scope & TreeScope_Children as ::core::ffi::c_int != 0 {
        (*params).MaxDepth = 1;
    } else {
        (*params).MaxDepth = 0;
    }

    return S_OK;
}

unsafe extern "system" fn uia_element_FindFirstBuildCache(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    cache_req: *mut IUIAutomationCacheRequest,
    found: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut lbound_offsets: LONG = 0;
    let mut lbound_tree_structs: LONG = 0;
    let mut elems_count: LONG = 0;
    let mut offset_idx: LONG = 0;
    let mut find_params: UiaFindParams = core::mem::zeroed();
    let mut cache_req_struct: *mut UiaCacheRequest = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY;
    let mut tree_structs: *mut SAFEARRAY;
    let mut offsets: *mut SAFEARRAY;
    let mut elem: *mut IUIAutomationElement;
    let mut tree_struct_str: BSTR = core::mem::zeroed();
    let mut hr: HRESULT;

    if found.is_null() {
        return E_POINTER;
    }

    elem = core::ptr::null_mut();
    *found = elem;
    hr = get_uia_cache_request_struct_from_iface(cache_req, &mut cache_req_struct);
    if hr < 0 {
        return hr;
    }

    hr = set_find_params_struct(&mut find_params, condition, scope as i32, (TRUE) as BOOL);
    if hr < 0 {
        return hr;
    }

    sa = core::ptr::null_mut();
    offsets = core::ptr::null_mut();
    tree_structs = core::ptr::null_mut();
    hr = UiaFind((*element).node, &mut find_params, cache_req_struct, &mut sa, &mut offsets, &mut tree_structs);
    if hr < 0 || sa.is_null() {
        'exit: {
            SafeArrayDestroy(tree_structs);
            SafeArrayDestroy(offsets);
            SafeArrayDestroy(sa);
            return hr;
        }
    }

    hr = get_safearray_bounds(tree_structs, &mut lbound_tree_structs, &mut elems_count);
    if hr < 0 {
        SafeArrayDestroy(tree_structs);
        SafeArrayDestroy(offsets);
        SafeArrayDestroy(sa);
        return hr;
    }

    hr = SafeArrayGetElement(tree_structs, &mut lbound_tree_structs, (&raw mut tree_struct_str).cast());
    if hr < 0 {
        SafeArrayDestroy(tree_structs);
        SafeArrayDestroy(offsets);
        SafeArrayDestroy(sa);
        return hr;
    }

    hr = get_safearray_bounds(offsets, &mut lbound_offsets, &mut elems_count);
    if hr < 0 {
        SafeArrayDestroy(tree_structs);
        SafeArrayDestroy(offsets);
        SafeArrayDestroy(sa);
        return hr;
    }

    hr = SafeArrayGetElement(offsets, &mut lbound_offsets, (&raw mut offset_idx).cast());
    if hr < 0 {
        SafeArrayDestroy(tree_structs);
        SafeArrayDestroy(offsets);
        SafeArrayDestroy(sa);
        return hr;
    }

    hr = create_uia_element_from_cache_req(&mut elem, (*element).from_cui8, cache_req_struct, offset_idx, sa, tree_struct_str);
    if hr >= 0 {
        *found = elem;
    }

    SafeArrayDestroy(tree_structs);
    SafeArrayDestroy(offsets);
    SafeArrayDestroy(sa);

    hr
}

unsafe extern "system" fn uia_element_FindAllBuildCache(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    cache_req: *mut IUIAutomationCacheRequest,
    found: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut lbound_offsets: LONG = 0;
    let mut lbound_tree_structs: LONG = 0;
    let mut elems_count: LONG = 0;
    let mut element_array_data: *mut uia_element_array = core::ptr::null_mut();
    let mut find_params: UiaFindParams = core::mem::zeroed();
    let mut cache_req_struct: *mut UiaCacheRequest = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut tree_structs: *mut SAFEARRAY = core::ptr::null_mut();
    let mut offsets: *mut SAFEARRAY = core::ptr::null_mut();
    let mut array: *mut IUIAutomationElementArray = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: i32;

    if found.is_null() {
        return E_POINTER;
    }

    *found = core::ptr::null_mut();
    array = core::ptr::null_mut();
    hr = get_uia_cache_request_struct_from_iface(cache_req, &mut cache_req_struct);
    if hr < 0 {
        return hr;
    }

    hr = set_find_params_struct(&mut find_params, condition, scope as i32, (FALSE) as BOOL);
    if hr < 0 {
        return hr;
    }

    sa = core::ptr::null_mut();
    tree_structs = core::ptr::null_mut();
    offsets = core::ptr::null_mut();
    hr = UiaFind(
        (*element).node,
        &mut find_params,
        cache_req_struct,
        &mut sa,
        &mut offsets,
        &mut tree_structs,
    );
    'exit: {
        if hr < 0 || sa.is_null() {
            break 'exit;
        }

        hr = get_safearray_bounds(tree_structs, &mut lbound_tree_structs, &mut elems_count);
        if hr < 0 {
            break 'exit;
        }

        hr = get_safearray_bounds(offsets, &mut lbound_offsets, &mut elems_count);
        if hr < 0 {
            break 'exit;
        }

        hr = create_uia_element_array_iface(&mut array, elems_count as i32);
        if hr < 0 {
            break 'exit;
        }

        element_array_data = impl_from_IUIAutomationElementArray(array);
        i = 0;
        while (i as LONG) < elems_count {
            let mut tree_struct_str: BSTR = core::ptr::null_mut();
            let mut offset_idx: LONG = 0;
            let mut idx: LONG;

            idx = lbound_offsets + i as LONG;
            hr = SafeArrayGetElement(
                offsets,
                &mut idx,
                &mut offset_idx as *mut LONG as *mut core::ffi::c_void,
            );
            if hr < 0 {
                break 'exit;
            }

            idx = lbound_tree_structs + i as LONG;
            hr = SafeArrayGetElement(
                tree_structs,
                &mut idx,
                &mut tree_struct_str as *mut BSTR as *mut core::ffi::c_void,
            );
            if hr < 0 {
                break 'exit;
            }

            hr = create_uia_element_from_cache_req(
                (*element_array_data).elements.offset(i as isize) as *mut *mut IUIAutomationElement,
                (*element).from_cui8,
                cache_req_struct,
                offset_idx,
                sa,
                tree_struct_str,
            );
            if hr < 0 {
                break 'exit;
            }

            i += 1;
        }

        *found = array;
    }

    if hr < 0 && !array.is_null() {
        IUIAutomationElementArray_Release(array);
    }

    SafeArrayDestroy(tree_structs);
    SafeArrayDestroy(offsets);
    SafeArrayDestroy(sa);

    hr
}
unsafe extern "system" fn uia_element_BuildUpdatedCache(iface: *mut IUIAutomationElement9, cache_req: *mut IUIAutomationCacheRequest, updated_elem: *mut *mut IUIAutomationElement) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut cache_req_struct: *mut UiaCacheRequest = core::ptr::null_mut();
    let mut cache_elem: *mut IUIAutomationElement = core::ptr::null_mut();
    let mut tree_struct: BSTR = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT;

    if updated_elem.is_null() {
        return E_POINTER;
    }

    *updated_elem = core::ptr::null_mut();
    hr = get_uia_cache_request_struct_from_iface(cache_req, &mut cache_req_struct);
    if (hr) < 0 {
        return hr;
    }

    hr = UiaGetUpdatedCache((*element).node, cache_req_struct, NormalizeState_None, core::ptr::null_mut(), &mut sa, &mut tree_struct);
    if (hr) < 0 {
        return hr;
    }

    hr = create_uia_element_from_cache_req(&mut cache_elem, (*element).from_cui8, cache_req_struct, 0, sa, tree_struct);
    if (hr) >= 0 {
        *updated_elem = cache_elem;
    }

    SafeArrayDestroy(sa);
    return S_OK;
}
unsafe extern "system" fn uia_element_GetCurrentPropertyValue(
    iface: *mut IUIAutomationElement9,
    prop_id: PROPERTYID,
    ret_val: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn get_element_variant_from_node_variant(
    var: *mut VARIANT,
    from_cui8: BOOL,
    prop_type: i32,
) -> HRESULT {
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    /* ReservedNotSupported interface, just return it. */
    if (V_VT!(var)) as u32 == VT_UNKNOWN {
        return S_OK;
    }

    if prop_type & UIAutomationType_Array as i32 != 0 {
        let mut elem_arr_data: *mut uia_element_array = core::ptr::null_mut();
        let mut elem_arr: *mut IUIAutomationElementArray = core::ptr::null_mut();
        let mut idx: LONG;
        let mut lbound: LONG = 0;
        let mut elems: LONG = 0;
        let mut i: LONG;

        hr = get_safearray_bounds(V_ARRAY!(var), &mut lbound, &mut elems);
        if hr < 0 {
            VariantClear(var);
            return hr;
        }

        hr = create_uia_element_array_iface(&mut elem_arr, elems as i32);
        if hr < 0 {
            VariantClear(var);
            return hr;
        }

        elem_arr_data = impl_from_IUIAutomationElementArray(elem_arr);
        i = 0;
        while i < elems {
            idx = lbound + i;
            hr = SafeArrayGetElement(V_ARRAY!(var), &mut idx, &mut node as *mut _ as *mut core::ffi::c_void);
            if hr < 0 {
                break;
            }

            hr = create_uia_element(
                (*elem_arr_data).elements.offset(i as isize) as *mut *mut IUIAutomationElement,
                from_cui8,
                node,
            );
            if hr < 0 {
                UiaNodeRelease(node);
                break;
            }
            i += 1;
        }

        VariantClear(var);
        if hr >= 0 {
            (*var).n1.n2.vt = (VT_UNKNOWN) as u16;
            (*var).n1.n2.n3.punkVal = elem_arr as *mut IUnknown;
        } else {
            IUIAutomationElementArray_Release(elem_arr);
        }
    } else {
        let mut out_elem: *mut IUIAutomationElement = core::ptr::null_mut();

        hr = UiaHUiaNodeFromVariant(var, &mut node);
        VariantClear(var);
        if hr < 0 {
            return hr;
        }

        hr = create_uia_element(&mut out_elem, from_cui8, node);
        if hr >= 0 {
            (*var).n1.n2.vt = (VT_UNKNOWN) as u16;
            (*var).n1.n2.n3.punkVal = out_elem as *mut IUnknown;
        } else {
            UiaNodeRelease(node);
        }
    }

    hr
}
unsafe extern "system" fn uia_element_GetCurrentPropertyValueEx(
    iface: *mut IUIAutomationElement9,
    prop_id: PROPERTYID,
    ignore_default: BOOL,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let prop_info: *const uia_prop_info = uia_prop_info_from_id(prop_id);
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut hr: HRESULT;

    if ret_val.is_null() {
        return E_POINTER;
    }

    VariantInit(ret_val);
    if prop_info.is_null() {
        return E_INVALIDARG;
    }

    if ignore_default == 0 {
        FIXME!("Default values currently unimplemented\n");
    }

    hr = UiaGetPropertyValue((*element).node, prop_id, ret_val);
    if hr < 0 {
        return hr;
    }

    if ((*prop_info).type_ == UIAutomationType_Element as ::core::ffi::c_int)
        || ((*prop_info).type_ == UIAutomationType_ElementArray as ::core::ffi::c_int)
    {
        hr = get_element_variant_from_node_variant(ret_val, (*element).from_cui8, (*prop_info).type_);
    }

    hr
}
unsafe extern "system" fn uia_element_GetCachedPropertyValue(
    iface: *mut IUIAutomationElement9,
    prop_id: PROPERTYID,
    ret_val: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn uia_cached_property_id_compare(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let prop_id: *const PROPERTYID = a as *const PROPERTYID;
    let cache_prop: *const uia_cache_property = b as *const uia_cache_property;

    return ((*prop_id) > (*cache_prop).prop_id) as core::ffi::c_int - ((*prop_id) < (*cache_prop).prop_id) as core::ffi::c_int;
}
unsafe extern "system" fn uia_element_GetCachedPropertyValueEx(
    mut iface: *mut IUIAutomationElement9,
    mut prop_id: PROPERTYID,
    mut ignore_default: BOOL,
    mut ret_val: *mut VARIANT,
) -> HRESULT {
    let mut element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut cache_prop: *mut uia_cache_property = core::ptr::null_mut::<uia_cache_property>();

    if ret_val.is_null() {
        return E_POINTER;
    }

    VariantInit(ret_val);
    if uia_prop_info_from_id(prop_id).is_null() || (*element).cached_props.is_null() {
        return E_INVALIDARG;
    }

    if ignore_default == 0 {
        FIXME!("Default values currently unimplemented\n");
    }

    cache_prop = bsearch(
        &raw mut prop_id as *const core::ffi::c_void,
        (*element).cached_props as *const core::ffi::c_void,
        (*element).cached_props_count as usize,
        core::mem::size_of::<uia_cache_property>(),
        Some(uia_cached_property_id_compare),
    ) as *mut uia_cache_property;
    if cache_prop.is_null() {
        return E_INVALIDARG;
    }

    VariantCopy(ret_val as *mut VARIANTARG, &raw mut (*cache_prop).prop_val);
    return S_OK;
}
unsafe extern "system" fn uia_element_GetCurrentPatternAs(
    iface: *mut IUIAutomationElement9,
    pattern_id: PATTERNID,
    riid: REFIID,
    out_pattern: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetCachedPatternAs(
    iface: *mut IUIAutomationElement9,
    pattern_id: PATTERNID,
    riid: REFIID,
    out_pattern: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetCurrentPattern(
    iface: *mut IUIAutomationElement9,
    pattern_id: PATTERNID,
    out_pattern: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetCachedPattern(
    iface: *mut IUIAutomationElement9,
    pattern_id: PATTERNID,
    patternObject: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetCachedParent(
    iface: *mut IUIAutomationElement9,
    parent: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetCachedChildren(
    iface: *mut IUIAutomationElement9,
    children: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentProcessId(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn uia_elem_get_control_type(v: *mut VARIANT, ret_val: *mut CONTROLTYPEID) {
    let mut info: *const uia_control_type_info = core::ptr::null::<uia_control_type_info>();
    *ret_val = UIA_CustomControlTypeId as CONTROLTYPEID;
    if (*v).n1.n2.vt as i32 != VT_I4 as i32 {
        return;
    }
    info = uia_control_type_info_from_id((*v).n1.n2.n3.lVal as CONTROLTYPEID);
    if !info.is_null() {
        *ret_val = (*info).control_type_id as CONTROLTYPEID;
    } else {
        WARN!(
            "Provider returned invalid control type ID %ld\n",
            (*v).n1.n2.n3.lVal
        );
    }
}

unsafe extern "system" fn uia_element_get_CurrentControlType(iface: *mut IUIAutomationElement9, ret_val: *mut CONTROLTYPEID) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(core::ptr::addr_of_mut!(v));
    hr = UiaGetPropertyValue((*element).node, (UIA_ControlTypePropertyId) as PROPERTYID, core::ptr::addr_of_mut!(v));
    uia_elem_get_control_type(core::ptr::addr_of_mut!(v), ret_val);
    VariantClear(core::ptr::addr_of_mut!(v));

    return hr;
}
unsafe extern "system" fn uia_element_get_CurrentLocalizedControlType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentName(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(&mut v as *mut VARIANT);
    hr = UiaGetPropertyValue((*element).node, (UIA_NamePropertyId) as PROPERTYID, &mut v as *mut VARIANT);
    if hr >= 0 && (V_VT!(&mut v as *mut VARIANT)) as u32 == VT_BSTR && !V_BSTR!(&mut v as *mut VARIANT).is_null() {
        *ret_val = SysAllocString(V_BSTR!(&mut v as *mut VARIANT) as *const OLECHAR);
    } else {
        *ret_val = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr() as *const OLECHAR);
    }

    VariantClear(&mut v as *mut VARIANT);
    return hr;
}
unsafe extern "system" fn uia_element_get_CurrentAcceleratorKey(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentAccessKey(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentHasKeyboardFocus(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsKeyboardFocusable(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsEnabled(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentAutomationId(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentClassName(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentHelpText(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentCulture(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsControlElement(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsContentElement(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsPassword(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentNativeWindowHandle(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut UIA_HWND,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentItemType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsOffscreen(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentOrientation(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut OrientationType,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentFrameworkId(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsRequiredForForm(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentItemStatus(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn uia_variant_rect_to_rect(v: *mut VARIANT, ret_val: *mut RECT) {
    let mut vals: *mut f64 = core::ptr::null_mut();
    let mut hr: HRESULT;

    memset(ret_val as *mut core::ffi::c_void, 0, core::mem::size_of::<RECT>());
    if (V_VT!(v) as i32) as u32 != (VT_R8 | VT_ARRAY) {
        return;
    }

    hr = SafeArrayAccessData(V_ARRAY!(v), &raw mut vals as *mut *mut core::ffi::c_void);
    if hr < 0 {
        WARN!("SafeArrayAccessData failed with hr %#lx\n", hr);
        return;
    }

    (*ret_val).left = *vals.offset(0 as isize) as LONG;
    (*ret_val).top = *vals.offset(1 as isize) as LONG;
    (*ret_val).right = ((*ret_val).left as f64 + *vals.offset(2 as isize)) as LONG;
    (*ret_val).bottom = ((*ret_val).top as f64 + *vals.offset(3 as isize)) as LONG;

    hr = SafeArrayUnaccessData(V_ARRAY!(v));
    if hr < 0 {
        WARN!("SafeArrayUnaccessData failed with hr %#lx\n", hr);
    }
}
unsafe extern "system" fn uia_element_get_CurrentBoundingRectangle(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut RECT,
) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(&mut v);
    hr = UiaGetPropertyValue((*element).node, (UIA_BoundingRectanglePropertyId) as PROPERTYID, &mut v);
    uia_variant_rect_to_rect(&mut v, ret_val);

    VariantClear(&mut v);
    return hr;
}
unsafe extern "system" fn uia_element_get_CurrentLabeledBy(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentAriaRole(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentAriaProperties(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsDataValidForForm(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentControllerFor(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentDescribedBy(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentFlowsTo(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentProviderDescription(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedProcessId(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn uia_element_get_CachedControlType(iface: *mut IUIAutomationElement9, ret_val: *mut CONTROLTYPEID) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let prop_id: i32 = (UIA_ControlTypePropertyId as i32);
    let mut cache_prop: *mut uia_cache_property = core::ptr::null_mut();

    if ret_val.is_null() {
        return E_POINTER;
    }

    cache_prop = bsearch(
        &prop_id as *const i32 as *const core::ffi::c_void,
        (*element).cached_props as *const core::ffi::c_void,
        (*element).cached_props_count as usize,
        core::mem::size_of::<uia_cache_property>(),
        Some(uia_cached_property_id_compare),
    ) as *mut uia_cache_property;
    if cache_prop.is_null() {
        return E_INVALIDARG;
    }

    uia_elem_get_control_type(core::ptr::addr_of_mut!((*cache_prop).prop_val), ret_val);
    return S_OK;
}
unsafe extern "system" fn uia_element_get_CachedLocalizedControlType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn uia_element_get_CachedName(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let mut cache_prop: *mut uia_cache_property = core::ptr::null_mut();
    let prop_id: i32 = (UIA_NamePropertyId as i32);

    if ret_val.is_null() {
        return E_POINTER;
    }

    cache_prop = bsearch(
        &prop_id as *const i32 as *const core::ffi::c_void,
        (*element).cached_props as *const core::ffi::c_void,
        (*element).cached_props_count as usize,
        core::mem::size_of::<uia_cache_property>(),
        Some(uia_cached_property_id_compare),
    ) as *mut uia_cache_property;
    if cache_prop.is_null() {
        return E_INVALIDARG;
    }

    if ((V_VT!(&mut (*cache_prop).prop_val)) as u32 == VT_BSTR)
        && !V_BSTR!(&mut (*cache_prop).prop_val).is_null()
    {
        *ret_val = SysAllocString(V_BSTR!(&mut (*cache_prop).prop_val) as *const u16);
    } else {
        *ret_val = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
    }

    S_OK
}
unsafe extern "system" fn uia_element_get_CachedAcceleratorKey(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedAccessKey(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn uia_element_get_CachedHasKeyboardFocus(iface: *mut IUIAutomationElement9, ret_val: *mut BOOL) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let prop_id: i32 = (UIA_HasKeyboardFocusPropertyId as i32);
    let mut cache_prop: *mut uia_cache_property = core::ptr::null_mut();

    if ret_val.is_null() {
        return E_POINTER;
    }

    cache_prop = bsearch(
        &prop_id as *const i32 as *const core::ffi::c_void,
        (*element).cached_props as *const core::ffi::c_void,
        (*element).cached_props_count as usize,
        core::mem::size_of::<uia_cache_property>(),
        Some(uia_cached_property_id_compare),
    ) as *mut uia_cache_property;
    if cache_prop.is_null() {
        return E_INVALIDARG;
    }

    *ret_val = (((V_VT!(&mut (*cache_prop).prop_val)) as u32 == VT_BOOL)
        && (V_BOOL!(&mut (*cache_prop).prop_val) == VARIANT_TRUE)) as BOOL;
    return S_OK;
}

unsafe extern "system" fn uia_element_get_CachedIsKeyboardFocusable(iface: *mut IUIAutomationElement9, ret_val: *mut BOOL) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let prop_id: i32 = (UIA_IsKeyboardFocusablePropertyId as i32);
    let mut cache_prop: *mut uia_cache_property = core::ptr::null_mut();

    if ret_val.is_null() {
        return E_POINTER;
    }

    cache_prop = bsearch(
        &prop_id as *const i32 as *const core::ffi::c_void,
        (*element).cached_props as *const core::ffi::c_void,
        (*element).cached_props_count as usize,
        core::mem::size_of::<uia_cache_property>(),
        Some(uia_cached_property_id_compare),
    ) as *mut uia_cache_property;
    if cache_prop.is_null() {
        return E_INVALIDARG;
    }

    *ret_val = (((V_VT!(&mut (*cache_prop).prop_val)) as u32 == VT_BOOL)
        && (V_BOOL!(&mut (*cache_prop).prop_val) == VARIANT_TRUE)) as BOOL;
    return S_OK;
}
unsafe extern "system" fn uia_element_get_CachedIsEnabled(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedAutomationId(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedClassName(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedHelpText(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedCulture(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsControlElement(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsContentElement(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsPassword(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedNativeWindowHandle(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut UIA_HWND,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedItemType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsOffscreen(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedOrientation(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut OrientationType,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedFrameworkId(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsRequiredForForm(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedItemStatus(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn uia_element_get_CachedBoundingRectangle(iface: *mut IUIAutomationElement9, ret_val: *mut RECT) -> HRESULT {
    let element: *mut uia_element = impl_from_IUIAutomationElement9(iface);
    let prop_id: i32 = (UIA_BoundingRectanglePropertyId as i32);
    let mut cache_prop: *mut uia_cache_property = core::ptr::null_mut();

    if ret_val.is_null() {
        return E_POINTER;
    }

    cache_prop = bsearch(
        &prop_id as *const i32 as *const core::ffi::c_void,
        (*element).cached_props as *const core::ffi::c_void,
        (*element).cached_props_count as usize,
        core::mem::size_of::<uia_cache_property>(),
        Some(uia_cached_property_id_compare),
    ) as *mut uia_cache_property;
    if cache_prop.is_null() {
        return E_INVALIDARG;
    }

    uia_variant_rect_to_rect(core::ptr::addr_of_mut!((*cache_prop).prop_val), ret_val);
    return S_OK;
}
unsafe extern "system" fn uia_element_get_CachedLabeledBy(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedAriaRole(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedAriaProperties(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsDataValidForForm(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedControllerFor(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedDescribedBy(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedFlowsTo(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedProviderDescription(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetClickablePoint(
    iface: *mut IUIAutomationElement9,
    clickable: *mut POINT,
    got_clickable: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentOptimizeForVisualContent(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedOptimizeForVisualContent(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentLiveSetting(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut LiveSetting,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedLiveSetting(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut LiveSetting,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentFlowsFrom(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedFlowsFrom(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_ShowContextMenu(
    iface: *mut IUIAutomationElement9,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsPeripheral(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsPeripheral(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentPositionInSet(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentSizeOfSet(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentLevel(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentAnnotationTypes(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentAnnotationObjects(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedPositionInSet(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedSizeOfSet(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedLevel(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut i32,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedAnnotationTypes(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedAnnotationObjects(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentLandmarkType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut LANDMARKTYPEID,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentLocalizedLandmarkType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedLandmarkType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut LANDMARKTYPEID,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedLocalizedLandmarkType(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentFullDescription(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedFullDescription(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BSTR,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_FindFirstWithOptions(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    traversal_opts: TreeTraversalOptions,
    root: *mut IUIAutomationElement,
    found: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_FindAllWithOptions(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    traversal_opts: TreeTraversalOptions,
    root: *mut IUIAutomationElement,
    found: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_FindFirstWithOptionsBuildCache(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    cache_req: *mut IUIAutomationCacheRequest,
    traversal_opts: TreeTraversalOptions,
    root: *mut IUIAutomationElement,
    found: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_FindAllWithOptionsBuildCache(
    iface: *mut IUIAutomationElement9,
    scope: TreeScope,
    condition: *mut IUIAutomationCondition,
    cache_req: *mut IUIAutomationCacheRequest,
    traversal_opts: TreeTraversalOptions,
    root: *mut IUIAutomationElement,
    found: *mut *mut IUIAutomationElementArray,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_GetCurrentMetadataValue(
    iface: *mut IUIAutomationElement9,
    target_id: i32,
    metadata_id: METADATAID,
    ret_val: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentHeadingLevel(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut HEADINGLEVELID,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedHeadingLevel(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut HEADINGLEVELID,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CurrentIsDialog(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn uia_element_get_CachedIsDialog(
    iface: *mut IUIAutomationElement9,
    ret_val: *mut BOOL,
) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn create_uia_element(
    iface: *mut *mut IUIAutomationElement,
    from_cui8: BOOL,
    node: HUIANODE,
) -> HRESULT {
    let element: *mut uia_element =
        calloc(1, core::mem::size_of::<uia_element>()) as *mut uia_element;
    let mut hr: HRESULT;

    *iface = core::ptr::null_mut();
    if element.is_null() {
        return E_OUTOFMEMORY;
    }

    (*element).IUIAutomationElement9_iface.lpVtbl = core::ptr::addr_of!(uia_element_vtbl);
    (*element).ref_ = 1;
    (*element).from_cui8 = from_cui8;
    (*element).node = node;

    hr = CoCreateFreeThreadedMarshaler(
        core::ptr::addr_of_mut!((*element).IUIAutomationElement9_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*element).marshal),
    );
    if hr < 0 {
        free(element as *mut core::ffi::c_void);
        return hr;
    }

    *iface = core::ptr::addr_of_mut!((*element).IUIAutomationElement9_iface) as *mut IUIAutomationElement;
    S_OK
}

unsafe extern "C" fn uia_compare_cache_props(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let prop1: *mut uia_cache_property = a as *mut uia_cache_property;
    let prop2: *mut uia_cache_property = b as *mut uia_cache_property;

    return ((*prop1).prop_id > (*prop2).prop_id) as core::ffi::c_int
        - ((*prop1).prop_id < (*prop2).prop_id) as core::ffi::c_int;
}

unsafe extern "C" fn create_uia_element_from_cache_req(iface: *mut *mut IUIAutomationElement, from_cui8: BOOL, cache_req: *mut UiaCacheRequest, start_idx: LONG, req_data: *mut SAFEARRAY, tree_struct: BSTR) -> HRESULT {
    let mut element: *mut IUIAutomationElement = core::ptr::null_mut();
    let mut elem_data: *mut uia_element;
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut idx: [LONG; 2] = [0; 2];
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    *iface = core::ptr::null_mut();

    VariantInit(&mut v);
    idx[0 as usize] = start_idx;
    idx[1 as usize] = 0;
    hr = SafeArrayGetElement(req_data, idx.as_mut_ptr(), &mut v as *mut VARIANT as *mut core::ffi::c_void);
    'exit: {
        if hr < 0 {
            break 'exit;
        }

        hr = UiaHUiaNodeFromVariant(&mut v, &mut node);
        if hr < 0 {
            break 'exit;
        }
        VariantClear(&mut v);

        hr = create_uia_element(&mut element, from_cui8, node);
        if hr < 0 {
            break 'exit;
        }

        elem_data = impl_from_IUIAutomationElement9(element as *mut IUIAutomationElement9);
        if (*cache_req).cProperties != 0 {
            let mut i: LONG;

            (*elem_data).cached_props = calloc((*cache_req).cProperties as usize, core::mem::size_of::<uia_cache_property>()) as *mut uia_cache_property;
            if (*elem_data).cached_props.is_null() {
                hr = E_OUTOFMEMORY;
                break 'exit;
            }

            (*elem_data).cached_props_count = (*cache_req).cProperties;
            i = 0;
            while i < (*cache_req).cProperties {
                let prop_info: *const uia_prop_info = uia_prop_info_from_id(*(*cache_req).pProperties.offset(i as isize));

                (*(*elem_data).cached_props.offset(i as isize)).prop_id = (*prop_info).prop_id;

                idx[0 as usize] = start_idx;
                idx[1 as usize] = 1 + i;
                hr = SafeArrayGetElement(req_data, idx.as_mut_ptr(), &mut (*(*elem_data).cached_props.offset(i as isize)).prop_val as *mut VARIANT as *mut core::ffi::c_void);
                if hr < 0 {
                    break 'exit;
                }

                if (*prop_info).type_ == UIAutomationType_Element as _ || (*prop_info).type_ == UIAutomationType_ElementArray as _ {
                    hr = get_element_variant_from_node_variant(&mut (*(*elem_data).cached_props.offset(i as isize)).prop_val, from_cui8, (*prop_info).type_);
                    if hr < 0 {
                        break 'exit;
                    }
                }
                i += 1;
            }

            /*
             * Sort the array of cached properties by property ID so that we can
             * access the values with bsearch.
             */
            qsort((*elem_data).cached_props as *mut core::ffi::c_void, (*elem_data).cached_props_count as usize, core::mem::size_of::<uia_cache_property>(), Some(uia_compare_cache_props));
        }

        *iface = element;
    }

    // exit:
    if hr < 0 {
        WARN!("Failed to create element from cache request, hr %#lx\n", hr as u32);
        if !element.is_null() {
            IUIAutomationElement_Release(element);
        }
    }

    SysFreeString(tree_struct);
    hr
}

unsafe extern "C" fn impl_from_IUIAutomationTreeWalker(
    iface: *mut IUIAutomationTreeWalker,
) -> *mut uia_tree_walker {
    CONTAINING_RECORD!(
        iface,
        uia_tree_walker,
        IUIAutomationTreeWalker_iface
    )
}

unsafe extern "system" fn uia_tree_walker_QueryInterface(iface: *mut IUIAutomationTreeWalker, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IUIAutomationTreeWalker) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomationTreeWalker_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_tree_walker_AddRef(iface: *mut IUIAutomationTreeWalker) -> ULONG {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*tree_walker).ref_)) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_tree_walker_Release(iface: *mut IUIAutomationTreeWalker) -> ULONG {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*tree_walker).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        if !(*tree_walker).default_cache_req.is_null() {
            IUIAutomationCacheRequest_Release((*tree_walker).default_cache_req);
        }
        IUIAutomationCondition_Release((*tree_walker).nav_cond);
        free(tree_walker as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn uia_tree_walker_GetParentElement(
    iface: *mut IUIAutomationTreeWalker,
    elem: *mut IUIAutomationElement,
    parent: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);

    return IUIAutomationTreeWalker_GetParentElementBuildCache(iface, elem, (*tree_walker).default_cache_req, parent);
}

unsafe extern "system" fn uia_tree_walker_GetFirstChildElement(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, first: *mut *mut IUIAutomationElement) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);

    return IUIAutomationTreeWalker_GetFirstChildElementBuildCache(iface, elem, (*tree_walker).default_cache_req, first);
}
unsafe extern "system" fn uia_tree_walker_GetLastChildElement(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, last: *mut *mut IUIAutomationElement) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);

    return IUIAutomationTreeWalker_GetLastChildElementBuildCache(iface, elem, (*tree_walker).default_cache_req, last);
}
unsafe extern "system" fn uia_tree_walker_GetNextSiblingElement(
    iface: *mut IUIAutomationTreeWalker,
    elem: *mut IUIAutomationElement,
    next: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);

    return IUIAutomationTreeWalker_GetNextSiblingElementBuildCache(iface, elem, (*tree_walker).default_cache_req, next);
}

unsafe extern "system" fn uia_tree_walker_GetPreviousSiblingElement(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, prev: *mut *mut IUIAutomationElement) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);

    return IUIAutomationTreeWalker_GetPreviousSiblingElementBuildCache(iface, elem, (*tree_walker).default_cache_req, prev);
}
unsafe extern "system" fn uia_tree_walker_NormalizeElement(
    iface: *mut IUIAutomationTreeWalker,
    elem: *mut IUIAutomationElement,
    normalized: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, normalized);
    E_NOTIMPL
}

unsafe extern "C" fn uia_tree_walker_navigate(walker: *mut IUIAutomationTreeWalker, cache_req: *mut IUIAutomationCacheRequest, start_elem: *mut IUIAutomationElement, nav_dir: i32, out_elem: *mut *mut IUIAutomationElement) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(walker);
    let mut cache_req_struct: *mut UiaCacheRequest = core::ptr::null_mut();
    let mut element: *mut uia_element;
    let mut tree_struct: BSTR = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out_elem.is_null() {
        return E_POINTER;
    }

    *out_elem = core::ptr::null_mut();
    if start_elem.is_null() {
        return E_POINTER;
    }

    hr = get_uia_cache_request_struct_from_iface(cache_req, &mut cache_req_struct);
    if ((hr) < 0) {
        return hr;
    }

    element = impl_from_IUIAutomationElement9(start_elem as *mut IUIAutomationElement9);
    hr = UiaNavigate((*element).node, nav_dir as NavigateDirection, (*tree_walker).cond_struct, cache_req_struct, &mut sa, &mut tree_struct);
    if ((hr) >= 0) && !sa.is_null() {
        hr = create_uia_element_from_cache_req(out_elem, (*element).from_cui8, cache_req_struct, 0 as LONG, sa, tree_struct);
        tree_struct = core::ptr::null_mut();
    }

    SysFreeString(tree_struct);
    SafeArrayDestroy(sa);
    return hr;
}
unsafe extern "system" fn uia_tree_walker_GetParentElementBuildCache(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, cache_req: *mut IUIAutomationCacheRequest, parent: *mut *mut IUIAutomationElement) -> HRESULT {
    return uia_tree_walker_navigate(iface, cache_req, elem, NavigateDirection_Parent as i32, parent);
}

unsafe extern "system" fn uia_tree_walker_GetFirstChildElementBuildCache(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, cache_req: *mut IUIAutomationCacheRequest, first: *mut *mut IUIAutomationElement) -> HRESULT {
    return uia_tree_walker_navigate(iface, cache_req, elem, NavigateDirection_FirstChild as ::core::ffi::c_int, first);
}
unsafe extern "system" fn uia_tree_walker_GetLastChildElementBuildCache(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, cache_req: *mut IUIAutomationCacheRequest, last: *mut *mut IUIAutomationElement) -> HRESULT {
    return uia_tree_walker_navigate(iface, cache_req, elem, NavigateDirection_LastChild as core::ffi::c_int, last);
}
unsafe extern "system" fn uia_tree_walker_GetNextSiblingElementBuildCache(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, cache_req: *mut IUIAutomationCacheRequest, next: *mut *mut IUIAutomationElement) -> HRESULT {
    return uia_tree_walker_navigate(iface, cache_req, elem, NavigateDirection_NextSibling as i32, next);
}

unsafe extern "system" fn uia_tree_walker_GetPreviousSiblingElementBuildCache(iface: *mut IUIAutomationTreeWalker, elem: *mut IUIAutomationElement, cache_req: *mut IUIAutomationCacheRequest, prev: *mut *mut IUIAutomationElement) -> HRESULT {
    return uia_tree_walker_navigate(iface, cache_req, elem, NavigateDirection_PreviousSibling as i32, prev);
}
unsafe extern "system" fn uia_tree_walker_NormalizeElementBuildCache(
    iface: *mut IUIAutomationTreeWalker,
    elem: *mut IUIAutomationElement,
    cache_req: *mut IUIAutomationCacheRequest,
    normalized: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, elem, cache_req, normalized);
    E_NOTIMPL
}
unsafe extern "system" fn uia_tree_walker_get_Condition(
    iface: *mut IUIAutomationTreeWalker,
    condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    let tree_walker: *mut uia_tree_walker = impl_from_IUIAutomationTreeWalker(iface);

    if condition.is_null() {
        return E_POINTER;
    }

    IUIAutomationCondition_AddRef((*tree_walker).nav_cond);
    *condition = (*tree_walker).nav_cond;

    return S_OK;
}

unsafe extern "C" fn create_uia_tree_walker(
    out_tree_walker: *mut *mut IUIAutomationTreeWalker,
    nav_cond: *mut IUIAutomationCondition,
) -> HRESULT {
    let mut tree_walker: *mut uia_tree_walker = core::ptr::null_mut();
    let mut cond_struct: *mut UiaCondition = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out_tree_walker.is_null() {
        return E_POINTER;
    }

    *out_tree_walker = core::ptr::null_mut();
    hr = get_uia_condition_struct_from_iface(nav_cond, &mut cond_struct);
    if hr < 0 {
        return hr;
    }

    tree_walker = calloc(1, core::mem::size_of::<uia_tree_walker>()) as *mut uia_tree_walker;
    if tree_walker.is_null() {
        return E_OUTOFMEMORY;
    }

    (*tree_walker).IUIAutomationTreeWalker_iface.lpVtbl = core::ptr::addr_of!(uia_tree_walker_vtbl);
    (*tree_walker).ref_ = 1;
    (*tree_walker).nav_cond = nav_cond;
    IUIAutomationCondition_AddRef(nav_cond);
    (*tree_walker).cond_struct = cond_struct;

    hr = create_uia_cache_request_iface(core::ptr::addr_of_mut!((*tree_walker).default_cache_req));
    if hr < 0 {
        IUIAutomationTreeWalker_Release(core::ptr::addr_of_mut!((*tree_walker).IUIAutomationTreeWalker_iface));
        return hr;
    }

    *out_tree_walker = core::ptr::addr_of_mut!((*tree_walker).IUIAutomationTreeWalker_iface);
    S_OK
}

unsafe extern "C" fn impl_from_IUIAutomation6(iface: *mut IUIAutomation6) -> *mut uia_iface {
    return CONTAINING_RECORD!(iface, uia_iface, IUIAutomation6_iface);
}

unsafe extern "system" fn uia_iface_QueryInterface(iface: *mut IUIAutomation6, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let uia_iface: *mut uia_iface = impl_from_IUIAutomation6(iface);

    *ppv = core::ptr::null_mut();
    if ((IsEqualIID!(riid, &raw const IID_IUIAutomation)) != 0) || ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0) {
        *ppv = iface as *mut core::ffi::c_void;
    } else if (*uia_iface).is_cui8 != 0
        && (((IsEqualIID!(riid, &raw const IID_IUIAutomation2)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IUIAutomation3)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IUIAutomation4)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IUIAutomation5)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IUIAutomation6)) != 0))
    {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUIAutomation6_AddRef(iface);
    S_OK
}
unsafe extern "system" fn uia_iface_AddRef(iface: *mut IUIAutomation6) -> ULONG {
    let uia_iface: *mut uia_iface = impl_from_IUIAutomation6(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*uia_iface).ref_) as ULONG;

    ref_
}

unsafe extern "system" fn uia_iface_Release(iface: *mut IUIAutomation6) -> ULONG {
    let uia_iface: *mut uia_iface = impl_from_IUIAutomation6(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*uia_iface).ref_) as ULONG;

    if ref_ == 0 {
        free(uia_iface as *mut ::core::ffi::c_void);
    }
    return ref_;
}
unsafe extern "system" fn uia_iface_CompareElements(
    iface: *mut IUIAutomation6,
    elem1: *mut IUIAutomationElement,
    elem2: *mut IUIAutomationElement,
    r#match: *mut BOOL,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, elem1, elem2, match);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CompareRuntimeIds(
    iface: *mut IUIAutomation6,
    rt_id1: *mut SAFEARRAY,
    rt_id2: *mut SAFEARRAY,
    r#match: *mut BOOL,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, rt_id1, rt_id2, match);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_GetRootElement(iface: *mut IUIAutomation6, root: *mut *mut IUIAutomationElement) -> HRESULT {
    let uia_iface = impl_from_IUIAutomation6(iface);
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if root.is_null() {
        return E_POINTER;
    }

    *root = core::ptr::null_mut();
    hr = UiaGetRootNode(&mut node);
    if ((hr) < 0) {
        return hr;
    }

    return create_uia_element(root, (*uia_iface).is_cui8, node);
}
unsafe extern "system" fn uia_iface_ElementFromHandle(
    iface: *mut IUIAutomation6,
    hwnd: UIA_HWND,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let uia_iface: *mut uia_iface = impl_from_IUIAutomation6(iface);
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = UiaNodeFromHandle(hwnd as HWND, &mut node);
    if ((hr) < 0) {
        return hr;
    }

    create_uia_element(out_elem, (*uia_iface).is_cui8, node)
}
unsafe extern "system" fn uia_iface_ElementFromPoint(iface: *mut IUIAutomation6, mut pt: POINT, out_elem: *mut *mut IUIAutomationElement) -> HRESULT {
    WINE_FIXME!("%p, %s, %p: stub\n", iface, wine_dbgstr_point(&raw mut pt), out_elem);
    return E_NOTIMPL;
}

unsafe extern "C" fn uia_get_focused_element(
    iface: *mut IUIAutomation6,
    cache_req: *mut IUIAutomationCacheRequest,
    use_default_cache_req: BOOL,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    let uia_iface: *mut uia_iface = impl_from_IUIAutomation6(iface);
    let mut cache_req = cache_req;
    let mut cache_req_struct: *mut UiaCacheRequest = core::ptr::null_mut();
    let mut tree_struct: BSTR = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out_elem.is_null() {
        return E_POINTER;
    }

    *out_elem = core::ptr::null_mut();
    if use_default_cache_req != 0 {
        hr = create_uia_cache_request_iface(&mut cache_req);
        if hr < 0 {
            return hr;
        }
    }

    hr = get_uia_cache_request_struct_from_iface(cache_req, &mut cache_req_struct);
    if hr < 0 {
        'exit: {
            if use_default_cache_req != 0 {
                IUIAutomationCacheRequest_Release(cache_req);
            }
            return hr;
        }
    }

    hr = UiaNodeFromFocus(cache_req_struct, &mut sa, &mut tree_struct);
    if hr >= 0 {
        if sa.is_null() {
            hr = if use_default_cache_req != 0 {
                (UIA_E_ELEMENTNOTAVAILABLE) as i32
            } else {
                E_FAIL
            };
            SysFreeString(tree_struct);
        } else {
            hr = create_uia_element_from_cache_req(
                out_elem,
                (*uia_iface).is_cui8,
                cache_req_struct,
                0,
                sa,
                tree_struct,
            );
            SafeArrayDestroy(sa);
        }
    }

    if use_default_cache_req != 0 {
        IUIAutomationCacheRequest_Release(cache_req);
    }

    hr
}

unsafe extern "system" fn uia_iface_GetFocusedElement(iface: *mut IUIAutomation6, out_elem: *mut *mut IUIAutomationElement) -> HRESULT {
    return uia_get_focused_element(iface, core::ptr::null_mut(), (TRUE) as BOOL, out_elem);
}
unsafe extern "system" fn uia_iface_GetRootElementBuildCache(
    iface: *mut IUIAutomation6,
    cache_req: *mut IUIAutomationCacheRequest,
    out_root: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, cache_req, out_root);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_ElementFromHandleBuildCache(
    iface: *mut IUIAutomation6,
    hwnd: UIA_HWND,
    cache_req: *mut IUIAutomationCacheRequest,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, hwnd, cache_req, out_elem);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_ElementFromPointBuildCache(
    iface: *mut IUIAutomation6,
    mut pt: POINT,
    cache_req: *mut IUIAutomationCacheRequest,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    WINE_FIXME!("%p, %s, %p, %p: stub\n", iface, wine_dbgstr_point(&raw mut pt), cache_req, out_elem);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_GetFocusedElementBuildCache(
    iface: *mut IUIAutomation6,
    cache_req: *mut IUIAutomationCacheRequest,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    uia_get_focused_element(iface, cache_req, (FALSE) as BOOL, out_elem)
}
unsafe extern "system" fn uia_iface_CreateTreeWalker(iface: *mut IUIAutomation6, cond: *mut IUIAutomationCondition, out_walker: *mut *mut IUIAutomationTreeWalker) -> HRESULT {
    create_uia_tree_walker(out_walker, cond)
}
unsafe extern "system" fn uia_iface_get_ControlViewWalker(
    iface: *mut IUIAutomation6,
    out_walker: *mut *mut IUIAutomationTreeWalker,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_walker);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_ContentViewWalker(
    iface: *mut IUIAutomation6,
    out_walker: *mut *mut IUIAutomationTreeWalker,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_walker);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_RawViewWalker(
    iface: *mut IUIAutomation6,
    out_walker: *mut *mut IUIAutomationTreeWalker,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_walker);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_get_RawViewCondition(
    iface: *mut IUIAutomation6,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    create_uia_bool_condition_iface(out_condition, ConditionType_True)
}
unsafe extern "system" fn uia_iface_get_ControlViewCondition(
    iface: *mut IUIAutomation6,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    create_control_view_condition_iface(out_condition)
}
unsafe extern "system" fn uia_iface_get_ContentViewCondition(
    iface: *mut IUIAutomation6,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_condition);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_CreateCacheRequest(
    iface: *mut IUIAutomation6,
    out_cache_req: *mut *mut IUIAutomationCacheRequest,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = create_uia_cache_request_iface(out_cache_req);
    if hr < 0 {
        return hr;
    }

    hr = IUIAutomationCacheRequest_AddProperty(*out_cache_req, (UIA_RuntimeIdPropertyId) as PROPERTYID);
    if hr < 0 {
        IUIAutomationCacheRequest_Release(*out_cache_req);
        *out_cache_req = core::ptr::null_mut();
    }

    hr
}

unsafe extern "system" fn uia_iface_CreateTrueCondition(
    iface: *mut IUIAutomation6,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    let _ = iface;
    return create_uia_bool_condition_iface(out_condition, ConditionType_True);
}

unsafe extern "system" fn uia_iface_CreateFalseCondition(
    iface: *mut IUIAutomation6,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    create_uia_bool_condition_iface(out_condition, ConditionType_False)
}

unsafe extern "system" fn uia_iface_CreatePropertyCondition(iface: *mut IUIAutomation6, prop_id: PROPERTYID, val: VARIANT, out_condition: *mut *mut IUIAutomationCondition) -> HRESULT {
    return create_uia_property_condition_iface(out_condition, prop_id, val, PropertyConditionFlags_None);
}
unsafe extern "system" fn uia_iface_CreatePropertyConditionEx(
    iface: *mut IUIAutomation6,
    prop_id: PROPERTYID,
    val: VARIANT,
    flags: PropertyConditionFlags,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %d, %s, %#x, %p: stub\n", iface, prop_id, debugstr_variant(&val), flags, out_condition);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CreateAndCondition(
    iface: *mut IUIAutomation6,
    cond1: *mut IUIAutomationCondition,
    cond2: *mut IUIAutomationCondition,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, cond1, cond2, out_condition);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CreateAndConditionFromArray(
    iface: *mut IUIAutomation6,
    conds: *mut SAFEARRAY,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, conds, out_condition);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CreateAndConditionFromNativeArray(
    iface: *mut IUIAutomation6,
    conds: *mut *mut IUIAutomationCondition,
    conds_count: i32,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %p, %d, %p: stub\n", iface, conds, conds_count, out_condition);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_CreateOrCondition(
    iface: *mut IUIAutomation6,
    cond1: *mut IUIAutomationCondition,
    cond2: *mut IUIAutomationCondition,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    let mut cond_arr: [*mut IUIAutomationCondition; 2] = [cond1, cond2];

    return create_uia_or_condition_iface(out_condition, cond_arr.as_mut_ptr(), (ARRAY_SIZE!(cond_arr)) as i32);
}
unsafe extern "system" fn uia_iface_CreateOrConditionFromArray(
    iface: *mut IUIAutomation6,
    conds: *mut SAFEARRAY,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, conds, out_condition);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CreateOrConditionFromNativeArray(
    iface: *mut IUIAutomation6,
    conds: *mut *mut IUIAutomationCondition,
    conds_count: i32,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    // FIXME("%p, %p, %d, %p: stub\n", iface, conds, conds_count, out_condition);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_CreateNotCondition(
    iface: *mut IUIAutomation6,
    cond: *mut IUIAutomationCondition,
    out_condition: *mut *mut IUIAutomationCondition,
) -> HRESULT {
    return create_uia_not_condition_iface(out_condition, cond);
}

unsafe extern "C" fn uia_add_com_event_handler(
    iface: *mut IUIAutomation6,
    event_id: EVENTID,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    cache_req: *mut IUIAutomationCacheRequest,
    handler_riid: *const IID,
    handler_unk: *mut IUnknown,
) -> HRESULT {
    let mut cache_req_struct: *mut UiaCacheRequest = core::ptr::null_mut();
    let mut com_event: *mut uia_com_event = core::ptr::null_mut();
    let mut runtime_id: *mut SAFEARRAY = core::ptr::null_mut();
    let mut element: *mut uia_element = core::ptr::null_mut();
    let mut handler_iface: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut cache_req = cache_req;

    element = impl_from_IUIAutomationElement9(elem as *mut IUIAutomationElement9);
    hr = UiaGetRuntimeId((*element).node, &mut runtime_id);
    if hr < 0 {
        return hr;
    }

    'exit: {
        if cache_req.is_null() {
            hr = create_uia_cache_request_iface(&mut cache_req);
            if hr < 0 {
                break 'exit;
            }
        } else {
            IUIAutomationCacheRequest_AddRef(cache_req);
        }

        hr = get_uia_cache_request_struct_from_iface(cache_req, &mut cache_req_struct);
        if hr < 0 {
            break 'exit;
        }

        com_event = calloc(1, core::mem::size_of::<uia_com_event>()) as *mut uia_com_event;
        if com_event.is_null() {
            hr = E_OUTOFMEMORY;
            break 'exit;
        }

        (*com_event).from_cui8 = (*element).from_cui8;
        list_init(&mut (*com_event).event_handler_map_list_entry);
        uia_hwnd_map_init(&mut (*com_event).focus_hwnd_map);

        hr = IUnknown_QueryInterface(handler_unk, handler_riid, &mut handler_iface as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
        if hr < 0 {
            break 'exit;
        }

        hr = register_interface_in_git(handler_iface, handler_riid, &mut (*com_event).git_cookie);
        IUnknown_Release(handler_iface);
        if hr < 0 {
            break 'exit;
        }

        hr = uia_add_clientside_event(
            (*element).node,
            event_id,
            scope,
            core::ptr::null_mut(),
            0,
            cache_req_struct,
            runtime_id,
            Some(uia_com_event_callback),
            com_event as *mut core::ffi::c_void,
            &mut (*com_event).event,
        );
        if hr < 0 {
            break 'exit;
        }

        if uia_clientside_event_start_event_thread((*com_event).event as *mut uia_event) == 0 {
            WARN!("Failed to start event thread, WinEvents may not be delivered.\n");
        }

        hr = uia_event_handlers_add_handler(handler_unk, runtime_id, event_id, com_event);
    }

    if hr < 0 && !com_event.is_null() {
        uia_event_handler_destroy(com_event);
    }
    if !cache_req.is_null() {
        IUIAutomationCacheRequest_Release(cache_req);
    }
    SafeArrayDestroy(runtime_id);

    hr
}
unsafe extern "system" fn uia_iface_AddAutomationEventHandler(iface: *mut IUIAutomation6, event_id: EVENTID, elem: *mut IUIAutomationElement, scope: TreeScope, cache_req: *mut IUIAutomationCacheRequest, handler: *mut IUIAutomationEventHandler) -> HRESULT {
    let mut handler_unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;

    if elem.is_null() || handler.is_null() {
        return E_POINTER;
    }

    if event_id == (UIA_AutomationFocusChangedEventId as EVENTID) {
        return E_INVALIDARG;
    }

    hr = IUIAutomationEventHandler_QueryInterface(handler, &raw const IID_IUnknown, &raw mut handler_unk as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = uia_add_com_event_handler(iface, event_id, elem, scope, cache_req, &raw const IID_IUIAutomationEventHandler, handler_unk);
    IUnknown_Release(handler_unk);

    return hr;
}

unsafe extern "C" fn uia_remove_com_event_handler(
    mut event_id: EVENTID,
    mut elem: *mut IUIAutomationElement,
    mut handler_unk: *mut IUnknown,
) -> HRESULT {
    let mut element: *mut uia_element = ::core::ptr::null_mut::<uia_element>();
    let mut runtime_id: *mut SAFEARRAY = ::core::ptr::null_mut::<SAFEARRAY>();
    let mut hr: HRESULT = 0;
    element = impl_from_IUIAutomationElement9(elem as *mut IUIAutomationElement9);
    hr = UiaGetRuntimeId((*element).node, &raw mut runtime_id);
    if hr < 0 || runtime_id.is_null() {
        return hr;
    }
    uia_event_handlers_remove_handlers(handler_unk, runtime_id, event_id as ::core::ffi::c_int);
    SafeArrayDestroy(runtime_id);
    return S_OK;
}
unsafe extern "system" fn uia_iface_RemoveAutomationEventHandler(
    iface: *mut IUIAutomation6,
    event_id: EVENTID,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationEventHandler,
) -> HRESULT {
    let mut handler_unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT;

    if elem.is_null() || handler.is_null() {
        return S_OK;
    }

    hr = IUIAutomationEventHandler_QueryInterface(handler, &raw const IID_IUnknown, &raw mut handler_unk as *mut *mut core::ffi::c_void);
    if ((hr) < 0) {
        return hr;
    }

    hr = uia_remove_com_event_handler(event_id, elem, handler_unk);
    IUnknown_Release(handler_unk);

    return hr;
}
unsafe extern "system" fn uia_iface_AddPropertyChangedEventHandlerNativeArray(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationPropertyChangedEventHandler,
    props: *mut PROPERTYID,
    props_count: i32,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %p, %p, %p, %d: stub\n", iface, elem, scope, cache_req, handler, props, props_count);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddPropertyChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationPropertyChangedEventHandler,
    props: *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %p, %p, %p: stub\n", iface, elem, scope, cache_req, handler, props);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemovePropertyChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationPropertyChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddStructureChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationStructureChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %p, %p: stub\n", iface, elem, scope, cache_req, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemoveStructureChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationStructureChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler);
    E_NOTIMPL
}

unsafe extern "system" fn uia_iface_AddFocusChangedEventHandler(
    iface: *mut IUIAutomation6,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationFocusChangedEventHandler,
) -> HRESULT {
    let mut elem: *mut IUIAutomationElement = core::ptr::null_mut();
    let mut handler_unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if handler.is_null() {
        return E_POINTER;
    }

    hr = IUIAutomationFocusChangedEventHandler_QueryInterface(handler, &IID_IUnknown, &mut handler_unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if ((hr) < 0) {
        return hr;
    }

    hr = IUIAutomation6_GetRootElement(iface, &mut elem);
    if ((hr) < 0) {
        IUnknown_Release(handler_unk);
        return hr;
    }

    hr = uia_add_com_event_handler(
        iface,
        (UIA_AutomationFocusChangedEventId) as EVENTID,
        elem,
        TreeScope_Subtree,
        cache_req,
        &IID_IUIAutomationFocusChangedEventHandler,
        handler_unk,
    );
    IUIAutomationElement_Release(elem);
    IUnknown_Release(handler_unk);

    hr
}

unsafe extern "system" fn uia_iface_RemoveFocusChangedEventHandler(
    iface: *mut IUIAutomation6,
    handler: *mut IUIAutomationFocusChangedEventHandler,
) -> HRESULT {
    let mut elem: *mut IUIAutomationElement = core::ptr::null_mut();
    let mut handler_unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUIAutomationFocusChangedEventHandler_QueryInterface(handler, &raw const IID_IUnknown, &raw mut handler_unk as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = IUIAutomation6_GetRootElement(iface, &raw mut elem);
    if hr < 0 {
        IUnknown_Release(handler_unk);
        return hr;
    }

    hr = uia_remove_com_event_handler((UIA_AutomationFocusChangedEventId) as EVENTID, elem, handler_unk);
    IUIAutomationElement_Release(elem);
    IUnknown_Release(handler_unk);

    hr
}

unsafe extern "system" fn uia_iface_RemoveAllEventHandlers(iface: *mut IUIAutomation6) -> HRESULT {
    let mut entry: *mut uia_event_handler_map_entry = core::ptr::null_mut();
    let mut cursor: *mut uia_event_handler_map_entry = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
    if com_event_handlers.handler_count == 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
        return S_OK;
    }

    entry = (rb_postorder_head(com_event_handlers.handler_map.root) as *mut u8)
        .offset(-(0isize)) as *mut uia_event_handler_map_entry;
    while entry != (core::ptr::null_mut::<u8>().offset(-(0isize)) as *mut uia_event_handler_map_entry)
        && {
            cursor = (rb_postorder_next(core::ptr::addr_of_mut!((*entry).entry)) as *mut u8)
                .offset(-(0isize)) as *mut uia_event_handler_map_entry;
            !cursor.is_null() || true
        }
    {
        uia_event_handler_map_entry_destroy(entry);
        entry = cursor;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(com_event_handlers_cs));
    S_OK
}
unsafe extern "system" fn uia_iface_IntNativeArrayToSafeArray(
    iface: *mut IUIAutomation6,
    arr: *mut ::core::ffi::c_int,
    arr_count: ::core::ffi::c_int,
    out_sa: *mut *mut SAFEARRAY,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut sa: *mut SAFEARRAY;
    let mut sa_arr: *mut ::core::ffi::c_int = core::mem::zeroed();

    if out_sa.is_null() || arr.is_null() || arr_count == 0 {
        return E_INVALIDARG;
    }

    *out_sa = core::ptr::null_mut();
    sa = SafeArrayCreateVector((VT_I4) as u16, 0, arr_count as ULONG);
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }

    // C: `goto exit` on a failed SafeArrayAccessData skips the copy.
    'exit: {
        hr = SafeArrayAccessData(sa, &raw mut sa_arr as *mut *mut ::core::ffi::c_void);
        if hr < 0 {
            break 'exit;
        }

        memcpy(
            sa_arr as *mut ::core::ffi::c_void,
            arr as *const ::core::ffi::c_void,
            (core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(arr_count as usize),
        );
        hr = SafeArrayUnaccessData(sa);
        if hr >= 0 {
            *out_sa = sa;
        }
    }

    if hr < 0 {
        SafeArrayDestroy(sa);
    }

    hr
}
unsafe extern "system" fn uia_iface_IntSafeArrayToNativeArray(iface: *mut IUIAutomation6, sa: *mut SAFEARRAY, out_arr: *mut *mut i32, out_arr_count: *mut i32) -> HRESULT {
    let mut lbound: LONG = core::mem::zeroed();
    let mut elems: LONG = core::mem::zeroed();
    let mut arr: *mut i32;
    let mut sa_arr: *mut i32 = core::mem::zeroed();
    let mut vt: VARTYPE = core::mem::zeroed();
    let mut hr: HRESULT;

    if sa.is_null() || out_arr.is_null() || out_arr_count.is_null() {
        return E_INVALIDARG;
    }

    *out_arr = core::ptr::null_mut();
    hr = SafeArrayGetVartype(sa, core::ptr::addr_of_mut!(vt));
    if hr < 0 {
        return hr;
    }

    if (vt) as u32 != VT_I4 {
        return E_INVALIDARG;
    }

    hr = get_safearray_bounds(sa, core::ptr::addr_of_mut!(lbound), core::ptr::addr_of_mut!(elems));
    if hr < 0 {
        return hr;
    }

    arr = CoTaskMemAlloc((elems as usize * core::mem::size_of::<i32>()) as SIZE_T) as *mut i32;
    if arr.is_null() {
        return E_OUTOFMEMORY;
    }

    // C: each `goto exit` skips the rest of the copy-out.
    'exit: {
        hr = SafeArrayAccessData(sa, core::ptr::addr_of_mut!(sa_arr) as *mut *mut core::ffi::c_void);
        if hr < 0 {
            break 'exit;
        }

        memcpy(arr as *mut core::ffi::c_void, sa_arr as *const core::ffi::c_void, core::mem::size_of::<i32>() * elems as usize);
        hr = SafeArrayUnaccessData(sa);
        if hr < 0 {
            break 'exit;
        }

        *out_arr = arr;
        *out_arr_count = elems;
    }

    if hr < 0 {
        CoTaskMemFree(arr as *mut core::ffi::c_void);
    }

    hr
}
unsafe extern "system" fn uia_iface_RectToVariant(
    iface: *mut IUIAutomation6,
    rect: RECT,
    out_var: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %s, %p: stub\n", iface, wine_dbgstr_rect(&rect), out_var);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_VariantToRect(
    iface: *mut IUIAutomation6,
    var: VARIANT,
    out_rect: *mut RECT,
) -> HRESULT {
    // FIXME("%p, %s, %p: stub\n", iface, debugstr_variant(&var), out_rect);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_SafeArrayToRectNativeArray(
    iface: *mut IUIAutomation6,
    sa: *mut SAFEARRAY,
    out_rect_arr: *mut *mut RECT,
    out_rect_arr_count: *mut i32,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, sa, out_rect_arr, out_rect_arr_count);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CreateProxyFactoryEntry(
    iface: *mut IUIAutomation6,
    factory: *mut IUIAutomationProxyFactory,
    out_entry: *mut *mut IUIAutomationProxyFactoryEntry,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, factory, out_entry);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_ProxyFactoryMapping(
    iface: *mut IUIAutomation6,
    out_factory_map: *mut *mut IUIAutomationProxyFactoryMapping,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_factory_map);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_GetPropertyProgrammaticName(
    iface: *mut IUIAutomation6,
    prop_id: PROPERTYID,
    out_name: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %d, %p: stub\n", iface, prop_id, out_name);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_GetPatternProgrammaticName(
    iface: *mut IUIAutomation6,
    pattern_id: PATTERNID,
    out_name: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %d, %p: stub\n", iface, pattern_id, out_name);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_PollForPotentialSupportedPatterns(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    out_pattern_ids: *mut *mut SAFEARRAY,
    out_pattern_names: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, elem, out_pattern_ids, out_pattern_names);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_PollForPotentialSupportedProperties(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    out_prop_ids: *mut *mut SAFEARRAY,
    out_prop_names: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, elem, out_prop_ids, out_prop_names);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CheckNotSupported(iface: *mut IUIAutomation6, mut in_val: VARIANT, match_: *mut BOOL) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    *match_ = (FALSE as i32);
    UiaGetReservedNotSupportedValue(&raw mut unk);
    if (V_VT!(&raw mut in_val)) as u32 == VT_UNKNOWN && (V_UNKNOWN!(&raw mut in_val) == unk) {
        *match_ = (TRUE as i32);
    }

    S_OK
}

unsafe extern "system" fn uia_iface_get_ReservedNotSupportedValue(iface: *mut IUIAutomation6, out_unk: *mut *mut IUnknown) -> HRESULT {
    let _ = iface;
    return UiaGetReservedNotSupportedValue(out_unk);
}

unsafe extern "system" fn uia_iface_get_ReservedMixedAttributeValue(
    iface: *mut IUIAutomation6,
    out_unk: *mut *mut IUnknown,
) -> HRESULT {
    let _ = iface;
    return UiaGetReservedMixedAttributeValue(out_unk);
}
unsafe extern "system" fn uia_iface_ElementFromIAccessible(
    iface: *mut IUIAutomation6,
    acc: *mut IAccessible,
    cid: i32,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p, %p, %d, %p: stub\n", iface, acc, cid, out_elem);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_ElementFromIAccessibleBuildCache(
    iface: *mut IUIAutomation6,
    acc: *mut IAccessible,
    cid: i32,
    cache_req: *mut IUIAutomationCacheRequest,
    out_elem: *mut *mut IUIAutomationElement,
) -> HRESULT {
    // FIXME("%p, %p, %d, %p, %p: stub\n", iface, acc, cid, cache_req, out_elem);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_AutoSetFocus(
    iface: *mut IUIAutomation6,
    out_auto_set_focus: *mut BOOL,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_auto_set_focus);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_put_AutoSetFocus(
    iface: *mut IUIAutomation6,
    auto_set_focus: BOOL,
) -> HRESULT {
    // FIXME("%p, %d: stub\n", iface, auto_set_focus);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_ConnectionTimeout(
    iface: *mut IUIAutomation6,
    out_timeout: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_timeout);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_put_ConnectionTimeout(
    iface: *mut IUIAutomation6,
    timeout: DWORD,
) -> HRESULT {
    // FIXME("%p, %ld: stub\n", iface, timeout);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_TransactionTimeout(
    iface: *mut IUIAutomation6,
    out_timeout: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_timeout);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_put_TransactionTimeout(
    iface: *mut IUIAutomation6,
    timeout: DWORD,
) -> HRESULT {
    // FIXME("%p, %ld: stub\n", iface, timeout);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddTextEditTextChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    change_type: TextEditChangeType,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationTextEditTextChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %d, %p, %p: stub\n", iface, elem, scope, change_type, cache_req, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemoveTextEditTextChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationTextEditTextChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddChangesEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    change_types: *mut i32,
    change_types_count: i32,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationChangesEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %p, %d, %p, %p: stub\n", iface, elem, scope, change_types, change_types_count, cache_req, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemoveChangesEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationChangesEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddNotificationEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationNotificationEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %p, %p: stub\n", iface, elem, scope, cache_req, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemoveNotificationEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationNotificationEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_CreateEventHandlerGroup(
    iface: *mut IUIAutomation6,
    out_handler_group: *mut *mut IUIAutomationEventHandlerGroup,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_handler_group);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddEventHandlerGroup(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler_group: *mut IUIAutomationEventHandlerGroup,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler_group);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemoveEventHandlerGroup(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler_group: *mut IUIAutomationEventHandlerGroup,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, elem, handler_group);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_ConnectionRecoveryBehavior(
    iface: *mut IUIAutomation6,
    out_conn_recovery_opts: *mut ConnectionRecoveryBehaviorOptions,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_conn_recovery_opts);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_put_ConnectionRecoveryBehavior(
    iface: *mut IUIAutomation6,
    conn_recovery_opts: ConnectionRecoveryBehaviorOptions,
) -> HRESULT {
    // FIXME("%p, %#x: stub\n", iface, conn_recovery_opts);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_get_CoalesceEvents(
    iface: *mut IUIAutomation6,
    out_coalesce_events_opts: *mut CoalesceEventsOptions,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, out_coalesce_events_opts);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_put_CoalesceEvents(
    iface: *mut IUIAutomation6,
    coalesce_events_opts: CoalesceEventsOptions,
) -> HRESULT {
    // FIXME("%p, %#x: stub\n", iface, coalesce_events_opts);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_AddActiveTextPositionChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    scope: TreeScope,
    cache_req: *mut IUIAutomationCacheRequest,
    handler: *mut IUIAutomationActiveTextPositionChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %#x, %p, %p: stub\n", iface, elem, scope, cache_req, handler);
    E_NOTIMPL
}
unsafe extern "system" fn uia_iface_RemoveActiveTextPositionChangedEventHandler(
    iface: *mut IUIAutomation6,
    elem: *mut IUIAutomationElement,
    handler: *mut IUIAutomationActiveTextPositionChangedEventHandler,
) -> HRESULT {
    // FIXME("%p, %p, %p\n", iface, elem, handler);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_uia_iface(iface: *mut *mut IUnknown, is_cui8: BOOL) -> HRESULT {
    let uia: *mut uia_iface = calloc(
        1 as size_t,
        ::core::mem::size_of::<uia_iface>() as size_t,
    ) as *mut uia_iface;
    if uia.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uia).IUIAutomation6_iface.lpVtbl = &raw const uia_iface_vtbl;
    (*uia).is_cui8 = is_cui8;
    (*uia).ref_ = 1 as LONG;

    *iface = &raw mut (*uia).IUIAutomation6_iface as *mut IUnknown;
    return S_OK;
}

// COM vtable tables — generated from uia_com_client.c by vtbl_gen.py
/// uia_com_client.c:147 `static const IUIAutomationOrConditionVtbl uia_or_condition_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_or_condition_vtbl: IUIAutomationOrConditionVtbl = IUIAutomationOrConditionVtbl {
    QueryInterface: Some(uia_or_condition_QueryInterface),
    AddRef: Some(uia_or_condition_AddRef),
    Release: Some(uia_or_condition_Release),
    get_ChildCount: Some(uia_or_condition_get_ChildCount),
    GetChildrenAsNativeArray: Some(uia_or_condition_GetChildrenAsNativeArray),
    GetChildren: Some(uia_or_condition_GetChildren),
};

/// uia_com_client.c:277 `static const IUIAutomationNotConditionVtbl uia_not_condition_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_not_condition_vtbl: IUIAutomationNotConditionVtbl = IUIAutomationNotConditionVtbl {
    QueryInterface: Some(uia_not_condition_QueryInterface),
    AddRef: Some(uia_not_condition_AddRef),
    Release: Some(uia_not_condition_Release),
    GetChild: Some(uia_not_condition_GetChild),
};

/// uia_com_client.c:409 `static const IUIAutomationPropertyConditionVtbl uia_property_condition_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_property_condition_vtbl: IUIAutomationPropertyConditionVtbl = IUIAutomationPropertyConditionVtbl {
    QueryInterface: Some(uia_property_condition_QueryInterface),
    AddRef: Some(uia_property_condition_AddRef),
    Release: Some(uia_property_condition_Release),
    get_PropertyId: Some(uia_property_condition_get_PropertyId),
    get_PropertyValue: Some(uia_property_condition_get_PropertyValue),
    get_PropertyConditionFlags: Some(uia_property_condition_get_PropertyConditionFlags),
};

/// uia_com_client.c:529 `static const IUIAutomationBoolConditionVtbl uia_bool_condition_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_bool_condition_vtbl: IUIAutomationBoolConditionVtbl = IUIAutomationBoolConditionVtbl {
    QueryInterface: Some(uia_bool_condition_QueryInterface),
    AddRef: Some(uia_bool_condition_AddRef),
    Release: Some(uia_bool_condition_Release),
    get_BooleanValue: Some(uia_bool_condition_get_BooleanValue),
};

/// uia_com_client.c:835 `static const IUIAutomationCacheRequestVtbl uia_cache_request_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_cache_request_vtbl: IUIAutomationCacheRequestVtbl = IUIAutomationCacheRequestVtbl {
    QueryInterface: Some(uia_cache_request_QueryInterface),
    AddRef: Some(uia_cache_request_AddRef),
    Release: Some(uia_cache_request_Release),
    AddProperty: Some(uia_cache_request_AddProperty),
    AddPattern: Some(uia_cache_request_AddPattern),
    Clone: Some(uia_cache_request_Clone),
    get_TreeScope: Some(uia_cache_request_get_TreeScope),
    put_TreeScope: Some(uia_cache_request_put_TreeScope),
    get_TreeFilter: Some(uia_cache_request_get_TreeFilter),
    put_TreeFilter: Some(uia_cache_request_put_TreeFilter),
    get_AutomationElementMode: Some(uia_cache_request_get_AutomationElementMode),
    put_AutomationElementMode: Some(uia_cache_request_put_AutomationElementMode),
};

/// uia_com_client.c:1582 `static const IUIAutomationElementArrayVtbl uia_element_array_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_element_array_vtbl: IUIAutomationElementArrayVtbl = IUIAutomationElementArrayVtbl {
    QueryInterface: Some(uia_element_array_QueryInterface),
    AddRef: Some(uia_element_array_AddRef),
    Release: Some(uia_element_array_Release),
    get_Length: Some(uia_element_array_get_Length),
    GetElement: Some(uia_element_array_GetElement),
};

/// uia_com_client.c:2892 `static const IUIAutomationElement9Vtbl uia_element_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_element_vtbl: IUIAutomationElement9Vtbl = IUIAutomationElement9Vtbl {
    QueryInterface: Some(uia_element_QueryInterface),
    AddRef: Some(uia_element_AddRef),
    Release: Some(uia_element_Release),
    SetFocus: Some(uia_element_SetFocus),
    GetRuntimeId: Some(uia_element_GetRuntimeId),
    FindFirst: Some(uia_element_FindFirst),
    FindAll: Some(uia_element_FindAll),
    FindFirstBuildCache: Some(uia_element_FindFirstBuildCache),
    FindAllBuildCache: Some(uia_element_FindAllBuildCache),
    BuildUpdatedCache: Some(uia_element_BuildUpdatedCache),
    GetCurrentPropertyValue: Some(uia_element_GetCurrentPropertyValue),
    GetCurrentPropertyValueEx: Some(uia_element_GetCurrentPropertyValueEx),
    GetCachedPropertyValue: Some(uia_element_GetCachedPropertyValue),
    GetCachedPropertyValueEx: Some(uia_element_GetCachedPropertyValueEx),
    GetCurrentPatternAs: Some(uia_element_GetCurrentPatternAs),
    GetCachedPatternAs: Some(uia_element_GetCachedPatternAs),
    GetCurrentPattern: Some(uia_element_GetCurrentPattern),
    GetCachedPattern: Some(uia_element_GetCachedPattern),
    GetCachedParent: Some(uia_element_GetCachedParent),
    GetCachedChildren: Some(uia_element_GetCachedChildren),
    get_CurrentProcessId: Some(uia_element_get_CurrentProcessId),
    get_CurrentControlType: Some(uia_element_get_CurrentControlType),
    get_CurrentLocalizedControlType: Some(uia_element_get_CurrentLocalizedControlType),
    get_CurrentName: Some(uia_element_get_CurrentName),
    get_CurrentAcceleratorKey: Some(uia_element_get_CurrentAcceleratorKey),
    get_CurrentAccessKey: Some(uia_element_get_CurrentAccessKey),
    get_CurrentHasKeyboardFocus: Some(uia_element_get_CurrentHasKeyboardFocus),
    get_CurrentIsKeyboardFocusable: Some(uia_element_get_CurrentIsKeyboardFocusable),
    get_CurrentIsEnabled: Some(uia_element_get_CurrentIsEnabled),
    get_CurrentAutomationId: Some(uia_element_get_CurrentAutomationId),
    get_CurrentClassName: Some(uia_element_get_CurrentClassName),
    get_CurrentHelpText: Some(uia_element_get_CurrentHelpText),
    get_CurrentCulture: Some(uia_element_get_CurrentCulture),
    get_CurrentIsControlElement: Some(uia_element_get_CurrentIsControlElement),
    get_CurrentIsContentElement: Some(uia_element_get_CurrentIsContentElement),
    get_CurrentIsPassword: Some(uia_element_get_CurrentIsPassword),
    get_CurrentNativeWindowHandle: Some(uia_element_get_CurrentNativeWindowHandle),
    get_CurrentItemType: Some(uia_element_get_CurrentItemType),
    get_CurrentIsOffscreen: Some(uia_element_get_CurrentIsOffscreen),
    get_CurrentOrientation: Some(uia_element_get_CurrentOrientation),
    get_CurrentFrameworkId: Some(uia_element_get_CurrentFrameworkId),
    get_CurrentIsRequiredForForm: Some(uia_element_get_CurrentIsRequiredForForm),
    get_CurrentItemStatus: Some(uia_element_get_CurrentItemStatus),
    get_CurrentBoundingRectangle: Some(uia_element_get_CurrentBoundingRectangle),
    get_CurrentLabeledBy: Some(uia_element_get_CurrentLabeledBy),
    get_CurrentAriaRole: Some(uia_element_get_CurrentAriaRole),
    get_CurrentAriaProperties: Some(uia_element_get_CurrentAriaProperties),
    get_CurrentIsDataValidForForm: Some(uia_element_get_CurrentIsDataValidForForm),
    get_CurrentControllerFor: Some(uia_element_get_CurrentControllerFor),
    get_CurrentDescribedBy: Some(uia_element_get_CurrentDescribedBy),
    get_CurrentFlowsTo: Some(uia_element_get_CurrentFlowsTo),
    get_CurrentProviderDescription: Some(uia_element_get_CurrentProviderDescription),
    get_CachedProcessId: Some(uia_element_get_CachedProcessId),
    get_CachedControlType: Some(uia_element_get_CachedControlType),
    get_CachedLocalizedControlType: Some(uia_element_get_CachedLocalizedControlType),
    get_CachedName: Some(uia_element_get_CachedName),
    get_CachedAcceleratorKey: Some(uia_element_get_CachedAcceleratorKey),
    get_CachedAccessKey: Some(uia_element_get_CachedAccessKey),
    get_CachedHasKeyboardFocus: Some(uia_element_get_CachedHasKeyboardFocus),
    get_CachedIsKeyboardFocusable: Some(uia_element_get_CachedIsKeyboardFocusable),
    get_CachedIsEnabled: Some(uia_element_get_CachedIsEnabled),
    get_CachedAutomationId: Some(uia_element_get_CachedAutomationId),
    get_CachedClassName: Some(uia_element_get_CachedClassName),
    get_CachedHelpText: Some(uia_element_get_CachedHelpText),
    get_CachedCulture: Some(uia_element_get_CachedCulture),
    get_CachedIsControlElement: Some(uia_element_get_CachedIsControlElement),
    get_CachedIsContentElement: Some(uia_element_get_CachedIsContentElement),
    get_CachedIsPassword: Some(uia_element_get_CachedIsPassword),
    get_CachedNativeWindowHandle: Some(uia_element_get_CachedNativeWindowHandle),
    get_CachedItemType: Some(uia_element_get_CachedItemType),
    get_CachedIsOffscreen: Some(uia_element_get_CachedIsOffscreen),
    get_CachedOrientation: Some(uia_element_get_CachedOrientation),
    get_CachedFrameworkId: Some(uia_element_get_CachedFrameworkId),
    get_CachedIsRequiredForForm: Some(uia_element_get_CachedIsRequiredForForm),
    get_CachedItemStatus: Some(uia_element_get_CachedItemStatus),
    get_CachedBoundingRectangle: Some(uia_element_get_CachedBoundingRectangle),
    get_CachedLabeledBy: Some(uia_element_get_CachedLabeledBy),
    get_CachedAriaRole: Some(uia_element_get_CachedAriaRole),
    get_CachedAriaProperties: Some(uia_element_get_CachedAriaProperties),
    get_CachedIsDataValidForForm: Some(uia_element_get_CachedIsDataValidForForm),
    get_CachedControllerFor: Some(uia_element_get_CachedControllerFor),
    get_CachedDescribedBy: Some(uia_element_get_CachedDescribedBy),
    get_CachedFlowsTo: Some(uia_element_get_CachedFlowsTo),
    get_CachedProviderDescription: Some(uia_element_get_CachedProviderDescription),
    GetClickablePoint: Some(uia_element_GetClickablePoint),
    get_CurrentOptimizeForVisualContent: Some(uia_element_get_CurrentOptimizeForVisualContent),
    get_CachedOptimizeForVisualContent: Some(uia_element_get_CachedOptimizeForVisualContent),
    get_CurrentLiveSetting: Some(uia_element_get_CurrentLiveSetting),
    get_CachedLiveSetting: Some(uia_element_get_CachedLiveSetting),
    get_CurrentFlowsFrom: Some(uia_element_get_CurrentFlowsFrom),
    get_CachedFlowsFrom: Some(uia_element_get_CachedFlowsFrom),
    ShowContextMenu: Some(uia_element_ShowContextMenu),
    get_CurrentIsPeripheral: Some(uia_element_get_CurrentIsPeripheral),
    get_CachedIsPeripheral: Some(uia_element_get_CachedIsPeripheral),
    get_CurrentPositionInSet: Some(uia_element_get_CurrentPositionInSet),
    get_CurrentSizeOfSet: Some(uia_element_get_CurrentSizeOfSet),
    get_CurrentLevel: Some(uia_element_get_CurrentLevel),
    get_CurrentAnnotationTypes: Some(uia_element_get_CurrentAnnotationTypes),
    get_CurrentAnnotationObjects: Some(uia_element_get_CurrentAnnotationObjects),
    get_CachedPositionInSet: Some(uia_element_get_CachedPositionInSet),
    get_CachedSizeOfSet: Some(uia_element_get_CachedSizeOfSet),
    get_CachedLevel: Some(uia_element_get_CachedLevel),
    get_CachedAnnotationTypes: Some(uia_element_get_CachedAnnotationTypes),
    get_CachedAnnotationObjects: Some(uia_element_get_CachedAnnotationObjects),
    get_CurrentLandmarkType: Some(uia_element_get_CurrentLandmarkType),
    get_CurrentLocalizedLandmarkType: Some(uia_element_get_CurrentLocalizedLandmarkType),
    get_CachedLandmarkType: Some(uia_element_get_CachedLandmarkType),
    get_CachedLocalizedLandmarkType: Some(uia_element_get_CachedLocalizedLandmarkType),
    get_CurrentFullDescription: Some(uia_element_get_CurrentFullDescription),
    get_CachedFullDescription: Some(uia_element_get_CachedFullDescription),
    FindFirstWithOptions: Some(uia_element_FindFirstWithOptions),
    FindAllWithOptions: Some(uia_element_FindAllWithOptions),
    FindFirstWithOptionsBuildCache: Some(uia_element_FindFirstWithOptionsBuildCache),
    FindAllWithOptionsBuildCache: Some(uia_element_FindAllWithOptionsBuildCache),
    GetCurrentMetadataValue: Some(uia_element_GetCurrentMetadataValue),
    get_CurrentHeadingLevel: Some(uia_element_get_CurrentHeadingLevel),
    get_CachedHeadingLevel: Some(uia_element_get_CachedHeadingLevel),
    get_CurrentIsDialog: Some(uia_element_get_CurrentIsDialog),
    get_CachedIsDialog: Some(uia_element_get_CachedIsDialog),
};

/// uia_com_client.c:3339 `static const IUIAutomationTreeWalkerVtbl uia_tree_walker_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_tree_walker_vtbl: IUIAutomationTreeWalkerVtbl = IUIAutomationTreeWalkerVtbl {
    QueryInterface: Some(uia_tree_walker_QueryInterface),
    AddRef: Some(uia_tree_walker_AddRef),
    Release: Some(uia_tree_walker_Release),
    GetParentElement: Some(uia_tree_walker_GetParentElement),
    GetFirstChildElement: Some(uia_tree_walker_GetFirstChildElement),
    GetLastChildElement: Some(uia_tree_walker_GetLastChildElement),
    GetNextSiblingElement: Some(uia_tree_walker_GetNextSiblingElement),
    GetPreviousSiblingElement: Some(uia_tree_walker_GetPreviousSiblingElement),
    NormalizeElement: Some(uia_tree_walker_NormalizeElement),
    GetParentElementBuildCache: Some(uia_tree_walker_GetParentElementBuildCache),
    GetFirstChildElementBuildCache: Some(uia_tree_walker_GetFirstChildElementBuildCache),
    GetLastChildElementBuildCache: Some(uia_tree_walker_GetLastChildElementBuildCache),
    GetNextSiblingElementBuildCache: Some(uia_tree_walker_GetNextSiblingElementBuildCache),
    GetPreviousSiblingElementBuildCache: Some(uia_tree_walker_GetPreviousSiblingElementBuildCache),
    NormalizeElementBuildCache: Some(uia_tree_walker_NormalizeElementBuildCache),
    get_Condition: Some(uia_tree_walker_get_Condition),
};

/// uia_com_client.c:4314 `static const IUIAutomation6Vtbl uia_iface_vtbl`  (slot order: rust:types_amd64.rs)
pub static uia_iface_vtbl: IUIAutomation6Vtbl = IUIAutomation6Vtbl {
    QueryInterface: Some(uia_iface_QueryInterface),
    AddRef: Some(uia_iface_AddRef),
    Release: Some(uia_iface_Release),
    CompareElements: Some(uia_iface_CompareElements),
    CompareRuntimeIds: Some(uia_iface_CompareRuntimeIds),
    GetRootElement: Some(uia_iface_GetRootElement),
    ElementFromHandle: Some(uia_iface_ElementFromHandle),
    ElementFromPoint: Some(uia_iface_ElementFromPoint),
    GetFocusedElement: Some(uia_iface_GetFocusedElement),
    GetRootElementBuildCache: Some(uia_iface_GetRootElementBuildCache),
    ElementFromHandleBuildCache: Some(uia_iface_ElementFromHandleBuildCache),
    ElementFromPointBuildCache: Some(uia_iface_ElementFromPointBuildCache),
    GetFocusedElementBuildCache: Some(uia_iface_GetFocusedElementBuildCache),
    CreateTreeWalker: Some(uia_iface_CreateTreeWalker),
    get_ControlViewWalker: Some(uia_iface_get_ControlViewWalker),
    get_ContentViewWalker: Some(uia_iface_get_ContentViewWalker),
    get_RawViewWalker: Some(uia_iface_get_RawViewWalker),
    get_RawViewCondition: Some(uia_iface_get_RawViewCondition),
    get_ControlViewCondition: Some(uia_iface_get_ControlViewCondition),
    get_ContentViewCondition: Some(uia_iface_get_ContentViewCondition),
    CreateCacheRequest: Some(uia_iface_CreateCacheRequest),
    CreateTrueCondition: Some(uia_iface_CreateTrueCondition),
    CreateFalseCondition: Some(uia_iface_CreateFalseCondition),
    CreatePropertyCondition: Some(uia_iface_CreatePropertyCondition),
    CreatePropertyConditionEx: Some(uia_iface_CreatePropertyConditionEx),
    CreateAndCondition: Some(uia_iface_CreateAndCondition),
    CreateAndConditionFromArray: Some(uia_iface_CreateAndConditionFromArray),
    CreateAndConditionFromNativeArray: Some(uia_iface_CreateAndConditionFromNativeArray),
    CreateOrCondition: Some(uia_iface_CreateOrCondition),
    CreateOrConditionFromArray: Some(uia_iface_CreateOrConditionFromArray),
    CreateOrConditionFromNativeArray: Some(uia_iface_CreateOrConditionFromNativeArray),
    CreateNotCondition: Some(uia_iface_CreateNotCondition),
    AddAutomationEventHandler: Some(uia_iface_AddAutomationEventHandler),
    RemoveAutomationEventHandler: Some(uia_iface_RemoveAutomationEventHandler),
    AddPropertyChangedEventHandlerNativeArray: Some(uia_iface_AddPropertyChangedEventHandlerNativeArray),
    AddPropertyChangedEventHandler: Some(uia_iface_AddPropertyChangedEventHandler),
    RemovePropertyChangedEventHandler: Some(uia_iface_RemovePropertyChangedEventHandler),
    AddStructureChangedEventHandler: Some(uia_iface_AddStructureChangedEventHandler),
    RemoveStructureChangedEventHandler: Some(uia_iface_RemoveStructureChangedEventHandler),
    AddFocusChangedEventHandler: Some(uia_iface_AddFocusChangedEventHandler),
    RemoveFocusChangedEventHandler: Some(uia_iface_RemoveFocusChangedEventHandler),
    RemoveAllEventHandlers: Some(uia_iface_RemoveAllEventHandlers),
    IntNativeArrayToSafeArray: Some(uia_iface_IntNativeArrayToSafeArray),
    IntSafeArrayToNativeArray: Some(uia_iface_IntSafeArrayToNativeArray),
    RectToVariant: Some(uia_iface_RectToVariant),
    VariantToRect: Some(uia_iface_VariantToRect),
    SafeArrayToRectNativeArray: Some(uia_iface_SafeArrayToRectNativeArray),
    CreateProxyFactoryEntry: Some(uia_iface_CreateProxyFactoryEntry),
    get_ProxyFactoryMapping: Some(uia_iface_get_ProxyFactoryMapping),
    GetPropertyProgrammaticName: Some(uia_iface_GetPropertyProgrammaticName),
    GetPatternProgrammaticName: Some(uia_iface_GetPatternProgrammaticName),
    PollForPotentialSupportedPatterns: Some(uia_iface_PollForPotentialSupportedPatterns),
    PollForPotentialSupportedProperties: Some(uia_iface_PollForPotentialSupportedProperties),
    CheckNotSupported: Some(uia_iface_CheckNotSupported),
    get_ReservedNotSupportedValue: Some(uia_iface_get_ReservedNotSupportedValue),
    get_ReservedMixedAttributeValue: Some(uia_iface_get_ReservedMixedAttributeValue),
    ElementFromIAccessible: Some(uia_iface_ElementFromIAccessible),
    ElementFromIAccessibleBuildCache: Some(uia_iface_ElementFromIAccessibleBuildCache),
    get_AutoSetFocus: Some(uia_iface_get_AutoSetFocus),
    put_AutoSetFocus: Some(uia_iface_put_AutoSetFocus),
    get_ConnectionTimeout: Some(uia_iface_get_ConnectionTimeout),
    put_ConnectionTimeout: Some(uia_iface_put_ConnectionTimeout),
    get_TransactionTimeout: Some(uia_iface_get_TransactionTimeout),
    put_TransactionTimeout: Some(uia_iface_put_TransactionTimeout),
    AddTextEditTextChangedEventHandler: Some(uia_iface_AddTextEditTextChangedEventHandler),
    RemoveTextEditTextChangedEventHandler: Some(uia_iface_RemoveTextEditTextChangedEventHandler),
    AddChangesEventHandler: Some(uia_iface_AddChangesEventHandler),
    RemoveChangesEventHandler: Some(uia_iface_RemoveChangesEventHandler),
    AddNotificationEventHandler: Some(uia_iface_AddNotificationEventHandler),
    RemoveNotificationEventHandler: Some(uia_iface_RemoveNotificationEventHandler),
    CreateEventHandlerGroup: Some(uia_iface_CreateEventHandlerGroup),
    AddEventHandlerGroup: Some(uia_iface_AddEventHandlerGroup),
    RemoveEventHandlerGroup: Some(uia_iface_RemoveEventHandlerGroup),
    get_ConnectionRecoveryBehavior: Some(uia_iface_get_ConnectionRecoveryBehavior),
    put_ConnectionRecoveryBehavior: Some(uia_iface_put_ConnectionRecoveryBehavior),
    get_CoalesceEvents: Some(uia_iface_get_CoalesceEvents),
    put_CoalesceEvents: Some(uia_iface_put_CoalesceEvents),
    AddActiveTextPositionChangedEventHandler: Some(uia_iface_AddActiveTextPositionChangedEventHandler),
    RemoveActiveTextPositionChangedEventHandler: Some(uia_iface_RemoveActiveTextPositionChangedEventHandler),
};
