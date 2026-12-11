// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_12B02B885586: [u16; 7] = [0x004Fu16, 0x0075, 0x0074, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_13A789B18D31: [u16; 4] = [0x004Fu16, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_1B2EE0077E5A: [u16; 3] = [0x0049u16, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_672398BDC9EA: [u16; 6] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            sample_grabber_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            sample_grabber_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(
            sample_grabber_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        filter_init_stream: None,
        filter_start_stream: None,
        filter_stop_stream: None,
        filter_cleanup_stream: None,
        filter_wait_state: None,
    }
};

static mut sink_ops: strmbase_sink_ops = unsafe {
    strmbase_sink_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(
                sample_grabber_sink_query_accept
                    as unsafe extern "C" fn(*mut strmbase_pin, *const AM_MEDIA_TYPE) -> HRESULT,
            ),
            pin_get_media_type: Some(
                sample_grabber_sink_get_media_type
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        ::core::ffi::c_uint,
                        *mut AM_MEDIA_TYPE,
                    ) -> HRESULT,
            ),
            pin_query_interface: Some(
                sample_grabber_sink_query_interface
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        pfnReceive: None,
        sink_connect: None,
        sink_disconnect: None,
        sink_eos: None,
        sink_begin_flush: None,
        sink_end_flush: None,
        sink_new_segment: None,
    }
};

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(
                sample_grabber_source_query_accept
                    as unsafe extern "C" fn(*mut strmbase_pin, *const AM_MEDIA_TYPE) -> HRESULT,
            ),
            pin_get_media_type: Some(
                sample_grabber_source_get_media_type
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        ::core::ffi::c_uint,
                        *mut AM_MEDIA_TYPE,
                    ) -> HRESULT,
            ),
            pin_query_interface: Some(
                sample_grabber_source_query_interface
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        pfnAttemptConnection: Some(
            BaseOutputPinImpl_AttemptConnection,
        ),
        pfnDecideBufferSize: None,
        pfnDecideAllocator: Some(
            sample_grabber_source_DecideAllocator,
        ),
        source_disconnect: None,
    }
};

// #define COBJMACROS (no Rust equivalent; COM method calls are written out directly)
// WINE_DEFAULT_DEBUG_CHANNEL(quartz);

#[repr(C)]
pub struct sample_grabber {
    pub filter: strmbase_filter,
    pub ISampleGrabber_iface: ISampleGrabber,

    pub source: strmbase_source,
    pub passthrough: strmbase_passthrough,

    pub sink: strmbase_sink,
    pub filter_mt: AM_MEDIA_TYPE,
    pub IMemInputPin_iface: IMemInputPin,
    pub allocator: *mut IMemAllocator,

    pub grabberIface: *mut ISampleGrabberCB,
    pub grabberMethod: LONG,
    pub oneShot: LONG,
    pub bufferLen: LONG,
    pub bufferData: *mut core::ffi::c_void,
}

pub type Psample_grabber = *mut sample_grabber;

pub const OneShot_None: i32 = 0;
pub const OneShot_Wait: i32 = 1;
pub const OneShot_Past: i32 = 2;


unsafe extern "C" fn impl_from_strmbase_filter(iface: *mut strmbase_filter) -> *mut sample_grabber {
    return CONTAINING_RECORD!(iface, sample_grabber, filter);
}

unsafe extern "C" fn impl_from_ISampleGrabber(iface: *mut ISampleGrabber) -> *mut sample_grabber {
    return CONTAINING_RECORD!(iface, sample_grabber, ISampleGrabber_iface);
}

unsafe extern "C" fn impl_from_IMemInputPin(iface: *mut IMemInputPin) -> *mut sample_grabber {
    return CONTAINING_RECORD!(iface, sample_grabber, IMemInputPin_iface);
}

unsafe extern "C" fn SampleGrabber_cleanup(This: *mut sample_grabber) {
    if !(*This).allocator.is_null() {
        IMemAllocator_Release((*This).allocator);
    }
    if !(*This).grabberIface.is_null() {
        ISampleGrabberCB_Release((*This).grabberIface);
    }
    FreeMediaType(core::ptr::addr_of_mut!((*This).filter_mt));
    CoTaskMemFree((*This).bufferData);
}

unsafe extern "C" fn sample_grabber_get_pin(
    iface: *mut strmbase_filter,
    index: ::core::ffi::c_uint,
) -> *mut strmbase_pin {
    let filter: *mut sample_grabber = impl_from_strmbase_filter(iface);

    if index == 0 {
        return core::ptr::addr_of_mut!((*filter).sink.pin);
    } else if index == 1 {
        return core::ptr::addr_of_mut!((*filter).source.pin);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn sample_grabber_destroy(iface: *mut strmbase_filter) {
    let filter: *mut sample_grabber = impl_from_strmbase_filter(iface);

    SampleGrabber_cleanup(filter);
    strmbase_sink_cleanup(core::ptr::addr_of_mut!((*filter).sink));
    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).source));
    strmbase_passthrough_cleanup(core::ptr::addr_of_mut!((*filter).passthrough));
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn sample_grabber_query_interface(iface: *mut strmbase_filter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ISampleGrabber)) != false {
        *out = core::ptr::addr_of_mut!((*filter).ISampleGrabber_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn SampleGrabber_callback(This: *mut sample_grabber, sample: *mut IMediaSample) {
    let mut time: f64 = 0.0;
    let mut tStart: REFERENCE_TIME = 0;
    let mut tEnd: REFERENCE_TIME = 0;
    if (*This).bufferLen >= 0 {
        let mut data: *mut BYTE = 0 as *mut BYTE;
        let mut size: LONG = IMediaSample_GetActualDataLength(sample);
        if size >= 0
            && (IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data)) >= 0)
        {
            if data.is_null() {
                size = 0;
            }
            EnterCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
            if (*This).bufferLen != size {
                CoTaskMemFree((*This).bufferData);
                (*This).bufferData = if size != 0 {
                    CoTaskMemAlloc(size as SIZE_T) as *mut core::ffi::c_void
                } else {
                    core::ptr::null_mut()
                };
                (*This).bufferLen = size;
            }
            if size != 0 {
                CopyMemory!((*This).bufferData, data as *const core::ffi::c_void, size as SIZE_T);
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
        }
    }
    if (*This).grabberIface.is_null() {
        return;
    }
    if IMediaSample_GetTime(sample, core::ptr::addr_of_mut!(tStart), core::ptr::addr_of_mut!(tEnd))
        >= 0
    {
        time = 1e-7 * (tStart as f64);
    }
    match (*This).grabberMethod {
        0 => {
            let mut ref_0: ULONG = IMediaSample_AddRef(sample);
            ISampleGrabberCB_SampleCB((*This).grabberIface, time, sample);
            ref_0 = IMediaSample_Release(sample)
                .wrapping_add(1)
                .wrapping_sub(ref_0);
            if ref_0 != 0 {
                ERR!("(%p) Callback referenced sample %p by %lu\n", This, sample, ref_0);
            }
        }
        1 => {
            let mut data: *mut BYTE = 0 as *mut BYTE;
            let mut size: LONG = IMediaSample_GetActualDataLength(sample);
            if size != 0
                && (IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data)) >= 0)
                && !data.is_null()
            {
                ISampleGrabberCB_BufferCB((*This).grabberIface, time, data, size);
            }
        }
        -1 => {}
        _ => {
            FIXME!("Unknown method %ld.\n", (*This).grabberMethod);
            // do not bother us again
            (*This).grabberMethod = -1;
        }
    }
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_QueryInterface(iface: *mut ISampleGrabber, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_ISampleGrabber(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_AddRef(iface: *mut ISampleGrabber) -> ULONG {
    let mut filter: *mut sample_grabber = impl_from_ISampleGrabber(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_Release(iface: *mut ISampleGrabber) -> ULONG {
    let filter: *mut sample_grabber = impl_from_ISampleGrabber(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}
unsafe extern "system" fn SampleGrabber_ISampleGrabber_SetOneShot(mut iface: *mut ISampleGrabber, mut oneShot: BOOL) -> HRESULT {
    let mut This: *mut sample_grabber = impl_from_ISampleGrabber(iface);
    TRACE!("(%p)->(%u)\n", This, oneShot);
    (*This).oneShot = (if oneShot != 0 {
        OneShot_Wait as core::ffi::c_int
    } else {
        OneShot_None as core::ffi::c_int
    }) as LONG;
    return S_OK;
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_SetMediaType(iface: *mut ISampleGrabber, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_ISampleGrabber(iface);

    TRACE!("filter %p, mt %p.\n", filter, mt);
    strmbase_dump_media_type(mt);

    if mt.is_null() {
        return E_POINTER;
    }

    FreeMediaType(core::ptr::addr_of_mut!((*filter).filter_mt));
    CopyMediaType(core::ptr::addr_of_mut!((*filter).filter_mt), mt);
    return S_OK;
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_GetConnectedMediaType(iface: *mut ISampleGrabber, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_ISampleGrabber(iface);

    WINE_TRACE!("filter %p, mt %p.\n", filter, mt);

    if mt.is_null() {
        return E_POINTER;
    }

    if (*filter).sink.pin.peer.is_null() {
        return VFW_E_NOT_CONNECTED;
    }

    CopyMediaType(mt, core::ptr::addr_of_mut!((*filter).sink.pin.mt));
    return S_OK;
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_SetBufferSamples(iface: *mut ISampleGrabber, bufferEm: BOOL) -> HRESULT {
    let mut This: *mut sample_grabber = impl_from_ISampleGrabber(iface);
    TRACE!("(%p)->(%u)\n", This, bufferEm);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    if bufferEm != 0 {
        if (*This).bufferLen < 0 {
            (*This).bufferLen = 0;
        }
    } else {
        (*This).bufferLen = -1;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_GetCurrentBuffer(iface: *mut ISampleGrabber, bufSize: *mut LONG, buffer: *mut LONG) -> HRESULT {
    let This: *mut sample_grabber = impl_from_ISampleGrabber(iface);
    let mut ret: HRESULT = S_OK;
    TRACE!("(%p)->(%p, %p)\n", This, bufSize, buffer);
    if bufSize.is_null() {
        return E_POINTER;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    if (*This).sink.pin.peer.is_null() {
        ret = VFW_E_NOT_CONNECTED;
    } else if (*This).bufferLen < 0 {
        ret = E_INVALIDARG;
    } else if (*This).bufferLen == 0 {
        ret = VFW_E_WRONG_STATE;
    } else {
        if !buffer.is_null() {
            if *bufSize >= (*This).bufferLen {
                CopyMemory!(buffer, (*This).bufferData, (*This).bufferLen);
            } else {
                ret = E_OUTOFMEMORY;
            }
        }
        *bufSize = (*This).bufferLen;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).filter.filter_cs));
    return ret;
}
unsafe extern "system" fn SampleGrabber_ISampleGrabber_GetCurrentSample(iface: *mut ISampleGrabber, sample: *mut *mut IMediaSample) -> HRESULT {
    WARN!("(%p): not implemented\n", sample);
    E_NOTIMPL
}

unsafe extern "system" fn SampleGrabber_ISampleGrabber_SetCallback(iface: *mut ISampleGrabber, cb: *mut ISampleGrabberCB, whichMethod: LONG) -> HRESULT {
    let This: *mut sample_grabber = impl_from_ISampleGrabber(iface);

    TRACE!("filter %p, callback %p, method %ld.\n", This, cb, whichMethod);

    if !(*This).grabberIface.is_null() {
        ISampleGrabberCB_Release((*This).grabberIface);
    }
    (*This).grabberIface = cb;
    (*This).grabberMethod = whichMethod;
    if !cb.is_null() {
        ISampleGrabberCB_AddRef(cb);
    }
    return S_OK;
}

unsafe extern "system" fn SampleGrabber_IMemInputPin_QueryInterface(iface: *mut IMemInputPin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_IMemInputPin(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).sink.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn SampleGrabber_IMemInputPin_AddRef(iface: *mut IMemInputPin) -> ULONG {
    let filter: *mut sample_grabber = impl_from_IMemInputPin(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).sink.pin.IPin_iface));
}

unsafe extern "system" fn SampleGrabber_IMemInputPin_Release(iface: *mut IMemInputPin) -> ULONG {
    let filter: *mut sample_grabber = impl_from_IMemInputPin(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).sink.pin.IPin_iface));
}

unsafe extern "system" fn SampleGrabber_IMemInputPin_GetAllocator(iface: *mut IMemInputPin, allocator: *mut *mut IMemAllocator) -> HRESULT {
    let This: *mut sample_grabber = impl_from_IMemInputPin(iface);
    if allocator.is_null() {
        return E_POINTER;
    }
    *allocator = (*This).allocator;
    if (*allocator).is_null() {
        return VFW_E_NO_ALLOCATOR;
    }
    IMemAllocator_AddRef(*allocator);
    return S_OK;
}
unsafe extern "system" fn SampleGrabber_IMemInputPin_NotifyAllocator(mut iface: *mut IMemInputPin, mut allocator: *mut IMemAllocator, mut readOnly: BOOL) -> HRESULT {
    let mut This: *mut sample_grabber = impl_from_IMemInputPin(iface);
    WINE_TRACE!("(%p)->(%p, %u) allocator = %p\n", This, allocator, readOnly, (*This).allocator);
    if (*This).allocator == allocator {
        return S_OK;
    }
    if !(*This).allocator.is_null() {
        IMemAllocator_Release((*This).allocator);
    }
    (*This).allocator = allocator;
    if !allocator.is_null() {
        IMemAllocator_AddRef(allocator);
    }
    return S_OK;
}

unsafe extern "system" fn SampleGrabber_IMemInputPin_GetAllocatorRequirements(iface: *mut IMemInputPin, props: *mut ALLOCATOR_PROPERTIES) -> HRESULT {
    let mut This: *mut sample_grabber = impl_from_IMemInputPin(iface);
    if props.is_null() {
        return E_POINTER;
    }
    return if !(*This).source.pMemInputPin.is_null() {
        IMemInputPin_GetAllocatorRequirements((*This).source.pMemInputPin, props)
    } else {
        E_NOTIMPL
    };
}
unsafe extern "system" fn SampleGrabber_IMemInputPin_Receive(iface: *mut IMemInputPin, sample: *mut IMediaSample) -> HRESULT {
    let This: *mut sample_grabber = impl_from_IMemInputPin(iface);
    let mut hr: HRESULT;

    TRACE!(
        "(%p)->(%p) output = %p, grabber = %p\n",
        This,
        sample,
        (*This).source.pMemInputPin,
        (*This).grabberIface
    );

    if sample.is_null() {
        return E_POINTER;
    }
    if (*This).oneShot == OneShot_Past as ::core::ffi::c_int as LONG {
        return S_FALSE;
    }
    SampleGrabber_callback(This, sample);
    hr = if !(*This).source.pMemInputPin.is_null() {
        IMemInputPin_Receive((*This).source.pMemInputPin, sample)
    } else {
        S_OK
    };
    if (*This).oneShot == OneShot_Wait as ::core::ffi::c_int as LONG {
        (*This).oneShot = OneShot_Past as ::core::ffi::c_int as LONG;
        hr = S_FALSE;
        if !(*This).source.pin.peer.is_null() {
            IPin_EndOfStream((*This).source.pin.peer);
        }
    }
    return hr;
}
unsafe extern "system" fn SampleGrabber_IMemInputPin_ReceiveMultiple(iface: *mut IMemInputPin, samples: *mut *mut IMediaSample, nSamples: LONG, nProcessed: *mut LONG) -> HRESULT {
    let This: *mut sample_grabber = impl_from_IMemInputPin(iface);
    let mut idx: LONG;

    TRACE!(
        "filter %p, samples %p, count %lu, ret_count %p.\n",
        This,
        samples,
        nSamples,
        nProcessed
    );

    if samples.is_null() || nProcessed.is_null() {
        return E_POINTER;
    }
    if ((*This).filter.state as u32 != State_Running as u32)
        || ((*This).oneShot == OneShot_Past as LONG)
    {
        return S_FALSE;
    }
    idx = 0 as LONG;
    while idx < nSamples {
        SampleGrabber_callback(This, *samples.offset(idx as isize));
        idx += 1;
    }
    return if !(*This).source.pMemInputPin.is_null() {
        IMemInputPin_ReceiveMultiple((*This).source.pMemInputPin, samples, nSamples, nProcessed)
    } else {
        S_OK
    };
}

unsafe extern "system" fn SampleGrabber_IMemInputPin_ReceiveCanBlock(iface: *mut IMemInputPin) -> HRESULT {
    let This: *mut sample_grabber = impl_from_IMemInputPin(iface);
    return if !(*This).source.pMemInputPin.is_null() {
        IMemInputPin_ReceiveCanBlock((*This).source.pMemInputPin)
    } else {
        S_OK
    };
}

unsafe extern "C" fn impl_from_sink_pin(iface: *mut strmbase_pin) -> *mut sample_grabber {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(sample_grabber, sink.pin)) as *mut sample_grabber;
}

unsafe extern "C" fn sample_grabber_sink_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_sink_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IMemInputPin_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn check_filter_mt(filter: *mut sample_grabber, mt: *const AM_MEDIA_TYPE) -> BOOL {
    if IsEqualGUID!(
        core::ptr::addr_of_mut!((*filter).filter_mt.majortype) as *const GUID,
        core::ptr::addr_of!(GUID_NULL),
    ) != false
    {
        return (TRUE) as BOOL;
    }
    if IsEqualGUID!(
        core::ptr::addr_of_mut!((*filter).filter_mt.majortype) as *const GUID,
        core::ptr::addr_of!((*mt).majortype),
    ) == false
    {
        return (FALSE) as BOOL;
    }

    if IsEqualGUID!(
        core::ptr::addr_of_mut!((*filter).filter_mt.subtype) as *const GUID,
        core::ptr::addr_of!(GUID_NULL),
    ) != false
    {
        return (TRUE) as BOOL;
    }
    if IsEqualGUID!(
        core::ptr::addr_of_mut!((*filter).filter_mt.subtype) as *const GUID,
        core::ptr::addr_of!((*mt).subtype),
    ) == false
    {
        return (FALSE) as BOOL;
    }

    if IsEqualGUID!(
        core::ptr::addr_of_mut!((*filter).filter_mt.formattype) as *const GUID,
        core::ptr::addr_of!(GUID_NULL),
    ) != false
    {
        return (TRUE) as BOOL;
    }
    if IsEqualGUID!(
        core::ptr::addr_of_mut!((*filter).filter_mt.formattype) as *const GUID,
        core::ptr::addr_of!((*mt).formattype),
    ) == false
    {
        return (FALSE) as BOOL;
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn sample_grabber_sink_query_accept(
    iface: *mut strmbase_pin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_sink_pin(iface);

    return if check_filter_mt(filter, mt) != 0 {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "C" fn sample_grabber_sink_get_media_type(iface: *mut strmbase_pin, index: ::core::ffi::c_uint, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_sink_pin(iface);
    let mut enummt: *mut IEnumMediaTypes = core::ptr::null_mut();
    let mut pmt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*filter).source.pin.peer.is_null() {
        return VFW_E_NOT_CONNECTED;
    }

    hr = IPin_EnumMediaTypes((*filter).source.pin.peer, core::ptr::addr_of_mut!(enummt));
    if hr < 0 {
        return hr;
    }

    if (index == 0 || IEnumMediaTypes_Skip(enummt, index as ULONG) == S_OK)
        && IEnumMediaTypes_Next(enummt, 1 as ULONG, core::ptr::addr_of_mut!(pmt), core::ptr::null_mut::<ULONG>()) == S_OK
    {
        CopyMediaType(mt, pmt);
        DeleteMediaType(pmt);
        IEnumMediaTypes_Release(enummt);
        return S_OK;
    }

    IEnumMediaTypes_Release(enummt);
    return VFW_S_NO_MORE_ITEMS;
}

unsafe extern "C" fn impl_from_source_pin(iface: *mut strmbase_pin) -> *mut sample_grabber {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(sample_grabber, source.pin)) as *mut sample_grabber;
}

unsafe extern "C" fn sample_grabber_source_query_interface(iface: *mut strmbase_pin, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_source_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaPosition)) != false {
        *out = core::ptr::addr_of_mut!((*filter).passthrough.IMediaPosition_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaSeeking)) != false {
        *out = core::ptr::addr_of_mut!((*filter).passthrough.IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn sample_grabber_source_query_accept(iface: *mut strmbase_pin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_source_pin(iface);

    if !(*filter).sink.pin.peer.is_null() && IPin_QueryAccept((*filter).sink.pin.peer, mt) != S_OK {
        return S_FALSE;
    }

    return if check_filter_mt(filter, mt) != 0 { S_OK } else { S_FALSE };
}

unsafe extern "C" fn sample_grabber_source_get_media_type(
    iface: *mut strmbase_pin,
    index: u32,
    mt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_source_pin(iface);
    let mut enummt: *mut IEnumMediaTypes = core::ptr::null_mut();
    let mut pmt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*filter).sink.pin.peer.is_null() {
        return VFW_E_NOT_CONNECTED;
    }

    hr = IPin_EnumMediaTypes((*filter).sink.pin.peer, core::ptr::addr_of_mut!(enummt));
    if hr < 0 {
        return hr;
    }

    if (index == 0 || IEnumMediaTypes_Skip(enummt, index as ULONG) == S_OK)
        && IEnumMediaTypes_Next(
            enummt,
            1 as ULONG,
            core::ptr::addr_of_mut!(pmt),
            core::ptr::null_mut(),
        ) == S_OK
    {
        CopyMediaType(mt, pmt);
        DeleteMediaType(pmt);
        IEnumMediaTypes_Release(enummt);
        return S_OK;
    }

    IEnumMediaTypes_Release(enummt);
    return VFW_S_NO_MORE_ITEMS;
}

unsafe extern "C" fn compare_media_types(a: *const AM_MEDIA_TYPE, b: *const AM_MEDIA_TYPE) -> BOOL {
    return (memcmp(
        a as *const ::core::ffi::c_void,
        b as *const ::core::ffi::c_void,
        core::mem::offset_of!(AM_MEDIA_TYPE, pbFormat),
    ) == 0
        && memcmp(
            (*a).pbFormat as *const ::core::ffi::c_void,
            (*b).pbFormat as *const ::core::ffi::c_void,
            (*a).cbFormat as usize,
        ) == 0) as BOOL;
}

unsafe extern "system" fn sample_grabber_source_DecideAllocator(
    iface: *mut strmbase_source,
    peer: *mut IMemInputPin,
    allocator: *mut *mut IMemAllocator,
) -> HRESULT {
    let filter: *mut sample_grabber = impl_from_source_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mt: *const AM_MEDIA_TYPE = core::ptr::addr_of!((*iface).pin.mt);

    if compare_media_types(mt, core::ptr::addr_of!((*filter).sink.pin.mt)) == 0 {
        let mut graph: *mut IFilterGraph2 = core::ptr::null_mut();
        let mut hr: HRESULT;

        hr = IFilterGraph_QueryInterface(
            (*filter).filter.graph,
            core::ptr::addr_of!(IID_IFilterGraph2),
            core::ptr::addr_of_mut!(graph) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            ERR!("Failed to get IFilterGraph2 interface, hr %#lx.\n", hr);
            return hr;
        }

        hr = IFilterGraph2_ReconnectEx(
            graph,
            core::ptr::addr_of_mut!((*filter).sink.pin.IPin_iface),
            mt,
        );
        IFilterGraph2_Release(graph);
        return hr;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn sample_grabber_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut sample_grabber = core::ptr::null_mut();

    object = calloc(1 as size_t, core::mem::size_of::<sample_grabber>() as size_t) as *mut sample_grabber;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        core::ptr::addr_of_mut!((*object).filter),
        outer,
        core::ptr::addr_of!(CLSID_SampleGrabber),
        core::ptr::addr_of!(filter_ops),
    );
    (*object).ISampleGrabber_iface.lpVtbl = core::ptr::addr_of!(ISampleGrabber_VTable);
    (*object).IMemInputPin_iface.lpVtbl = core::ptr::addr_of!(IMemInputPin_VTable);

    strmbase_sink_init(
        core::ptr::addr_of_mut!((*object).sink),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_1B2EE0077E5A.as_ptr(),
        core::ptr::addr_of!(sink_ops),
        core::ptr::null_mut(),
    );
    wcscpy(
        core::ptr::addr_of_mut!((*object).sink.pin.name) as *mut wchar_t,
        RUSTCONV_WSTR_672398BDC9EA.as_ptr(),
    );

    strmbase_source_init(
        core::ptr::addr_of_mut!((*object).source),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_13A789B18D31.as_ptr(),
        core::ptr::addr_of!(source_ops),
    );
    wcscpy(
        core::ptr::addr_of_mut!((*object).source.pin.name) as *mut wchar_t,
        RUSTCONV_WSTR_12B02B885586.as_ptr(),
    );

    strmbase_passthrough_init(
        core::ptr::addr_of_mut!((*object).passthrough),
        core::ptr::addr_of_mut!((*object).source.pin.IPin_iface) as *mut IUnknown,
    );
    ISeekingPassThru_Init(
        core::ptr::addr_of_mut!((*object).passthrough.ISeekingPassThru_iface),
        (FALSE) as BOOL,
        core::ptr::addr_of_mut!((*object).sink.pin.IPin_iface),
    );

    (*object).grabberMethod = (-1) as LONG;
    (*object).oneShot = 0 as LONG; // OneShot_None
    (*object).bufferLen = (-1) as LONG;

    *out = core::ptr::addr_of_mut!((*object).filter.IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from samplegrabber.c by vtbl_gen.py
/// samplegrabber.c:436 `static const ISampleGrabberVtbl ISampleGrabber_VTable`  (slot order: rust:types_amd64.rs)
pub static ISampleGrabber_VTable: ISampleGrabberVtbl = ISampleGrabberVtbl {
    QueryInterface: Some(SampleGrabber_ISampleGrabber_QueryInterface),
    AddRef: Some(SampleGrabber_ISampleGrabber_AddRef),
    Release: Some(SampleGrabber_ISampleGrabber_Release),
    SetOneShot: Some(SampleGrabber_ISampleGrabber_SetOneShot),
    SetMediaType: Some(SampleGrabber_ISampleGrabber_SetMediaType),
    GetConnectedMediaType: Some(SampleGrabber_ISampleGrabber_GetConnectedMediaType),
    SetBufferSamples: Some(SampleGrabber_ISampleGrabber_SetBufferSamples),
    GetCurrentBuffer: Some(SampleGrabber_ISampleGrabber_GetCurrentBuffer),
    GetCurrentSample: Some(SampleGrabber_ISampleGrabber_GetCurrentSample),
    SetCallback: Some(SampleGrabber_ISampleGrabber_SetCallback),
};

/// samplegrabber.c:450 `static const IMemInputPinVtbl IMemInputPin_VTable`  (slot order: rust:types_amd64.rs)
pub static IMemInputPin_VTable: IMemInputPinVtbl = IMemInputPinVtbl {
    QueryInterface: Some(SampleGrabber_IMemInputPin_QueryInterface),
    AddRef: Some(SampleGrabber_IMemInputPin_AddRef),
    Release: Some(SampleGrabber_IMemInputPin_Release),
    GetAllocator: Some(SampleGrabber_IMemInputPin_GetAllocator),
    NotifyAllocator: Some(SampleGrabber_IMemInputPin_NotifyAllocator),
    GetAllocatorRequirements: Some(SampleGrabber_IMemInputPin_GetAllocatorRequirements),
    Receive: Some(SampleGrabber_IMemInputPin_Receive),
    ReceiveMultiple: Some(SampleGrabber_IMemInputPin_ReceiveMultiple),
    ReceiveCanBlock: Some(SampleGrabber_IMemInputPin_ReceiveCanBlock),
};
