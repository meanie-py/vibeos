use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug-channel macro, expanded inline by the caller; no declaration emitted.

#[repr(C)]
pub struct enum_pins {
    pub IEnumPins_iface: IEnumPins,
    pub refcount: LONG,

    pub index: u32,
    pub count: u32,
    pub version: i32,
    pub filter: *mut strmbase_filter,
}

unsafe extern "C" fn enum_pins_create(
    mut filter: *mut strmbase_filter,
    mut out: *mut *mut IEnumPins,
) -> HRESULT {
    let mut object: *mut enum_pins = ::core::ptr::null_mut::<enum_pins>();
    if out.is_null() {
        return E_POINTER;
    }
    object = heap_alloc_zero((::core::mem::size_of::<enum_pins>() as SIZE_T) as _) as *mut enum_pins;
    if object.is_null() {
        *out = ::core::ptr::null_mut::<IEnumPins>();
        return E_OUTOFMEMORY;
    }
    (*object).IEnumPins_iface.lpVtbl = &raw const enum_pins_vtbl;
    (*object).refcount = 1;
    (*object).filter = filter;
    IBaseFilter_AddRef(&raw mut (*filter).IBaseFilter_iface);
    (*object).version = (*filter).pin_version as ::core::ffi::c_int;
    while !((*(*filter).ops)
        .filter_get_pin
        .unwrap_unchecked()(filter, (*object).count))
    .is_null()
    {
        (*object).count = (*object).count.wrapping_add(1);
    }
    WINE_TRACE!("Created enumerator %p.\n", object);
    *out = &raw mut (*object).IEnumPins_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IEnumPins(iface: *mut IEnumPins) -> *mut enum_pins {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(enum_pins, IEnumPins_iface)) as *mut enum_pins;
}

unsafe extern "system" fn enum_pins_QueryInterface(iface: *mut IEnumPins, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumPins)) != false {
        IEnumPins_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn enum_pins_AddRef(iface: *mut IEnumPins) -> ULONG {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*enum_pins).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", enum_pins, refcount);
    return refcount;
}

unsafe extern "system" fn enum_pins_Release(iface: *mut IEnumPins) -> ULONG {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enum_pins).refcount)) as ULONG;

    if refcount == 0 {
        IBaseFilter_Release(core::ptr::addr_of_mut!((*(*enum_pins).filter).IBaseFilter_iface));
        heap_free(enum_pins as *mut core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn enum_pins_Next(
    iface: *mut IEnumPins,
    count: ULONG,
    pins: *mut *mut IPin,
    ret_count: *mut ULONG,
) -> HRESULT {
    let mut enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("iface %p, count %lu, pins %p, ret_count %p.\n", iface, count, pins, ret_count);

    if pins.is_null() {
        return E_POINTER;
    }

    if count > 1 && ret_count.is_null() {
        return E_INVALIDARG;
    }

    if !ret_count.is_null() {
        *ret_count = 0;
    }

    if (*enum_pins).version as LONG != (*(*enum_pins).filter).pin_version {
        return S_FALSE;
    }

    i = 0;
    while (i as ULONG) < count {
        let mut pin: *mut strmbase_pin = (*(*(*enum_pins).filter).ops)
            .filter_get_pin
            .unwrap_unchecked()(
            (*enum_pins).filter,
            (*enum_pins).index.wrapping_add(i),
        );

        if pin.is_null() {
            break;
        }

        *pins.offset(i as isize) = &raw mut (*pin).IPin_iface;
        IPin_AddRef(*pins.offset(i as isize));
        i = i.wrapping_add(1);
    }

    if !ret_count.is_null() {
        *ret_count = i as ULONG;
    }
    (*enum_pins).index = (*enum_pins).index.wrapping_add(i);
    return if i as ULONG == count {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn enum_pins_Skip(iface: *mut IEnumPins, count: ULONG) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    TRACE!("iface %p, count %lu.\n", iface, count);

    if (*enum_pins).version as LONG != (*(*enum_pins).filter).pin_version {
        return VFW_E_ENUM_OUT_OF_SYNC;
    }

    if ((*enum_pins).index as ULONG).wrapping_add(count) > (*enum_pins).count as ULONG {
        return S_FALSE;
    }

    (*enum_pins).index = ((*enum_pins).index as ULONG).wrapping_add(count) as ::core::ffi::c_uint
        as ::core::ffi::c_uint;
    return S_OK;
}

unsafe extern "system" fn enum_pins_Reset(iface: *mut IEnumPins) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);

    if (*enum_pins).version as LONG != (*(*enum_pins).filter).pin_version {
        (*enum_pins).count = 0 as ::core::ffi::c_uint;
        while !(*(*(*enum_pins).filter).ops)
            .filter_get_pin
            .unwrap_unchecked()(
            (*enum_pins).filter, (*enum_pins).count
        )
        .is_null()
        {
            (*enum_pins).count = (*enum_pins).count.wrapping_add(1);
        }
    }
    (*enum_pins).version = (*(*enum_pins).filter).pin_version as ::core::ffi::c_int;
    (*enum_pins).index = 0 as ::core::ffi::c_uint;

    return S_OK as HRESULT;
}

unsafe extern "system" fn enum_pins_Clone(iface: *mut IEnumPins, out: *mut *mut IEnumPins) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let mut hr: HRESULT;

    hr = enum_pins_create((*enum_pins).filter, out);
    if hr < 0 {
        return hr;
    }
    return IEnumPins_Skip(*out, (*enum_pins).index as ULONG);
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut strmbase_filter {
    return (iface as *mut u8).sub(core::mem::offset_of!(strmbase_filter, IUnknown_inner)) as *mut strmbase_filter;
}

unsafe extern "system" fn filter_inner_QueryInterface(iface: *mut IUnknown, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IUnknown(iface);
    let mut hr: HRESULT;

    *out = core::ptr::null_mut();

    if (*(*filter).ops).filter_query_interface.is_some()
        && {
            hr = (*(*filter).ops).filter_query_interface.unwrap_unchecked()(filter, iid, out);
            hr >= 0
        }
    {
        return hr;
    }

    if IsEqualIID!(iid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *out = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(iid, core::ptr::addr_of!(IID_IPersist)) != 0
        || IsEqualIID!(iid, core::ptr::addr_of!(IID_IMediaFilter)) != 0
        || IsEqualIID!(iid, core::ptr::addr_of!(IID_IBaseFilter)) != 0
    {
        *out = core::ptr::addr_of_mut!((*filter).IBaseFilter_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn filter_inner_AddRef(mut iface: *mut IUnknown) -> ULONG {
    let mut filter: *mut strmbase_filter = impl_from_IUnknown(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*filter).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", filter, refcount);
    return refcount;
}
unsafe extern "system" fn filter_inner_Release(iface: *mut IUnknown) -> ULONG {
    let filter: *mut strmbase_filter = impl_from_IUnknown(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*filter).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", filter, refcount);

    if refcount == 0 {
        (*(*filter).ops)
            .filter_destroy
            .unwrap_unchecked()(filter);
    }

    return refcount;
}

unsafe extern "C" fn impl_from_IBaseFilter(iface: *mut IBaseFilter) -> *mut strmbase_filter {
    return CONTAINING_RECORD!(iface, strmbase_filter, IBaseFilter_iface);
}

unsafe extern "system" fn filter_QueryInterface(iface: *mut IBaseFilter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    return IUnknown_QueryInterface((*filter).outer_unk, iid, out);
}

unsafe extern "system" fn filter_AddRef(iface: *mut IBaseFilter) -> ULONG {
    let filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    return IUnknown_AddRef((*filter).outer_unk);
}

unsafe extern "system" fn filter_Release(iface: *mut IBaseFilter) -> ULONG {
    let filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    return IUnknown_Release((*filter).outer_unk);
}
unsafe extern "system" fn filter_GetClassID(iface: *mut IBaseFilter, clsid: *mut CLSID) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);

    *clsid = (*filter).clsid;

    return S_OK;
}

unsafe extern "system" fn filter_Stop(iface: *mut IBaseFilter) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    let mut hr: HRESULT = S_OK;

    TRACE!(
        "filter %p %s.\n",
        filter,
        debugstr_w(&raw mut (*filter).name as *mut WCHAR)
    );

    EnterCriticalSection(&raw mut (*filter).filter_cs);

    if (*filter).state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(*filter).ops).filter_stop_stream.is_some()
    {
        hr = (*(*filter).ops)
            .filter_stop_stream
            .unwrap_unchecked()(filter);
    }
    if hr >= 0 && (*(*filter).ops).filter_cleanup_stream.is_some() {
        hr = (*(*filter).ops)
            .filter_cleanup_stream
            .unwrap_unchecked()(filter);
    }
    if hr >= 0 {
        (*filter).state = State_Stopped;
    }

    LeaveCriticalSection(&raw mut (*filter).filter_cs);

    return hr;
}

unsafe extern "system" fn filter_Pause(iface: *mut IBaseFilter) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));

    if (*filter).state == State_Stopped && (*(*filter).ops).filter_init_stream.is_some() {
        hr = (*(*filter).ops).filter_init_stream.unwrap_unchecked()(filter);
    } else if (*filter).state == State_Running && (*(*filter).ops).filter_stop_stream.is_some() {
        hr = (*(*filter).ops).filter_stop_stream.unwrap_unchecked()(filter);
    }
    if hr >= 0 {
        (*filter).state = State_Paused;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));

    return hr;
}
unsafe extern "system" fn filter_Run(iface: *mut IBaseFilter, start: REFERENCE_TIME) -> HRESULT {
    let filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    let mut hr: HRESULT = S_OK;
    WINE_TRACE!("filter %p %s, start %s.\n", filter, debugstr_w(core::ptr::addr_of_mut!((*filter).name) as *mut WCHAR), debugstr_time(start));

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));

    if (*filter).state == State_Stopped && (*(*filter).ops).filter_init_stream.is_some() {
        hr = (*(*filter).ops)
            .filter_init_stream
            .unwrap_unchecked()(filter);
    }
    if hr >= 0 && (*(*filter).ops).filter_start_stream.is_some() {
        hr = (*(*filter).ops)
            .filter_start_stream
            .unwrap_unchecked()(filter, start);
    }
    if hr >= 0 {
        (*filter).state = State_Running;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));

    return hr;
}

unsafe extern "system" fn filter_GetState(
    iface: *mut IBaseFilter,
    timeout: DWORD,
    state: *mut FILTER_STATE,
) -> HRESULT {
    let filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    let mut hr: HRESULT = S_OK;

    WINE_TRACE!("filter %p %s, timeout %lu, state %p.\n", filter, debugstr_w(&raw mut (*filter).name as *mut WCHAR), timeout, state);

    EnterCriticalSection(&raw mut (*filter).filter_cs);

    if (*(*filter).ops).filter_wait_state.is_some() {
        hr = (*(*filter).ops)
            .filter_wait_state
            .unwrap_unchecked()(filter, timeout);
    }
    *state = (*filter).state;

    LeaveCriticalSection(&raw mut (*filter).filter_cs);

    return hr;
}
unsafe extern "system" fn filter_SetSyncSource(
    mut iface: *mut IBaseFilter,
    mut clock: *mut IReferenceClock,
) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    WINE_TRACE!("filter %p %s, clock %p.\n", filter, debugstr_w(&raw mut (*filter).name as *mut WCHAR), clock);
    EnterCriticalSection(&raw mut (*filter).filter_cs);
    if !(*filter).clock.is_null() {
        IReferenceClock_Release((*filter).clock);
    }
    (*filter).clock = clock;
    if !(*filter).clock.is_null() {
        IReferenceClock_AddRef((*filter).clock);
    }
    LeaveCriticalSection(&raw mut (*filter).filter_cs);
    return S_OK;
}
unsafe extern "system" fn filter_GetSyncSource(iface: *mut IBaseFilter, clock: *mut *mut IReferenceClock) -> HRESULT {
    let filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));
    *clock = (*filter).clock;
    if !(*filter).clock.is_null() {
        IReferenceClock_AddRef((*filter).clock);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));
    return S_OK;
}

unsafe extern "system" fn filter_EnumPins(
    mut iface: *mut IBaseFilter,
    mut enum_pins: *mut *mut IEnumPins,
) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    WINE_TRACE!("filter %p %s, enum_pins %p.\n", filter, debugstr_w(&raw mut (*filter).name as *mut WCHAR), enum_pins);
    return enum_pins_create(filter, enum_pins);
}

unsafe extern "system" fn filter_FindPin(
    iface: *mut IBaseFilter,
    id: *const WCHAR,
    ret: *mut *mut IPin,
) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    let mut pin: *mut strmbase_pin = core::ptr::null_mut::<strmbase_pin>();
    let mut i: core::ffi::c_uint = 0;

    TRACE!(
        "filter %p %s, id %s, ret %p.\n",
        filter,
        debugstr_w(&raw mut (*filter).name as *mut WCHAR),
        debugstr_w(id),
        ret
    );

    i = 0;
    loop {
        pin = ((*(*filter).ops).filter_get_pin.unwrap_unchecked())(filter, i);
        if pin.is_null() {
            break;
        }
        if lstrcmpW(id as LPCWSTR, &raw mut (*pin).id as *mut WCHAR as LPCWSTR) == 0 {
            *ret = &raw mut (*pin).IPin_iface;
            IPin_AddRef(*ret);
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    return VFW_E_NOT_FOUND;
}
unsafe extern "system" fn filter_QueryFilterInfo(
    mut iface: *mut IBaseFilter,
    mut info: *mut FILTER_INFO,
) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    WINE_TRACE!("filter %p %s, info %p.\n", filter, debugstr_w(&raw mut (*filter).name as *mut WCHAR), info);
    lstrcpyW(
        &raw mut (*info).achName as LPWSTR,
        &raw mut (*filter).name as *mut WCHAR as LPCWSTR,
    );
    (*info).pGraph = (*filter).graph;
    if !(*info).pGraph.is_null() {
        IFilterGraph_AddRef((*info).pGraph);
    }
    return S_OK;
}

unsafe extern "system" fn filter_JoinFilterGraph(iface: *mut IBaseFilter, graph: *mut IFilterGraph, name: *const WCHAR) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));

    if !name.is_null() {
        lstrcpynW(
            core::ptr::addr_of_mut!((*filter).name) as LPWSTR,
            name as LPCWSTR,
            ARRAY_SIZE!((*filter).name) as core::ffi::c_int,
        );
    } else {
        (*filter).name[0 as usize] = 0;
    }
    /* The graph references us, so we cannot also reference the graph. */
    (*filter).graph = graph;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));

    return S_OK;
}

unsafe extern "system" fn filter_QueryVendorInfo(
    mut iface: *mut IBaseFilter,
    mut info: *mut *mut WCHAR,
) -> HRESULT {
    let mut filter: *mut strmbase_filter = impl_from_IBaseFilter(iface);
    WINE_TRACE!("filter %p %s, info %p.\n", filter, debugstr_w(&raw mut (*filter).name as *mut WCHAR), info);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn BaseFilterImpl_IncrementPinVersion(filter: *mut strmbase_filter) {
    InterlockedIncrement(core::ptr::addr_of_mut!((*filter).pin_version) as *mut ::core::ffi::c_long);
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_filter_init(
    filter: *mut strmbase_filter,
    outer: *mut IUnknown,
    clsid: *const CLSID,
    ops: *const strmbase_filter_ops,
) {
    memset(filter as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<strmbase_filter>());

    (*filter).IBaseFilter_iface.lpVtbl = core::ptr::addr_of!(filter_vtbl);
    (*filter).IUnknown_inner.lpVtbl = core::ptr::addr_of!(filter_inner_vtbl);
    (*filter).outer_unk = if !outer.is_null() {
        outer
    } else {
        core::ptr::addr_of_mut!((*filter).IUnknown_inner) as *mut IUnknown
    };
    (*filter).refcount = 1 as LONG;

    if InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*filter).filter_cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    ) == 0
    {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));
    }
    if (*filter).filter_cs.DebugInfo
        != (-(1 as isize)) as usize as *mut RTL_CRITICAL_SECTION_DEBUG
    {
        (*(*filter).filter_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            concat!(file!(), ": strmbase_filter.filter_cs\0").as_ptr() as DWORD_PTR;
    }
    if InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*filter).stream_cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    ) == 0
    {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*filter).stream_cs));
    }
    if (*filter).stream_cs.DebugInfo
        != (-(1 as isize)) as usize as *mut RTL_CRITICAL_SECTION_DEBUG
    {
        (*(*filter).stream_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            concat!(file!(), ": strmbase_filter.stream_cs\0").as_ptr() as DWORD_PTR;
    }
    (*filter).clsid = *clsid;
    (*filter).pin_version = 1 as LONG;
    (*filter).ops = ops;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_filter_cleanup(filter: *mut strmbase_filter) {
    if !(*filter).clock.is_null() {
        IReferenceClock_Release((*filter).clock);
    }

    (*filter).IBaseFilter_iface.lpVtbl = core::ptr::null_mut();
    if (*filter).filter_cs.DebugInfo != (-(1 as isize)) as *mut RTL_CRITICAL_SECTION_DEBUG {
        (*(*filter).filter_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    }
    DeleteCriticalSection(core::ptr::addr_of_mut!((*filter).filter_cs));
    if (*filter).stream_cs.DebugInfo != (-(1 as isize)) as *mut RTL_CRITICAL_SECTION_DEBUG {
        (*(*filter).stream_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    }
    DeleteCriticalSection(core::ptr::addr_of_mut!((*filter).stream_cs));
}

// COM vtable tables — generated from filter.c by vtbl_gen.py
/// filter.c:190 `static const IEnumPinsVtbl enum_pins_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_pins_vtbl: IEnumPinsVtbl = IEnumPinsVtbl {
    QueryInterface: Some(enum_pins_QueryInterface),
    AddRef: Some(enum_pins_AddRef),
    Release: Some(enum_pins_Release),
    Next: Some(enum_pins_Next),
    Skip: Some(enum_pins_Skip),
    Reset: Some(enum_pins_Reset),
    Clone: Some(enum_pins_Clone),
};

/// filter.c:262 `static const IUnknownVtbl filter_inner_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static filter_inner_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(filter_inner_QueryInterface),
    AddRef: Some(filter_inner_AddRef),
    Release: Some(filter_inner_Release),
};

/// filter.c:493 `static const IBaseFilterVtbl filter_vtbl`  (slot order: rust:types_amd64.rs)
pub static filter_vtbl: IBaseFilterVtbl = IBaseFilterVtbl {
    QueryInterface: Some(filter_QueryInterface),
    AddRef: Some(filter_AddRef),
    Release: Some(filter_Release),
    GetClassID: Some(filter_GetClassID),
    Stop: Some(filter_Stop),
    Pause: Some(filter_Pause),
    Run: Some(filter_Run),
    GetState: Some(filter_GetState),
    SetSyncSource: Some(filter_SetSyncSource),
    GetSyncSource: Some(filter_GetSyncSource),
    EnumPins: Some(filter_EnumPins),
    FindPin: Some(filter_FindPin),
    QueryFilterInfo: Some(filter_QueryFilterInfo),
    JoinFilterGraph: Some(filter_JoinFilterGraph),
    QueryVendorInfo: Some(filter_QueryVendorInfo),
};
