use crate::amstream::audiostream::audio_stream_create;
use crate::amstream::ddrawstream::ddraw_stream_create;
use crate::amstream::filter::event;
use crate::amstream::filter::filter;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_08E65B2DF2FA: [u16; 7] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_58EFE40BD8FF: [u16; 18] = [
    0x004Du16, 0x0065, 0x0064, 0x0069, 0x0061, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061,
    0x006D, 0x0046, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct multimedia_stream {
    pub IAMMultiMediaStream_iface: IAMMultiMediaStream,
    pub ref_: LONG,
    pub graph: *mut IGraphBuilder,
    pub media_seeking: *mut IMediaSeeking,
    pub media_control: *mut IMediaControl,
    pub filter: *mut IMediaStreamFilter,
    pub ipin: *mut IPin,
    pub initialized: BOOL,
    pub type_: STREAM_TYPE,
    pub event: OAEVENT,
    pub state: STREAM_STATE,
}

pub type Pmultimedia_stream = *mut multimedia_stream;


// WINE_DEFAULT_DEBUG_CHANNEL(quartz)

unsafe extern "C" fn impl_from_IAMMultiMediaStream(
    iface: *mut IAMMultiMediaStream,
) -> *mut multimedia_stream {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(multimedia_stream, IAMMultiMediaStream_iface),
    ) as *mut multimedia_stream;
}

unsafe extern "system" fn multimedia_stream_QueryInterface(
    iface: *mut IAMMultiMediaStream,
    riid: *const GUID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMultiMediaStream))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAMMultiMediaStream))
    {
        IAMMultiMediaStream_AddRef(iface);
        *ppvObject = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    ERR!(
        "(%p)->(%s,%p),not found\n",
        This,
        debugstr_guid(riid),
        ppvObject
    );

    return E_NOINTERFACE;
}

unsafe extern "system" fn multimedia_stream_AddRef(iface: *mut IAMMultiMediaStream) -> ULONG {
    let mut This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn multimedia_stream_Release(iface: *mut IAMMultiMediaStream) -> ULONG {
    let This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        if !(*This).ipin.is_null() {
            IPin_Release((*This).ipin);
        }
        IMediaStreamFilter_Release((*This).filter);
        IMediaStreamFilter_Release((*This).filter);
        if !(*This).media_seeking.is_null() {
            IMediaSeeking_Release((*This).media_seeking);
        }
        if !(*This).media_control.is_null() {
            IMediaControl_Release((*This).media_control);
        }
        if !(*This).graph.is_null() {
            IGraphBuilder_Release((*This).graph);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn multimedia_stream_GetInformation(
    iface: *mut IAMMultiMediaStream,
    pdwFlags: *mut DWORD,
    pStreamType: *mut STREAM_TYPE,
) -> HRESULT {
    let mut This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    FIXME!(
        "(%p/%p)->(%p,%p) stub!\n",
        This,
        iface,
        pdwFlags,
        pStreamType
    );

    return E_NOTIMPL;
}
unsafe extern "system" fn multimedia_stream_GetMediaStream(
    mut iface: *mut IAMMultiMediaStream,
    id: REFMSPID,
    mut stream: *mut *mut IMediaStream,
) -> HRESULT {
    let mut mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    WINE_TRACE!("mmstream %p, id %s, stream %p.\n", mmstream, debugstr_guid(id as *const _GUID), stream);
    return IMediaStreamFilter_GetMediaStream((*mmstream).filter, id, stream);
}

unsafe extern "system" fn multimedia_stream_EnumMediaStreams(
    iface: *mut IAMMultiMediaStream,
    index: LONG,
    stream: *mut *mut IMediaStream,
) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    TRACE!("mmstream %p, index %ld, stream %p.\n", mmstream, index, stream);

    return IMediaStreamFilter_EnumMediaStreams((*mmstream).filter, index, stream);
}

unsafe extern "system" fn multimedia_stream_GetState(iface: *mut IAMMultiMediaStream, state: *mut STREAM_STATE) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    *state = (*mmstream).state;

    return S_OK;
}

unsafe extern "system" fn multimedia_stream_SetState(iface: *mut IAMMultiMediaStream, new_state: STREAM_STATE) -> HRESULT {
    let This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    let mut hr: HRESULT = E_INVALIDARG;

    TRACE!("(%p/%p)->(%u)\n", This, iface, new_state);

    if new_state == STREAMSTATE_RUN {
        hr = IMediaControl_Run((*This).media_control);
        if hr >= 0 {
            let mut state: FILTER_STATE = INFINITE;
            IMediaControl_GetState(
                (*This).media_control,
                INFINITE as LONG,
                core::ptr::addr_of_mut!(state) as *mut OAFilterState,
            );
            hr = S_OK;
        }
    } else if new_state == STREAMSTATE_STOP {
        hr = IMediaControl_Stop((*This).media_control);
    }

    if hr >= 0 {
        (*This).state = new_state;
    }

    return hr;
}

unsafe extern "system" fn multimedia_stream_GetTime(iface: *mut IAMMultiMediaStream, time: *mut STREAM_TIME) -> HRESULT {
    let mut stream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    return IMediaStreamFilter_GetCurrentStreamTime((*stream).filter, time as *mut REFERENCE_TIME);
}

unsafe extern "system" fn multimedia_stream_GetDuration(iface: *mut IAMMultiMediaStream, duration: *mut STREAM_TIME) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    if (*mmstream).media_seeking.is_null() {
        return E_NOINTERFACE;
    }

    if IMediaSeeking_GetDuration((*mmstream).media_seeking, duration as *mut LONGLONG) != S_OK {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn multimedia_stream_Seek(iface: *mut IAMMultiMediaStream, seek_time: STREAM_TIME) -> HRESULT {
    let mut seek_time = seek_time;
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    return IMediaSeeking_SetPositions((*mmstream).media_seeking, &mut seek_time as *mut STREAM_TIME as *mut LONGLONG, AM_SEEKING_AbsolutePositioning as DWORD, core::ptr::null_mut::<LONGLONG>(), AM_SEEKING_NoPositioning as DWORD);
}

unsafe extern "system" fn multimedia_stream_GetEndOfStream(iface: *mut IAMMultiMediaStream, eos: *mut HANDLE) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    if eos.is_null() {
        return E_POINTER;
    }

    *eos = (*mmstream).event as HANDLE;

    return S_OK;
}

unsafe extern "C" fn create_graph(mut mmstream: *mut multimedia_stream, mut graph: *mut IGraphBuilder) -> HRESULT {
    let mut eventsrc: *mut IMediaEventEx = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    if !graph.is_null() {
        (*mmstream).graph = graph;
        IGraphBuilder_AddRef((*mmstream).graph);
    } else {
        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_FilterGraph),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER as DWORD,
            core::ptr::addr_of!(IID_IGraphBuilder),
            core::ptr::addr_of_mut!((*mmstream).graph) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            return hr;
        }
    }

    hr = IGraphBuilder_QueryInterface(
        (*mmstream).graph,
        core::ptr::addr_of!(IID_IMediaSeeking),
        core::ptr::addr_of_mut!((*mmstream).media_seeking) as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IGraphBuilder_QueryInterface(
            (*mmstream).graph,
            core::ptr::addr_of!(IID_IMediaControl),
            core::ptr::addr_of_mut!((*mmstream).media_control) as *mut *mut core::ffi::c_void,
        );
    }
    if hr >= 0 {
        hr = IGraphBuilder_AddFilter(
            (*mmstream).graph,
            (*mmstream).filter as *mut IBaseFilter,
            RUSTCONV_WSTR_58EFE40BD8FF.as_ptr(),
        );
    }
    if hr >= 0 {
        hr = IGraphBuilder_QueryInterface(
            (*mmstream).graph,
            core::ptr::addr_of!(IID_IMediaEventEx),
            core::ptr::addr_of_mut!(eventsrc) as *mut *mut core::ffi::c_void,
        );
    }
    if hr >= 0 {
        hr = IMediaEventEx_GetEventHandle(eventsrc, core::ptr::addr_of_mut!((*mmstream).event));
        if hr >= 0 {
            hr = IMediaEventEx_SetNotifyFlags(eventsrc, AM_MEDIAEVENT_NONOTIFY as LONG);
        }
        IMediaEventEx_Release(eventsrc);
    }

    if hr < 0 {
        if !(*mmstream).media_seeking.is_null() {
            IMediaSeeking_Release((*mmstream).media_seeking);
        }
        (*mmstream).media_seeking = core::ptr::null_mut();
        if !(*mmstream).media_control.is_null() {
            IMediaControl_Release((*mmstream).media_control);
        }
        (*mmstream).media_control = core::ptr::null_mut();
        if !(*mmstream).graph.is_null() {
            IGraphBuilder_Release((*mmstream).graph);
        }
        (*mmstream).graph = core::ptr::null_mut();
    }

    return hr;
}

unsafe extern "system" fn multimedia_stream_Initialize(
    iface: *mut IAMMultiMediaStream,
    type_0: STREAM_TYPE,
    flags: DWORD,
    graph: *mut IGraphBuilder,
) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    let mut hr: HRESULT = 0;

    if !graph.is_null() && !(*mmstream).graph.is_null() {
        WARN!("Graph already initialized, returning E_INVALIDARG.\n");
        return E_INVALIDARG;
    }

    if (*mmstream).initialized != 0 && type_0 != (*mmstream).type_ {
        WARN!(
            "Attempt to change type from %u, returning E_INVALIDARG.\n",
            (*mmstream).type_
        );
        return E_INVALIDARG;
    }

    if !graph.is_null() && {
        hr = create_graph(mmstream, graph);
        hr < 0
    } {
        return hr;
    }

    (*mmstream).type_ = type_0;
    (*mmstream).initialized = (TRUE as i32);

    return S_OK;
}

unsafe extern "system" fn multimedia_stream_GetFilterGraph(iface: *mut IAMMultiMediaStream, graph: *mut *mut IGraphBuilder) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    if graph.is_null() {
        return E_POINTER;
    }

    if !(*mmstream).graph.is_null() {
        *graph = (*mmstream).graph;
        IGraphBuilder_AddRef(*graph);
    } else {
        *graph = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "system" fn multimedia_stream_GetFilter(
    iface: *mut IAMMultiMediaStream,
    filter: *mut *mut IMediaStreamFilter,
) -> HRESULT {
    let mmstream: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    if filter.is_null() {
        return E_POINTER;
    }

    *filter = (*mmstream).filter;
    IMediaStreamFilter_AddRef(*filter);

    return S_OK;
}

unsafe extern "C" fn add_stream(mmstream: *mut multimedia_stream, stream: *mut IAMMediaStream, ret_stream: *mut *mut IMediaStream) {
    IMediaStreamFilter_AddMediaStream((*mmstream).filter, stream);
    IAMMediaStream_JoinAMMultiMediaStream(stream, core::ptr::addr_of_mut!((*mmstream).IAMMultiMediaStream_iface));
    if !ret_stream.is_null() {
        *ret_stream = stream as *mut IMediaStream;
        IMediaStream_AddRef(*ret_stream);
    }
}

unsafe extern "system" fn multimedia_stream_AddMediaStream(iface: *mut IAMMultiMediaStream, stream_object: *mut IUnknown, PurposeId: *const MSPID, dwFlags: DWORD, ret_stream: *mut *mut IMediaStream) -> HRESULT {
    let This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    let mut hr: HRESULT;
    let mut pStream: *mut IAMMediaStream = core::ptr::null_mut();
    let mut stream: *mut IMediaStream = core::ptr::null_mut();

    TRACE!("mmstream %p, stream_object %p, id %s, flags %#lx, ret_stream %p.\n", This, stream_object, debugstr_guid(PurposeId), dwFlags, ret_stream);

    if IMediaStreamFilter_GetMediaStream((*This).filter, PurposeId, core::ptr::addr_of_mut!(stream)) == S_OK
    {
        IMediaStream_Release(stream);
        return MS_E_PURPOSEID;
    }

    if (*This).graph.is_null() {
        hr = create_graph(This, core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }
    }

    if (dwFlags & AMMSF_ADDDEFAULTRENDERER) != 0
    {
        let mut dsound_render: *mut IBaseFilter = core::ptr::null_mut();

        if !ret_stream.is_null() {
            return E_INVALIDARG;
        }

        if IsEqualGUID!(PurposeId, core::ptr::addr_of!(MSPID_PrimaryAudio)) == false
        {
            WARN!("AMMSF_ADDDEFAULTRENDERER requested with id %s, returning MS_E_PURPOSEID.\n", debugstr_guid(PurposeId));
            return MS_E_PURPOSEID;
        }

        hr = CoCreateInstance(core::ptr::addr_of!(CLSID_DSoundRender), core::ptr::null_mut(),
                CLSCTX_INPROC_SERVER, core::ptr::addr_of!(IID_IBaseFilter), core::ptr::addr_of_mut!(dsound_render) as *mut *mut core::ffi::c_void);
        if hr >= 0
        {
            hr = IGraphBuilder_AddFilter((*This).graph, dsound_render, core::ptr::null::<u16>());
            IBaseFilter_Release(dsound_render);
        }
        return hr;
    }

    if !stream_object.is_null() {
        hr = IUnknown_QueryInterface(stream_object, core::ptr::addr_of!(IID_IAMMediaStream), core::ptr::addr_of_mut!(pStream) as *mut *mut core::ffi::c_void);
        if hr >= 0
        {
            let mut stream_id: MSPID = core::mem::zeroed();
            hr = IAMMediaStream_GetInformation(pStream, core::ptr::addr_of_mut!(stream_id), core::ptr::null_mut());
            if hr >= 0
            {
                if IsEqualGUID!(PurposeId, core::ptr::addr_of!(stream_id)) != false
                {
                    add_stream(This, pStream, ret_stream);
                    hr = S_OK;
                }
                else
                {
                    hr = MS_E_PURPOSEID;
                }
            }

            IAMMediaStream_Release(pStream);

            return hr;
        }
    }

    if IsEqualGUID!(PurposeId, core::ptr::addr_of!(MSPID_PrimaryVideo)) != false {
        hr = ddraw_stream_create(core::ptr::null_mut(), core::ptr::addr_of_mut!(pStream) as *mut *mut core::ffi::c_void);
    } else if IsEqualGUID!(PurposeId, core::ptr::addr_of!(MSPID_PrimaryAudio)) != false {
        hr = audio_stream_create(core::ptr::null_mut(), core::ptr::addr_of_mut!(pStream) as *mut *mut core::ffi::c_void);
    } else {
        return MS_E_PURPOSEID;
    }

    if hr < 0 {
        return hr;
    }

    hr = IAMMediaStream_Initialize(pStream, stream_object, dwFlags, PurposeId, (*This).type_);
    if hr < 0
    {
        IAMMediaStream_Release(pStream);
        return hr;
    }

    add_stream(This, pStream, ret_stream);
    IAMMediaStream_Release(pStream);

    return S_OK;
}

unsafe extern "system" fn multimedia_stream_OpenFile(
    iface: *mut IAMMultiMediaStream,
    filename: *const WCHAR,
    flags: DWORD,
) -> HRESULT {
    let This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    let mut ret: HRESULT = S_OK;
    let mut BaseFilter: *mut IBaseFilter = core::ptr::null_mut();
    let mut EnumPins: *mut IEnumPins = core::ptr::null_mut();
    let mut ipin: *mut IPin = core::mem::zeroed();
    let mut pin_direction: PIN_DIRECTION = 0 as PIN_DIRECTION;

    TRACE!(
        "(%p/%p)->(%s,%lx)\n",
        This,
        iface,
        debugstr_w(filename),
        flags
    );

    if filename.is_null() {
        return E_POINTER;
    }

    /* If Initialize was not called before, we do it here */
    if (*This).graph.is_null() {
        ret = IAMMultiMediaStream_Initialize(
            iface,
            STREAMTYPE_READ,
            0,
            core::ptr::null_mut(),
        );
        if ret >= 0 {
            ret = create_graph(This, core::ptr::null_mut());
        }
    }

    if ret >= 0 {
        ret = IGraphBuilder_AddSourceFilter(
            (*This).graph,
            filename,
            RUSTCONV_WSTR_08E65B2DF2FA.as_ptr(),
            core::ptr::addr_of_mut!(BaseFilter),
        );
    }

    if ret >= 0 {
        ret = IBaseFilter_EnumPins(BaseFilter, core::ptr::addr_of_mut!(EnumPins));
    }

    if ret >= 0 {
        ret = IEnumPins_Next(
            EnumPins,
            1,
            core::ptr::addr_of_mut!(ipin),
            core::ptr::null_mut(),
        );
    }

    if ret >= 0 {
        ret = IPin_QueryDirection(ipin, core::ptr::addr_of_mut!(pin_direction));
        if ret == S_OK
            && pin_direction as core::ffi::c_uint == PINDIR_OUTPUT as core::ffi::c_uint
        {
            (*This).ipin = ipin;
        }
    }

    if ret >= 0 && (flags & AMMSF_NORENDER) == 0 {
        let mut graph: *mut IFilterGraph2 = core::ptr::null_mut();

        ret = IGraphBuilder_QueryInterface(
            (*This).graph,
            core::ptr::addr_of!(IID_IFilterGraph2),
            core::ptr::addr_of_mut!(graph) as *mut *mut core::ffi::c_void,
        );
        if ret >= 0 {
            let renderflags: DWORD = if (flags & AMMSF_RENDERALLSTREAMS) != 0 {
                0
            } else {
                AM_RENDEREX_RENDERTOEXISTINGRENDERERS
            } as DWORD;

            ret = IFilterGraph2_RenderEx(
                graph,
                (*This).ipin,
                renderflags,
                core::ptr::null_mut(),
            );
            if ret == VFW_E_CANNOT_RENDER {
                ret = VFW_E_CANNOT_CONNECT;
            } else if ret == VFW_S_PARTIAL_RENDER {
                ret = S_OK;
            }

            IFilterGraph2_Release(graph);
        } else {
            FIXME!(
                "Failed to get IFilterGraph2 interface, hr %#lx.\n",
                ret
            );
            ret = IGraphBuilder_Render((*This).graph, (*This).ipin);
        }
    }

    if ret >= 0 && (flags & AMMSF_NOCLOCK) != 0 {
        let mut media_filter: *mut IMediaFilter = core::ptr::null_mut();

        ret = IGraphBuilder_QueryInterface(
            (*This).graph,
            core::ptr::addr_of!(IID_IMediaFilter),
            core::ptr::addr_of_mut!(media_filter) as *mut *mut core::ffi::c_void,
        );
        if ret >= 0 {
            ret = IMediaFilter_SetSyncSource(media_filter, core::ptr::null_mut());
            IMediaFilter_Release(media_filter);
        }
    }

    IMediaStreamFilter_SupportSeeking(
        (*This).filter,
        ((*This).type_ == STREAMTYPE_READ) as core::ffi::c_int,
    );

    if ret >= 0 && (flags & AMMSF_RUN) != 0 {
        ret = IAMMultiMediaStream_SetState(iface, STREAMSTATE_RUN);
    }

    if !EnumPins.is_null() {
        IEnumPins_Release(EnumPins);
    }
    if !BaseFilter.is_null() {
        IBaseFilter_Release(BaseFilter);
    }
    return ret;
}

unsafe extern "system" fn multimedia_stream_OpenMoniker(
    iface: *mut IAMMultiMediaStream,
    pCtx: *mut IBindCtx,
    pMoniker: *mut IMoniker,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);
    FIXME!(
        "(%p/%p)->(%p,%p,%lx) stub!\n",
        This,
        iface,
        pCtx,
        pMoniker,
        dwFlags
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn multimedia_stream_Render(iface: *mut IAMMultiMediaStream, dwFlags: DWORD) -> HRESULT {
    let This: *mut multimedia_stream = impl_from_IAMMultiMediaStream(iface);

    if dwFlags != AMMSF_NOCLOCK {
        return E_INVALIDARG;
    }

    return IGraphBuilder_Render((*This).graph, (*This).ipin);
}
#[no_mangle]
pub unsafe extern "C" fn multimedia_stream_create(outer: *mut IUnknown, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut multimedia_stream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    object = calloc(1 as usize, core::mem::size_of::<multimedia_stream>() as usize) as *mut multimedia_stream;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IAMMultiMediaStream_iface.lpVtbl = core::ptr::addr_of!(multimedia_stream_vtbl);
    (*object).ref_ = 1 as LONG;

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_MediaStreamFilter),
        core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IMediaStreamFilter),
        core::ptr::addr_of_mut!((*object).filter) as *mut LPVOID,
    );
    if hr < 0 {
        ERR!("Failed to create stream filter, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    /* The stream takes an additional reference to the filter. */
    IMediaStreamFilter_AddRef((*object).filter);

    *out = core::ptr::addr_of_mut!((*object).IAMMultiMediaStream_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from multimedia.c by vtbl_gen.py
/// multimedia.c:534 `static const IAMMultiMediaStreamVtbl multimedia_stream_vtbl`  (slot order: rust:types_amd64.rs)
pub static multimedia_stream_vtbl: IAMMultiMediaStreamVtbl = IAMMultiMediaStreamVtbl {
    QueryInterface: Some(multimedia_stream_QueryInterface),
    AddRef: Some(multimedia_stream_AddRef),
    Release: Some(multimedia_stream_Release),
    GetInformation: Some(multimedia_stream_GetInformation),
    GetMediaStream: Some(multimedia_stream_GetMediaStream),
    EnumMediaStreams: Some(multimedia_stream_EnumMediaStreams),
    GetState: Some(multimedia_stream_GetState),
    SetState: Some(multimedia_stream_SetState),
    GetTime: Some(multimedia_stream_GetTime),
    GetDuration: Some(multimedia_stream_GetDuration),
    Seek: Some(multimedia_stream_Seek),
    GetEndOfStreamEventHandle: Some(multimedia_stream_GetEndOfStream),
    Initialize: Some(multimedia_stream_Initialize),
    GetFilterGraph: Some(multimedia_stream_GetFilterGraph),
    GetFilter: Some(multimedia_stream_GetFilter),
    AddMediaStream: Some(multimedia_stream_AddMediaStream),
    OpenFile: Some(multimedia_stream_OpenFile),
    OpenMoniker: Some(multimedia_stream_OpenMoniker),
    Render: Some(multimedia_stream_Render),
};
