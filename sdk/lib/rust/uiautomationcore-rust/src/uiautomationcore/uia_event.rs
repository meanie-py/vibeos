use crate::uiautomationcore::uia_client::UiaGetRuntimeId;
use crate::uiautomationcore::uia_client::UiaGetUpdatedCache;
use crate::uiautomationcore::uia_client::UiaHasServerSideProvider;
use crate::uiautomationcore::uia_ids::UiaLookupId;
use crate::uiautomationcore::uia_client::UiaNodeFromHandle;
use crate::uiautomationcore::uia_client::UiaNodeRelease;
use crate::uiautomationcore::uia_client::attach_event_to_uia_node;
use crate::uiautomationcore::uia_client::clone_uia_node;
use crate::uiautomationcore::uia_provider::create_msaa_provider;
use crate::uiautomationcore::uia_client::create_uia_node_from_elprov;
use crate::uiautomationcore::uia_utils::get_interface_in_git;
use crate::uiautomationcore::uia_client::get_node_provider_type_at_idx;
use crate::uiautomationcore::uia_client::navigate_uia_node;
use crate::uiautomationcore::uia_utils::register_interface_in_git;
use crate::uiautomationcore::uia_client::respond_to_win_event_on_node_provider;
use crate::uiautomationcore::uia_utils::uia_cache_request_clone;
use crate::uiautomationcore::uia_utils::uia_cache_request_destroy;
use crate::uiautomationcore::uia_com_client::uia_com_win_event_callback;
use crate::uiautomationcore::uia_utils::uia_compare_safearrays;
use crate::uiautomationcore::uia_client::uia_condition_check;
use crate::uiautomationcore::uia_client::uia_condition_matched;
use crate::uiautomationcore::uia_ids::uia_event_info_from_id;
use crate::uiautomationcore::uia_utils::uia_hwnd_is_visible;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_add_hwnd;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_check_hwnd;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_destroy;
use crate::uiautomationcore::uia_utils::uia_hwnd_map_init;
use crate::uiautomationcore::uia_provider::uia_lresult_from_node;
use crate::uiautomationcore::uia_client::uia_node_from_lresult;
use crate::uiautomationcore::uia_client::uia_node_lresult_release;
use crate::uiautomationcore::uia_utils::unregister_interface_in_git;
use crate::uiautomationcore::uia_utils::write_runtime_id_base;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0639853DD20F: [u16; 8] = [0x004Du16, 0x0065, 0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0000];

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

static mut uia_desktop_node_rt_id: *mut SAFEARRAY =
    ::core::ptr::null::<SAFEARRAY>() as *mut SAFEARRAY;

static mut uia_event_map: uia_event_map = uia_event_map {
    event_map: rb_tree {
        compare: None,
        root: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
    },
    event_count: 0,
    serverside_event_map: rb_tree {
        compare: None,
        root: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
    },
    serverside_event_count: 0,
};

static mut event_map_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut event_map_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut event_map_cs_debug.ProcessLocksList,
            Blink: &raw mut event_map_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut event_map_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const event_map_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut event_thread: uia_event_thread = uia_event_thread {
    hthread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    hwnd: ::core::ptr::null::<HWND__>() as *mut HWND__,
    ref_: 0,
    event_queue: ::core::ptr::null::<list>() as *mut list,
    hook: ::core::ptr::null::<HWINEVENTHOOK__>() as *mut HWINEVENTHOOK__,
};

static mut event_thread_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut event_thread_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut event_thread_cs_debug.ProcessLocksList,
            Blink: &raw mut event_thread_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut event_thread_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const event_thread_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_event_map {
    pub event_map: rb_tree,
    pub event_count: LONG,
    pub serverside_event_map: rb_tree,
    pub serverside_event_count: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_event_map_entry {
    pub entry: rb_entry,
    pub refs: LONG,
    pub event_id: core::ffi::c_int,
    pub events_list: list,
    pub serverside_events_list: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_event_identifier {
    pub event_cookie: LONG,
    pub proc_id: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct event_sink_event {
    pub event_sink_list_entry: list,
    pub elprov: *mut IRawElementProviderSimple,
    pub args: *mut uia_event_args,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_proxy_win_event_sink {
    pub IProxyProviderWinEventSink_iface: IProxyProviderWinEventSink,
    pub ref_: LONG,
    pub event_id: core::ffi::c_int,
    pub marshal: *mut IUnknown,
    pub sink_defunct: LONG,
    pub sink_events: list,
}

pub static uia_proxy_event_sink_vtbl: IProxyProviderWinEventSinkVtbl = IProxyProviderWinEventSinkVtbl {
    QueryInterface: Some(uia_proxy_win_event_sink_QueryInterface),
    AddRef: Some(uia_proxy_win_event_sink_AddRef),
    Release: Some(uia_proxy_win_event_sink_Release),
    AddAutomationPropertyChangedEvent: Some(uia_proxy_win_event_sink_AddAutomationPropertyChangedEvent),
    AddAutomationEvent: Some(uia_proxy_win_event_sink_AddAutomationEvent),
    AddStructureChangedEvent: Some(uia_proxy_win_event_sink_AddStructureChangedEvent),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_event_thread {
    pub hthread: HANDLE,
    pub hwnd: HWND,
    pub ref_: LONG,
    pub event_queue: *mut list,
    pub hook: HWINEVENTHOOK,
}

pub const WM_UIA_EVENT_THREAD_STOP: u32 = WM_USER + 1;
pub const WM_UIA_EVENT_THREAD_PROCESS_QUEUE: u32 = WM_USER + 2;

pub const QUEUE_EVENT_TYPE_SERVERSIDE: core::ffi::c_int = 0;
pub const QUEUE_EVENT_TYPE_CLIENTSIDE: core::ffi::c_int = 1;
pub const QUEUE_EVENT_TYPE_WIN_EVENT: core::ffi::c_int = 2;
pub type uia_queue_event_type = core::ffi::c_int;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_queue_event {
    pub event_queue_entry: list,
    pub queue_event_type: core::ffi::c_int,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_queue_uia_event {
    pub queue_entry: uia_queue_event,
    pub args: *mut uia_event_args,
    pub event: *mut uia_event,
    pub u: uia_queue_uia_event_u,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union uia_queue_uia_event_u {
    pub serverside: uia_queue_uia_event_serverside,
    pub clientside: uia_queue_uia_event_clientside,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uia_queue_uia_event_serverside {
    pub node: HUIANODE,
    pub nav_start_node: HUIANODE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uia_queue_uia_event_clientside {
    pub node: LRESULT,
    pub nav_start_node: LRESULT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_queue_win_event {
    pub queue_entry: uia_queue_event,
    pub hook: HWINEVENTHOOK,
    pub event_id: DWORD,
    pub hwnd: HWND,
    pub obj_id: LONG,
    pub child_id: LONG,
    pub thread_id: DWORD,
    pub event_time: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_elprov_event_data {
    pub elprov: *mut IRawElementProviderSimple,
    pub args: *mut uia_event_args,
    pub clientside_only: BOOL,
    pub rt_id: *mut SAFEARRAY,
    pub node: HUIANODE,
}

pub static uia_event_vtbl: IWineUiaEventVtbl = IWineUiaEventVtbl {
    QueryInterface: Some(uia_event_QueryInterface),
    AddRef: Some(uia_event_AddRef),
    Release: Some(uia_event_Release),
    advise_events: Some(uia_event_advise_events),
    set_event_data: Some(uia_event_set_event_data),
    raise_event: Some(uia_event_raise_event),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_event_adviser {
    pub IWineUiaEventAdviser_iface: IWineUiaEventAdviser,
    pub ref_: LONG,
    pub advise_events: *mut IRawElementProviderAdviseEvents,
    pub git_cookie: DWORD,
}

pub static uia_event_adviser_vtbl: IWineUiaEventAdviserVtbl = IWineUiaEventAdviserVtbl {
    QueryInterface: Some(uia_event_adviser_QueryInterface),
    AddRef: Some(uia_event_adviser_AddRef),
    Release: Some(uia_event_adviser_Release),
    advise: Some(uia_event_adviser_advise),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_serverside_event_adviser {
    pub IWineUiaEventAdviser_iface: IWineUiaEventAdviser,
    pub ref_: LONG,
    pub event_iface: *mut IWineUiaEvent,
}

pub static uia_serverside_event_adviser_vtbl: IWineUiaEventAdviserVtbl = IWineUiaEventAdviserVtbl {
    QueryInterface: Some(uia_serverside_event_adviser_QueryInterface),
    AddRef: Some(uia_serverside_event_adviser_AddRef),
    Release: Some(uia_serverside_event_adviser_Release),
    advise: Some(uia_serverside_event_adviser_advise),
};

unsafe extern "system" fn uia_init_desktop_rt_id(
    once: *mut INIT_ONCE,
    param: *mut core::ffi::c_void,
    ctx: *mut *mut core::ffi::c_void,
) -> BOOL {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();

    sa = SafeArrayCreateVector((VT_I4) as u16, 0, 2);
    if !sa.is_null() {
        if write_runtime_id_base(sa, GetDesktopWindow()) >= 0 {
            uia_desktop_node_rt_id = sa;
        } else {
            SafeArrayDestroy(sa);
        }
    }

    return (!uia_desktop_node_rt_id.is_null()) as BOOL;
}

unsafe extern "C" fn uia_get_desktop_rt_id() -> *mut SAFEARRAY {
    static mut once: INIT_ONCE = INIT_ONCE_STATIC_INIT;

    if uia_desktop_node_rt_id.is_null() {
        InitOnceExecuteOnce(
            &raw mut once,
            Some(
                uia_init_desktop_rt_id,
            ),
            NULL,
            ::core::ptr::null_mut::<LPVOID>(),
        );
    }

    return uia_desktop_node_rt_id;
}

unsafe extern "C" fn win_event_to_uia_event_id(win_event: ::core::ffi::c_int) -> ::core::ffi::c_int {
    match (win_event) as u32 {
        EVENT_OBJECT_FOCUS => return (UIA_AutomationFocusChangedEventId as i32),
        EVENT_SYSTEM_ALERT => return (UIA_SystemAlertEventId as i32),
        EVENT_OBJECT_SHOW => return (UIA_StructureChangedEventId as i32),
        EVENT_OBJECT_DESTROY => return (UIA_StructureChangedEventId as i32),
        _ => {}
    }
    return 0;
}

unsafe extern "system" fn uia_win_event_enum_top_level_hwnds(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let hwnd_map: *mut rb_tree = lparam as *mut rb_tree;
    let mut hr: HRESULT;

    if ((uia_hwnd_is_visible(hwnd)) == 0) {
        return (TRUE) as BOOL;
    }

    hr = uia_hwnd_map_add_hwnd(hwnd_map, hwnd);
    if hr < 0 {
        WARN!("Failed to add hwnd to map, hr %#lx\n", hr);
    }

    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_add_win_event_hwnd(event: *mut uia_event, hwnd: HWND) -> HRESULT {
    if uia_clientside_event_start_event_thread(event) == 0 {
        return E_FAIL;
    }

    if hwnd == GetDesktopWindow() {
        EnumWindows(
            Some(uia_win_event_enum_top_level_hwnds),
            &raw mut (*event).u.clientside.win_event_hwnd_map as LPARAM,
        );
    }

    return uia_hwnd_map_add_hwnd(&raw mut (*event).u.clientside.win_event_hwnd_map, hwnd);
}

unsafe extern "C" fn uia_serverside_event_id_compare(
    key: *const core::ffi::c_void,
    entry: *const rb_entry,
) -> core::ffi::c_int {
    let event: *mut uia_event = RB_ENTRY_VALUE!(entry, uia_event, u.serverside.serverside_event_entry);
    let event_id: *mut uia_event_identifier = key as *mut uia_event_identifier;

    if (*event_id).proc_id != (*event).u.serverside.proc_id {
        return ((*event_id).proc_id > (*event).u.serverside.proc_id) as core::ffi::c_int
            - ((*event_id).proc_id < (*event).u.serverside.proc_id) as core::ffi::c_int;
    } else {
        return ((*event_id).event_cookie > (*event).event_cookie) as core::ffi::c_int
            - ((*event_id).event_cookie < (*event).event_cookie) as core::ffi::c_int;
    }
}

unsafe extern "C" fn uia_event_map_id_compare(key: *const c_void, entry: *const rb_entry) -> c_int {
    let event_entry: *mut uia_event_map_entry = RB_ENTRY_VALUE!(entry, uia_event_map_entry, entry);
    let event_id: c_int = *(key as *mut c_int);

    return ((*event_entry).event_id > event_id) as c_int - ((*event_entry).event_id < event_id) as c_int;
}

unsafe extern "C" fn uia_get_event_map_entry_for_event(event_id: i32) -> *mut uia_event_map_entry {
    let mut map_entry: *mut uia_event_map_entry = core::ptr::null_mut();
    let mut rb_entry: *mut rb_entry = core::ptr::null_mut();
    if uia_event_map.event_count != 0 && {
        rb_entry = rb_get(
            core::ptr::addr_of_mut!(uia_event_map.event_map),
            core::ptr::addr_of!(event_id) as *const core::ffi::c_void,
        );
        !rb_entry.is_null()
    } {
        map_entry = RB_ENTRY_VALUE!(rb_entry, uia_event_map_entry, entry);
    }
    return map_entry;
}

unsafe extern "C" fn uia_event_map_add_event(event: *mut uia_event) -> HRESULT {
    let subtree_scope: ::core::ffi::c_int = TreeScope_Element as ::core::ffi::c_int
        | TreeScope_Descendants as ::core::ffi::c_int;
    let mut event_entry: *mut uia_event_map_entry = core::ptr::null_mut();

    if ((*event).scope & subtree_scope) == subtree_scope
        && !(*event).runtime_id.is_null()
        && uia_compare_safearrays(
            uia_get_desktop_rt_id(),
            (*event).runtime_id,
            UIAutomationType_IntArray as ::core::ffi::c_int,
        ) == 0
    {
        (*event).desktop_subtree_event = (TRUE as i32);
    }

    EnterCriticalSection(&raw mut event_map_cs);

    event_entry = uia_get_event_map_entry_for_event((*event).event_id);
    if event_entry.is_null() {
        event_entry = calloc(
            1,
            core::mem::size_of::<uia_event_map_entry>(),
        ) as *mut uia_event_map_entry;
        if event_entry.is_null() {
            LeaveCriticalSection(&raw mut event_map_cs);
            return E_OUTOFMEMORY;
        }

        (*event_entry).event_id = (*event).event_id;
        list_init(&raw mut (*event_entry).events_list);
        list_init(&raw mut (*event_entry).serverside_events_list);

        if uia_event_map.event_count == 0 {
            rb_init(&raw mut uia_event_map.event_map, Some(uia_event_map_id_compare));
        }
        rb_put(
            &raw mut uia_event_map.event_map,
            &raw mut (*event).event_id as *const ::core::ffi::c_void,
            &raw mut (*event_entry).entry,
        );
        uia_event_map.event_count += 1;
    }

    IWineUiaEvent_AddRef(&raw mut (*event).IWineUiaEvent_iface);
    if ((*event).event_type) as u32 == EVENT_TYPE_SERVERSIDE {
        list_add_head(
            &raw mut (*event_entry).serverside_events_list,
            &raw mut (*event).event_list_entry,
        );
    } else {
        list_add_head(
            &raw mut (*event_entry).events_list,
            &raw mut (*event).event_list_entry,
        );
    }
    InterlockedIncrement(&raw mut (*event_entry).refs);

    (*event).event_map_entry = event_entry;
    LeaveCriticalSection(&raw mut event_map_cs);

    S_OK
}

unsafe extern "C" fn uia_event_map_entry_release(entry: *mut uia_event_map_entry) {
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*entry).refs as *mut ::core::ffi::c_long) as ULONG;
    if ref_0 == 0 {
        let mut cursor: *mut list = ::core::ptr::null_mut::<list>();
        let mut cursor2: *mut list = ::core::ptr::null_mut::<list>();
        EnterCriticalSection(&raw mut event_map_cs);

        // Someone grabbed this while we were waiting to enter the CS, abort destruction.
        if InterlockedCompareExchange(
            &raw mut (*entry).refs as *mut ::core::ffi::c_long,
            0 as ::core::ffi::c_long,
            0 as ::core::ffi::c_long,
        ) != 0 as ::core::ffi::c_long
        {
            LeaveCriticalSection(&raw mut event_map_cs);
            return;
        }

        rb_remove(&raw mut uia_event_map.event_map, &raw mut (*entry).entry);
        uia_event_map.event_count -= 1;
        LeaveCriticalSection(&raw mut event_map_cs);

        // Release all events in the list.
        cursor = (*entry).events_list.next;
        cursor2 = (*cursor).next;
        while cursor != &raw mut (*entry).events_list {
            let event: *mut uia_event = (cursor as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(uia_event, event_list_entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut uia_event;
            IWineUiaEvent_Release(&raw mut (*event).IWineUiaEvent_iface);
            cursor = cursor2;
            cursor2 = (*cursor).next;
        }

        cursor = (*entry).serverside_events_list.next;
        cursor2 = (*cursor).next;
        while cursor != &raw mut (*entry).serverside_events_list {
            let event_0: *mut uia_event = (cursor as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(uia_event, event_list_entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut uia_event;
            IWineUiaEvent_Release(&raw mut (*event_0).IWineUiaEvent_iface);
            cursor = cursor2;
            cursor2 = (*cursor).next;
        }

        free(entry as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_for_each(mut event_id: ::core::ffi::c_int, mut callback: UiaWineEventForEachCallback, mut user_data: *mut ::core::ffi::c_void, mut clientside_only: BOOL) -> HRESULT {
    let mut event_entry: *mut uia_event_map_entry = ::core::ptr::null_mut::<uia_event_map_entry>();
    let mut hr: HRESULT = S_OK;
    let mut i: ::core::ffi::c_int = 0;

    EnterCriticalSection(&raw mut event_map_cs);
    event_entry = uia_get_event_map_entry_for_event(event_id);
    if !event_entry.is_null() {
        InterlockedIncrement(&raw mut (*event_entry).refs as *mut ::core::ffi::c_long);
    }
    LeaveCriticalSection(&raw mut event_map_cs);

    if event_entry.is_null() {
        return S_OK;
    }

    i = 0;
    's_loop: while i < 2 {
        let mut events: *mut list = if i == 0 {
            &raw mut (*event_entry).events_list
        } else {
            &raw mut (*event_entry).serverside_events_list
        };
        let mut cursor: *mut list = ::core::ptr::null_mut::<list>();
        let mut cursor2: *mut list = ::core::ptr::null_mut::<list>();

        if i != 0 && clientside_only != 0 {
            break;
        }

        cursor = (*events).next;
        cursor2 = (*cursor).next;
        while cursor != events {
            let mut event: *mut uia_event = (cursor as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(uia_event, event_list_entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut uia_event;

            if !(InterlockedCompareExchange(
                &raw mut (*event).event_defunct as *mut ::core::ffi::c_long,
                0,
                0,
            ) != 0)
            {
                hr = (callback.unwrap_unchecked())(event, user_data);
                if hr < 0 {
                    break 's_loop;
                }
            }
            cursor = cursor2;
            cursor2 = (*cursor).next;
        }
        i += 1;
    }

    if hr < 0 {
        WINE_WARN!("Event callback failed with hr %#lx\n", hr);
    }
    uia_event_map_entry_release(event_entry);
    return hr;
}
unsafe extern "C" fn create_uia_event_args(event_info: *const uia_event_info) -> *mut uia_event_args {
    let args: *mut uia_event_args = calloc(
        1 as usize,
        core::mem::size_of::<uia_event_args>(),
    ) as *mut uia_event_args;

    if args.is_null() {
        return core::ptr::null_mut();
    }

    (*args).simple_args.Type = ((*event_info).event_arg_type) as u32;
    (*args).simple_args.EventId = (*event_info).event_id;
    (*args).ref_ = 1;

    args
}

unsafe extern "C" fn uia_event_args_release(args: *mut uia_event_args) {
    if InterlockedDecrement(core::ptr::addr_of_mut!((*args).ref_)) == 0 {
        free(args as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn uia_event_sink_list_add_event(
    sink_events: *mut list,
    elprov: *mut IRawElementProviderSimple,
    args: *mut uia_event_args,
) -> HRESULT {
    let sink_event: *mut event_sink_event = calloc(
        1 as size_t,
        core::mem::size_of::<event_sink_event>() as size_t,
    ) as *mut event_sink_event;

    if sink_event.is_null() {
        return E_OUTOFMEMORY;
    }

    IRawElementProviderSimple_AddRef(elprov);
    InterlockedIncrement(core::ptr::addr_of_mut!((*args).ref_) as *mut core::ffi::c_long);

    (*sink_event).elprov = elprov;
    (*sink_event).args = args;
    list_add_tail(sink_events, core::ptr::addr_of_mut!((*sink_event).event_sink_list_entry));

    return S_OK;
}

unsafe extern "C" fn impl_from_IProxyProviderWinEventSink(
    iface: *mut IProxyProviderWinEventSink,
) -> *mut uia_proxy_win_event_sink {
    return CONTAINING_RECORD!(
        iface,
        uia_proxy_win_event_sink,
        IProxyProviderWinEventSink_iface
    );
}
unsafe extern "system" fn uia_proxy_win_event_sink_QueryInterface(iface: *mut IProxyProviderWinEventSink, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let sink: *mut uia_proxy_win_event_sink = impl_from_IProxyProviderWinEventSink(iface);

    *obj = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IProxyProviderWinEventSink) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *obj = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IMarshal) != 0 {
        return IUnknown_QueryInterface((*sink).marshal, riid, obj);
    } else {
        return E_NOINTERFACE;
    }

    IProxyProviderWinEventSink_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_proxy_win_event_sink_AddRef(iface: *mut IProxyProviderWinEventSink) -> ULONG {
    let mut sink: *mut uia_proxy_win_event_sink = impl_from_IProxyProviderWinEventSink(iface);
    let mut ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*sink).ref_) as *mut LONG) as ULONG;

    return ref_;
}
unsafe extern "system" fn uia_proxy_win_event_sink_Release(iface: *mut IProxyProviderWinEventSink) -> ULONG {
    let sink: *mut uia_proxy_win_event_sink = impl_from_IProxyProviderWinEventSink(iface);
    let ref_: ULONG = (InterlockedDecrement(core::ptr::addr_of_mut!((*sink).ref_))) as ULONG;

    if ref_ == 0 {
        assert!(list_empty(core::ptr::addr_of_mut!((*sink).sink_events)) != 0);
        IUnknown_Release((*sink).marshal);
        free(sink as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn uia_proxy_win_event_sink_AddAutomationPropertyChangedEvent(
    iface: *mut IProxyProviderWinEventSink,
    elprov: *mut IRawElementProviderSimple,
    prop_id: PROPERTYID,
    new_value: VARIANT,
) -> HRESULT {
    // FIXME("%p, %p, %d, %s: stub\n", iface, elprov, prop_id, debugstr_variant(&new_value));
    E_NOTIMPL
}
unsafe extern "system" fn uia_proxy_win_event_sink_AddAutomationEvent(
    mut iface: *mut IProxyProviderWinEventSink,
    mut elprov: *mut IRawElementProviderSimple,
    mut event_id: EVENTID,
) -> HRESULT {
    let mut sink: *mut uia_proxy_win_event_sink = impl_from_IProxyProviderWinEventSink(iface);
    let mut args: *mut uia_event_args = core::ptr::null_mut::<uia_event_args>();
    let mut hr: HRESULT = S_OK;

    if event_id != (*sink).event_id {
        return S_OK;
    }

    args = create_uia_event_args(uia_event_info_from_id(event_id));
    if args.is_null() {
        return E_OUTOFMEMORY;
    }

    if InterlockedCompareExchange(
        core::ptr::addr_of_mut!((*sink).sink_defunct) as *mut core::ffi::c_long,
        0,
        0,
    ) == 0
    {
        hr = uia_event_sink_list_add_event(core::ptr::addr_of_mut!((*sink).sink_events), elprov, args);
    }
    uia_event_args_release(args);
    return hr;
}
unsafe extern "system" fn uia_proxy_win_event_sink_AddStructureChangedEvent(
    iface: *mut IProxyProviderWinEventSink,
    elprov: *mut IRawElementProviderSimple,
    structure_change_type: StructureChangeType,
    runtime_id: *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("%p, %p, %d, %p: stub\n", iface, elprov, structure_change_type, runtime_id);
    E_NOTIMPL
}

unsafe extern "C" fn create_proxy_win_event_sink(
    out_sink: *mut *mut uia_proxy_win_event_sink,
    event_id: i32,
) -> HRESULT {
    let sink: *mut uia_proxy_win_event_sink = calloc(
        1,
        core::mem::size_of::<uia_proxy_win_event_sink>(),
    ) as *mut uia_proxy_win_event_sink;
    let mut hr: HRESULT;

    *out_sink = core::ptr::null_mut();
    if sink.is_null() {
        return E_OUTOFMEMORY;
    }

    (*sink).IProxyProviderWinEventSink_iface.lpVtbl = &uia_proxy_event_sink_vtbl;
    (*sink).ref_ = 1;
    (*sink).event_id = event_id;
    list_init(core::ptr::addr_of_mut!((*sink).sink_events));

    hr = CoCreateFreeThreadedMarshaler(
        core::ptr::addr_of_mut!((*sink).IProxyProviderWinEventSink_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*sink).marshal),
    );
    if hr < 0 {
        free(sink as *mut core::ffi::c_void);
        return hr;
    }

    *out_sink = sink;
    return S_OK;
}

unsafe extern "C" fn uia_event_queue_push(event: *mut uia_queue_event, queue_event_type: i32) {
    (*event).queue_event_type = queue_event_type;
    EnterCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));

    'exit: {
        if queue_event_type == QUEUE_EVENT_TYPE_WIN_EVENT {
            let win_event: *mut uia_queue_win_event = event as *mut uia_queue_win_event;

            if (*win_event).hook != event_thread.hook {
                free(event as *mut core::ffi::c_void);
                break 'exit;
            }
        }

        if event_thread.event_queue.is_null() {
            ERR!("assertion failed: event_thread.event_queue");
        }
        list_add_tail(event_thread.event_queue, core::ptr::addr_of_mut!((*event).event_queue_entry));
        PostMessageW(event_thread.hwnd, WM_UIA_EVENT_THREAD_PROCESS_QUEUE, 0, 0);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));
}

unsafe extern "C" fn uia_event_queue_pop(event_queue: *mut list) -> *mut uia_queue_event {
    let mut queue_event: *mut uia_queue_event = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));

    if list_empty(event_queue) == 0 {
        queue_event = (list_head(event_queue) as *mut u8)
            .offset(-(core::mem::offset_of!(uia_queue_event, event_queue_entry) as isize))
            as *mut uia_queue_event;
        list_remove(list_head(event_queue));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));
    queue_event
}

unsafe extern "C" fn uia_raise_clientside_event(event: *mut uia_queue_uia_event) -> HRESULT {
    let mut node: HUIANODE;
    let mut nav_start_node: HUIANODE;
    let mut hr: HRESULT;

    node = core::ptr::null_mut();
    nav_start_node = core::ptr::null_mut();
    hr = uia_node_from_lresult((*event).u.clientside.node, &raw mut node, 0);
    if hr < 0 {
        WARN!("Failed to create node from lresult, hr %#lx\n", hr);
        uia_node_lresult_release((*event).u.clientside.nav_start_node);
        return hr;
    }

    if (*event).u.clientside.nav_start_node != 0 {
        hr = uia_node_from_lresult((*event).u.clientside.nav_start_node, &raw mut nav_start_node, 0);
        if hr < 0 {
            WARN!("Failed to create nav_start_node from lresult, hr %#lx\n", hr);
            UiaNodeRelease(node);
            return hr;
        }
    }

    hr = uia_event_invoke(node, nav_start_node, (*event).args, (*event).event);
    UiaNodeRelease(node);
    UiaNodeRelease(nav_start_node);

    return hr;
}

unsafe extern "C" fn uia_raise_serverside_event(event: *mut uia_queue_uia_event) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut lr: LRESULT;
    let mut lr2: LRESULT;
    let mut v: VARIANT = core::mem::zeroed();
    let mut v2: VARIANT = core::mem::zeroed();

    lr = 0;
    lr2 = lr;
    lr = uia_lresult_from_node((*event).u.serverside.node);
    if lr == 0 {
        UiaNodeRelease((*event).u.serverside.nav_start_node);
        return E_FAIL;
    }

    if !(*event).u.serverside.nav_start_node.is_null() && {
        lr2 = uia_lresult_from_node((*event).u.serverside.nav_start_node);
        lr2 == 0
    } {
        uia_node_lresult_release(lr);
        return E_FAIL;
    }

    VariantInit(&raw mut v2);
    variant_init_i4(&raw mut v, (lr) as i32);
    if lr2 != 0 {
        variant_init_i4(&raw mut v2, (lr2) as i32);
    }

    hr = IWineUiaEvent_raise_event((*(*event).event).u.serverside.event_iface, v, v2);
    if hr < 0 {
        uia_node_lresult_release(lr);
        uia_node_lresult_release(lr2);
    }

    hr
}

unsafe extern "C" fn uia_win_event_hwnd_map_contains_ancestors(
    hwnd_map: *mut rb_tree,
    hwnd: HWND,
) -> BOOL {
    let mut parent: HWND = GetAncestor(hwnd, GA_PARENT as UINT);
    let desktop: HWND = GetDesktopWindow() as HWND;

    while !parent.is_null() && parent != desktop {
        if uia_hwnd_map_check_hwnd(hwnd_map, parent) != 0 {
            return (TRUE) as BOOL;
        }

        parent = GetAncestor(parent, GA_PARENT as UINT);
    }

    (FALSE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn create_msaa_provider_from_hwnd(hwnd: HWND, in_child_id: ::core::ffi::c_int, ret_elprov: *mut *mut IRawElementProviderSimple) -> HRESULT {
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut acc: *mut IAccessible = core::ptr::null_mut();
    let mut child_id: core::ffi::c_int;
    let mut hr: HRESULT;

    *ret_elprov = core::ptr::null_mut();
    hr = AccessibleObjectFromWindow(
        hwnd,
        (OBJID_CLIENT) as DWORD,
        core::ptr::addr_of!(IID_IAccessible),
        &mut acc as *mut *mut IAccessible as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    child_id = in_child_id;
    if in_child_id != (CHILDID_SELF as i32) {
        let mut disp: *mut IDispatch = core::ptr::null_mut();
        let mut cid: VARIANT = core::mem::zeroed();

        disp = core::ptr::null_mut();
        variant_init_i4(core::ptr::addr_of_mut!(cid), in_child_id);
        hr = IAccessible_get_accChild(acc, cid, &mut disp);
        if hr < 0 {
            TRACE!("get_accChild failed with %#lx!\n", hr);
        }

        if hr >= 0 && !disp.is_null() {
            IAccessible_Release(acc);
            hr = IDispatch_QueryInterface(
                disp,
                core::ptr::addr_of!(IID_IAccessible),
                &mut acc as *mut *mut IAccessible as *mut *mut core::ffi::c_void,
            );
            IDispatch_Release(disp);
            if hr < 0 {
                return hr;
            }

            child_id = (CHILDID_SELF as i32);
        }
    }

    hr = create_msaa_provider(
        acc,
        child_id,
        hwnd,
        (TRUE) as BOOL,
        (in_child_id == (CHILDID_SELF as i32)) as core::ffi::c_int,
        &mut elprov,
    );
    IAccessible_Release(acc);
    if hr < 0 {
        return hr;
    }

    *ret_elprov = elprov;
    return S_OK;
}

unsafe extern "C" fn uia_win_event_for_each_callback(event: *mut uia_event, data: *mut core::ffi::c_void) -> HRESULT {
    let win_event: *mut uia_queue_win_event = data as *mut uia_queue_win_event;
    let mut sink_event: *mut event_sink_event = core::ptr::null_mut();
    let mut sink_event2: *mut event_sink_event = core::ptr::null_mut();
    let mut sink: *mut uia_proxy_win_event_sink = core::ptr::null_mut();
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut node_data: *mut uia_node = core::ptr::null_mut();
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: i32;

    /*
     * Check if this HWND, or any of it's ancestors (excluding the desktop)
     * are in our scope.
     */
    if uia_hwnd_map_check_hwnd(core::ptr::addr_of_mut!((*event).u.clientside.win_event_hwnd_map), (*win_event).hwnd) == 0
        && uia_win_event_hwnd_map_contains_ancestors(core::ptr::addr_of_mut!((*event).u.clientside.win_event_hwnd_map), (*win_event).hwnd) == 0
    {
        return S_OK;
    }

    /* Has a native serverside provider, no need to do WinEvent translation. */
    if UiaHasServerSideProvider((*win_event).hwnd) != 0 {
        return S_OK;
    }

    /*
     * Regardless of the object ID of the WinEvent, OBJID_CLIENT is queried
     * for the HWND with the same child ID as the WinEvent.
     */
    hr = create_msaa_provider_from_hwnd((*win_event).hwnd, (*win_event).child_id as i32, &mut elprov);
    if hr < 0 {
        return hr;
    }

    hr = create_uia_node_from_elprov(elprov, &mut node, (TRUE) as BOOL, (NODE_FLAG_IGNORE_COM_THREADING) as i32);
    IRawElementProviderSimple_Release(elprov);
    if hr < 0 {
        return hr;
    }

    hr = create_proxy_win_event_sink(&mut sink, (*event).event_id);
    if hr >= 0 {
        node_data = impl_from_IWineUiaNode(node as *mut IWineUiaNode);
        i = 0;
        while i < (*node_data).prov_count {
            hr = respond_to_win_event_on_node_provider(
                node as *mut IWineUiaNode,
                i,
                (*win_event).event_id,
                (*win_event).hwnd,
                (*win_event).obj_id,
                (*win_event).child_id as i32,
                core::ptr::addr_of_mut!((*sink).IProxyProviderWinEventSink_iface),
            );
            if hr < 0 || list_empty(core::ptr::addr_of_mut!((*sink).sink_events)) == 0 {
                break;
            }
            i += 1;
        }

        InterlockedIncrement(core::ptr::addr_of_mut!((*sink).sink_defunct));
        sink_event = ((*sink).sink_events.next as *mut u8)
            .offset(-(core::mem::offset_of!(event_sink_event, event_sink_list_entry) as isize))
            as *mut event_sink_event;
        sink_event2 = ((*sink_event).event_sink_list_entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(event_sink_event, event_sink_list_entry) as isize))
            as *mut event_sink_event;
        while core::ptr::addr_of_mut!((*sink_event).event_sink_list_entry) != core::ptr::addr_of_mut!((*sink).sink_events) {
            let mut event_data = uia_elprov_event_data {
                elprov: (*sink_event).elprov,
                args: (*sink_event).args,
                clientside_only: (TRUE as i32),
                rt_id: core::ptr::null_mut(),
                node: core::ptr::null_mut(),
            };
            list_remove(core::ptr::addr_of_mut!((*sink_event).event_sink_list_entry));

            hr = uia_raise_elprov_event_callback(event, &mut event_data as *mut _ as *mut core::ffi::c_void);
            if hr < 0 {
                WARN!("uia_raise_elprov_event_callback failed with hr %#lx\n", hr);
            }

            UiaNodeRelease(event_data.node);
            SafeArrayDestroy(event_data.rt_id);

            IRawElementProviderSimple_Release((*sink_event).elprov);
            uia_event_args_release((*sink_event).args);
            free((sink_event).cast());
            sink_event = sink_event2;
            sink_event2 = ((*sink_event).event_sink_list_entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(event_sink_event, event_sink_list_entry) as isize))
                as *mut event_sink_event;
        }

        IProxyProviderWinEventSink_Release(core::ptr::addr_of_mut!((*sink).IProxyProviderWinEventSink_iface));
    }

    UiaNodeRelease(node);
    hr
}

unsafe extern "C" fn uia_event_thread_process_queue(event_queue: *mut list) {
    while true {
        let mut event: *mut uia_queue_event;
        let mut hr: HRESULT = S_OK;

        event = uia_event_queue_pop(event_queue);
        if event.is_null() {
            break;
        }

        match (*event).queue_event_type {
            QUEUE_EVENT_TYPE_SERVERSIDE | QUEUE_EVENT_TYPE_CLIENTSIDE => {
                let uia_event: *mut uia_queue_uia_event = event as *mut uia_queue_uia_event;

                if (*event).queue_event_type == QUEUE_EVENT_TYPE_SERVERSIDE {
                    hr = uia_raise_serverside_event(uia_event);
                } else {
                    hr = uia_raise_clientside_event(uia_event);
                }

                uia_event_args_release((*uia_event).args);
                IWineUiaEvent_Release(&raw mut (*(*uia_event).event).IWineUiaEvent_iface);
            }

            QUEUE_EVENT_TYPE_WIN_EVENT => {
                let win_event: *mut uia_queue_win_event = event as *mut uia_queue_win_event;

                hr = uia_com_win_event_callback(
                    (*win_event).event_id,
                    (*win_event).hwnd,
                    (*win_event).obj_id,
                    (*win_event).child_id,
                    (*win_event).thread_id,
                    (*win_event).event_time,
                );
                if hr < 0 {
                    WARN!("uia_com_win_event_callback failed with hr %#lx\n", hr);
                }

                hr = uia_event_for_each(
                    win_event_to_uia_event_id(((*win_event).event_id) as i32),
                    Some(uia_win_event_for_each_callback as _),
                    win_event as *mut core::ffi::c_void,
                    (TRUE) as BOOL,
                );
            }

            _ => {}
        }

        if hr < 0 {
            WARN!(
                "Failed to raise event type %d with hr %#lx\n",
                (*event).queue_event_type,
                hr
            );
        }

        free(event as *mut core::ffi::c_void);
    }
}

unsafe extern "system" fn uia_event_thread_win_event_proc(hook: HWINEVENTHOOK, event_id: DWORD, hwnd: HWND, obj_id: LONG, child_id: LONG, thread_id: DWORD, event_time: DWORD) {
    let mut win_event: *mut uia_queue_win_event;

    if ((win_event_to_uia_event_id(event_id as i32)) == 0) {
        return;
    }

    win_event = calloc(1, core::mem::size_of::<uia_queue_win_event>()) as *mut uia_queue_win_event;
    if win_event.is_null() {
        ERR!("Failed to allocate uia_queue_win_event structure\n");
        return;
    }

    (*win_event).hook = hook;
    (*win_event).event_id = event_id;
    (*win_event).hwnd = hwnd;
    (*win_event).obj_id = obj_id;
    (*win_event).child_id = child_id;
    (*win_event).thread_id = thread_id;
    (*win_event).event_time = event_time;
    uia_event_queue_push(core::ptr::addr_of_mut!((*win_event).queue_entry), QUEUE_EVENT_TYPE_WIN_EVENT);
}

unsafe extern "system" fn uia_event_thread_proc(arg: *mut core::ffi::c_void) -> DWORD {
    let initialized_event: HANDLE = arg as HANDLE;
    let mut event_queue: list = core::mem::zeroed();
    let mut hook: HWINEVENTHOOK = core::ptr::null_mut();
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut msg: MSG = core::mem::zeroed();

    list_init(&mut event_queue);
    CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED);
    hwnd = CreateWindowW!(RUSTCONV_WSTR_0639853DD20F.as_ptr(), core::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
    if hwnd.is_null() {
        WARN!("CreateWindow failed: %ld\n", GetLastError());
        CoUninitialize();
        FreeLibraryAndExitThread(huia_module, 1);
    }

    event_thread.hwnd = hwnd;
    event_thread.event_queue = &mut event_queue;
    hook = SetWinEventHook(EVENT_MIN, EVENT_MAX, core::ptr::null_mut(), Some(uia_event_thread_win_event_proc), 0, 0,
            WINEVENT_OUTOFCONTEXT);
    event_thread.hook = hook;

    /* Initialization complete, thread can now process window messages. */
    SetEvent(initialized_event);

    while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) != 0
    {
        if (msg.hwnd == hwnd) && ((msg.message == WM_UIA_EVENT_THREAD_STOP) ||
                    (msg.message == WM_UIA_EVENT_THREAD_PROCESS_QUEUE))
        {
            uia_event_thread_process_queue(&mut event_queue);
            if msg.message == WM_UIA_EVENT_THREAD_STOP {
                break;
            }
        }

        TranslateMessage(&mut msg);
        DispatchMessageW(&mut msg);
    }

    UnhookWinEvent(hook);
    DestroyWindow(hwnd);
    CoUninitialize();
    FreeLibraryAndExitThread(huia_module, 0);
}

unsafe extern "C" fn uia_start_event_thread() -> BOOL {
    let mut started: BOOL = (TRUE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));
    event_thread.ref_ += 1;
    if event_thread.ref_ == 1 {
        let mut ready_event: HANDLE = core::ptr::null_mut();
        let mut events: [HANDLE; 2] = [core::ptr::null_mut(); 2];
        let mut hmodule: HMODULE = core::ptr::null_mut();
        let mut wait_obj: DWORD;

        /* Increment DLL reference count. */
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
                uia_start_event_thread as *const WCHAR, core::ptr::addr_of_mut!(hmodule));

        ready_event = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null());
        events[0] = ready_event;
        event_thread.hthread = CreateThread(core::ptr::null_mut(), 0, Some(uia_event_thread_proc),
                ready_event as LPVOID, 0, core::ptr::null_mut());
        if event_thread.hthread.is_null() {
            FreeLibrary(hmodule);
            started = (FALSE) as BOOL;
            // goto exit
            if !ready_event.is_null() {
                CloseHandle(ready_event);
            }
            if started == 0 {
                memset(core::ptr::addr_of_mut!(event_thread) as *mut _, 0, core::mem::size_of_val(&event_thread));
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));
            return started;
        }

        events[1] = event_thread.hthread;
        wait_obj = WaitForMultipleObjects(2, events.as_ptr(), (FALSE) as BOOL, INFINITE);
        if wait_obj != WAIT_OBJECT_0 {
            CloseHandle(event_thread.hthread);
            started = (FALSE) as BOOL;
        }

        // exit:
        if !ready_event.is_null() {
            CloseHandle(ready_event);
        }
        if started == 0 {
            memset(core::ptr::addr_of_mut!(event_thread) as *mut _, 0, core::mem::size_of_val(&event_thread));
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(event_thread_cs));
    started
}

unsafe extern "C" fn uia_stop_event_thread() {
    EnterCriticalSection(&raw mut event_thread_cs);
    event_thread.ref_ -= 1;
    if event_thread.ref_ == 0 {
        PostMessageW(
            event_thread.hwnd,
            WM_UIA_EVENT_THREAD_STOP as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
        CloseHandle(event_thread.hthread);
        memset(
            &raw mut event_thread as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<uia_event_thread>() as size_t,
        );
    }
    LeaveCriticalSection(&raw mut event_thread_cs);
}
#[no_mangle]
pub unsafe extern "C" fn uia_clientside_event_start_event_thread(event: *mut uia_event) -> BOOL {
    if (*event).u.clientside.event_thread_started == 0 {
        (*event).u.clientside.event_thread_started = uia_start_event_thread();
    }

    return (*event).u.clientside.event_thread_started;
}

unsafe extern "C" fn uia_event_clear_advisers(event: *mut uia_event) {
    let mut i: ::core::ffi::c_int = 0;
    while i < (*event).event_advisers_count {
        IWineUiaEventAdviser_Release(*(*event).event_advisers.offset(i as isize));
        i += 1;
    }
    free((*event).event_advisers as *mut ::core::ffi::c_void);
    (*event).event_advisers = ::core::ptr::null_mut();
    (*event).event_advisers_arr_size = 0 as SIZE_T;
    (*event).event_advisers_count = (*event).event_advisers_arr_size as ::core::ffi::c_int;
}

unsafe extern "C" fn impl_from_IWineUiaEvent(iface: *mut IWineUiaEvent) -> *mut uia_event {
    return CONTAINING_RECORD!(iface, uia_event, IWineUiaEvent_iface);
}

unsafe extern "system" fn uia_event_QueryInterface(
    iface: *mut IWineUiaEvent,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IWineUiaEvent) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IWineUiaEvent_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_event_AddRef(iface: *mut IWineUiaEvent) -> ULONG {
    let event: *mut uia_event = impl_from_IWineUiaEvent(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*event).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_event_Release(iface: *mut IWineUiaEvent) -> ULONG {
    let event: *mut uia_event = impl_from_IWineUiaEvent(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*event).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if !ref_0 == 0 {
        // unreachable placeholder removed below
    }

    if ref_0 == 0 {
        assert!(!(*event).event_map_entry.is_null() == false);
        SafeArrayDestroy((*event).runtime_id);
        if ((*event).event_type) as u32 == EVENT_TYPE_CLIENTSIDE {
            uia_cache_request_destroy(&raw mut (*event).u.clientside.cache_req);
            if (*event).u.clientside.event_thread_started != 0 {
                uia_stop_event_thread();
            }
            uia_hwnd_map_destroy(&raw mut (*event).u.clientside.win_event_hwnd_map);
        } else {
            EnterCriticalSection(&raw mut event_map_cs);
            rb_remove(
                &raw mut uia_event_map.serverside_event_map,
                &raw mut (*event).u.serverside.serverside_event_entry,
            );
            uia_event_map.serverside_event_count -= 1;
            LeaveCriticalSection(&raw mut event_map_cs);
            if !(*event).u.serverside.event_iface.is_null() {
                IWineUiaEvent_Release((*event).u.serverside.event_iface);
            }
            uia_stop_event_thread();
        }
        uia_event_clear_advisers(event);
        free(event as *mut ::core::ffi::c_void);
    }

    ref_0
}
unsafe extern "system" fn uia_event_advise_events(
    iface: *mut IWineUiaEvent,
    advise_added: BOOL,
    adviser_start_idx: LONG,
) -> HRESULT {
    let event: *mut uia_event = impl_from_IWineUiaEvent(iface);
    let mut hr: HRESULT;
    let mut i: ::core::ffi::c_int;

    i = adviser_start_idx as ::core::ffi::c_int;
    while i < (*event).event_advisers_count {
        hr = IWineUiaEventAdviser_advise(
            *(*event).event_advisers.offset(i as isize),
            advise_added,
            event as UINT_PTR as LONG_PTR,
        );
        if 0 > hr {
            return hr;
        }
        i += 1;
    }

    if adviser_start_idx == 0 && advise_added != 0 && ((*event).event_type) as u32 == EVENT_TYPE_SERVERSIDE {
        hr = uia_event_map_add_event(event);
        if ((hr) < 0) {
            WARN!("Failed to add event to event map, hr %#lx\n", hr);
        }
    }

    if advise_added == 0 {
        InterlockedIncrement(&raw mut (*event).event_defunct as *mut ::core::ffi::c_long);
        uia_event_map_entry_release((*event).event_map_entry as *mut uia_event_map_entry);
        (*event).event_map_entry = core::ptr::null_mut();

        uia_event_clear_advisers(event);
    }

    return S_OK;
}

unsafe extern "system" fn uia_event_set_event_data(
    iface: *mut IWineUiaEvent,
    event_guid: *const GUID,
    scope: LONG,
    runtime_id: VARIANT,
    event_iface: *mut IWineUiaEvent,
) -> HRESULT {
    let event: *mut uia_event = impl_from_IWineUiaEvent(iface);

    assert!((*event).event_type == (EVENT_TYPE_SERVERSIDE) as i32);

    (*event).event_id = UiaLookupId(AutomationIdentifierType_Event, event_guid);
    (*event).scope = scope;
    if (V_VT!(&runtime_id as *const VARIANT as *mut VARIANT)) as u32 == (VT_I4 | VT_ARRAY) {
        let mut hr: HRESULT;

        hr = SafeArrayCopy(V_ARRAY!(&runtime_id as *const VARIANT as *mut VARIANT), &raw mut (*event).runtime_id);
        if ((hr) < 0) {
            WARN!("Failed to copy runtime id, hr %#lx\n", hr);
            return hr;
        }
    }
    (*event).u.serverside.event_iface = event_iface;
    IWineUiaEvent_AddRef(event_iface);

    return S_OK;
}
unsafe extern "system" fn uia_event_raise_event(iface: *mut IWineUiaEvent, in_node: VARIANT, in_nav_start_node: VARIANT) -> HRESULT {
    let event: *mut uia_event = impl_from_IWineUiaEvent(iface);
    let mut queue_event: *mut uia_queue_uia_event;
    let mut args: *mut uia_event_args;

    assert!((*event).event_type != (EVENT_TYPE_SERVERSIDE) as i32);

    queue_event = calloc(1, core::mem::size_of::<uia_queue_uia_event>()) as *mut uia_queue_uia_event;
    if queue_event.is_null() {
        return E_OUTOFMEMORY;
    }

    args = create_uia_event_args(uia_event_info_from_id((*event).event_id));
    if args.is_null() {
        free(queue_event as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*queue_event).args = args;
    (*queue_event).event = event;
    (*queue_event).u.clientside.node = V_I4!(&in_node as *const VARIANT as *mut VARIANT) as _; // LONG widened to LONG_PTR, as the C assignment
    if (V_VT!(&in_nav_start_node as *const VARIANT as *mut VARIANT)) as u32 == VT_I4 {
        (*queue_event).u.clientside.nav_start_node = V_I4!(&in_nav_start_node as *const VARIANT as *mut VARIANT) as _; // LONG widened to LONG_PTR, as the C assignment
    }

    IWineUiaEvent_AddRef(&mut (*event).IWineUiaEvent_iface);
    uia_event_queue_push(&mut (*queue_event).queue_entry, QUEUE_EVENT_TYPE_CLIENTSIDE);

    S_OK
}

unsafe extern "C" fn unsafe_impl_from_IWineUiaEvent(mut iface: *mut IWineUiaEvent) -> *mut uia_event {
    if iface.is_null() || (*iface).lpVtbl != &raw const uia_event_vtbl {
        return core::ptr::null_mut();
    }

    return CONTAINING_RECORD!(iface, uia_event, IWineUiaEvent_iface);
}

unsafe extern "C" fn create_uia_event(out_event: *mut *mut uia_event, event_cookie: LONG, event_type: ::core::ffi::c_int) -> HRESULT {
    let event: *mut uia_event = calloc(1, ::core::mem::size_of::<uia_event>()) as *mut uia_event;

    *out_event = ::core::ptr::null_mut::<uia_event>();
    if event.is_null() {
        return E_OUTOFMEMORY;
    }

    (*event).IWineUiaEvent_iface.lpVtbl = &raw const uia_event_vtbl;
    (*event).ref_ = 1;
    (*event).event_cookie = event_cookie;
    (*event).event_type = event_type;
    *out_event = event;

    return S_OK;
}

unsafe extern "C" fn create_clientside_uia_event(out_event: *mut *mut uia_event, event_id: i32, scope: i32, cback: UiaWineEventCallback, cback_data: *mut core::ffi::c_void, runtime_id: *mut SAFEARRAY) -> HRESULT {
    let mut event: *mut uia_event = core::ptr::null_mut::<uia_event>();
    static mut next_event_cookie: LONG = 0;
    let mut hr: HRESULT = 0;

    *out_event = core::ptr::null_mut::<uia_event>();
    hr = create_uia_event(&mut event, InterlockedIncrement(core::ptr::addr_of_mut!(next_event_cookie) as *mut core::ffi::c_long) as LONG, (EVENT_TYPE_CLIENTSIDE) as i32);
    if hr < 0 {
        return hr;
    }

    (*event).runtime_id = runtime_id;
    (*event).event_id = event_id;
    (*event).scope = scope;
    (*event).u.clientside.event_callback = cback;
    (*event).u.clientside.callback_data = cback_data;
    uia_hwnd_map_init(core::ptr::addr_of_mut!((*event).u.clientside.win_event_hwnd_map));

    *out_event = event;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn create_serverside_uia_event(out_event: *mut *mut uia_event, process_id: LONG, event_cookie: LONG) -> HRESULT {
    let mut event_identifier: uia_event_identifier = uia_event_identifier {
        event_cookie: event_cookie,
        proc_id: process_id,
    };
    let mut rb_entry: *mut rb_entry = core::ptr::null_mut::<rb_entry>();
    let mut event: *mut uia_event = core::ptr::null_mut::<uia_event>();
    let mut hr: HRESULT = S_OK;

    *out_event = core::ptr::null_mut::<uia_event>();
    EnterCriticalSection(core::ptr::addr_of_mut!(event_map_cs));
    if uia_event_map.serverside_event_count != 0 && {
        rb_entry = rb_get(
            core::ptr::addr_of_mut!(uia_event_map.serverside_event_map),
            core::ptr::addr_of_mut!(event_identifier) as *const core::ffi::c_void,
        );
        !rb_entry.is_null()
    } {
        *out_event = RB_ENTRY_VALUE!(rb_entry, uia_event, u.serverside.serverside_event_entry);
        hr = S_FALSE;
        // goto exit
        LeaveCriticalSection(core::ptr::addr_of_mut!(event_map_cs));
        return hr;
    }

    hr = create_uia_event(
        &mut event,
        event_cookie,
        (EVENT_TYPE_SERVERSIDE) as i32,
    );
    if hr < 0 {
        // goto exit
        LeaveCriticalSection(core::ptr::addr_of_mut!(event_map_cs));
        return hr;
    }

    if uia_start_event_thread() == 0 {
        free(event as *mut core::ffi::c_void);
        hr = E_FAIL;
        // goto exit
        LeaveCriticalSection(core::ptr::addr_of_mut!(event_map_cs));
        return hr;
    }

    (*event).u.serverside.proc_id = process_id;
    uia_event_map.serverside_event_count += 1;
    if uia_event_map.serverside_event_count == 1 {
        rb_init(
            core::ptr::addr_of_mut!(uia_event_map.serverside_event_map),
            Some(uia_serverside_event_id_compare),
        );
    }
    rb_put(
        core::ptr::addr_of_mut!(uia_event_map.serverside_event_map),
        core::ptr::addr_of_mut!(event_identifier) as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*event).u.serverside.serverside_event_entry),
    );
    *out_event = event;

    // exit:
    LeaveCriticalSection(core::ptr::addr_of_mut!(event_map_cs));
    hr
}

unsafe extern "C" fn uia_event_add_event_adviser(adviser: *mut IWineUiaEventAdviser, event: *mut uia_event) -> HRESULT {
    if uia_array_reserve(&raw mut (*event).event_advisers as *mut *mut ::core::ffi::c_void, &raw mut (*event).event_advisers_arr_size, ((*event).event_advisers_count + 1) as SIZE_T, ::core::mem::size_of::<*mut IWineUiaEventAdviser>() as SIZE_T) == 0 {
        return E_OUTOFMEMORY;
    }

    *(*event).event_advisers.offset((*event).event_advisers_count as isize) = adviser;
    IWineUiaEventAdviser_AddRef(adviser);
    (*event).event_advisers_count += 1;

    return S_OK;
}

unsafe extern "C" fn impl_from_IWineUiaEventAdviser(
    iface: *mut IWineUiaEventAdviser,
) -> *mut uia_event_adviser {
    CONTAINING_RECORD!(iface, uia_event_adviser, IWineUiaEventAdviser_iface)
}

unsafe extern "system" fn uia_event_adviser_QueryInterface(
    iface: *mut IWineUiaEventAdviser,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IWineUiaEventAdviser) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IWineUiaEventAdviser_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_event_adviser_AddRef(iface: *mut IWineUiaEventAdviser) -> ULONG {
    let adv_events: *mut uia_event_adviser = impl_from_IWineUiaEventAdviser(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*adv_events).ref_) as ULONG;
    return ref_;
}
unsafe extern "system" fn uia_event_adviser_Release(iface: *mut IWineUiaEventAdviser) -> ULONG {
    let adv_events: *mut uia_event_adviser = impl_from_IWineUiaEventAdviser(iface);
    let mut ref_: ULONG = InterlockedDecrement(&raw mut (*adv_events).ref_) as ULONG;

    if ref_ == 0 {
        if (*adv_events).git_cookie != 0 {
            if (unregister_interface_in_git((*adv_events).git_cookie)) < 0 {
                WARN!("Failed to revoke advise events interface from GIT\n");
            }
        }
        IRawElementProviderAdviseEvents_Release((*adv_events).advise_events);
        free(adv_events as *mut core::ffi::c_void);
    }

    ref_
}

unsafe extern "system" fn uia_event_adviser_advise(iface: *mut IWineUiaEventAdviser, advise_added: BOOL, huiaevent: LONG_PTR) -> HRESULT {
    let adv_events: *mut uia_event_adviser = impl_from_IWineUiaEventAdviser(iface);
    let event_data: *mut uia_event = huiaevent as *mut uia_event;
    let mut advise_events: *mut IRawElementProviderAdviseEvents = unsafe { core::mem::zeroed() };
    let mut hr: HRESULT;

    if (*adv_events).git_cookie != 0 {
        hr = get_interface_in_git(&raw const IID_IRawElementProviderAdviseEvents, (*adv_events).git_cookie,
                &raw mut advise_events as *mut *mut IUnknown);
        if FAILED!(hr) != 0 {
            return hr;
        }
    } else {
        advise_events = (*adv_events).advise_events;
        IRawElementProviderAdviseEvents_AddRef(advise_events);
    }

    if advise_added != 0 {
        hr = IRawElementProviderAdviseEvents_AdviseEventAdded(advise_events, (*event_data).event_id as EVENTID, core::ptr::null_mut::<SAFEARRAY>());
    } else {
        hr = IRawElementProviderAdviseEvents_AdviseEventRemoved(advise_events, (*event_data).event_id as EVENTID, core::ptr::null_mut::<SAFEARRAY>());
    }

    IRawElementProviderAdviseEvents_Release(advise_events);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_add_provider_event_adviser(advise_events: *mut IRawElementProviderAdviseEvents, event: *mut uia_event) -> HRESULT {
    let mut adv_events: *mut uia_event_adviser = core::ptr::null_mut();
    let mut elprov: *mut IRawElementProviderSimple = core::ptr::null_mut();
    let mut prov_opts: ProviderOptions = 0 as ProviderOptions;
    let mut hr: HRESULT;

    hr = IRawElementProviderAdviseEvents_QueryInterface(
        advise_events,
        &raw const IID_IRawElementProviderSimple,
        &raw mut elprov as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("Failed to get IRawElementProviderSimple from advise events\n");
        return E_FAIL;
    }

    hr = IRawElementProviderSimple_get_ProviderOptions(elprov, &raw mut prov_opts);
    IRawElementProviderSimple_Release(elprov);
    if hr < 0 {
        return hr;
    }

    adv_events = calloc(
        1,
        core::mem::size_of::<uia_event_adviser>(),
    ) as *mut uia_event_adviser;
    if adv_events.is_null() {
        return E_OUTOFMEMORY;
    }

    if (prov_opts as core::ffi::c_uint)
        & (ProviderOptions_UseComThreading as core::ffi::c_int as core::ffi::c_uint)
        != 0
    {
        hr = register_interface_in_git(
            advise_events as *mut IUnknown,
            &raw const IID_IRawElementProviderAdviseEvents,
            &raw mut (*adv_events).git_cookie,
        );
        if hr < 0 {
            free((adv_events).cast());
            return hr;
        }
    }

    (*adv_events).IWineUiaEventAdviser_iface.lpVtbl = &raw const uia_event_adviser_vtbl;
    (*adv_events).ref_ = 1;
    (*adv_events).advise_events = advise_events;
    IRawElementProviderAdviseEvents_AddRef(advise_events);

    hr = uia_event_add_event_adviser(&raw mut (*adv_events).IWineUiaEventAdviser_iface, event);
    IWineUiaEventAdviser_Release(&raw mut (*adv_events).IWineUiaEventAdviser_iface);

    return hr;
}

unsafe extern "C" fn impl_from_serverside_IWineUiaEventAdviser(
    iface: *mut IWineUiaEventAdviser,
) -> *mut uia_serverside_event_adviser {
    return CONTAINING_RECORD!(
        iface,
        uia_serverside_event_adviser,
        IWineUiaEventAdviser_iface
    );
}

unsafe extern "system" fn uia_serverside_event_adviser_QueryInterface(
    iface: *mut IWineUiaEventAdviser,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IWineUiaEventAdviser) != 0
        || IsEqualIID!(riid, &raw const IID_IUnknown) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IWineUiaEventAdviser_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn uia_serverside_event_adviser_AddRef(iface: *mut IWineUiaEventAdviser) -> ULONG {
    let adv_events: *mut uia_serverside_event_adviser = impl_from_serverside_IWineUiaEventAdviser(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*adv_events).ref_) as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_serverside_event_adviser_Release(iface: *mut IWineUiaEventAdviser) -> ULONG {
    let adv_events: *mut uia_serverside_event_adviser = impl_from_serverside_IWineUiaEventAdviser(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*adv_events).ref_) as ULONG;
    if ref_ == 0 {
        IWineUiaEvent_Release((*adv_events).event_iface);
        free(adv_events as *mut ::core::ffi::c_void);
    }
    return ref_;
}

unsafe extern "system" fn uia_serverside_event_adviser_advise(iface: *mut IWineUiaEventAdviser, advise_added: BOOL, huiaevent: LONG_PTR) -> HRESULT {
    let adv_events: *mut uia_serverside_event_adviser = impl_from_serverside_IWineUiaEventAdviser(iface);
    let event_data: *mut uia_event = huiaevent as *mut uia_event;
    let mut hr: HRESULT;

    if advise_added != 0 {
        let event_info: *const uia_event_info = uia_event_info_from_id((*event_data).event_id as EVENTID);
        let mut v: VARIANT = core::mem::zeroed();

        VariantInit(&mut v);
        if !(*event_data).runtime_id.is_null() {
            V_VT!(&mut v) = (VT_I4 | VT_ARRAY) as VARTYPE;
            V_ARRAY!(&mut v) = (*event_data).runtime_id;
        }

        hr = IWineUiaEvent_set_event_data((*adv_events).event_iface, (*event_info).guid, (*event_data).scope as LONG, v,
                &mut (*event_data).IWineUiaEvent_iface);
        if hr < 0 {
            WARN!("Failed to set event data on serverside event, hr %#lx\n", hr);
            return hr;
        }
    }

    return IWineUiaEvent_advise_events((*adv_events).event_iface, advise_added, 0);
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_add_serverside_event_adviser(serverside_event: *mut IWineUiaEvent, event: *mut uia_event) -> HRESULT {
    let mut adv_events: *mut uia_serverside_event_adviser = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*event).u.clientside.git_cookie == 0 {
        if ((uia_clientside_event_start_event_thread(event)) == 0) {
            return E_FAIL;
        }

        hr = register_interface_in_git(
            &raw mut (*event).IWineUiaEvent_iface as *mut IUnknown,
            &raw const IID_IWineUiaEvent,
            &raw mut (*event).u.clientside.git_cookie,
        );
        if hr < 0 {
            return hr;
        }
    }

    adv_events = calloc(
        1,
        core::mem::size_of::<uia_serverside_event_adviser>(),
    ) as *mut uia_serverside_event_adviser;
    if adv_events.is_null() {
        return E_OUTOFMEMORY;
    }

    (*adv_events).IWineUiaEventAdviser_iface.lpVtbl = &raw const uia_serverside_event_adviser_vtbl;
    (*adv_events).ref_ = 1;
    (*adv_events).event_iface = serverside_event;
    IWineUiaEvent_AddRef(serverside_event);

    hr = uia_event_add_event_adviser(&raw mut (*adv_events).IWineUiaEventAdviser_iface, event);
    IWineUiaEventAdviser_Release(&raw mut (*adv_events).IWineUiaEventAdviser_iface);

    hr
}

unsafe extern "C" fn uia_event_advise(
    event: *mut uia_event,
    advise_added: BOOL,
    start_idx: LONG,
) -> HRESULT {
    let mut event_iface: *mut IWineUiaEvent = core::ptr::null_mut::<IWineUiaEvent>();
    let mut hr: HRESULT = 0;
    if (*event).u.clientside.git_cookie != 0 {
        hr = get_interface_in_git(
            core::ptr::addr_of!(IID_IWineUiaEvent),
            (*event).u.clientside.git_cookie,
            core::ptr::addr_of_mut!(event_iface) as *mut *mut IUnknown,
        );
        if ((FAILED!(hr)) != 0) {
            return hr;
        }
    } else {
        event_iface = core::ptr::addr_of_mut!((*event).IWineUiaEvent_iface);
        IWineUiaEvent_AddRef(event_iface);
    }

    hr = IWineUiaEvent_advise_events(event_iface, advise_added, start_idx);
    IWineUiaEvent_Release(event_iface);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_advise_node(event: *mut uia_event, node: HUIANODE) -> HRESULT {
    let old_event_advisers_count: i32 = (*event).event_advisers_count;
    let mut hr: HRESULT;

    hr = attach_event_to_uia_node(node, event);
    if hr < 0 as HRESULT {
        return hr;
    }

    if (*event).event_advisers_count != old_event_advisers_count {
        hr = uia_event_advise(event, (TRUE) as BOOL, old_event_advisers_count as LONG);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn UiaEventAddWindow(huiaevent: HUIAEVENT, hwnd: HWND) -> HRESULT {
    let event: *mut uia_event = unsafe_impl_from_IWineUiaEvent(huiaevent as *mut IWineUiaEvent);
    let mut node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if event.is_null() {
        return E_INVALIDARG;
    }

    assert!((*event).event_type == (EVENT_TYPE_CLIENTSIDE) as i32);

    hr = UiaNodeFromHandle(hwnd, &mut node);
    if hr < 0 {
        return hr;
    }

    hr = uia_event_advise_node(event, node);
    UiaNodeRelease(node);

    return hr;
}

unsafe extern "C" fn uia_clientside_event_callback(event: *mut uia_event, args: *mut uia_event_args, cache_req: *mut SAFEARRAY, tree_struct: BSTR) -> HRESULT {
    let event_callback: Option<UiaEventCallback> = ::core::mem::transmute::<*mut ::core::ffi::c_void, Option<UiaEventCallback>>((*event).u.clientside.callback_data);
    (event_callback.unwrap_unchecked())(&raw mut (*args).simple_args, cache_req, tree_struct);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn uia_add_clientside_event(huianode: HUIANODE, event_id: EVENTID, scope: TreeScope, prop_ids: *mut PROPERTYID, prop_ids_count: ::core::ffi::c_int, cache_req: *mut UiaCacheRequest, rt_id: *mut SAFEARRAY, cback: UiaWineEventCallback, cback_data: *mut ::core::ffi::c_void, huiaevent: *mut HUIAEVENT) -> HRESULT {
    let mut event: *mut uia_event = core::ptr::null_mut();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = SafeArrayCopy(rt_id, &mut sa);
    if hr < 0 {
        return hr;
    }

    hr = create_clientside_uia_event(&mut event, event_id as i32, scope as i32, cback, cback_data, sa);
    if hr < 0 {
        SafeArrayDestroy(sa);
        return hr;
    }

    hr = uia_cache_request_clone(&mut (*event).u.clientside.cache_req, cache_req);
    'exit: {
        if hr < 0 {
            break 'exit;
        }

        hr = attach_event_to_uia_node(huianode, event);
        if hr < 0 {
            break 'exit;
        }

        hr = uia_event_advise(event, (TRUE) as BOOL, 0);
        if hr < 0 {
            break 'exit;
        }

        hr = uia_event_map_add_event(event);
        if hr < 0 {
            break 'exit;
        }

        *huiaevent = event as HUIAEVENT;
    }

    if hr < 0 {
        IWineUiaEvent_Release(&mut (*event).IWineUiaEvent_iface);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn UiaAddEvent(
    huianode: HUIANODE,
    event_id: EVENTID,
    callback: Option<UiaEventCallback>,
    scope: TreeScope,
    prop_ids: *mut PROPERTYID,
    prop_ids_count: i32,
    cache_req: *mut UiaCacheRequest,
    huiaevent: *mut HUIAEVENT,
) -> HRESULT {
    let event_info: *const uia_event_info = uia_event_info_from_id(event_id);
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut hr: HRESULT;

    if huianode.is_null() || callback.is_none() || cache_req.is_null() || huiaevent.is_null() {
        return E_INVALIDARG;
    }

    if event_info.is_null() {
        WARN!("No event information for event ID %d\n", event_id);
    }

    *huiaevent = core::ptr::null_mut::<HUIAEVENT__>();
    if !event_info.is_null() && (*event_info).event_arg_type == EventArgsType_PropertyChanged as i32 {
        return E_NOTIMPL;
    }

    hr = UiaGetRuntimeId(huianode, &raw mut sa);
    if hr < 0 {
        return hr;
    }

    hr = uia_add_clientside_event(
        huianode,
        event_id,
        scope,
        prop_ids,
        prop_ids_count,
        cache_req,
        sa,
        Some(uia_clientside_event_callback as unsafe extern "C" fn(
            *mut uia_event,
            *mut uia_event_args,
            *mut SAFEARRAY,
            BSTR,
        ) -> HRESULT),
        callback.map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void),
        huiaevent,
    );
    SafeArrayDestroy(sa);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn UiaRemoveEvent(huiaevent: HUIAEVENT) -> HRESULT {
    let event: *mut uia_event = unsafe_impl_from_IWineUiaEvent(huiaevent as *mut IWineUiaEvent);
    let mut hr: HRESULT;

    if event.is_null() {
        return E_INVALIDARG;
    }

    assert!((*event).event_type == (EVENT_TYPE_CLIENTSIDE) as i32);
    hr = uia_event_advise(event, (FALSE) as BOOL, 0);
    if hr < 0 {
        return hr;
    }

    if (*event).u.clientside.git_cookie != 0 {
        hr = unregister_interface_in_git((*event).u.clientside.git_cookie);
        if hr < 0 {
            return hr;
        }
    }

    IWineUiaEvent_Release(&raw mut (*event).IWineUiaEvent_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_invoke(node: HUIANODE, nav_start_node: HUIANODE, args: *mut uia_event_args, event: *mut uia_event) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if ((*event).event_type) as u32 == EVENT_TYPE_CLIENTSIDE {
        let mut out_req: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
        let mut tree_struct: BSTR = core::ptr::null_mut::<OLECHAR>();

        if !nav_start_node.is_null() && {
            hr = uia_event_check_node_within_event_scope(
                event,
                nav_start_node,
                core::ptr::null_mut::<SAFEARRAY>(),
                core::ptr::null_mut::<HUIANODE>(),
            );
            hr != S_OK
        } {
            return hr;
        }

        hr = UiaGetUpdatedCache(
            node,
            core::ptr::addr_of_mut!((*event).u.clientside.cache_req),
            NormalizeState_View,
            core::ptr::null_mut::<UiaCondition>(),
            core::ptr::addr_of_mut!(out_req),
            core::ptr::addr_of_mut!(tree_struct),
        );
        if hr >= 0 {
            hr = (*event)
                .u
                .clientside
                .event_callback
                .unwrap_unchecked()(event, args, out_req, tree_struct);
            if hr < 0 {
                WARN!("Event callback failed with hr %#lx\n", hr);
            }
            SafeArrayDestroy(out_req);
            SysFreeString(tree_struct);
        }
    } else {
        let mut queue_event: *mut uia_queue_uia_event = core::ptr::null_mut::<uia_queue_uia_event>();
        let mut node2: HUIANODE = core::ptr::null_mut::<HUIANODE__>();
        let mut nav_start_node2: HUIANODE = core::ptr::null_mut::<HUIANODE__>();

        queue_event = calloc(
            1,
            core::mem::size_of::<uia_queue_uia_event>() as size_t,
        ) as *mut uia_queue_uia_event;
        if queue_event.is_null() {
            return E_OUTOFMEMORY;
        }

        node2 = core::ptr::null_mut::<HUIANODE__>();
        nav_start_node2 = node2;
        hr = clone_uia_node(node, core::ptr::addr_of_mut!(node2));
        if hr < 0 {
            free((queue_event).cast());
            return hr;
        }

        if !nav_start_node.is_null() {
            hr = clone_uia_node(nav_start_node, core::ptr::addr_of_mut!(nav_start_node2));
            if hr < 0 {
                free((queue_event).cast());
                UiaNodeRelease(node2);
                return hr;
            }
        }

        (*queue_event).args = args;
        (*queue_event).event = event;
        (*queue_event).u.serverside.node = node2;
        (*queue_event).u.serverside.nav_start_node = nav_start_node2;

        InterlockedIncrement(core::ptr::addr_of_mut!((*args).ref_));
        IWineUiaEvent_AddRef(core::ptr::addr_of_mut!((*event).IWineUiaEvent_iface));
        uia_event_queue_push(
            core::ptr::addr_of_mut!((*queue_event).queue_entry),
            QUEUE_EVENT_TYPE_SERVERSIDE,
        );
    }

    hr
}

unsafe extern "C" fn set_refuse_hwnd_providers(node: *mut uia_node, refuse_hwnd_providers: BOOL) {
    let prov_data: *mut uia_provider = impl_from_IWineUiaProvider((*node).prov[get_node_provider_type_at_idx(node, 0) as usize]);

    (*prov_data).refuse_hwnd_node_providers = refuse_hwnd_providers;
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_check_node_within_event_scope(mut event: *mut uia_event, mut node: HUIANODE, mut rt_id: *mut SAFEARRAY, mut clientside_nav_node_out: *mut HUIANODE) -> HRESULT {
    let mut prop_cond: UiaPropertyCondition = UiaPropertyCondition {
        ConditionType: ConditionType_Property,
        PropertyId: (UIA_RuntimeIdPropertyId as i32),
        Value: tagVARIANT {
            n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                    vt: 0,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
                },
            },
        },
        Flags: PropertyConditionFlags_None,
    };
    let mut node_data: *mut uia_node = impl_from_IWineUiaNode(node as *mut IWineUiaNode);
    let mut in_scope: BOOL = (FALSE) as BOOL;
    let mut hr: HRESULT = S_FALSE;

    if !clientside_nav_node_out.is_null() {
        *clientside_nav_node_out = ::core::ptr::null_mut::<HUIANODE__>();
    }

    if ((*event).event_type) as u32 == EVENT_TYPE_SERVERSIDE {
        assert!(!clientside_nav_node_out.is_null());
    }

    /* Event is no longer valid. */
    if InterlockedCompareExchange(&raw mut (*event).event_defunct as *mut ::core::ffi::c_long, 0, 0) != 0 {
        return S_FALSE;
    }

    /* Can't match an event that doesn't have a runtime ID, early out. */
    if (*event).runtime_id.is_null() {
        return S_FALSE;
    }

    if (*event).desktop_subtree_event != 0 {
        return S_OK;
    }

    if !rt_id.is_null() && uia_compare_safearrays(rt_id, (*event).runtime_id, (UIAutomationType_IntArray) as i32) == 0 {
        return if (*event).scope & TreeScope_Element as ::core::ffi::c_int != 0 {
            S_OK
        } else {
            S_FALSE
        };
    }

    if (*event).scope & (TreeScope_Descendants as ::core::ffi::c_int | TreeScope_Children as ::core::ffi::c_int) == 0 {
        return S_FALSE;
    }

    prop_cond.Value.n1.n2.vt = (VT_I4 | VT_ARRAY) as VARTYPE;
    prop_cond.Value.n1.n2.n3.parray = (*event).runtime_id;

    IWineUiaNode_AddRef(&raw mut (*node_data).IWineUiaNode_iface);
    while true {
        let mut node2: HUIANODE = ::core::ptr::null_mut::<HUIANODE__>();

        /*
         * When trying to match serverside events through navigation, we
         * don't want any clientside providers added in the server process.
         * Once we encounter a provider with an HWND, we pass it off to the
         * client for any further navigation.
         */
        if ((*event).event_type) as u32 == EVENT_TYPE_SERVERSIDE {
            if !(*node_data).hwnd.is_null() {
                *clientside_nav_node_out = &raw mut (*node_data).IWineUiaNode_iface as HUIANODE;
                IWineUiaNode_AddRef(&raw mut (*node_data).IWineUiaNode_iface);
                in_scope = (TRUE) as BOOL;
                break;
            }
            set_refuse_hwnd_providers(node_data, (TRUE) as BOOL);
        }

        hr = navigate_uia_node(node_data, (NavigateDirection_Parent) as i32, &raw mut node2);
        if hr < 0 || node2.is_null() {
            break;
        }

        IWineUiaNode_Release(&raw mut (*node_data).IWineUiaNode_iface);

        node_data = impl_from_IWineUiaNode(node2 as *mut IWineUiaNode);
        hr = uia_condition_check(node2, &raw mut prop_cond as *mut UiaCondition);
        if hr < 0 {
            break;
        }

        if uia_condition_matched(hr) != 0 {
            in_scope = (TRUE) as BOOL;
            break;
        }

        if (*event).scope & TreeScope_Descendants as ::core::ffi::c_int == 0 {
            break;
        }
    }
    IWineUiaNode_Release(&raw mut (*node_data).IWineUiaNode_iface);

    if hr < 0 {
        return hr;
    }

    if in_scope != 0 { S_OK } else { S_FALSE }
}

unsafe extern "C" fn uia_raise_elprov_event_callback(
    event: *mut uia_event,
    data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let event_data: *mut uia_elprov_event_data = data as *mut uia_elprov_event_data;
    let mut nav_node: HUIANODE = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    if (*event_data).node.is_null() {
        hr = create_uia_node_from_elprov(
            (*event_data).elprov,
            &raw mut (*event_data).node,
            (*event_data).clientside_only,
            0,
        );
        if hr < 0 {
            return hr;
        }

        hr = UiaGetRuntimeId((*event_data).node, &raw mut (*event_data).rt_id);
        if hr < 0 {
            return hr;
        }
    }

    hr = uia_event_check_node_within_event_scope(
        event,
        (*event_data).node,
        (*event_data).rt_id,
        &raw mut nav_node,
    );
    if hr == S_OK {
        hr = uia_event_invoke((*event_data).node, nav_node, (*event_data).args, event);
    }

    UiaNodeRelease(nav_node);
    hr
}

unsafe extern "C" fn uia_raise_elprov_event(
    elprov: *mut IRawElementProviderSimple,
    args: *mut uia_event_args,
) -> HRESULT {
    let mut event_data: uia_elprov_event_data = uia_elprov_event_data {
        elprov: elprov,
        args: args,
        clientside_only: 0,
        rt_id: core::ptr::null_mut::<SAFEARRAY>(),
        node: core::ptr::null_mut::<HUIANODE__>(),
    };
    let mut prov_opts: ProviderOptions = 0;
    let mut hr: HRESULT;

    hr = IRawElementProviderSimple_get_ProviderOptions(elprov, &raw mut prov_opts);
    if hr < 0 {
        return hr;
    }

    event_data.clientside_only = (!(prov_opts & ProviderOptions_ServerSideProvider)) as BOOL;
    hr = uia_event_for_each(
        (*args).simple_args.EventId,
        Some(uia_raise_elprov_event_callback),
        &raw mut event_data as *mut core::ffi::c_void,
        event_data.clientside_only,
    );
    if hr < 0 {
        WARN!("uia_event_for_each failed with hr %#lx\n", hr);
    }

    UiaNodeRelease(event_data.node);
    SafeArrayDestroy(event_data.rt_id);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseAutomationEvent(
    elprov: *mut IRawElementProviderSimple,
    id: EVENTID,
) -> HRESULT {
    let event_info: *const uia_event_info = uia_event_info_from_id(id);
    let mut args: *mut uia_event_args = core::ptr::null_mut::<uia_event_args>();
    let mut hr: HRESULT = 0;

    if elprov.is_null() {
        return E_INVALIDARG;
    }

    if event_info.is_null() || (*event_info).event_arg_type != EventArgsType_Simple as i32 {
        if event_info.is_null() {
            FIXME!("No event info structure for event id %d\n", id);
        } else {
            WARN!(
                "Wrong event raising function for event args type %d\n",
                (*event_info).event_arg_type
            );
        }

        return S_OK;
    }

    args = create_uia_event_args(event_info);
    if args.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = uia_raise_elprov_event(elprov, args);
    uia_event_args_release(args);
    if hr < 0 {
        return hr;
    }

    S_OK
}
