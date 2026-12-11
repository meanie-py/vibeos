use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut sink_id: [WCHAR; 40] = unsafe {
    ::core::mem::transmute::<
        [u8; 80],
        [WCHAR; 40],
    >(
        *b"I\0{\0A\x003\x005\0F\0F\x005\x006\0B\0-\09\0F\0D\0A\0-\x001\x001\0D\x000\0-\08\0F\0D\0F\0-\x000\x000\0C\x000\x004\0F\0D\09\x001\08\09\0D\0}\0\0\0",
    )
};


#[repr(C)]
pub struct queued_receive {
    pub entry: list,
    pub sample: *mut IMediaSample,
    pub length: DWORD,
    pub pointer: *mut BYTE,
    pub position: DWORD,
    pub start_time: STREAM_TIME,
}
pub type Pqueued_receive = *mut queued_receive;

#[repr(C)]
pub struct audio_stream {
    pub IAMMediaStream_iface: IAMMediaStream,
    pub IAudioMediaStream_iface: IAudioMediaStream,
    pub IMemInputPin_iface: IMemInputPin,
    pub IPin_iface: IPin,
    pub ref_: LONG,

    pub parent: *mut IMultiMediaStream,
    pub purpose_id: MSPID,
    pub stream_type: STREAM_TYPE,
    pub cs: CRITICAL_SECTION,
    pub filter: *mut IMediaStreamFilter,

    pub peer: *mut IPin,
    pub allocator: *mut IMemAllocator,
    pub mt: AM_MEDIA_TYPE,
    pub format: WAVEFORMATEX,
    pub state: FILTER_STATE,
    pub segment_start: REFERENCE_TIME,
    pub eos: BOOL,
    pub flushing: BOOL,
    pub receive_queue: list,
    pub update_queue: list,
}
pub type Paudio_stream = *mut audio_stream;

#[repr(C)]
pub struct audio_sample {
    pub IAudioStreamSample_iface: IAudioStreamSample,
    pub ref_: LONG,
    pub parent: *mut audio_stream,
    pub audio_data: *mut IAudioData,
    pub start_time: STREAM_TIME,
    pub end_time: STREAM_TIME,
    pub update_event: HANDLE,

    pub entry: list,
    pub length: DWORD,
    pub pointer: *mut BYTE,
    pub position: DWORD,
    pub update_hr: HRESULT,
}
pub type Paudio_sample = *mut audio_sample;

#[repr(C)]
pub struct enum_media_types {
    pub IEnumMediaTypes_iface: IEnumMediaTypes,
    pub refcount: LONG,
    pub index: u32,
}
pub type Penum_media_types = *mut enum_media_types;
unsafe extern "C" fn remove_queued_receive(receive: *mut queued_receive) {
    list_remove(core::ptr::addr_of_mut!((*receive).entry));
    IMediaSample_Release((*receive).sample);
    free(receive as *mut core::ffi::c_void);
}

unsafe extern "C" fn remove_queued_update(sample: *mut audio_sample) {
    let mut hr: HRESULT;

    hr = IAudioData_SetActual((*sample).audio_data, (*sample).position);
    if hr < 0 {
        (*sample).update_hr = hr;
    }

    list_remove(core::ptr::addr_of_mut!((*sample).entry));
    SetEvent((*sample).update_event);
}

unsafe extern "C" fn flush_receive_queue(stream: *mut audio_stream) {
    let mut entry: *mut list = ::core::ptr::null_mut::<list>();
    loop {
        entry = list_head(core::ptr::addr_of_mut!((*stream).receive_queue));
        if entry.is_null() {
            break;
        }
        remove_queued_receive(
            (entry as *mut u8).sub(core::mem::offset_of!(queued_receive, entry))
                as *mut queued_receive,
        );
    }
}

unsafe extern "C" fn stream_time_from_position(
    stream: *mut audio_stream,
    receive: *mut queued_receive,
) -> STREAM_TIME {
    let format: *const WAVEFORMATEX = (*stream).mt.pbFormat as *mut WAVEFORMATEX;
    return (*receive).start_time
        + (*receive)
            .position
            .wrapping_mul(10000000 as DWORD)
            .wrapping_add((*format).nAvgBytesPerSec.wrapping_div(2 as DWORD))
            .wrapping_div((*format).nAvgBytesPerSec) as STREAM_TIME;
}

unsafe extern "C" fn process_update(sample: *mut audio_sample, receive: *mut queued_receive) {
    let mut advance: DWORD;
    advance = min!((*receive).length - (*receive).position, (*sample).length - (*sample).position);
    memcpy(
        (*sample).pointer.add((*sample).position as usize) as *mut ::core::ffi::c_void,
        (*receive).pointer.add((*receive).position as usize) as *const ::core::ffi::c_void,
        advance as usize,
    );

    if (*sample).position == 0 {
        (*sample).start_time = stream_time_from_position((*sample).parent, receive);
    }

    (*receive).position += advance;
    (*sample).position += advance;

    (*sample).end_time = stream_time_from_position((*sample).parent, receive);

    (*sample).update_hr = if (*sample).position == (*sample).length {
        S_OK
    } else {
        MS_S_PENDING
    };
}

unsafe extern "C" fn process_updates(stream: *mut audio_stream) {
    while list_empty(core::ptr::addr_of_mut!((*stream).update_queue)) == 0
        && list_empty(core::ptr::addr_of_mut!((*stream).receive_queue)) == 0
    {
        let sample: *mut audio_sample = (list_head(core::ptr::addr_of_mut!((*stream).update_queue))
            as *mut u8)
            .sub(core::mem::offset_of!(audio_sample, entry))
            as *mut audio_sample;
        let receive: *mut queued_receive = (list_head(core::ptr::addr_of_mut!((*stream).receive_queue))
            as *mut u8)
            .sub(core::mem::offset_of!(queued_receive, entry))
            as *mut queued_receive;

        process_update(sample, receive);

        if (*sample).update_hr != MS_S_PENDING {
            remove_queued_update(sample);
        }
        if (*receive).position == (*receive).length {
            remove_queued_receive(receive);
        }
    }
    if (*stream).eos != 0 {
        while list_empty(core::ptr::addr_of_mut!((*stream).update_queue)) == 0 {
            let sample: *mut audio_sample = (list_head(core::ptr::addr_of_mut!((*stream).update_queue))
                as *mut u8)
                .sub(core::mem::offset_of!(audio_sample, entry))
                as *mut audio_sample;

            (*sample).update_hr = if (*sample).position != 0 {
                S_OK
            } else {
                MS_S_ENDOFSTREAM
            };
            remove_queued_update(sample);
        }
    }
}

unsafe extern "C" fn impl_from_IAudioStreamSample(iface: *mut IAudioStreamSample) -> *mut audio_sample {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(audio_sample, IAudioStreamSample_iface))) as *mut audio_sample;
}

unsafe extern "system" fn audio_sample_QueryInterface(iface: *mut IAudioStreamSample, riid: *const GUID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IStreamSample)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAudioStreamSample)) != false
    {
        IAudioStreamSample_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ret_iface = core::ptr::null_mut();

    ERR!("(%p)->(%s,%p),not found\n", iface, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}
unsafe extern "system" fn audio_sample_AddRef(iface: *mut IAudioStreamSample) -> ULONG {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*sample).ref_)) as ULONG;
    return refcount;
}

unsafe extern "system" fn audio_sample_Release(iface: *mut IAudioStreamSample) -> ULONG {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*sample).ref_) as *mut core::ffi::c_long) as ULONG;
    if refcount == 0 {
        IAMMediaStream_Release(core::ptr::addr_of_mut!((*(*sample).parent).IAMMediaStream_iface));
        IAudioData_Release((*sample).audio_data);
        CloseHandle((*sample).update_event);
        free(sample as *mut core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn audio_sample_GetMediaStream(iface: *mut IAudioStreamSample, media_stream: *mut *mut IMediaStream) -> HRESULT {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);

    if media_stream.is_null() {
        return E_POINTER;
    }

    IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*(*sample).parent).IAMMediaStream_iface));
    *media_stream = core::ptr::addr_of_mut!((*(*sample).parent).IAMMediaStream_iface) as *mut IMediaStream;

    return S_OK;
}

unsafe extern "system" fn audio_sample_GetSampleTimes(iface: *mut IAudioStreamSample, start_time: *mut STREAM_TIME, end_time: *mut STREAM_TIME, current_time: *mut STREAM_TIME) -> HRESULT {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);

    if !current_time.is_null() {
        IMediaStreamFilter_GetCurrentStreamTime((*(*sample).parent).filter, current_time as *mut REFERENCE_TIME);
    }

    if !start_time.is_null() {
        *start_time = (*sample).start_time;
    }
    if !end_time.is_null() {
        *end_time = (*sample).end_time;
    }

    return S_OK;
}
unsafe extern "system" fn audio_sample_SetSampleTimes(
    iface: *mut IAudioStreamSample,
    start_time: *const STREAM_TIME,
    end_time: *const STREAM_TIME,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p): stub\n", iface, start_time, end_time);
    E_NOTIMPL
}

unsafe extern "system" fn audio_sample_Update(
    iface: *mut IAudioStreamSample,
    flags: DWORD,
    event: HANDLE,
    apc_func: PAPCFUNC,
    apc_data: DWORD,
) -> HRESULT {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);
    let mut pointer: *mut BYTE = core::ptr::null_mut();
    let mut length: DWORD = 0;
    let mut hr: HRESULT;

    hr = IAudioData_GetInfo(
        (*sample).audio_data,
        core::ptr::addr_of_mut!(length),
        core::ptr::addr_of_mut!(pointer),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    if !event.is_null() && apc_func.is_some() {
        return E_INVALIDARG;
    }

    if apc_func.is_some() {
        return E_NOTIMPL;
    }

    if !event.is_null() {
        return E_NOTIMPL;
    }

    if flags & !(SSUPDATE_ASYNC) != 0 {
        return E_NOTIMPL;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    if (*(*sample).parent).state as core::ffi::c_uint != 2 as core::ffi::c_uint {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
        return MS_E_NOTRUNNING;
    }
    if (*(*sample).parent).peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
        return MS_S_ENDOFSTREAM;
    }
    if MS_S_PENDING == (*sample).update_hr {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
        return MS_E_BUSY;
    }

    (*sample).length = length;
    (*sample).pointer = pointer;
    (*sample).position = 0;
    (*sample).update_hr = MS_S_PENDING;
    ResetEvent((*sample).update_event);
    list_add_tail(
        core::ptr::addr_of_mut!((*(*sample).parent).update_queue),
        core::ptr::addr_of_mut!((*sample).entry),
    );

    process_updates((*sample).parent);
    hr = (*sample).update_hr;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    if hr != MS_S_PENDING || (flags & SSUPDATE_ASYNC) != 0 {
        return hr;
    }

    WaitForSingleObject((*sample).update_event, INFINITE);

    return (*sample).update_hr;
}

unsafe extern "system" fn audio_sample_CompletionStatus(iface: *mut IAudioStreamSample, flags: DWORD, milliseconds: DWORD) -> HRESULT {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);
    let mut hr: HRESULT;

    if flags != 0 {
        return E_NOTIMPL;
    }

    EnterCriticalSection(&raw mut (*(*sample).parent).cs);

    hr = (*sample).update_hr;

    LeaveCriticalSection(&raw mut (*(*sample).parent).cs);

    return hr;
}

unsafe extern "system" fn audio_sample_GetAudioData(iface: *mut IAudioStreamSample, audio_data: *mut *mut IAudioData) -> HRESULT {
    let sample: *mut audio_sample = impl_from_IAudioStreamSample(iface);

    if audio_data.is_null() {
        return E_POINTER;
    }

    IAudioData_AddRef((*sample).audio_data);
    *audio_data = (*sample).audio_data;

    return S_OK;
}

unsafe extern "C" fn audiostreamsample_create(parent: *mut audio_stream, audio_data: *mut IAudioData, audio_stream_sample: *mut *mut IAudioStreamSample) -> HRESULT {
    let mut object: *mut audio_sample = core::ptr::null_mut();

    object = calloc(1 as size_t, core::mem::size_of::<audio_sample>() as size_t) as *mut audio_sample;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IAudioStreamSample_iface.lpVtbl = core::ptr::addr_of!(AudioStreamSample_Vtbl) as *const IAudioStreamSampleVtbl;
    (*object).ref_ = 1 as LONG;
    (*object).parent = parent;
    IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*parent).IAMMediaStream_iface));
    (*object).audio_data = audio_data;
    IAudioData_AddRef(audio_data);
    (*object).update_event = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );

    *audio_stream_sample = core::ptr::addr_of_mut!((*object).IAudioStreamSample_iface);

    return S_OK;
}

unsafe extern "C" fn impl_from_IAMMediaStream(iface: *mut IAMMediaStream) -> *mut audio_stream {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(audio_stream, IAMMediaStream_iface)) as *mut audio_stream;
}

unsafe extern "system" fn audio_IAMMediaStream_QueryInterface(
    iface: *mut IAMMediaStream,
    riid: REFIID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut audio_stream = impl_from_IAMMediaStream(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMediaStream))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAMMediaStream))
    {
        IAMMediaStream_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAudioMediaStream)) {
        IAMMediaStream_AddRef(iface);
        *ret_iface = core::ptr::addr_of_mut!((*This).IAudioMediaStream_iface) as *mut core::ffi::c_void;
        return S_OK;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IPin)) {
        IAMMediaStream_AddRef(iface);
        *ret_iface = core::ptr::addr_of_mut!((*This).IPin_iface) as *mut core::ffi::c_void;
        return S_OK;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMemInputPin)) {
        IAMMediaStream_AddRef(iface);
        *ret_iface = core::ptr::addr_of_mut!((*This).IMemInputPin_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    ERR!("(%p)->(%s,%p),not found\n", This, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}
unsafe extern "system" fn audio_IAMMediaStream_AddRef(iface: *mut IAMMediaStream) -> ULONG {
    let This: *mut audio_stream = impl_from_IAMMediaStream(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    return ref_0;
}

unsafe extern "system" fn audio_IAMMediaStream_Release(iface: *mut IAMMediaStream) -> ULONG {
    let stream: *mut audio_stream = impl_from_IAMMediaStream(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*stream).ref_) as *mut i32,
    ) as ULONG;

    if ref_0 == 0 {
        DeleteCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        free(stream as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn audio_IAMMediaStream_GetMultiMediaStream(iface: *mut IAMMediaStream, mmstream: *mut *mut IMultiMediaStream) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IAMMediaStream(iface);

    if mmstream.is_null() {
        return E_POINTER;
    }

    if !(*stream).parent.is_null() {
        IMultiMediaStream_AddRef((*stream).parent);
    }
    *mmstream = (*stream).parent;
    return S_OK;
}

unsafe extern "system" fn audio_IAMMediaStream_GetInformation(iface: *mut IAMMediaStream, purpose_id: *mut MSPID, r#type: *mut STREAM_TYPE) -> HRESULT {
    let mut This: *mut audio_stream = impl_from_IAMMediaStream(iface);
    WINE_TRACE!("(%p/%p)->(%p,%p)\n", This, iface, purpose_id, r#type);
    if !purpose_id.is_null() {
        *purpose_id = (*This).purpose_id;
    }
    if !r#type.is_null() {
        *r#type = (*This).stream_type;
    }
    return S_OK;
}
unsafe extern "system" fn audio_IAMMediaStream_SetSameFormat(
    iface: *mut IAMMediaStream,
    pStreamThatHasDesiredFormat: *mut IMediaStream,
    flags: DWORD,
) -> HRESULT {
    let This: *mut audio_stream = impl_from_IAMMediaStream(iface);
    WINE_FIXME!("(%p/%p)->(%p,%lx) stub!\n", This, iface, pStreamThatHasDesiredFormat, flags);
    return S_FALSE;
}

unsafe extern "system" fn audio_IAMMediaStream_AllocateSample(iface: *mut IAMMediaStream, flags: DWORD, sample: *mut *mut IStreamSample) -> HRESULT {
    let mut This: *mut audio_stream = impl_from_IAMMediaStream(iface);
    let _ = (flags, sample);

    return S_FALSE;
}

unsafe extern "system" fn audio_IAMMediaStream_CreateSharedSample(
    mut iface: *mut IAMMediaStream,
    mut existing_sample: *mut IStreamSample,
    mut flags: DWORD,
    mut sample: *mut *mut IStreamSample,
) -> HRESULT {
    let mut This: *mut audio_stream = impl_from_IAMMediaStream(iface);
    WINE_FIXME!("(%p/%p)->(%p,%lx,%p) stub!\n", This, iface, existing_sample, flags, sample);
    return S_FALSE;
}

unsafe extern "system" fn audio_IAMMediaStream_SendEndOfStream(iface: *mut IAMMediaStream, flags: DWORD) -> HRESULT {
    let mut This: *mut audio_stream = impl_from_IAMMediaStream(iface);
    FIXME!("(%p/%p)->(%lx) stub!\n", This, iface, flags);
    return S_FALSE;
}

unsafe extern "system" fn audio_IAMMediaStream_Initialize(iface: *mut IAMMediaStream, source_object: *mut IUnknown, flags: DWORD, purpose_id: REFMSPID, stream_type: STREAM_TYPE) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAMMediaStream(iface);

    if purpose_id.is_null() {
        return E_POINTER;
    }

    if !source_object.is_null() {
        FIXME!("Specifying a stream object is not yet supported.\n");
    }

    if (flags & AMMSF_CREATEPEER) != 0 {
        FIXME!("AMMSF_CREATEPEER is not yet supported.\n");
    }

    (*stream).purpose_id = *purpose_id;
    (*stream).stream_type = stream_type;

    return S_OK;
}

unsafe extern "system" fn audio_IAMMediaStream_SetState(iface: *mut IAMMediaStream, state: FILTER_STATE) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAMMediaStream(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if state == State_Stopped {
        flush_receive_queue(stream);
    }
    if (*stream).state == State_Stopped {
        (*stream).eos = (FALSE as i32);
    }

    (*stream).state = state;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}
unsafe extern "system" fn audio_IAMMediaStream_JoinAMMultiMediaStream(
    iface: *mut IAMMediaStream,
    mmstream: *mut IAMMultiMediaStream,
) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAMMediaStream(iface);
    WINE_TRACE!("stream %p, mmstream %p.\n", stream, mmstream);
    (*stream).parent = mmstream as *mut IMultiMediaStream;
    return S_OK;
}

unsafe extern "system" fn audio_IAMMediaStream_JoinFilter(iface: *mut IAMMediaStream, filter: *mut IMediaStreamFilter) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IAMMediaStream(iface);

    (*stream).filter = filter;

    return S_OK;
}

unsafe extern "system" fn audio_IAMMediaStream_JoinFilterGraph(
    mut iface: *mut IAMMediaStream,
    mut filtergraph: *mut IFilterGraph,
) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IAMMediaStream(iface);
    TRACE!("stream %p, filtergraph %p.\n", stream, filtergraph);
    return S_OK;
}

unsafe extern "C" fn impl_from_IAudioMediaStream(iface: *mut IAudioMediaStream) -> *mut audio_stream {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(audio_stream, IAudioMediaStream_iface)) as *mut audio_stream;
}

unsafe extern "system" fn audio_IAudioMediaStream_QueryInterface(
    iface: *mut IAudioMediaStream,
    riid: REFIID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    WINE_TRACE!("(%p/%p)->(%s,%p)\n", iface, This, debugstr_guid(riid as *const _GUID), ret_iface);
    return IAMMediaStream_QueryInterface(
        core::ptr::addr_of_mut!((*This).IAMMediaStream_iface),
        riid,
        ret_iface,
    );
}

unsafe extern "system" fn audio_IAudioMediaStream_AddRef(iface: *mut IAudioMediaStream) -> ULONG {
    let mut This: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*This).IAMMediaStream_iface));
}

unsafe extern "system" fn audio_IAudioMediaStream_Release(iface: *mut IAudioMediaStream) -> ULONG {
    let mut This: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*This).IAMMediaStream_iface));
}

unsafe extern "system" fn audio_IAudioMediaStream_GetMultiMediaStream(
    iface: *mut IAudioMediaStream,
    mmstream: *mut *mut IMultiMediaStream,
) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_GetMultiMediaStream(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), mmstream);
}

unsafe extern "system" fn audio_IAudioMediaStream_GetInformation(
    iface: *mut IAudioMediaStream,
    purpose_id: *mut MSPID,
    type_0: *mut STREAM_TYPE,
) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_GetInformation(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), purpose_id, type_0);
}

unsafe extern "system" fn audio_IAudioMediaStream_SetSameFormat(iface: *mut IAudioMediaStream, other: *mut IMediaStream, flags: DWORD) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_SetSameFormat(&raw mut (*stream).IAMMediaStream_iface, other, flags);
}

unsafe extern "system" fn audio_IAudioMediaStream_AllocateSample(iface: *mut IAudioMediaStream, flags: DWORD, sample: *mut *mut IStreamSample) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_AllocateSample(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), flags, sample);
}

unsafe extern "system" fn audio_IAudioMediaStream_CreateSharedSample(
    iface: *mut IAudioMediaStream,
    existing_sample: *mut IStreamSample,
    flags: DWORD,
    sample: *mut *mut IStreamSample,
) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_CreateSharedSample(&raw mut (*stream).IAMMediaStream_iface, existing_sample, flags, sample);
}

unsafe extern "system" fn audio_IAudioMediaStream_SendEndOfStream(iface: *mut IAudioMediaStream, flags: DWORD) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    return IAMMediaStream_SendEndOfStream(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), flags);
}

unsafe extern "system" fn audio_IAudioMediaStream_GetFormat(iface: *mut IAudioMediaStream, format: *mut WAVEFORMATEX) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);

    TRACE!("stream {:p}, format {:p}.\n", stream, format);

    if format.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return MS_E_NOSTREAM;
    }

    *format = *((*stream).mt.pbFormat as *mut WAVEFORMATEX);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn audio_IAudioMediaStream_SetFormat(
    iface: *mut IAudioMediaStream,
    format: *const WAVEFORMATEX,
) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IAudioMediaStream(iface);
    WINE_TRACE!("stream %p, format %p.\n", stream, format);
    if format.is_null() {
        return E_POINTER;
    }
    if (*format).wFormatTag as ::core::ffi::c_int != (WAVE_FORMAT_PCM as i32) {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*stream).cs);
    if !(*stream).peer.is_null()
        && memcmp(
            format as *const ::core::ffi::c_void,
            (*stream).mt.pbFormat as *const ::core::ffi::c_void,
            core::mem::size_of::<WAVEFORMATEX>() as size_t,
        ) != 0
        || (*stream).format.wFormatTag as ::core::ffi::c_int != 0
            && memcmp(
                format as *const ::core::ffi::c_void,
                &raw mut (*stream).format as *const ::core::ffi::c_void,
                core::mem::size_of::<WAVEFORMATEX>() as size_t,
            ) != 0
    {
        LeaveCriticalSection(&raw mut (*stream).cs);
        return E_INVALIDARG;
    }
    (*stream).format = *format;
    LeaveCriticalSection(&raw mut (*stream).cs);
    return S_OK;
}

unsafe extern "system" fn audio_IAudioMediaStream_CreateSample(iface: *mut IAudioMediaStream, audio_data: *mut IAudioData, flags: DWORD, sample: *mut *mut IAudioStreamSample) -> HRESULT {
    let mut This: *mut audio_stream = impl_from_IAudioMediaStream(iface);

    if audio_data.is_null() {
        return E_POINTER;
    }

    return audiostreamsample_create(This, audio_data, sample);
}

unsafe extern "C" fn impl_from_IEnumMediaTypes(mut iface: *mut IEnumMediaTypes) -> *mut enum_media_types {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(enum_media_types, IEnumMediaTypes_iface)) as *mut enum_media_types;
}

unsafe extern "system" fn enum_media_types_QueryInterface(iface: *mut IEnumMediaTypes, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumMediaTypes)) != false {
        IEnumMediaTypes_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn enum_media_types_AddRef(iface: *mut IEnumMediaTypes) -> ULONG {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let refcount: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*enum_media_types).refcount))) as ULONG;
    return refcount;
}

unsafe extern "system" fn enum_media_types_Release(iface: *mut IEnumMediaTypes) -> ULONG {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enum_media_types).refcount)) as ULONG;
    if refcount == 0 {
        free(enum_media_types as *mut core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn enum_media_types_Next(iface: *mut IEnumMediaTypes, count: ULONG, mts: *mut *mut AM_MEDIA_TYPE, ret_count: *mut ULONG) -> HRESULT {
    let mut enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    static wfx: WAVEFORMATEX = WAVEFORMATEX {
        wFormatTag: (WAVE_FORMAT_PCM as u16),
        nChannels: 1,
        nSamplesPerSec: 11025,
        nAvgBytesPerSec: 11025 * 2,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    if ret_count.is_null() {
        return E_POINTER;
    }
    if count != 0 && (*enum_media_types).index == 0 {
        let ref mut fresh15 = *mts.offset(0 as isize);
        *fresh15 = CoTaskMemAlloc(core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T) as *mut AM_MEDIA_TYPE;
        memset(*mts.offset(0 as isize) as *mut core::ffi::c_void, 0, core::mem::size_of::<AM_MEDIA_TYPE>() as size_t);
        (**mts.offset(0 as isize)).majortype = MEDIATYPE_Audio;
        (**mts.offset(0 as isize)).subtype = GUID_NULL;
        (**mts.offset(0 as isize)).bFixedSizeSamples = (TRUE as i32);
        (**mts.offset(0 as isize)).bTemporalCompression = (FALSE as i32);
        (**mts.offset(0 as isize)).lSampleSize = 2;
        (**mts.offset(0 as isize)).formattype = FORMAT_WaveFormatEx;
        (**mts.offset(0 as isize)).cbFormat = core::mem::size_of::<WAVEFORMATEX>() as ULONG;
        let ref mut fresh16 = (**mts.offset(0 as isize)).pbFormat;
        *fresh16 = CoTaskMemAlloc(core::mem::size_of::<WAVEFORMATEX>() as SIZE_T) as *mut BYTE;
        memcpy((**mts.offset(0 as isize)).pbFormat as *mut core::ffi::c_void, core::ptr::addr_of!(wfx) as *const core::ffi::c_void, core::mem::size_of::<WAVEFORMATEX>() as size_t);

        (*enum_media_types).index = (*enum_media_types).index.wrapping_add(1);
        *ret_count = 1;
        return if count == 1 { S_OK } else { S_FALSE };
    }
    *ret_count = 0;
    return if count != 0 { S_FALSE } else { S_OK };
}

unsafe extern "system" fn enum_media_types_Skip(iface: *mut IEnumMediaTypes, count: ULONG) -> HRESULT {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);

    (*enum_media_types).index = (*enum_media_types).index.wrapping_add(count as core::ffi::c_uint);
    return S_OK;
}

unsafe extern "system" fn enum_media_types_Reset(iface: *mut IEnumMediaTypes) -> HRESULT {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);

    (*enum_media_types).index = 0;
    return S_OK;
}

unsafe extern "system" fn enum_media_types_Clone(iface: *mut IEnumMediaTypes, out: *mut *mut IEnumMediaTypes) -> HRESULT {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let mut object: *mut enum_media_types = core::ptr::null_mut();

    object = calloc(1 as size_t, core::mem::size_of::<enum_media_types>() as size_t) as *mut enum_media_types;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumMediaTypes_iface.lpVtbl = core::ptr::addr_of!(enum_media_types_vtbl);
    (*object).refcount = 1 as LONG;
    (*object).index = (*enum_media_types).index;

    *out = core::ptr::addr_of_mut!((*object).IEnumMediaTypes_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPin(iface: *mut IPin) -> *mut audio_stream {
    return CONTAINING_RECORD!(iface, audio_stream, IPin_iface);
}

unsafe extern "system" fn audio_sink_QueryInterface(iface: *mut IPin, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IPin(iface);
    return IAMMediaStream_QueryInterface(&raw mut (*stream).IAMMediaStream_iface, iid, out);
}

unsafe extern "system" fn audio_sink_AddRef(iface: *mut IPin) -> ULONG {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn audio_sink_Release(iface: *mut IPin) -> ULONG {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}
unsafe extern "system" fn audio_sink_Connect(
    iface: *mut IPin,
    peer: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    WARN!("iface %p, peer %p, mt %p, unexpected call!\n", iface, peer, mt);
    E_UNEXPECTED
}

unsafe extern "system" fn audio_sink_ReceiveConnection(iface: *mut IPin, peer: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    let mut dir: PIN_DIRECTION = core::mem::zeroed();

    strmbase_dump_media_type(mt);

    if IsEqualGUID!(core::ptr::addr_of!((*mt).majortype), core::ptr::addr_of!(MEDIATYPE_Audio)) == false
            || IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_WaveFormatEx)) == false
            || ((*mt).cbFormat as usize) < core::mem::size_of::<WAVEFORMATEX>()
    {
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    if (*((*mt).pbFormat as *const WAVEFORMATEX)).wFormatTag != WAVE_FORMAT_PCM as WORD
    {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if !(*stream).peer.is_null()
    {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return VFW_E_ALREADY_CONNECTED;
    }

    IPin_QueryDirection(peer, core::ptr::addr_of_mut!(dir));
    if dir != PINDIR_OUTPUT
    {
        WARN!("Rejecting connection from input pin.\n");
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return VFW_E_INVALID_DIRECTION;
    }

    if (*stream).format.wFormatTag != 0
        && memcmp(
            (*mt).pbFormat as *const core::ffi::c_void,
            core::ptr::addr_of!((*stream).format) as *const core::ffi::c_void,
            core::mem::size_of::<WAVEFORMATEX>() as usize,
        ) != 0
    {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return E_INVALIDARG;
    }

    CopyMediaType(core::ptr::addr_of_mut!((*stream).mt), mt);
    (*stream).peer = peer;
    IPin_AddRef((*stream).peer);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn audio_sink_Disconnect(iface: *mut IPin) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IPin(iface);

    // C source has a blank line here where the TRACE statement was stripped.

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return S_FALSE;
    }

    IPin_Release((*stream).peer);
    (*stream).peer = core::ptr::null_mut();
    FreeMediaType(core::ptr::addr_of_mut!((*stream).mt));
    memset(
        core::ptr::addr_of_mut!((*stream).mt) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<AM_MEDIA_TYPE>(),
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn audio_sink_ConnectedTo(iface: *mut IPin, peer: *mut *mut IPin) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if !(*stream).peer.is_null() {
        *peer = (*stream).peer;
        IPin_AddRef(*peer);
        hr = S_OK;
    } else {
        *peer = core::ptr::null_mut();
        hr = VFW_E_NOT_CONNECTED;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return hr;
}

unsafe extern "system" fn audio_sink_ConnectionMediaType(iface: *mut IPin, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    let hr: HRESULT;

    TRACE!("stream %p, mt %p.\n", stream, mt);

    EnterCriticalSection(&raw mut (*stream).cs);

    if !(*stream).peer.is_null() {
        CopyMediaType(mt, &raw mut (*stream).mt);
        hr = S_OK;
    } else {
        memset(
            mt as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<AM_MEDIA_TYPE>(),
        );
        hr = VFW_E_NOT_CONNECTED;
    }

    LeaveCriticalSection(&raw mut (*stream).cs);

    return hr;
}

unsafe extern "system" fn audio_sink_QueryPinInfo(iface: *mut IPin, info: *mut PIN_INFO) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IPin(iface);

    (*info).pFilter = (*stream).filter as *mut IBaseFilter;
    IBaseFilter_AddRef((*info).pFilter);
    (*info).dir = PINDIR_INPUT;
    wcscpy(
        core::ptr::addr_of_mut!((*info).achName) as *mut WCHAR,
        core::ptr::addr_of!(sink_id) as *const WCHAR,
    );

    return S_OK;
}

unsafe extern "system" fn audio_sink_QueryDirection(iface: *mut IPin, dir: *mut PIN_DIRECTION) -> HRESULT {
    WINE_TRACE!("iface %p, dir %p.\n", iface, dir);
    *dir = PINDIR_INPUT;
    return S_OK;
}

unsafe extern "system" fn audio_sink_QueryId(iface: *mut IPin, id: *mut *mut WCHAR) -> HRESULT {
    *id = CoTaskMemAlloc(core::mem::size_of::<[WCHAR; 40]>() as SIZE_T) as *mut WCHAR;
    if (*id).is_null() {
        return E_OUTOFMEMORY;
    }
    wcscpy(*id, core::ptr::addr_of!(sink_id) as *const WCHAR);
    return S_OK;
}
unsafe extern "system" fn audio_sink_QueryAccept(
    iface: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    // TRACE("iface %p, mt %p.\n", iface, mt);
    E_NOTIMPL
}

unsafe extern "system" fn audio_sink_EnumMediaTypes(
    iface: *mut IPin,
    enum_media_types: *mut *mut IEnumMediaTypes,
) -> HRESULT {
    let mut object: *mut enum_media_types = core::ptr::null_mut::<enum_media_types>();

    WINE_TRACE!("iface %p, enum_media_types %p.\n", iface, enum_media_types);

    if enum_media_types.is_null() {
        return E_POINTER;
    }

    object = calloc(
        1 as usize,
        core::mem::size_of::<enum_media_types>() as usize,
    ) as *mut enum_media_types;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumMediaTypes_iface.lpVtbl = core::ptr::addr_of!(enum_media_types_vtbl) as _;
    (*object).refcount = 1 as LONG;
    (*object).index = 0 as u32;

    *enum_media_types = core::ptr::addr_of_mut!((*object).IEnumMediaTypes_iface);
    return S_OK;
}
unsafe extern "system" fn audio_sink_QueryInternalConnections(
    iface: *mut IPin,
    pins: *mut *mut IPin,
    count: *mut ULONG,
) -> HRESULT {
    // TRACE("iface %p, pins %p, count %p.\n", iface, pins, count);
    E_NOTIMPL
}

unsafe extern "system" fn audio_sink_EndOfStream(iface: *mut IPin) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IPin(iface);
    WINE_TRACE!("stream %p.\n", stream);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).eos != 0 || (*stream).flushing != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return E_FAIL;
    }

    (*stream).eos = (TRUE as i32);

    process_updates(stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    /* Calling IMediaStreamFilter::EndOfStream() inside the critical section
     * would invert the locking order, so we must leave it first to avoid
     * the streaming thread deadlocking on the filter's critical section. */
    IMediaStreamFilter_EndOfStream((*stream).filter);

    return S_OK;
}
unsafe extern "system" fn audio_sink_BeginFlush(iface: *mut IPin) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    let mut cancel_eos: BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    cancel_eos = (*stream).eos;

    (*stream).flushing = (TRUE as i32);
    (*stream).eos = (FALSE as i32);
    flush_receive_queue(stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    /* Calling IMediaStreamFilter::Flush() inside the critical section would
     * invert the locking order, so we must leave it first to avoid the
     * application thread deadlocking on the filter's critical section. */
    IMediaStreamFilter_Flush((*stream).filter, cancel_eos);

    return S_OK;
}

unsafe extern "system" fn audio_sink_EndFlush(iface: *mut IPin) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IPin(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    (*stream).flushing = (FALSE as i32);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}
unsafe extern "system" fn audio_sink_NewSegment(
    iface: *mut IPin,
    start: REFERENCE_TIME,
    stop: REFERENCE_TIME,
    rate: f64,
) -> HRESULT {
    let stream: *mut audio_stream = impl_from_IPin(iface);
    WINE_TRACE!("stream %p, start %I64d, stop %I64d, rate %0.16e.\n", stream, start, stop, rate);
    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
    (*stream).segment_start = start;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
    return S_OK;
}

unsafe extern "C" fn impl_from_IMemInputPin(iface: *mut IMemInputPin) -> *mut audio_stream {
    return CONTAINING_RECORD!(iface, audio_stream, IMemInputPin_iface);
}

unsafe extern "system" fn audio_meminput_QueryInterface(iface: *mut IMemInputPin, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IMemInputPin(iface);
    return IAMMediaStream_QueryInterface(&raw mut (*stream).IAMMediaStream_iface, iid, out);
}
unsafe extern "system" fn audio_meminput_AddRef(iface: *mut IMemInputPin) -> ULONG {
    let stream: *mut audio_stream = impl_from_IMemInputPin(iface);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn audio_meminput_Release(iface: *mut IMemInputPin) -> ULONG {
    let stream: *mut audio_stream = impl_from_IMemInputPin(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn audio_meminput_GetAllocator(iface: *mut IMemInputPin, allocator: *mut *mut IMemAllocator) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IMemInputPin(iface);

    if !(*stream).allocator.is_null() {
        *allocator = (*stream).allocator;
        IMemAllocator_AddRef(*allocator);
        return S_OK;
    }

    *allocator = core::ptr::null_mut();
    return VFW_E_NO_ALLOCATOR;
}

unsafe extern "system" fn audio_meminput_NotifyAllocator(iface: *mut IMemInputPin, allocator: *mut IMemAllocator, readonly: BOOL) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IMemInputPin(iface);

    if allocator.is_null() {
        return E_POINTER;
    }

    if !allocator.is_null() {
        IMemAllocator_AddRef(allocator);
    }
    if !(*stream).allocator.is_null() {
        IMemAllocator_Release((*stream).allocator);
    }
    (*stream).allocator = allocator;

    return S_OK;
}
unsafe extern "system" fn audio_meminput_GetAllocatorRequirements(
    iface: *mut IMemInputPin,
    props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    // TRACE("iface %p, props %p.\n", iface, props);
    E_NOTIMPL
}

unsafe extern "system" fn audio_meminput_Receive(iface: *mut IMemInputPin, sample: *mut IMediaSample) -> HRESULT {
    let mut stream: *mut audio_stream = impl_from_IMemInputPin(iface);
    let mut receive: *mut queued_receive;
    let mut start_time: REFERENCE_TIME = 0;
    let mut end_time: REFERENCE_TIME = 0;
    let mut pointer: *mut BYTE = core::mem::zeroed();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).state as ::core::ffi::c_uint == State_Stopped as ::core::ffi::c_int as ::core::ffi::c_uint {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return VFW_E_WRONG_STATE;
    }
    if (*stream).flushing != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return S_FALSE;
    }

    hr = IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(pointer));
    if hr < 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return hr;
    }

    IMediaSample_GetTime(sample, core::ptr::addr_of_mut!(start_time), core::ptr::addr_of_mut!(end_time));

    receive = calloc(1 as size_t, core::mem::size_of::<queued_receive>() as size_t) as *mut queued_receive;
    if receive.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return E_OUTOFMEMORY;
    }

    (*receive).length = IMediaSample_GetActualDataLength(sample) as DWORD;
    (*receive).pointer = pointer;
    (*receive).sample = sample;
    (*receive).start_time = (start_time + (*stream).segment_start) as STREAM_TIME;
    IMediaSample_AddRef((*receive).sample);
    list_add_tail(core::ptr::addr_of_mut!((*stream).receive_queue), core::ptr::addr_of_mut!((*receive).entry));

    process_updates(stream);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}
unsafe extern "system" fn audio_meminput_ReceiveMultiple(
    iface: *mut IMemInputPin,
    samples: *mut *mut IMediaSample,
    count: LONG,
    processed: *mut LONG,
) -> HRESULT {
    // FIXME("iface %p, samples %p, count %lu, processed %p, stub!\n", iface, samples, count, processed);
    E_NOTIMPL
}
unsafe extern "system" fn audio_meminput_ReceiveCanBlock(iface: *mut IMemInputPin) -> HRESULT {
    // TRACE("iface %p.\n", iface);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn audio_stream_create(outer: *mut IUnknown, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut audio_stream = core::ptr::null_mut();

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    object = calloc(1 as size_t, core::mem::size_of::<audio_stream>() as size_t) as *mut audio_stream;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IAMMediaStream_iface.lpVtbl = core::ptr::addr_of!(audio_IAMMediaStream_vtbl) as *const IAMMediaStreamVtbl;
    (*object).IAudioMediaStream_iface.lpVtbl = core::ptr::addr_of!(audio_IAudioMediaStream_vtbl) as *const IAudioMediaStreamVtbl;
    (*object).IMemInputPin_iface.lpVtbl = core::ptr::addr_of!(audio_meminput_vtbl);
    (*object).IPin_iface.lpVtbl = core::ptr::addr_of!(audio_sink_vtbl);
    (*object).ref_ = 1 as LONG;

    InitializeCriticalSection(core::ptr::addr_of_mut!((*object).cs));
    list_init(core::ptr::addr_of_mut!((*object).receive_queue));
    list_init(core::ptr::addr_of_mut!((*object).update_queue));

    *out = core::ptr::addr_of_mut!((*object).IAMMediaStream_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from audiostream.c by vtbl_gen.py
/// audiostream.c:364 `static const IAudioStreamSampleVtbl AudioStreamSample_Vtbl`  (slot order: rust:types_amd64.rs)
pub static AudioStreamSample_Vtbl: IAudioStreamSampleVtbl = IAudioStreamSampleVtbl {
    QueryInterface: Some(audio_sample_QueryInterface),
    AddRef: Some(audio_sample_AddRef),
    Release: Some(audio_sample_Release),
    GetMediaStream: Some(audio_sample_GetMediaStream),
    GetSampleTimes: Some(audio_sample_GetSampleTimes),
    SetSampleTimes: Some(audio_sample_SetSampleTimes),
    Update: Some(audio_sample_Update),
    CompletionStatus: Some(audio_sample_CompletionStatus),
    GetAudioData: Some(audio_sample_GetAudioData),
};

/// audiostream.c:619 `static const IAMMediaStreamVtbl audio_IAMMediaStream_vtbl`  (slot order: rust:types_amd64.rs)
pub static audio_IAMMediaStream_vtbl: IAMMediaStreamVtbl = IAMMediaStreamVtbl {
    QueryInterface: Some(audio_IAMMediaStream_QueryInterface),
    AddRef: Some(audio_IAMMediaStream_AddRef),
    Release: Some(audio_IAMMediaStream_Release),
    GetMultiMediaStream: Some(audio_IAMMediaStream_GetMultiMediaStream),
    GetInformation: Some(audio_IAMMediaStream_GetInformation),
    SetSameFormat: Some(audio_IAMMediaStream_SetSameFormat),
    AllocateSample: Some(audio_IAMMediaStream_AllocateSample),
    CreateSharedSample: Some(audio_IAMMediaStream_CreateSharedSample),
    SendEndOfStream: Some(audio_IAMMediaStream_SendEndOfStream),
    Initialize: Some(audio_IAMMediaStream_Initialize),
    SetState: Some(audio_IAMMediaStream_SetState),
    JoinAMMultiMediaStream: Some(audio_IAMMediaStream_JoinAMMultiMediaStream),
    JoinFilter: Some(audio_IAMMediaStream_JoinFilter),
    JoinFilterGraph: Some(audio_IAMMediaStream_JoinFilterGraph),
};

/// audiostream.c:772 `static const IAudioMediaStreamVtbl audio_IAudioMediaStream_vtbl`  (slot order: rust:types_amd64.rs)
pub static audio_IAudioMediaStream_vtbl: IAudioMediaStreamVtbl = IAudioMediaStreamVtbl {
    QueryInterface: Some(audio_IAudioMediaStream_QueryInterface),
    AddRef: Some(audio_IAudioMediaStream_AddRef),
    Release: Some(audio_IAudioMediaStream_Release),
    GetMultiMediaStream: Some(audio_IAudioMediaStream_GetMultiMediaStream),
    GetInformation: Some(audio_IAudioMediaStream_GetInformation),
    SetSameFormat: Some(audio_IAudioMediaStream_SetSameFormat),
    AllocateSample: Some(audio_IAudioMediaStream_AllocateSample),
    CreateSharedSample: Some(audio_IAudioMediaStream_CreateSharedSample),
    SendEndOfStream: Some(audio_IAudioMediaStream_SendEndOfStream),
    GetFormat: Some(audio_IAudioMediaStream_GetFormat),
    SetFormat: Some(audio_IAudioMediaStream_SetFormat),
    CreateSample: Some(audio_IAudioMediaStream_CreateSample),
};

/// audiostream.c:917 `static const IEnumMediaTypesVtbl enum_media_types_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_media_types_vtbl: IEnumMediaTypesVtbl = IEnumMediaTypesVtbl {
    QueryInterface: Some(enum_media_types_QueryInterface),
    AddRef: Some(enum_media_types_AddRef),
    Release: Some(enum_media_types_Release),
    Next: Some(enum_media_types_Next),
    Skip: Some(enum_media_types_Skip),
    Reset: Some(enum_media_types_Reset),
    Clone: Some(enum_media_types_Clone),
};

/// audiostream.c:1224 `static const IPinVtbl audio_sink_vtbl`  (slot order: rust:types_amd64.rs)
pub static audio_sink_vtbl: IPinVtbl = IPinVtbl {
    QueryInterface: Some(audio_sink_QueryInterface),
    AddRef: Some(audio_sink_AddRef),
    Release: Some(audio_sink_Release),
    Connect: Some(audio_sink_Connect),
    ReceiveConnection: Some(audio_sink_ReceiveConnection),
    Disconnect: Some(audio_sink_Disconnect),
    ConnectedTo: Some(audio_sink_ConnectedTo),
    ConnectionMediaType: Some(audio_sink_ConnectionMediaType),
    QueryPinInfo: Some(audio_sink_QueryPinInfo),
    QueryDirection: Some(audio_sink_QueryDirection),
    QueryId: Some(audio_sink_QueryId),
    QueryAccept: Some(audio_sink_QueryAccept),
    EnumMediaTypes: Some(audio_sink_EnumMediaTypes),
    QueryInternalConnections: Some(audio_sink_QueryInternalConnections),
    EndOfStream: Some(audio_sink_EndOfStream),
    BeginFlush: Some(audio_sink_BeginFlush),
    EndFlush: Some(audio_sink_EndFlush),
    NewSegment: Some(audio_sink_NewSegment),
};

/// audiostream.c:1376 `static const IMemInputPinVtbl audio_meminput_vtbl`  (slot order: rust:types_amd64.rs)
pub static audio_meminput_vtbl: IMemInputPinVtbl = IMemInputPinVtbl {
    QueryInterface: Some(audio_meminput_QueryInterface),
    AddRef: Some(audio_meminput_AddRef),
    Release: Some(audio_meminput_Release),
    GetAllocator: Some(audio_meminput_GetAllocator),
    NotifyAllocator: Some(audio_meminput_NotifyAllocator),
    GetAllocatorRequirements: Some(audio_meminput_GetAllocatorRequirements),
    Receive: Some(audio_meminput_Receive),
    ReceiveMultiple: Some(audio_meminput_ReceiveMultiple),
    ReceiveCanBlock: Some(audio_meminput_ReceiveCanBlock),
};
