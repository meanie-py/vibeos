// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_12B02B885586: [u16; 7] = [0x004Fu16, 0x0075, 0x0074, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_DD373019C6C4: [u16; 9] = [0x0056u16, 0x0046, 0x0057, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            vfw_capture_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            vfw_capture_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(vfw_capture_query_interface),
        filter_init_stream: Some(vfw_capture_init_stream),
        filter_start_stream: Some(vfw_capture_start_stream),
        filter_stop_stream: Some(vfw_capture_stop_stream),
        filter_cleanup_stream: Some(vfw_capture_cleanup_stream),
        filter_wait_state: Some(vfw_capture_wait_state),
    }
};

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(source_query_accept),
            pin_get_media_type: Some(source_get_media_type),
            pin_query_interface: Some(source_query_interface),
        },
        pfnAttemptConnection: Some(BaseOutputPinImpl_AttemptConnection),
        pfnDecideBufferSize: Some(
            VfwPin_DecideBufferSize,
        ),
        pfnDecideAllocator: Some(BaseOutputPinImpl_DecideAllocator),
        source_disconnect: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug channel is handled by the crate's DPRINT macros.
// V4L_CALL( func, params ): function-like macro, skipped.

#[repr(C)]
pub struct vfw_capture {
    pub filter: strmbase_filter,
    pub IAMStreamConfig_iface: IAMStreamConfig,
    pub IAMVideoControl_iface: IAMVideoControl,
    pub IAMVideoProcAmp_iface: IAMVideoProcAmp,
    pub IAMFilterMiscFlags_iface: IAMFilterMiscFlags,
    pub IPersistPropertyBag_iface: IPersistPropertyBag,
    pub init: BOOL,

    pub source: strmbase_source,
    pub IKsPropertySet_iface: IKsPropertySet,

    pub device: video_capture_device_t,

    /// FIXME: It would be nice to avoid duplicating this variable with strmbase.
    /// However, synchronization is tricky; we need access to be protected by a
    /// separate lock.
    pub state: FILTER_STATE,
    pub state_cv: CONDITION_VARIABLE,
    pub state_cs: CRITICAL_SECTION,

    pub thread: HANDLE,
}

unsafe extern "C" fn impl_from_strmbase_filter(iface: *mut strmbase_filter) -> *mut vfw_capture {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(vfw_capture, filter))) as *mut vfw_capture;
}

unsafe extern "C" fn impl_from_IAMStreamConfig(iface: *mut IAMStreamConfig) -> *mut vfw_capture {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(vfw_capture, IAMStreamConfig_iface)) as *mut vfw_capture;
}

unsafe extern "C" fn impl_from_IAMVideoControl(iface: *mut IAMVideoControl) -> *mut vfw_capture {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(vfw_capture, IAMVideoControl_iface)) as *mut vfw_capture;
}

unsafe extern "C" fn impl_from_IAMVideoProcAmp(iface: *mut IAMVideoProcAmp) -> *mut vfw_capture {
    return CONTAINING_RECORD!(iface, vfw_capture, IAMVideoProcAmp_iface);
}

unsafe extern "C" fn impl_from_IAMFilterMiscFlags(
    iface: *mut IAMFilterMiscFlags,
) -> *mut vfw_capture {
    return CONTAINING_RECORD!(iface, vfw_capture, IAMFilterMiscFlags_iface);
}

unsafe extern "C" fn impl_from_IPersistPropertyBag(iface: *mut IPersistPropertyBag) -> *mut vfw_capture {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(vfw_capture, IPersistPropertyBag_iface)) as *mut vfw_capture;
}

unsafe extern "C" fn vfw_capture_get_pin(
    iface: *mut strmbase_filter,
    index: u32,
) -> *mut strmbase_pin {
    let filter: *mut vfw_capture = impl_from_strmbase_filter(iface);

    if index >= 1 {
        return core::ptr::null_mut();
    }

    return core::ptr::addr_of_mut!((*filter).source.pin);
}

unsafe extern "C" fn vfw_capture_destroy(iface: *mut strmbase_filter) {
    let filter: *mut vfw_capture = impl_from_strmbase_filter(iface);

    if (*filter).init != 0 {
    }

    if !(*filter).source.pin.peer.is_null() {
        IPin_Disconnect((*filter).source.pin.peer);
        IPin_Disconnect(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
    }
    (*(*filter).state_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).source));
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn vfw_capture_query_interface(iface: *mut strmbase_filter, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPersistPropertyBag)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IPersistPropertyBag_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMVideoControl)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMVideoControl_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMVideoProcAmp)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMVideoProcAmp_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMFilterMiscFlags)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMFilterMiscFlags_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn get_image_size(mut filter: *mut vfw_capture) -> ::core::ffi::c_uint {
    let mut format: *const VIDEOINFOHEADER =
        (*filter).source.pin.mt.pbFormat as *const VIDEOINFOHEADER;
    return ((*format).bmiHeader.biWidth as ::core::ffi::c_int
        * (*format).bmiHeader.biHeight as ::core::ffi::c_int
        * (*format).bmiHeader.biBitCount as ::core::ffi::c_int
        / 8 as ::core::ffi::c_int) as ::core::ffi::c_uint;
}

unsafe extern "system" fn stream_thread(arg: *mut core::ffi::c_void) -> DWORD {
    let filter: *mut vfw_capture = arg as *mut vfw_capture;
    let image_size: u32 = get_image_size(filter);
    let mut params: read_frame_params = core::mem::zeroed::<read_frame_params>();

    loop {
        let mut sample: *mut IMediaSample = core::ptr::null_mut();
        let mut hr: HRESULT;
        let mut data: *mut BYTE = core::ptr::null_mut();

        EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

        while (*filter).state == State_Paused {
            SleepConditionVariableCS(
                core::ptr::addr_of_mut!((*filter).state_cv),
                core::ptr::addr_of_mut!((*filter).state_cs),
                INFINITE,
            );
        }

        if (*filter).state == State_Stopped {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
            break;
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

        hr = IMemAllocator_GetBuffer(
            (*filter).source.pAllocator,
            core::ptr::addr_of_mut!(sample),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        );
        if hr < 0 {
            ERR!("Failed to get sample, hr %#lx.\n", hr);
            break;
        }

        IMediaSample_SetActualDataLength(sample, image_size as _);
        IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data));

        params.device = (*filter).device;
        params.data = data as *mut core::ffi::c_void;
        ERR!("libv4l not implemented: read_frame\n");
        let _ = params;
        IMediaSample_Release(sample); /* the old block broke out holding it */
        break;

        hr = IMemInputPin_Receive((*filter).source.pMemInputPin, sample);
        IMediaSample_Release(sample);
        if hr < 0 {
            ERR!("IMemInputPin::Receive() returned %#lx.\n", hr);
            break;
        }
    }

    return 0;
}

unsafe extern "C" fn vfw_capture_init_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_filter(iface);
    let mut hr: HRESULT;

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    hr = IMemAllocator_Commit((*filter).source.pAllocator);
    if hr < 0 {
        ERR!("Failed to commit allocator, hr %#lx.\n", hr);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = State_Paused;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

    (*filter).thread = CreateThread(
        core::ptr::null_mut(),
        0,
        Some(stream_thread),
        filter as LPVOID,
        0,
        core::ptr::null_mut(),
    );

    return S_OK;
}

unsafe extern "C" fn vfw_capture_start_stream(iface: *mut strmbase_filter, time: REFERENCE_TIME) -> HRESULT {
    let mut filter: *mut vfw_capture = impl_from_strmbase_filter(iface);
    let mut params: start_params = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    params.device = (*filter).device;
    let _ = &params;
    ERR!("libv4l not implemented: start\n");
    return E_NOTIMPL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = 2; // State_Running
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    WakeConditionVariable(core::ptr::addr_of_mut!((*filter).state_cv));
    return S_OK;
}

unsafe extern "C" fn vfw_capture_stop_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_filter(iface);
    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = State_Paused;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    return S_OK;
}

unsafe extern "C" fn vfw_capture_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_filter(iface);
    let mut hr: HRESULT;

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = State_Stopped;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    WakeConditionVariable(core::ptr::addr_of_mut!((*filter).state_cv));

    WaitForSingleObject((*filter).thread, INFINITE);
    CloseHandle((*filter).thread);
    (*filter).thread = core::ptr::null_mut();

    hr = IMemAllocator_Decommit((*filter).source.pAllocator);
    if hr != S_OK && hr != VFW_E_NOT_COMMITTED {
        ERR!("Failed to decommit allocator, hr %#lx.\n", hr);
    }

    return S_OK;
}

unsafe extern "C" fn vfw_capture_wait_state(iface: *mut strmbase_filter, timeout: DWORD) -> HRESULT {
    let mut filter: *mut vfw_capture = impl_from_strmbase_filter(iface);

    if !(*filter).source.pin.peer.is_null() && (*filter).filter.state as u32 == 1 /* State_Paused */ {
        return VFW_S_CANT_CUE;
    }
    return S_OK;
}

unsafe extern "system" fn AMStreamConfig_QueryInterface(iface: *mut IAMStreamConfig, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn AMStreamConfig_AddRef(iface: *mut IAMStreamConfig) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn AMStreamConfig_Release(iface: *mut IAMStreamConfig) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn AMStreamConfig_SetFormat(iface: *mut IAMStreamConfig, pmt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let This: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    let mut params: set_format_params = core::mem::zeroed();
    let mut hr: HRESULT;

    strmbase_dump_media_type(pmt);

    if (*This).filter.state != State_Stopped {
        TRACE!("Returning not stopped error\n");
        return VFW_E_NOT_STOPPED;
    }

    if pmt.is_null() {
        TRACE!("pmt is NULL\n");
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of_mut!((*pmt).majortype), core::ptr::addr_of!(MEDIATYPE_Video)) == false {
        return E_FAIL;
    }

    if !(*This).source.pin.peer.is_null() {
        hr = IPin_QueryAccept((*This).source.pin.peer, pmt);
        TRACE!("QueryAccept() returned %#lx.\n", hr);
        if hr == S_FALSE {
            return VFW_E_INVALIDMEDIATYPE;
        }
    }

    params.device = (*This).device;
    params.mt = pmt;
    let _ = &params;
    ERR!("libv4l not implemented: set_format\n");
    hr = E_NOTIMPL;
    if (hr >= 0) && !(*This).filter.graph.is_null() && !(*This).source.pin.peer.is_null() {
        hr = IFilterGraph_Reconnect((*This).filter.graph, core::ptr::addr_of_mut!((*This).source.pin.IPin_iface));
        if hr >= 0 {
            TRACE!("Reconnection completed, with new media format..\n");
        }
    }

    TRACE!("Returning %#lx.\n", hr);
    return hr;
}

unsafe extern "system" fn AMStreamConfig_GetFormat(iface: *mut IAMStreamConfig, mt: *mut *mut AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    let mut format: *mut VIDEOINFOHEADER = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    *mt = CoTaskMemAlloc(core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T) as *mut AM_MEDIA_TYPE;
    if (*mt).is_null() {
        return E_OUTOFMEMORY;
    }

    EnterCriticalSection(&raw mut (*filter).filter.filter_cs);

    if !(*filter).source.pin.peer.is_null() {
        hr = CopyMediaType(*mt, &raw mut (*filter).source.pin.mt);
    } else {
        format = CoTaskMemAlloc(core::mem::size_of::<VIDEOINFOHEADER>() as SIZE_T) as *mut VIDEOINFOHEADER;
        if !format.is_null() {
            let params: get_format_params = get_format_params {
                device: (*filter).device,
                mt: *mt,
                format: format,
            };
            let _ = params;
            ERR!("libv4l not implemented: get_format\n");
            (**mt).cbFormat = core::mem::size_of::<VIDEOINFOHEADER>() as ULONG;
            (**mt).pbFormat = format as *mut BYTE;
            hr = S_OK;
        } else {
            hr = E_OUTOFMEMORY;
        }
    }

    LeaveCriticalSection(&raw mut (*filter).filter.filter_cs);

    if hr >= 0 {
        strmbase_dump_media_type(*mt);
    } else {
        CoTaskMemFree(*mt as LPVOID);
    }
    return hr;
}

unsafe extern "system" fn AMStreamConfig_GetNumberOfCapabilities(iface: *mut IAMStreamConfig, count: *mut i32, size: *mut i32) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    let params: get_caps_count_params = get_caps_count_params {
        device: (*filter).device,
        count: count,
    };

    if count.is_null() || size.is_null() {
        return E_POINTER;
    }

    let _ = params;
    ERR!("libv4l not implemented: get_caps_count\n");
    *count = 0; /* the old block left it unset */
    *size = core::mem::size_of::<VIDEO_STREAM_CONFIG_CAPS>() as i32;

    return S_OK;
}

unsafe extern "system" fn AMStreamConfig_GetStreamCaps(
    iface: *mut IAMStreamConfig,
    index: core::ffi::c_int,
    pmt: *mut *mut AM_MEDIA_TYPE,
    vscc: *mut BYTE,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMStreamConfig(iface);
    let mut format: *mut VIDEOINFOHEADER = core::ptr::null_mut();
    let mut mt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut count: core::ffi::c_int = 0;
    let count_params = get_caps_count_params {
        device: (*filter).device,
        count: core::ptr::addr_of_mut!(count),
    };
    let mut caps_params: get_caps_params = core::mem::zeroed();

    let _ = count_params;
    ERR!("libv4l not implemented: get_caps_count\n");
    *pmt = core::ptr::null_mut();
    return E_NOTIMPL;
    if index > count {
        return S_FALSE;
    }

    mt = CoTaskMemAlloc((core::mem::size_of::<AM_MEDIA_TYPE>()) as SIZE_T) as *mut AM_MEDIA_TYPE;
    if mt.is_null() {
        return E_OUTOFMEMORY;
    }

    format = CoTaskMemAlloc((core::mem::size_of::<VIDEOINFOHEADER>()) as SIZE_T) as *mut VIDEOINFOHEADER;
    if format.is_null() {
        CoTaskMemFree(mt as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    caps_params.device = (*filter).device;
    caps_params.index = (index) as u32;
    caps_params.mt = mt;
    caps_params.format = format;
    caps_params.caps = vscc as *mut VIDEO_STREAM_CONFIG_CAPS;
    let _ = caps_params;
    ERR!("libv4l not implemented: get_caps\n");
    (*mt).cbFormat = core::mem::size_of::<VIDEOINFOHEADER>() as u32;
    (*mt).pbFormat = format as *mut BYTE;
    *pmt = mt;
    return S_OK;
}

unsafe extern "system" fn AMVideoProcAmp_QueryInterface(iface: *mut IAMVideoProcAmp, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoProcAmp(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, iid, out);
}

unsafe extern "system" fn AMVideoProcAmp_AddRef(iface: *mut IAMVideoProcAmp) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMVideoProcAmp(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn AMVideoProcAmp_Release(iface: *mut IAMVideoProcAmp) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMVideoProcAmp(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}
unsafe extern "system" fn AMVideoProcAmp_GetRange(iface: *mut IAMVideoProcAmp, property: LONG, min: *mut LONG, max: *mut LONG, step: *mut LONG, default_value: *mut LONG, flags: *mut LONG) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoProcAmp(iface);
    let params: get_prop_range_params = get_prop_range_params {
        device: (*filter).device,
        property: property as VideoProcAmpProperty,
        min: min,
        max: max,
        step: step,
        default_value: default_value,
        flags: flags,
    };

    let _ = params;
    ERR!("libv4l not implemented: get_prop_range\n");
    return E_NOTIMPL;
}

unsafe extern "system" fn AMVideoProcAmp_Set(
    iface: *mut IAMVideoProcAmp,
    property: LONG,
    value: LONG,
    flags: LONG,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoProcAmp(iface);
    let mut params: set_prop_params = set_prop_params {
        device: (*filter).device,
        property: (property) as u32,
        value: value,
        flags: flags,
    };

    let _ = params;
    ERR!("libv4l not implemented: set_prop\n");
    return E_NOTIMPL;
}

unsafe extern "system" fn AMVideoProcAmp_Get(
    iface: *mut IAMVideoProcAmp,
    property: LONG,
    value: *mut LONG,
    flags: *mut LONG,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoProcAmp(iface);
    let params = get_prop_params {
        device: (*filter).device,
        property: property as VideoProcAmpProperty,
        value: value,
        flags: flags,
    };

    let _ = params;
    ERR!("libv4l not implemented: get_prop\n");
    return E_NOTIMPL;
}

unsafe extern "system" fn PPB_QueryInterface(iface: *mut IPersistPropertyBag, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, iid, out);
}

unsafe extern "system" fn PPB_AddRef(iface: *mut IPersistPropertyBag) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn PPB_Release(iface: *mut IPersistPropertyBag) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}

unsafe extern "system" fn PPB_GetClassID(iface: *mut IPersistPropertyBag, pClassID: *mut CLSID) -> HRESULT {
    let mut This: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    WINE_FIXME!("%p - stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn PPB_InitNew(mut iface: *mut IPersistPropertyBag) -> HRESULT {
    let mut This: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    WINE_FIXME!("%p - stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn PPB_Load(iface: *mut IPersistPropertyBag, bag: *mut IPropertyBag, error_log: *mut IErrorLog) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    let mut params: create_params = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut var: VARIANT = core::mem::zeroed();

    V_VT!(&mut var) = (VT_I4 as u16);
    hr = IPropertyBag_Read(bag, RUSTCONV_WSTR_DD373019C6C4.as_ptr(), &mut var, error_log);
    if hr < 0 {
        return hr;
    }

    params.index = (V_I4!(&mut var)) as u32;
    params.device = &mut (*filter).device;
    let _ = params;
    ERR!("libv4l not implemented: create\n");
    hr = E_NOTIMPL;

    if hr >= 0 {
        (*filter).init = (TRUE as i32);
    }
    return hr;
}

unsafe extern "system" fn PPB_Save(iface: *mut IPersistPropertyBag, pPropBag: *mut IPropertyBag, fClearDirty: BOOL, fSaveAllProperties: BOOL) -> HRESULT {
    let mut This: *mut vfw_capture = impl_from_IPersistPropertyBag(iface);
    WINE_FIXME!("%p - stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IKsPropertySet(iface: *mut IKsPropertySet) -> *mut vfw_capture {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(vfw_capture, IKsPropertySet_iface)) as *mut vfw_capture;
}

unsafe extern "system" fn KSP_QueryInterface(iface: *mut IKsPropertySet, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IKsPropertySet(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn KSP_AddRef(iface: *mut IKsPropertySet) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IKsPropertySet(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn KSP_Release(iface: *mut IKsPropertySet) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IKsPropertySet(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}
unsafe extern "system" fn KSP_Set(iface: *mut IKsPropertySet, guidPropSet: *const GUID, dwPropID: DWORD, pInstanceData: LPVOID, cbInstanceData: DWORD, pPropData: LPVOID, cbPropData: DWORD) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn KSP_Get(mut iface: *mut IKsPropertySet, guidPropSet: *const GUID, mut dwPropID: DWORD, mut pInstanceData: LPVOID, mut cbInstanceData: DWORD, mut pPropData: LPVOID, mut cbPropData: DWORD, mut pcbReturned: *mut DWORD) -> HRESULT {
    let mut pGuid: LPGUID = ::core::ptr::null_mut::<GUID>();
    WINE_TRACE!("()\n");
    if IsEqualIID!(guidPropSet as *const GUID, &raw const AMPROPSETID_Pin) == 0 {
        return E_PROP_SET_UNSUPPORTED;
    }
    if pPropData.is_null() && pcbReturned.is_null() {
        return E_POINTER;
    }
    if !pcbReturned.is_null() {
        *pcbReturned = ::core::mem::size_of::<GUID>() as DWORD;
    }
    if pPropData.is_null() {
        return S_OK;
    }
    if (cbPropData as usize) < ::core::mem::size_of::<GUID>() as usize {
        return E_UNEXPECTED;
    }
    pGuid = pPropData as LPGUID;
    *pGuid = PIN_CATEGORY_CAPTURE;
    WINE_FIXME!("() Not adding a pin with PIN_CATEGORY_PREVIEW\n");
    return S_OK;
}
unsafe extern "system" fn KSP_QuerySupported(iface: *mut IKsPropertySet, guidPropSet: *const GUID, dwPropID: DWORD, pTypeSupport: *mut DWORD) -> HRESULT {
    // FIXME("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_strmbase_pin(pin: *mut strmbase_pin) -> *mut vfw_capture {
    return (pin as usize).wrapping_sub(core::mem::offset_of!(vfw_capture, source.pin)) as *mut vfw_capture;
}

unsafe extern "C" fn source_query_accept(pin: *mut strmbase_pin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_pin(pin);
    let params = check_format_params {
        device: (*filter).device,
        mt: mt,
    };

    if mt.is_null() {
        return E_POINTER;
    }
    let _ = params;
    ERR!("libv4l not implemented: check_format\n");
    return E_NOTIMPL;
}

unsafe extern "C" fn source_get_media_type(
    pin: *mut strmbase_pin,
    index: ::core::ffi::c_uint,
    mt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_pin(pin);
    let mut params: get_media_type_params = core::mem::zeroed();
    let format: *mut VIDEOINFOHEADER;
    let mut hr: HRESULT;

    format = CoTaskMemAlloc(core::mem::size_of::<VIDEOINFOHEADER>() as SIZE_T) as *mut VIDEOINFOHEADER;
    if format.is_null() {
        return E_OUTOFMEMORY;
    }

    params.device = (*filter).device;
    params.index = index;
    params.mt = mt;
    params.format = format;
    let _ = params;
    ERR!("libv4l not implemented: get_media_type\n");
    hr = E_NOTIMPL;
    if hr != S_OK {
        CoTaskMemFree(format as LPVOID);
        return hr;
    }
    (*mt).cbFormat = core::mem::size_of::<VIDEOINFOHEADER>() as ULONG;
    (*mt).pbFormat = format as *mut BYTE;
    return S_OK;
}

unsafe extern "C" fn source_query_interface(
    iface: *mut strmbase_pin,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IKsPropertySet)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IKsPropertySet_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMStreamConfig)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMStreamConfig_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn VfwPin_DecideBufferSize(
    iface: *mut strmbase_source,
    allocator: *mut IMemAllocator,
    req_props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut ret_props: ALLOCATOR_PROPERTIES = core::mem::zeroed();

    if (*req_props).cBuffers == 0 {
        (*req_props).cBuffers = 3;
    }
    if (*req_props).cbBuffer == 0 {
        (*req_props).cbBuffer = get_image_size(filter) as LONG;
    }
    if (*req_props).cbAlign == 0 {
        (*req_props).cbAlign = 1;
    }

    return IMemAllocator_SetProperties(allocator, req_props, core::ptr::addr_of_mut!(ret_props));
}

unsafe extern "system" fn misc_flags_QueryInterface(iface: *mut IAMFilterMiscFlags, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn misc_flags_AddRef(iface: *mut IAMFilterMiscFlags) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn misc_flags_Release(iface: *mut IAMFilterMiscFlags) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}
unsafe extern "system" fn misc_flags_GetMiscFlags(iface: *mut IAMFilterMiscFlags) -> ULONG {
    AM_FILTER_MISC_FLAGS_IS_SOURCE
}
unsafe extern "system" fn video_control_QueryInterface(
    iface: *mut IAMVideoControl,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn video_control_AddRef(iface: *mut IAMVideoControl) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn video_control_Release(iface: *mut IAMVideoControl) -> ULONG {
    let filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}

unsafe extern "system" fn video_control_GetCaps(
    iface: *mut IAMVideoControl,
    pin: *mut IPin,
    flags: *mut LONG,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);

    WINE_FIXME!("filter %p, pin %p, flags %p: stub.\n", filter, pin, flags);

    return E_NOTIMPL;
}
unsafe extern "system" fn video_control_SetMode(iface: *mut IAMVideoControl, pin: *mut IPin, mode: LONG) -> HRESULT {
    let mut filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    WINE_FIXME!("filter %p, pin %p, mode %ld, stub.\n", filter, pin, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn video_control_GetMode(iface: *mut IAMVideoControl, pin: *mut IPin, mode: *mut LONG) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    FIXME!("filter %p, pin %p, mode %p: stub.\n", filter, pin, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn video_control_GetCurrentActualFrameRate(iface: *mut IAMVideoControl, pin: *mut IPin, frame_rate: *mut LONGLONG) -> HRESULT {
    let mut filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);

    FIXME!("filter %p, pin %p, frame rate %p: stub.\n", filter, pin, frame_rate);

    return E_NOTIMPL;
}
unsafe extern "system" fn video_control_GetMaxAvailableFrameRate(
    mut iface: *mut IAMVideoControl,
    mut pin: *mut IPin,
    mut index: LONG,
    mut dimensions: SIZE,
    mut frame_rate: *mut LONGLONG,
) -> HRESULT {
    let mut filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    WINE_FIXME!("filter %p, pin %p, index %ld, dimensions (%ldx%ld), frame rate %p, stub.\n", filter, pin, index, dimensions.cx, dimensions.cy, frame_rate);
    return E_NOTIMPL;
}

unsafe extern "system" fn video_control_GetFrameRateList(
    iface: *mut IAMVideoControl,
    pin: *mut IPin,
    index: LONG,
    dimensions: SIZE,
    ret_count: *mut LONG,
    ret_intervals: *mut *mut LONGLONG,
) -> HRESULT {
    let filter: *mut vfw_capture = impl_from_IAMVideoControl(iface);
    let mut params: get_frame_intervals_params = core::mem::zeroed();
    let mut count: u32 = 0u32;

    TRACE!(
        "filter %p, pin %p, index %ld, dimensions (%ldx%ld), ret_count %p, ret_intervals %p.\n",
        filter,
        pin,
        index,
        dimensions.cx,
        dimensions.cy,
        ret_count,
        ret_intervals
    );

    /* No capture backend: count would be left unset and sized the allocation below. */
    let _ = &mut params;
    let _ = &mut count;
    ERR!("libv4l not implemented: get_frame_intervals\n");
    return E_NOTIMPL;
    params.device = (*filter).device;
    params.caps_index = (index) as u32;
    params.width = (dimensions.cx) as u32;
    params.height = (dimensions.cy) as u32;
    params.intervals = core::ptr::null_mut();
    params.count = core::ptr::addr_of_mut!(count);
    V4L_CALL!(get_frame_intervals, core::ptr::addr_of_mut!(params));

    params.intervals = CoTaskMemAlloc(
        (count as usize * core::mem::size_of::<LONGLONG>()) as SIZE_T,
    ) as *mut LONGLONG;
    if params.intervals.is_null() {
        return E_OUTOFMEMORY;
    }

    V4L_CALL!(get_frame_intervals, core::ptr::addr_of_mut!(params));

    *ret_intervals = params.intervals;
    *ret_count = count as LONG;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn vfw_capture_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut vfw_capture = core::ptr::null_mut::<vfw_capture>();

    object = calloc(1, core::mem::size_of::<vfw_capture>() as usize) as *mut vfw_capture;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        core::ptr::addr_of_mut!((*object).filter),
        outer,
        core::ptr::addr_of!(CLSID_VfwCapture),
        core::ptr::addr_of!(filter_ops),
    );

    (*object).IAMStreamConfig_iface.lpVtbl = core::ptr::addr_of!(IAMStreamConfig_VTable);
    (*object).IAMVideoControl_iface.lpVtbl = core::ptr::addr_of!(IAMVideoControl_VTable);
    (*object).IAMVideoProcAmp_iface.lpVtbl = core::ptr::addr_of!(IAMVideoProcAmp_VTable);
    (*object).IAMFilterMiscFlags_iface.lpVtbl = core::ptr::addr_of!(IAMFilterMiscFlags_VTable);
    (*object).IPersistPropertyBag_iface.lpVtbl = core::ptr::addr_of!(IPersistPropertyBag_VTable);

    strmbase_source_init(
        core::ptr::addr_of_mut!((*object).source),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_12B02B885586.as_ptr(),
        core::ptr::addr_of!(source_ops),
    );

    (*object).IKsPropertySet_iface.lpVtbl = core::ptr::addr_of!(IKsPropertySet_VTable);

    (*object).state = State_Stopped;
    InitializeConditionVariable(core::ptr::addr_of_mut!((*object).state_cv));
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*object).state_cs),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*object).state_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": vfw_capture.state_cs\0").as_ptr() as DWORD_PTR;

    WINE_TRACE!("Created VFW capture filter %p.\n", object);

    *out = core::ptr::addr_of_mut!((*object).filter.IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from vfwcapture.c by vtbl_gen.py
/// vfwcapture.c:504 `static const IAMStreamConfigVtbl IAMStreamConfig_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMStreamConfig_VTable: IAMStreamConfigVtbl = IAMStreamConfigVtbl {
    QueryInterface: Some(AMStreamConfig_QueryInterface),
    AddRef: Some(AMStreamConfig_AddRef),
    Release: Some(AMStreamConfig_Release),
    SetFormat: Some(AMStreamConfig_SetFormat),
    GetFormat: Some(AMStreamConfig_GetFormat),
    GetNumberOfCapabilities: Some(AMStreamConfig_GetNumberOfCapabilities),
    GetStreamCaps: Some(AMStreamConfig_GetStreamCaps),
};

/// vfwcapture.c:585 `static const IAMVideoProcAmpVtbl IAMVideoProcAmp_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMVideoProcAmp_VTable: IAMVideoProcAmpVtbl = IAMVideoProcAmpVtbl {
    QueryInterface: Some(AMVideoProcAmp_QueryInterface),
    AddRef: Some(AMVideoProcAmp_AddRef),
    Release: Some(AMVideoProcAmp_Release),
    GetRange: Some(AMVideoProcAmp_GetRange),
    Set: Some(AMVideoProcAmp_Set),
    Get: Some(AMVideoProcAmp_Get),
};

/// vfwcapture.c:668 `static const IPersistPropertyBagVtbl IPersistPropertyBag_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static IPersistPropertyBag_VTable: IPersistPropertyBagVtbl = IPersistPropertyBagVtbl {
    QueryInterface: Some(PPB_QueryInterface),
    AddRef: Some(PPB_AddRef),
    Release: Some(PPB_Release),
    GetClassID: Some(PPB_GetClassID),
    InitNew: Some(PPB_InitNew),
    Load: Some(PPB_Load),
    Save: Some(PPB_Save),
};

/// vfwcapture.c:745 `static const IKsPropertySetVtbl IKsPropertySet_VTable`  (slot order: rust:types_amd64.rs)
pub static IKsPropertySet_VTable: IKsPropertySetVtbl = IKsPropertySetVtbl {
    QueryInterface: Some(KSP_QueryInterface),
    AddRef: Some(KSP_AddRef),
    Release: Some(KSP_Release),
    Set: Some(KSP_Set),
    Get: Some(KSP_Get),
    QuerySupported: Some(KSP_QuerySupported),
};

/// vfwcapture.c:870 `static const IAMFilterMiscFlagsVtbl IAMFilterMiscFlags_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMFilterMiscFlags_VTable: IAMFilterMiscFlagsVtbl = IAMFilterMiscFlagsVtbl {
    QueryInterface: Some(misc_flags_QueryInterface),
    AddRef: Some(misc_flags_AddRef),
    Release: Some(misc_flags_Release),
    GetMiscFlags: Some(misc_flags_GetMiscFlags),
};

/// vfwcapture.c:980 `static const IAMVideoControlVtbl IAMVideoControl_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMVideoControl_VTable: IAMVideoControlVtbl = IAMVideoControlVtbl {
    QueryInterface: Some(video_control_QueryInterface),
    AddRef: Some(video_control_AddRef),
    Release: Some(video_control_Release),
    GetCaps: Some(video_control_GetCaps),
    SetMode: Some(video_control_SetMode),
    GetMode: Some(video_control_GetMode),
    GetCurrentActualFrameRate: Some(video_control_GetCurrentActualFrameRate),
    GetMaxAvailableFrameRate: Some(video_control_GetMaxAvailableFrameRate),
    GetFrameRateList: Some(video_control_GetFrameRateList),
};
