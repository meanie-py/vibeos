// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_15D0AD0B06C7: [u16; 8] = [0x0043u16, 0x0061, 0x0070, 0x0074, 0x0075, 0x0072, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_F466C97C9B4D: [u16; 9] = [0x0057u16, 0x0061, 0x0076, 0x0065, 0x0049, 0x006E, 0x0049, 0x0044, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_46 {
    pub rate: ::core::ffi::c_uint,
    pub depth: ::core::ffi::c_uint,
    pub channels: ::core::ffi::c_uint,
}

static mut audio_formats: [C2RustUnnamed_46; 22] = [
    C2RustUnnamed_46 {
        rate: 44100 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 44100 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 32000 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 32000 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 22050 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 22050 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 11025 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 11025 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 8000 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 8000 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 44100 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 44100 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 22050 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 22050 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 11025 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 11025 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 8000 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 8000 as ::core::ffi::c_uint,
        depth: 8 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 48000 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 48000 as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 96000 as ::core::ffi::c_int as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 2 as ::core::ffi::c_uint,
    },
    C2RustUnnamed_46 {
        rate: 96000 as ::core::ffi::c_int as ::core::ffi::c_uint,
        depth: 16 as ::core::ffi::c_uint,
        channels: 1 as ::core::ffi::c_uint,
    },
];

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(audio_record_source_query_accept),
            pin_get_media_type: Some(audio_record_source_get_media_type),
            pin_query_interface: Some(audio_record_source_query_interface),
        },
        pfnAttemptConnection: Some(BaseOutputPinImpl_AttemptConnection),
        pfnDecideBufferSize: Some(
            audio_record_source_DecideBufferSize,
        ),
        pfnDecideAllocator: Some(BaseOutputPinImpl_DecideAllocator),
        source_disconnect: Some(
            audio_record_source_disconnect as unsafe extern "C" fn(*mut strmbase_source) -> (),
        ),
    }
};

static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            audio_record_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            audio_record_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(audio_record_query_interface),
        filter_init_stream: Some(audio_record_init_stream),
        filter_start_stream: Some(audio_record_start_stream),
        filter_stop_stream: Some(audio_record_stop_stream),
        filter_cleanup_stream: Some(audio_record_cleanup_stream),
        filter_wait_state: Some(audio_record_wait_state),
    }
};

#[repr(C)]
pub struct audio_record {
    pub filter: strmbase_filter,
    pub IPersistPropertyBag_iface: IPersistPropertyBag,

    pub source: strmbase_source,
    pub IAMBufferNegotiation_iface: IAMBufferNegotiation,
    pub IAMStreamConfig_iface: IAMStreamConfig,
    pub IKsPropertySet_iface: IKsPropertySet,

    pub id: core::ffi::c_uint,
    pub device: HWAVEIN,
    pub event: HANDLE,
    pub thread: HANDLE,

    pub state: FILTER_STATE,
    pub state_cv: CONDITION_VARIABLE,
    pub state_cs: CRITICAL_SECTION,

    pub format: AM_MEDIA_TYPE,
    pub props: ALLOCATOR_PROPERTIES,
}
pub type Paudio_record = *mut audio_record;

unsafe extern "C" fn impl_from_strmbase_filter(filter: *mut strmbase_filter) -> *mut audio_record {
    return (filter as usize).wrapping_sub(core::mem::offset_of!(audio_record, filter)) as *mut audio_record;
}

unsafe extern "C" fn audio_record_source_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter((*iface).filter);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMBufferNegotiation)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMBufferNegotiation_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMStreamConfig)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMStreamConfig_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IKsPropertySet)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IKsPropertySet_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn audio_record_source_query_accept(iface: *mut strmbase_pin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!((*mt).majortype), core::ptr::addr_of!(MEDIATYPE_Audio)) == false {
        return S_FALSE;
    }

    if IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_WaveFormatEx)) == false {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "C" fn fill_media_type(
    filter: *mut audio_record,
    mut index: ::core::ffi::c_uint,
    mt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let mut format: *mut WAVEFORMATEX;

    if index as usize >= (1 as usize) + (ARRAY_SIZE!(audio_formats) as usize) {
        return VFW_S_NO_MORE_ITEMS;
    }

    if index == 0 {
        return CopyMediaType(mt, core::ptr::addr_of_mut!((*filter).format));
    }
    index = index.wrapping_sub(1);

    format = CoTaskMemAlloc(core::mem::size_of::<WAVEFORMATEX>() as SIZE_T) as *mut WAVEFORMATEX;
    if format.is_null() {
        return E_OUTOFMEMORY;
    }

    memset(
        format as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<WAVEFORMATEX>() as size_t,
    );
    (*format).wFormatTag = WAVE_FORMAT_PCM as WORD;
    (*format).nChannels = audio_formats[index as usize].channels as WORD;
    (*format).nSamplesPerSec = audio_formats[index as usize].rate as DWORD;
    (*format).wBitsPerSample = audio_formats[index as usize].depth as WORD;
    (*format).nBlockAlign = audio_formats[index as usize]
        .channels
        .wrapping_mul(audio_formats[index as usize].depth)
        .wrapping_div(8 as ::core::ffi::c_uint) as WORD;
    (*format).nAvgBytesPerSec =
        ((*format).nBlockAlign as DWORD).wrapping_mul((*format).nSamplesPerSec);

    memset(
        mt as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<AM_MEDIA_TYPE>() as size_t,
    );
    (*mt).majortype = MEDIATYPE_Audio;
    (*mt).subtype = MEDIASUBTYPE_PCM;
    (*mt).bFixedSizeSamples = TRUE as BOOL;
    (*mt).lSampleSize = (*format).nBlockAlign as ULONG;
    (*mt).formattype = FORMAT_WaveFormatEx;
    (*mt).cbFormat = core::mem::size_of::<WAVEFORMATEX>() as ULONG;
    (*mt).pbFormat = format as *mut BYTE;

    return S_OK;
}

unsafe extern "C" fn audio_record_source_get_media_type(
    iface: *mut strmbase_pin,
    index: ::core::ffi::c_uint,
    mt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter((*iface).filter as *mut strmbase_filter);

    return fill_media_type(filter, index, mt);
}

unsafe extern "system" fn audio_record_source_DecideBufferSize(
    iface: *mut strmbase_source,
    allocator: *mut IMemAllocator,
    props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let mut filter: *mut audio_record =
        impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    let mut format: *const WAVEFORMATEX = (*filter).source.pin.mt.pbFormat as *const WAVEFORMATEX;
    let mut ret_props: ALLOCATOR_PROPERTIES = core::mem::zeroed();
    let mut ret: MMRESULT = 0;
    let mut hr: HRESULT = 0;

    (*props).cBuffers = (if (*filter).props.cBuffers == -1 {
        4 as LONG
    } else {
        (*filter).props.cBuffers
    }) as LONG;
    /* This is the algorithm that native uses. The alignment to an even number
     * doesn't make much sense, and may be a bug. */
    if (*filter).props.cbBuffer == -1 {
        (*props).cbBuffer = (((*format).nAvgBytesPerSec / 2 as DWORD)
            & !(1 as DWORD)) as LONG;
    } else {
        (*props).cbBuffer = ((*filter).props.cbBuffer & !(1 as LONG)) as LONG;
    }
    if (*filter).props.cbAlign == -1
        || (*filter).props.cbAlign == 0
    {
        (*props).cbAlign = 1 as LONG;
    } else {
        (*props).cbAlign = (*filter).props.cbAlign;
    }
    (*props).cbPrefix = (if (*filter).props.cbPrefix == -1 {
        0 as LONG
    } else {
        (*filter).props.cbPrefix
    }) as LONG;

    hr = IMemAllocator_SetProperties(allocator, props, core::ptr::addr_of_mut!(ret_props));
    if hr < 0 {
        return hr;
    }

    ret = waveInOpen(
        core::ptr::addr_of_mut!((*filter).device),
        (*filter).id as UINT,
        format as LPCWAVEFORMATEX,
        (*filter).event as DWORD_PTR,
        0 as DWORD_PTR,
        CALLBACK_EVENT as DWORD,
    );
    if ret != MMSYSERR_NOERROR as MMRESULT {
        ERR!("Failed to open device %u, error %u.\n", (*filter).id, ret);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn audio_record_source_disconnect(iface: *mut strmbase_source) {
    let filter: *mut audio_record = impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);

    waveInClose((*filter).device);
}

unsafe extern "C" fn impl_from_IAMStreamConfig(iface: *mut IAMStreamConfig) -> *mut audio_record {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(audio_record, IAMStreamConfig_iface))
        as *mut audio_record;
}

unsafe extern "system" fn stream_config_QueryInterface(iface: *mut IAMStreamConfig, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    return IPin_QueryInterface(&raw mut (*filter).source.pin.IPin_iface, iid, out);
}

unsafe extern "system" fn stream_config_AddRef(iface: *mut IAMStreamConfig) -> ULONG {
    let filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn stream_config_Release(iface: *mut IAMStreamConfig) -> ULONG {
    let filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn stream_config_SetFormat(iface: *mut IAMStreamConfig, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    let mut hr: HRESULT = 0;

    TRACE!("iface %p, mt %p.\n", iface, mt);

    strmbase_dump_media_type(mt);

    if mt.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));

    hr = CopyMediaType(core::ptr::addr_of_mut!((*filter).format), mt);
    if hr != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));
        return hr;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));

    return S_OK;
}

unsafe extern "system" fn stream_config_GetFormat(
    iface: *mut IAMStreamConfig,
    ret_mt: *mut *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    let mut mt: *mut AM_MEDIA_TYPE;
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, mt %p.\n", iface, ret_mt);

    mt = CoTaskMemAlloc(::core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T)
        as *mut AM_MEDIA_TYPE;
    if mt.is_null() {
        return E_OUTOFMEMORY;
    }

    EnterCriticalSection(&raw mut (*filter).filter.filter_cs);

    hr = CopyMediaType(mt, &raw mut (*filter).format);
    if hr != 0 {
        LeaveCriticalSection(&raw mut (*filter).filter.filter_cs);
        CoTaskMemFree(mt as LPVOID);
        return hr;
    }

    LeaveCriticalSection(&raw mut (*filter).filter.filter_cs);

    *ret_mt = mt;
    return S_OK;
}

unsafe extern "system" fn stream_config_GetNumberOfCapabilities(iface: *mut IAMStreamConfig, count: *mut ::core::ffi::c_int, size: *mut ::core::ffi::c_int) -> HRESULT {
    let mut filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    TRACE!("filter %p, count %p, size %p.\n", filter, count, size);

    *count = 1 + ARRAY_SIZE!(audio_formats) as ::core::ffi::c_int;
    *size = ::core::mem::size_of::<AUDIO_STREAM_CONFIG_CAPS>() as ::core::ffi::c_int;
    return S_OK;
}

unsafe extern "system" fn stream_config_GetStreamCaps(
    iface: *mut IAMStreamConfig,
    index: core::ffi::c_int,
    ret_mt: *mut *mut AM_MEDIA_TYPE,
    caps: *mut BYTE,
) -> HRESULT {
    let filter: *mut audio_record = impl_from_IAMStreamConfig(iface);
    let audio_caps: *mut AUDIO_STREAM_CONFIG_CAPS = caps as *mut AUDIO_STREAM_CONFIG_CAPS;
    let mut mt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if index as usize >= (1 as usize).wrapping_add(ARRAY_SIZE!(audio_formats) as usize) {
        return S_FALSE;
    }

    mt = CoTaskMemAlloc(core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T) as *mut AM_MEDIA_TYPE;
    if mt.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = fill_media_type(filter, index as core::ffi::c_uint, mt);
    if hr != S_OK {
        CoTaskMemFree(mt as LPVOID);
        return hr;
    }

    *ret_mt = mt;

    (*audio_caps).guid = MEDIATYPE_Audio;
    (*audio_caps).MinimumChannels = 1 as ULONG;
    (*audio_caps).MaximumChannels = 2 as ULONG;
    (*audio_caps).ChannelsGranularity = 1 as ULONG;
    (*audio_caps).MinimumBitsPerSample = 8 as ULONG;
    (*audio_caps).MaximumBitsPerSample = 16 as ULONG;
    (*audio_caps).BitsPerSampleGranularity = 8 as ULONG;
    (*audio_caps).MinimumSampleFrequency = 11025 as ULONG;
    (*audio_caps).MaximumSampleFrequency = 44100 as ULONG;
    (*audio_caps).SampleFrequencyGranularity = 11025 as ULONG;

    return S_OK;
}

unsafe extern "C" fn impl_from_IAMBufferNegotiation(iface: *mut IAMBufferNegotiation) -> *mut audio_record {
    return CONTAINING_RECORD!(iface, audio_record, IAMBufferNegotiation_iface);
}

unsafe extern "system" fn buffer_negotiation_QueryInterface(iface: *mut IAMBufferNegotiation, iid: REFIID, out: *mut LPVOID) -> HRESULT {
    let mut filter: *mut audio_record = impl_from_IAMBufferNegotiation(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn buffer_negotiation_AddRef(iface: *mut IAMBufferNegotiation) -> ULONG {
    let filter: *mut audio_record = impl_from_IAMBufferNegotiation(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn buffer_negotiation_Release(iface: *mut IAMBufferNegotiation) -> ULONG {
    let filter: *mut audio_record = impl_from_IAMBufferNegotiation(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn buffer_negotiation_SuggestAllocatorProperties(
    iface: *mut IAMBufferNegotiation,
    props: *const ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let mut filter: *mut audio_record = impl_from_IAMBufferNegotiation(iface);

    TRACE!("filter %p, props %p.\n", filter, props);
    TRACE!(
        "Requested %ld buffers, size %ld, alignment %ld, prefix %ld.\n",
        (*props).cBuffers,
        (*props).cbBuffer,
        (*props).cbAlign,
        (*props).cbPrefix
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).props = *props;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

    return S_OK;
}
unsafe extern "system" fn buffer_negotiation_GetAllocatorProperties(
    iface: *mut IAMBufferNegotiation,
    props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    // FIXME("iface %p, props %p, stub!\n", iface, props);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IKsPropertySet(iface: *mut IKsPropertySet) -> *mut audio_record {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(audio_record, IKsPropertySet_iface)) as *mut audio_record;
}

unsafe extern "system" fn property_set_QueryInterface(iface: *mut IKsPropertySet, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut audio_record = impl_from_IKsPropertySet(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn property_set_AddRef(iface: *mut IKsPropertySet) -> ULONG {
    let filter: *mut audio_record = impl_from_IKsPropertySet(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn property_set_Release(iface: *mut IKsPropertySet) -> ULONG {
    let filter: *mut audio_record = impl_from_IKsPropertySet(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}
unsafe extern "system" fn property_set_Set(
    iface: *mut IKsPropertySet,
    set: *const GUID,
    id: DWORD,
    instance: *mut core::ffi::c_void,
    instance_size: DWORD,
    data: *mut core::ffi::c_void,
    size: DWORD,
) -> HRESULT {
    // FIXME("iface %p, set %s, id %lu, instance %p, instance_size %lu, data %p, size %lu, stub!\n", iface, debugstr_guid(set), id, instance, instance_size, data, size);
    E_NOTIMPL
}

unsafe extern "system" fn property_set_Get(iface: *mut IKsPropertySet, set: *const GUID, id: DWORD, instance: *mut core::ffi::c_void, instance_size: DWORD, data: *mut core::ffi::c_void, size: DWORD, ret_size: *mut DWORD) -> HRESULT {
    let filter: *mut audio_record = impl_from_IKsPropertySet(iface);

    if IsEqualGUID!(set, core::ptr::addr_of!(AMPROPSETID_Pin)) == false {
        return E_PROP_SET_UNSUPPORTED;
    }

    if id != AMPROPERTY_PIN_CATEGORY {
        return E_PROP_ID_UNSUPPORTED;
    }

    if !instance.is_null() || instance_size != 0 {
        FIXME!("Unexpected instance data %p, size %lu.\n", instance, instance_size);
    }

    *ret_size = core::mem::size_of::<GUID>() as DWORD;

    if (size as usize) < core::mem::size_of::<GUID>() {
        return E_UNEXPECTED;
    }

    *(data as *mut GUID) = PIN_CATEGORY_CAPTURE;
    return S_OK;
}
unsafe extern "system" fn property_set_QuerySupported(
    iface: *mut IKsPropertySet,
    set: *const GUID,
    id: DWORD,
    support: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, set %s, id %lu, support %p, stub!\n", iface, debugstr_guid(set), id, support);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IPersistPropertyBag(iface: *mut IPersistPropertyBag) -> *mut audio_record {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(audio_record, IPersistPropertyBag_iface)) as *mut audio_record;
}

unsafe extern "C" fn audio_record_get_pin(
    mut iface: *mut strmbase_filter,
    mut index: ::core::ffi::c_uint,
) -> *mut strmbase_pin {
    let mut filter: *mut audio_record = impl_from_strmbase_filter(iface);
    if index == 0 {
        return &raw mut (*filter).source.pin;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn audio_record_destroy(iface: *mut strmbase_filter) {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);

    (*(*filter).state_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(&raw mut (*filter).state_cs);
    CloseHandle((*filter).event);
    FreeMediaType(&raw mut (*filter).format);
    strmbase_source_cleanup(&raw mut (*filter).source);
    strmbase_filter_cleanup(&raw mut (*filter).filter);
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn audio_record_query_interface(iface: *mut strmbase_filter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPersistPropertyBag)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IPersistPropertyBag_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn stream_thread(arg: LPVOID) -> DWORD {
    let mut filter: *mut audio_record = arg as *mut audio_record;
    let format: *const WAVEFORMATEX = (*filter).source.pin.mt.pbFormat as *const WAVEFORMATEX;
    let mut started: bool = false;
    let mut ret: MMRESULT;

    /* FIXME: We should probably queue several buffers instead of just one. */

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

    loop {
        let mut sample: *mut IMediaSample = core::ptr::null_mut();
        let mut header: WAVEHDR = core::mem::zeroed();
        let mut hr: HRESULT;
        let mut data: *mut BYTE = core::ptr::null_mut();

        while (*filter).state == State_Paused {
            SleepConditionVariableCS(
                core::ptr::addr_of_mut!((*filter).state_cv),
                core::ptr::addr_of_mut!((*filter).state_cs),
                INFINITE,
            );
        }

        if (*filter).state == State_Stopped {
            break;
        }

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

        IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data));

        header.lpData = data as LPSTR;
        header.dwBufferLength = IMediaSample_GetSize(sample) as DWORD;

        ret = waveInPrepareHeader(
            (*filter).device,
            core::ptr::addr_of_mut!(header),
            core::mem::size_of::<WAVEHDR>() as UINT,
        );
        if ret != MMSYSERR_NOERROR {
            ERR!("Failed to prepare header, error %u.\n", ret);
        }

        ret = waveInAddBuffer(
            (*filter).device,
            core::ptr::addr_of_mut!(header),
            core::mem::size_of::<WAVEHDR>() as UINT,
        );
        if ret != MMSYSERR_NOERROR {
            ERR!("Failed to add buffer, error %u.\n", ret);
        }

        if !started {
            ret = waveInStart((*filter).device);
            if ret != MMSYSERR_NOERROR {
                ERR!("Failed to start, error %u.\n", ret);
            }
            started = true;
        }

        while !(header.dwFlags & WHDR_DONE != 0) && (*filter).state == State_Running {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

            ret = WaitForSingleObject((*filter).event, INFINITE) as MMRESULT;
            if ret != 0 {
                ERR!("Failed to wait, error %u.\n", ret);
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
        }

        if (*filter).state != State_Running {
            ret = waveInReset((*filter).device);
            if ret != MMSYSERR_NOERROR {
                ERR!("Failed to reset, error %u.\n", ret);
            }
        }

        ret = waveInUnprepareHeader(
            (*filter).device,
            core::ptr::addr_of_mut!(header),
            core::mem::size_of::<WAVEHDR>() as UINT,
        );
        if ret != MMSYSERR_NOERROR {
            ERR!("Failed to unprepare header, error %u.\n", ret);
        }

        IMediaSample_SetActualDataLength(sample, header.dwBytesRecorded as LONG);

        if (*filter).state == State_Running {
            let mut start_pts: REFERENCE_TIME = 0;
            let mut end_pts: REFERENCE_TIME = 0;
            let mut time: MMTIME = core::mem::zeroed();

            time.wType = TIME_BYTES as UINT;
            ret = waveInGetPosition(
                (*filter).device,
                core::ptr::addr_of_mut!(time),
                core::mem::size_of::<MMTIME>() as UINT,
            );
            if ret != MMSYSERR_NOERROR {
                ERR!("Failed to get position, error %u.\n", ret);
            }
            if time.wType != TIME_BYTES as UINT {
                ERR!("Got unexpected type %#x.\n", time.wType);
            }
            end_pts = MulDiv(
                time.u.cb as i32,
                10000000 as i32,
                (*format).nAvgBytesPerSec as i32,
            ) as REFERENCE_TIME;
            start_pts = MulDiv(
                time.u.cb.wrapping_sub(header.dwBytesRecorded) as i32,
                10000000 as i32,
                (*format).nAvgBytesPerSec as i32,
            ) as REFERENCE_TIME;
            IMediaSample_SetTime(
                sample,
                core::ptr::addr_of_mut!(start_pts),
                core::ptr::addr_of_mut!(end_pts),
            );

            TRACE!("Sending buffer %p.\n", sample);
            hr = IMemInputPin_Receive((*filter).source.pMemInputPin, sample);
            if hr < 0 {
                ERR!("IMemInputPin::Receive() returned %#lx.\n", hr);
                IMediaSample_Release(sample);
                break;
            }
        }

        IMediaSample_Release(sample);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));

    if started {
        ret = waveInStop((*filter).device);
        if ret != MMSYSERR_NOERROR {
            ERR!("Failed to stop, error %u.\n", ret);
        }
    }

    return 0;
}

unsafe extern "C" fn audio_record_init_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);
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

unsafe extern "C" fn audio_record_start_stream(iface: *mut strmbase_filter, time: REFERENCE_TIME) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = State_Running;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    WakeConditionVariable(core::ptr::addr_of_mut!((*filter).state_cv));
    return S_OK;
}

unsafe extern "C" fn audio_record_stop_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = State_Paused;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    SetEvent((*filter).event);
    return S_OK;
}

unsafe extern "C" fn audio_record_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);
    let mut hr: HRESULT;

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    (*filter).state = State_Stopped;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).state_cs));
    WakeConditionVariable(core::ptr::addr_of_mut!((*filter).state_cv));
    SetEvent((*filter).event);

    WaitForSingleObject((*filter).thread, INFINITE);
    CloseHandle((*filter).thread);
    (*filter).thread = core::ptr::null_mut();

    hr = IMemAllocator_Decommit((*filter).source.pAllocator);
    if hr != S_OK && hr != VFW_E_NOT_COMMITTED {
        ERR!("Failed to decommit allocator, hr %#lx.\n", hr);
    }

    return S_OK;
}

unsafe extern "C" fn audio_record_wait_state(iface: *mut strmbase_filter, timeout: DWORD) -> HRESULT {
    let filter: *mut audio_record = impl_from_strmbase_filter(iface);

    if (*filter).filter.state == State_Paused {
        return VFW_S_CANT_CUE;
    }
    return S_OK;
}

unsafe extern "system" fn PPB_QueryInterface(iface: *mut IPersistPropertyBag, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let filter: *mut audio_record = impl_from_IPersistPropertyBag(iface);

    return IUnknown_QueryInterface((*filter).filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn PPB_AddRef(iface: *mut IPersistPropertyBag) -> ULONG {
    let filter: *mut audio_record = impl_from_IPersistPropertyBag(iface);

    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn PPB_Release(iface: *mut IPersistPropertyBag) -> ULONG {
    let filter: *mut audio_record = impl_from_IPersistPropertyBag(iface);

    return IUnknown_Release((*filter).filter.outer_unk);
}

unsafe extern "system" fn PPB_GetClassID(iface: *mut IPersistPropertyBag, pClassID: *mut CLSID) -> HRESULT {
    let mut This: *mut audio_record = impl_from_IPersistPropertyBag(iface);
    WINE_TRACE!("(%p/%p)->(%p)\n", iface, This, pClassID);
    return IBaseFilter_GetClassID(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), pClassID);
}

unsafe extern "system" fn PPB_InitNew(iface: *mut IPersistPropertyBag) -> HRESULT {
    let mut This: *mut audio_record = impl_from_IPersistPropertyBag(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch = __wine_dbch___default;
        let __dbcl = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/qcap/audiorecord.c\0".as_ptr() as *const i8,
            b"PPB_InitNew\0".as_ptr() as *const i8,
            749 as i32,
            b"(%p/%p)->(): stub\n\0".as_ptr() as *const i8,
            iface,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn PPB_Load(iface: *mut IPersistPropertyBag, bag: *mut IPropertyBag, error_log: *mut IErrorLog) -> HRESULT {
    let mut filter: *mut audio_record = impl_from_IPersistPropertyBag(iface);
    let mut var: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    V_VT!(&raw mut var) = VT_I4 as VARTYPE;
    hr = IPropertyBag_Read(bag, RUSTCONV_WSTR_F466C97C9B4D.as_ptr(), &raw mut var, error_log);
    if hr < 0 {
        return hr;
    }

    EnterCriticalSection(&raw mut (*filter).filter.filter_cs);
    (*filter).id = V_I4!(&raw mut var) as u32;
    LeaveCriticalSection(&raw mut (*filter).filter.filter_cs);

    return hr;
}

unsafe extern "system" fn PPB_Save(iface: *mut IPersistPropertyBag, pPropBag: *mut IPropertyBag, fClearDirty: BOOL, fSaveAllProperties: BOOL) -> HRESULT {
    let mut This: *mut audio_record = impl_from_IPersistPropertyBag(iface);
    WINE_FIXME!("(%p/%p)->(%p, %u, %u): stub\n", iface, This, pPropBag, fClearDirty, fSaveAllProperties);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn audio_record_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut audio_record;
    let mut hr: HRESULT;

    object = calloc(1, core::mem::size_of::<audio_record>()) as *mut audio_record;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).event = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );
    if (*object).event.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    hr = fill_media_type(object, 1 as core::ffi::c_uint, core::ptr::addr_of_mut!((*object).format));
    if hr != 0 {
        CloseHandle((*object).event);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    (*object).props.cBuffers = -(1 as LONG);
    (*object).props.cbBuffer = -(1 as LONG);
    (*object).props.cbAlign = -(1 as LONG);
    (*object).props.cbPrefix = -(1 as LONG);

    (*object).IPersistPropertyBag_iface.lpVtbl = core::ptr::addr_of!(PersistPropertyBagVtbl);
    strmbase_filter_init(
        core::ptr::addr_of_mut!((*object).filter),
        outer,
        core::ptr::addr_of!(CLSID_AudioRecord),
        core::ptr::addr_of!(filter_ops),
    );

    strmbase_source_init(
        core::ptr::addr_of_mut!((*object).source),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_15D0AD0B06C7.as_ptr(),
        core::ptr::addr_of!(source_ops),
    );
    (*object).IAMBufferNegotiation_iface.lpVtbl = core::ptr::addr_of!(buffer_negotiation_vtbl);
    (*object).IAMStreamConfig_iface.lpVtbl = core::ptr::addr_of!(stream_config_vtbl);
    (*object).IKsPropertySet_iface.lpVtbl = core::ptr::addr_of!(property_set_vtbl);

    (*object).state = State_Stopped;
    InitializeConditionVariable(core::ptr::addr_of_mut!((*object).state_cv));
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*object).state_cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    // C: (DWORD_PTR)(FACT_0013 ": audio_record.state_cs") -- the C adjacent
    // string literal suffix ": audio_record.state_cs" is part of the same literal
    // as FACT_0013 and is carried by that token's value.
    (*(*object).state_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR);

    *out = core::ptr::addr_of_mut!((*object).filter.IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from audiorecord.c by vtbl_gen.py
/// audiorecord.c:335 `static const IAMStreamConfigVtbl stream_config_vtbl`  (slot order: rust:types_amd64.rs)
pub static stream_config_vtbl: IAMStreamConfigVtbl = IAMStreamConfigVtbl {
    QueryInterface: Some(stream_config_QueryInterface),
    AddRef: Some(stream_config_AddRef),
    Release: Some(stream_config_Release),
    SetFormat: Some(stream_config_SetFormat),
    GetFormat: Some(stream_config_GetFormat),
    GetNumberOfCapabilities: Some(stream_config_GetNumberOfCapabilities),
    GetStreamCaps: Some(stream_config_GetStreamCaps),
};

/// audiorecord.c:392 `static const IAMBufferNegotiationVtbl buffer_negotiation_vtbl`  (slot order: rust:types_amd64.rs)
pub static buffer_negotiation_vtbl: IAMBufferNegotiationVtbl = IAMBufferNegotiationVtbl {
    QueryInterface: Some(buffer_negotiation_QueryInterface),
    AddRef: Some(buffer_negotiation_AddRef),
    Release: Some(buffer_negotiation_Release),
    SuggestAllocatorProperties: Some(buffer_negotiation_SuggestAllocatorProperties),
    GetAllocatorProperties: Some(buffer_negotiation_GetAllocatorProperties),
};

/// audiorecord.c:471 `static const IKsPropertySetVtbl property_set_vtbl`  (slot order: rust:types_amd64.rs)
pub static property_set_vtbl: IKsPropertySetVtbl = IKsPropertySetVtbl {
    QueryInterface: Some(property_set_QueryInterface),
    AddRef: Some(property_set_AddRef),
    Release: Some(property_set_Release),
    Set: Some(property_set_Set),
    Get: Some(property_set_Get),
    QuerySupported: Some(property_set_QuerySupported),
};

/// audiorecord.c:780 `static const IPersistPropertyBagVtbl PersistPropertyBagVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistPropertyBagVtbl: IPersistPropertyBagVtbl = IPersistPropertyBagVtbl {
    QueryInterface: Some(PPB_QueryInterface),
    AddRef: Some(PPB_AddRef),
    Release: Some(PPB_Release),
    GetClassID: Some(PPB_GetClassID),
    InitNew: Some(PPB_InitNew),
    Load: Some(PPB_Load),
    Save: Some(PPB_Save),
};
