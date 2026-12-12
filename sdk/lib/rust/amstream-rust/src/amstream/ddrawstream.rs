use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut sink_id: [WCHAR; 40] = unsafe {
    ::core::mem::transmute::<
        [u8; 80],
        [WCHAR; 40],
    >(
        *b"I\0{\0A\x003\x005\0F\0F\x005\x006\0A\0-\09\0F\0D\0A\0-\x001\x001\0D\x000\0-\08\0F\0D\0F\0-\x000\x000\0C\x000\x004\0F\0D\09\x001\08\09\0D\0}\0\0\0",
    )
};

#[repr(C)]
#[derive(Clone, Copy)] // C assigns it by value (SetFormat saves and restores it)
pub struct format {
    pub flags: DWORD,
    pub width: DWORD,
    pub height: DWORD,
    pub pf: DDPIXELFORMAT,
}

#[repr(C)]
pub struct ddraw_stream {
    pub IAMMediaStream_iface: IAMMediaStream,
    pub IDirectDrawMediaStream_iface: IDirectDrawMediaStream,
    pub IMemInputPin_iface: IMemInputPin,
    pub IMemAllocator_iface: IMemAllocator,
    pub IPin_iface: IPin,
    pub ref_: LONG,
    pub sample_refs: LONG,

    pub parent: *mut IMultiMediaStream,
    pub purpose_id: MSPID,
    pub stream_type: STREAM_TYPE,
    pub ddraw: *mut IDirectDraw,
    pub cs: CRITICAL_SECTION,
    pub filter: *mut IMediaStreamFilter,
    pub graph: *mut IFilterGraph,

    pub peer: *mut IPin,
    pub using_private_allocator: BOOL,
    pub mt: AM_MEDIA_TYPE,
    pub format: format,
    pub state: FILTER_STATE,
    pub segment_start: REFERENCE_TIME,
    pub eos: BOOL,
    pub flushing: BOOL,
    pub update_queued_cv: CONDITION_VARIABLE,
    pub update_queue: list,

    pub allocator_cv: CONDITION_VARIABLE,
    pub committed: bool,
    pub buffer_count: LONG,
}

#[repr(C)]
pub struct ddraw_sample {
    pub IDirectDrawStreamSample_iface: IDirectDrawStreamSample,
    pub ref_: LONG,
    pub parent: *mut ddraw_stream,
    pub mmstream: *mut IMultiMediaStream,
    pub surface: *mut IDirectDrawSurface,
    pub surface_desc: DDSURFACEDESC,
    pub rect: RECT,
    pub start_time: STREAM_TIME,
    pub end_time: STREAM_TIME,
    pub continuous_update: BOOL,
    pub update_cv: CONDITION_VARIABLE,
    pub external_event: HANDLE,

    pub IMediaSample_iface: IMediaSample,
    pub media_sample_refcount: u32,
    pub sync_point: bool,
    pub preroll: bool,
    pub discontinuity: bool,

    pub entry: list,
    pub update_hr: HRESULT,
    pub pending: bool,
    pub needs_mt: bool,
}

#[repr(C)]
pub struct enum_media_types {
    pub IEnumMediaTypes_iface: IEnumMediaTypes,
    pub refcount: LONG,
    pub index: u32,

    pub stream: *mut ddraw_stream,
}


#[allow(non_upper_case_globals)]
const __WINE_DBCL_TRACE: u32 = 3;

unsafe extern "C" fn remove_queued_update(sample: *mut ddraw_sample) {
    (*sample).pending = false;
    list_remove(core::ptr::addr_of_mut!((*sample).entry));
    WakeConditionVariable(core::ptr::addr_of_mut!((*sample).update_cv));
    if !(*sample).external_event.is_null() {
        SetEvent((*sample).external_event);
    }
}

unsafe extern "C" fn flush_update_queue(stream: *mut ddraw_stream, update_hr: HRESULT) {
    let mut entry: *mut list = ::core::ptr::null_mut::<list>();
    loop {
        entry = list_head(&raw mut (*stream).update_queue);
        if entry.is_null() {
            break;
        }
        let sample: *mut ddraw_sample = (entry as *mut u8)
            .sub(core::mem::offset_of!(ddraw_sample, entry)) as *mut ddraw_sample;
        (*sample).update_hr = update_hr;
        remove_queued_update(sample);
    }
}

unsafe extern "C" fn copy_sample(
    mut sample: *mut ddraw_sample,
    mut stride: ::core::ffi::c_int,
    mut pointer: *mut BYTE,
    mut start_time: STREAM_TIME,
    mut end_time: STREAM_TIME,
) -> HRESULT {
    let mut desc: DDSURFACEDESC = core::mem::zeroed();
    let mut row_size: DWORD = 0;
    let mut src_row: *const BYTE = core::ptr::null::<BYTE>();
    let mut dst_row: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut row: DWORD = 0;
    let mut hr: HRESULT = 0;

    desc.dwSize = core::mem::size_of::<DDSURFACEDESC>() as DWORD;
    hr = IDirectDrawSurface_Lock(
        (*sample).surface,
        core::ptr::addr_of_mut!((*sample).rect),
        core::ptr::addr_of_mut!(desc),
        DDLOCK_WAIT,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    row_size = (((*sample).rect.right - (*sample).rect.left) as DWORD)
        .wrapping_mul(desc.ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount)
        .wrapping_div(8);
    src_row = pointer;
    dst_row = desc.lpSurface as *mut BYTE;
    row = (*sample).rect.top as DWORD;
    while row < (*sample).rect.bottom as DWORD {
        memcpy(
            dst_row as *mut ::core::ffi::c_void,
            src_row as *const ::core::ffi::c_void,
            row_size as size_t,
        );
        src_row = src_row.offset(stride as isize);
        dst_row = dst_row.offset(desc.__bindgen_anon_1.lPitch as isize);
        row = row.wrapping_add(1);
    }

    hr = IDirectDrawSurface_Unlock((*sample).surface, desc.lpSurface);
    if hr < 0 {
        return hr;
    }

    (*sample).start_time = start_time;
    (*sample).end_time = end_time;

    return S_OK;
}

unsafe extern "C" fn is_format_compatible(
    mut stream: *mut ddraw_stream,
    mut width: DWORD,
    mut height: DWORD,
    mut connection_pf: *const DDPIXELFORMAT,
) -> BOOL {
    if (*stream).format.flags & DDSD_HEIGHT as DWORD != 0 {
        if (*stream).format.width != width || (*stream).format.height != height {
            return (FALSE) as BOOL;
        }
    }
    if (*stream).format.flags & DDSD_PIXELFORMAT as DWORD != 0 {
        if (*stream).format.pf.dwFlags & DDPF_FOURCC as DWORD != 0 {
            return (FALSE) as BOOL;
        }
        if (*stream).format.pf.__bindgen_anon_1.dwRGBBitCount
            != (*connection_pf).__bindgen_anon_1.dwRGBBitCount
        {
            return (FALSE) as BOOL;
        }
        if (*stream).format.pf.__bindgen_anon_1.dwRGBBitCount == 16 as DWORD
            && (*stream).format.pf.__bindgen_anon_3.dwGBitMask
                != (*connection_pf).__bindgen_anon_3.dwGBitMask
        {
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IAMMediaStream(mut iface: *mut IAMMediaStream) -> *mut ddraw_stream {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ddraw_stream, IAMMediaStream_iface))
        as *mut ddraw_stream;
}

unsafe extern "system" fn ddraw_IAMMediaStream_QueryInterface(iface: *mut IAMMediaStream, riid: *const GUID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);

    TRACE!("(%p/%p)->(%s,%p)\n", iface, This, debugstr_guid(riid), ret_iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false ||
        IsEqualGUID!(riid, &raw const IID_IMediaStream) != false ||
        IsEqualGUID!(riid, &raw const IID_IAMMediaStream) != false
    {
        IAMMediaStream_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    else if IsEqualGUID!(riid, &raw const IID_IDirectDrawMediaStream) != false
    {
        IAMMediaStream_AddRef(iface);
        *ret_iface = &raw mut (*This).IDirectDrawMediaStream_iface as *mut core::ffi::c_void;
        return S_OK;
    }
    else if IsEqualGUID!(riid, &raw const IID_IPin) != false
    {
        IAMMediaStream_AddRef(iface);
        *ret_iface = &raw mut (*This).IPin_iface as *mut core::ffi::c_void;
        return S_OK;
    }
    else if IsEqualGUID!(riid, &raw const IID_IMemInputPin) != false
    {
        IAMMediaStream_AddRef(iface);
        *ret_iface = &raw mut (*This).IMemInputPin_iface as *mut core::ffi::c_void;
        return S_OK;
    }
    else if IsEqualGUID!(riid, &raw const IID_IMemAllocator) != false
    {
        IAMMediaStream_AddRef(iface);
        *ret_iface = &raw mut (*This).IMemAllocator_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    ERR!("(%p)->(%s,%p),not found\n", This, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}

unsafe extern "system" fn ddraw_IAMMediaStream_AddRef(iface: *mut IAMMediaStream) -> ULONG {
    let This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    TRACE!("(%p/%p)->(): new ref = %lu\n", iface, This, ref_0);
    return ref_0;
}
unsafe extern "system" fn ddraw_IAMMediaStream_Release(iface: *mut IAMMediaStream) -> ULONG {
    let stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*stream).ref_)) as ULONG;

    if ref_0 == 0 {
        DeleteCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        if !(*stream).ddraw.is_null() {
            IDirectDraw_Release((*stream).ddraw);
        }
        free(stream as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn ddraw_IAMMediaStream_GetMultiMediaStream(iface: *mut IAMMediaStream, mmstream: *mut *mut IMultiMediaStream) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    if mmstream.is_null() {
        return E_POINTER;
    }
    if !(*stream).parent.is_null() {
        IMultiMediaStream_AddRef((*stream).parent);
    }
    *mmstream = (*stream).parent;
    return S_OK;
}
unsafe extern "system" fn ddraw_IAMMediaStream_GetInformation(
    mut iface: *mut IAMMediaStream,
    mut purpose_id: *mut MSPID,
    mut type_0: *mut STREAM_TYPE,
) -> HRESULT {
    let mut This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    WINE_TRACE!("(%p/%p)->(%p,%p)\n", This, iface, purpose_id, type_0);
    if !purpose_id.is_null() {
        *purpose_id = (*This).purpose_id;
    }
    if !type_0.is_null() {
        *type_0 = (*This).stream_type;
    }
    return S_OK;
}

unsafe extern "system" fn ddraw_IAMMediaStream_SetSameFormat(
    iface: *mut IAMMediaStream,
    pStreamThatHasDesiredFormat: *mut IMediaStream,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    WINE_FIXME!("(%p/%p)->(%p,%lx) stub!\n", This, iface, pStreamThatHasDesiredFormat, flags);
    return S_FALSE;
}

unsafe extern "system" fn ddraw_IAMMediaStream_AllocateSample(
    mut iface: *mut IAMMediaStream,
    mut flags: DWORD,
    mut sample: *mut *mut IStreamSample,
) -> HRESULT {
    let mut This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    WINE_FIXME!("(%p/%p)->(%lx,%p) stub!\n", This, iface, flags, sample);
    return S_FALSE;
}

unsafe extern "system" fn ddraw_IAMMediaStream_CreateSharedSample(
    iface: *mut IAMMediaStream,
    existing_sample: *mut IStreamSample,
    flags: DWORD,
    sample: *mut *mut IStreamSample,
) -> HRESULT {
    let This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    WINE_FIXME!("(%p/%p)->(%p,%lx,%p) stub!\n", This, iface, existing_sample, flags, sample);
    return S_FALSE;
}
unsafe extern "system" fn ddraw_IAMMediaStream_SendEndOfStream(iface: *mut IAMMediaStream, flags: DWORD) -> HRESULT {
    let This: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    let _ = flags;
    let _ = This;

    return S_FALSE;
}
unsafe extern "system" fn ddraw_IAMMediaStream_Initialize(iface: *mut IAMMediaStream, source_object: *mut IUnknown, flags: DWORD, purpose_id: REFMSPID, stream_type: STREAM_TYPE) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    let mut desc: DDSURFACEDESC = core::mem::zeroed();
    desc.dwSize = core::mem::size_of::<DDSURFACEDESC>() as DWORD;
    let mut hr: HRESULT;

    TRACE!("stream %p, source_object %p, flags %lx, purpose_id %s, stream_type %u.\n", stream, source_object, flags, debugstr_guid(purpose_id as *const GUID), stream_type as u32);

    if purpose_id.is_null() {
        return E_POINTER;
    }

    if (flags & AMMSF_CREATEPEER) != 0 {
        FIXME!("AMMSF_CREATEPEER is not yet supported.\n");
    }

    (*stream).purpose_id = *purpose_id;
    (*stream).stream_type = stream_type;

    if !(*stream).ddraw.is_null() {
        IDirectDraw_Release((*stream).ddraw);
    }
    (*stream).ddraw = core::ptr::null_mut();

    if !source_object.is_null() && {
        hr = IUnknown_QueryInterface(
            source_object,
            core::ptr::addr_of!(IID_IDirectDraw),
            core::ptr::addr_of_mut!((*stream).ddraw) as *mut *mut core::ffi::c_void,
        );
        hr < 0
    } {
        FIXME!("Stream object doesn't implement IDirectDraw interface, hr %#lx.\n", hr);
    }

    if !(*stream).ddraw.is_null()
        && (IDirectDraw_GetDisplayMode((*stream).ddraw, core::ptr::addr_of_mut!(desc)) >= 0)
        && (ddrawstream_check_pixel_format(core::ptr::addr_of_mut!(desc)) >= 0)
    {
        (*stream).format.flags |= DDSD_PIXELFORMAT;
        (*stream).format.pf = desc.ddpfPixelFormat;
    }

    if source_object.is_null() {
        hr = DirectDrawCreate(
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*stream).ddraw),
            core::ptr::null_mut(),
        );
        if hr < 0 {
            return hr;
        }
        IDirectDraw_SetCooperativeLevel((*stream).ddraw, core::ptr::null_mut(), DDSCL_NORMAL);
    }

    return S_OK;
}

unsafe extern "system" fn ddraw_IAMMediaStream_SetState(iface: *mut IAMMediaStream, state: FILTER_STATE) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);

    TRACE!("stream %p, state %u.\n", stream, state as u32);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if state as u32 == State_Stopped as u32 {
        WakeConditionVariable(core::ptr::addr_of_mut!((*stream).update_queued_cv));
    }
    if (*stream).state as u32 == State_Stopped as u32 {
        (*stream).eos = (FALSE as i32);
    }

    (*stream).state = state;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}
unsafe extern "system" fn ddraw_IAMMediaStream_JoinAMMultiMediaStream(
    mut iface: *mut IAMMediaStream,
    mut mmstream: *mut IAMMultiMediaStream,
) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);
    WINE_TRACE!("stream %p, mmstream %p.\n", stream, mmstream);
    (*stream).parent = mmstream as *mut IMultiMediaStream;
    return S_OK;
}

unsafe extern "system" fn ddraw_IAMMediaStream_JoinFilter(mut iface: *mut IAMMediaStream, mut filter: *mut IMediaStreamFilter) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);

    (*stream).filter = filter;

    return S_OK;
}

unsafe extern "system" fn ddraw_IAMMediaStream_JoinFilterGraph(iface: *mut IAMMediaStream, filtergraph: *mut IFilterGraph) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IAMMediaStream(iface);

    (*stream).graph = filtergraph;

    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectDrawMediaStream(
    mut iface: *mut IDirectDrawMediaStream,
) -> *mut ddraw_stream {
    return ((iface as usize).wrapping_sub(
        core::mem::offset_of!(ddraw_stream, IDirectDrawMediaStream_iface),
    )) as *mut ddraw_stream;
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_QueryInterface(
    iface: *mut IDirectDrawMediaStream,
    riid: *const IID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    WINE_TRACE!("(%p/%p)->(%s,%p)\n", iface, This, debugstr_guid(riid as *const _GUID), ret_iface);
    return IAMMediaStream_QueryInterface(core::ptr::addr_of_mut!((*This).IAMMediaStream_iface), riid, ret_iface);
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_AddRef(iface: *mut IDirectDrawMediaStream) -> ULONG {
    let mut This: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    WINE_TRACE!("(%p/%p)\n", iface, This);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*This).IAMMediaStream_iface));
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_Release(iface: *mut IDirectDrawMediaStream) -> ULONG {
    let mut This: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*This).IAMMediaStream_iface));
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_GetMultiMediaStream(
    iface: *mut IDirectDrawMediaStream,
    mmstream: *mut *mut IMultiMediaStream,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_GetMultiMediaStream(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), mmstream);
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_GetInformation(
    iface: *mut IDirectDrawMediaStream,
    purpose_id: *mut MSPID,
    type_0: *mut STREAM_TYPE,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_GetInformation(&raw mut (*stream).IAMMediaStream_iface, purpose_id, type_0);
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_SetSameFormat(
    iface: *mut IDirectDrawMediaStream,
    other: *mut IMediaStream,
    flags: DWORD,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_SetSameFormat(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), other, flags);
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_AllocateSample(
    iface: *mut IDirectDrawMediaStream,
    flags: DWORD,
    sample: *mut *mut IStreamSample,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_AllocateSample(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), flags, sample);
}
unsafe extern "system" fn ddraw_IDirectDrawMediaStream_CreateSharedSample(
    iface: *mut IDirectDrawMediaStream,
    existing_sample: *mut IStreamSample,
    flags: DWORD,
    sample: *mut *mut IStreamSample,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_CreateSharedSample(
        core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface),
        existing_sample,
        flags,
        sample,
    );
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_SendEndOfStream(
    iface: *mut IDirectDrawMediaStream,
    flags: DWORD,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    return IAMMediaStream_SendEndOfStream(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), flags);
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_GetFormat(
    iface: *mut IDirectDrawMediaStream,
    current_format: *mut DDSURFACEDESC,
    palette: *mut *mut IDirectDrawPalette,
    desired_format: *mut DDSURFACEDESC,
    flags: *mut DWORD,
) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);

    TRACE!(
        "stream %p, current_format %p, palette %p, desired_format %p, flags %p.\n",
        stream,
        current_format,
        palette,
        desired_format,
        flags
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return MS_E_NOSTREAM;
    }

    if !current_format.is_null() {
        (*current_format).dwFlags = (*stream).format.flags | DDSD_WIDTH | DDSD_HEIGHT | DDSD_CAPS;
        (*current_format).dwWidth = (*stream).format.width;
        (*current_format).dwHeight = (*stream).format.height;
        (*current_format).ddpfPixelFormat = (*stream).format.pf;
        (*current_format).ddsCaps.dwCaps = DDSCAPS_SYSTEMMEMORY | DDSCAPS_OFFSCREENPLAIN;
    }

    if !palette.is_null() {
        *palette = core::ptr::null_mut::<IDirectDrawPalette>();
    }

    if !desired_format.is_null() {
        (*desired_format).dwFlags = DDSD_WIDTH | DDSD_HEIGHT;
        (*desired_format).dwWidth = (*stream).format.width;
        (*desired_format).dwHeight = (*stream).format.height;
        (*desired_format).ddpfPixelFormat = (*stream).format.pf;
        (*desired_format).ddsCaps.dwCaps = DDSCAPS_SYSTEMMEMORY | DDSCAPS_OFFSCREENPLAIN;
    }

    if !flags.is_null() {
        *flags = 0;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "C" fn align(mut n: u32, mut alignment: u32) -> u32 {
    return n
        .wrapping_add(alignment)
        .wrapping_sub(1)
        & !alignment.wrapping_sub(1);
}

unsafe extern "C" fn subtype_from_pf(subtype: *mut GUID, pf: *const DDPIXELFORMAT) {
    if (*pf).__bindgen_anon_1.dwRGBBitCount == 16 && (*pf).__bindgen_anon_2.dwRBitMask == 0x7c00 {
        *subtype = MEDIASUBTYPE_RGB555;
    } else if (*pf).__bindgen_anon_1.dwRGBBitCount == 16 && (*pf).__bindgen_anon_2.dwRBitMask == 0xf800 {
        *subtype = MEDIASUBTYPE_RGB565;
    } else if (*pf).__bindgen_anon_1.dwRGBBitCount == 24 {
        *subtype = MEDIASUBTYPE_RGB24;
    } else if (*pf).__bindgen_anon_1.dwRGBBitCount == 32 {
        *subtype = MEDIASUBTYPE_RGB32;
    } else if (*pf).__bindgen_anon_1.dwRGBBitCount == 8 && ((*pf).dwFlags & DDPF_PALETTEINDEXED8) != 0 {
        *subtype = MEDIASUBTYPE_RGB8;
    } else {
        FIXME!(
            "Unknown flags %#lx, bit count %lu.\n",
            (*pf).dwFlags,
            (*pf).__bindgen_anon_1.dwRGBBitCount
        );
    }
}

unsafe extern "C" fn set_mt_from_desc(
    mut mt: *mut AM_MEDIA_TYPE,
    mut format: *const DDSURFACEDESC,
    mut pitch: core::ffi::c_uint,
) {
    let mut videoinfo: *mut VIDEOINFO = CoTaskMemAlloc(
        core::mem::size_of::<VIDEOINFO>() as SIZE_T,
    ) as *mut VIDEOINFO;

    memset(
        mt as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<AM_MEDIA_TYPE>() as size_t,
    );
    (*mt).majortype = MEDIATYPE_Video;
    (*mt).formattype = FORMAT_VideoInfo;
    (*mt).cbFormat = core::mem::size_of::<VIDEOINFO>() as ULONG;
    (*mt).pbFormat = videoinfo as *mut BYTE;

    memset(
        videoinfo as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<VIDEOINFO>() as size_t,
    );
    SetRect(
        core::ptr::addr_of_mut!((*videoinfo).rcSource),
        0 as core::ffi::c_int,
        0 as core::ffi::c_int,
        (*format).dwWidth as core::ffi::c_int,
        (*format).dwHeight as core::ffi::c_int,
    );
    SetRect(
        core::ptr::addr_of_mut!((*videoinfo).rcTarget),
        0 as core::ffi::c_int,
        0 as core::ffi::c_int,
        (*format).dwWidth as core::ffi::c_int,
        (*format).dwHeight as core::ffi::c_int,
    );
    (*videoinfo).bmiHeader.biSize =
        core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    (*videoinfo).bmiHeader.biWidth = (pitch as DWORD)
        .wrapping_mul(8 as DWORD)
        .wrapping_div((*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount)
        as LONG;
    (*videoinfo).bmiHeader.biHeight = (*format).dwHeight.wrapping_neg() as LONG;
    (*videoinfo).bmiHeader.biBitCount =
        (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount as WORD;
    (*videoinfo).bmiHeader.biCompression = BI_RGB as DWORD;
    (*videoinfo).bmiHeader.biPlanes = 1 as WORD;
    (*videoinfo).bmiHeader.biSizeImage = align(
        pitch.wrapping_mul((*format).dwHeight as core::ffi::c_uint),
        4 as core::ffi::c_uint,
    ) as DWORD;

    (*mt).lSampleSize = (*videoinfo).bmiHeader.biSizeImage as ULONG;
    (*mt).bFixedSizeSamples = TRUE as BOOL;

    subtype_from_pf(
        core::ptr::addr_of_mut!((*mt).subtype),
        core::ptr::addr_of!((*format).ddpfPixelFormat),
    );

    if (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount
        == 16 as DWORD
        && (*format).ddpfPixelFormat.__bindgen_anon_2.dwRBitMask
            == 0xf800 as DWORD
    {
        (*videoinfo).bmiHeader.biCompression = BI_BITFIELDS as DWORD;
        (*videoinfo).__bindgen_anon_1.dwBitMasks[iRED as usize] =
            0xf800 as DWORD;
        (*videoinfo).__bindgen_anon_1.dwBitMasks[iGREEN as usize] =
            0x07e0 as DWORD;
        (*videoinfo).__bindgen_anon_1.dwBitMasks[iBLUE as usize] =
            0x001f as DWORD;
    } else if (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount
        == 8 as DWORD
        && (*format).ddpfPixelFormat.dwFlags
            & DDPF_PALETTEINDEXED8 as DWORD
            != 0
    {
        (*videoinfo).bmiHeader.biClrUsed = 256 as DWORD;
        /* FIXME: Translate the palette. */
    }
}

unsafe extern "system" fn ddrawstream_check_pixel_format(format: *const DDSURFACEDESC) -> HRESULT {
    if format.is_null() {
        return E_POINTER;
    }

    if (*format).dwSize as usize != core::mem::size_of::<DDSURFACEDESC>() as usize {
        return E_INVALIDARG;
    }

    if ((*format).dwFlags & (DDSD_PIXELFORMAT as DWORD)) != 0 {
        if (*format).ddpfPixelFormat.dwSize as usize
            != core::mem::size_of::<DDPIXELFORMAT>() as usize
        {
            WARN!(
                "Invalid size %#lx, returning DDERR_INVALIDSURFACETYPE.\n",
                (*format).ddpfPixelFormat.dwSize
            );
            return DDERR_INVALIDSURFACETYPE;
        }

        if ((*format).ddpfPixelFormat.dwFlags & (DDPF_FOURCC as DWORD)) != 0 {
            if (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount == 0 {
                WARN!("Invalid zero bit count, returning E_INVALIDARG.\n");
                return E_INVALIDARG;
            }
        } else {
            if ((*format).ddpfPixelFormat.dwFlags
                & ((DDPF_YUV
                    | DDPF_PALETTEINDEXED1
                    | DDPF_PALETTEINDEXED2
                    | DDPF_PALETTEINDEXED4
                    | DDPF_PALETTEINDEXEDTO8) as DWORD))
                != 0
            {
                WARN!(
                    "Rejecting flags %#lx.\n",
                    (*format).ddpfPixelFormat.dwFlags
                );
                return DDERR_INVALIDSURFACETYPE;
            }

            if ((*format).ddpfPixelFormat.dwFlags & (DDPF_RGB as DWORD)) == 0 {
                WARN!(
                    "Rejecting non-RGB flags %#lx.\n",
                    (*format).ddpfPixelFormat.dwFlags
                );
                return DDERR_INVALIDSURFACETYPE;
            }

            match (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount {
                8 => {
                    if ((*format).ddpfPixelFormat.dwFlags
                        & (DDPF_PALETTEINDEXED8 as DWORD))
                        == 0
                    {
                        WARN!("Rejecting non-palettized 8-bit format.\n");
                        return DDERR_INVALIDSURFACETYPE;
                    }
                }
                16 => {
                    if ((*format).ddpfPixelFormat.dwFlags
                        & (DDPF_PALETTEINDEXED8 as DWORD))
                        != 0
                    {
                        WARN!("Rejecting palettized 16-bit format.\n");
                        return DDERR_INVALIDSURFACETYPE;
                    }
                    if (((*format).ddpfPixelFormat.__bindgen_anon_2.dwRBitMask
                        != 0x7c00 as DWORD)
                        || ((*format).ddpfPixelFormat.__bindgen_anon_3.dwGBitMask
                            != 0x03e0 as DWORD)
                        || ((*format).ddpfPixelFormat.__bindgen_anon_4.dwBBitMask
                            != 0x001f as DWORD))
                        && (((*format).ddpfPixelFormat.__bindgen_anon_2.dwRBitMask
                            != 0xf800 as DWORD)
                            || ((*format).ddpfPixelFormat.__bindgen_anon_3.dwGBitMask
                                != 0x07e0 as DWORD)
                            || ((*format).ddpfPixelFormat.__bindgen_anon_4.dwBBitMask
                                != 0x001f as DWORD))
                    {
                        WARN!(
                            "Rejecting bit masks %08lx, %08lx, %08lx.\n",
                            (*format).ddpfPixelFormat.__bindgen_anon_2.dwRBitMask,
                            (*format).ddpfPixelFormat.__bindgen_anon_3.dwGBitMask,
                            (*format).ddpfPixelFormat.__bindgen_anon_4.dwBBitMask
                        );
                        return DDERR_INVALIDSURFACETYPE;
                    }
                }
                24 | 32 => {
                    if ((*format).ddpfPixelFormat.dwFlags
                        & (DDPF_PALETTEINDEXED8 as DWORD))
                        != 0
                    {
                        WARN!(
                            "Rejecting palettized %lu-bit format.\n",
                            (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount
                        );
                        return DDERR_INVALIDSURFACETYPE;
                    }
                    if ((*format).ddpfPixelFormat.__bindgen_anon_2.dwRBitMask
                        != 0xff0000 as DWORD)
                        || ((*format).ddpfPixelFormat.__bindgen_anon_3.dwGBitMask
                            != 0x00ff00 as DWORD)
                        || ((*format).ddpfPixelFormat.__bindgen_anon_4.dwBBitMask
                            != 0x0000ff as DWORD)
                    {
                        WARN!(
                            "Rejecting bit masks %08lx, %08lx, %08lx.\n",
                            (*format).ddpfPixelFormat.__bindgen_anon_2.dwRBitMask,
                            (*format).ddpfPixelFormat.__bindgen_anon_3.dwGBitMask,
                            (*format).ddpfPixelFormat.__bindgen_anon_4.dwBBitMask
                        );
                        return DDERR_INVALIDSURFACETYPE;
                    }
                }
                _ => {
                    WARN!(
                        "Unknown bit count %lu.\n",
                        (*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount
                    );
                    return DDERR_INVALIDSURFACETYPE;
                }
            }
        }
    }

    return S_OK;
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_SetFormat(iface: *mut IDirectDrawMediaStream, format: *const DDSURFACEDESC, palette: *mut IDirectDrawPalette) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    let mut old_format: format = core::mem::zeroed();
    let mut old_peer: *mut IPin = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !palette.is_null() {
        FIXME!("Setting palette is not yet supported.\n");
    }

    hr = ddrawstream_check_pixel_format(format);
    if hr < 0 {
        return hr;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    old_format = (*stream).format;
    (*stream).format.flags = (*format).dwFlags & (DDSD_WIDTH | DDSD_HEIGHT | DDSD_PIXELFORMAT) as DWORD;
    if (*format).dwFlags & (DDSD_WIDTH | DDSD_HEIGHT) as DWORD != 0 {
        (*stream).format.width = (*format).dwWidth;
        (*stream).format.height = (*format).dwHeight;
    }
    if (*format).dwFlags & DDSD_PIXELFORMAT as DWORD != 0 {
        (*stream).format.pf = (*format).ddpfPixelFormat;
    }

    if !(*stream).peer.is_null()
        && is_format_compatible(stream, old_format.width, old_format.height, core::ptr::addr_of_mut!(old_format.pf)) == 0
    {
        let mut new_mt: AM_MEDIA_TYPE = core::mem::zeroed();

        if (*stream).sample_refs > 0 {
            WARN!("Outstanding sample references, returning MS_E_SAMPLEALLOC.\n");
            (*stream).format = old_format;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
            return MS_E_SAMPLEALLOC;
        }

        set_mt_from_desc(
            core::ptr::addr_of_mut!(new_mt),
            format,
            ((*format).dwWidth as core::ffi::c_uint)
                .wrapping_mul((*format).ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount as core::ffi::c_uint)
                .wrapping_div(8 as core::ffi::c_uint),
        );

        if (*stream).using_private_allocator == 0
            || IPin_QueryAccept((*stream).peer, core::ptr::addr_of_mut!(new_mt)) != S_OK
        {
            let mut old_mt: AM_MEDIA_TYPE = core::mem::zeroed();

            /* Reconnect. */
            old_peer = (*stream).peer;
            IPin_AddRef(old_peer);
            CopyMediaType(core::ptr::addr_of_mut!(old_mt), core::ptr::addr_of_mut!((*stream).mt));

            IFilterGraph_Disconnect((*stream).graph, (*stream).peer);
            IFilterGraph_Disconnect((*stream).graph, core::ptr::addr_of_mut!((*stream).IPin_iface));
            hr = IFilterGraph_ConnectDirect(
                (*stream).graph,
                old_peer,
                core::ptr::addr_of_mut!((*stream).IPin_iface),
                core::ptr::null(),
            );
            if hr < 0 {
                (*stream).format = old_format;
                IFilterGraph_ConnectDirect(
                    (*stream).graph,
                    old_peer,
                    core::ptr::addr_of_mut!((*stream).IPin_iface),
                    core::ptr::addr_of_mut!(old_mt),
                );
                IPin_Release(old_peer);
                FreeMediaType(core::ptr::addr_of_mut!(old_mt));
                FreeMediaType(core::ptr::addr_of_mut!(new_mt));
                LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
                return DDERR_INVALIDSURFACETYPE;
            }
            FreeMediaType(core::ptr::addr_of_mut!(old_mt));
            IPin_Release(old_peer);
        }

        FreeMediaType(core::ptr::addr_of_mut!(new_mt));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_GetDirectDraw(
    iface: *mut IDirectDrawMediaStream,
    ddraw: *mut *mut IDirectDraw,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);

    TRACE!("stream %p, ddraw %p.\n", stream, ddraw);

    if ddraw.is_null() {
        return E_POINTER;
    }

    if (*stream).ddraw.is_null() {
        *ddraw = core::ptr::null_mut();
        return S_OK;
    }

    IDirectDraw_AddRef((*stream).ddraw);
    *ddraw = (*stream).ddraw;

    return S_OK;
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_SetDirectDraw(iface: *mut IDirectDrawMediaStream, ddraw: *mut IDirectDraw) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).sample_refs != 0 {
        let mut hr: HRESULT = if (*stream).ddraw == ddraw { S_OK } else { MS_E_SAMPLEALLOC };
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return hr;
    }

    if !(*stream).ddraw.is_null() {
        IDirectDraw_Release((*stream).ddraw);
    }

    if !ddraw.is_null() {
        IDirectDraw_AddRef(ddraw);
        (*stream).ddraw = ddraw;
    } else {
        (*stream).ddraw = core::ptr::null_mut();
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_CreateSample(
    iface: *mut IDirectDrawMediaStream,
    surface: *mut IDirectDrawSurface,
    rect: *const RECT,
    flags: DWORD,
    sample: *mut *mut IDirectDrawStreamSample,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);
    let mut hr: HRESULT;

    if surface.is_null() && !rect.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
    hr = ddrawstreamsample_create(stream, surface, rect, sample);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return hr;
}

unsafe extern "system" fn ddraw_IDirectDrawMediaStream_GetTimePerFrame(iface: *mut IDirectDrawMediaStream, frame_time: *mut STREAM_TIME) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IDirectDrawMediaStream(iface);

    TRACE!("stream %p, frame_time %p.\n", stream, frame_time);

    if frame_time.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return MS_E_NOSTREAM;
    }

    *frame_time = (*((*stream).mt.pbFormat as *mut VIDEOINFO)).AvgTimePerFrame as STREAM_TIME;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "C" fn impl_from_IEnumMediaTypes(iface: *mut IEnumMediaTypes) -> *mut enum_media_types {
    return CONTAINING_RECORD!(iface, enum_media_types, IEnumMediaTypes_iface);
}

unsafe extern "system" fn enum_media_types_QueryInterface(iface: *mut IEnumMediaTypes, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumMediaTypes)) != false
    {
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
        IAMMediaStream_Release(core::ptr::addr_of_mut!((*(*enum_media_types).stream).IAMMediaStream_iface));
        free(enum_media_types as *mut core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn enum_media_types_Next(iface: *mut IEnumMediaTypes, count: ULONG, mts: *mut *mut AM_MEDIA_TYPE, ret_count: *mut ULONG) -> HRESULT {
    let mut enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let mut format: *mut format = core::ptr::null_mut();
    let mut bytes_per_pixel: DWORD = 0;
    let mut subtype: *mut GUID = core::ptr::null_mut();

    if ret_count.is_null() {
        return E_POINTER;
    }

    if count != 0 && (*enum_media_types).index == 0 {
        format = &raw mut (*(*enum_media_types).stream).format;
        let ref mut fresh15 = *mts.offset(0 as isize);
        *fresh15 = CoTaskMemAlloc(core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T) as *mut AM_MEDIA_TYPE;
        memset(*mts.offset(0 as isize) as *mut core::ffi::c_void, 0, core::mem::size_of::<AM_MEDIA_TYPE>() as size_t);
        (**mts.offset(0 as isize)).majortype = MEDIATYPE_Video;
        if !(*(*enum_media_types).stream).peer.is_null() {
            (**mts.offset(0 as isize)).subtype = (*(*enum_media_types).stream).mt.subtype;
        } else if (*(*enum_media_types).stream).format.flags & DDSD_PIXELFORMAT != 0 {
            subtype_from_pf(&raw mut (**mts.offset(0 as isize)).subtype, &raw mut (*format).pf);
        } else {
            (**mts.offset(0 as isize)).subtype = MEDIASUBTYPE_RGB8;
        }

        (**mts.offset(0 as isize)).bFixedSizeSamples = (TRUE as i32);

        subtype = &raw mut (**mts.offset(0 as isize)).subtype;
        if IsEqualGUID!(subtype, &MEDIASUBTYPE_RGB8) != false {
            bytes_per_pixel = 1;
        }
        if IsEqualGUID!(subtype, &MEDIASUBTYPE_RGB555) != false
            || IsEqualGUID!(subtype, &MEDIASUBTYPE_RGB565) != false
        {
            bytes_per_pixel = 2;
        } else if IsEqualGUID!(subtype, &MEDIASUBTYPE_RGB24) != false {
            bytes_per_pixel = 3;
        } else if IsEqualGUID!(subtype, &MEDIASUBTYPE_RGB32) != false {
            bytes_per_pixel = 4;
        }

        (**mts.offset(0 as isize)).lSampleSize = (*format)
            .width
            .wrapping_mul((*format).height)
            .wrapping_mul(bytes_per_pixel) as ULONG;
        (*enum_media_types).index = (*enum_media_types).index.wrapping_add(1);
        *ret_count = 1;
        return if count == 1 { S_OK } else { S_FALSE };
    }

    *ret_count = 0;
    return if count != 0 { S_FALSE } else { S_OK };
}

unsafe extern "system" fn enum_media_types_Skip(iface: *mut IEnumMediaTypes, count: ULONG) -> HRESULT {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);

    (*enum_media_types).index = (*enum_media_types).index.wrapping_add(count);

    return S_OK;
}

unsafe extern "system" fn enum_media_types_Reset(iface: *mut IEnumMediaTypes) -> HRESULT {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);

    (*enum_media_types).index = 0;
    return S_OK;
}

unsafe extern "system" fn enum_media_types_Clone(
    iface: *mut IEnumMediaTypes,
    out: *mut *mut IEnumMediaTypes,
) -> HRESULT {
    let enum_media_types: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let mut object: *mut enum_media_types = core::ptr::null_mut();

    object = calloc(
        1,
        core::mem::size_of::<enum_media_types>(),
    ) as *mut enum_media_types;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumMediaTypes_iface.lpVtbl = &raw const enum_media_types_vtbl;
    (*object).refcount = 1;
    (*object).index = (*enum_media_types).index;
    (*object).stream = (*enum_media_types).stream;
    IAMMediaStream_AddRef(&raw mut (*(*object).stream).IAMMediaStream_iface);

    *out = &raw mut (*object).IEnumMediaTypes_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IPin(mut iface: *mut IPin) -> *mut ddraw_stream {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ddraw_stream, IPin_iface)) as *mut ddraw_stream;
}
unsafe extern "system" fn ddraw_sink_QueryInterface(
    mut iface: *mut IPin,
    iid: *const GUID,
    mut out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    return IAMMediaStream_QueryInterface(&raw mut (*stream).IAMMediaStream_iface, iid, out);
}

unsafe extern "system" fn ddraw_sink_AddRef(iface: *mut IPin) -> ULONG {
    let stream: *mut ddraw_stream = impl_from_IPin(iface);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}
unsafe extern "system" fn ddraw_sink_Release(iface: *mut IPin) -> ULONG {
    let stream: *mut ddraw_stream = impl_from_IPin(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}
unsafe extern "system" fn ddraw_sink_Connect(
    iface: *mut IPin,
    peer: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    WARN!("iface %p, peer %p, mt %p, unexpected call!\n", iface, peer, mt);
    E_UNEXPECTED
}

unsafe extern "system" fn ddraw_sink_ReceiveConnection(iface: *mut IPin, peer: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    let mut video_info: *const VIDEOINFOHEADER = core::ptr::null();
    let mut dir: PIN_DIRECTION = core::mem::zeroed();
    let mut width: DWORD = 0;
    let mut height: DWORD = 0;
    let mut pf: DDPIXELFORMAT = DDPIXELFORMAT {
        dwSize: (core::mem::size_of::<DDPIXELFORMAT>()) as _,
        ..core::mem::zeroed()
    };
    let mut hr: HRESULT = 0;

    strmbase_dump_media_type(mt);

    EnterCriticalSection(&raw mut (*stream).cs);

    if !(*stream).peer.is_null() {
        LeaveCriticalSection(&raw mut (*stream).cs);
        return VFW_E_ALREADY_CONNECTED;
    }

    if !IsEqualGUID!(&raw const (*mt).majortype, &raw const MEDIATYPE_Video)
        || !IsEqualGUID!(&raw const (*mt).formattype, &raw const FORMAT_VideoInfo)
    {
        LeaveCriticalSection(&raw mut (*stream).cs);
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    video_info = (*mt).pbFormat as *const VIDEOINFOHEADER;

    width = (*video_info).bmiHeader.biWidth as DWORD;
    height = abs((*video_info).bmiHeader.biHeight as i32) as DWORD;
    pf.dwFlags = DDPF_RGB;
    if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB8) {
        pf.dwFlags |= DDPF_PALETTEINDEXED8;
        pf.__bindgen_anon_1.dwRGBBitCount = 8;
    } else if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB555) {
        pf.__bindgen_anon_1.dwRGBBitCount = 16;
        pf.__bindgen_anon_2.dwRBitMask = 0x7c00;
        pf.__bindgen_anon_3.dwGBitMask = 0x03e0;
        pf.__bindgen_anon_4.dwBBitMask = 0x001f;
    } else if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB565) {
        pf.__bindgen_anon_1.dwRGBBitCount = 16;
        pf.__bindgen_anon_2.dwRBitMask = 0xf800;
        pf.__bindgen_anon_3.dwGBitMask = 0x07e0;
        pf.__bindgen_anon_4.dwBBitMask = 0x001f;
    } else if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB24) {
        pf.__bindgen_anon_1.dwRGBBitCount = 24;
        pf.__bindgen_anon_2.dwRBitMask = 0xff0000;
        pf.__bindgen_anon_3.dwGBitMask = 0x00ff00;
        pf.__bindgen_anon_4.dwBBitMask = 0x0000ff;
    } else if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB32) {
        pf.__bindgen_anon_1.dwRGBBitCount = 32;
        pf.__bindgen_anon_2.dwRBitMask = 0xff0000;
        pf.__bindgen_anon_3.dwGBitMask = 0x00ff00;
        pf.__bindgen_anon_4.dwBBitMask = 0x0000ff;
    } else {
        LeaveCriticalSection(&raw mut (*stream).cs);
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    if is_format_compatible(stream, width, height, &raw mut pf) == 0 {
        LeaveCriticalSection(&raw mut (*stream).cs);
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    IPin_QueryDirection(peer, &raw mut dir);
    if dir != PINDIR_OUTPUT {
        WARN!("Rejecting connection from input pin.\n");
        LeaveCriticalSection(&raw mut (*stream).cs);
        return VFW_E_INVALID_DIRECTION;
    }

    if (*video_info).bmiHeader.biHeight > 0 {
        let mut top_down_mt: AM_MEDIA_TYPE = core::mem::zeroed();
        CopyMediaType(&raw mut top_down_mt, mt);
        (*(top_down_mt.pbFormat as *mut VIDEOINFOHEADER)).bmiHeader.biHeight =
            height.wrapping_neg() as LONG;
        hr = IPin_QueryAccept(peer, &raw mut top_down_mt);
        FreeMediaType(&raw mut top_down_mt);
        if hr != S_OK {
            LeaveCriticalSection(&raw mut (*stream).cs);
            return VFW_E_TYPE_NOT_ACCEPTED;
        }
    }

    CopyMediaType(&raw mut (*stream).mt, mt);
    (*stream).peer = peer;
    IPin_AddRef((*stream).peer);

    (*stream).format.width = width;
    (*stream).format.height = height;
    if ((*stream).format.flags & DDSD_PIXELFORMAT) == 0 {
        (*stream).format.pf = pf;
    }

    LeaveCriticalSection(&raw mut (*stream).cs);

    return S_OK;
}

unsafe extern "system" fn ddraw_sink_Disconnect(iface: *mut IPin) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IPin(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        /* The MS documentation for IPin::Disconnect says to return S_FALSE
         * when not connected, but the MS implementation returns S_OK */
        return S_OK;
    }

    IPin_Release((*stream).peer);
    (*stream).peer = core::ptr::null_mut();
    FreeMediaType(core::ptr::addr_of_mut!((*stream).mt));
    memset(
        core::ptr::addr_of_mut!((*stream).mt) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<AM_MEDIA_TYPE>(),
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn ddraw_sink_ConnectedTo(iface: *mut IPin, peer: *mut *mut IPin) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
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

unsafe extern "system" fn ddraw_sink_ConnectionMediaType(iface: *mut IPin, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    let mut hr: HRESULT;

    TRACE!("stream %p, mt %p.\n", stream, mt);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if !(*stream).peer.is_null() {
        CopyMediaType(mt, core::ptr::addr_of_mut!((*stream).mt));
        hr = S_OK;
    } else {
        memset(
            mt as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<AM_MEDIA_TYPE>(),
        );
        hr = VFW_E_NOT_CONNECTED;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return hr;
}
unsafe extern "system" fn ddraw_sink_QueryPinInfo(iface: *mut IPin, info: *mut PIN_INFO) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IPin(iface);
    (*info).pFilter = (*stream).filter as *mut IBaseFilter;
    IBaseFilter_AddRef((*info).pFilter);
    (*info).dir = PINDIR_INPUT;
    wcscpy(
        core::ptr::addr_of_mut!((*info).achName) as *mut u16,
        core::ptr::addr_of!(sink_id) as *const u16,
    );
    return S_OK;
}
unsafe extern "system" fn ddraw_sink_QueryDirection(iface: *mut IPin, dir: *mut PIN_DIRECTION) -> HRESULT {
    WINE_TRACE!("iface %p, dir %p.\n", iface, dir);
    *dir = PINDIR_INPUT;
    return S_OK;
}

unsafe extern "system" fn ddraw_sink_QueryId(iface: *mut IPin, id: *mut *mut WCHAR) -> HRESULT {
    *id = CoTaskMemAlloc(core::mem::size_of::<[WCHAR; 40]>() as SIZE_T) as *mut WCHAR;
    if (*id).is_null() {
        return E_OUTOFMEMORY;
    }
    wcscpy(*id, core::ptr::addr_of!(sink_id) as *const WCHAR);
    return S_OK;
}

unsafe extern "system" fn ddraw_sink_QueryAccept(iface: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    let mut subtype: GUID = core::mem::zeroed();

    WINE_TRACE!("iface %p, mt %p.\n", iface, mt);

    if IsEqualGUID!(&raw const (*mt).majortype, &raw const MEDIATYPE_Video) == false
        || IsEqualGUID!(&raw const (*mt).formattype, &raw const FORMAT_VideoInfo) == false
        || (*((*mt).pbFormat as *mut VIDEOINFOHEADER)).bmiHeader.biHeight < 0
    {
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    if ((*stream).format.flags & DDSD_PIXELFORMAT) != 0 {
        subtype_from_pf(&raw mut subtype, &raw mut (*stream).format.pf);

        return if IsEqualGUID!(&raw const (*mt).subtype, &raw const subtype) != false {
            S_OK
        } else {
            VFW_E_TYPE_NOT_ACCEPTED
        };
    }

    if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB8) != false {
        return S_OK;
    }

    if (*stream).peer.is_null() {
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    if IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB555) != false
        || IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB565) != false
        || IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB24) != false
        || IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_RGB32) != false
    {
        return S_OK;
    }

    return VFW_E_TYPE_NOT_ACCEPTED;
}

unsafe extern "system" fn ddraw_sink_EnumMediaTypes(iface: *mut IPin, enum_media_types: *mut *mut IEnumMediaTypes) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    let mut object: *mut enum_media_types = core::ptr::null_mut();

    if enum_media_types.is_null() {
        return E_POINTER;
    }

    object = calloc(1 as usize, core::mem::size_of::<enum_media_types>()) as *mut enum_media_types;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumMediaTypes_iface.lpVtbl = core::ptr::addr_of!(enum_media_types_vtbl);
    (*object).refcount = 1;
    (*object).index = 0;
    (*object).stream = stream;
    IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));

    *enum_media_types = core::ptr::addr_of_mut!((*object).IEnumMediaTypes_iface);
    return S_OK;
}
unsafe extern "system" fn ddraw_sink_QueryInternalConnections(
    iface: *mut IPin,
    pins: *mut *mut IPin,
    count: *mut ULONG,
) -> HRESULT {
    // TRACE("iface %p, pins %p, count %p.\n", iface, pins, count);
    E_NOTIMPL
}

unsafe extern "system" fn ddraw_sink_EndOfStream(iface: *mut IPin) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IPin(iface);

    TRACE!("stream %p.\n", stream);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).eos != 0 || (*stream).flushing != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return E_FAIL;
    }

    (*stream).eos = (TRUE as i32);

    flush_update_queue(stream, MS_S_ENDOFSTREAM);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    /* Calling IMediaStreamFilter::EndOfStream() inside the critical section
     * would invert the locking order, so we must leave it first to avoid
     * the streaming thread deadlocking on the filter's critical section. */
    IMediaStreamFilter_EndOfStream((*stream).filter);

    return S_OK;
}
unsafe extern "system" fn ddraw_sink_BeginFlush(mut iface: *mut IPin) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    let mut cancel_eos: BOOL = 0;
    WINE_TRACE!("stream %p.\n", stream);
    EnterCriticalSection(&raw mut (*stream).cs);
    cancel_eos = (*stream).eos;
    (*stream).flushing = (TRUE as i32);
    (*stream).eos = (FALSE as i32);
    WakeConditionVariable(&raw mut (*stream).update_queued_cv);
    WakeAllConditionVariable(&raw mut (*stream).allocator_cv);
    LeaveCriticalSection(&raw mut (*stream).cs);
    /* Calling IMediaStreamFilter::Flush() inside the critical section would
     * invert the locking order, so we must leave it first to avoid the
     * application thread deadlocking on the filter's critical section. */
    IMediaStreamFilter_Flush((*stream).filter, cancel_eos);
    return S_OK;
}

unsafe extern "system" fn ddraw_sink_EndFlush(iface: *mut IPin) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    (*stream).flushing = (FALSE as i32);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn ddraw_sink_NewSegment(iface: *mut IPin, start: REFERENCE_TIME, stop: REFERENCE_TIME, rate: f64) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IPin(iface);
    WINE_TRACE!("stream %p, start %I64d, stop %I64d, rate %0.16e.\n", stream, start, stop, rate);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    (*stream).segment_start = start;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "C" fn impl_from_IMemAllocator(iface: *mut IMemAllocator) -> *mut ddraw_stream {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ddraw_stream, IMemAllocator_iface)) as *mut ddraw_stream;
}

unsafe extern "system" fn ddraw_mem_allocator_QueryInterface(iface: *mut IMemAllocator, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);
    return IAMMediaStream_QueryInterface(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), iid, out);
}
unsafe extern "system" fn ddraw_mem_allocator_AddRef(mut iface: *mut IMemAllocator) -> ULONG {
    let mut stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn ddraw_mem_allocator_Release(iface: *mut IMemAllocator) -> ULONG {
    let stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn ddraw_mem_allocator_SetProperties(iface: *mut IMemAllocator, req_props: *mut ALLOCATOR_PROPERTIES, ret_props: *mut ALLOCATOR_PROPERTIES) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);

    if (*req_props).cbAlign == 0 {
        return VFW_E_BADALIGN;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).committed {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return VFW_E_ALREADY_COMMITTED;
    }

    (*stream).buffer_count = max!((*req_props).cBuffers, 1);

    (*ret_props).cBuffers = (*stream).buffer_count;
    (*ret_props).cbBuffer = ((*stream).format.width.wrapping_mul((*stream).format.height).wrapping_mul((*stream).format.pf.__bindgen_anon_1.dwRGBBitCount) / 8) as LONG;
    (*ret_props).cbAlign = 1;
    (*ret_props).cbPrefix = 0;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn ddraw_mem_allocator_GetProperties(
    iface: *mut IMemAllocator,
    props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);

    EnterCriticalSection(&raw mut (*stream).cs);
    (*props).cBuffers = (*stream).buffer_count;
    (*props).cbBuffer = (*stream)
        .format
        .width
        .wrapping_mul((*stream).format.height)
        .wrapping_mul((*stream).format.pf.__bindgen_anon_1.dwRGBBitCount)
        .wrapping_div(8 as DWORD) as LONG;
    (*props).cbAlign = 1 as LONG;
    (*props).cbPrefix = 0 as LONG;
    LeaveCriticalSection(&raw mut (*stream).cs);

    return S_OK as HRESULT;
}

unsafe extern "system" fn ddraw_mem_allocator_Commit(iface: *mut IMemAllocator) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
    (*stream).committed = true;
    /* We have nothing to actually commit; all of our samples are created by
     * CreateSample(). */
    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "system" fn ddraw_mem_allocator_Decommit(iface: *mut IMemAllocator) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
    (*stream).committed = false;
    WakeAllConditionVariable(core::ptr::addr_of_mut!((*stream).allocator_cv));
    /* We have nothing to actually decommit; all of our samples are created by
     * CreateSample(). */
    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    return S_OK;
}

unsafe extern "C" fn get_pending_sample(stream: *mut ddraw_stream) -> *mut ddraw_sample {
    let mut sample: *mut ddraw_sample = CONTAINING_RECORD!((*stream).update_queue.next, ddraw_sample, entry);
    while &raw mut (*sample).entry != &raw mut (*stream).update_queue {
        if (*sample).media_sample_refcount == 0 {
            return sample;
        }
        sample = CONTAINING_RECORD!((*sample).entry.next, ddraw_sample, entry);
    }
    return core::ptr::null_mut();
}

unsafe extern "system" fn ddraw_mem_allocator_GetBuffer(iface: *mut IMemAllocator, ret_sample: *mut *mut IMediaSample, start: *mut REFERENCE_TIME, end: *mut REFERENCE_TIME, flags: DWORD) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);
    let mut sample: *mut ddraw_sample = core::mem::zeroed();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    while (*stream).committed && !((*stream).flushing != 0) && {
        sample = get_pending_sample(stream);
        sample.is_null()
    } {
        SleepConditionVariableCS(core::ptr::addr_of_mut!((*stream).allocator_cv), core::ptr::addr_of_mut!((*stream).cs), INFINITE);
    }

    if !(*stream).committed || (*stream).flushing != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return VFW_E_NOT_COMMITTED;
    }

    (*sample).surface_desc.dwSize = core::mem::size_of::<DDSURFACEDESC>() as DWORD;
    /* Don't pass the sample rect here; the upstream filter is expected to
     * deal with it. */
    if {
        hr = IDirectDrawSurface_Lock((*sample).surface, core::ptr::null_mut(), core::ptr::addr_of_mut!((*sample).surface_desc), DDLOCK_WAIT as DWORD, core::ptr::null_mut());
        hr < 0
    } {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return hr;
    }

    /* Only these fields are reset. */
    (*sample).sync_point = true;
    (*sample).discontinuity = false;

    (*sample).media_sample_refcount = 1;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    *ret_sample = core::ptr::addr_of_mut!((*sample).IMediaSample_iface);
    return S_OK;
}

unsafe extern "system" fn ddraw_mem_allocator_ReleaseBuffer(iface: *mut IMemAllocator, sample: *mut IMediaSample) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IMemAllocator(iface);
    let _ = sample;

    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IMemInputPin(iface: *mut IMemInputPin) -> *mut ddraw_stream {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ddraw_stream, IMemInputPin_iface))
        as *mut ddraw_stream;
}

unsafe extern "system" fn ddraw_meminput_QueryInterface(iface: *mut IMemInputPin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IMemInputPin(iface);
    return IAMMediaStream_QueryInterface(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface), iid, out);
}

unsafe extern "system" fn ddraw_meminput_AddRef(iface: *mut IMemInputPin) -> ULONG {
    let stream: *mut ddraw_stream = impl_from_IMemInputPin(iface);
    return IAMMediaStream_AddRef(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn ddraw_meminput_Release(iface: *mut IMemInputPin) -> ULONG {
    let stream: *mut ddraw_stream = impl_from_IMemInputPin(iface);
    return IAMMediaStream_Release(core::ptr::addr_of_mut!((*stream).IAMMediaStream_iface));
}

unsafe extern "system" fn ddraw_meminput_GetAllocator(iface: *mut IMemInputPin, allocator: *mut *mut IMemAllocator) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IMemInputPin(iface);
    TRACE!("stream %p, allocator %p.\n", stream, allocator);
    *allocator = core::ptr::addr_of_mut!((*stream).IMemAllocator_iface);
    IMemAllocator_AddRef(*allocator);
    return S_OK;
}

unsafe extern "system" fn ddraw_meminput_NotifyAllocator(iface: *mut IMemInputPin, allocator: *mut IMemAllocator, readonly: BOOL) -> HRESULT {
    let mut stream: *mut ddraw_stream = impl_from_IMemInputPin(iface);

    TRACE!("stream %p, allocator %p, readonly %d.\n", stream, allocator, readonly);

    if allocator.is_null() {
        return E_POINTER;
    }

    (*stream).using_private_allocator = (allocator == core::ptr::addr_of_mut!((*stream).IMemAllocator_iface)) as BOOL;

    return S_OK;
}
unsafe extern "system" fn ddraw_meminput_GetAllocatorRequirements(
    iface: *mut IMemInputPin,
    props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    // TRACE("iface %p, props %p.\n", iface, props);
    E_NOTIMPL
}

unsafe extern "C" fn get_update_sample(
    stream: *mut ddraw_stream,
    buffer: *mut IMediaSample,
) -> *mut ddraw_sample {
    let bitmap_info: *const BITMAPINFOHEADER =
        core::ptr::addr_of_mut!((*((*stream).mt.pbFormat as *mut VIDEOINFOHEADER)).bmiHeader) as *const BITMAPINFOHEADER;
    let mut start_stream_time: STREAM_TIME = 0;
    let mut end_stream_time: STREAM_TIME = 0;
    let mut start_time: REFERENCE_TIME = 0;
    let mut end_time: REFERENCE_TIME = 0;
    let mut sample: *mut ddraw_sample = core::ptr::null_mut::<ddraw_sample>();
    let mut top_down_pointer: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut top_down_stride: ::core::ffi::c_int = 0;
    let mut pointer: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut stride: ::core::ffi::c_int = 0;

    /* Is it any of the samples we gave out from GetBuffer()? */
    sample = ((*stream).update_queue.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(ddraw_sample, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut ddraw_sample;
    while core::ptr::addr_of_mut!((*sample).entry) != core::ptr::addr_of_mut!((*stream).update_queue) {
        if buffer == core::ptr::addr_of_mut!((*sample).IMediaSample_iface) {
            (*sample).update_hr = S_OK;
            return sample;
        }
        sample = ((*sample).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(ddraw_sample, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut ddraw_sample;
    }

    /* Find an unused sample and blit to it. */
    IMediaSample_GetPointer(buffer, core::ptr::addr_of_mut!(pointer));
    IMediaSample_GetTime(buffer, core::ptr::addr_of_mut!(start_time), core::ptr::addr_of_mut!(end_time));

    start_stream_time = (start_time + (*stream).segment_start) as STREAM_TIME;
    end_stream_time = (end_time + (*stream).segment_start) as STREAM_TIME;

    stride = ((((*bitmap_info).biWidth as ::core::ffi::c_int
        * (*bitmap_info).biBitCount as ::core::ffi::c_int
        + 31)
        & !31)
        / 8) as ::core::ffi::c_int;
    if (*bitmap_info).biHeight < 0 {
        top_down_stride = stride;
        top_down_pointer = pointer;
    } else {
        top_down_stride = -stride;
        top_down_pointer = pointer.offset(
            (stride * ((*bitmap_info).biHeight as ::core::ffi::c_int - 1))
                as isize,
        );
    }

    sample = get_pending_sample(stream);
    if !sample.is_null() {
        (*sample).update_hr = copy_sample(
            sample,
            top_down_stride,
            top_down_pointer,
            start_stream_time,
            end_stream_time,
        );
        return sample;
    }

    /* We don't have a sample yet. */
    return core::ptr::null_mut::<ddraw_sample>();
}

unsafe extern "system" fn ddraw_meminput_Receive(iface: *mut IMemInputPin, buffer: *mut IMediaSample) -> HRESULT {
    let stream: *mut ddraw_stream = impl_from_IMemInputPin(iface);
    let mut start_time: REFERENCE_TIME = 0;
    let mut end_time: REFERENCE_TIME = 0;
    let mut filter: *mut IMediaStreamFilter;
    let mut current_time: STREAM_TIME = core::mem::zeroed();

    IMediaSample_GetTime(buffer, core::ptr::addr_of_mut!(start_time), core::ptr::addr_of_mut!(end_time));

    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    if (*stream).state as core::ffi::c_uint == State_Stopped as core::ffi::c_int as core::ffi::c_uint {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return S_OK;
    }
    if (*stream).flushing != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
        return S_FALSE;
    }

    filter = (*stream).filter;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
    if S_OK == IMediaStreamFilter_GetCurrentStreamTime(filter, core::ptr::addr_of_mut!(current_time))
        && start_time >= current_time + 10000
    {
        IMediaStreamFilter_WaitUntil(filter, start_time);
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*stream).cs));

    loop {
        let mut sample: *mut ddraw_sample = core::ptr::null_mut::<ddraw_sample>();
        let mut qc: *mut IQualityControl = core::ptr::null_mut::<IQualityControl>();

        if (*stream).state as core::ffi::c_uint == State_Stopped as core::ffi::c_int as core::ffi::c_uint {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
            return S_OK;
        }
        if (*stream).flushing != 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
            return S_FALSE;
        }

        sample = get_update_sample(stream, buffer);
        if !sample.is_null() {
            if (*sample).continuous_update != 0 && ((*sample).update_hr) >= 0 {
                list_remove(core::ptr::addr_of_mut!((*sample).entry));
                list_add_tail(
                    core::ptr::addr_of_mut!((*(*sample).parent).update_queue),
                    core::ptr::addr_of_mut!((*sample).entry),
                );
            } else {
                remove_queued_update(sample);
            }

            if IMediaStreamFilter_GetCurrentStreamTime(filter, core::ptr::addr_of_mut!(current_time)) == S_OK
                && ((IPin_QueryInterface(
                    (*stream).peer,
                    core::ptr::addr_of!(IID_IQualityControl),
                    core::ptr::addr_of_mut!(qc) as *mut *mut core::ffi::c_void,
                )) >= 0)
            {
                let mut q: Quality = core::mem::zeroed();
                q.Type = Famine;
                q.Proportion = 1000;
                q.Late = current_time - start_time;
                q.TimeStamp = start_time;
                IQualityControl_Notify(qc, (*stream).filter as *mut IBaseFilter, q);
                IQualityControl_Release(qc);
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*stream).cs));
            return S_OK;
        }

        SleepConditionVariableCS(
            core::ptr::addr_of_mut!((*stream).update_queued_cv),
            core::ptr::addr_of_mut!((*stream).cs),
            INFINITE,
        );
    }
}
unsafe extern "system" fn ddraw_meminput_ReceiveMultiple(
    iface: *mut IMemInputPin,
    samples: *mut *mut IMediaSample,
    count: LONG,
    processed: *mut LONG,
) -> HRESULT {
    // FIXME("iface %p, samples %p, count %lu, processed %p, stub!\n", iface, samples, count, processed);
    E_NOTIMPL
}
unsafe extern "system" fn ddraw_meminput_ReceiveCanBlock(iface: *mut IMemInputPin) -> HRESULT {
    // TRACE("iface %p.\n", iface);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn ddraw_stream_create(mut outer: *mut IUnknown, mut out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut ddraw_stream = ::core::ptr::null_mut::<ddraw_stream>();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    object = calloc(
        1 as size_t,
        ::core::mem::size_of::<ddraw_stream>() as size_t,
    ) as *mut ddraw_stream;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IAMMediaStream_iface.lpVtbl =
        &raw const ddraw_IAMMediaStream_vtbl as *const IAMMediaStreamVtbl;
    (*object).IDirectDrawMediaStream_iface.lpVtbl =
        &raw const ddraw_IDirectDrawMediaStream_Vtbl as *const IDirectDrawMediaStreamVtbl;
    (*object).IMemInputPin_iface.lpVtbl = &raw const ddraw_meminput_vtbl;
    (*object).IMemAllocator_iface.lpVtbl = &raw const ddraw_mem_allocator_vtbl;
    (*object).IPin_iface.lpVtbl = &raw const ddraw_sink_vtbl;
    (*object).ref_ = 1;
    (*object).format.width = 100;
    (*object).format.height = 100;
    (*object).using_private_allocator = (TRUE as i32);
    InitializeConditionVariable(&raw mut (*object).allocator_cv);
    (*object).buffer_count = 1;
    InitializeCriticalSection(&raw mut (*object).cs);
    InitializeConditionVariable(&raw mut (*object).update_queued_cv);
    list_init(&raw mut (*object).update_queue);
    WINE_TRACE!("Created ddraw stream %p.\n", object);
    *out = &raw mut (*object).IAMMediaStream_iface as *mut ::core::ffi::c_void;
    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectDrawStreamSample(
    iface: *mut IDirectDrawStreamSample,
) -> *mut ddraw_sample {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(ddraw_sample, IDirectDrawStreamSample_iface),
    ) as *mut ddraw_sample;
}

unsafe extern "system" fn ddraw_sample_QueryInterface(
    iface: *mut IDirectDrawStreamSample,
    riid: REFIID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IStreamSample)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectDrawStreamSample)) != false
    {
        IDirectDrawStreamSample_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ret_iface = core::ptr::null_mut();

    ERR!(
        "(%p)->(%s,%p),not found\n",
        iface,
        debugstr_guid(riid),
        ret_iface
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn ddraw_sample_AddRef(iface: *mut IDirectDrawStreamSample) -> ULONG {
    let sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);
    let mut ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*sample).ref_) as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn ddraw_sample_Release(iface: *mut IDirectDrawStreamSample) -> ULONG {
    let sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*sample).ref_)) as ULONG;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("(%p)->(): new ref = %lu\n", iface, ref_0);
    }

    if ref_0 == 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

        if (*sample).pending {
            remove_queued_update(sample);
        }

        while (*sample).media_sample_refcount != 0 {
            SleepConditionVariableCS(
                core::ptr::addr_of_mut!((*(*sample).parent).allocator_cv),
                core::ptr::addr_of_mut!((*(*sample).parent).cs),
                INFINITE,
            );
        }

        (*(*sample).parent).sample_refs -= 1;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

        if !(*sample).mmstream.is_null() {
            IMultiMediaStream_Release((*sample).mmstream);
        }
        IAMMediaStream_Release(core::ptr::addr_of_mut!((*(*sample).parent).IAMMediaStream_iface));

        if !(*sample).surface.is_null() {
            IDirectDrawSurface_Release((*sample).surface);
        }
        free(sample as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn ddraw_sample_GetMediaStream(
    iface: *mut IDirectDrawStreamSample,
    media_stream: *mut *mut IMediaStream,
) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);

    WINE_TRACE!("sample %p, media_stream %p.\n", sample, media_stream);

    if media_stream.is_null() {
        return E_POINTER;
    }

    IAMMediaStream_AddRef(&raw mut (*(*sample).parent).IAMMediaStream_iface);
    *media_stream = &raw mut (*(*sample).parent).IAMMediaStream_iface as *mut IMediaStream;

    return S_OK;
}

unsafe extern "system" fn ddraw_sample_GetSampleTimes(
    iface: *mut IDirectDrawStreamSample,
    start_time: *mut STREAM_TIME,
    end_time: *mut STREAM_TIME,
    current_time: *mut STREAM_TIME,
) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);

    TRACE!(
        "sample %p, start_time %p, end_time %p, current_time %p.\n",
        sample,
        start_time,
        end_time,
        current_time
    );

    if !current_time.is_null() {
        IMediaStreamFilter_GetCurrentStreamTime(
            (*(*sample).parent).filter,
            current_time as *mut REFERENCE_TIME,
        );
    }

    if !start_time.is_null() {
        *start_time = (*sample).start_time;
    }
    if !end_time.is_null() {
        *end_time = (*sample).end_time;
    }

    return S_OK;
}
unsafe extern "system" fn ddraw_sample_SetSampleTimes(
    iface: *mut IDirectDrawStreamSample,
    start_time: *const STREAM_TIME,
    end_time: *const STREAM_TIME,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p): stub\n", iface, start_time, end_time);
    E_NOTIMPL
}
unsafe extern "system" fn ddraw_sample_Update(
    iface: *mut IDirectDrawStreamSample,
    flags: DWORD,
    event: HANDLE,
    apc_func: PAPCFUNC,
    apc_data: DWORD,
) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);

    TRACE!(
        "sample %p, flags %#lx, event %p, apc_func %p, apc_data %#lx.\n",
        sample,
        flags,
        event,
        apc_func,
        apc_data
    );

    if !event.is_null() && apc_func.is_some() {
        return E_INVALIDARG;
    }

    if apc_func.is_some() {
        FIXME!("APC support is not implemented!\n");
        return E_NOTIMPL;
    }

    EnterCriticalSection(&raw mut (*(*sample).parent).cs);

    if (*(*sample).parent).state as ::core::ffi::c_uint
        != State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        LeaveCriticalSection(&raw mut (*(*sample).parent).cs);
        return MS_E_NOTRUNNING;
    }
    if (*(*sample).parent).peer.is_null() || (*(*sample).parent).eos != 0 {
        (*sample).update_hr = MS_S_ENDOFSTREAM;
        LeaveCriticalSection(&raw mut (*(*sample).parent).cs);
        return MS_S_ENDOFSTREAM;
    }
    if (*sample).pending || (*sample).media_sample_refcount != 0 {
        LeaveCriticalSection(&raw mut (*(*sample).parent).cs);
        return MS_E_BUSY;
    }

    (*sample).continuous_update = (((flags & SSUPDATE_ASYNC) != 0)
        && ((flags & SSUPDATE_CONTINUOUS) != 0)) as BOOL;

    (*sample).update_hr = MS_S_NOUPDATE;
    (*sample).pending = true;
    (*sample).external_event = event;
    list_add_tail(
        &raw mut (*(*sample).parent).update_queue,
        &raw mut (*sample).entry,
    );
    WakeConditionVariable(&raw mut (*(*sample).parent).update_queued_cv);
    WakeConditionVariable(&raw mut (*(*sample).parent).allocator_cv);

    if (flags & SSUPDATE_ASYNC) != 0 || !event.is_null() {
        LeaveCriticalSection(&raw mut (*(*sample).parent).cs);
        return MS_S_PENDING;
    }

    while (*sample).pending || (*sample).media_sample_refcount != 0 {
        SleepConditionVariableCS(
            &raw mut (*sample).update_cv,
            &raw mut (*(*sample).parent).cs,
            INFINITE,
        );
    }

    LeaveCriticalSection(&raw mut (*(*sample).parent).cs);

    (*sample).update_hr
}

unsafe extern "system" fn ddraw_sample_CompletionStatus(
    iface: *mut IDirectDrawStreamSample,
    flags: DWORD,
    milliseconds: DWORD,
) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);
    let mut hr: HRESULT;

    TRACE!(
        "sample %p, flags %#lx, milliseconds %lu.\n",
        sample,
        flags,
        milliseconds
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    if (*sample).pending || (*sample).media_sample_refcount != 0 {
        if (flags & (COMPSTAT_NOUPDATEOK | COMPSTAT_ABORT)) != 0 {
            if (*sample).media_sample_refcount == 0 {
                remove_queued_update(sample);
            }
        } else if (flags & COMPSTAT_WAIT) != 0 {
            let start_time: DWORD = GetTickCount();
            let mut elapsed: DWORD = 0;
            (*sample).continuous_update = (FALSE as i32);
            while ((*sample).pending || (*sample).media_sample_refcount != 0)
                && elapsed < milliseconds
            {
                let sleep_time: DWORD = milliseconds.wrapping_sub(elapsed);
                if SleepConditionVariableCS(
                    core::ptr::addr_of_mut!((*sample).update_cv),
                    core::ptr::addr_of_mut!((*(*sample).parent).cs),
                    sleep_time,
                ) == 0
                {
                    break;
                }
                elapsed = GetTickCount().wrapping_sub(start_time);
            }
        }
    }

    if (*sample).pending || (*sample).media_sample_refcount != 0 {
        hr = MS_S_PENDING;
    } else {
        hr = (*sample).update_hr;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return hr;
}

unsafe extern "system" fn ddraw_sample_GetSurface(iface: *mut IDirectDrawStreamSample, ddraw_surface: *mut *mut IDirectDrawSurface, rect: *mut RECT) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IDirectDrawStreamSample(iface);

    if !ddraw_surface.is_null() {
        *ddraw_surface = (*sample).surface;
        if !(*ddraw_surface).is_null() {
            IDirectDrawSurface_AddRef(*ddraw_surface);
        }
    }

    if !rect.is_null() {
        *rect = (*sample).rect;
    }

    return S_OK;
}
unsafe extern "system" fn ddraw_sample_SetRect(
    iface: *mut IDirectDrawStreamSample,
    rect: *const RECT,
) -> HRESULT {
    // FIXME("(%p)->(%p): stub\n", iface, rect);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IMediaSample(iface: *mut IMediaSample) -> *mut ddraw_sample {
    return CONTAINING_RECORD!(iface, ddraw_sample, IMediaSample_iface);
}
unsafe extern "system" fn media_sample_QueryInterface(iface: *mut IMediaSample, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    if IsEqualIID!(iid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(iid, core::ptr::addr_of!(IID_IMediaSample)) != 0
    {
        IMediaSample_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn media_sample_AddRef(iface: *mut IMediaSample) -> ULONG {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    let mut refcount: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    (*sample).media_sample_refcount = (*sample).media_sample_refcount.wrapping_add(1);
    refcount = (*sample).media_sample_refcount as ULONG;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    WINE_TRACE!("%p increasing refcount to %lu.\n", sample, refcount);

    return refcount;
}

unsafe extern "system" fn media_sample_Release(iface: *mut IMediaSample) -> ULONG {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    let mut refcount: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    /* This is not InterlockedDecrement(), because it's used in GetBuffer()
     * among other functions and therefore needs to be protected by the CS
     * anyway. */
    (*sample).media_sample_refcount = (*sample).media_sample_refcount.wrapping_sub(1);
    refcount = (*sample).media_sample_refcount;

    if refcount == 0
    {
        IDirectDrawSurface_Unlock((*sample).surface, core::ptr::null_mut());
        (*sample).needs_mt = false;

        WakeConditionVariable(core::ptr::addr_of_mut!((*sample).update_cv));

        /* This sample is not released back to the pool if it's no longer
         * pending an update.
         *
         * Use WakeAll, even though we're only releasing one sample, because we
         * also potentially need to wake up a thread stuck in
         * IDirectDrawStreamSample::Release().
         * This is arguably wasteful, but in practice we're unlikely to have
         * more than one thread in GetBuffer() at a time anyway. */
        if (*sample).pending
        {
            WakeAllConditionVariable(core::ptr::addr_of_mut!((*(*sample).parent).allocator_cv));
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    return refcount;
}

unsafe extern "C" fn get_sample_size(mut sample: *mut ddraw_sample) -> ::core::ffi::c_uint {
    return ((*sample).surface_desc.__bindgen_anon_1.lPitch as ::core::ffi::c_uint)
        .wrapping_mul((*sample).surface_desc.dwHeight as ::core::ffi::c_uint);
}

unsafe extern "system" fn media_sample_GetPointer(iface: *mut IMediaSample, data: *mut *mut BYTE) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    *data = (*sample).surface_desc.lpSurface as *mut BYTE;
    return S_OK;
}

unsafe extern "system" fn media_sample_GetSize(iface: *mut IMediaSample) -> LONG {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    return get_sample_size(sample) as LONG;
}

unsafe extern "system" fn media_sample_GetTime(iface: *mut IMediaSample, start: *mut REFERENCE_TIME, end: *mut REFERENCE_TIME) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    *start = (*sample).start_time;
    *end = (*sample).end_time;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return S_OK;
}

unsafe extern "system" fn media_sample_SetTime(iface: *mut IMediaSample, start: *mut REFERENCE_TIME, end: *mut REFERENCE_TIME) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    if !start.is_null() {
        (*sample).start_time = *start as STREAM_TIME;
    }
    if !end.is_null() {
        (*sample).end_time = *end as STREAM_TIME;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return S_OK;
}

unsafe extern "system" fn media_sample_IsSyncPoint(iface: *mut IMediaSample) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    hr = if (*sample).sync_point { S_OK } else { S_FALSE };
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return hr;
}
unsafe extern "system" fn media_sample_SetSyncPoint(iface: *mut IMediaSample, sync_point: BOOL) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    TRACE!("sample %p, sync_point %d.\n", sample, sync_point);

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    (*sample).sync_point = sync_point != 0;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return S_OK;
}

unsafe extern "system" fn media_sample_IsPreroll(iface: *mut IMediaSample) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    hr = if (*sample).preroll { S_OK } else { S_FALSE };
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return hr;
}

unsafe extern "system" fn media_sample_SetPreroll(iface: *mut IMediaSample, preroll: BOOL) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    WINE_TRACE!("sample %p, preroll %d.\n", sample, preroll);
    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    (*sample).preroll = preroll != 0;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return S_OK;
}
unsafe extern "system" fn media_sample_GetActualDataLength(iface: *mut IMediaSample) -> LONG {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/amstream/ddrawstream.c\0"
                as *const u8 as *const i8,
            b"media_sample_GetActualDataLength\0" as *const u8 as *const i8,
            2360i32,
            b"sample %p.\n\0" as *const u8 as *const i8,
            sample,
        );
    }
    return get_sample_size(sample) as LONG;
}

unsafe extern "system" fn media_sample_SetActualDataLength(iface: *mut IMediaSample, length: LONG) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    return if length as u32 == get_sample_size(sample) { S_OK } else { E_FAIL };
}

unsafe extern "system" fn media_sample_GetMediaType(iface: *mut IMediaSample, ret_mt: *mut *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    let mut video_info: *mut VIDEOINFOHEADER = core::ptr::null_mut();

    TRACE!("sample %p, ret_mt %p.\n", sample, ret_mt);

    if !(*sample).needs_mt {
        *ret_mt = core::ptr::null_mut();
        return S_FALSE;
    }

    /* Note that this usually matches the media type we pass to QueryAccept(),
     * but not if there's a sub-rect.
     * That's amstream just breaking the DirectShow rules.
     * The type we pass to QueryAccept() just uses the size of the sub-rect for
     * everything. The type we return from GetMediaType() uses the size of the
     * surface for everything except rcSource/rcTarget. */
    *ret_mt = CoTaskMemAlloc((core::mem::size_of::<AM_MEDIA_TYPE>()) as SIZE_T) as *mut AM_MEDIA_TYPE;
    if (*ret_mt).is_null() {
        return E_OUTOFMEMORY;
    }
    set_mt_from_desc(
        *ret_mt,
        core::ptr::addr_of_mut!((*sample).surface_desc),
        (*sample).surface_desc.__bindgen_anon_1.lPitch as core::ffi::c_uint,
    );
    video_info = (**ret_mt).pbFormat as *mut VIDEOINFOHEADER;
    SetRect(
        core::ptr::addr_of_mut!((*video_info).rcSource),
        0,
        0,
        (*sample).rect.right - (*sample).rect.left,
        (*sample).rect.bottom - (*sample).rect.top,
    );
    (*video_info).rcTarget = (*sample).rect;
    return S_OK;
}

unsafe extern "system" fn media_sample_SetMediaType(iface: *mut IMediaSample, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    FIXME!("sample %p, mt %p, stub!\n", sample, mt);
    strmbase_dump_media_type(mt);
    return E_NOTIMPL;
}

unsafe extern "system" fn media_sample_IsDiscontinuity(iface: *mut IMediaSample) -> HRESULT {
    let sample: *mut ddraw_sample = impl_from_IMediaSample(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    hr = if (*sample).discontinuity { S_OK } else { S_FALSE };
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return hr;
}

unsafe extern "system" fn media_sample_SetDiscontinuity(iface: *mut IMediaSample, discontinuity: BOOL) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));
    (*sample).discontinuity = discontinuity != 0;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*sample).parent).cs));

    return S_OK;
}

unsafe extern "system" fn media_sample_GetMediaTime(iface: *mut IMediaSample, start: *mut LONGLONG, end: *mut LONGLONG) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    TRACE!("sample %p, start %p, end %p, not implemented.\n", sample, start, end);

    return E_NOTIMPL;
}

unsafe extern "system" fn media_sample_SetMediaTime(iface: *mut IMediaSample, start: *mut LONGLONG, end: *mut LONGLONG) -> HRESULT {
    let mut sample: *mut ddraw_sample = impl_from_IMediaSample(iface);

    TRACE!("sample %p, start %p, end %p, not implemented.\n", sample, start, end);

    return E_NOTIMPL;
}

unsafe extern "C" fn ddrawstreamsample_create(
    mut parent: *mut ddraw_stream,
    mut surface: *mut IDirectDrawSurface,
    mut rect: *const RECT,
    mut ddraw_stream_sample: *mut *mut IDirectDrawStreamSample,
) -> HRESULT {
    let mut object: *mut ddraw_sample = ::core::ptr::null_mut::<ddraw_sample>();
    let mut desc: DDSURFACEDESC = ::core::mem::zeroed::<DDSURFACEDESC>();
    let mut hr: HRESULT = 0;

    TRACE!("(%p)\n", ddraw_stream_sample);

    if !surface.is_null() {
        desc.dwSize = ::core::mem::size_of::<DDSURFACEDESC>() as DWORD;
        hr = IDirectDrawSurface_GetSurfaceDesc(surface, &raw mut desc);
        if hr < 0 {
            return hr;
        }

        if !rect.is_null() {
            desc.dwWidth = ((*rect).right - (*rect).left) as DWORD;
            desc.dwHeight = ((*rect).bottom - (*rect).top) as DWORD;
        }

        hr = IDirectDrawMediaStream_SetFormat(
            &raw mut (*parent).IDirectDrawMediaStream_iface,
            &raw mut desc,
            ::core::ptr::null_mut::<IDirectDrawPalette>(),
        );
        if hr < 0 {
            return hr;
        }
    }

    object = calloc(
        1,
        ::core::mem::size_of::<ddraw_sample>(),
    ) as *mut ddraw_sample;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirectDrawStreamSample_iface.lpVtbl =
        &raw const DirectDrawStreamSample_Vtbl as *const IDirectDrawStreamSampleVtbl;
    (*object).IMediaSample_iface.lpVtbl = &raw const media_sample_vtbl as *const IMediaSampleVtbl;
    (*object).ref_ = 1;
    (*object).parent = parent;
    (*object).mmstream = (*parent).parent;
    (*object).needs_mt = true;
    InitializeConditionVariable(&raw mut (*object).update_cv);
    IAMMediaStream_AddRef(&raw mut (*parent).IAMMediaStream_iface);
    if !(*object).mmstream.is_null() {
        IMultiMediaStream_AddRef((*object).mmstream);
    }
    (*parent).sample_refs += 1;

    if !surface.is_null() {
        (*object).surface = surface;
        IDirectDrawSurface_AddRef(surface);

        if !rect.is_null() {
            (*object).rect = *rect;
        } else {
            SetRect(
                &raw mut (*object).rect,
                0,
                0,
                desc.dwWidth as ::core::ffi::c_int,
                desc.dwHeight as ::core::ffi::c_int,
            );
        }
    } else {
        let mut ddraw: *mut IDirectDraw = ::core::ptr::null_mut::<IDirectDraw>();

        hr = IDirectDrawMediaStream_GetDirectDraw(
            &raw mut (*parent).IDirectDrawMediaStream_iface,
            &raw mut ddraw,
        );
        if hr < 0 {
            IDirectDrawStreamSample_Release(&raw mut (*object).IDirectDrawStreamSample_iface);
            return hr;
        }

        desc.dwSize = ::core::mem::size_of::<DDSURFACEDESC>() as DWORD;
        desc.dwFlags = (DDSD_CAPS
            | DDSD_HEIGHT
            | DDSD_WIDTH
            | DDSD_PIXELFORMAT) as DWORD;
        desc.dwHeight = (*parent).format.height;
        desc.dwWidth = (*parent).format.width;
        if ((*parent).format.flags & (DDSD_PIXELFORMAT as DWORD)) != 0 {
            desc.ddpfPixelFormat = (*parent).format.pf;
        } else {
            desc.ddpfPixelFormat.dwSize = ::core::mem::size_of::<DDPIXELFORMAT>() as DWORD;
            desc.ddpfPixelFormat.dwFlags = DDPF_RGB as DWORD;
            desc.ddpfPixelFormat.__bindgen_anon_1.dwRGBBitCount = 32 as DWORD;
            desc.ddpfPixelFormat.__bindgen_anon_2.dwRBitMask = 0xff0000 as DWORD;
            desc.ddpfPixelFormat.__bindgen_anon_3.dwGBitMask = 0x00ff00 as DWORD;
            desc.ddpfPixelFormat.__bindgen_anon_4.dwBBitMask = 0x0000ff as DWORD;
            desc.ddpfPixelFormat.__bindgen_anon_5.dwRGBAlphaBitMask =
                0 as DWORD;
        }
        desc.ddsCaps.dwCaps = (DDSCAPS_SYSTEMMEMORY | DDSCAPS_OFFSCREENPLAIN) as DWORD;
        desc.lpSurface = ::core::ptr::null_mut::<::core::ffi::c_void>() as LPVOID;

        hr = IDirectDraw_CreateSurface(
            ddraw,
            &raw mut desc,
            &raw mut (*object).surface,
            ::core::ptr::null_mut::<IUnknown>(),
        );
        IDirectDraw_Release(ddraw);
        if hr < 0 {
            ERR!("failed to create surface, 0x%08lx\n", hr);
            IDirectDrawStreamSample_Release(&raw mut (*object).IDirectDrawStreamSample_iface);
            return hr;
        }

        SetRect(
            &raw mut (*object).rect,
            0,
            0,
            desc.dwWidth as ::core::ffi::c_int,
            desc.dwHeight as ::core::ffi::c_int,
        );
    }

    *ddraw_stream_sample = &raw mut (*object).IDirectDrawStreamSample_iface;

    return S_OK;
}

// COM vtable tables — generated from ddrawstream.c by vtbl_gen.py
/// ddrawstream.c:426 `static const IAMMediaStreamVtbl ddraw_IAMMediaStream_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddraw_IAMMediaStream_vtbl: IAMMediaStreamVtbl = IAMMediaStreamVtbl {
    QueryInterface: Some(ddraw_IAMMediaStream_QueryInterface),
    AddRef: Some(ddraw_IAMMediaStream_AddRef),
    Release: Some(ddraw_IAMMediaStream_Release),
    GetMultiMediaStream: Some(ddraw_IAMMediaStream_GetMultiMediaStream),
    GetInformation: Some(ddraw_IAMMediaStream_GetInformation),
    SetSameFormat: Some(ddraw_IAMMediaStream_SetSameFormat),
    AllocateSample: Some(ddraw_IAMMediaStream_AllocateSample),
    CreateSharedSample: Some(ddraw_IAMMediaStream_CreateSharedSample),
    SendEndOfStream: Some(ddraw_IAMMediaStream_SendEndOfStream),
    Initialize: Some(ddraw_IAMMediaStream_Initialize),
    SetState: Some(ddraw_IAMMediaStream_SetState),
    JoinAMMultiMediaStream: Some(ddraw_IAMMediaStream_JoinAMMultiMediaStream),
    JoinFilter: Some(ddraw_IAMMediaStream_JoinFilter),
    JoinFilterGraph: Some(ddraw_IAMMediaStream_JoinFilterGraph),
};

/// ddrawstream.c:898 `static const IDirectDrawMediaStreamVtbl ddraw_IDirectDrawMediaStream_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ddraw_IDirectDrawMediaStream_Vtbl: IDirectDrawMediaStreamVtbl = IDirectDrawMediaStreamVtbl {
    QueryInterface: Some(ddraw_IDirectDrawMediaStream_QueryInterface),
    AddRef: Some(ddraw_IDirectDrawMediaStream_AddRef),
    Release: Some(ddraw_IDirectDrawMediaStream_Release),
    GetMultiMediaStream: Some(ddraw_IDirectDrawMediaStream_GetMultiMediaStream),
    GetInformation: Some(ddraw_IDirectDrawMediaStream_GetInformation),
    SetSameFormat: Some(ddraw_IDirectDrawMediaStream_SetSameFormat),
    AllocateSample: Some(ddraw_IDirectDrawMediaStream_AllocateSample),
    CreateSharedSample: Some(ddraw_IDirectDrawMediaStream_CreateSharedSample),
    SendEndOfStream: Some(ddraw_IDirectDrawMediaStream_SendEndOfStream),
    GetFormat: Some(ddraw_IDirectDrawMediaStream_GetFormat),
    SetFormat: Some(ddraw_IDirectDrawMediaStream_SetFormat),
    GetDirectDraw: Some(ddraw_IDirectDrawMediaStream_GetDirectDraw),
    SetDirectDraw: Some(ddraw_IDirectDrawMediaStream_SetDirectDraw),
    CreateSample: Some(ddraw_IDirectDrawMediaStream_CreateSample),
    GetTimePerFrame: Some(ddraw_IDirectDrawMediaStream_GetTimePerFrame),
};

/// ddrawstream.c:1062 `static const IEnumMediaTypesVtbl enum_media_types_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_media_types_vtbl: IEnumMediaTypesVtbl = IEnumMediaTypesVtbl {
    QueryInterface: Some(enum_media_types_QueryInterface),
    AddRef: Some(enum_media_types_AddRef),
    Release: Some(enum_media_types_Release),
    Next: Some(enum_media_types_Next),
    Skip: Some(enum_media_types_Skip),
    Reset: Some(enum_media_types_Reset),
    Clone: Some(enum_media_types_Clone),
};

/// ddrawstream.c:1471 `static const IPinVtbl ddraw_sink_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddraw_sink_vtbl: IPinVtbl = IPinVtbl {
    QueryInterface: Some(ddraw_sink_QueryInterface),
    AddRef: Some(ddraw_sink_AddRef),
    Release: Some(ddraw_sink_Release),
    Connect: Some(ddraw_sink_Connect),
    ReceiveConnection: Some(ddraw_sink_ReceiveConnection),
    Disconnect: Some(ddraw_sink_Disconnect),
    ConnectedTo: Some(ddraw_sink_ConnectedTo),
    ConnectionMediaType: Some(ddraw_sink_ConnectionMediaType),
    QueryPinInfo: Some(ddraw_sink_QueryPinInfo),
    QueryDirection: Some(ddraw_sink_QueryDirection),
    QueryId: Some(ddraw_sink_QueryId),
    QueryAccept: Some(ddraw_sink_QueryAccept),
    EnumMediaTypes: Some(ddraw_sink_EnumMediaTypes),
    QueryInternalConnections: Some(ddraw_sink_QueryInternalConnections),
    EndOfStream: Some(ddraw_sink_EndOfStream),
    BeginFlush: Some(ddraw_sink_BeginFlush),
    EndFlush: Some(ddraw_sink_EndFlush),
    NewSegment: Some(ddraw_sink_NewSegment),
};

/// ddrawstream.c:1660 `static const IMemAllocatorVtbl ddraw_mem_allocator_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddraw_mem_allocator_vtbl: IMemAllocatorVtbl = IMemAllocatorVtbl {
    QueryInterface: Some(ddraw_mem_allocator_QueryInterface),
    AddRef: Some(ddraw_mem_allocator_AddRef),
    Release: Some(ddraw_mem_allocator_Release),
    SetProperties: Some(ddraw_mem_allocator_SetProperties),
    GetProperties: Some(ddraw_mem_allocator_GetProperties),
    Commit: Some(ddraw_mem_allocator_Commit),
    Decommit: Some(ddraw_mem_allocator_Decommit),
    GetBuffer: Some(ddraw_mem_allocator_GetBuffer),
    ReleaseBuffer: Some(ddraw_mem_allocator_ReleaseBuffer),
};

/// ddrawstream.c:1871 `static const IMemInputPinVtbl ddraw_meminput_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddraw_meminput_vtbl: IMemInputPinVtbl = IMemInputPinVtbl {
    QueryInterface: Some(ddraw_meminput_QueryInterface),
    AddRef: Some(ddraw_meminput_AddRef),
    Release: Some(ddraw_meminput_Release),
    GetAllocator: Some(ddraw_meminput_GetAllocator),
    NotifyAllocator: Some(ddraw_meminput_NotifyAllocator),
    GetAllocatorRequirements: Some(ddraw_meminput_GetAllocatorRequirements),
    Receive: Some(ddraw_meminput_Receive),
    ReceiveMultiple: Some(ddraw_meminput_ReceiveMultiple),
    ReceiveCanBlock: Some(ddraw_meminput_ReceiveCanBlock),
};

/// ddrawstream.c:2157 `static const IDirectDrawStreamSampleVtbl DirectDrawStreamSample_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectDrawStreamSample_Vtbl: IDirectDrawStreamSampleVtbl = IDirectDrawStreamSampleVtbl {
    QueryInterface: Some(ddraw_sample_QueryInterface),
    AddRef: Some(ddraw_sample_AddRef),
    Release: Some(ddraw_sample_Release),
    GetMediaStream: Some(ddraw_sample_GetMediaStream),
    GetSampleTimes: Some(ddraw_sample_GetSampleTimes),
    SetSampleTimes: Some(ddraw_sample_SetSampleTimes),
    Update: Some(ddraw_sample_Update),
    CompletionStatus: Some(ddraw_sample_CompletionStatus),
    GetSurface: Some(ddraw_sample_GetSurface),
    SetRect: Some(ddraw_sample_SetRect),
};

/// ddrawstream.c:2458 `static const IMediaSampleVtbl media_sample_vtbl`  (slot order: rust:types_amd64.rs)
pub static media_sample_vtbl: IMediaSampleVtbl = IMediaSampleVtbl {
    QueryInterface: Some(media_sample_QueryInterface),
    AddRef: Some(media_sample_AddRef),
    Release: Some(media_sample_Release),
    GetPointer: Some(media_sample_GetPointer),
    GetSize: Some(media_sample_GetSize),
    GetTime: Some(media_sample_GetTime),
    SetTime: Some(media_sample_SetTime),
    IsSyncPoint: Some(media_sample_IsSyncPoint),
    SetSyncPoint: Some(media_sample_SetSyncPoint),
    IsPreroll: Some(media_sample_IsPreroll),
    SetPreroll: Some(media_sample_SetPreroll),
    GetActualDataLength: Some(media_sample_GetActualDataLength),
    SetActualDataLength: Some(media_sample_SetActualDataLength),
    GetMediaType: Some(media_sample_GetMediaType),
    SetMediaType: Some(media_sample_SetMediaType),
    IsDiscontinuity: Some(media_sample_IsDiscontinuity),
    SetDiscontinuity: Some(media_sample_SetDiscontinuity),
    GetMediaTime: Some(media_sample_GetMediaTime),
    SetMediaTime: Some(media_sample_SetMediaTime),
};
