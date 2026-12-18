use crate::uiautomationcore::uia_client::UiaGetRuntimeId;
use crate::uiautomationcore::uia_main::UiaHostProviderFromHwnd;
use crate::uiautomationcore::uia_client::UiaNodeRelease;
use crate::uiautomationcore::uia_client::create_uia_node_from_elprov;
use crate::uiautomationcore::uia_client::get_node_provider_type_at_idx;
use crate::uiautomationcore::uia_utils::uia_compare_safearrays;
use crate::uiautomationcore::uia_utils::uia_is_top_level_hwnd;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0639853DD20F: [u16; 8] = [0x004Du16, 0x0065, 0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_3B78D7C8A929: [u16; 17] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x003A, 0x0020, 0x004D, 0x0053, 0x0041, 0x0041,
    0x0020, 0x0050, 0x0072, 0x006F, 0x0078, 0x0079, 0x0000,
];
pub static RUSTCONV_WSTR_7301759B0CD4: [u16; 17] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x003A, 0x0020, 0x0048, 0x0057, 0x004E, 0x0044,
    0x0020, 0x0050, 0x0072, 0x006F, 0x0078, 0x0079, 0x0000,
];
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

#[no_mangle]
pub static mut IID_IAccessible2: GUID = _GUID {
    Data1: 0xe89f726e as ::core::ffi::c_uint,
    Data2: 0xc4f4 as ::core::ffi::c_ushort,
    Data3: 0x4c19 as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut SID_AccFromDAWrapper: GUID = _GUID {
    Data1: 0x33f139ee as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe509 as ::core::ffi::c_ushort,
    Data3: 0x47f7 as ::core::ffi::c_ushort,
    Data4: [
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut provider_thread: uia_provider_thread = uia_provider_thread {
    node_map: rb_tree {
        compare: None,
        root: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
    },
    nodes_list: list {
        next: ::core::ptr::null::<list>() as *mut list,
        prev: ::core::ptr::null::<list>() as *mut list,
    },
    hthread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    hwnd: ::core::ptr::null::<HWND__>() as *mut HWND__,
    ref_: 0,
};

static mut provider_thread_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut provider_thread_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut provider_thread_cs_debug.ProcessLocksList,
            Blink: &raw mut provider_thread_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut provider_thread_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const provider_thread_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

pub const DIR_FORWARD: i32 = 0;
pub const DIR_REVERSE: i32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct msaa_provider {
    pub IRawElementProviderSimple_iface: IRawElementProviderSimple,
    pub IRawElementProviderFragment_iface: IRawElementProviderFragment,
    pub IRawElementProviderFragmentRoot_iface: IRawElementProviderFragmentRoot,
    pub ILegacyIAccessibleProvider_iface: ILegacyIAccessibleProvider,
    pub IProxyProviderWinEventHandler_iface: IProxyProviderWinEventHandler,
    pub refcount: LONG,

    pub acc: *mut IAccessible,
    pub ia2: *mut IAccessible2,
    pub cid: VARIANT,
    pub hwnd: HWND,
    pub control_type: LONG,

    pub root_acc_check_ran: BOOL,
    pub is_root_acc: BOOL,

    pub parent: *mut IAccessible,
    pub child_pos: INT,
}

pub const UIA_DEFAULT_MSG_TIMEOUT: u32 = 10000;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct base_hwnd_provider {
    pub IRawElementProviderSimple_iface: IRawElementProviderSimple,
    pub IRawElementProviderFragment_iface: IRawElementProviderFragment,
    pub refcount: LONG,

    pub hwnd: HWND,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_provider_thread {
    pub node_map: rb_tree,
    pub nodes_list: list,
    pub hthread: HANDLE,
    pub hwnd: HWND,
    pub ref_: LONG,
}


pub const WM_GET_OBJECT_UIA_NODE: u32 = WM_USER + 1;
pub const WM_UIA_PROVIDER_THREAD_STOP: u32 = WM_USER + 2;
unsafe extern "C" fn msaa_check_acc_state_hres(acc: *mut IAccessible, cid: VARIANT, flag: ULONG) -> HRESULT {
    let mut hr: HRESULT;
    let mut v: VARIANT = unsafe { core::mem::zeroed() };

    VariantInit(&mut v);
    hr = IAccessible_get_accState(acc, cid, &mut v);
    if hr >= 0 {
        hr = if ((V_VT!(&mut v)) as u32 == VT_I4) && (V_I4!(&mut v) & flag as LONG) != 0 { S_OK } else { S_FALSE };
    }

    return hr;
}

unsafe extern "C" fn msaa_check_acc_state(
    acc: *mut IAccessible,
    cid: VARIANT,
    flag: ULONG,
) -> BOOL {
    return (msaa_check_acc_state_hres(acc, cid, flag) == S_OK) as BOOL;
}

unsafe extern "C" fn msaa_acc_get_service(acc: *mut IAccessible, sid: REFGUID, riid: REFIID, service: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut sp: *mut IServiceProvider = core::ptr::null_mut();
    let mut hr: HRESULT;

    *service = core::ptr::null_mut();
    hr = IAccessible_QueryInterface(acc, core::ptr::addr_of!(IID_IServiceProvider), &mut sp as *mut *mut IServiceProvider as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = IServiceProvider_QueryService(sp, sid, riid, service);
    IServiceProvider_Release(sp);
    return hr;
}

unsafe extern "C" fn msaa_acc_get_ia2(acc: *mut IAccessible) -> *mut IAccessible2 {
    let mut ia2: *mut IAccessible2 = ::core::ptr::null_mut::<IAccessible2>();
    let mut hr: HRESULT = 0;

    hr = msaa_acc_get_service(
        acc,
        &raw const IID_IAccessible2,
        &raw const IID_IAccessible2,
        &raw mut ia2 as *mut *mut ::core::ffi::c_void,
    );
    if hr >= 0 && !ia2.is_null() {
        return ia2;
    }

    hr = IAccessible_QueryInterface(
        acc,
        &raw const IID_IAccessible2,
        &raw mut ia2 as *mut *mut ::core::ffi::c_void,
    );
    if hr >= 0 && !ia2.is_null() {
        return ia2;
    }

    return ::core::ptr::null_mut::<IAccessible2>();
}

unsafe extern "C" fn msaa_acc_da_unwrap(acc: *mut IAccessible) -> *mut IAccessible {
    let mut acc2: *mut IAccessible = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = msaa_acc_get_service(
        acc,
        core::ptr::addr_of!(SID_AccFromDAWrapper),
        core::ptr::addr_of!(IID_IAccessible),
        core::ptr::addr_of_mut!(acc2) as *mut *mut core::ffi::c_void,
    );
    if ((hr) >= 0) && !acc2.is_null() {
        return acc2;
    }

    IAccessible_AddRef(acc);
    return acc;
}

unsafe extern "C" fn msaa_acc_is_oleacc_proxy(acc: *mut IAccessible) -> BOOL {
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;
    hr = msaa_acc_get_service(
        acc,
        &raw const IIS_IsOleaccProxy,
        &raw const IID_IUnknown,
        &raw mut unk as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 && !unk.is_null() {
        IUnknown_Release(unk);
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn msaa_acc_prop_match(acc: *mut IAccessible, acc2: *mut IAccessible) -> HRESULT {
    let mut role_match: BOOL;
    let mut state_match: BOOL;
    let mut child_count_match: BOOL;
    let mut location_match: BOOL;
    let mut child_count: [LONG; 2] = [0; 2];
    let mut left: [LONG; 2] = [0; 2];
    let mut top: [LONG; 2] = [0; 2];
    let mut width: [LONG; 2] = [0; 2];
    let mut height: [LONG; 2] = [0; 2];
    let mut cid: VARIANT = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut v2: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut hr2: HRESULT;

    role_match = (FALSE) as BOOL;
    state_match = role_match;
    child_count_match = state_match;
    location_match = child_count_match;
    variant_init_i4(core::ptr::addr_of_mut!(cid), (CHILDID_SELF as i32));
    hr = IAccessible_get_accRole(acc, cid, core::ptr::addr_of_mut!(v));
    if (hr >= 0) && ((V_VT!(core::ptr::addr_of_mut!(v))) as u32 == VT_I4)
    {
        VariantInit(core::ptr::addr_of_mut!(v2));
        hr = IAccessible_get_accRole(acc2, cid, core::ptr::addr_of_mut!(v2));
        if (hr >= 0) && ((V_VT!(core::ptr::addr_of_mut!(v2))) as u32 == VT_I4)
        {
            if V_I4!(core::ptr::addr_of_mut!(v)) != V_I4!(core::ptr::addr_of_mut!(v2)) {
                return E_FAIL;
            }
            role_match = (TRUE) as BOOL;
        }
    }

    VariantInit(core::ptr::addr_of_mut!(v));
    hr = IAccessible_get_accState(acc, cid, core::ptr::addr_of_mut!(v));
    if (hr >= 0) && ((V_VT!(core::ptr::addr_of_mut!(v))) as u32 == VT_I4)
    {
        VariantInit(core::ptr::addr_of_mut!(v2));
        hr = IAccessible_get_accState(acc2, cid, core::ptr::addr_of_mut!(v2));
        if (hr >= 0) && ((V_VT!(core::ptr::addr_of_mut!(v2))) as u32 == VT_I4)
        {
            if V_I4!(core::ptr::addr_of_mut!(v)) != V_I4!(core::ptr::addr_of_mut!(v2)) {
                return E_FAIL;
            }
            state_match = (TRUE) as BOOL;
        }
    }

    hr = IAccessible_get_accChildCount(acc, child_count.as_mut_ptr().add(0));
    hr2 = IAccessible_get_accChildCount(acc2, child_count.as_mut_ptr().add(1));
    if (hr >= 0) && (hr2 >= 0)
    {
        if child_count[0] != child_count[1] {
            return E_FAIL;
        }
        child_count_match = (TRUE) as BOOL;
    }

    hr = IAccessible_accLocation(
        acc,
        left.as_mut_ptr().add(0),
        top.as_mut_ptr().add(0),
        width.as_mut_ptr().add(0),
        height.as_mut_ptr().add(0),
        cid,
    );
    if hr >= 0 {
        hr = IAccessible_accLocation(
            acc2,
            left.as_mut_ptr().add(1),
            top.as_mut_ptr().add(1),
            width.as_mut_ptr().add(1),
            height.as_mut_ptr().add(1),
            cid,
        );
        if hr >= 0 {
            if (left[0] != left[1])
                || (top[0] != top[1])
                || (width[0] != width[1])
                || (height[0] != height[1])
            {
                return E_FAIL;
            }
            location_match = (TRUE) as BOOL;
        }
    }

    if role_match != 0 && state_match != 0 && child_count_match != 0 && location_match != 0 {
        return S_OK;
    }

    S_FALSE
}

unsafe extern "C" fn msaa_acc_iface_cmp(mut acc: *mut IAccessible, mut acc2: *mut IAccessible) -> BOOL {
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut unk2: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut matched: BOOL = 0;

    acc = msaa_acc_da_unwrap(acc);
    acc2 = msaa_acc_da_unwrap(acc2);
    IAccessible_QueryInterface(
        acc,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
    );
    IAccessible_QueryInterface(
        acc2,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk2) as *mut *mut core::ffi::c_void,
    );
    matched = (unk == unk2) as i32;

    IAccessible_Release(acc);
    IUnknown_Release(unk);
    IAccessible_Release(acc2);
    IUnknown_Release(unk2);

    matched
}

unsafe extern "C" fn msaa_acc_compare(mut acc: *mut IAccessible, mut acc2: *mut IAccessible) -> BOOL {
    let mut ia2: [*mut IAccessible2; 2] = [core::ptr::null_mut(), core::ptr::null_mut()];
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut unk2: *mut IUnknown = core::ptr::null_mut();
    let mut matched: BOOL = (FALSE) as BOOL;
    let mut unique_id: [LONG; 2] = [0; 2];
    let mut name: [BSTR; 2] = [core::ptr::null_mut(); 2];
    let mut cid: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    acc = msaa_acc_da_unwrap(acc);
    acc2 = msaa_acc_da_unwrap(acc2);
    IAccessible_QueryInterface(acc, &raw const IID_IUnknown, &raw mut unk as *mut *mut core::ffi::c_void);
    IAccessible_QueryInterface(acc2, &raw const IID_IUnknown, &raw mut unk2 as *mut *mut core::ffi::c_void);
    'exit: {
        if unk == unk2 {
            matched = (TRUE) as BOOL;
            break 'exit;
        }

        ia2[0] = msaa_acc_get_ia2(acc);
        ia2[1] = msaa_acc_get_ia2(acc2);
        if !(ia2[0].is_null() as i32 != ia2[1].is_null() as i32) {
        } else {
            break 'exit;
        }
        if !ia2[0].is_null() {
            hr = IAccessible2_get_uniqueID(ia2[0], &raw mut unique_id[0]);
            if hr >= 0 {
                hr = IAccessible2_get_uniqueID(ia2[1], &raw mut unique_id[1]);
                if hr >= 0 {
                    if unique_id[0] == unique_id[1] {
                        matched = (TRUE) as BOOL;
                    }
                    break 'exit;
                }
            }
        }

        hr = msaa_acc_prop_match(acc, acc2);
        if hr < 0 {
            break 'exit;
        }
        if hr == S_OK {
            matched = (TRUE) as BOOL;
        }

        variant_init_i4(&raw mut cid, (CHILDID_SELF as i32));
        hr = IAccessible_get_accName(acc, cid, &raw mut name[0]);
        if hr >= 0 {
            hr = IAccessible_get_accName(acc2, cid, &raw mut name[1]);
            if hr >= 0 {
                if name[0].is_null() && name[1].is_null() {
                    matched = (TRUE) as BOOL;
                } else if name[0].is_null() || name[1].is_null() {
                    matched = (FALSE) as BOOL;
                } else {
                    if wcscmp(name[0], name[1]) == 0 {
                        matched = (TRUE) as BOOL;
                    } else {
                        matched = (FALSE) as BOOL;
                    }
                }

                SysFreeString(name[1]);
            }

            SysFreeString(name[0]);
        }
    }

    // exit:
    IUnknown_Release(unk);
    IUnknown_Release(unk2);
    IAccessible_Release(acc);
    IAccessible_Release(acc2);
    if !ia2[0].is_null() {
        IAccessible2_Release(ia2[0]);
    }
    if !ia2[1].is_null() {
        IAccessible2_Release(ia2[1]);
    }

    matched
}

unsafe extern "C" fn msaa_acc_get_parent(
    acc: *mut IAccessible,
    parent: *mut *mut IAccessible,
) -> HRESULT {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hr: HRESULT;

    *parent = core::ptr::null_mut();
    hr = IAccessible_get_accParent(acc, &mut disp);
    if hr < 0 || disp.is_null() {
        return hr;
    }

    hr = IDispatch_QueryInterface(disp, &IID_IAccessible, parent as *mut *mut core::ffi::c_void);
    IDispatch_Release(disp);
    hr
}

unsafe extern "C" fn msaa_acc_get_next_child(acc: *mut IAccessible, start_pos: LONG, direction: LONG, child: *mut *mut IAccessible, child_id: *mut LONG, child_pos: *mut LONG, check_visible: BOOL) -> HRESULT {
    let mut child_count: LONG = core::mem::zeroed();
    let mut cur_pos: LONG;
    let mut disp: *mut IDispatch = core::mem::zeroed();
    let mut cid: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = core::mem::zeroed();

    *child = core::ptr::null_mut();
    *child_id = 0;
    cur_pos = start_pos;
    while true {
        hr = IAccessible_get_accChildCount(acc, &mut child_count);
        if (hr < 0) || (cur_pos > child_count) {
            break;
        }

        variant_init_i4(&mut cid, cur_pos);
        hr = IAccessible_get_accChild(acc, cid, &mut disp);
        if hr < 0 {
            break;
        }

        if hr == S_FALSE {
            if check_visible == 0 || msaa_check_acc_state(acc, cid, STATE_SYSTEM_INVISIBLE) == 0 {
                *child = acc;
                *child_id = cur_pos;
                *child_pos = cur_pos;
                IAccessible_AddRef(acc);
                return S_OK;
            }
        } else {
            let mut acc_child: *mut IAccessible = core::ptr::null_mut();

            hr = IDispatch_QueryInterface(disp, &IID_IAccessible, &mut acc_child as *mut *mut IAccessible as *mut *mut core::ffi::c_void);
            IDispatch_Release(disp);
            if hr < 0 {
                break;
            }

            variant_init_i4(&mut cid, (CHILDID_SELF as i32));
            if check_visible == 0 || msaa_check_acc_state(acc_child, cid, STATE_SYSTEM_INVISIBLE) == 0 {
                *child = acc_child;
                *child_id = (CHILDID_SELF as i32);
                *child_pos = cur_pos;
                return S_OK;
            }

            IAccessible_Release(acc_child);
        }

        if direction == DIR_FORWARD {
            cur_pos += 1;
        } else {
            cur_pos -= 1;
        }

        if (cur_pos > child_count) || (cur_pos <= 0) {
            break;
        }
    }

    hr
}

unsafe extern "C" fn msaa_acc_get_child_pos(
    acc: *mut IAccessible,
    out_parent: *mut *mut IAccessible,
    out_child_pos: *mut LONG,
) -> HRESULT {
    let mut child_count: LONG = 0;
    let mut child_id: LONG = 0;
    let mut child_pos: LONG = 0;
    let mut match_pos: LONG = 0;
    let mut child: *mut IAccessible = core::ptr::null_mut();
    let mut parent: *mut IAccessible = core::ptr::null_mut();
    let mut match_: *mut IAccessible = core::ptr::null_mut();
    let mut children: *mut *mut IAccessible = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: i32;

    *out_parent = core::ptr::null_mut();
    *out_child_pos = 0;
    hr = msaa_acc_get_parent(acc, &mut parent);
    if (hr < 0) || parent.is_null() {
        return hr;
    }

    hr = IAccessible_get_accChildCount(parent, &mut child_count);
    if (hr < 0) || child_count == 0 {
        IAccessible_Release(parent);
        return hr;
    }

    children = calloc(
        child_count as usize,
        core::mem::size_of::<*mut IAccessible>(),
    ) as *mut *mut IAccessible;
    if children.is_null() {
        return E_OUTOFMEMORY;
    }

    match_ = core::ptr::null_mut();
    i = 0;
    'exit: {
        while i < child_count {
            hr = msaa_acc_get_next_child(
                parent,
                i + 1,
                DIR_FORWARD,
                &mut child,
                &mut child_id,
                &mut child_pos,
                (FALSE) as BOOL,
            );
            if (hr < 0) || child.is_null() {
                break 'exit;
            }

            if child != parent {
                *children.offset(i as isize) = child;
            } else {
                IAccessible_Release(child);
            }
            i += 1;
        }

        i = 0;
        while i < child_count {
            if !(*children.offset(i as isize)).is_null() {
                if msaa_acc_compare(acc, *children.offset(i as isize)) != 0 {
                    if match_.is_null() {
                        match_ = *children.offset(i as isize);
                        match_pos = i + 1;
                    } else {
                        match_ = core::ptr::null_mut();
                        match_pos = 0;
                        break;
                    }
                }
            }
            i += 1;
        }
    }

    if !match_.is_null() {
        *out_parent = parent;
        *out_child_pos = match_pos;
    } else {
        IAccessible_Release(parent);
    }

    i = 0;
    while i < child_count {
        if !(*children.offset(i as isize)).is_null() {
            IAccessible_Release(*children.offset(i as isize));
        }
        i += 1;
    }

    free(children as *mut core::ffi::c_void);

    hr
}

unsafe extern "C" fn msaa_role_to_uia_control_type(role: LONG) -> LONG {
    match (role) as u32 {
        ROLE_SYSTEM_TITLEBAR => return UIA_TitleBarControlTypeId as LONG,
        ROLE_SYSTEM_MENUBAR => return UIA_MenuBarControlTypeId as LONG,
        ROLE_SYSTEM_SCROLLBAR => return UIA_ScrollBarControlTypeId as LONG,
        ROLE_SYSTEM_INDICATOR | ROLE_SYSTEM_GRIP => return UIA_ThumbControlTypeId as LONG,
        ROLE_SYSTEM_APPLICATION | ROLE_SYSTEM_WINDOW => return UIA_WindowControlTypeId as LONG,
        ROLE_SYSTEM_MENUPOPUP => return UIA_MenuControlTypeId as LONG,
        ROLE_SYSTEM_TOOLTIP => return UIA_ToolTipControlTypeId as LONG,
        ROLE_SYSTEM_DOCUMENT => return UIA_DocumentControlTypeId as LONG,
        ROLE_SYSTEM_PANE => return UIA_PaneControlTypeId as LONG,
        ROLE_SYSTEM_GROUPING => return UIA_GroupControlTypeId as LONG,
        ROLE_SYSTEM_SEPARATOR => return UIA_SeparatorControlTypeId as LONG,
        ROLE_SYSTEM_TOOLBAR => return UIA_ToolBarControlTypeId as LONG,
        ROLE_SYSTEM_STATUSBAR => return UIA_StatusBarControlTypeId as LONG,
        ROLE_SYSTEM_TABLE => return UIA_TableControlTypeId as LONG,
        ROLE_SYSTEM_COLUMNHEADER | ROLE_SYSTEM_ROWHEADER => return UIA_HeaderControlTypeId as LONG,
        ROLE_SYSTEM_CELL => return UIA_DataItemControlTypeId as LONG,
        ROLE_SYSTEM_LINK => return UIA_HyperlinkControlTypeId as LONG,
        ROLE_SYSTEM_LIST => return UIA_ListControlTypeId as LONG,
        ROLE_SYSTEM_LISTITEM => return UIA_ListItemControlTypeId as LONG,
        ROLE_SYSTEM_OUTLINE => return UIA_TreeControlTypeId as LONG,
        ROLE_SYSTEM_OUTLINEITEM => return UIA_TreeItemControlTypeId as LONG,
        ROLE_SYSTEM_PAGETAB => return UIA_TabItemControlTypeId as LONG,
        ROLE_SYSTEM_GRAPHIC => return UIA_ImageControlTypeId as LONG,
        ROLE_SYSTEM_STATICTEXT => return UIA_TextControlTypeId as LONG,
        ROLE_SYSTEM_TEXT => return UIA_EditControlTypeId as LONG,
        ROLE_SYSTEM_CLOCK | ROLE_SYSTEM_BUTTONDROPDOWNGRID | ROLE_SYSTEM_PUSHBUTTON => {
            return UIA_ButtonControlTypeId as LONG
        }
        ROLE_SYSTEM_CHECKBUTTON => return UIA_CheckBoxControlTypeId as LONG,
        ROLE_SYSTEM_RADIOBUTTON => return UIA_RadioButtonControlTypeId as LONG,
        ROLE_SYSTEM_COMBOBOX => return UIA_ComboBoxControlTypeId as LONG,
        ROLE_SYSTEM_PROGRESSBAR => return UIA_ProgressBarControlTypeId as LONG,
        ROLE_SYSTEM_SLIDER => return UIA_SliderControlTypeId as LONG,
        ROLE_SYSTEM_SPINBUTTON => return UIA_SpinnerControlTypeId as LONG,
        ROLE_SYSTEM_BUTTONMENU | ROLE_SYSTEM_MENUITEM => return UIA_MenuItemControlTypeId as LONG,
        ROLE_SYSTEM_PAGETABLIST => return UIA_TabControlTypeId as LONG,
        ROLE_SYSTEM_BUTTONDROPDOWN | ROLE_SYSTEM_SPLITBUTTON => return UIA_SplitButtonControlTypeId as LONG,
        ROLE_SYSTEM_SOUND
        | ROLE_SYSTEM_CURSOR
        | ROLE_SYSTEM_CARET
        | ROLE_SYSTEM_ALERT
        | ROLE_SYSTEM_CLIENT
        | ROLE_SYSTEM_CHART
        | ROLE_SYSTEM_DIALOG
        | ROLE_SYSTEM_BORDER
        | ROLE_SYSTEM_COLUMN
        | ROLE_SYSTEM_ROW
        | ROLE_SYSTEM_HELPBALLOON
        | ROLE_SYSTEM_CHARACTER
        | ROLE_SYSTEM_PROPERTYPAGE
        | ROLE_SYSTEM_DROPLIST
        | ROLE_SYSTEM_DIAL
        | ROLE_SYSTEM_HOTKEYFIELD
        | ROLE_SYSTEM_DIAGRAM
        | ROLE_SYSTEM_ANIMATION
        | ROLE_SYSTEM_EQUATION
        | ROLE_SYSTEM_WHITESPACE
        | ROLE_SYSTEM_IPADDRESS
        | ROLE_SYSTEM_OUTLINEBUTTON => {
            WARN!("No UIA control type mapping for MSAA role %ld\n", role);
        }
        _ => {
            FIXME!("UIA control type mapping unimplemented for MSAA role %ld\n", role);
        }
    }

    return 0;
}

unsafe extern "C" fn msaa_check_root_acc(msaa_prov: *mut msaa_provider) -> BOOL {
    let mut acc: *mut IAccessible = core::ptr::null_mut::<IAccessible>();
    let mut hr: HRESULT = 0;

    if (*msaa_prov).root_acc_check_ran != 0 {
        return (*msaa_prov).is_root_acc;
    }

    (*msaa_prov).root_acc_check_ran = (TRUE as i32);
    if V_I4!(core::ptr::addr_of_mut!((*msaa_prov).cid)) != (CHILDID_SELF as i32) || !(*msaa_prov).parent.is_null() {
        return (FALSE) as BOOL;
    }

    hr = AccessibleObjectFromWindow((*msaa_prov).hwnd, (OBJID_CLIENT) as DWORD, core::ptr::addr_of!(IID_IAccessible), core::ptr::addr_of_mut!(acc) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return (FALSE) as BOOL;
    }

    if msaa_acc_compare((*msaa_prov).acc, acc) != 0 {
        (*msaa_prov).is_root_acc = (TRUE as i32);
    }

    IAccessible_Release(acc);
    return (*msaa_prov).is_root_acc;
}

unsafe extern "C" fn impl_from_msaa_provider(
    iface: *mut IRawElementProviderSimple,
) -> *mut msaa_provider {
    return CONTAINING_RECORD!(iface, msaa_provider, IRawElementProviderSimple_iface);
}

#[no_mangle]
pub unsafe extern "system" fn msaa_provider_QueryInterface(
    iface: *mut IRawElementProviderSimple,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_provider(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IRawElementProviderSimple) != 0
        || IsEqualIID!(riid, &raw const IID_IUnknown) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IRawElementProviderFragment) != 0 {
        *ppv = &raw mut (*msaa_prov).IRawElementProviderFragment_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IRawElementProviderFragmentRoot) != 0 {
        *ppv = &raw mut (*msaa_prov).IRawElementProviderFragmentRoot_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_ILegacyIAccessibleProvider) != 0 {
        *ppv = &raw mut (*msaa_prov).ILegacyIAccessibleProvider_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IProxyProviderWinEventHandler) != 0 {
        *ppv = &raw mut (*msaa_prov).IProxyProviderWinEventHandler_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IRawElementProviderSimple_AddRef(iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn msaa_provider_AddRef(iface: *mut IRawElementProviderSimple) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_provider(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*msaa_prov).refcount)) as ULONG;

    return refcount;
}
#[no_mangle]
pub unsafe extern "system" fn msaa_provider_Release(iface: *mut IRawElementProviderSimple) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_provider(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*msaa_prov).refcount) as *mut LONG) as ULONG;

    if refcount == 0 {
        IAccessible_Release((*msaa_prov).acc);
        if !(*msaa_prov).parent.is_null() {
            IAccessible_Release((*msaa_prov).parent);
        }
        if !(*msaa_prov).ia2.is_null() {
            IAccessible2_Release((*msaa_prov).ia2);
        }
        free(msaa_prov as *mut core::ffi::c_void);
    }

    return refcount;
}

#[no_mangle]
pub unsafe extern "system" fn msaa_provider_get_ProviderOptions(
    iface: *mut IRawElementProviderSimple,
    ret_val: *mut ProviderOptions,
) -> HRESULT {
    *ret_val = ProviderOptions_ServerSideProvider | ProviderOptions_UseComThreading;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn msaa_provider_GetPatternProvider(
    iface: *mut IRawElementProviderSimple,
    pattern_id: PATTERNID,
    ret_val: *mut *mut IUnknown,
) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    match (pattern_id) as u32 {
        UIA_LegacyIAccessiblePatternId => {
            return IRawElementProviderSimple_QueryInterface(
                iface,
                core::ptr::addr_of!(IID_IUnknown),
                ret_val as *mut *mut core::ffi::c_void,
            );
        }
        _ => {
            FIXME!("Unimplemented patternId %d\n", pattern_id);
        }
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn msaa_provider_GetPropertyValue(iface: *mut IRawElementProviderSimple, prop_id: PROPERTYID, ret_val: *mut VARIANT) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_provider(iface);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    VariantInit(ret_val);
    VariantInit(&mut v);
    match (prop_id) as u32 {
        UIA_ProviderDescriptionPropertyId => {
            (*ret_val).n1.n2.vt = (VT_BSTR) as u16;
            (*ret_val).n1.n2.n3.bstrVal = SysAllocString(RUSTCONV_WSTR_3B78D7C8A929.as_ptr());
        }

        UIA_ControlTypePropertyId => {
            if (*msaa_prov).control_type == 0 {
                hr = IAccessible_get_accRole((*msaa_prov).acc, (*msaa_prov).cid, &mut v);
                if ((hr) >= 0) && (((*(&mut v as *mut VARIANT)).n1.n2.vt) as u32 == VT_I4) {
                    (*msaa_prov).control_type = msaa_role_to_uia_control_type(v.n1.n2.n3.lVal);
                }
            }

            if (*msaa_prov).control_type != 0 {
                variant_init_i4(ret_val, (*msaa_prov).control_type);
            }

        }

        UIA_HasKeyboardFocusPropertyId => {
            hr = msaa_check_acc_state_hres((*msaa_prov).acc, (*msaa_prov).cid, STATE_SYSTEM_FOCUSED);
            if (hr) < 0 {
                return hr;
            }

            variant_init_bool(ret_val, (hr == S_OK) as i32);
        }

        UIA_IsKeyboardFocusablePropertyId => {
            hr = msaa_check_acc_state_hres((*msaa_prov).acc, (*msaa_prov).cid, STATE_SYSTEM_FOCUSABLE);
            if (hr) < 0 {
                return hr;
            }

            variant_init_bool(ret_val, (hr == S_OK) as i32);
        }

        UIA_IsEnabledPropertyId => {
            hr = msaa_check_acc_state_hres((*msaa_prov).acc, (*msaa_prov).cid, STATE_SYSTEM_UNAVAILABLE);
            if (hr) < 0 {
                return hr;
            }

            variant_init_bool(ret_val, (hr == S_FALSE) as i32);
        }

        UIA_IsPasswordPropertyId => {
            hr = msaa_check_acc_state_hres((*msaa_prov).acc, (*msaa_prov).cid, STATE_SYSTEM_PROTECTED);
            if (hr) < 0 {
                return hr;
            }

            variant_init_bool(ret_val, (hr == S_OK) as i32);
        }

        UIA_NamePropertyId => {
            let mut name: BSTR = core::ptr::null_mut();

            hr = IAccessible_get_accName((*msaa_prov).acc, (*msaa_prov).cid, &mut name);
            if ((hr) >= 0) && !name.is_null() {
                (*ret_val).n1.n2.vt = (VT_BSTR) as u16;
                (*ret_val).n1.n2.n3.bstrVal = name;
            }
        }

        UIA_IsOffscreenPropertyId => {
            let mut rect: [RECT; 2] = [core::mem::zeroed(); 2];
            let mut intersect_rect: RECT = core::mem::zeroed();
            let mut width: LONG = core::mem::zeroed();
            let mut height: LONG = core::mem::zeroed();

            variant_init_bool(ret_val, (FALSE) as BOOL);
            if msaa_check_acc_state((*msaa_prov).acc, (*msaa_prov).cid, STATE_SYSTEM_OFFSCREEN) != 0 {
                variant_init_bool(ret_val, (TRUE) as BOOL);
                // break
            } else {
                hr = IAccessible_accLocation((*msaa_prov).acc, &mut rect[0].left, &mut rect[0].top, &mut width, &mut height, (*msaa_prov).cid);
                if (hr) < 0 {
                    // break
                } else {
                    rect[0].right = rect[0].left + width;
                    rect[0].bottom = rect[0].top + height;
                    SetLastError((NOERROR) as DWORD);
                    if GetClientRect((*msaa_prov).hwnd, &mut rect[1]) == 0 {
                        if GetLastError() == ERROR_INVALID_WINDOW_HANDLE {
                            variant_init_bool(ret_val, (TRUE) as BOOL);
                        }
                        // break
                    } else {
                        SetLastError((NOERROR) as DWORD);
                        if MapWindowPoints((*msaa_prov).hwnd, core::ptr::null_mut(), &mut rect[1] as *mut RECT as *mut POINT, 2) == 0 && GetLastError() != 0 {
                            if GetLastError() == ERROR_INVALID_WINDOW_HANDLE {
                                variant_init_bool(ret_val, (TRUE) as BOOL);
                            }
                            // break
                        } else {
                            variant_init_bool(ret_val, (IntersectRect(&mut intersect_rect, &rect[0], &rect[1]) == 0) as i32);
                        }
                    }
                }
            }
        }

        _ => {
            FIXME!("Unimplemented propertyId %d\n", prop_id);
        }
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn msaa_provider_get_HostRawElementProvider(
    iface: *mut IRawElementProviderSimple,
    ret_val: *mut *mut IRawElementProviderSimple,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_provider(iface);

    *ret_val = core::ptr::null_mut();
    if msaa_check_root_acc(msaa_prov) != 0 {
        return UiaHostProviderFromHwnd((*msaa_prov).hwnd, ret_val);
    }

    S_OK
}

unsafe extern "C" fn impl_from_msaa_fragment(
    iface: *mut IRawElementProviderFragment,
) -> *mut msaa_provider {
    CONTAINING_RECORD!(iface, msaa_provider, IRawElementProviderFragment_iface)
}

unsafe extern "system" fn msaa_fragment_QueryInterface(
    iface: *mut IRawElementProviderFragment,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment(iface);
    return IRawElementProviderSimple_QueryInterface(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface), riid, ppv);
}

unsafe extern "system" fn msaa_fragment_AddRef(iface: *mut IRawElementProviderFragment) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment(iface);
    return IRawElementProviderSimple_AddRef(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface));
}

unsafe extern "system" fn msaa_fragment_Release(iface: *mut IRawElementProviderFragment) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment(iface);
    return IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface));
}

unsafe extern "system" fn msaa_fragment_Navigate(iface: *mut IRawElementProviderFragment, direction: NavigateDirection, ret_val: *mut *mut IRawElementProviderFragment) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment(iface);
    let mut child_count: LONG = core::mem::zeroed();
    let mut child_id: LONG = core::mem::zeroed();
    let mut child_pos: LONG = core::mem::zeroed();
    let mut elprov: *mut IRawElementProviderSimple = core::mem::zeroed();
    let mut acc: *mut IAccessible = core::mem::zeroed();
    let mut hr: HRESULT;

    *ret_val = core::ptr::null_mut();
    'nav: {
        match direction as u32 {
            0 => {
                if msaa_check_root_acc(msaa_prov) != 0 {
                    break 'nav;
                }
                if V_I4!(core::ptr::addr_of_mut!((*msaa_prov).cid)) == (CHILDID_SELF as i32) {
                    hr = msaa_acc_get_parent((*msaa_prov).acc, &mut acc);
                    if hr < 0 || acc.is_null() {
                        break 'nav;
                    }
                } else {
                    acc = (*msaa_prov).acc;
                }

                hr = create_msaa_provider(acc, (CHILDID_SELF) as LONG, core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, &mut elprov);
                if hr >= 0 {
                    let prov: *mut msaa_provider = impl_from_msaa_provider(elprov);
                    *ret_val = core::ptr::addr_of_mut!((*prov).IRawElementProviderFragment_iface);
                }

                if acc != (*msaa_prov).acc {
                    IAccessible_Release(acc);
                }
                break 'nav;
            }
            3 | 4 => {
                if V_I4!(core::ptr::addr_of_mut!((*msaa_prov).cid)) != (CHILDID_SELF as i32) {
                    break 'nav;
                }

                hr = IAccessible_get_accChildCount((*msaa_prov).acc, &mut child_count);
                if hr < 0 || child_count == 0 {
                    break 'nav;
                }

                if direction as u32 == 3 {
                    hr = msaa_acc_get_next_child((*msaa_prov).acc, 1, DIR_FORWARD, &mut acc, &mut child_id, &mut child_pos, (TRUE) as BOOL);
                } else {
                    hr = msaa_acc_get_next_child((*msaa_prov).acc, child_count, DIR_REVERSE, &mut acc, &mut child_id, &mut child_pos, (TRUE) as BOOL);
                }

                if hr < 0 || acc.is_null() {
                    break 'nav;
                }

                hr = create_msaa_provider(acc, child_id, core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, &mut elprov);
                if hr >= 0 {
                    let prov: *mut msaa_provider = impl_from_msaa_provider(elprov);

                    *ret_val = core::ptr::addr_of_mut!((*prov).IRawElementProviderFragment_iface);
                    (*prov).parent = (*msaa_prov).acc;
                    IAccessible_AddRef((*msaa_prov).acc);
                    if acc != (*msaa_prov).acc {
                        (*prov).child_pos = child_pos;
                    } else {
                        (*prov).child_pos = child_id;
                    }
                }
                IAccessible_Release(acc);
                break 'nav;
            }
            1 | 2 => {
                if msaa_check_root_acc(msaa_prov) != 0 {
                    break 'nav;
                }

                if (*msaa_prov).parent.is_null() {
                    if V_I4!(core::ptr::addr_of_mut!((*msaa_prov).cid)) != (CHILDID_SELF as i32) {
                        (*msaa_prov).parent = (*msaa_prov).acc;
                        IAccessible_AddRef((*msaa_prov).acc);
                        (*msaa_prov).child_pos = V_I4!(core::ptr::addr_of_mut!((*msaa_prov).cid));
                    } else {
                        hr = msaa_acc_get_child_pos((*msaa_prov).acc, &mut acc, &mut child_pos);
                        if hr < 0 || acc.is_null() {
                            break 'nav;
                        }
                        (*msaa_prov).parent = acc;
                        (*msaa_prov).child_pos = child_pos;
                    }
                }

                if direction as u32 == 1 {
                    hr = msaa_acc_get_next_child((*msaa_prov).parent, (*msaa_prov).child_pos + 1, DIR_FORWARD, &mut acc, &mut child_id, &mut child_pos, (TRUE) as BOOL);
                } else {
                    hr = msaa_acc_get_next_child((*msaa_prov).parent, (*msaa_prov).child_pos - 1, DIR_REVERSE, &mut acc, &mut child_id, &mut child_pos, (TRUE) as BOOL);
                }

                if hr < 0 || acc.is_null() {
                    break 'nav;
                }

                hr = create_msaa_provider(acc, child_id, core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, &mut elprov);
                if hr >= 0 {
                    let prov: *mut msaa_provider = impl_from_msaa_provider(elprov);

                    *ret_val = core::ptr::addr_of_mut!((*prov).IRawElementProviderFragment_iface);
                    (*prov).parent = (*msaa_prov).parent;
                    IAccessible_AddRef((*msaa_prov).parent);
                    if acc != (*msaa_prov).acc {
                        (*prov).child_pos = child_pos;
                    } else {
                        (*prov).child_pos = child_id;
                    }
                }
                IAccessible_Release(acc);
                break 'nav;
            }
            _ => {
                FIXME!("Invalid NavigateDirection %d\n", direction as u32);
                return E_INVALIDARG;
            }
        }
    }

    return S_OK;
}
unsafe extern "system" fn msaa_fragment_GetRuntimeId(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut *mut SAFEARRAY,
) -> HRESULT {
    let _ = iface;
    *ret_val = core::ptr::null_mut();
    E_NOTIMPL
}
unsafe extern "system" fn msaa_fragment_get_BoundingRectangle(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut UiaRect,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment(iface);
    let mut left: LONG = 0;
    let mut top: LONG = 0;
    let mut width: LONG = 0;
    let mut height: LONG = 0;
    let mut hr: HRESULT = 0;

    memset(ret_val as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<UiaRect>());

    if msaa_check_root_acc(msaa_prov) != 0 {
        return S_OK;
    }

    if msaa_check_acc_state((*msaa_prov).acc, (*msaa_prov).cid, STATE_SYSTEM_OFFSCREEN as ULONG) != 0 {
        return S_OK;
    }

    hr = IAccessible_accLocation(
        (*msaa_prov).acc,
        &raw mut left,
        &raw mut top,
        &raw mut width,
        &raw mut height,
        (*msaa_prov).cid,
    );
    if hr < 0 {
        return hr;
    }

    (*ret_val).left = left as f64;
    (*ret_val).top = top as f64;
    (*ret_val).width = width as f64;
    (*ret_val).height = height as f64;

    S_OK
}

unsafe extern "system" fn msaa_fragment_GetEmbeddedFragmentRoots(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut *mut SAFEARRAY,
) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    S_OK
}
unsafe extern "system" fn msaa_fragment_SetFocus(
    iface: *mut IRawElementProviderFragment,
) -> HRESULT {
    // FIXME("%p: stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_fragment_get_FragmentRoot(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut *mut IRawElementProviderFragmentRoot,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment(iface);
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut acc: *mut IAccessible = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret_val = core::ptr::null_mut();
    hr = AccessibleObjectFromWindow(
        (*msaa_prov).hwnd,
        (OBJID_CLIENT) as DWORD,
        &raw const IID_IAccessible,
        &raw mut acc as *mut *mut core::ffi::c_void,
    );
    if hr < 0 || acc.is_null() {
        return hr;
    }

    hr = create_msaa_provider(
        acc,
        (CHILDID_SELF) as LONG,
        (*msaa_prov).hwnd,
        (TRUE) as BOOL,
        (TRUE) as BOOL,
        &raw mut elprov,
    );
    IAccessible_Release(acc);
    if hr < 0 {
        return hr;
    }

    hr = IRawElementProviderSimple_QueryInterface(
        elprov,
        &raw const IID_IRawElementProviderFragmentRoot,
        ret_val as *mut *mut core::ffi::c_void,
    );
    IRawElementProviderSimple_Release(elprov);

    return hr;
}

unsafe extern "C" fn impl_from_msaa_fragment_root(iface: *mut IRawElementProviderFragmentRoot) -> *mut msaa_provider {
    CONTAINING_RECORD!(iface, msaa_provider, IRawElementProviderFragmentRoot_iface)
}

unsafe extern "system" fn msaa_fragment_root_QueryInterface(iface: *mut IRawElementProviderFragmentRoot, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment_root(iface);
    return IRawElementProviderSimple_QueryInterface(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface), riid, ppv);
}
unsafe extern "system" fn msaa_fragment_root_AddRef(iface: *mut IRawElementProviderFragmentRoot) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment_root(iface);
    return IRawElementProviderSimple_AddRef(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface));
}

unsafe extern "system" fn msaa_fragment_root_Release(
    iface: *mut IRawElementProviderFragmentRoot,
) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment_root(iface);
    return IRawElementProviderSimple_Release(&raw mut (*msaa_prov).IRawElementProviderSimple_iface);
}
unsafe extern "system" fn msaa_fragment_root_ElementProviderFromPoint(
    iface: *mut IRawElementProviderFragmentRoot,
    x: f64,
    y: f64,
    ret_val: *mut *mut IRawElementProviderFragment,
) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    return E_NOTIMPL;
}

unsafe extern "C" fn msaa_acc_get_focus(
    prov: *mut msaa_provider,
    out_prov: *mut *mut msaa_provider,
) -> HRESULT {
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut focus_acc: *mut IAccessible = core::ptr::null_mut();
    let mut focus_cid: INT = (CHILDID_SELF) as INT;
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    *out_prov = core::ptr::null_mut();

    if V_I4!(core::ptr::addr_of_mut!((*prov).cid)) != (CHILDID_SELF as i32) {
        return S_OK;
    }

    VariantInit(core::ptr::addr_of_mut!(v));
    hr = IAccessible_get_accFocus((*prov).acc, core::ptr::addr_of_mut!(v));
    if (hr < 0)
        || ((V_VT!(core::ptr::addr_of_mut!(v))) as u32 != VT_I4
            && (V_VT!(core::ptr::addr_of_mut!(v))) as u32 != VT_DISPATCH)
    {
        VariantClear(core::ptr::addr_of_mut!(v));
        return hr;
    }

    if (V_VT!(core::ptr::addr_of_mut!(v))) as u32 == VT_I4 {
        let mut disp: *mut IDispatch = core::ptr::null_mut();

        if V_I4!(core::ptr::addr_of_mut!(v)) == (CHILDID_SELF as i32) {
            return S_OK;
        }

        hr = IAccessible_get_accChild((*prov).acc, v, core::ptr::addr_of_mut!(disp));
        if hr < 0 {
            return hr;
        }

        if hr == S_FALSE {
            hwnd = (*prov).hwnd;
            focus_acc = (*prov).acc;
            IAccessible_AddRef(focus_acc);
            focus_cid = V_I4!(core::ptr::addr_of_mut!(v));
        } else if !disp.is_null() {
            (*core::ptr::addr_of_mut!(v).cast::<tagVARIANT>()).n1.n2.vt =
                (VT_DISPATCH) as u16;
            V_DISPATCH!(core::ptr::addr_of_mut!(v)) = disp;
        } else {
            return E_FAIL;
        }
    }

    if (V_VT!(core::ptr::addr_of_mut!(v))) as u32 == VT_DISPATCH {
        hr = IDispatch_QueryInterface(
            V_DISPATCH!(core::ptr::addr_of_mut!(v)),
            core::ptr::addr_of!(IID_IAccessible),
            core::ptr::addr_of_mut!(focus_acc) as *mut *mut core::ffi::c_void,
        );
        VariantClear(core::ptr::addr_of_mut!(v));
        if hr < 0 {
            return hr;
        }

        hr = WindowFromAccessibleObject(focus_acc, core::ptr::addr_of_mut!(hwnd));
        if (hr < 0) || hwnd.is_null() {
            IAccessible_Release(focus_acc);
            return hr;
        }
    }

    hr = create_msaa_provider(
        focus_acc,
        focus_cid,
        hwnd,
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::addr_of_mut!(elprov),
    );
    IAccessible_Release(focus_acc);
    if hr >= 0 {
        *out_prov = impl_from_msaa_provider(elprov);
    }

    hr
}

unsafe extern "system" fn msaa_fragment_root_GetFocus(iface: *mut IRawElementProviderFragmentRoot, ret_val: *mut *mut IRawElementProviderFragment) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_fragment_root(iface);
    let mut prov: *mut msaa_provider;
    let mut prov2: *mut msaa_provider = core::ptr::null_mut();
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret_val = core::ptr::null_mut();
    if V_I4!(core::ptr::addr_of_mut!((*msaa_prov).cid)) != (CHILDID_SELF as i32) {
        return S_OK;
    }

    hr = create_msaa_provider((*msaa_prov).acc, (CHILDID_SELF) as LONG, (*msaa_prov).hwnd, (FALSE) as BOOL, (FALSE) as BOOL, &mut elprov);
    if hr < 0 {
        return hr;
    }

    prov = impl_from_msaa_provider(elprov);
    while msaa_acc_get_focus(prov, &mut prov2) >= 0 {
        if prov2.is_null()
            || msaa_check_acc_state_hres((*prov2).acc, (*prov2).cid, STATE_SYSTEM_INVISIBLE) != S_FALSE
            || (V_I4!(core::ptr::addr_of_mut!((*prov2).cid)) == (CHILDID_SELF as i32)
                && msaa_acc_iface_cmp((*prov).acc, (*prov2).acc) != 0)
        {
            if !prov2.is_null() {
                IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*prov2).IRawElementProviderSimple_iface));
            }

            if msaa_acc_iface_cmp((*prov).acc, (*msaa_prov).acc) != 0 && V_I4!(core::ptr::addr_of_mut!((*prov).cid)) == (CHILDID_SELF as i32) {
                IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*prov).IRawElementProviderSimple_iface));
                return S_OK;
            }
            break;
        }

        IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*prov).IRawElementProviderSimple_iface));
        prov = prov2;
    }

    hr = IRawElementProviderSimple_QueryInterface(core::ptr::addr_of_mut!((*prov).IRawElementProviderSimple_iface), &IID_IRawElementProviderFragment, ret_val as *mut *mut core::ffi::c_void);
    IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*prov).IRawElementProviderSimple_iface));
    hr
}

unsafe extern "C" fn impl_from_msaa_acc_provider(iface: *mut ILegacyIAccessibleProvider) -> *mut msaa_provider {
    CONTAINING_RECORD!(iface, msaa_provider, ILegacyIAccessibleProvider_iface)
}
unsafe extern "system" fn msaa_acc_provider_QueryInterface(
    iface: *mut ILegacyIAccessibleProvider,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_acc_provider(iface);
    return IRawElementProviderSimple_QueryInterface(
        core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn msaa_acc_provider_AddRef(iface: *mut ILegacyIAccessibleProvider) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_acc_provider(iface);
    return IRawElementProviderSimple_AddRef(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface));
}

unsafe extern "system" fn msaa_acc_provider_Release(iface: *mut ILegacyIAccessibleProvider) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_acc_provider(iface);
    return IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface));
}
unsafe extern "system" fn msaa_acc_provider_Select(
    iface: *mut ILegacyIAccessibleProvider,
    select_flags: LONG,
) -> HRESULT {
    // FIXME("%p, %#lx: stub!\n", iface, select_flags);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_DoDefaultAction(
    iface: *mut ILegacyIAccessibleProvider,
) -> HRESULT {
    // FIXME("%p: stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_SetValue(
    iface: *mut ILegacyIAccessibleProvider,
    val: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %p<%s>: stub!\n", iface, val, debugstr_w(val));
    E_NOTIMPL
}

unsafe extern "system" fn msaa_acc_provider_GetIAccessible(
    iface: *mut ILegacyIAccessibleProvider,
    out_acc: *mut *mut IAccessible,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_acc_provider(iface);

    *out_acc = core::ptr::null_mut();
    if msaa_acc_is_oleacc_proxy((*msaa_prov).acc) != 0 {
        return S_OK;
    }

    return IAccessible_QueryInterface((*msaa_prov).acc, &raw const IID_IAccessible, out_acc as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn msaa_acc_provider_get_ChildId(iface: *mut ILegacyIAccessibleProvider, out_cid: *mut i32) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_acc_provider(iface);

    *out_cid = V_I4!(&mut (*msaa_prov).cid);

    return S_OK;
}
unsafe extern "system" fn msaa_acc_provider_get_Name(
    iface: *mut ILegacyIAccessibleProvider,
    out_name: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_name);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_get_Value(
    iface: *mut ILegacyIAccessibleProvider,
    out_value: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_value);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_get_Description(
    iface: *mut ILegacyIAccessibleProvider,
    out_description: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_description);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_get_Role(
    iface: *mut ILegacyIAccessibleProvider,
    out_role: *mut DWORD,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_acc_provider(iface);
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    *out_role = 0;
    VariantInit(&mut v);
    hr = IAccessible_get_accRole((*msaa_prov).acc, (*msaa_prov).cid, &mut v);
    if ((hr) >= 0) && (V_VT!(&mut v)) as u32 == VT_I4 {
        *out_role = V_I4!(&mut v) as _;
    }

    return S_OK;
}
unsafe extern "system" fn msaa_acc_provider_get_State(
    iface: *mut ILegacyIAccessibleProvider,
    out_state: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_state);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_get_Help(
    iface: *mut ILegacyIAccessibleProvider,
    out_help: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_help);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_get_KeyboardShortcut(
    iface: *mut ILegacyIAccessibleProvider,
    out_kbd_shortcut: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_kbd_shortcut);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_GetSelection(
    iface: *mut ILegacyIAccessibleProvider,
    out_selected: *mut *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_selected);
    E_NOTIMPL
}
unsafe extern "system" fn msaa_acc_provider_get_DefaultAction(
    iface: *mut ILegacyIAccessibleProvider,
    out_default_action: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub!\n", iface, out_default_action);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_msaa_winevent_handler(
    iface: *mut IProxyProviderWinEventHandler,
) -> *mut msaa_provider {
    return CONTAINING_RECORD!(iface, msaa_provider, IProxyProviderWinEventHandler_iface);
}
unsafe extern "system" fn msaa_winevent_handler_QueryInterface(
    iface: *mut IProxyProviderWinEventHandler,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_winevent_handler(iface);
    return IRawElementProviderSimple_QueryInterface(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface), riid, ppv);
}

unsafe extern "system" fn msaa_winevent_handler_AddRef(iface: *mut IProxyProviderWinEventHandler) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_winevent_handler(iface);
    return IRawElementProviderSimple_AddRef(core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface));
}
unsafe extern "system" fn msaa_winevent_handler_Release(
    iface: *mut IProxyProviderWinEventHandler,
) -> ULONG {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_winevent_handler(iface);
    return IRawElementProviderSimple_Release(&raw mut (*msaa_prov).IRawElementProviderSimple_iface);
}

unsafe extern "system" fn msaa_winevent_handler_RespondToWinEvent(iface: *mut IProxyProviderWinEventHandler, event_id: DWORD, hwnd: HWND, objid: LONG, cid: LONG, event_sink: *mut IProxyProviderWinEventSink) -> HRESULT {
    let msaa_prov: *mut msaa_provider = impl_from_msaa_winevent_handler(iface);
    let mut hr: HRESULT;

    match ((event_id) as i32) as u32 {
        EVENT_SYSTEM_ALERT => {
            hr = IProxyProviderWinEventSink_AddAutomationEvent(event_sink, core::ptr::addr_of_mut!((*msaa_prov).IRawElementProviderSimple_iface), (UIA_SystemAlertEventId) as EVENTID);
            if hr < 0 {
                WARN!("AddAutomationEvent failed with hr %#lx\n", hr);
            }
        }

        __c if __c == EVENT_OBJECT_REORDER as u32 || __c == EVENT_OBJECT_SELECTION as u32 || __c == EVENT_OBJECT_NAMECHANGE as u32 || __c == EVENT_OBJECT_VALUECHANGE as u32 || __c == EVENT_OBJECT_HELPCHANGE as u32 || __c == EVENT_OBJECT_INVOKED as u32 => {
            FIXME!("WinEvent %ld currently unimplemented\n", event_id);
            return E_NOTIMPL;
        }

        _ => {}
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_msaa_provider(acc: *mut IAccessible, child_id: LONG, hwnd: HWND, root_acc_known: BOOL, is_root_acc: BOOL, elprov: *mut *mut IRawElementProviderSimple) -> HRESULT {
    let msaa_prov: *mut msaa_provider = calloc(1, core::mem::size_of::<msaa_provider>()) as *mut msaa_provider;

    if msaa_prov.is_null() {
        return E_OUTOFMEMORY;
    }

    (*msaa_prov).IRawElementProviderSimple_iface.lpVtbl = &raw const msaa_provider_vtbl;
    (*msaa_prov).IRawElementProviderFragment_iface.lpVtbl = &raw const msaa_fragment_vtbl;
    (*msaa_prov).IRawElementProviderFragmentRoot_iface.lpVtbl = &raw const msaa_fragment_root_vtbl;
    (*msaa_prov).ILegacyIAccessibleProvider_iface.lpVtbl = &raw const msaa_acc_provider_vtbl;
    (*msaa_prov).IProxyProviderWinEventHandler_iface.lpVtbl = &raw const msaa_winevent_handler_vtbl;
    (*msaa_prov).refcount = 1;
    variant_init_i4(&raw mut (*msaa_prov).cid, child_id as ::core::ffi::c_int);
    (*msaa_prov).acc = acc;
    IAccessible_AddRef(acc);
    (*msaa_prov).ia2 = msaa_acc_get_ia2(acc);

    if hwnd.is_null() {
        let mut hr: HRESULT = 0;

        hr = WindowFromAccessibleObject(acc, &raw mut (*msaa_prov).hwnd);
        if hr < 0 {
            WARN!("WindowFromAccessibleObject failed with hr %#lx\n", hr);
        }
    } else {
        (*msaa_prov).hwnd = hwnd;
    }

    if root_acc_known != 0 {
        (*msaa_prov).root_acc_check_ran = (TRUE as i32);
        (*msaa_prov).is_root_acc = is_root_acc;
    }

    *elprov = &raw mut (*msaa_prov).IRawElementProviderSimple_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn UiaProviderFromIAccessible(
    acc: *mut IAccessible,
    child_id: LONG,
    flags: DWORD,
    elprov: *mut *mut IRawElementProviderSimple,
) -> HRESULT {
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !elprov.is_null() {
        *elprov = core::ptr::null_mut();
    }

    if elprov.is_null() {
        return E_POINTER;
    }
    if acc.is_null() {
        return E_INVALIDARG;
    }

    if flags != UIA_PFIA_DEFAULT {
        return E_NOTIMPL;
    }

    if msaa_acc_is_oleacc_proxy(acc) != 0 {
        WARN!("Cannot wrap an oleacc proxy IAccessible!\n");
        return E_INVALIDARG;
    }

    hr = WindowFromAccessibleObject(acc, &mut hwnd);
    if hr < 0 {
        return hr;
    }
    if hwnd.is_null() {
        return E_FAIL;
    }

    create_msaa_provider(acc, child_id, hwnd, (FALSE) as BOOL, (FALSE) as BOOL, elprov)
}

unsafe extern "C" fn uia_get_hr_for_last_error() -> HRESULT {
    let last_err: DWORD = GetLastError();
    match last_err {
        ERROR_INVALID_WINDOW_HANDLE => {
            return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
        }
        ERROR_TIMEOUT => {
            return (UIA_E_TIMEOUT) as HRESULT;
        }
        _ => {
            return E_FAIL;
        }
    }
}

unsafe extern "C" fn uia_send_message_timeout(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    timeout: UINT,
    lres: *mut LRESULT,
) -> HRESULT {
    *lres = 0;
    if SendMessageTimeoutW(
        hwnd,
        msg,
        wparam,
        lparam,
        SMTO_NORMAL,
        timeout,
        lres as PDWORD_PTR,
    ) == 0
    {
        return uia_get_hr_for_last_error();
    }

    S_OK
}

unsafe extern "C" fn get_uia_control_type_for_hwnd(mut hwnd: HWND, mut control_type: *mut ::core::ffi::c_int) -> HRESULT {
    let mut style: LONG_PTR = 0;
    let mut ex_style: LONG_PTR = 0;
    *control_type = 0;
    ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
    if ex_style & WS_EX_APPWINDOW as LONG_PTR != 0 {
        *control_type = (UIA_WindowControlTypeId as i32);
        return S_OK;
    }
    SetLastError(NO_ERROR);
    style = GetWindowLongPtrW(hwnd, GWL_STYLE);
    if style == 0 && GetLastError() != NO_ERROR as DWORD {
        return uia_get_hr_for_last_error();
    }
    if style & WS_CAPTION as LONG_PTR != WS_CAPTION as LONG_PTR
        && (ex_style & WS_EX_TOOLWINDOW as LONG_PTR != 0 || style & WS_POPUP as LONG_PTR != 0)
    {
        *control_type = (UIA_PaneControlTypeId as i32);
        return S_OK;
    }
    if uia_is_top_level_hwnd(hwnd) == 0 {
        *control_type = (UIA_PaneControlTypeId as i32);
    } else {
        *control_type = (UIA_WindowControlTypeId as i32);
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_base_hwnd_provider(
    iface: *mut IRawElementProviderSimple,
) -> *mut base_hwnd_provider {
    CONTAINING_RECORD!(iface, base_hwnd_provider, IRawElementProviderSimple_iface)
}
unsafe extern "system" fn base_hwnd_provider_QueryInterface(iface: *mut IRawElementProviderSimple, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_provider(iface);

    *ppv = core::ptr::null_mut();
    if ((IsEqualIID!(riid, &raw const IID_IRawElementProviderSimple)) != 0) || ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0) {
        *ppv = iface as *mut core::ffi::c_void;
    } else if ((IsEqualIID!(riid, &raw const IID_IRawElementProviderFragment)) != 0) {
        *ppv = core::ptr::addr_of_mut!((*base_hwnd_prov).IRawElementProviderFragment_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IRawElementProviderSimple_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn base_hwnd_provider_AddRef(iface: *mut IRawElementProviderSimple) -> ULONG {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_provider(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*base_hwnd_prov).refcount as *mut LONG) as ULONG;

    return refcount;
}
unsafe extern "system" fn base_hwnd_provider_Release(iface: *mut IRawElementProviderSimple) -> ULONG {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_provider(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*base_hwnd_prov).refcount)) as ULONG;

    if refcount == 0 {
        free(base_hwnd_prov as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn base_hwnd_provider_get_ProviderOptions(
    iface: *mut IRawElementProviderSimple,
    ret_val: *mut ProviderOptions,
) -> HRESULT {
    *ret_val = ProviderOptions_ClientSideProvider;
    return S_OK;
}

unsafe extern "system" fn base_hwnd_provider_GetPatternProvider(
    iface: *mut IRawElementProviderSimple,
    pattern_id: PATTERNID,
    ret_val: *mut *mut IUnknown,
) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    E_NOTIMPL
}

unsafe extern "system" fn base_hwnd_provider_GetPropertyValue(iface: *mut IRawElementProviderSimple, prop_id: PROPERTYID, ret_val: *mut VARIANT) -> HRESULT {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_provider(iface);
    let mut hr: HRESULT = S_OK;

    VariantInit(ret_val);
    if IsWindow((*base_hwnd_prov).hwnd) == 0 {
        return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
    }

    match (prop_id) as u32 {
        UIA_ProviderDescriptionPropertyId => {
            (*ret_val).n1.n2.vt = VT_BSTR as VARTYPE;
            (*ret_val).n1.n2.n3.bstrVal = SysAllocString(RUSTCONV_WSTR_7301759B0CD4.as_ptr());
        }
        UIA_NativeWindowHandlePropertyId => {
            (*ret_val).n1.n2.vt = VT_I4 as VARTYPE;
            (*ret_val).n1.n2.n3.lVal = HandleToUlong!((*base_hwnd_prov).hwnd as *const core::ffi::c_void) as LONG;
        }
        UIA_ProcessIdPropertyId => {
            let mut pid: DWORD = 0;
            if GetWindowThreadProcessId((*base_hwnd_prov).hwnd, &mut pid) == 0 {
                return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
            }
            (*ret_val).n1.n2.vt = VT_I4 as VARTYPE;
            (*ret_val).n1.n2.n3.lVal = pid as LONG;
        }
        UIA_ClassNamePropertyId => {
            let mut buf: [WCHAR; 256] = [0; 256];
            if GetClassNameW((*base_hwnd_prov).hwnd, buf.as_mut_ptr(), ARRAY_SIZE!(buf) as core::ffi::c_int) == 0 {
                hr = uia_get_hr_for_last_error();
            } else {
                (*ret_val).n1.n2.vt = VT_BSTR as VARTYPE;
                (*ret_val).n1.n2.n3.bstrVal = SysAllocString(buf.as_ptr());
            }
        }
        UIA_NamePropertyId => {
            let mut lres: LRESULT = 0;
            (*ret_val).n1.n2.vt = VT_BSTR as VARTYPE;
            (*ret_val).n1.n2.n3.bstrVal = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
            hr = uia_send_message_timeout(
                (*base_hwnd_prov).hwnd,
                WM_GETTEXTLENGTH,
                0,
                0,
                UIA_DEFAULT_MSG_TIMEOUT,
                &mut lres,
            );
            if hr < 0 || lres == 0 {
                // break
            } else if SysReAllocStringLen(&mut (*ret_val).n1.n2.n3.bstrVal, core::ptr::null(), lres as UINT) == 0 {
                hr = E_OUTOFMEMORY;
            } else {
                hr = uia_send_message_timeout(
                    (*base_hwnd_prov).hwnd,
                    WM_GETTEXT,
                    SysStringLen((*ret_val).n1.n2.n3.bstrVal).wrapping_add(1) as WPARAM,
                    (*ret_val).n1.n2.n3.bstrVal as LPARAM,
                    UIA_DEFAULT_MSG_TIMEOUT,
                    &mut lres,
                );
            }
        }
        UIA_ControlTypePropertyId => {
            let mut control_type: core::ffi::c_int = 0;
            hr = get_uia_control_type_for_hwnd((*base_hwnd_prov).hwnd, &mut control_type);
            if hr >= 0 {
                (*ret_val).n1.n2.vt = VT_I4 as VARTYPE;
                (*ret_val).n1.n2.n3.lVal = control_type as LONG;
            }
        }
        _ => {}
    }

    if hr < 0 {
        VariantClear(ret_val);
    }

    hr
}
unsafe extern "system" fn base_hwnd_provider_get_HostRawElementProvider(iface: *mut IRawElementProviderSimple, ret_val: *mut *mut IRawElementProviderSimple) -> HRESULT {
    let _ = iface;
    *ret_val = core::ptr::null_mut();
    S_OK
}

unsafe extern "C" fn impl_from_base_hwnd_fragment(
    iface: *mut IRawElementProviderFragment,
) -> *mut base_hwnd_provider {
    return CONTAINING_RECORD!(iface, base_hwnd_provider, IRawElementProviderFragment_iface);
}

unsafe extern "system" fn base_hwnd_fragment_QueryInterface(
    iface: *mut IRawElementProviderFragment,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_fragment(iface);
    return IRawElementProviderSimple_QueryInterface(
        core::ptr::addr_of_mut!((*base_hwnd_prov).IRawElementProviderSimple_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn base_hwnd_fragment_AddRef(iface: *mut IRawElementProviderFragment) -> ULONG {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_fragment(iface);
    return IRawElementProviderSimple_AddRef(&raw mut (*base_hwnd_prov).IRawElementProviderSimple_iface);
}

unsafe extern "system" fn base_hwnd_fragment_Release(iface: *mut IRawElementProviderFragment) -> ULONG {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_fragment(iface);
    return IRawElementProviderSimple_Release(core::ptr::addr_of_mut!((*base_hwnd_prov).IRawElementProviderSimple_iface));
}

unsafe extern "system" fn base_hwnd_fragment_Navigate(
    iface: *mut IRawElementProviderFragment,
    direction: NavigateDirection,
    ret_val: *mut *mut IRawElementProviderFragment,
) -> HRESULT {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_fragment(iface);
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    *ret_val = core::ptr::null_mut();

    match direction as u32 {
        0 => {
            let mut parent: HWND = core::ptr::null_mut();
            let mut owner: HWND = core::ptr::null_mut();

            if uia_is_top_level_hwnd((*base_hwnd_prov).hwnd) != 0
                && {
                    owner = GetWindow((*base_hwnd_prov).hwnd, GW_OWNER as u32);
                    !owner.is_null()
                }
            {
                parent = owner;
            } else {
                parent = GetAncestor((*base_hwnd_prov).hwnd, GA_PARENT as u32);
            }

            if !parent.is_null() {
                hr = create_base_hwnd_provider(parent, &mut elprov);
            }
        }
        3 | 4 | 2 | 1 => {
            ERR!("Unimplemented NavigateDirection %d\n", direction as u32);
            return E_NOTIMPL;
        }
        _ => {
            ERR!("Invalid NavigateDirection %d\n", direction as u32);
            return E_INVALIDARG;
        }
    }

    if !elprov.is_null() {
        hr = IRawElementProviderSimple_QueryInterface(
            elprov,
            &IID_IRawElementProviderFragment,
            ret_val as *mut *mut core::ffi::c_void,
        );
        IRawElementProviderSimple_Release(elprov);
    }

    hr
}

unsafe extern "system" fn base_hwnd_fragment_GetRuntimeId(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut *mut SAFEARRAY,
) -> HRESULT {
    let _ = iface;
    *ret_val = core::ptr::null_mut();
    E_NOTIMPL
}

unsafe extern "system" fn base_hwnd_fragment_get_BoundingRectangle(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut UiaRect,
) -> HRESULT {
    let base_hwnd_prov: *mut base_hwnd_provider = impl_from_base_hwnd_fragment(iface);
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    memset(ret_val as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<UiaRect>());

    /* Top level minimized window - Return empty rect. */
    if uia_is_top_level_hwnd((*base_hwnd_prov).hwnd) != 0 && IsIconic((*base_hwnd_prov).hwnd) != 0 {
        return S_OK;
    }

    if GetWindowRect((*base_hwnd_prov).hwnd, &mut rect) == 0 {
        return uia_get_hr_for_last_error();
    }

    (*ret_val).left = rect.left as f64;
    (*ret_val).top = rect.top as f64;
    (*ret_val).width = (rect.right - rect.left) as f64;
    (*ret_val).height = (rect.bottom - rect.top) as f64;

    return S_OK;
}

unsafe extern "system" fn base_hwnd_fragment_GetEmbeddedFragmentRoots(iface: *mut IRawElementProviderFragment, ret_val: *mut *mut SAFEARRAY) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    return S_OK;
}
unsafe extern "system" fn base_hwnd_fragment_SetFocus(
    iface: *mut IRawElementProviderFragment,
) -> HRESULT {
    // FIXME("%p: stub!\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn base_hwnd_fragment_get_FragmentRoot(
    iface: *mut IRawElementProviderFragment,
    ret_val: *mut *mut IRawElementProviderFragmentRoot,
) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_base_hwnd_provider(hwnd: HWND, elprov: *mut *mut IRawElementProviderSimple) -> HRESULT {
    let mut base_hwnd_prov: *mut base_hwnd_provider = core::ptr::null_mut();

    *elprov = core::ptr::null_mut();

    if hwnd.is_null() {
        return E_INVALIDARG;
    }

    if IsWindow(hwnd) == 0 {
        return (UIA_E_ELEMENTNOTAVAILABLE) as HRESULT;
    }

    base_hwnd_prov = calloc(1, core::mem::size_of::<base_hwnd_provider>()) as *mut base_hwnd_provider;
    if base_hwnd_prov.is_null() {
        return E_OUTOFMEMORY;
    }

    (*base_hwnd_prov).IRawElementProviderSimple_iface.lpVtbl = &base_hwnd_provider_vtbl;
    (*base_hwnd_prov).IRawElementProviderFragment_iface.lpVtbl = &base_hwnd_fragment_vtbl;
    (*base_hwnd_prov).refcount = 1;
    (*base_hwnd_prov).hwnd = hwnd;
    *elprov = &mut (*base_hwnd_prov).IRawElementProviderSimple_iface;

    return S_OK;
}

unsafe extern "C" fn uia_runtime_id_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> i32 {
    let prov_entry: *mut uia_provider_thread_map_entry = (entry as *mut i8).offset(-(0 as isize)) as *mut uia_provider_thread_map_entry;
    return uia_compare_safearrays((*prov_entry).runtime_id, key as *mut SAFEARRAY, UIAutomationType_IntArray as i32);
}
#[no_mangle]
pub unsafe extern "C" fn uia_provider_thread_remove_node(node: HUIANODE) {
    let node_data: *mut uia_node = impl_from_IWineUiaNode(node as *mut IWineUiaNode);

    EnterCriticalSection(&raw mut provider_thread_cs);

    list_remove(&raw mut (*node_data).prov_thread_list_entry);
    list_init(&raw mut (*node_data).prov_thread_list_entry);
    if list_empty(&raw mut (*node_data).node_map_list_entry) == 0 {
        list_remove(&raw mut (*node_data).node_map_list_entry);
        list_init(&raw mut (*node_data).node_map_list_entry);
        if list_empty(&raw mut (*(*node_data).map).nodes_list) != 0 {
            rb_remove(&raw mut provider_thread.node_map, &raw mut (*(*node_data).map).entry);
            SafeArrayDestroy((*(*node_data).map).runtime_id);
            free((*node_data).map as *mut ::core::ffi::c_void);
        }
        (*node_data).map = ::core::ptr::null_mut();
    }

    LeaveCriticalSection(&raw mut provider_thread_cs);
}

unsafe extern "C" fn uia_provider_thread_disconnect_node(sa: *mut SAFEARRAY) {
    let mut rb_entry: *mut rb_entry = core::ptr::null_mut::<rb_entry>();

    EnterCriticalSection(core::ptr::addr_of_mut!(provider_thread_cs));

    'exit: {
        /* Provider thread hasn't been started, no nodes to disconnect. */
        if provider_thread.ref_ == 0 {
            break 'exit;
        }

        rb_entry = rb_get(core::ptr::addr_of_mut!(provider_thread.node_map), sa as *const core::ffi::c_void);
        if !rb_entry.is_null() {
            let mut prov_map: *mut uia_provider_thread_map_entry = core::ptr::null_mut::<uia_provider_thread_map_entry>();
            let mut cursor: *mut list = core::ptr::null_mut::<list>();
            let mut cursor2: *mut list = core::ptr::null_mut::<list>();
            let mut node_data: *mut uia_node = core::ptr::null_mut::<uia_node>();

            prov_map = (rb_entry as *mut core::ffi::c_char)
                .offset(-(0 as core::ffi::c_ulonglong as isize))
                as *mut uia_provider_thread_map_entry;
            cursor = (*prov_map).nodes_list.next;
            cursor2 = (*cursor).next;
            while cursor != core::ptr::addr_of_mut!((*prov_map).nodes_list) {
                node_data = (cursor as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(uia_node, node_map_list_entry)
                        as core::ffi::c_ulonglong as isize),
                ) as *mut uia_node;

                list_remove(cursor);
                list_remove(core::ptr::addr_of_mut!((*node_data).prov_thread_list_entry));
                list_init(core::ptr::addr_of_mut!((*node_data).prov_thread_list_entry));
                list_init(core::ptr::addr_of_mut!((*node_data).node_map_list_entry));
                (*node_data).map = core::ptr::null_mut::<uia_provider_thread_map_entry>();

                IWineUiaNode_disconnect(core::ptr::addr_of_mut!((*node_data).IWineUiaNode_iface));

                cursor = cursor2;
                cursor2 = (*cursor).next;
            }

            rb_remove(core::ptr::addr_of_mut!(provider_thread.node_map), core::ptr::addr_of_mut!((*prov_map).entry));
            SafeArrayDestroy((*prov_map).runtime_id);
            free(prov_map as *mut core::ffi::c_void);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(provider_thread_cs));
}

unsafe extern "C" fn uia_provider_thread_add_node(node: HUIANODE, rt_id: *mut SAFEARRAY) -> HRESULT {
    let node_data: *mut uia_node = impl_from_IWineUiaNode(node as *mut IWineUiaNode);
    let prov_type: ::core::ffi::c_int = get_node_provider_type_at_idx(node_data, 0);
    let mut prov_data: *mut uia_provider = ::core::ptr::null_mut::<uia_provider>();
    let mut hr: HRESULT = S_OK;

    prov_data = impl_from_IWineUiaProvider((*node_data).prov[prov_type as usize]);
    (*node_data).nested_node = {
        (*prov_data).return_nested_node = {
            (*prov_data).refuse_hwnd_node_providers = (TRUE as i32);
            (*prov_data).refuse_hwnd_node_providers
        };
        (*prov_data).return_nested_node
    };

    EnterCriticalSection(&raw mut provider_thread_cs);
    list_add_tail(&raw mut provider_thread.nodes_list, &raw mut (*node_data).prov_thread_list_entry);

    /* If we have a runtime ID, create an entry in the rb tree. */
    if !rt_id.is_null() {
        let mut prov_map: *mut uia_provider_thread_map_entry = ::core::ptr::null_mut();
        let rb_entry: *mut rb_entry = rb_get(&raw mut provider_thread.node_map, rt_id as *const ::core::ffi::c_void);

        'exit: {
            if !rb_entry.is_null() {
                prov_map = (rb_entry as *mut ::core::ffi::c_char)
                    .offset(-(0 as ::core::ffi::c_ulonglong as isize))
                    as *mut uia_provider_thread_map_entry;
            } else {
                prov_map = calloc(
                    1,
                    ::core::mem::size_of::<uia_provider_thread_map_entry>(),
                ) as *mut uia_provider_thread_map_entry;
                if prov_map.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'exit;
                }

                hr = SafeArrayCopy(rt_id, &raw mut (*prov_map).runtime_id);
                if hr < 0 {
                    free(prov_map as *mut ::core::ffi::c_void);
                    break 'exit;
                }
                list_init(&raw mut (*prov_map).nodes_list);
                rb_put(
                    &raw mut provider_thread.node_map,
                    (*prov_map).runtime_id as *const ::core::ffi::c_void,
                    &raw mut (*prov_map).entry,
                );
            }

            list_add_tail(&raw mut (*prov_map).nodes_list, &raw mut (*node_data).node_map_list_entry);
            (*node_data).map = prov_map;
        }
    }

    LeaveCriticalSection(&raw mut provider_thread_cs);

    hr
}

unsafe extern "system" fn uia_provider_thread_msg_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_GET_OBJECT_UIA_NODE => {
            let rt_id: *mut SAFEARRAY = wparam as *mut SAFEARRAY;
            let node: HUIANODE = lparam as HUIANODE;
            let mut lr: LRESULT;

            if uia_provider_thread_add_node(node, rt_id) < 0 {
                WARN!("Failed to add node %p to provider thread list.\n", node);
                return 0;
            }

            /*
             * LresultFromObject returns an index into the global atom string table,
             * which has a valid range of 0xc000-0xffff.
             */
            lr = LresultFromObject(&raw const IID_IWineUiaNode, 0, node as LPUNKNOWN);
            if lr > 0xffff || lr < 0xc000 {
                WARN!("Got invalid lresult %Ix\n", lr);
                lr = 0;
            }

            return lr;
        }

        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn uia_provider_thread_proc(arg: *mut core::ffi::c_void) -> DWORD {
    let initialized_event: HANDLE = arg as HANDLE;
    let mut hwnd: HWND;
    let mut msg: MSG = core::mem::zeroed();

    CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED);
    hwnd = CreateWindowW!(
        RUSTCONV_WSTR_0639853DD20F.as_ptr(),
        core::ptr::null(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hwnd.is_null() {
        WARN!("CreateWindow failed: %ld\n", GetLastError());
        CoUninitialize();
        FreeLibraryAndExitThread(huia_module, 1);
    }

    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, uia_provider_thread_msg_proc as LONG_PTR);
    provider_thread.hwnd = hwnd;

    /* Initialization complete, thread can now process window messages. */
    SetEvent(initialized_event);

    while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) != 0 {
        if msg.message == WM_UIA_PROVIDER_THREAD_STOP {
            break;
        }
        TranslateMessage(&mut msg);
        DispatchMessageW(&mut msg);
    }

    DestroyWindow(hwnd);
    CoUninitialize();
    FreeLibraryAndExitThread(huia_module, 0);
}

unsafe extern "C" fn uia_start_provider_thread() -> BOOL {
    let mut started: BOOL = (TRUE) as BOOL;

    EnterCriticalSection(&raw mut provider_thread_cs);
    provider_thread.ref_ += 1;
    if provider_thread.ref_ == 1 {
        let mut ready_event: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut events: [HANDLE; 2] =
            [::core::ptr::null_mut::<::core::ffi::c_void>(); 2];
        let mut hmodule: HMODULE = ::core::ptr::null_mut::<HINSTANCE__>();
        let mut wait_obj: DWORD = 0;

        /* Increment DLL reference count. */
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS as DWORD,
            uia_start_provider_thread as *const u16,
            &raw mut hmodule,
        );

        list_init(&raw mut provider_thread.nodes_list);
        rb_init(
            &raw mut provider_thread.node_map,
            Some(uia_runtime_id_compare as unsafe extern "C" fn(*const ::core::ffi::c_void, *const rb_entry) -> ::core::ffi::c_int),
        );
        ready_event = CreateEventW(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            ::core::ptr::null::<WCHAR>(),
        );
        events[0 as usize] = ready_event;
        provider_thread.hthread = CreateThread(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            0 as DWORD,
            Some(uia_provider_thread_proc),
            ready_event as PVOID,
            0 as DWORD,
            ::core::ptr::null_mut::<DWORD>(),
        );
        if provider_thread.hthread.is_null() {
            FreeLibrary(hmodule);
            started = (FALSE) as BOOL;
        } else {
            events[1 as usize] = provider_thread.hthread;
            wait_obj = WaitForMultipleObjects(
                2 as DWORD,
                &raw mut events as *mut HANDLE,
                FALSE as BOOL,
                INFINITE as DWORD,
            );
            if wait_obj != WAIT_OBJECT_0 as DWORD {
                CloseHandle(provider_thread.hthread);
                started = (FALSE) as BOOL;
            }
        }

        // exit:
        CloseHandle(ready_event);
        if started == 0 {
            WARN!("Failed to start provider thread\n");
            memset(
                &raw mut provider_thread as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<uia_provider_thread>() as size_t,
            );
        }
    }

    LeaveCriticalSection(&raw mut provider_thread_cs);
    return started;
}
#[no_mangle]
pub unsafe extern "C" fn uia_stop_provider_thread() {
    EnterCriticalSection(core::ptr::addr_of_mut!(provider_thread_cs));
    provider_thread.ref_ -= 1;
    if provider_thread.ref_ == 0 {
        PostMessageW(
            provider_thread.hwnd,
            WM_UIA_PROVIDER_THREAD_STOP as u32,
            WM_UIA_PROVIDER_THREAD_STOP as WPARAM,
            0 as LPARAM,
        );
        CloseHandle(provider_thread.hthread);
        if list_empty(core::ptr::addr_of_mut!(provider_thread.nodes_list)) == 0 {
            ERR!("Provider thread shutdown with nodes still in the list\n");
        }
        memset(
            core::ptr::addr_of_mut!(provider_thread) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<uia_provider_thread>(),
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(provider_thread_cs));
}
#[no_mangle]
pub unsafe extern "C" fn uia_lresult_from_node(huianode: HUIANODE) -> LRESULT {
    let mut rt_id: *mut SAFEARRAY = core::ptr::null_mut();
    let mut lr: LRESULT = 0;
    let mut hr: HRESULT;

    hr = UiaGetRuntimeId(huianode, &mut rt_id);
    if (hr >= 0) && uia_start_provider_thread() != 0 {
        lr = SendMessageW(provider_thread.hwnd, WM_GET_OBJECT_UIA_NODE as UINT, rt_id as WPARAM, huianode as LPARAM);
    }

    if hr < 0 {
        WARN!("UiaGetRuntimeId failed with hr %#lx\n", hr);
    }

    /*
     * LresultFromObject increases refcnt by 1. If LresultFromObject
     * failed or wasn't called, this is expected to release the node.
     */
    UiaNodeRelease(huianode);
    SafeArrayDestroy(rt_id);
    return lr;
}

#[no_mangle]
pub unsafe extern "system" fn UiaReturnRawElementProvider(
    hwnd: HWND,
    wparam: WPARAM,
    lparam: LPARAM,
    elprov: *mut IRawElementProviderSimple,
) -> LRESULT {
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if wparam == 0 && lparam == 0 && elprov.is_null() {
        return 0;
    }

    if lparam != (UiaRootObjectId as LPARAM) {
        return 0;
    }

    hr = create_uia_node_from_elprov(elprov, &mut node, (FALSE) as BOOL, 0);
    if hr < 0 {
        WARN!("Failed to create HUIANODE with hr %#lx\n", hr);
        return 0;
    }

    uia_lresult_from_node(node)
}

#[no_mangle]
pub unsafe extern "system" fn UiaDisconnectProvider(elprov: *mut IRawElementProviderSimple) -> HRESULT {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = create_uia_node_from_elprov(elprov, &mut node, (FALSE) as BOOL, 0);
    if hr < 0 {
        return hr;
    }

    hr = UiaGetRuntimeId(node, &mut sa);
    UiaNodeRelease(node);
    if hr < 0 {
        return hr;
    }

    if sa.is_null() {
        return E_INVALIDARG;
    }

    uia_provider_thread_disconnect_node(sa);

    SafeArrayDestroy(sa);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaDisconnectAllProviders() -> HRESULT {
    let mut rb_entry: *mut rb_entry;

    EnterCriticalSection(&raw mut provider_thread_cs);
    while provider_thread.ref_ != 0 && {
        rb_entry = rb_head(provider_thread.node_map.root);
        !rb_entry.is_null()
    } {
        uia_provider_thread_disconnect_node(
            (*(RB_ENTRY_VALUE!(rb_entry, uia_provider_thread_map_entry, entry))).runtime_id,
        );
    }
    LeaveCriticalSection(&raw mut provider_thread_cs);

    S_OK
}

// COM vtable tables — generated from uia_provider.c by vtbl_gen.py
/// uia_provider.c:793 `static const IRawElementProviderSimpleVtbl msaa_provider_vtbl`  (slot order: rust:types_amd64.rs)
pub static msaa_provider_vtbl: IRawElementProviderSimpleVtbl = IRawElementProviderSimpleVtbl {
    QueryInterface: Some(msaa_provider_QueryInterface),
    AddRef: Some(msaa_provider_AddRef),
    Release: Some(msaa_provider_Release),
    get_ProviderOptions: Some(msaa_provider_get_ProviderOptions),
    GetPatternProvider: Some(msaa_provider_GetPatternProvider),
    GetPropertyValue: Some(msaa_provider_GetPropertyValue),
    get_HostRawElementProvider: Some(msaa_provider_get_HostRawElementProvider),
};

/// uia_provider.c:1045 `static const IRawElementProviderFragmentVtbl msaa_fragment_vtbl`  (slot order: rust:types_amd64.rs)
pub static msaa_fragment_vtbl: IRawElementProviderFragmentVtbl = IRawElementProviderFragmentVtbl {
    QueryInterface: Some(msaa_fragment_QueryInterface),
    AddRef: Some(msaa_fragment_AddRef),
    Release: Some(msaa_fragment_Release),
    Navigate: Some(msaa_fragment_Navigate),
    GetRuntimeId: Some(msaa_fragment_GetRuntimeId),
    get_BoundingRectangle: Some(msaa_fragment_get_BoundingRectangle),
    GetEmbeddedFragmentRoots: Some(msaa_fragment_GetEmbeddedFragmentRoots),
    SetFocus: Some(msaa_fragment_SetFocus),
    get_FragmentRoot: Some(msaa_fragment_get_FragmentRoot),
};

/// uia_provider.c:1209 `static const IRawElementProviderFragmentRootVtbl msaa_fragment_root_vtbl`  (slot order: rust:types_amd64.rs)
pub static msaa_fragment_root_vtbl: IRawElementProviderFragmentRootVtbl = IRawElementProviderFragmentRootVtbl {
    QueryInterface: Some(msaa_fragment_root_QueryInterface),
    AddRef: Some(msaa_fragment_root_AddRef),
    Release: Some(msaa_fragment_root_Release),
    ElementProviderFromPoint: Some(msaa_fragment_root_ElementProviderFromPoint),
    GetFocus: Some(msaa_fragment_root_GetFocus),
};

/// uia_provider.c:1355 `static const ILegacyIAccessibleProviderVtbl msaa_acc_provider_vtbl`  (slot order: rust:types_amd64.rs)
pub static msaa_acc_provider_vtbl: ILegacyIAccessibleProviderVtbl = ILegacyIAccessibleProviderVtbl {
    QueryInterface: Some(msaa_acc_provider_QueryInterface),
    AddRef: Some(msaa_acc_provider_AddRef),
    Release: Some(msaa_acc_provider_Release),
    Select: Some(msaa_acc_provider_Select),
    DoDefaultAction: Some(msaa_acc_provider_DoDefaultAction),
    SetValue: Some(msaa_acc_provider_SetValue),
    GetIAccessible: Some(msaa_acc_provider_GetIAccessible),
    get_ChildId: Some(msaa_acc_provider_get_ChildId),
    get_Name: Some(msaa_acc_provider_get_Name),
    get_Value: Some(msaa_acc_provider_get_Value),
    get_Description: Some(msaa_acc_provider_get_Description),
    get_Role: Some(msaa_acc_provider_get_Role),
    get_State: Some(msaa_acc_provider_get_State),
    get_Help: Some(msaa_acc_provider_get_Help),
    get_KeyboardShortcut: Some(msaa_acc_provider_get_KeyboardShortcut),
    GetSelection: Some(msaa_acc_provider_GetSelection),
    get_DefaultAction: Some(msaa_acc_provider_get_DefaultAction),
};

/// uia_provider.c:1436 `static const IProxyProviderWinEventHandlerVtbl msaa_winevent_handler_vtbl`  (slot order: rust:types_amd64.rs)
pub static msaa_winevent_handler_vtbl: IProxyProviderWinEventHandlerVtbl = IProxyProviderWinEventHandlerVtbl {
    QueryInterface: Some(msaa_winevent_handler_QueryInterface),
    AddRef: Some(msaa_winevent_handler_AddRef),
    Release: Some(msaa_winevent_handler_Release),
    RespondToWinEvent: Some(msaa_winevent_handler_RespondToWinEvent),
};

/// uia_provider.c:1758 `static const IRawElementProviderSimpleVtbl base_hwnd_provider_vtbl`  (slot order: rust:types_amd64.rs)
pub static base_hwnd_provider_vtbl: IRawElementProviderSimpleVtbl = IRawElementProviderSimpleVtbl {
    QueryInterface: Some(base_hwnd_provider_QueryInterface),
    AddRef: Some(base_hwnd_provider_AddRef),
    Release: Some(base_hwnd_provider_Release),
    get_ProviderOptions: Some(base_hwnd_provider_get_ProviderOptions),
    GetPatternProvider: Some(base_hwnd_provider_GetPatternProvider),
    GetPropertyValue: Some(base_hwnd_provider_GetPropertyValue),
    get_HostRawElementProvider: Some(base_hwnd_provider_get_HostRawElementProvider),
};

/// uia_provider.c:1903 `static const IRawElementProviderFragmentVtbl base_hwnd_fragment_vtbl`  (slot order: rust:types_amd64.rs)
pub static base_hwnd_fragment_vtbl: IRawElementProviderFragmentVtbl = IRawElementProviderFragmentVtbl {
    QueryInterface: Some(base_hwnd_fragment_QueryInterface),
    AddRef: Some(base_hwnd_fragment_AddRef),
    Release: Some(base_hwnd_fragment_Release),
    Navigate: Some(base_hwnd_fragment_Navigate),
    GetRuntimeId: Some(base_hwnd_fragment_GetRuntimeId),
    get_BoundingRectangle: Some(base_hwnd_fragment_get_BoundingRectangle),
    GetEmbeddedFragmentRoots: Some(base_hwnd_fragment_GetEmbeddedFragmentRoots),
    SetFocus: Some(base_hwnd_fragment_SetFocus),
    get_FragmentRoot: Some(base_hwnd_fragment_get_FragmentRoot),
};
