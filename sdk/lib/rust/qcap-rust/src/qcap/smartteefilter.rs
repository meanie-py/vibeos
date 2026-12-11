// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_15D0AD0B06C7: [u16; 8] = [0x0043u16, 0x0061, 0x0070, 0x0074, 0x0075, 0x0072, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_672398BDC9EA: [u16; 6] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_C499E6731899: [u16; 8] = [0x0050u16, 0x0072, 0x0065, 0x0076, 0x0069, 0x0065, 0x0077, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            smart_tee_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(smart_tee_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> ()),
        filter_query_interface: None,
        filter_init_stream: None,
        filter_start_stream: None,
        filter_stop_stream: None,
        filter_cleanup_stream: None,
        filter_wait_state: Some(smart_tee_wait_state),
    }
};

static mut sink_ops: strmbase_sink_ops = unsafe {
    strmbase_sink_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(sink_query_accept),
            pin_get_media_type: Some(sink_get_media_type),
            pin_query_interface: Some(sink_query_interface),
        },
        pfnReceive: Some(
            SmartTeeFilterInput_Receive,
        ),
        sink_connect: None,
        sink_disconnect: None,
        sink_eos: None,
        sink_begin_flush: None,
        sink_end_flush: None,
        sink_new_segment: None,
    }
};

static mut capture_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(capture_query_accept),
            pin_get_media_type: Some(source_get_media_type),
            pin_query_interface: None,
        },
        pfnAttemptConnection: Some(BaseOutputPinImpl_AttemptConnection),
        pfnDecideBufferSize: None,
        pfnDecideAllocator: Some(
            SmartTeeFilterCapture_DecideAllocator,
        ),
        source_disconnect: None,
    }
};

static mut preview_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(preview_query_accept),
            pin_get_media_type: Some(source_get_media_type),
            pin_query_interface: None,
        },
        pfnAttemptConnection: Some(BaseOutputPinImpl_AttemptConnection),
        pfnDecideBufferSize: None,
        pfnDecideAllocator: Some(
            SmartTeeFilterPreview_DecideAllocator,
        ),
        source_disconnect: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug-channel macro, expanded by the WINE_* diagnostics layer (ERR!/WARN!/DPRINT1!), not emitted as a declaration here.

#[repr(C)]
pub struct SmartTeeFilter {
    pub filter: strmbase_filter,
    pub sink: strmbase_sink,
    pub capture: strmbase_source,
    pub preview: strmbase_source,
}

pub type PSmartTeeFilter = *mut SmartTeeFilter;

unsafe extern "C" fn impl_from_strmbase_filter(filter: *mut strmbase_filter) -> *mut SmartTeeFilter {
    return (filter as usize).wrapping_sub(core::mem::offset_of!(SmartTeeFilter, filter)) as *mut SmartTeeFilter;
}

unsafe extern "C" fn impl_from_strmbase_pin(pin: *mut strmbase_pin) -> *mut SmartTeeFilter {
    return impl_from_strmbase_filter((*pin).filter as *mut strmbase_filter);
}

unsafe extern "C" fn smart_tee_get_pin(iface: *mut strmbase_filter, index: u32) -> *mut strmbase_pin {
    let filter: *mut SmartTeeFilter = impl_from_strmbase_filter(iface);

    if index == 0 {
        return core::ptr::addr_of_mut!((*filter).sink.pin);
    } else if index == 1 {
        return core::ptr::addr_of_mut!((*filter).capture.pin);
    } else if index == 2 {
        return core::ptr::addr_of_mut!((*filter).preview.pin);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn smart_tee_destroy(iface: *mut strmbase_filter) {
    let filter: *mut SmartTeeFilter = impl_from_strmbase_filter(iface);

    strmbase_sink_cleanup(core::ptr::addr_of_mut!((*filter).sink));
    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).capture));
    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).preview));
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn smart_tee_wait_state(iface: *mut strmbase_filter, timeout: DWORD) -> HRESULT {
    return if (*iface).state as i32 == 1 /* State_Paused */ {
        VFW_S_CANT_CUE
    } else {
        S_OK
    };
}

unsafe extern "C" fn sink_query_accept(base: *mut strmbase_pin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let This: *mut SmartTeeFilter = impl_from_strmbase_pin(base);
    let _ = This;
    if pmt.is_null() {
        return VFW_E_TYPE_NOT_ACCEPTED;
    }
    return S_OK;
}

unsafe extern "C" fn sink_get_media_type(
    mut base: *mut strmbase_pin,
    mut iPosition: ::core::ffi::c_uint,
    mut amt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let mut This: *mut SmartTeeFilter = impl_from_strmbase_pin(base);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%d, %p)\n", This, iPosition, amt);
    if iPosition != 0 {
        return S_FALSE;
    }
    EnterCriticalSection(&raw mut (*This).filter.filter_cs);
    if !(*This).sink.pin.peer.is_null() {
        CopyMediaType(amt, &raw mut (*This).sink.pin.mt);
        hr = S_OK;
    } else {
        hr = S_FALSE;
    }
    LeaveCriticalSection(&raw mut (*This).filter.filter_cs);
    return hr;
}

unsafe extern "C" fn sink_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut SmartTeeFilter = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*filter).sink.IMemInputPin_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn copy_sample(
    inputSample: *mut IMediaSample,
    allocator: *mut IMemAllocator,
    pOutputSample: *mut *mut IMediaSample,
) -> HRESULT {
    let mut startTime: REFERENCE_TIME = 0;
    let mut endTime: REFERENCE_TIME = 0;
    let mut haveStartTime: BOOL = (TRUE) as BOOL;
    let mut haveEndTime: BOOL = (TRUE) as BOOL;
    let mut outputSample: *mut IMediaSample = core::ptr::null_mut();
    let mut ptrIn: *mut BYTE = core::ptr::null_mut();
    let mut ptrOut: *mut BYTE = core::ptr::null_mut();
    let mut mediaType: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    'end: {
        hr = IMediaSample_GetTime(inputSample, core::ptr::addr_of_mut!(startTime), core::ptr::addr_of_mut!(endTime));
        if hr == S_OK {
        } else if hr == VFW_S_NO_STOP_TIME {
            haveEndTime = (FALSE) as BOOL;
        } else if hr == VFW_E_SAMPLE_TIME_NOT_SET {
            haveEndTime = (FALSE) as BOOL;
            haveStartTime = haveEndTime;
        } else {
            break 'end;
        }

        hr = IMemAllocator_GetBuffer(
            allocator,
            core::ptr::addr_of_mut!(outputSample),
            if haveStartTime != 0 { core::ptr::addr_of_mut!(startTime) } else { core::ptr::null_mut::<REFERENCE_TIME>() },
            if haveEndTime != 0 { core::ptr::addr_of_mut!(endTime) } else { core::ptr::null_mut::<REFERENCE_TIME>() },
            0,
        );
        if hr < 0 {
            break 'end;
        }
        if IMediaSample_GetSize(outputSample) < IMediaSample_GetActualDataLength(inputSample) {
            ERR!("insufficient space in sample\n");
            hr = VFW_E_BUFFER_OVERFLOW;
            break 'end;
        }

        hr = IMediaSample_SetTime(
            outputSample,
            if haveStartTime != 0 { core::ptr::addr_of_mut!(startTime) } else { core::ptr::null_mut::<REFERENCE_TIME>() },
            if haveEndTime != 0 { core::ptr::addr_of_mut!(endTime) } else { core::ptr::null_mut::<REFERENCE_TIME>() },
        );
        if hr < 0 {
            break 'end;
        }

        hr = IMediaSample_GetPointer(inputSample, core::ptr::addr_of_mut!(ptrIn));
        if hr < 0 {
            break 'end;
        }
        hr = IMediaSample_GetPointer(outputSample, core::ptr::addr_of_mut!(ptrOut));
        if hr < 0 {
            break 'end;
        }
        memcpy(
            ptrOut as *mut core::ffi::c_void,
            ptrIn as *const core::ffi::c_void,
            IMediaSample_GetActualDataLength(inputSample) as usize,
        );
        IMediaSample_SetActualDataLength(outputSample, IMediaSample_GetActualDataLength(inputSample));

        hr = IMediaSample_SetDiscontinuity(
            outputSample,
            (IMediaSample_IsDiscontinuity(inputSample) == S_OK) as BOOL,
        );
        if hr < 0 {
            break 'end;
        }

        haveEndTime = (TRUE) as BOOL;
        haveStartTime = haveEndTime;
        hr = IMediaSample_GetMediaTime(inputSample, core::ptr::addr_of_mut!(startTime), core::ptr::addr_of_mut!(endTime));
        if hr == S_OK {
        } else if hr == VFW_S_NO_STOP_TIME {
            haveEndTime = (FALSE) as BOOL;
        } else if hr == VFW_E_MEDIA_TIME_NOT_SET {
            haveEndTime = (FALSE) as BOOL;
            haveStartTime = haveEndTime;
        } else {
            break 'end;
        }
        hr = IMediaSample_SetMediaTime(
            outputSample,
            if haveStartTime != 0 { core::ptr::addr_of_mut!(startTime) } else { core::ptr::null_mut::<REFERENCE_TIME>() },
            if haveEndTime != 0 { core::ptr::addr_of_mut!(endTime) } else { core::ptr::null_mut::<REFERENCE_TIME>() },
        );
        if hr < 0 {
            break 'end;
        }

        hr = IMediaSample_GetMediaType(inputSample, core::ptr::addr_of_mut!(mediaType));
        if hr < 0 {
            break 'end;
        }
        if hr == S_OK {
            hr = IMediaSample_SetMediaType(outputSample, mediaType);
            if hr < 0 {
                break 'end;
            }
        }

        hr = IMediaSample_SetPreroll(
            outputSample,
            (IMediaSample_IsPreroll(inputSample) == S_OK) as BOOL,
        );
        if hr < 0 {
            break 'end;
        }

        hr = IMediaSample_SetSyncPoint(
            outputSample,
            (IMediaSample_IsSyncPoint(inputSample) == S_OK) as BOOL,
        );
        if hr < 0 {
            break 'end;
        }
    }

    if !mediaType.is_null() {
        DeleteMediaType(mediaType);
    }
    if hr < 0 && !outputSample.is_null() {
        IMediaSample_Release(outputSample);
        outputSample = core::ptr::null_mut();
    }
    *pOutputSample = outputSample;
    return hr;
}

unsafe extern "system" fn SmartTeeFilterInput_Receive(
    base: *mut strmbase_sink,
    inputSample: *mut IMediaSample,
) -> HRESULT {
    let mut This: *mut SmartTeeFilter = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*base).pin));
    let mut captureSample: *mut IMediaSample = core::ptr::null_mut();
    let mut previewSample: *mut IMediaSample = core::ptr::null_mut();
    let mut hrCapture: HRESULT = VFW_E_NOT_CONNECTED;
    let mut hrPreview: HRESULT = VFW_E_NOT_CONNECTED;
    WINE_TRACE!("(%p)->(%p)\n", This, inputSample);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    if !(*This).capture.pin.peer.is_null() {
        hrCapture = copy_sample(
            inputSample,
            (*This).capture.pAllocator,
            core::ptr::addr_of_mut!(captureSample),
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    if (hrCapture >= 0) && !(*This).capture.pMemInputPin.is_null() {
        hrCapture = IMemInputPin_Receive((*This).capture.pMemInputPin, captureSample);
    }
    if !captureSample.is_null() {
        IMediaSample_Release(captureSample);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    if !(*This).preview.pin.peer.is_null() {
        hrPreview = copy_sample(
            inputSample,
            (*This).preview.pAllocator,
            core::ptr::addr_of_mut!(previewSample),
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    /* No timestamps on preview stream: */
    if hrPreview >= 0 {
        hrPreview = IMediaSample_SetTime(
            previewSample,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }
    if (hrPreview >= 0) && !(*This).preview.pMemInputPin.is_null() {
        hrPreview = IMemInputPin_Receive((*This).preview.pMemInputPin, previewSample);
    }
    if !previewSample.is_null() {
        IMediaSample_Release(previewSample);
    }

    /* FIXME: how to merge the HRESULTs from the 2 pins? */
    if hrCapture >= 0 {
        return hrCapture;
    } else {
        return hrPreview;
    }
}

unsafe extern "C" fn capture_query_accept(
    base: *mut strmbase_pin,
    amt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    // FIXME("(%p) stub\n", base);
    S_OK
}

unsafe extern "C" fn source_get_media_type(iface: *mut strmbase_pin, index: ::core::ffi::c_uint, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut SmartTeeFilter = impl_from_strmbase_pin(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));

    if (*filter).sink.pin.peer.is_null() {
        hr = VFW_E_NOT_CONNECTED;
    } else if index == 0 {
        CopyMediaType(mt, core::ptr::addr_of_mut!((*filter).sink.pin.mt));
    } else {
        hr = VFW_S_NO_MORE_ITEMS;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));
    return hr;
}

unsafe extern "system" fn SmartTeeFilterCapture_DecideAllocator(
    base: *mut strmbase_source,
    pPin: *mut IMemInputPin,
    pAlloc: *mut *mut IMemAllocator,
) -> HRESULT {
    let This: *mut SmartTeeFilter = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*base).pin));
    WINE_TRACE!("(%p, %p, %p)\n", This, pPin, pAlloc);
    *pAlloc = (*This).sink.pAllocator;
    IMemAllocator_AddRef((*This).sink.pAllocator);
    return IMemInputPin_NotifyAllocator(pPin, (*This).sink.pAllocator, (TRUE) as BOOL);
}

unsafe extern "C" fn preview_query_accept(
    base: *mut strmbase_pin,
    amt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    // FIXME("(%p) stub\n", base);
    S_OK
}

unsafe extern "system" fn SmartTeeFilterPreview_DecideAllocator(base: *mut strmbase_source, pPin: *mut IMemInputPin, pAlloc: *mut *mut IMemAllocator) -> HRESULT {
    let mut This: *mut SmartTeeFilter = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*base).pin));
    TRACE!("(%p, %p, %p)\n", This, pPin, pAlloc);
    *pAlloc = (*This).sink.pAllocator;
    IMemAllocator_AddRef((*This).sink.pAllocator);
    return IMemInputPin_NotifyAllocator(pPin, (*This).sink.pAllocator, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn smart_tee_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut SmartTeeFilter = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, core::mem::size_of::<SmartTeeFilter>()) as *mut SmartTeeFilter;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        core::ptr::addr_of_mut!((*object).filter),
        outer,
        core::ptr::addr_of!(CLSID_SmartTee),
        core::ptr::addr_of!(filter_ops),
    );
    strmbase_sink_init(
        core::ptr::addr_of_mut!((*object).sink),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_672398BDC9EA.as_ptr(),
        core::ptr::addr_of!(sink_ops),
        core::ptr::null_mut(),
    );
    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_MemoryAllocator),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IMemAllocator),
        core::ptr::addr_of_mut!((*object).sink.pAllocator) as *mut *mut core::ffi::c_void,
    );
    if (hr < 0) {
        strmbase_filter_cleanup(core::ptr::addr_of_mut!((*object).filter));
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    strmbase_source_init(
        core::ptr::addr_of_mut!((*object).capture),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_15D0AD0B06C7.as_ptr(),
        core::ptr::addr_of!(capture_ops),
    );
    strmbase_source_init(
        core::ptr::addr_of_mut!((*object).preview),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_C499E6731899.as_ptr(),
        core::ptr::addr_of!(preview_ops),
    );

    WINE_TRACE!("Created smart tee %p.\n", object);

    *out = core::ptr::addr_of_mut!((*object).filter.IUnknown_inner);
    return S_OK;
}
