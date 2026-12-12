use crate::prelude::*;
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

#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
    #[bitfield(name = "LongFunction", ty = "DWORD", bits = "0..=0")]
    #[bitfield(name = "Persistent", ty = "DWORD", bits = "1..=1")]
    #[bitfield(name = "Private", ty = "DWORD", bits = "2..=31")]
    pub LongFunction_Persistent_Private: [u8; 4],
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub Flags: DWORD,
    pub s: C2RustUnnamed_6,
}

#[no_mangle]
pub static mut IID_IUnknown: GUID = _GUID {
    Data1: 0 as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IRtwqAsyncResult: GUID = _GUID {
    Data1: 0xac6b7889 as ::core::ffi::c_uint,
    Data2: 0x740 as ::core::ffi::c_ushort,
    Data3: 0x4d51 as ::core::ffi::c_ushort,
    Data4: [
        0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IRtwqAsyncCallback: GUID = _GUID {
    Data1: 0xa27003cf as ::core::ffi::c_uint,
    Data2: 0x2354 as ::core::ffi::c_ushort,
    Data3: 0x4f2a as ::core::ffi::c_ushort,
    Data4: [
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut next_item_key: LONG = 0;

static mut user_queues: [queue_handle; 124] = [queue_handle {
    obj: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    refcount: 0,
    generation: 0,
}; 124];

static mut next_free_user_queue: *mut queue_handle =
    ::core::ptr::null::<queue_handle>() as *mut queue_handle;

static mut next_unused_user_queue: *mut queue_handle =
    unsafe { &raw const user_queues as *mut queue_handle };

static mut queue_generation: WORD = 0;

static mut shared_mt_queue: DWORD = 0;

static mut queues_critsect_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut queues_section,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut queues_critsect_debug.ProcessLocksList,
            Blink: &raw mut queues_critsect_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut queues_section: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const queues_critsect_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut async_result_cache_critsect_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut async_result_cache_section,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut async_result_cache_critsect_debug.ProcessLocksList,
            Blink: &raw mut async_result_cache_critsect_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut async_result_cache_section: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const async_result_cache_critsect_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

#[no_mangle]
pub static mut async_result_cache: list = unsafe {
    list {
        next: &raw const async_result_cache as *mut list,
        prev: &raw const async_result_cache as *mut list,
    }
};

static mut startup_count: LONG = 0;

static mut platform_lock: LONG = 0;

static mut mta_cookie: CO_MTA_USAGE_COOKIE =
    ::core::ptr::null::<CO_MTA_USAGE_COOKIE__>() as *mut CO_MTA_USAGE_COOKIE__;

static mut priorities: [TP_CALLBACK_PRIORITY; 3] = [
    TP_CALLBACK_PRIORITY_HIGH,
    TP_CALLBACK_PRIORITY_NORMAL,
    TP_CALLBACK_PRIORITY_LOW,
];

static mut system_queues: [queue; 7] = [queue {
    IRtwqAsyncCallback_iface: IRtwqAsyncCallback {
        lpVtbl: ::core::ptr::null::<IRtwqAsyncCallbackVtbl>(),
    },
    ops: ::core::ptr::null::<queue_ops>(),
    pool: ::core::ptr::null::<TP_POOL>() as *mut TP_POOL,
    envs: [_TP_CALLBACK_ENVIRON_V3 {
        Version: 0,
        Pool: ::core::ptr::null::<_TP_POOL>() as *mut _TP_POOL,
        CleanupGroup: ::core::ptr::null::<_TP_CLEANUP_GROUP>() as *mut _TP_CLEANUP_GROUP,
        CleanupGroupCancelCallback: None,
        RaceDll: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        ActivationContext: ::core::ptr::null::<_ACTIVATION_CONTEXT>() as *mut _ACTIVATION_CONTEXT,
        FinalizationCallback: None,
        u: _TP_CALLBACK_ENVIRON_V3__bindgen_ty_1 { Flags: 0 },
        CallbackPriority: TP_CALLBACK_PRIORITY_HIGH,
        Size: 0,
    }; 3],
    cs: _RTL_CRITICAL_SECTION {
        DebugInfo: ::core::ptr::null::<_RTL_CRITICAL_SECTION_DEBUG>()
            as *mut _RTL_CRITICAL_SECTION_DEBUG,
        LockCount: 0,
        RecursionCount: 0,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0,
    },
    pending_items: list {
        next: ::core::ptr::null::<list>() as *mut list,
        prev: ::core::ptr::null::<list>() as *mut list,
    },
    id: 0,
    finalization_callback: None,
    target_queue: 0,
}; 7];

static mut pool_queue_ops: queue_ops = unsafe {
    queue_ops {
        init: Some(
            pool_queue_init as unsafe extern "C" fn(*const queue_desc, *mut queue) -> HRESULT,
        ),
        shutdown: Some(pool_queue_shutdown as unsafe extern "C" fn(*mut queue) -> BOOL),
        submit: Some(pool_queue_submit as unsafe extern "C" fn(*mut queue, *mut work_item) -> ()),
    }
};

static mut serial_queue_ops: queue_ops = unsafe {
    queue_ops {
        init: Some(
            serial_queue_init as unsafe extern "C" fn(*const queue_desc, *mut queue) -> HRESULT,
        ),
        shutdown: Some(serial_queue_shutdown as unsafe extern "C" fn(*mut queue) -> BOOL),
        submit: Some(serial_queue_submit as unsafe extern "C" fn(*mut queue, *mut work_item) -> ()),
    }
};

pub const FIRST_USER_QUEUE_HANDLE: i32 = 5;

pub const MAX_USER_QUEUE_HANDLES: usize = 124;

pub const WAIT_ITEM_KEY_MASK: u32 = 0x82000000;

pub const SCHEDULED_ITEM_KEY_MASK: u32 = 0x80000000;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct queue_handle {
    pub obj: *mut core::ffi::c_void,
    pub refcount: i32,
    pub generation: u16,
}

pub const RTWQ_CALLBACK_QUEUE_UNDEFINED: u32 = 0x00000000;
pub const RTWQ_CALLBACK_QUEUE_STANDARD: u32 = 0x00000001;
pub const RTWQ_CALLBACK_QUEUE_RT: u32 = 0x00000002;
pub const RTWQ_CALLBACK_QUEUE_IO: u32 = 0x00000003;
pub const RTWQ_CALLBACK_QUEUE_TIMER: u32 = 0x00000004;
pub const RTWQ_CALLBACK_QUEUE_MULTITHREADED: u32 = 0x00000005;
pub const RTWQ_CALLBACK_QUEUE_LONG_FUNCTION: u32 = 0x00000007;
pub const RTWQ_CALLBACK_QUEUE_PRIVATE_MASK: u32 = 0xffff0000;
pub const RTWQ_CALLBACK_QUEUE_ALL: u32 = 0xffffffff;

pub const RTWQ_FAST_IO_PROCESSING_CALLBACK: u32 = 0x00000001;
pub const RTWQ_SIGNAL_CALLBACK: u32 = 0x00000002;
pub const RTWQ_BLOCKING_CALLBACK: u32 = 0x00000004;
pub const RTWQ_REPLY_CALLBACK: u32 = 0x00000008;
pub const RTWQ_LOCALIZE_REMOTE_CALLBACK: u32 = 0x00000010;

pub const SYS_QUEUE_STANDARD: i32 = 0;
pub const SYS_QUEUE_RT: i32 = 1;
pub const SYS_QUEUE_IO: i32 = 2;
pub const SYS_QUEUE_TIMER: i32 = 3;
pub const SYS_QUEUE_MULTITHREADED: i32 = 4;
pub const SYS_QUEUE_DO_NOT_USE: i32 = 5;
pub const SYS_QUEUE_LONG_FUNCTION: i32 = 6;
pub const SYS_QUEUE_COUNT: i32 = 7;

pub const WORK_ITEM_WORK: i32 = 0;
pub const WORK_ITEM_TIMER: i32 = 1;
pub const WORK_ITEM_WAIT: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub union work_item_u {
    pub work_object: *mut TP_WORK,
    pub wait_object: *mut TP_WAIT,
    pub timer_object: *mut TP_TIMER,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_item {
    pub IUnknown_iface: IUnknown,
    pub refcount: i32,
    pub entry: list,
    pub result: *mut IRtwqAsyncResult,
    pub reply_result: *mut IRtwqAsyncResult,
    pub queue: *mut queue,
    pub key: RTWQWORKITEM_KEY,
    pub priority: i32,
    pub flags: u32,
    pub finalization_callback: PTP_SIMPLE_CALLBACK,
    pub type_: i32,
    pub u: work_item_u,
}

#[repr(C)]
pub struct queue_ops {
    pub init: unsafe extern "C" fn(desc: *const queue_desc, queue: *mut queue) -> HRESULT,
    pub shutdown: unsafe extern "C" fn(queue: *mut queue) -> BOOL,
    pub submit: unsafe extern "C" fn(queue: *mut queue, item: *mut work_item),
}

#[repr(C)]
pub struct queue_desc {
    pub queue_type: RTWQ_WORKQUEUE_TYPE,
    pub ops: *const queue_ops,
    pub target_queue: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct queue {
    pub IRtwqAsyncCallback_iface: IRtwqAsyncCallback,
    pub ops: *const queue_ops,
    pub pool: *mut TP_POOL,
    pub envs: [TP_CALLBACK_ENVIRON_V3; 3], // ARRAY_SIZE(priorities)
    pub cs: CRITICAL_SECTION,
    pub pending_items: list,
    pub id: u32,
    // Data used for serial queues only.
    pub finalization_callback: PTP_SIMPLE_CALLBACK,
    pub target_queue: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct async_result {
    pub result: RTWQASYNCRESULT,
    pub refcount: i32,
    pub object: *mut IUnknown,
    pub state: *mut IUnknown,
    pub entry: list,
}

#[repr(C)]
pub struct periodic_callback {
    pub IRtwqAsyncCallback_iface: IRtwqAsyncCallback,
    pub refcount: i32,
    pub callback: RTWQPERIODICCALLBACK,
}
unsafe extern "C" fn get_item_key(mut mask: DWORD, mut key: DWORD) -> RTWQWORKITEM_KEY {
    return (mask as RTWQWORKITEM_KEY) << 32 | key as RTWQWORKITEM_KEY;
}

unsafe extern "C" fn generate_item_key(mask: DWORD) -> RTWQWORKITEM_KEY {
    return get_item_key(mask, InterlockedIncrement(core::ptr::addr_of_mut!(next_item_key)) as DWORD);
}

unsafe extern "C" fn get_queue_obj(handle: DWORD) -> *mut queue_handle {
    let mut idx: u32 = (HIWORD!(handle) as i32 - FIRST_USER_QUEUE_HANDLE as i32) as u32;

    if idx < MAX_USER_QUEUE_HANDLES as u32 && user_queues[idx as usize].refcount != 0 {
        if LOWORD!(handle) as i32 == user_queues[idx as usize].generation as i32 {
            return (core::ptr::addr_of_mut!(user_queues) as *mut queue_handle).add(idx as usize);
        }
    }

    core::ptr::null_mut::<queue_handle>()
}

unsafe extern "C" fn work_item_impl_from_IUnknown(iface: *mut IUnknown) -> *mut work_item {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(work_item, IUnknown_iface)) as *mut work_item;
}

unsafe extern "C" fn lock_user_queue(queue: DWORD) -> HRESULT {
    let mut hr: HRESULT = RTWQ_E_INVALID_WORKQUEUE;
    let mut entry: *mut queue_handle;

    if (queue & RTWQ_CALLBACK_QUEUE_PRIVATE_MASK as DWORD) == 0 {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(queues_section));
    entry = get_queue_obj(queue);
    if !entry.is_null() && (*entry).refcount != 0 {
        (*entry).refcount += 1;
        hr = S_OK;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));
    return hr;
}

unsafe extern "C" fn unlock_user_queue(mut queue: DWORD) -> HRESULT {
    let mut hr: HRESULT = RTWQ_E_INVALID_WORKQUEUE;
    let mut entry: *mut queue_handle = core::ptr::null_mut::<queue_handle>();

    if (queue & (RTWQ_CALLBACK_QUEUE_PRIVATE_MASK as DWORD)) == 0 {
        return S_OK;
    }

    EnterCriticalSection(&raw mut queues_section);
    entry = get_queue_obj(queue);
    if !entry.is_null() && (*entry).refcount != 0 {
        (*entry).refcount -= 1;
        if (*entry).refcount == 0 {
            if shared_mt_queue == queue {
                shared_mt_queue = 0;
            }
            shutdown_queue((*entry).obj as *mut queue);
            free((*entry).obj);
            (*entry).obj = next_free_user_queue as *mut core::ffi::c_void;
            next_free_user_queue = entry;
        }
        hr = S_OK;
    }
    LeaveCriticalSection(&raw mut queues_section);
    return hr;
}

unsafe extern "C" fn queue_impl_from_IRtwqAsyncCallback(iface: *mut IRtwqAsyncCallback) -> *mut queue {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(queue, IRtwqAsyncCallback_iface)) as *mut queue;
}
unsafe extern "system" fn queue_serial_callback_QueryInterface(iface: *mut IRtwqAsyncCallback, riid: *const GUID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IRtwqAsyncCallback)) != 0 ||
            IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IRtwqAsyncCallback_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn queue_serial_callback_AddRef(
    iface: *mut IRtwqAsyncCallback,
) -> ULONG {
    2
}
unsafe extern "system" fn queue_serial_callback_Release(
    iface: *mut IRtwqAsyncCallback,
) -> ULONG {
    1
}

unsafe extern "system" fn queue_serial_callback_GetParameters(iface: *mut IRtwqAsyncCallback, flags: *mut DWORD, queue_id: *mut DWORD) -> HRESULT {
    let mut queue: *mut queue = queue_impl_from_IRtwqAsyncCallback(iface);

    *flags = 0;
    *queue_id = (*queue).id;

    return S_OK;
}
unsafe extern "system" fn queue_serial_callback_Invoke(
    iface: *mut IRtwqAsyncCallback,
    result: *mut IRtwqAsyncResult,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn get_system_queue(mut queue_id: DWORD) -> *mut queue {
    if (RTWQ_CALLBACK_QUEUE_PRIVATE_MASK as DWORD & queue_id) != 0 {
        return core::ptr::null_mut::<queue>();
    }
    match queue_id {
        RTWQ_CALLBACK_QUEUE_STANDARD | RTWQ_CALLBACK_QUEUE_RT | RTWQ_CALLBACK_QUEUE_IO | RTWQ_CALLBACK_QUEUE_TIMER | RTWQ_CALLBACK_QUEUE_MULTITHREADED | RTWQ_CALLBACK_QUEUE_LONG_FUNCTION => {}
        _ => {
            queue_id = RTWQ_CALLBACK_QUEUE_STANDARD as DWORD;
        }
    }
    return (core::ptr::addr_of_mut!(system_queues) as *mut queue)
        .offset(queue_id.wrapping_sub(1 as DWORD) as isize) as *mut queue;
}
unsafe extern "system" fn standard_queue_cleanup_callback(
    object_data: *mut core::ffi::c_void,
    group_data: *mut core::ffi::c_void,
) {}

unsafe extern "C" fn pool_queue_init(desc: *const queue_desc, queue: *mut queue) -> HRESULT {
    let mut env: TP_CALLBACK_ENVIRON_V3 = core::mem::zeroed();
    let mut max_thread: u32 = 0;
    let mut i: u32 = 0;

    (*queue).pool = CreateThreadpool(core::ptr::null_mut());

    memset(
        core::ptr::addr_of_mut!(env) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<TP_CALLBACK_ENVIRON_V3>() as usize,
    );
    env.Version = 3;
    env.Size = core::mem::size_of::<TP_CALLBACK_ENVIRON_V3>() as DWORD;
    env.Pool = (*queue).pool;
    env.CleanupGroup = CreateThreadpoolCleanupGroup();
    env.CleanupGroupCancelCallback = Some(standard_queue_cleanup_callback);
    env.CallbackPriority = TP_CALLBACK_PRIORITY_NORMAL;
    i = 0;
    while (i as usize) < ARRAY_SIZE!((*queue).envs) as usize {
        (*queue).envs[i as usize] = env;
        (*queue).envs[i as usize].CallbackPriority = priorities[i as usize];
        i += 1;
    }
    list_init(core::ptr::addr_of_mut!((*queue).pending_items));
    InitializeCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

    max_thread = if (*desc).queue_type == RTWQ_STANDARD_WORKQUEUE
        || (*desc).queue_type == RTWQ_WINDOW_WORKQUEUE
    {
        1
    } else {
        4
    };

    SetThreadpoolThreadMinimum((*queue).pool, 1);
    SetThreadpoolThreadMaximum((*queue).pool, max_thread);

    if (*desc).queue_type == RTWQ_WINDOW_WORKQUEUE {
        FIXME!("RTWQ_WINDOW_WORKQUEUE is not supported.\n");
    }

    return S_OK;
}

unsafe extern "C" fn pool_queue_shutdown(queue: *mut queue) -> BOOL {
    if (*queue).pool.is_null() {
        return (FALSE) as BOOL;
    }
    CloseThreadpoolCleanupGroupMembers(
        (*queue).envs[0 as usize].CleanupGroup,
        (FALSE as i32),
        core::ptr::null_mut(),
    );
    CloseThreadpool((*queue).pool);
    (*queue).pool = core::ptr::null_mut();
    return (TRUE) as BOOL;
}

unsafe extern "system" fn standard_queue_worker(
    instance: *mut TP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    work: *mut TP_WORK,
) {
    let item: *mut work_item = context as *mut work_item;
    let result: *mut RTWQASYNCRESULT = (*item).result as *mut RTWQASYNCRESULT;

    IRtwqAsyncCallback_Invoke(
        (*result).pCallback,
        if !(*item).reply_result.is_null() {
            (*item).reply_result
        } else {
            (*item).result
        },
    );

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "C" fn pool_queue_submit(queue: *mut queue, item: *mut work_item) {
    let mut callback_priority: TP_CALLBACK_PRIORITY;
    let mut env: TP_CALLBACK_ENVIRON_V3 = core::mem::zeroed();

    if (*item).priority == 0 {
        callback_priority = TP_CALLBACK_PRIORITY_NORMAL;
    } else if (*item).priority < 0 {
        callback_priority = TP_CALLBACK_PRIORITY_LOW;
    } else {
        callback_priority = TP_CALLBACK_PRIORITY_HIGH;
    }

    env = (*queue).envs[callback_priority as usize];
    env.FinalizationCallback = (*item).finalization_callback;
    /* Worker pool callback will release one reference. Grab one more to keep object alive when
       we need finalization callback. */
    if (*item).finalization_callback.is_some() {
        IUnknown_AddRef(&raw mut (*item).IUnknown_iface);
    }
    (*item).u.work_object = CreateThreadpoolWork(
        Some(standard_queue_worker),
        item as PVOID,
        &raw mut env as *mut TP_CALLBACK_ENVIRON,
    );
    (*item).type_ = WORK_ITEM_WORK;
    SubmitThreadpoolWork((*item).u.work_object);
}

unsafe extern "C" fn serial_queue_get_next(
    queue: *mut queue,
    item: *mut work_item,
) -> *mut work_item {
    let mut next_item: *mut work_item = core::ptr::null_mut();
    list_remove(core::ptr::addr_of_mut!((*item).entry));
    if list_empty(core::ptr::addr_of_mut!((*(*item).queue).pending_items)) == 0 {
        next_item = (list_head(core::ptr::addr_of_mut!((*(*item).queue).pending_items))
            as *mut u8)
            .offset(-(core::mem::offset_of!(work_item, entry) as isize))
            as *mut work_item;
    }
    return next_item;
}
unsafe extern "system" fn serial_queue_finalization_callback(instance: PTP_CALLBACK_INSTANCE, user_data: *mut core::ffi::c_void) {
    let mut item: *mut work_item = user_data as *mut work_item;
    let mut next_item: *mut work_item = core::ptr::null_mut();
    let mut target_queue: *mut queue = core::ptr::null_mut();
    let mut queue: *mut queue = (*item).queue;
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

    next_item = serial_queue_get_next(queue, item);
    if !next_item.is_null() {
        hr = grab_queue((*queue).target_queue, core::ptr::addr_of_mut!(target_queue));
        if hr >= 0 {
            (*(*target_queue).ops)
                .submit
                .unwrap_unchecked()(target_queue, next_item);
        } else {
            WARN!("Failed to grab queue for id %#lx, hr %#lx.\n", (*queue).target_queue, hr);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "C" fn serial_queue_init(desc: *const queue_desc, queue: *mut queue) -> HRESULT {
    (*queue).IRtwqAsyncCallback_iface.lpVtbl = &raw const queue_serial_callback_vtbl;
    (*queue).target_queue = (*desc).target_queue;
    lock_user_queue((*queue).target_queue);
    (*queue).finalization_callback = Some(serial_queue_finalization_callback);

    return S_OK;
}

unsafe extern "C" fn serial_queue_shutdown(queue: *mut queue) -> BOOL {
    unlock_user_queue((*queue).target_queue);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn serial_queue_is_ack_token(queue: *mut queue, item: *mut work_item) -> *mut work_item {
    let mut async_result: *mut RTWQASYNCRESULT = (*item).result as *mut RTWQASYNCRESULT;
    let mut head: *mut work_item = core::ptr::null_mut::<work_item>();
    if list_empty(core::ptr::addr_of_mut!((*queue).pending_items)) != 0 {
        return core::ptr::null_mut::<work_item>();
    }
    head = (list_head(core::ptr::addr_of_mut!((*queue).pending_items)) as *mut core::ffi::c_char)
        .offset(
            -(core::mem::offset_of!(work_item, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut work_item;
    if (*head).reply_result == (*item).result
        && (*async_result).pCallback == core::ptr::addr_of_mut!((*queue).IRtwqAsyncCallback_iface)
    {
        return head;
    }
    return core::ptr::null_mut::<work_item>();
}

unsafe extern "C" fn serial_queue_submit(queue: *mut queue, item: *mut work_item) {
    let mut head: *mut work_item = core::ptr::null_mut();
    let mut next_item: *mut work_item = core::ptr::null_mut();
    let mut target_queue: *mut queue = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    /* In reply mode queue will advance when 'reply_result' is invoked, in regular mode it will advance automatically,
       via finalization callback. */

    if ((*item).flags & RTWQ_REPLY_CALLBACK) != 0 {
        hr = RtwqCreateAsyncResult(
            core::ptr::null_mut(),
            &raw mut (*queue).IRtwqAsyncCallback_iface,
            core::ptr::null_mut(),
            &raw mut (*item).reply_result,
        );
        if hr < 0 {
            WARN!("Failed to create reply object, hr %#lx.\n", hr);
        }
    } else {
        (*item).finalization_callback = (*queue).finalization_callback;
    }

    /* Serial queues could be chained together, detach from current queue before transitioning item to this one.
       Items are not detached when submitted to pool queues, because pool queues won't forward them further. */
    EnterCriticalSection(&raw mut (*(*item).queue).cs);
    list_remove(&raw mut (*item).entry);
    LeaveCriticalSection(&raw mut (*(*item).queue).cs);

    EnterCriticalSection(&raw mut (*queue).cs);

    (*item).queue = queue;

    head = serial_queue_is_ack_token(queue, item);
    if !head.is_null() {
        /* Ack receipt token - pop waiting item, advance. */
        next_item = serial_queue_get_next(queue, head);
        IUnknown_Release(&raw mut (*head).IUnknown_iface);
    } else {
        if list_empty(&raw mut (*queue).pending_items) != 0 {
            next_item = item;
        }
        list_add_tail(&raw mut (*queue).pending_items, &raw mut (*item).entry);
        IUnknown_AddRef(&raw mut (*item).IUnknown_iface);
    }

    if !next_item.is_null() {
        hr = grab_queue((*queue).target_queue, &raw mut target_queue);
        if hr >= 0 {
            (*(*target_queue).ops)
                .submit
                .unwrap_unchecked()(target_queue, next_item);
        } else {
            WARN!(
                "Failed to grab queue for id %#lx, hr %#lx.\n",
                (*queue).target_queue,
                hr
            );
        }
    }

    LeaveCriticalSection(&raw mut (*queue).cs);
}

unsafe extern "system" fn work_item_QueryInterface(iface: *mut IUnknown, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *obj = iface as *mut core::ffi::c_void;
        IUnknown_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn work_item_AddRef(iface: *mut IUnknown) -> ULONG {
    let item: *mut work_item = work_item_impl_from_IUnknown(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*item).refcount)) as ULONG;
}

unsafe extern "system" fn work_item_Release(iface: *mut IUnknown) -> ULONG {
    let item: *mut work_item = work_item_impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*item).refcount)) as ULONG;

    if refcount == 0 {
        match (*item).type_ {
            WORK_ITEM_WORK => {
                if !(*item).u.work_object.is_null() {
                    CloseThreadpoolWork((*item).u.work_object as PTP_WORK);
                }
            }
            WORK_ITEM_WAIT => {
                if !(*item).u.wait_object.is_null() {
                    CloseThreadpoolWait((*item).u.wait_object as PTP_WAIT);
                }
            }
            WORK_ITEM_TIMER => {
                if !(*item).u.timer_object.is_null() {
                    CloseThreadpoolTimer((*item).u.timer_object as PTP_TIMER);
                }
            }
            _ => {}
        }
        if !(*item).reply_result.is_null() {
            IRtwqAsyncResult_Release((*item).reply_result);
        }
        IRtwqAsyncResult_Release((*item).result);
        free(item as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "C" fn alloc_work_item(
    queue: *mut queue,
    priority: LONG,
    result: *mut IRtwqAsyncResult,
) -> *mut work_item {
    let async_result: *mut RTWQASYNCRESULT = result as *mut RTWQASYNCRESULT;
    let mut flags: DWORD = 0;
    let mut queue_id: DWORD = 0;
    let mut item: *mut work_item;

    item = calloc(1, (core::mem::size_of::<work_item>() as size_t) as _) as *mut work_item;

    (*item).IUnknown_iface.lpVtbl = core::ptr::addr_of!(work_item_vtbl);
    (*item).result = result;
    IRtwqAsyncResult_AddRef((*item).result);
    (*item).refcount = 1;
    (*item).queue = queue;
    list_init(core::ptr::addr_of_mut!((*item).entry));
    (*item).priority = priority;

    if (IRtwqAsyncCallback_GetParameters((*async_result).pCallback, core::ptr::addr_of_mut!(flags), core::ptr::addr_of_mut!(queue_id)) >= 0) {
        (*item).flags = flags;
    }

    return item;
}

unsafe extern "C" fn init_work_queue(desc: *const queue_desc, queue: *mut queue) {
    assert!(!(*desc).ops.is_null());

    (*queue).ops = (*desc).ops;
    if (*(*queue).ops).init.unwrap_unchecked()(desc, queue) >= 0 {
        list_init(core::ptr::addr_of_mut!((*queue).pending_items));
        InitializeCriticalSection(core::ptr::addr_of_mut!((*queue).cs));
    }
}

unsafe extern "C" fn grab_queue(queue_id: DWORD, ret: *mut *mut queue) -> HRESULT {
    let mut queue: *mut queue = get_system_queue(queue_id);
    let mut queue_type: RTWQ_WORKQUEUE_TYPE;
    let mut entry: *mut queue_handle;

    *ret = core::ptr::null_mut();

    if (*system_queues.as_ptr().add(SYS_QUEUE_STANDARD as usize)).pool.is_null() {
        return RTWQ_E_SHUTDOWN;
    }

    if !queue.is_null() && !(*queue).pool.is_null() {
        *ret = queue;
        return S_OK;
    } else if !queue.is_null() {
        let mut desc: queue_desc = queue_desc {
            queue_type: 0,
            ops: core::ptr::null(),
            target_queue: 0,
        };

        EnterCriticalSection(core::ptr::addr_of_mut!(queues_section));
        match queue_id {
            RTWQ_CALLBACK_QUEUE_IO | RTWQ_CALLBACK_QUEUE_MULTITHREADED | RTWQ_CALLBACK_QUEUE_LONG_FUNCTION => {
                queue_type = RTWQ_MULTITHREADED_WORKQUEUE;
            }
            _ => {
                queue_type = RTWQ_STANDARD_WORKQUEUE;
            }
        }

        desc.queue_type = queue_type;
        desc.ops = core::ptr::addr_of!(pool_queue_ops);
        desc.target_queue = 0;
        init_work_queue(core::ptr::addr_of_mut!(desc), queue);
        LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));
        *ret = queue;
        return S_OK;
    }

    /* Handles user queues. */
    entry = get_queue_obj(queue_id);
    if !entry.is_null() {
        *ret = (*entry).obj as *mut queue;
    }

    return if !(*ret).is_null() {
        S_OK
    } else {
        RTWQ_E_INVALID_WORKQUEUE
    };
}

unsafe extern "C" fn shutdown_queue(queue: *mut queue) {
    let mut item: *mut work_item = core::ptr::null_mut::<work_item>();
    let mut item2: *mut work_item = core::ptr::null_mut::<work_item>();

    if (*queue).ops.is_null()
        || (*(*queue).ops).shutdown.unwrap_unchecked()(queue) == 0
    {
        return;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*queue).cs));
    item = ((*queue).pending_items.Flink as *mut u8)
        .offset(-(core::mem::offset_of!(work_item, entry) as isize)) as *mut work_item;
    item2 = ((*item).entry.Flink as *mut u8)
        .offset(-(core::mem::offset_of!(work_item, entry) as isize)) as *mut work_item;
    while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*queue).pending_items) {
        list_remove(core::ptr::addr_of_mut!((*item).entry));
        IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
        item = item2;
        item2 = ((*item).entry.Flink as *mut u8)
            .offset(-(core::mem::offset_of!(work_item, entry) as isize)) as *mut work_item;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

    DeleteCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

    memset(
        queue as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<queue>() as usize,
    );
}

unsafe extern "C" fn queue_submit_item(
    queue: *mut queue,
    priority: LONG,
    result: *mut IRtwqAsyncResult,
) -> HRESULT {
    let mut item: *mut work_item;
    item = alloc_work_item(queue, priority, result);
    if item.is_null() {
        return E_OUTOFMEMORY;
    }
    ((*(*queue).ops).submit).unwrap_unchecked()(queue, item);

    return S_OK;
}

unsafe extern "C" fn queue_put_work_item(queue_id: DWORD, priority: LONG, result: *mut IRtwqAsyncResult) -> HRESULT {
    let mut queue: *mut queue = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = grab_queue(queue_id, core::ptr::addr_of_mut!(queue));
    if hr < 0 {
        return hr;
    }

    return queue_submit_item(queue, priority, result);
}

unsafe extern "C" fn invoke_async_callback(result: *mut IRtwqAsyncResult) -> HRESULT {
    let result_data: *mut RTWQASYNCRESULT = result as *mut RTWQASYNCRESULT;
    let mut queue: DWORD = RTWQ_CALLBACK_QUEUE_STANDARD;
    let mut flags: DWORD = core::mem::zeroed();
    let mut hr: HRESULT;

    if (IRtwqAsyncCallback_GetParameters((*result_data).pCallback, core::ptr::addr_of_mut!(flags), core::ptr::addr_of_mut!(queue)) < 0) {
        queue = RTWQ_CALLBACK_QUEUE_STANDARD;
    }

    if (lock_user_queue(queue) < 0) {
        queue = RTWQ_CALLBACK_QUEUE_STANDARD;
    }

    hr = queue_put_work_item(queue, 0, result);

    unlock_user_queue(queue);

    return hr;
}

unsafe extern "C" fn queue_release_pending_item(item: *mut work_item) -> BOOL {
    let queue: *mut queue = (*item).queue;
    let mut ret: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*queue).cs));
    if (*item).key != 0 {
        list_remove(core::ptr::addr_of_mut!((*item).entry));
        ret = (TRUE) as BOOL;
        (*item).key = 0;
        IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));
    return ret;
}

unsafe extern "system" fn waiting_item_callback(
    instance: *mut TP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    wait: *mut TP_WAIT,
    wait_result: TP_WAIT_RESULT,
) {
    let item: *mut work_item = context as *mut work_item;

    invoke_async_callback((*item).result);

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "system" fn waiting_item_cancelable_callback(instance: *mut TP_CALLBACK_INSTANCE, context: *mut core::ffi::c_void, wait: *mut TP_WAIT, wait_result: TP_WAIT_RESULT) {
    let mut item: *mut work_item = context as *mut work_item;

    if queue_release_pending_item(item) != 0 {
        invoke_async_callback((*item).result);
    }

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "system" fn scheduled_item_callback(
    instance: *mut TP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    timer: *mut TP_TIMER,
) {
    let mut item: *mut work_item = context as *mut work_item;

    invoke_async_callback((*item).result);

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "system" fn scheduled_item_cancelable_callback(
    instance: *mut TP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    timer: *mut TP_TIMER,
) {
    let item: *mut work_item = context as *mut work_item;

    if queue_release_pending_item(item) != 0 {
        invoke_async_callback((*item).result);
    }

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "system" fn periodic_item_callback(
    instance: *mut TP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    timer: *mut TP_TIMER,
) {
    let mut item: *mut work_item = context as *mut work_item;

    IUnknown_AddRef(core::ptr::addr_of_mut!((*item).IUnknown_iface));

    invoke_async_callback((*item).result);

    IUnknown_Release(core::ptr::addr_of_mut!((*item).IUnknown_iface));
}

unsafe extern "C" fn queue_mark_item_pending(
    mask: DWORD,
    item: *mut work_item,
    key: *mut RTWQWORKITEM_KEY,
) {
    *key = generate_item_key(mask);
    (*item).key = *key;

    EnterCriticalSection(&raw mut (*(*item).queue).cs);
    list_add_tail(&raw mut (*(*item).queue).pending_items, &raw mut (*item).entry);
    IUnknown_AddRef(&raw mut (*item).IUnknown_iface);
    LeaveCriticalSection(&raw mut (*(*item).queue).cs);
}

unsafe extern "C" fn queue_submit_wait(
    mut queue: *mut queue,
    mut event: HANDLE,
    mut priority: LONG,
    mut result: *mut IRtwqAsyncResult,
    mut key: *mut RTWQWORKITEM_KEY,
) -> HRESULT {
    let mut callback: PTP_WAIT_CALLBACK = None;
    let mut item: *mut work_item = ::core::ptr::null_mut::<work_item>();
    item = alloc_work_item(queue, priority, result);
    if item.is_null() {
        return E_OUTOFMEMORY;
    }
    if !key.is_null() {
        queue_mark_item_pending(WAIT_ITEM_KEY_MASK as DWORD, item, key);
        callback = Some(waiting_item_cancelable_callback);
    } else {
        callback = Some(waiting_item_callback);
    }
    (*item).u.wait_object = CreateThreadpoolWait(
        callback,
        item as PVOID,
        (&raw mut (*queue).envs as *mut TP_CALLBACK_ENVIRON_V3)
            .offset(TP_CALLBACK_PRIORITY_NORMAL as isize)
            as *mut TP_CALLBACK_ENVIRON_V3 as PTP_CALLBACK_ENVIRON,
    ) as *mut TP_WAIT;
    (*item).type_ = WORK_ITEM_WAIT;
    SetThreadpoolWait(
        (*item).u.wait_object as PTP_WAIT,
        event,
        ::core::ptr::null_mut::<FILETIME>(),
    );
    WINE_TRACE!("dispatched %p.\n", result);
    return S_OK;
}

unsafe extern "C" fn queue_submit_timer(
    queue: *mut queue,
    result: *mut IRtwqAsyncResult,
    timeout: INT64,
    period: DWORD,
    key: *mut RTWQWORKITEM_KEY,
) -> HRESULT {
    let mut callback: PTP_TIMER_CALLBACK;
    let mut item: *mut work_item;
    let mut filetime: FILETIME = core::mem::zeroed();
    let mut t: LARGE_INTEGER = core::mem::zeroed();

    item = alloc_work_item(queue, 0, result);
    if item.is_null() {
        return E_OUTOFMEMORY;
    }

    if !key.is_null() {
        queue_mark_item_pending(SCHEDULED_ITEM_KEY_MASK, item, key);
    }

    if period != 0 {
        callback = Some(periodic_item_callback);
    } else {
        callback = (if !key.is_null() {
            Some(
                scheduled_item_cancelable_callback,
            )
        } else {
            Some(
                scheduled_item_callback,
            )
        }) as PTP_TIMER_CALLBACK;
    }

    t.QuadPart = timeout * 1000 * 10;
    filetime.dwLowDateTime = t.u.LowPart;
    filetime.dwHighDateTime = (t.u.HighPart) as u32;

    (*item).u.timer_object = CreateThreadpoolTimer(
        callback,
        item as PVOID,
        (&raw mut (*queue).envs as *mut TP_CALLBACK_ENVIRON_V3)
            .offset(TP_CALLBACK_PRIORITY_NORMAL as isize)
            as *mut TP_CALLBACK_ENVIRON_V3 as *mut TP_CALLBACK_ENVIRON,
    ) as *mut TP_TIMER;
    (*item).type_ = WORK_ITEM_TIMER;
    SetThreadpoolTimer(
        (*item).u.timer_object as PTP_TIMER,
        &raw mut filetime,
        period,
        0,
    );

    TRACE!("dispatched %p.\n", result);

    return S_OK;
}

unsafe extern "C" fn queue_cancel_item(queue: *mut queue, key: RTWQWORKITEM_KEY) -> HRESULT {
    let mut key = key;
    let mut wait_object: *mut TP_WAIT = core::ptr::null_mut::<TP_WAIT>();
    let mut timer_object: *mut TP_TIMER = core::ptr::null_mut::<TP_TIMER>();
    let mut item: *mut work_item = core::ptr::null_mut::<work_item>();

    EnterCriticalSection(core::ptr::addr_of_mut!((*queue).cs));
    item = ((*queue).pending_items.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(work_item, entry) as core::ffi::c_ulonglong
            as isize),
    ) as *mut work_item;
    while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*queue).pending_items) {
        if (*item).key == key {
            key >>= 32;
            (*(*item).IUnknown_iface.lpVtbl).AddRef.unwrap_unchecked()(
                core::ptr::addr_of_mut!((*item).IUnknown_iface),
            );
            if key & (WAIT_ITEM_KEY_MASK as RTWQWORKITEM_KEY) == (WAIT_ITEM_KEY_MASK as _) {
                wait_object = (*item).u.wait_object;
                (*item).u.wait_object = core::ptr::null_mut::<TP_WAIT>();
                LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

                SetThreadpoolWait(
                    wait_object as PTP_WAIT,
                    core::ptr::null_mut(),
                    core::ptr::null_mut::<FILETIME>(),
                );
                WaitForThreadpoolWaitCallbacks(wait_object as PTP_WAIT, (TRUE as i32));
                CloseThreadpoolWait(wait_object as PTP_WAIT);
            } else if key & (SCHEDULED_ITEM_KEY_MASK as RTWQWORKITEM_KEY) == (SCHEDULED_ITEM_KEY_MASK as _) {
                timer_object = (*item).u.timer_object;
                (*item).u.timer_object = core::ptr::null_mut::<TP_TIMER>();
                LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

                SetThreadpoolTimer(
                    timer_object as PTP_TIMER,
                    core::ptr::null_mut::<FILETIME>(),
                    0,
                    0,
                );
                WaitForThreadpoolTimerCallbacks(timer_object as PTP_TIMER, (TRUE as i32));
                CloseThreadpoolTimer(timer_object as PTP_TIMER);
            } else {
                WARN!("Unknown item key mask %#I64x.\n", key);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));
            }

            if queue_release_pending_item(item) != 0 {
                if key & (WAIT_ITEM_KEY_MASK as RTWQWORKITEM_KEY) == (WAIT_ITEM_KEY_MASK as _) {
                    IRtwqAsyncResult_SetStatus((*item).result, RTWQ_E_OPERATION_CANCELLED);
                    invoke_async_callback((*item).result);
                }
                (*(*item).IUnknown_iface.lpVtbl).Release.unwrap_unchecked()(
                    core::ptr::addr_of_mut!((*item).IUnknown_iface),
                );
            }
            (*(*item).IUnknown_iface.lpVtbl).Release.unwrap_unchecked()(
                core::ptr::addr_of_mut!((*item).IUnknown_iface),
            );
            return S_OK;
        }
        item = ((*item).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(work_item, entry) as core::ffi::c_ulonglong
                as isize),
        ) as *mut work_item;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*queue).cs));

    return RTWQ_E_NOT_FOUND;
}

unsafe extern "C" fn alloc_user_queue(
    desc: *const queue_desc,
    queue_id: *mut DWORD,
) -> HRESULT {
    let mut entry: *mut queue_handle = core::ptr::null_mut::<queue_handle>();
    let mut queue: *mut queue = core::ptr::null_mut::<queue>();
    let mut idx: core::ffi::c_uint = 0;

    *queue_id = RTWQ_CALLBACK_QUEUE_UNDEFINED as DWORD;

    if startup_count <= 0 as LONG || platform_lock <= 0 as LONG {
        return RTWQ_E_SHUTDOWN as HRESULT;
    }

    queue = calloc((1 as size_t) as _, (core::mem::size_of::<queue>() as size_t) as _) as *mut queue;
    if queue.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    init_work_queue(desc, queue);

    EnterCriticalSection(core::ptr::addr_of_mut!(queues_section));

    entry = next_free_user_queue;
    if !entry.is_null() {
        next_free_user_queue = (*entry).obj as *mut queue_handle;
    } else if next_unused_user_queue
        < (core::ptr::addr_of_mut!(user_queues) as *mut queue_handle).offset(MAX_USER_QUEUE_HANDLES as isize)
    {
        let fresh15 = next_unused_user_queue;
        next_unused_user_queue = next_unused_user_queue.offset(1);
        entry = fresh15;
    } else {
        LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));
        free(queue as *mut core::ffi::c_void);
        WARN!("Out of user queue handles.\n");
        return E_OUTOFMEMORY as HRESULT;
    }

    (*entry).refcount = 1 as LONG;
    (*entry).obj = queue as *mut core::ffi::c_void;
    queue_generation = queue_generation.wrapping_add(1);
    if queue_generation as core::ffi::c_int == 0xffff as core::ffi::c_int {
        queue_generation = 1 as WORD;
    }
    (*entry).generation = queue_generation;
    idx = ((entry.offset_from(core::ptr::addr_of_mut!(user_queues) as *mut queue_handle) as core::ffi::c_longlong)
        + FIRST_USER_QUEUE_HANDLE as core::ffi::c_longlong) as core::ffi::c_uint;
    *queue_id = ((idx << 16 as core::ffi::c_uint)
        | (*entry).generation as core::ffi::c_uint) as DWORD;

    LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));

    return S_OK as HRESULT;
}

unsafe extern "C" fn impl_from_IRtwqAsyncResult(iface: *mut IRtwqAsyncResult) -> *mut async_result {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(async_result, result.AsyncResult))) as *mut async_result;
}

unsafe extern "C" fn free_async_result(result: *mut async_result) {
    free(result as *mut core::ffi::c_void);
    RtwqUnlockPlatform();
}

unsafe extern "C" fn async_result_cache_push(result: *mut async_result) -> BOOL {
    let mut pushed: BOOL;
    EnterCriticalSection(core::ptr::addr_of_mut!(async_result_cache_section));
    pushed = (startup_count > 0) as BOOL;
    if pushed != 0 {
        list_add_head(
            core::ptr::addr_of_mut!(async_result_cache),
            core::ptr::addr_of_mut!((*result).entry),
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(async_result_cache_section));

    return pushed;
}

unsafe extern "C" fn async_result_cache_pop() -> *mut async_result {
    let mut result: *mut async_result = core::ptr::null_mut();
    let mut head: *mut list = core::ptr::null_mut();
    EnterCriticalSection(core::ptr::addr_of_mut!(async_result_cache_section));
    head = list_head(core::ptr::addr_of_mut!(async_result_cache));
    if !head.is_null() {
        list_remove(head);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(async_result_cache_section));
    if head.is_null() {
        return core::ptr::null_mut();
    }
    result = (head as *mut core::ffi::c_char).offset(-(core::mem::offset_of!(async_result, entry) as isize)) as *mut async_result;
    memset(
        core::ptr::addr_of_mut!((*result).result) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<RTWQASYNCRESULT>(),
    );
    result
}

unsafe extern "C" fn async_result_cache_clear() {
    let mut cur: *mut async_result = core::ptr::null_mut();
    let mut cur2: *mut async_result = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(async_result_cache_section));

    cur = ((*core::ptr::addr_of_mut!(async_result_cache)).next as *mut u8)
        .offset(-(core::mem::offset_of!(async_result, entry) as isize)) as *mut async_result;
    cur2 = (((*cur).entry.next) as *mut u8)
        .offset(-(core::mem::offset_of!(async_result, entry) as isize)) as *mut async_result;
    while core::ptr::addr_of_mut!((*cur).entry) as usize
        != core::ptr::addr_of_mut!(async_result_cache) as usize
    {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_async_result(cur);
        cur = cur2;
        cur2 = (((*cur).entry.next) as *mut u8)
            .offset(-(core::mem::offset_of!(async_result, entry) as isize)) as *mut async_result;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(async_result_cache_section));
}

unsafe extern "system" fn async_result_QueryInterface(iface: *mut IRtwqAsyncResult, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IRtwqAsyncResult))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
    {
        *obj = iface as *mut core::ffi::c_void;
        IRtwqAsyncResult_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn async_result_AddRef(iface: *mut IRtwqAsyncResult) -> ULONG {
    let result: *mut async_result = impl_from_IRtwqAsyncResult(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*result).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn async_result_Release(iface: *mut IRtwqAsyncResult) -> ULONG {
    let mut result: *mut async_result = impl_from_IRtwqAsyncResult(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*result).refcount)) as ULONG;

    if refcount == 0 {
        if !(*result).result.pCallback.is_null() {
            IRtwqAsyncCallback_Release((*result).result.pCallback);
        }
        if !(*result).object.is_null() {
            IUnknown_Release((*result).object);
        }
        if !(*result).state.is_null() {
            IUnknown_Release((*result).state);
        }
        if !(*result).result.hEvent.is_null() {
            CloseHandle((*result).result.hEvent);
        }

        if async_result_cache_push(result) == 0 {
            free_async_result(result);
        }
    }

    return refcount;
}
unsafe extern "system" fn async_result_GetState(iface: *mut IRtwqAsyncResult, state: *mut *mut IUnknown) -> HRESULT {
    let result: *mut async_result = impl_from_IRtwqAsyncResult(iface);

    if (*result).state.is_null() {
        return E_POINTER;
    }

    *state = (*result).state;
    IUnknown_AddRef(*state);

    return S_OK;
}

unsafe extern "system" fn async_result_GetStatus(iface: *mut IRtwqAsyncResult) -> HRESULT {
    let result: *mut async_result = impl_from_IRtwqAsyncResult(iface);

    TRACE!("%p.\n", iface);

    return (*result).result.hrStatusResult;
}

unsafe extern "system" fn async_result_SetStatus(iface: *mut IRtwqAsyncResult, status: HRESULT) -> HRESULT {
    let result: *mut async_result = impl_from_IRtwqAsyncResult(iface);

    (*result).result.hrStatusResult = status;

    return S_OK;
}

unsafe extern "system" fn async_result_GetObject(iface: *mut IRtwqAsyncResult, object: *mut *mut IUnknown) -> HRESULT {
    let result: *mut async_result = impl_from_IRtwqAsyncResult(iface);

    if (*result).object.is_null() {
        return E_POINTER;
    }

    *object = (*result).object;
    IUnknown_AddRef(*object);

    return S_OK;
}
unsafe extern "system" fn async_result_GetStateNoAddRef(iface: *mut IRtwqAsyncResult) -> *mut IUnknown {
    let result: *mut async_result = impl_from_IRtwqAsyncResult(iface);

    return (*result).state;
}

unsafe extern "C" fn create_async_result(
    mut object: *mut IUnknown,
    mut callback: *mut IRtwqAsyncCallback,
    mut state: *mut IUnknown,
    mut out: *mut *mut IRtwqAsyncResult,
) -> HRESULT {
    let mut result: *mut async_result = core::ptr::null_mut::<async_result>();
    if out.is_null() {
        return E_INVALIDARG;
    }
    result = async_result_cache_pop();
    if result.is_null() {
        result = calloc(
            (1 as size_t) as _,
            (core::mem::size_of::<async_result>() as size_t) as _,
        ) as *mut async_result;
        if result.is_null() {
            return E_OUTOFMEMORY;
        }
        RtwqLockPlatform();
    }
    (*result).result.AsyncResult.lpVtbl = &raw const async_result_vtbl;
    (*result).refcount = 1 as LONG;
    (*result).object = object;
    if !(*result).object.is_null() {
        IUnknown_AddRef((*result).object);
    }
    (*result).result.pCallback = callback;
    if !(*result).result.pCallback.is_null() {
        IRtwqAsyncCallback_AddRef((*result).result.pCallback);
    }
    (*result).state = state;
    if !(*result).state.is_null() {
        IUnknown_AddRef((*result).state);
    }
    *out = &raw mut (*result).result.AsyncResult;
    WINE_TRACE!("Created async result object %p.\n", *out);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqCreateAsyncResult(
    object: *mut IUnknown,
    callback: *mut IRtwqAsyncCallback,
    state: *mut IUnknown,
    out: *mut *mut IRtwqAsyncResult,
) -> HRESULT {
    TRACE!("%p, %p, %p, %p.\n", object, callback, state, out);
    create_async_result(object, callback, state, out)
}

#[no_mangle]
pub unsafe extern "system" fn RtwqLockPlatform() -> HRESULT {
    InterlockedIncrement(core::ptr::addr_of_mut!(platform_lock));

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqUnlockPlatform() -> HRESULT {
    InterlockedDecrement(core::ptr::addr_of_mut!(platform_lock));

    return S_OK;
}

unsafe extern "C" fn init_system_queues() {
    let mut desc: queue_desc = queue_desc {
        queue_type: RTWQ_STANDARD_WORKQUEUE,
        ops: core::ptr::null::<queue_ops>(),
        target_queue: 0,
    };
    let mut hr: HRESULT = 0;

    /* Always initialize standard queue, keep the rest lazy. */

    EnterCriticalSection(core::ptr::addr_of_mut!(queues_section));

    if !system_queues[SYS_QUEUE_STANDARD as usize].pool.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));
        return;
    }

    hr = CoIncrementMTAUsage(core::ptr::addr_of_mut!(mta_cookie));
    if hr < 0 {
        WARN!("Failed to initialize MTA, hr %#lx.\n", hr);
    }

    desc.queue_type = RTWQ_STANDARD_WORKQUEUE;
    desc.ops = core::ptr::addr_of!(pool_queue_ops);
    desc.target_queue = 0;
    init_work_queue(
        core::ptr::addr_of_mut!(desc),
        core::ptr::addr_of_mut!(system_queues[SYS_QUEUE_STANDARD as usize]),
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));
}

#[no_mangle]
pub unsafe extern "system" fn RtwqStartup() -> HRESULT {
    if InterlockedIncrement(core::ptr::addr_of_mut!(startup_count)) == 1 {
        RtwqLockPlatform();
        init_system_queues();
    }

    return S_OK;
}

unsafe extern "C" fn shutdown_system_queues() {
    let mut i: u32;
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!(queues_section));

    i = 0;
    while i < ARRAY_SIZE!(system_queues) as u32 {
        shutdown_queue(core::ptr::addr_of_mut!(system_queues[i as usize]));
        i += 1;
    }

    hr = CoDecrementMTAUsage(mta_cookie);
    if hr < 0 {
        WARN!("Failed to uninitialize MTA, hr %#lx.\n", hr);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(queues_section));
}

#[no_mangle]
pub unsafe extern "system" fn RtwqShutdown() -> HRESULT {
    if startup_count <= 0 {
        return S_OK;
    }

    if InterlockedExchangeAdd(core::ptr::addr_of_mut!(startup_count), -1) == 1 {
        shutdown_system_queues();
        async_result_cache_clear();
        RtwqUnlockPlatform();
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqPutWaitingWorkItem(
    event: HANDLE,
    priority: LONG,
    result: *mut IRtwqAsyncResult,
    key: *mut RTWQWORKITEM_KEY,
) -> HRESULT {
    let mut queue: *mut queue = core::ptr::null_mut::<queue>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %p, %p.\n", event, priority, result, key);
    hr = grab_queue(
        RTWQ_CALLBACK_QUEUE_TIMER as DWORD,
        core::ptr::addr_of_mut!(queue),
    );
    if hr < 0 {
        return hr;
    }
    hr = queue_submit_wait(queue, event, priority, result, key);
    return hr;
}

unsafe extern "C" fn schedule_work_item(result: *mut IRtwqAsyncResult, timeout: INT64, key: *mut RTWQWORKITEM_KEY) -> HRESULT {
    let mut queue: *mut queue = core::ptr::null_mut::<queue>();
    let mut hr: HRESULT = 0;

    if {
        hr = grab_queue(RTWQ_CALLBACK_QUEUE_TIMER, core::ptr::addr_of_mut!(queue));
        hr
    } < 0
    {
        return hr;
    }

    return queue_submit_timer(queue, result, timeout, 0, key);
}

#[no_mangle]
pub unsafe extern "system" fn RtwqScheduleWorkItem(
    result: *mut IRtwqAsyncResult,
    timeout: INT64,
    key: *mut RTWQWORKITEM_KEY,
) -> HRESULT {
    TRACE!("%p, %s, %p.\n", result, wine_dbgstr_longlong((timeout) as u64), key);
    schedule_work_item(result, timeout, key)
}

unsafe extern "C" fn impl_from_IRtwqAsyncCallback(
    iface: *mut IRtwqAsyncCallback,
) -> *mut periodic_callback {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(periodic_callback, IRtwqAsyncCallback_iface),
    ) as *mut periodic_callback;
}

unsafe extern "system" fn periodic_callback_QueryInterface(iface: *mut IRtwqAsyncCallback, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IRtwqAsyncCallback)) != 0 ||
            IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IRtwqAsyncCallback_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn periodic_callback_AddRef(mut iface: *mut IRtwqAsyncCallback) -> ULONG {
    let mut callback: *mut periodic_callback = impl_from_IRtwqAsyncCallback(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*callback).refcount) as *mut LONG,
    ) as ULONG;

    TRACE!("%p, %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn periodic_callback_Release(iface: *mut IRtwqAsyncCallback) -> ULONG {
    let callback: *mut periodic_callback = impl_from_IRtwqAsyncCallback(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*callback).refcount)) as ULONG;

    TRACE!("%p, %lu.\n", iface, refcount);

    if refcount == 0 {
        free(callback as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn periodic_callback_GetParameters(
    iface: *mut IRtwqAsyncCallback,
    flags: *mut DWORD,
    queue: *mut DWORD,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn periodic_callback_Invoke(iface: *mut IRtwqAsyncCallback, result: *mut IRtwqAsyncResult) -> HRESULT {
    let callback: *mut periodic_callback = impl_from_IRtwqAsyncCallback(iface);
    let mut context: *mut IUnknown = core::ptr::null_mut();

    if (IRtwqAsyncResult_GetObject(result, core::ptr::addr_of_mut!(context))) < 0 {
        WARN!("Expected object to be set for result object.\n");
    }

    (*callback).callback.unwrap_unchecked()(context);

    if !context.is_null() {
        IUnknown_Release(context);
    }

    return S_OK;
}

unsafe extern "C" fn create_periodic_callback_obj(
    callback: RTWQPERIODICCALLBACK,
    out: *mut *mut IRtwqAsyncCallback,
) -> HRESULT {
    let mut object: *mut periodic_callback = core::ptr::null_mut::<periodic_callback>();

    object = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<periodic_callback>() as size_t) as _,
    ) as *mut periodic_callback;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IRtwqAsyncCallback_iface.lpVtbl = core::ptr::addr_of!(periodic_callback_vtbl);
    (*object).refcount = 1;
    (*object).callback = callback;

    *out = core::ptr::addr_of_mut!((*object).IRtwqAsyncCallback_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqAddPeriodicCallback(
    mut callback: RTWQPERIODICCALLBACK,
    mut context: *mut IUnknown,
    mut key: *mut DWORD,
) -> HRESULT {
    let mut periodic_callback: *mut IRtwqAsyncCallback = core::ptr::null_mut::<IRtwqAsyncCallback>();
    let mut workitem_key: RTWQWORKITEM_KEY = 0;
    let mut result: *mut IRtwqAsyncResult = core::ptr::null_mut::<IRtwqAsyncResult>();
    let mut queue: *mut queue = core::ptr::null_mut::<queue>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p, %p.\n", callback, context, key);
    hr = grab_queue(
        RTWQ_CALLBACK_QUEUE_TIMER as DWORD,
        core::ptr::addr_of_mut!(queue),
    );
    if hr < 0 {
        return hr;
    }
    hr = create_periodic_callback_obj(callback, core::ptr::addr_of_mut!(periodic_callback));
    if hr < 0 {
        return hr;
    }
    hr = create_async_result(
        context,
        periodic_callback,
        core::ptr::null_mut::<IUnknown>(),
        core::ptr::addr_of_mut!(result),
    );
    IRtwqAsyncCallback_Release(periodic_callback);
    if hr < 0 {
        return hr;
    }
    /* Same period MFGetTimerPeriodicity() returns. */
    hr = queue_submit_timer(
        queue,
        result,
        0 as INT64,
        10 as DWORD,
        if !key.is_null() {
            core::ptr::addr_of_mut!(workitem_key)
        } else {
            core::ptr::null_mut::<RTWQWORKITEM_KEY>()
        },
    );

    IRtwqAsyncResult_Release(result);

    if !key.is_null() {
        *key = workitem_key as DWORD;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqRemovePeriodicCallback(mut key: DWORD) -> HRESULT {
    let mut queue: *mut queue = core::ptr::null_mut::<queue>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%#lx.\n", key);
    hr = grab_queue(
        RTWQ_CALLBACK_QUEUE_TIMER as DWORD,
        core::ptr::addr_of_mut!(queue),
    );
    if hr < 0 {
        return hr;
    }
    return queue_cancel_item(
        queue,
        get_item_key(SCHEDULED_ITEM_KEY_MASK as DWORD, key),
    );
}

#[no_mangle]
pub unsafe extern "system" fn RtwqCancelWorkItem(key: RTWQWORKITEM_KEY) -> HRESULT {
    let mut queue: *mut queue = core::ptr::null_mut::<queue>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%s.\n", wine_dbgstr_longlong(key as ULONGLONG));
    hr = grab_queue(
        RTWQ_CALLBACK_QUEUE_TIMER as DWORD,
        core::ptr::addr_of_mut!(queue),
    );
    if hr < 0 {
        return hr;
    }
    return queue_cancel_item(queue, key);
}

#[no_mangle]
pub unsafe extern "system" fn RtwqInvokeCallback(result: *mut IRtwqAsyncResult) -> HRESULT {
    TRACE!("%p.\n", result);
    invoke_async_callback(result)
}

#[no_mangle]
pub unsafe extern "system" fn RtwqPutWorkItem(
    queue: DWORD,
    priority: LONG,
    result: *mut IRtwqAsyncResult,
) -> HRESULT {
    TRACE!("%#lx, %ld, %p.\n", queue, priority, result);
    queue_put_work_item(queue, priority, result)
}

#[no_mangle]
pub unsafe extern "system" fn RtwqAllocateWorkQueue(queue_type: RTWQ_WORKQUEUE_TYPE, queue: *mut DWORD) -> HRESULT {
    let mut desc: queue_desc = core::mem::zeroed();

    desc.queue_type = queue_type;
    desc.ops = core::ptr::addr_of!(pool_queue_ops);
    desc.target_queue = 0;
    return alloc_user_queue(core::ptr::addr_of_mut!(desc), queue);
}

#[no_mangle]
pub unsafe extern "system" fn RtwqLockWorkQueue(queue: DWORD) -> HRESULT {
    TRACE!("%#lx.\n", queue);
    lock_user_queue(queue)
}

#[no_mangle]
pub unsafe extern "system" fn RtwqUnlockWorkQueue(queue: DWORD) -> HRESULT {
    TRACE!("%#lx.\n", queue);
    unlock_user_queue(queue)
}

#[no_mangle]
pub unsafe extern "system" fn RtwqSetLongRunning(queue_id: DWORD, enable: BOOL) -> HRESULT {
    let mut queue: *mut queue = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: i32;

    lock_user_queue(queue_id);

    hr = grab_queue(queue_id, core::ptr::addr_of_mut!(queue));
    if hr >= 0 {
        i = 0;
        while (i as usize) < ARRAY_SIZE!((*queue).envs) as usize {
            (*queue).envs[i as usize]
                .u
                .s
                .set_LongFunction((enable != 0) as i32 as DWORD);
            i += 1;
        }
    }

    unlock_user_queue(queue_id);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqLockSharedWorkQueue(
    usageclass: *const WCHAR,
    priority: LONG,
    taskid: *mut DWORD,
    queue: *mut DWORD,
) -> HRESULT {
    let mut desc: queue_desc = queue_desc {
        queue_type: RTWQ_STANDARD_WORKQUEUE,
        ops: core::ptr::null::<queue_ops>(),
        target_queue: 0,
    };
    let mut hr: HRESULT = 0;
    TRACE!(
        "%s, %ld, %p, %p.\n",
        debugstr_w(usageclass),
        priority,
        taskid,
        queue
    );
    if usageclass.is_null() {
        return E_POINTER;
    }
    if *usageclass == 0 && !taskid.is_null() {
        return E_INVALIDARG;
    }
    if *usageclass != 0 {
        FIXME!("Class name is ignored.\n");
    }
    EnterCriticalSection(&raw mut queues_section);
    if shared_mt_queue != 0 {
        hr = lock_user_queue(shared_mt_queue);
    } else {
        desc.queue_type = RTWQ_MULTITHREADED_WORKQUEUE;
        desc.ops = &raw const pool_queue_ops;
        desc.target_queue = 0;
        hr = alloc_user_queue(&raw mut desc, &raw mut shared_mt_queue);
    }
    *queue = shared_mt_queue;
    LeaveCriticalSection(&raw mut queues_section);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RtwqSetDeadline(
    queue_id: DWORD,
    deadline: LONGLONG,
    request: *mut HANDLE,
) -> HRESULT {
    FIXME!("%#lx, %s, %p.\n", queue_id, wine_dbgstr_longlong((deadline) as u64), request);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqSetDeadline2(
    queue_id: DWORD,
    deadline: LONGLONG,
    predeadline: LONGLONG,
    request: *mut HANDLE,
) -> HRESULT {
    FIXME!("%#lx, %s, %s, %p.\n", queue_id, wine_dbgstr_longlong((deadline) as u64), wine_dbgstr_longlong((predeadline) as u64), request);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqCancelDeadline(request: HANDLE) -> HRESULT {
    FIXME!("%p.\n", request);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqAllocateSerialWorkQueue(target_queue: DWORD, queue: *mut DWORD) -> HRESULT {
    let mut desc: queue_desc = queue_desc {
        queue_type: RTWQ_STANDARD_WORKQUEUE,
        ops: core::ptr::null(),
        target_queue: 0,
    };
    TRACE!("%#lx, %p.\n", target_queue, queue);
    desc.queue_type = RTWQ_STANDARD_WORKQUEUE;
    desc.ops = core::ptr::addr_of!(serial_queue_ops);
    desc.target_queue = target_queue;
    return alloc_user_queue(core::ptr::addr_of_mut!(desc), queue);
}

#[no_mangle]
pub unsafe extern "system" fn RtwqJoinWorkQueue(
    queue: DWORD,
    hFile: HANDLE,
    cookie: *mut HANDLE,
) -> HRESULT {
    FIXME!("%#lx, %p, %p.\n", queue, hFile, cookie);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqUnjoinWorkQueue(queue: DWORD, cookie: HANDLE) -> HRESULT {
    FIXME!("%#lx, %p.\n", queue, cookie);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqGetWorkQueueMMCSSClass(
    queue: DWORD,
    class: *mut WCHAR,
    length: *mut DWORD,
) -> HRESULT {
    FIXME!("%#lx, %p, %p.\n", queue, class, length);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqGetWorkQueueMMCSSTaskId(
    queue: DWORD,
    taskid: *mut DWORD,
) -> HRESULT {
    FIXME!("%#lx, %p.\n", queue, taskid);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqGetWorkQueueMMCSSPriority(
    queue: DWORD,
    priority: *mut LONG,
) -> HRESULT {
    FIXME!("%#lx, %p.\n", queue, priority);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqRegisterPlatformWithMMCSS(
    class: *const WCHAR,
    taskid: *mut DWORD,
    priority: LONG,
) -> HRESULT {
    FIXME!("%s, %p, %ld.\n", debugstr_w(class), taskid, priority);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqUnregisterPlatformFromMMCSS() -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqBeginRegisterWorkQueueWithMMCSS(
    queue: DWORD,
    class: *const WCHAR,
    taskid: DWORD,
    priority: LONG,
    callback: *mut IRtwqAsyncCallback,
    state: *mut IUnknown,
) -> HRESULT {
    FIXME!("%#lx, %s, %lu, %ld, %p, %p.\n", queue, debugstr_w(class), taskid, priority, callback, state);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqEndRegisterWorkQueueWithMMCSS(
    result: *mut IRtwqAsyncResult,
    taskid: *mut DWORD,
) -> HRESULT {
    FIXME!("%p, %p.\n", result, taskid);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqBeginUnregisterWorkQueueWithMMCSS(
    queue: DWORD,
    callback: *mut IRtwqAsyncCallback,
    state: *mut IUnknown,
) -> HRESULT {
    FIXME!("%#lx, %p, %p.\n", queue, callback, state);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqEndUnregisterWorkQueueWithMMCSS(
    result: *mut IRtwqAsyncResult,
) -> HRESULT {
    FIXME!("%p.\n", result);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqRegisterPlatformEvents(
    events: *mut IRtwqPlatformEvents,
) -> HRESULT {
    FIXME!("%p.\n", events);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RtwqUnregisterPlatformEvents(
    events: *mut IRtwqPlatformEvents,
) -> HRESULT {
    FIXME!("%p.\n", events);
    E_NOTIMPL
}

// COM vtable tables — generated from queue.c by vtbl_gen.py
/// queue.c:297 `static const IRtwqAsyncCallbackVtbl queue_serial_callback_vtbl`  (slot order: rust:types_amd64.rs)
pub static queue_serial_callback_vtbl: IRtwqAsyncCallbackVtbl = IRtwqAsyncCallbackVtbl {
    QueryInterface: Some(queue_serial_callback_QueryInterface),
    AddRef: Some(queue_serial_callback_AddRef),
    Release: Some(queue_serial_callback_Release),
    GetParameters: Some(queue_serial_callback_GetParameters),
    Invoke: Some(queue_serial_callback_Invoke),
};

/// queue.c:598 `static const IUnknownVtbl work_item_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static work_item_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(work_item_QueryInterface),
    AddRef: Some(work_item_AddRef),
    Release: Some(work_item_Release),
};

/// queue.c:1195 `static const IRtwqAsyncResultVtbl async_result_vtbl`  (slot order: rust:types_amd64.rs)
pub static async_result_vtbl: IRtwqAsyncResultVtbl = IRtwqAsyncResultVtbl {
    QueryInterface: Some(async_result_QueryInterface),
    AddRef: Some(async_result_AddRef),
    Release: Some(async_result_Release),
    GetState: Some(async_result_GetState),
    GetStatus: Some(async_result_GetStatus),
    SetStatus: Some(async_result_SetStatus),
    GetObject: Some(async_result_GetObject),
    GetStateNoAddRef: Some(async_result_GetStateNoAddRef),
};

/// queue.c:1437 `static const IRtwqAsyncCallbackVtbl periodic_callback_vtbl`  (slot order: rust:types_amd64.rs)
pub static periodic_callback_vtbl: IRtwqAsyncCallbackVtbl = IRtwqAsyncCallbackVtbl {
    QueryInterface: Some(periodic_callback_QueryInterface),
    AddRef: Some(periodic_callback_AddRef),
    Release: Some(periodic_callback_Release),
    GetParameters: Some(periodic_callback_GetParameters),
    Invoke: Some(periodic_callback_Invoke),
};
