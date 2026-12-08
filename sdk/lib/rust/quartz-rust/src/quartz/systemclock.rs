// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0A9F96A6A28D: [u16; 21] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0071, 0x007A, 0x005F, 0x0063, 0x006C,
    0x006F, 0x0063, 0x006B, 0x005F, 0x0061, 0x0064, 0x0076, 0x0069, 0x0073, 0x0065,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut cookie_counter: LONG = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(quartz);
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "quartz";

#[repr(C)]
pub struct advise_sink {
    pub entry: list,
    pub handle: HANDLE,
    pub due_time: REFERENCE_TIME,
    pub period: REFERENCE_TIME,
    pub cookie: i32,
}
pub type Padvise_sink = *mut advise_sink;

#[repr(C)]
pub struct system_clock {
    pub IReferenceClock_iface: IReferenceClock,
    pub IUnknown_inner: IUnknown,
    pub outer_unk: *mut IUnknown,
    pub refcount: i32,

    pub thread_created: i32,
    pub thread_stopped: BOOL,
    pub thread: HANDLE,
    pub last_time: REFERENCE_TIME,
    pub cs: CRITICAL_SECTION,
    pub cv: CONDITION_VARIABLE,

    pub sinks: list,
}

unsafe extern "C" fn get_current_time() -> REFERENCE_TIME {
    return (timeGetTime() as REFERENCE_TIME) * 10000;
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut system_clock {
    return CONTAINING_RECORD!(iface, system_clock, IUnknown_inner);
}

unsafe extern "system" fn system_clock_inner_QueryInterface(iface: *mut IUnknown, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let clock: *mut system_clock = impl_from_IUnknown(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *out = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IReferenceClock)) != false {
        *out = core::ptr::addr_of_mut!((*clock).IReferenceClock_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
        *out = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn system_clock_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let clock: *mut system_clock = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*clock).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", clock, refcount);
    return refcount;
}
unsafe extern "system" fn system_clock_inner_Release(iface: *mut IUnknown) -> ULONG {
    let clock: *mut system_clock = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*clock).refcount)) as ULONG;
    let mut sink: *mut advise_sink = core::ptr::null_mut();
    let mut cursor: *mut advise_sink = core::ptr::null_mut();

    if refcount == 0 {
        if !(*clock).thread.is_null() {
            EnterCriticalSection(core::ptr::addr_of_mut!((*clock).cs));
            (*clock).thread_stopped = (TRUE as i32);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*clock).cs));
            WakeConditionVariable(core::ptr::addr_of_mut!((*clock).cv));
            WaitForSingleObject((*clock).thread, INFINITE);
            CloseHandle((*clock).thread);
        }

        sink = ((*clock).sinks.next as *mut u8)
            .sub(core::mem::offset_of!(advise_sink, entry)) as *mut advise_sink;
        cursor = ((*sink).entry.next as *mut u8)
            .sub(core::mem::offset_of!(advise_sink, entry)) as *mut advise_sink;
        while core::ptr::addr_of_mut!((*sink).entry) != core::ptr::addr_of_mut!((*clock).sinks) {
            list_remove(core::ptr::addr_of_mut!((*sink).entry));
            free(sink as *mut core::ffi::c_void);
            sink = cursor;
            cursor = ((*sink).entry.next as *mut u8)
                .sub(core::mem::offset_of!(advise_sink, entry)) as *mut advise_sink;
        }

        (*(*clock).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*clock).cs));
        free(clock as *mut core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "C" fn impl_from_IReferenceClock(iface: *mut IReferenceClock) -> *mut system_clock {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(system_clock, IReferenceClock_iface),
    ) as *mut system_clock;
}
unsafe extern "system" fn SystemClockAdviseThread(mut param: *mut ::core::ffi::c_void) -> DWORD {
    let mut clock: *mut system_clock = param as *mut system_clock;
    let mut sink: *mut advise_sink = ::core::ptr::null_mut::<advise_sink>();
    let mut cursor: *mut advise_sink = ::core::ptr::null_mut::<advise_sink>();
    let mut current_time: REFERENCE_TIME = 0;
    WINE_TRACE!("Starting advise thread for clock %p.\n", clock);
    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_0A9F96A6A28D.as_ptr());
    loop {
        let mut timeout: DWORD = INFINITE;
        EnterCriticalSection(&raw mut (*clock).cs);
        current_time = get_current_time();
        let mut current_block_15: u64;
        sink = ((*clock).sinks.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(advise_sink, entry) as isize),
        ) as *mut advise_sink;
        cursor = ((*sink).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(advise_sink, entry) as isize),
        ) as *mut advise_sink;
        while &raw mut (*sink).entry != &raw mut (*clock).sinks {
            if (*sink).due_time <= current_time {
                if (*sink).period != 0 {
                    let mut periods: DWORD = ((current_time - (*sink).due_time) / (*sink).period
                        + 1 as REFERENCE_TIME)
                        as DWORD;
                    ReleaseSemaphore(
                        (*sink).handle,
                        periods as LONG,
                        ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    );
                    (*sink).due_time += periods as REFERENCE_TIME * (*sink).period;
                    current_block_15 = 15904375183555213903;
                } else {
                    SetEvent((*sink).handle);
                    list_remove(&raw mut (*sink).entry);
                    free(sink as *mut ::core::ffi::c_void);
                    current_block_15 = 13109137661213826276;
                }
            } else {
                current_block_15 = 15904375183555213903;
            }
            match current_block_15 {
                15904375183555213903 => {
                    timeout = (if (timeout as REFERENCE_TIME)
                        < ((*sink).due_time - current_time) / 10000 as REFERENCE_TIME
                    {
                        timeout as REFERENCE_TIME
                    } else {
                        ((*sink).due_time - current_time) / 10000 as REFERENCE_TIME
                    }) as DWORD;
                }
                _ => {}
            }
            sink = cursor;
            cursor = ((*sink).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(advise_sink, entry) as isize),
            ) as *mut advise_sink;
        }
        SleepConditionVariableCS(&raw mut (*clock).cv, &raw mut (*clock).cs, timeout);
        if (*clock).thread_stopped != 0 {
            LeaveCriticalSection(&raw mut (*clock).cs);
            return 0 as DWORD;
        }
        LeaveCriticalSection(&raw mut (*clock).cs);
    }
}

unsafe extern "C" fn add_sink(
    clock: *mut system_clock,
    handle: DWORD_PTR,
    due_time: REFERENCE_TIME,
    period: REFERENCE_TIME,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    let mut sink: *mut advise_sink = core::ptr::null_mut();

    if handle == 0 {
        return E_INVALIDARG;
    }

    if cookie.is_null() {
        return E_POINTER;
    }

    sink = calloc(1, (core::mem::size_of::<advise_sink>()) as _) as *mut advise_sink;
    if sink.is_null() {
        return E_OUTOFMEMORY;
    }

    (*sink).handle = handle as HANDLE;
    (*sink).due_time = due_time;
    (*sink).period = period;
    (*sink).cookie = InterlockedIncrement(core::ptr::addr_of_mut!(cookie_counter)) as i32;
    *cookie = (*sink).cookie as DWORD_PTR;

    EnterCriticalSection(core::ptr::addr_of_mut!((*clock).cs));
    list_add_tail(core::ptr::addr_of_mut!((*clock).sinks), core::ptr::addr_of_mut!((*sink).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*clock).cs));

    if InterlockedCompareExchange(
        core::ptr::addr_of_mut!((*clock).thread_created),
        (TRUE as i32),
        (FALSE as i32),
    ) == 0
    {
        (*clock).thread = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(SystemClockAdviseThread),
            clock as PVOID,
            0,
            core::ptr::null_mut(),
        );
    }
    WakeConditionVariable(core::ptr::addr_of_mut!((*clock).cv));

    return S_OK;
}

unsafe extern "system" fn SystemClockImpl_QueryInterface(iface: *mut IReferenceClock, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let clock: *mut system_clock = impl_from_IReferenceClock(iface);
    return IUnknown_QueryInterface((*clock).outer_unk, iid, out);
}

unsafe extern "system" fn SystemClockImpl_AddRef(iface: *mut IReferenceClock) -> ULONG {
    let clock: *mut system_clock = impl_from_IReferenceClock(iface);
    return IUnknown_AddRef((*clock).outer_unk);
}

unsafe extern "system" fn SystemClockImpl_Release(iface: *mut IReferenceClock) -> ULONG {
    let clock: *mut system_clock = impl_from_IReferenceClock(iface);
    return IUnknown_Release((*clock).outer_unk);
}

unsafe extern "system" fn SystemClockImpl_GetTime(
    iface: *mut IReferenceClock,
    time: *mut REFERENCE_TIME,
) -> HRESULT {
    let clock: *mut system_clock = impl_from_IReferenceClock(iface);
    let mut ret: REFERENCE_TIME;
    let mut hr: HRESULT;

    if time.is_null() {
        return E_POINTER;
    }

    ret = get_current_time();

    EnterCriticalSection(core::ptr::addr_of_mut!((*clock).cs));

    hr = if ret == (*clock).last_time { S_FALSE } else { S_OK };
    (*clock).last_time = ret;
    *time = (*clock).last_time;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*clock).cs));

    WINE_TRACE!("clock %p, time %p, returning %s.\n", clock, time, debugstr_time(ret));

    return hr;
}

unsafe extern "system" fn SystemClockImpl_AdviseTime(
    iface: *mut IReferenceClock,
    base: REFERENCE_TIME,
    offset: REFERENCE_TIME,
    event: HEVENT,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    let clock: *mut system_clock = impl_from_IReferenceClock(iface);

    if base + offset <= 0 {
        return E_INVALIDARG;
    }

    return add_sink(clock, event as DWORD_PTR, base + offset, 0, cookie);
}

unsafe extern "system" fn SystemClockImpl_AdvisePeriodic(
    iface: *mut IReferenceClock,
    start: REFERENCE_TIME,
    period: REFERENCE_TIME,
    semaphore: HSEMAPHORE,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    let clock: *mut system_clock = impl_from_IReferenceClock(iface);

    TRACE!(
        "clock %p, start %s, period %s, semaphore %#Ix, cookie %p.\n",
        clock,
        debugstr_time(start),
        debugstr_time(period),
        semaphore,
        cookie
    );

    if start <= 0 || period <= 0 {
        return E_INVALIDARG;
    }

    return add_sink(clock, semaphore as DWORD_PTR, start, period, cookie);
}
unsafe extern "system" fn SystemClockImpl_Unadvise(mut iface: *mut IReferenceClock, mut cookie: DWORD_PTR) -> HRESULT {
    let mut clock: *mut system_clock = impl_from_IReferenceClock(iface);
    let mut sink: *mut advise_sink = core::ptr::null_mut();

    TRACE!("clock %p, cookie %#Ix.\n", clock, cookie);

    EnterCriticalSection(core::ptr::addr_of_mut!((*clock).cs));

    sink = ((*clock).sinks.next as *mut u8)
        .offset(-(core::mem::offset_of!(advise_sink, entry) as isize)) as *mut advise_sink;
    while core::ptr::addr_of_mut!((*sink).entry) != core::ptr::addr_of_mut!((*clock).sinks) {
        if (*sink).cookie as DWORD_PTR == cookie {
            list_remove(core::ptr::addr_of_mut!((*sink).entry));
            free(sink as *mut core::ffi::c_void);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*clock).cs));
            return S_OK;
        }
        sink = ((*sink).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(advise_sink, entry) as isize)) as *mut advise_sink;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*clock).cs));

    return S_FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn system_clock_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut system_clock = ::core::ptr::null_mut::<system_clock>();
    WINE_TRACE!("outer %p, out %p.\n", outer, out);
    object = calloc(1, (::core::mem::size_of::<system_clock>()) as _) as *mut system_clock;
    if object.is_null() {
        *out = ::core::ptr::null_mut::<IUnknown>();
        return E_OUTOFMEMORY;
    }
    (*object).IReferenceClock_iface.lpVtbl = core::ptr::addr_of!(SystemClock_vtbl);
    (*object).IUnknown_inner.lpVtbl = core::ptr::addr_of!(system_clock_inner_vtbl);
    (*object).outer_unk = if !outer.is_null() {
        outer
    } else {
        core::ptr::addr_of_mut!((*object).IUnknown_inner)
    };
    (*object).refcount = 1 as LONG;
    list_init(core::ptr::addr_of_mut!((*object).sinks));
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*object).cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as *const u8 as *const ::core::ffi::c_char) as DWORD_PTR;
    WINE_TRACE!("Created system clock %p.\n", object);
    *out = core::ptr::addr_of_mut!((*object).IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from systemclock.c by vtbl_gen.py
/// systemclock.c:128 `static const IUnknownVtbl system_clock_inner_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static system_clock_inner_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(system_clock_inner_QueryInterface),
    AddRef: Some(system_clock_inner_AddRef),
    Release: Some(system_clock_inner_Release),
};

/// systemclock.c:316 `static const IReferenceClockVtbl SystemClock_vtbl`  (slot order: rust:types_amd64.rs)
pub static SystemClock_vtbl: IReferenceClockVtbl = IReferenceClockVtbl {
    QueryInterface: Some(SystemClockImpl_QueryInterface),
    AddRef: Some(SystemClockImpl_AddRef),
    Release: Some(SystemClockImpl_Release),
    GetTime: Some(SystemClockImpl_GetTime),
    AdviseTime: Some(SystemClockImpl_AdviseTime),
    AdvisePeriodic: Some(SystemClockImpl_AdvisePeriodic),
    Unadvise: Some(SystemClockImpl_Unadvise),
};
