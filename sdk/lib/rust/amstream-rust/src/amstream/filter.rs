use crate::amstream::ddrawstream::format;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct enum_pins {
    pub IEnumPins_iface: IEnumPins,
    pub refcount: LONG,
    pub pins: *mut *mut IPin,
    pub count: core::ffi::c_uint,
    pub index: core::ffi::c_uint,
}

#[repr(C)]
pub struct filter {
    pub IMediaStreamFilter_iface: IMediaStreamFilter,
    pub IMediaSeeking_iface: IMediaSeeking,
    pub refcount: LONG,
    pub cs: CRITICAL_SECTION,
    pub clock: *mut IReferenceClock,
    pub name: [WCHAR; 128],
    pub graph: *mut IFilterGraph,
    pub nb_streams: ULONG,
    pub streams: *mut *mut IAMMediaStream,
    pub seekable_stream: *mut IAMMediaStream,
    pub state: FILTER_STATE,
    pub start_time: REFERENCE_TIME,
    pub free_events: list,
    pub used_events: list,
    pub eos_count: LONG,
}

#[repr(C)]
pub struct event {
    pub entry: list,
    pub event: HANDLE,
    pub cookie: DWORD_PTR,
    pub interrupted: BOOL,
}

unsafe extern "C" fn impl_from_IEnumPins(iface: *mut IEnumPins) -> *mut enum_pins {
    return CONTAINING_RECORD!(iface, enum_pins, IEnumPins_iface);
}

unsafe extern "system" fn enum_pins_QueryInterface(iface: *mut IEnumPins, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumPins)) != false
    {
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
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*enum_pins).refcount)) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", enum_pins, refcount);
    return refcount;
}

unsafe extern "system" fn enum_pins_Release(iface: *mut IEnumPins) -> ULONG {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enum_pins).refcount) as *mut ::core::ffi::c_long) as ULONG;
    let mut i: ::core::ffi::c_uint;

    if refcount == 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < (*enum_pins).count {
            IPin_Release(*(*enum_pins).pins.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*enum_pins).pins as *mut ::core::ffi::c_void);
        free(enum_pins as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn enum_pins_Next(
    iface: *mut IEnumPins,
    count: ULONG,
    pins: *mut *mut IPin,
    ret_count: *mut ULONG,
) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let mut i: ::core::ffi::c_uint = 0;

    if pins.is_null() || (count > 1 && ret_count.is_null()) {
        return E_POINTER;
    }

    i = 0;
    while i < count && (*enum_pins).index < (*enum_pins).count {
        *pins.offset(i as isize) = *(*enum_pins).pins.offset((*enum_pins).index as isize);
        IPin_AddRef(*pins.offset(i as isize));
        (*enum_pins).index = (*enum_pins).index.wrapping_add(1);
        i = i.wrapping_add(1);
    }

    if !ret_count.is_null() {
        *ret_count = i as ULONG;
    }
    return if i == count { S_OK } else { S_FALSE };
}

unsafe extern "system" fn enum_pins_Skip(iface: *mut IEnumPins, count: ULONG) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);

    (*enum_pins).index = (*enum_pins).index.wrapping_add(count as ::core::ffi::c_uint);

    return if (*enum_pins).index >= (*enum_pins).count {
        S_FALSE
    } else {
        S_OK
    };
}

unsafe extern "system" fn enum_pins_Reset(iface: *mut IEnumPins) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);

    (*enum_pins).index = 0;
    return S_OK;
}

unsafe extern "system" fn enum_pins_Clone(iface: *mut IEnumPins, out: *mut *mut IEnumPins) -> HRESULT {
    let enum_pins: *mut enum_pins = impl_from_IEnumPins(iface);
    let mut object: *mut enum_pins = core::ptr::null_mut();
    let mut i: u32;

    object = calloc(1 as size_t, core::mem::size_of::<enum_pins>() as size_t) as *mut enum_pins;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumPins_iface.lpVtbl = core::ptr::addr_of!(enum_pins_vtbl);
    (*object).refcount = 1;
    (*object).count = (*enum_pins).count;
    (*object).index = (*enum_pins).index;
    (*object).pins = malloc(
        ((*enum_pins).count as size_t).wrapping_mul(core::mem::size_of::<*mut IPin>() as size_t),
    ) as *mut *mut IPin;
    if (*object).pins.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    i = 0;
    while i < (*enum_pins).count {
        *(*object).pins.add(i as usize) = *(*enum_pins).pins.add(i as usize);
        IPin_AddRef(*(*object).pins.add(i as usize));
        i = i.wrapping_add(1);
    }

    *out = core::ptr::addr_of_mut!((*object).IEnumPins_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IMediaStreamFilter(iface: *mut IMediaStreamFilter) -> *mut filter {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(filter, IMediaStreamFilter_iface)) as *mut filter;
}

unsafe extern "system" fn filter_QueryInterface(iface: *mut IMediaStreamFilter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    *out = core::ptr::null_mut();

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPersist)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaFilter)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IBaseFilter)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaStreamFilter)) != false
    {
        *out = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaSeeking)) != false
        && !(*filter).seekable_stream.is_null()
    {
        *out = core::ptr::addr_of_mut!((*filter).IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn filter_AddRef(mut iface: *mut IMediaStreamFilter) -> ULONG {
    let mut filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*filter).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn filter_Release(iface: *mut IMediaStreamFilter) -> ULONG {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*filter).refcount) as *mut c_long) as ULONG;
    let mut i: core::ffi::c_uint;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        let mut entry: *mut list = core::ptr::null_mut::<list>();
        loop {
            entry = list_head(core::ptr::addr_of_mut!((*filter).free_events));
            if entry.is_null() {
                break;
            }
            let event: *mut event = LIST_ENTRY!(entry, event, entry);
            list_remove(entry);
            CloseHandle((*event).event);
            free(event as *mut core::ffi::c_void);
        }
        i = 0 as core::ffi::c_uint;
        while i < (*filter).nb_streams {
            IAMMediaStream_JoinFilter(
                *(*filter).streams.offset(i as isize),
                core::ptr::null_mut::<IMediaStreamFilter>(),
            );
            IAMMediaStream_Release(*(*filter).streams.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*filter).streams as *mut core::ffi::c_void);
        if !(*filter).clock.is_null() {
            IReferenceClock_Release((*filter).clock);
        }
        if !(*filter).cs.DebugInfo.is_null() {
            (*(*filter).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
                0 as DWORD_PTR;
        }
        DeleteCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        free(filter as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn filter_GetClassID(iface: *mut IMediaStreamFilter, clsid: *mut CLSID) -> HRESULT {
    *clsid = CLSID_MediaStreamFilter;
    return S_OK;
}

unsafe extern "C" fn send_ec_complete(filter: *mut filter) {
    let mut event_sink: *mut IMediaEventSink = core::ptr::null_mut::<IMediaEventSink>();
    if (*filter).graph.is_null() {
        return;
    }
    if IFilterGraph_QueryInterface(
        (*filter).graph,
        core::ptr::addr_of!(IID_IMediaEventSink),
        core::ptr::addr_of_mut!(event_sink) as *mut *mut core::ffi::c_void,
    ) < 0
    {
        return;
    }
    IMediaEventSink_Notify(
        event_sink,
        (EC_COMPLETE) as LONG,
        S_OK as LONG_PTR,
        core::ptr::addr_of_mut!((*filter).IMediaStreamFilter_iface) as LONG_PTR,
    );
    IMediaEventSink_Release(event_sink);
}

unsafe extern "C" fn set_state(filter: *mut filter, state: FILTER_STATE) {
    if (*filter).state as ::core::ffi::c_uint != state as ::core::ffi::c_uint {
        let mut i: ULONG = 0;
        i = 0 as ULONG;
        while i < (*filter).nb_streams {
            IAMMediaStream_SetState(*(*filter).streams.offset(i as isize), state);
            i = i.wrapping_add(1);
        }
        (*filter).state = state;
    }
}

unsafe extern "system" fn filter_Stop(iface: *mut IMediaStreamFilter) -> HRESULT {
    let mut filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut event: *mut event = core::ptr::null_mut::<event>();

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if (*filter).state != State_Stopped {
        (*filter).eos_count = 0 as LONG;
    }

    set_state(filter, State_Stopped);

    event = ((*filter).used_events.next as *mut u8)
        .sub(core::mem::offset_of!(event, entry)) as *mut event;
    while core::ptr::addr_of_mut!((*event).entry) != core::ptr::addr_of_mut!((*filter).used_events) {
        if (*event).interrupted == 0 {
            (*event).interrupted = TRUE as BOOL;
            IReferenceClock_Unadvise((*filter).clock, (*event).cookie);
            SetEvent((*event).event);
        }
        event = ((*event).entry.next as *mut u8)
            .sub(core::mem::offset_of!(event, entry)) as *mut event;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK as HRESULT;
}

unsafe extern "system" fn filter_Pause(iface: *mut IMediaStreamFilter) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    set_state(filter, State_Paused);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}

unsafe extern "system" fn filter_Run(iface: *mut IMediaStreamFilter, start: REFERENCE_TIME) -> HRESULT {
    let mut filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    WINE_TRACE!("iface %p, start %I64d.\n", iface, start);
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
    if (*filter).state as ::core::ffi::c_uint
        != State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
        && !(*filter).seekable_stream.is_null()
        && (*filter).eos_count == (*filter).nb_streams as LONG
    {
        send_ec_complete(filter);
    }
    (*filter).start_time = start;
    set_state(filter, State_Running);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
    return S_OK;
}

unsafe extern "system" fn filter_GetState(iface: *mut IMediaStreamFilter, timeout: DWORD, state: *mut FILTER_STATE) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    if state.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    *state = (*filter).state;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}

unsafe extern "system" fn filter_SetSyncSource(iface: *mut IMediaStreamFilter, clock: *mut IReferenceClock) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if !clock.is_null() {
        IReferenceClock_AddRef(clock);
    }
    if !(*filter).clock.is_null() {
        IReferenceClock_Release((*filter).clock);
    }
    (*filter).clock = clock;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}

unsafe extern "system" fn filter_GetSyncSource(
    iface: *mut IMediaStreamFilter,
    clock: *mut *mut IReferenceClock,
) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if !(*filter).clock.is_null() {
        IReferenceClock_AddRef((*filter).clock);
    }
    *clock = (*filter).clock;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}

unsafe extern "system" fn filter_EnumPins(iface: *mut IMediaStreamFilter, enum_pins: *mut *mut IEnumPins) -> HRESULT {
    let mut filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut object: *mut enum_pins = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;

    if enum_pins.is_null() {
        return E_POINTER;
    }

    object = calloc(1, core::mem::size_of::<enum_pins>() as size_t) as *mut enum_pins;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    (*object).IEnumPins_iface.lpVtbl = core::ptr::addr_of!(enum_pins_vtbl);
    (*object).refcount = 1;
    (*object).count = (*filter).nb_streams;
    (*object).index = 0;
    (*object).pins = malloc(
        ((*filter).nb_streams as size_t).wrapping_mul(core::mem::size_of::<*mut IPin>() as size_t),
    ) as *mut *mut IPin;
    if (*object).pins.is_null() {
        free(object as *mut core::ffi::c_void);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        return E_OUTOFMEMORY;
    }
    i = 0;
    while i < (*filter).nb_streams {
        if (IAMMediaStream_QueryInterface(
            *(*filter).streams.offset(i as isize),
            core::ptr::addr_of!(IID_IPin),
            (*object).pins.offset(i as isize) as *mut *mut core::ffi::c_void,
        )) < 0
        {
            WARN!("Stream %p does not support IPin.\n", *(*filter).streams.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    *enum_pins = core::ptr::addr_of_mut!((*object).IEnumPins_iface);
    return S_OK;
}

unsafe extern "system" fn filter_FindPin(iface: *mut IMediaStreamFilter, id: *const WCHAR, out: *mut *mut IPin) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut i: u32;
    let mut ret_id: *mut WCHAR = core::ptr::null_mut();
    let mut pin: *mut IPin = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    i = 0;
    while i < (*filter).nb_streams {
        'body: {
            if (IAMMediaStream_QueryInterface(
                *(*filter).streams.add(i as usize),
                core::ptr::addr_of!(IID_IPin),
                core::ptr::addr_of_mut!(pin) as *mut *mut core::ffi::c_void,
            )) < 0
            {
                WARN!("Stream %p does not support IPin.\n", *(*filter).streams.add(i as usize));
                break 'body;
            }

            if (IPin_QueryId(pin, core::ptr::addr_of_mut!(ret_id))) >= 0 {
                if wcscmp(id, ret_id) == 0 {
                    CoTaskMemFree(ret_id as LPVOID);
                    *out = pin;
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
                    return S_OK;
                }
                CoTaskMemFree(ret_id as LPVOID);
            }
            IPin_Release(pin);
        }
        i = i.wrapping_add(1);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return VFW_E_NOT_FOUND;
}

unsafe extern "system" fn filter_QueryFilterInfo(iface: *mut IMediaStreamFilter, info: *mut FILTER_INFO) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    TRACE!("iface %p, info %p.\n", iface, info);

    EnterCriticalSection(&raw mut (*filter).cs);

    wcscpy(
        &raw mut (*info).achName as *mut WCHAR,
        &raw mut (*filter).name as *mut WCHAR,
    );
    if !(*filter).graph.is_null() {
        IFilterGraph_AddRef((*filter).graph);
    }
    (*info).pGraph = (*filter).graph;

    LeaveCriticalSection(&raw mut (*filter).cs);

    return S_OK;
}

unsafe extern "system" fn filter_JoinFilterGraph(
    iface: *mut IMediaStreamFilter,
    graph: *mut IFilterGraph,
    name: *const WCHAR,
) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if !name.is_null() {
        lstrcpynW(
            core::ptr::addr_of_mut!((*filter).name) as LPWSTR,
            name as LPCWSTR,
            ARRAY_SIZE!((*filter).name) as core::ffi::c_int,
        );
    } else {
        (*filter).name[0 as usize] = 0 as WCHAR;
    }
    (*filter).graph = graph;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}
unsafe extern "system" fn filter_QueryVendorInfo(
    iface: *mut IMediaStreamFilter,
    vendor_info: *mut LPWSTR,
) -> HRESULT {
    WARN!("iface %p, vendor_info %p, stub!\n", iface, vendor_info);
    E_NOTIMPL
}

unsafe extern "system" fn filter_AddMediaStream(
    iface: *mut IMediaStreamFilter,
    pAMMediaStream: *mut IAMMediaStream,
) -> HRESULT {
    let This: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut streams: *mut *mut IAMMediaStream;
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%p)\n", iface, pAMMediaStream);

    streams = realloc(
        (*This).streams as *mut ::core::ffi::c_void,
        ((*This).nb_streams.wrapping_add(1 as ULONG) as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut IAMMediaStream>() as size_t),
    ) as *mut *mut IAMMediaStream;
    if streams.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).streams = streams;

    hr = IAMMediaStream_JoinFilter(pAMMediaStream, iface);
    if hr < 0 {
        return hr;
    }

    hr = IAMMediaStream_JoinFilterGraph(pAMMediaStream, (*This).graph);
    if hr < 0 {
        return hr;
    }

    *(*This).streams.offset((*This).nb_streams as isize) = pAMMediaStream;
    (*This).nb_streams = (*This).nb_streams.wrapping_add(1);

    IAMMediaStream_AddRef(pAMMediaStream);

    return S_OK;
}

unsafe extern "system" fn filter_GetMediaStream(
    iface: *mut IMediaStreamFilter,
    idPurpose: REFMSPID,
    ppMediaStream: *mut *mut IMediaStream,
) -> HRESULT {
    let This: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut purpose_id: MSPID = core::mem::zeroed();
    let mut i: core::ffi::c_uint;

    WINE_TRACE!("(%p)->(%s,%p)\n", iface, debugstr_guid(idPurpose as *const _GUID), ppMediaStream);

    if ppMediaStream.is_null() {
        return E_POINTER;
    }

    i = 0;
    while i < (*This).nb_streams {
        IAMMediaStream_GetInformation(
            *(*This).streams.add(i as usize),
            core::ptr::addr_of_mut!(purpose_id),
            core::ptr::null_mut(),
        );
        if IsEqualIID!(
            core::ptr::addr_of!(purpose_id) as *const GUID,
            idPurpose,
        ) != 0
        {
            *ppMediaStream = *(*This).streams.add(i as usize) as *mut IMediaStream;
            IMediaStream_AddRef(*ppMediaStream);
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    return MS_E_NOSTREAM;
}

unsafe extern "system" fn filter_EnumMediaStreams(iface: *mut IMediaStreamFilter, index: LONG, stream: *mut *mut IMediaStream) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    TRACE!("filter {:p}, index {}, stream {:p}.\n", filter, index, stream);

    if index as ULONG >= (*filter).nb_streams {
        return S_FALSE;
    }

    if stream.is_null() {
        return E_POINTER;
    }

    *stream = *(*filter).streams.offset(index as isize) as *mut IMediaStream;
    IMediaStream_AddRef(*stream);
    return S_OK;
}

unsafe extern "C" fn get_seeking(stream: *mut IAMMediaStream) -> *mut IMediaSeeking {
    let mut seeking: *mut IMediaSeeking = core::ptr::null_mut();
    let mut pin: *mut IPin = core::ptr::null_mut();
    let mut peer: *mut IPin = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (IAMMediaStream_QueryInterface(
        stream,
        core::ptr::addr_of!(IID_IPin),
        core::ptr::addr_of_mut!(pin) as *mut *mut core::ffi::c_void,
    )) < 0
    {
        WARN!("Stream %p does not support IPin.\n", stream);
        return core::ptr::null_mut();
    }

    hr = IPin_ConnectedTo(pin, core::ptr::addr_of_mut!(peer));
    IPin_Release(pin);
    if (hr) < 0 {
        return core::ptr::null_mut();
    }

    hr = IPin_QueryInterface(
        peer,
        core::ptr::addr_of!(IID_IMediaSeeking),
        core::ptr::addr_of_mut!(seeking) as *mut *mut core::ffi::c_void,
    );
    IPin_Release(peer);
    if (hr) < 0 {
        return core::ptr::null_mut();
    }

    return seeking;
}

unsafe extern "system" fn filter_SupportSeeking(iface: *mut IMediaStreamFilter, renderer: BOOL) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut i: u32;

    TRACE!("filter %p, renderer %d\n", iface, renderer);

    if renderer == 0 {
        FIXME!("Non-renderer filter support is not yet implemented.\n");
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if !(*filter).seekable_stream.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        return HRESULT_FROM_WIN32!(ERROR_ALREADY_INITIALIZED);
    }

    i = 0;
    while i < (*filter).nb_streams {
        let seeking: *mut IMediaSeeking = get_seeking(*(*filter).streams.offset(i as isize));
        let mut duration: LONGLONG = 0;

        if !seeking.is_null() {
            if IMediaSeeking_GetDuration(seeking, core::ptr::addr_of_mut!(duration)) >= 0 {
                (*filter).seekable_stream = *(*filter).streams.offset(i as isize);
                IMediaSeeking_Release(seeking);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
                return S_OK;
            }

            IMediaSeeking_Release(seeking);
        }

        i = i.wrapping_add(1);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
    return E_NOINTERFACE;
}

unsafe extern "system" fn filter_ReferenceTimeToStreamTime(iface: *mut IMediaStreamFilter, time: *mut REFERENCE_TIME) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if (*filter).clock.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        return S_FALSE;
    }

    *time -= (*filter).start_time;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}
unsafe extern "system" fn filter_GetCurrentStreamTime(iface: *mut IMediaStreamFilter, time: *mut REFERENCE_TIME) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);

    TRACE!("filter {:p}, time {:p}.\n", filter, time);

    if time.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if (*filter).state as u32 != State_Running as u32 || (*filter).clock.is_null() {
        *time = 0;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        return S_FALSE;
    }

    IReferenceClock_GetTime((*filter).clock, time);

    *time -= (*filter).start_time;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return S_OK;
}

unsafe extern "system" fn filter_WaitUntil(iface: *mut IMediaStreamFilter, time: REFERENCE_TIME) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut event: *mut event;
    let mut entry: *mut list;
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if (*filter).clock.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        return E_FAIL;
    }

    entry = list_head(core::ptr::addr_of_mut!((*filter).free_events));
    if !entry.is_null() {
        list_remove(entry);
        event = (entry as *mut u8).sub(core::mem::offset_of!(event, entry)) as *mut event;
    } else {
        event = calloc(1 as size_t, core::mem::size_of::<event>() as size_t) as *mut event;
        (*event).event = CreateEventW(
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null::<WCHAR>(),
        );
        entry = core::ptr::addr_of_mut!((*event).entry);
    }

    hr = IReferenceClock_AdviseTime(
        (*filter).clock,
        time,
        (*filter).start_time,
        (*event).event as HEVENT,
        core::ptr::addr_of_mut!((*event).cookie),
    );
    if hr < 0 {
        list_add_tail(core::ptr::addr_of_mut!((*filter).free_events), entry);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
        return hr;
    }

    (*event).interrupted = (FALSE as i32);
    list_add_tail(core::ptr::addr_of_mut!((*filter).used_events), entry);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));
    WaitForSingleObject((*event).event, INFINITE);
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    hr = if (*event).interrupted != 0 { S_FALSE } else { S_OK };

    list_remove(entry);
    list_add_tail(core::ptr::addr_of_mut!((*filter).free_events), entry);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    return hr;
}
unsafe extern "system" fn filter_Flush(
    mut iface: *mut IMediaStreamFilter,
    mut cancel_eos: BOOL,
) -> HRESULT {
    let mut filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    let mut event: *mut event = ::core::ptr::null_mut::<event>();
    WINE_TRACE!("filter %p, cancel_eos %d.\n", iface, cancel_eos);
    EnterCriticalSection(&raw mut (*filter).cs);
    event = ((*filter).used_events.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(event, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut event;
    while &raw mut (*event).entry != &raw mut (*filter).used_events {
        if (*event).interrupted == 0 {
            (*event).interrupted = TRUE as BOOL;
            IReferenceClock_Unadvise((*filter).clock, (*event).cookie);
            SetEvent((*event).event);
        }
        event = ((*event).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(event, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut event;
    }
    if cancel_eos != 0 {
        (*filter).eos_count -= 1;
    }
    LeaveCriticalSection(&raw mut (*filter).cs);
    return S_OK;
}

unsafe extern "system" fn filter_EndOfStream(iface: *mut IMediaStreamFilter) -> HRESULT {
    let mut filter: *mut filter = impl_from_IMediaStreamFilter(iface);
    WINE_TRACE!("filter %p.\n", filter);

    EnterCriticalSection(&raw mut (*filter).cs);

    (*filter).eos_count += 1;
    if (*filter).state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
        && !(*filter).seekable_stream.is_null()
        && (*filter).eos_count == (*filter).nb_streams as LONG
    {
        send_ec_complete(filter);
    }

    LeaveCriticalSection(&raw mut (*filter).cs);

    return S_OK;
}

unsafe extern "C" fn impl_from_IMediaSeeking(mut iface: *mut IMediaSeeking) -> *mut filter {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(filter, IMediaSeeking_iface),
    ) as *mut filter;
}

unsafe extern "system" fn filter_seeking_QueryInterface(iface: *mut IMediaSeeking, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaSeeking(iface);
    return IMediaStreamFilter_QueryInterface(core::ptr::addr_of_mut!((*filter).IMediaStreamFilter_iface), iid, out);
}

unsafe extern "system" fn filter_seeking_AddRef(iface: *mut IMediaSeeking) -> ULONG {
    let filter: *mut filter = impl_from_IMediaSeeking(iface);
    return IMediaStreamFilter_AddRef(core::ptr::addr_of_mut!((*filter).IMediaStreamFilter_iface));
}

unsafe extern "system" fn filter_seeking_Release(iface: *mut IMediaSeeking) -> ULONG {
    let filter: *mut filter = impl_from_IMediaSeeking(iface);
    return IMediaStreamFilter_Release(core::ptr::addr_of_mut!((*filter).IMediaStreamFilter_iface));
}
unsafe extern "system" fn filter_seeking_GetCapabilities(
    iface: *mut IMediaSeeking,
    capabilities: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, capabilities %p, stub!\n", iface, capabilities);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_CheckCapabilities(
    iface: *mut IMediaSeeking,
    capabilities: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, capabilities %p, stub!\n", iface, capabilities);
    E_NOTIMPL
}

unsafe extern "system" fn filter_seeking_IsFormatSupported(iface: *mut IMediaSeeking, format: *const GUID) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaSeeking(iface);
    let mut seeking: *mut IMediaSeeking;
    let mut hr: HRESULT;

    TRACE!("filter %p, format %s.\n", filter, debugstr_guid(format));

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    seeking = get_seeking((*filter).seekable_stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if seeking.is_null() {
        return E_NOTIMPL;
    }

    hr = IMediaSeeking_IsFormatSupported(seeking, format);
    IMediaSeeking_Release(seeking);

    return hr;
}
unsafe extern "system" fn filter_seeking_QueryPreferredFormat(
    iface: *mut IMediaSeeking,
    format: *mut GUID,
) -> HRESULT {
    // FIXME("iface %p, format %p, stub!\n", iface, format);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_GetTimeFormat(
    iface: *mut IMediaSeeking,
    format: *mut GUID,
) -> HRESULT {
    // FIXME("iface %p, format %p, stub!\n", iface, format);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_IsUsingTimeFormat(
    iface: *mut IMediaSeeking,
    format: *const GUID,
) -> HRESULT {
    // FIXME("iface %p, format %s, stub!\n", iface, debugstr_guid(format));
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_SetTimeFormat(
    iface: *mut IMediaSeeking,
    format: *const GUID,
) -> HRESULT {
    // FIXME("iface %p, format %s, stub!\n", iface, debugstr_guid(format));
    E_NOTIMPL
}

unsafe extern "system" fn filter_seeking_GetDuration(iface: *mut IMediaSeeking, duration: *mut LONGLONG) -> HRESULT {
    let mut filter: *mut filter = impl_from_IMediaSeeking(iface);
    let mut seeking: *mut IMediaSeeking;
    let mut hr: HRESULT;

    TRACE!("filter %p, duration %p.\n", filter, duration);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    seeking = get_seeking((*filter).seekable_stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if seeking.is_null() {
        return E_NOTIMPL;
    }

    hr = IMediaSeeking_GetDuration(seeking, duration);
    IMediaSeeking_Release(seeking);

    return hr;
}

unsafe extern "system" fn filter_seeking_GetStopPosition(iface: *mut IMediaSeeking, stop: *mut LONGLONG) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaSeeking(iface);
    let mut seeking: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    seeking = get_seeking((*filter).seekable_stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if seeking.is_null() {
        return E_NOTIMPL;
    }

    hr = IMediaSeeking_GetStopPosition(seeking, stop);
    IMediaSeeking_Release(seeking);

    return hr;
}
unsafe extern "system" fn filter_seeking_GetCurrentPosition(
    iface: *mut IMediaSeeking,
    current: *mut LONGLONG,
) -> HRESULT {
    // FIXME("iface %p, current %p, stub!\n", iface, current);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_ConvertTimeFormat(
    iface: *mut IMediaSeeking,
    target: *mut LONGLONG,
    target_format: *const GUID,
    source: LONGLONG,
    source_format: *const GUID,
) -> HRESULT {
    // FIXME("iface %p, target %p, target_format %s, source %#I64x, source_format %s, stub!\n", iface, target, debugstr_guid(target_format), source, debugstr_guid(source_format));
    E_NOTIMPL
}

unsafe extern "system" fn filter_seeking_SetPositions(
    iface: *mut IMediaSeeking,
    current_ptr: *mut LONGLONG,
    current_flags: DWORD,
    stop_ptr: *mut LONGLONG,
    stop_flags: DWORD,
) -> HRESULT {
    let filter: *mut filter = impl_from_IMediaSeeking(iface);
    let mut seeking: *mut IMediaSeeking = core::ptr::null_mut::<IMediaSeeking>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, current %p, current_flags %#lx, stop %p, stop_flags %#lx.\n", iface, current_ptr, current_flags, stop_ptr, stop_flags);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    seeking = get_seeking((*filter).seekable_stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).cs));

    if seeking.is_null() {
        return E_NOTIMPL;
    }

    hr = IMediaSeeking_SetPositions(seeking, current_ptr, current_flags, stop_ptr, stop_flags);

    IMediaSeeking_Release(seeking);

    return hr;
}
unsafe extern "system" fn filter_seeking_GetPositions(
    iface: *mut IMediaSeeking,
    current: *mut LONGLONG,
    stop: *mut LONGLONG,
) -> HRESULT {
    // FIXME("iface %p, current %p, stop %p, stub!\n", iface, current, stop);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_GetAvailable(
    iface: *mut IMediaSeeking,
    earliest: *mut LONGLONG,
    latest: *mut LONGLONG,
) -> HRESULT {
    // FIXME("iface %p, earliest %p, latest %p, stub!\n", iface, earliest, latest);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_SetRate(
    iface: *mut IMediaSeeking,
    rate: f64,
) -> HRESULT {
    // FIXME("iface %p, rate %f, stub!\n", iface, rate);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_GetRate(
    iface: *mut IMediaSeeking,
    rate: *mut f64,
) -> HRESULT {
    // FIXME("iface %p, rate %p, stub!\n", iface, rate);
    E_NOTIMPL
}
unsafe extern "system" fn filter_seeking_GetPreroll(
    iface: *mut IMediaSeeking,
    preroll: *mut LONGLONG,
) -> HRESULT {
    // FIXME("iface %p, preroll %p, stub!\n", iface, preroll);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn filter_create(outer: *mut IUnknown, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut filter = core::ptr::null_mut::<filter>();
    WINE_TRACE!("outer %p, out %p.\n", outer, out);

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    object = calloc(
        1 as size_t,
        core::mem::size_of::<filter>() as size_t,
    ) as *mut filter;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IMediaStreamFilter_iface.lpVtbl = core::ptr::addr_of!(filter_vtbl);
    (*object).IMediaSeeking_iface.lpVtbl = core::ptr::addr_of!(filter_seeking_vtbl);
    (*object).refcount = 1 as LONG;
    list_init(core::ptr::addr_of_mut!((*object).free_events));
    list_init(core::ptr::addr_of_mut!((*object).used_events));
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*object).cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), "\0").as_ptr() as DWORD_PTR;

    *out = core::ptr::addr_of_mut!((*object).IMediaStreamFilter_iface) as *mut core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from filter.c by vtbl_gen.py
/// filter.c:153 `static const IEnumPinsVtbl enum_pins_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_pins_vtbl: IEnumPinsVtbl = IEnumPinsVtbl {
    QueryInterface: Some(enum_pins_QueryInterface),
    AddRef: Some(enum_pins_AddRef),
    Release: Some(enum_pins_Release),
    Next: Some(enum_pins_Next),
    Skip: Some(enum_pins_Skip),
    Reset: Some(enum_pins_Reset),
    Clone: Some(enum_pins_Clone),
};

/// filter.c:824 `static const IMediaStreamFilterVtbl filter_vtbl`  (slot order: rust:types_amd64.rs)
pub static filter_vtbl: IMediaStreamFilterVtbl = IMediaStreamFilterVtbl {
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
    AddMediaStream: Some(filter_AddMediaStream),
    GetMediaStream: Some(filter_GetMediaStream),
    EnumMediaStreams: Some(filter_EnumMediaStreams),
    SupportSeeking: Some(filter_SupportSeeking),
    ReferenceTimeToStreamTime: Some(filter_ReferenceTimeToStreamTime),
    GetCurrentStreamTime: Some(filter_GetCurrentStreamTime),
    WaitUntil: Some(filter_WaitUntil),
    Flush: Some(filter_Flush),
    EndOfStream: Some(filter_EndOfStream),
};

/// filter.c:1063 `static const IMediaSeekingVtbl filter_seeking_vtbl`  (slot order: rust:types_amd64.rs)
pub static filter_seeking_vtbl: IMediaSeekingVtbl = IMediaSeekingVtbl {
    QueryInterface: Some(filter_seeking_QueryInterface),
    AddRef: Some(filter_seeking_AddRef),
    Release: Some(filter_seeking_Release),
    GetCapabilities: Some(filter_seeking_GetCapabilities),
    CheckCapabilities: Some(filter_seeking_CheckCapabilities),
    IsFormatSupported: Some(filter_seeking_IsFormatSupported),
    QueryPreferredFormat: Some(filter_seeking_QueryPreferredFormat),
    GetTimeFormat: Some(filter_seeking_GetTimeFormat),
    IsUsingTimeFormat: Some(filter_seeking_IsUsingTimeFormat),
    SetTimeFormat: Some(filter_seeking_SetTimeFormat),
    GetDuration: Some(filter_seeking_GetDuration),
    GetStopPosition: Some(filter_seeking_GetStopPosition),
    GetCurrentPosition: Some(filter_seeking_GetCurrentPosition),
    ConvertTimeFormat: Some(filter_seeking_ConvertTimeFormat),
    SetPositions: Some(filter_seeking_SetPositions),
    GetPositions: Some(filter_seeking_GetPositions),
    GetAvailable: Some(filter_seeking_GetAvailable),
    SetRate: Some(filter_seeking_SetRate),
    GetRate: Some(filter_seeking_GetRate),
    GetPreroll: Some(filter_seeking_GetPreroll),
};
