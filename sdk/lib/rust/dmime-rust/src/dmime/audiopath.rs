use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug channel declaration, handled by the crate's debug-channel macro.

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct audio_path_pchannel_to_buffer {
    pub entry: list,
    pub header: DMUS_IO_PCHANNELTOBUFFER_HEADER,
    pub guids: [GUID; 0],
}

const _: () = assert!(
    core::mem::size_of::<audio_path_pchannel_to_buffer>()
        == core::mem::offset_of!(audio_path_pchannel_to_buffer, guids)
);

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct audio_path_port_config {
    pub entry: list,
    pub header: DMUS_IO_PORTCONFIG_HEADER,
    pub params: DMUS_PORTPARAMS8,
    pub pchannel_to_buffer_entries: list,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct audio_path_config {
    pub IUnknown_iface: IUnknown,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub port_config_entries: list,
}

unsafe extern "C" fn impl_from_IDirectMusicAudioPath(iface: *mut IDirectMusicAudioPath) -> *mut IDirectMusicAudioPathImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IDirectMusicAudioPathImpl, IDirectMusicAudioPath_iface)) as *mut IDirectMusicAudioPathImpl;
}

unsafe extern "C" fn impl_from_IPersistStream(mut iface: *mut IPersistStream) -> *mut audio_path_config {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(audio_path_config, dmobj.IPersistStream_iface),
    ) as *mut audio_path_config;
}
#[no_mangle]
pub unsafe extern "C" fn set_audiopath_perf_pointer(iface: *mut IDirectMusicAudioPath, performance: *mut IDirectMusicPerformance8) {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    (*This).pPerf = performance;
}
#[no_mangle]
pub unsafe extern "C" fn set_audiopath_dsound_buffer(iface: *mut IDirectMusicAudioPath, buffer: *mut IDirectSoundBuffer) {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    (*This).pDSBuffer = buffer;
}
#[no_mangle]
pub unsafe extern "C" fn set_audiopath_primary_dsound_buffer(iface: *mut IDirectMusicAudioPath, buffer: *mut IDirectSoundBuffer) {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    (*This).pPrimary = buffer;
}

unsafe extern "system" fn IDirectMusicAudioPathImpl_QueryInterface(iface: *mut IDirectMusicAudioPath, riid: *const GUID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);

    *ppobj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicAudioPath)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppobj = core::ptr::addr_of_mut!((*This).IDirectMusicAudioPath_iface) as *mut core::ffi::c_void;
    }

    if !(*ppobj).is_null() {
        IUnknown_AddRef(*ppobj as *mut IUnknown);
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ppobj);
    return E_NOINTERFACE;
}
unsafe extern "system" fn IDirectMusicAudioPathImpl_AddRef(iface: *mut IDirectMusicAudioPath) -> ULONG {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}

unsafe extern "system" fn IDirectMusicAudioPathImpl_Release(iface: *mut IDirectMusicAudioPath) -> ULONG {
    let This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if !(*This).pPrimary.is_null() {
            IDirectSoundBuffer_Release((*This).pPrimary);
        }
        if !(*This).pDSBuffer.is_null() {
            IDirectSoundBuffer_Release((*This).pDSBuffer);
        }
        (*This).pPerf = core::ptr::null_mut();
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn IDirectMusicAudioPathImpl_GetObjectInPath(iface: *mut IDirectMusicAudioPath, dwPChannel: DWORD, dwStage: DWORD, dwBuffer: DWORD, guidObject: *const GUID, dwIndex: DWORD, iidInterface: *const GUID, ppObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    let mut hr: HRESULT = 0;

    match dwStage {
        DMUS_PATH_BUFFER => {
            if !(*This).pDSBuffer.is_null() {
                if IsEqualIID!(iidInterface, &raw const IID_IUnknown) != 0
                    || IsEqualIID!(iidInterface, &raw const IID_IDirectSoundBuffer) != 0
                    || IsEqualIID!(iidInterface, &raw const IID_IDirectSoundBuffer8) != 0
                    || IsEqualIID!(iidInterface, &raw const IID_IDirectSound3DBuffer) != 0
                {
                    return IDirectSoundBuffer_QueryInterface((*This).pDSBuffer, iidInterface, ppObject);
                }

                WARN!("Unsupported interface %s\n", debugstr_dmguid(iidInterface));
                *ppObject = core::ptr::null_mut();
                return E_NOINTERFACE;
            }
            // break
        }

        DMUS_PATH_PRIMARY_BUFFER => {
            if IsEqualIID!(iidInterface, &raw const IID_IDirectSound3DListener) != 0 {
                IDirectSoundBuffer_QueryInterface((*This).pPrimary, &raw const IID_IDirectSound3DListener, ppObject);
                return S_OK;
            } else {
            }
            // break
        }

        DMUS_PATH_AUDIOPATH_GRAPH => {
            if IsEqualIID!(iidInterface, &raw const IID_IDirectMusicGraph) != 0 {
                if (*This).pToolGraph.is_null() {
                    let mut pGraph: *mut IDirectMusicGraph = core::ptr::null_mut::<IDirectMusicGraph>();
                    hr = create_dmgraph(&raw const IID_IDirectMusicGraph, &raw mut pGraph as *mut *mut core::ffi::c_void);
                    if hr < 0 {
                        return hr;
                    }
                    (*This).pToolGraph = pGraph;
                }
                *ppObject = (*This).pToolGraph as *mut core::ffi::c_void;
                IDirectMusicGraph_AddRef(*ppObject as *mut IDirectMusicGraph);
                return S_OK;
            }
            // break
        }

        DMUS_PATH_AUDIOPATH_TOOL => {
            // TODO
            // break
        }

        DMUS_PATH_PERFORMANCE => {
            // TODO check wanted GUID
            *ppObject = (*This).pPerf as *mut core::ffi::c_void;
            IUnknown_AddRef(*ppObject as *mut IUnknown);
            return S_OK;
        }

        DMUS_PATH_PERFORMANCE_GRAPH => {
            let mut pPerfoGraph: *mut IDirectMusicGraph = core::ptr::null_mut::<IDirectMusicGraph>();
            IDirectMusicPerformance8_GetGraph((*This).pPerf, &raw mut pPerfoGraph);
            if pPerfoGraph.is_null() {
                let mut pGraph: *mut IDirectMusicGraph = core::ptr::null_mut::<IDirectMusicGraph>();
                hr = create_dmgraph(&raw const IID_IDirectMusicGraph, &raw mut pGraph as *mut *mut core::ffi::c_void);
                if hr < 0 {
                    return hr;
                }
                IDirectMusicPerformance8_SetGraph((*This).pPerf, pGraph);
                pPerfoGraph = pGraph;
            }
            *ppObject = pPerfoGraph as *mut core::ffi::c_void;
            return S_OK;
        }

        DMUS_PATH_PERFORMANCE_TOOL | _ => {}
    }

    *ppObject = core::ptr::null_mut();
    return E_INVALIDARG;
}

unsafe extern "system" fn IDirectMusicAudioPathImpl_Activate(iface: *mut IDirectMusicAudioPath, activate: BOOL) -> HRESULT {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    if ((activate != 0) as BOOL) == (*This).fActive {
        return S_FALSE;
    }
    if activate == 0 && !(*This).pDSBuffer.is_null() {
        /* Path is being deactivated */
        IDirectSoundBuffer_Stop((*This).pDSBuffer);
    }
    (*This).fActive = (activate != 0) as BOOL;
    return S_OK;
}
unsafe extern "system" fn IDirectMusicAudioPathImpl_SetVolume(iface: *mut IDirectMusicAudioPath, lVolume: LONG, dwDuration: DWORD) -> HRESULT {
    let This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    FIXME!("(%p, %li, %ld): stub\n", This, lVolume, dwDuration);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicAudioPathImpl_ConvertPChannel(iface: *mut IDirectMusicAudioPath, dwPChannelIn: DWORD, pdwPChannelOut: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicAudioPathImpl = impl_from_IDirectMusicAudioPath(iface);
    FIXME!("(%p, %ld, %p): stub\n", This, dwPChannelIn, pdwPChannelOut);
    return S_OK;
}

unsafe extern "system" fn path_config_IDirectMusicObject_ParseDescriptor(
    mut iface: *mut IDirectMusicObject,
    mut stream: *mut IStream,
    mut desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    TRACE!("(%p, %p, %p)\n", iface, stream, desc);

    if stream.is_null() {
        return E_POINTER;
    }
    if desc.is_null() || (*desc).dwSize as usize != core::mem::size_of::<DMUS_OBJECTDESC>() as usize {
        return E_INVALIDARG;
    }

    hr = stream_get_chunk(stream, &raw mut riff);
    if hr != S_OK {
        return hr;
    }
    if riff.id != FOURCC_RIFF || riff.type_ != DMUS_FOURCC_AUDIOPATH_FORM {
        TRACE!("loading failed: unexpected %s\n", debugstr_chunk(&raw mut riff));
        stream_skip_chunk(stream, &raw mut riff);
        return DMUS_E_CHUNKNOTFOUND;
    }

    hr = dmobj_parsedescriptor(
        stream,
        &raw mut riff,
        desc,
        (DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY | DMUS_OBJ_VERSION) as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    (*desc).guidClass = CLSID_DirectMusicAudioPathConfig;
    (*desc).dwValidData |= DMUS_OBJ_CLASS as DWORD;

    dump_DMUS_OBJECTDESC(desc);
    return S_OK;
}

unsafe extern "C" fn parse_pchannel_to_buffers_list(
    This: *mut audio_path_port_config,
    stream: *mut IStream,
    pchl: *const chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = pchl;
    let mut pchannel_to_buffer: *mut audio_path_pchannel_to_buffer = core::ptr::null_mut();
    let mut header: DMUS_IO_PCHANNELTOBUFFER_HEADER = core::mem::zeroed();
    let mut bytes: SIZE_T = 0;
    let mut i: ULONG = 0;
    let mut hr: HRESULT;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        'sw: {
            match chunk.id {
                DMUS_FOURCC_PCHANNELS_ITEM => {
                    hr = stream_read(
                        stream,
                        core::ptr::addr_of_mut!(header) as *mut ::core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_PCHANNELTOBUFFER_HEADER>() as ULONG,
                    );
                    if hr < 0 {
                        break 'sw;
                    }

                    bytes = (chunk.size as usize)
                        .wrapping_sub(core::mem::size_of::<DMUS_IO_PCHANNELTOBUFFER_HEADER>())
                        as SIZE_T;

                    if bytes as usize
                        != (core::mem::size_of::<GUID>()).wrapping_mul(header.dwBufferCount as usize)
                    {
                        WARN!("Invalid size of GUIDs array\n");
                        hr = E_FAIL;
                        break 'sw;
                    }

                    pchannel_to_buffer = calloc(
                        1,
                        (core::mem::size_of::<audio_path_pchannel_to_buffer>())
                            .wrapping_add(bytes as usize),
                    ) as *mut audio_path_pchannel_to_buffer;
                    if pchannel_to_buffer.is_null() {
                        hr = E_OUTOFMEMORY;
                        break 'sw;
                    }

                    (*pchannel_to_buffer).header = header;

                    hr = stream_read(
                        stream,
                        core::ptr::addr_of_mut!((*pchannel_to_buffer).guids) as *mut GUID
                            as *mut ::core::ffi::c_void,
                        bytes as ULONG,
                    );
                    if hr < 0 {
                        break 'sw;
                    }

                    i = 0;
                    while i < (*pchannel_to_buffer).header.dwBufferCount {
                        TRACE!(
                            "\tguids[%lu]: %s\n",
                            i,
                            debugstr_dmguid(
                                (core::ptr::addr_of_mut!((*pchannel_to_buffer).guids) as *mut GUID)
                                    .add(i as usize),
                            )
                        );
                        i = i.wrapping_add(1);
                    }

                    list_add_tail(
                        core::ptr::addr_of_mut!((*This).pchannel_to_buffer_entries),
                        core::ptr::addr_of_mut!((*pchannel_to_buffer).entry),
                    );
                    pchannel_to_buffer = core::ptr::null_mut();
                    break 'sw;
                }
                FOURCC_LIST => {
                    if chunk.type_ == DMUS_FOURCC_UNFO_LIST {
                        TRACE!("Unfo list in PChannelToBuffer is ignored\n");
                    } else {
                        WARN!(
                            "Unknown %s\n",
                            debugstr_chunk(core::ptr::addr_of_mut!(chunk))
                        );
                    }
                    break 'sw;
                }
                1684497008 => {
                    // MAKEFOURCC('p','b','g','d')
                    FIXME!(
                        "Undocumented %s\n",
                        debugstr_chunk(core::ptr::addr_of_mut!(chunk))
                    );
                    break 'sw;
                }
                _ => {
                    WARN!(
                        "Unknown %s\n",
                        debugstr_chunk(core::ptr::addr_of_mut!(chunk))
                    );
                    break 'sw;
                }
            }
        }

        if hr < 0 {
            break;
        }
    }

    if hr < 0 && !pchannel_to_buffer.is_null() {
        free(pchannel_to_buffer as *mut ::core::ffi::c_void);
    }
    return hr;
}

unsafe extern "C" fn port_config_destroy(port_config: *mut audio_path_port_config) {
    let mut pchannel_to_buffer: *mut audio_path_pchannel_to_buffer =
        core::ptr::null_mut::<audio_path_pchannel_to_buffer>();
    let mut next_pchannel_to_buffer: *mut audio_path_pchannel_to_buffer =
        core::ptr::null_mut::<audio_path_pchannel_to_buffer>();
    pchannel_to_buffer = ((*port_config).pchannel_to_buffer_entries.next as *mut u8)
        .sub(core::mem::offset_of!(audio_path_pchannel_to_buffer, entry))
        as *mut audio_path_pchannel_to_buffer;
    next_pchannel_to_buffer = ((*pchannel_to_buffer).entry.next as *mut u8)
        .sub(core::mem::offset_of!(audio_path_pchannel_to_buffer, entry))
        as *mut audio_path_pchannel_to_buffer;
    while &raw mut (*pchannel_to_buffer).entry != &raw mut (*port_config).pchannel_to_buffer_entries {
        list_remove(&raw mut (*pchannel_to_buffer).entry);
        free(pchannel_to_buffer as *mut core::ffi::c_void);
        pchannel_to_buffer = next_pchannel_to_buffer;
        next_pchannel_to_buffer = ((*pchannel_to_buffer).entry.next as *mut u8)
            .sub(core::mem::offset_of!(audio_path_pchannel_to_buffer, entry))
            as *mut audio_path_pchannel_to_buffer;
    }
    free(port_config as *mut core::ffi::c_void);
}

unsafe extern "C" fn parse_port_config_list(
    This: *mut audio_path_config,
    stream: *mut IStream,
    pcfl: *const chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = pcfl;
    let port_config: *mut audio_path_port_config = calloc(
        1 as usize,
        core::mem::size_of::<audio_path_port_config>() as usize,
    ) as *mut audio_path_port_config;
    let mut hr: HRESULT = 0;

    if port_config.is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(core::ptr::addr_of_mut!((*port_config).pchannel_to_buffer_entries));

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        'sw: {
            match chunk.id {
                DMUS_FOURCC_PORTCONFIG_ITEM => {
                    hr = stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*port_config).header) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_PORTCONFIG_HEADER>() as ULONG,
                    );
                    if hr < 0 {
                        break 'sw;
                    }
                    TRACE!("Got PortConfig header:\n");
                    TRACE!("\tdwPChannelBase: %lu\n", (*port_config).header.dwPChannelBase);
                    TRACE!("\tdwPChannelCount: %lu\n", (*port_config).header.dwPChannelCount);
                    TRACE!("\tdwFlags: %lx\n", (*port_config).header.dwFlags);
                    TRACE!(
                        "\tguidPort: %s\n",
                        debugstr_dmguid(core::ptr::addr_of_mut!((*port_config).header.guidPort))
                    );
                }
                DMUS_FOURCC_PORTPARAMS_ITEM => {
                    hr = stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*port_config).params) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_PORTPARAMS8>() as ULONG,
                    );
                    if hr < 0 {
                        break 'sw;
                    }
                    TRACE!("Got PortConfig params:\n");
                    TRACE!("\tdwSize: %lu\n", (*port_config).params.dwSize);
                    TRACE!("\tdwValidParams: %lx\n", (*port_config).params.dwValidParams);
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_VOICES) != 0 {
                        TRACE!("\tvoices: %lu\n", (*port_config).params.dwVoices);
                    }
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_CHANNELGROUPS) != 0 {
                        TRACE!("\tchannel groups: %lu\n", (*port_config).params.dwChannelGroups);
                    }
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_AUDIOCHANNELS) != 0 {
                        TRACE!("\taudio channels: %lu\n", (*port_config).params.dwAudioChannels);
                    }
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_SAMPLERATE) != 0 {
                        TRACE!("\tsample rate: %lu\n", (*port_config).params.dwSampleRate);
                    }
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_EFFECTS) != 0 {
                        TRACE!("\teffects: %lx\n", (*port_config).params.dwEffectFlags);
                    }
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_SHARE) != 0 {
                        TRACE!("\tshare: %d\n", (*port_config).params.fShare);
                    }
                    if ((*port_config).params.dwValidParams & DMUS_PORTPARAMS_FEATURES) != 0 {
                        TRACE!("\tfeatures: %lx\n", (*port_config).params.dwFeatures);
                    }
                }
                FOURCC_LIST => {
                    if chunk.type_ == DMUS_FOURCC_DSBUFFER_LIST {
                        FIXME!("DirectSound buffer descriptors is not supported\n");
                    } else if chunk.type_ == DMUS_FOURCC_PCHANNELS_LIST {
                        hr = parse_pchannel_to_buffers_list(port_config, stream, core::ptr::addr_of_mut!(chunk));
                    } else if chunk.type_ == DMUS_FOURCC_UNFO_LIST {
                        TRACE!("Unfo list in PortConfig is ignored\n");
                    } else {
                        WARN!("Unknown %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
                    }
                }
                _ => {
                    WARN!("Unknown %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
                }
            }
        }

        if hr < 0 {
            break;
        }
    }

    if hr < 0 {
        port_config_destroy(port_config);
    } else {
        list_add_tail(
            core::ptr::addr_of_mut!((*This).port_config_entries),
            core::ptr::addr_of_mut!((*port_config).entry),
        );
    }
    return hr;
}

unsafe extern "C" fn parse_port_configs_list(This: *mut audio_path_config, stream: *mut IStream, pcsl: *const chunk_entry) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = pcsl;
    let mut hr: HRESULT = 0;
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        let idtype = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if idtype == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_PORTCONFIG_LIST) {
            hr = parse_port_config_list(This, stream, core::ptr::addr_of_mut!(chunk));
            if hr < 0 {
                return hr;
            }
        } else {
            WARN!("Unknown %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
        }
    }
    return if hr >= 0 { S_OK } else { hr };
}

unsafe extern "system" fn path_config_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let This: *mut audio_path_config = impl_from_IPersistStream(iface);
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    if stream.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(riff));
    if hr < 0 {
        WARN!("Failed to get chunk %#lx.\n", hr);
        return hr;
    }

    if MAKE_IDTYPE!(riff.id, riff.type_) != MAKE_IDTYPE!(FOURCC_RIFF, DMUS_FOURCC_AUDIOPATH_FORM) {
        WARN!("loading failed: unexpected %s\n", debugstr_chunk(core::ptr::addr_of_mut!(riff)));
        return E_UNEXPECTED;
    }

    if ({ hr = dmobj_parsedescriptor(
        stream,
        core::ptr::addr_of_mut!(riff),
        core::ptr::addr_of_mut!((*This).dmobj.desc),
        DMUS_OBJ_OBJECT | DMUS_OBJ_VERSION | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY,
    ); hr } < 0)
        || ({ hr = stream_reset_chunk_data(stream, core::ptr::addr_of_mut!(riff)); hr } < 0)
    {
        WARN!("Failed to parse descriptor %#lx.\n", hr);
        return hr;
    }
    (*This).dmobj.desc.guidClass = CLSID_DirectMusicAudioPathConfig;
    (*This).dmobj.desc.dwValidData |= DMUS_OBJ_CLASS;

    chunk.parent = core::ptr::addr_of_mut!(riff);
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        let sw = MAKE_IDTYPE!(chunk.id, chunk.type_);
        let mut fall = false;
        if sw == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_PORTCONFIGS_LIST) {
            hr = parse_port_configs_list(This, stream, core::ptr::addr_of_mut!(chunk));
            if hr < 0 {
                return hr;
            }
            fall = true;
        }
        if fall || sw == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_DSBUFFER_LIST) {
            FIXME!("buffer attributes are not supported\n");
        } else if sw == MAKE_IDTYPE!(FOURCC_LIST, MAKEFOURCC!(b'p' as DWORD, b'a' as DWORD, b'p' as DWORD, b'd' as DWORD)) {
            FIXME!("Undocumented %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
        } else if sw == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST) {
            WARN!("Unknown %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
        } else if sw == (DMUS_FOURCC_GUID_CHUNK as _) || sw == (DMUS_FOURCC_VERSION_CHUNK as _) {
            /* Already parsed in dmobj_parsedescriptor. */
        } else {
            WARN!("Unknown %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
        }
    }

    return if hr >= 0 { S_OK } else { hr };
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut audio_path_config {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(audio_path_config, IUnknown_iface))
        as *mut audio_path_config;
}

unsafe extern "system" fn path_config_IUnknown_QueryInterface(iface: *mut IUnknown, riid: *const GUID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut audio_path_config = impl_from_IUnknown(iface);

    // Diverges from the C, which stores through a NULL `ppobj`.
    if ppobj.is_null() {
        return E_POINTER;
    }

    *ppobj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppobj = core::ptr::addr_of_mut!((*This).IUnknown_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicObject)) != 0 {
        *ppobj = core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0 {
        *ppobj = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
    }

    if !(*ppobj).is_null() {
        IUnknown_AddRef(*ppobj as *mut IUnknown);
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn path_config_IUnknown_AddRef(unk: *mut IUnknown) -> ULONG {
    let This: *mut audio_path_config = impl_from_IUnknown(unk);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("(%p): ref=%ld\n", This, ref_0);

    return ref_0;
}
unsafe extern "system" fn path_config_IUnknown_Release(mut unk: *mut IUnknown) -> ULONG {
    let mut This: *mut audio_path_config = impl_from_IUnknown(unk);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if ref_0 == 0 {
        let mut config: *mut audio_path_port_config =
            ::core::ptr::null_mut::<audio_path_port_config>();
        let mut next_config: *mut audio_path_port_config =
            ::core::ptr::null_mut::<audio_path_port_config>();
        config = ((*This).port_config_entries.next as *mut u8).offset(
            -(core::mem::offset_of!(audio_path_port_config, entry) as isize),
        ) as *mut audio_path_port_config;
        next_config = ((*config).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(audio_path_port_config, entry) as isize),
        ) as *mut audio_path_port_config;
        while core::ptr::addr_of_mut!((*config).entry)
            != core::ptr::addr_of_mut!((*This).port_config_entries)
        {
            list_remove(core::ptr::addr_of_mut!((*config).entry));
            port_config_destroy(config);
            config = next_config;
            next_config = ((*config).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(audio_path_port_config, entry) as isize),
            ) as *mut audio_path_port_config;
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}
#[no_mangle]
pub unsafe extern "C" fn path_config_get_audio_path_params(iface: *mut IUnknown, format: *mut WAVEFORMATEX, desc: *mut DSBUFFERDESC, params: *mut DMUS_PORTPARAMS) -> HRESULT {
    let mut This: *mut audio_path_config = impl_from_IUnknown(iface);
    let mut first_port_config: *mut list = core::ptr::null_mut();
    let mut first_pchannel_to_buffer: *mut list = core::ptr::null_mut();
    let mut port_config: *mut audio_path_port_config = core::ptr::null_mut();
    let mut pchannel_to_buffer: *mut audio_path_pchannel_to_buffer = core::ptr::null_mut();
    let mut guids: *mut GUID = core::ptr::null_mut();

    first_port_config = list_head(core::ptr::addr_of_mut!((*This).port_config_entries));
    if !list_next(core::ptr::addr_of_mut!((*This).port_config_entries), first_port_config).is_null() {
        FIXME!("Only one port config supported. %p -> %p\n", first_port_config, list_next(core::ptr::addr_of_mut!((*This).port_config_entries), first_port_config));
    }
    port_config = (first_port_config as *mut u8).offset(-(core::mem::offset_of!(audio_path_port_config, entry) as isize)) as *mut audio_path_port_config;
    first_pchannel_to_buffer = list_head(core::ptr::addr_of_mut!((*port_config).pchannel_to_buffer_entries));
    if !list_next(core::ptr::addr_of_mut!((*port_config).pchannel_to_buffer_entries), first_pchannel_to_buffer).is_null() {
        FIXME!("Only one pchannel to buffer entry supported.\n");
    }
    pchannel_to_buffer = (first_pchannel_to_buffer as *mut u8).offset(-(core::mem::offset_of!(audio_path_pchannel_to_buffer, entry) as isize)) as *mut audio_path_pchannel_to_buffer;

    /* Secondary buffer description */
    memset(format as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<WAVEFORMATEX>());
    (*format).wFormatTag = (WAVE_FORMAT_PCM as u16);
    (*format).nChannels = 1;
    (*format).nSamplesPerSec = 44000;
    (*format).nAvgBytesPerSec = 44000 * 2;
    (*format).nBlockAlign = 2;
    (*format).wBitsPerSample = 16;
    (*format).cbSize = 0;

    memset(desc as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<DSBUFFERDESC>());
    (*desc).dwSize = core::mem::size_of::<DSBUFFERDESC>() as DWORD;
    (*desc).dwFlags = DSBCAPS_CTRLFX | DSBCAPS_CTRLVOLUME | DSBCAPS_GLOBALFOCUS;
    (*desc).dwBufferBytes = DSBSIZE_MIN;
    (*desc).dwReserved = 0;
    (*desc).lpwfxFormat = format;
    (*desc).guid3DAlgorithm = GUID_NULL;

    guids = core::ptr::addr_of_mut!((*pchannel_to_buffer).guids) as *mut GUID;
    if (*pchannel_to_buffer).header.dwBufferCount == 2 {
        if (IsEqualGUID!(guids.offset(0 as isize), core::ptr::addr_of!(GUID_Buffer_Reverb)) == false
            && IsEqualGUID!(guids.offset(0 as isize), core::ptr::addr_of!(GUID_Buffer_Stereo)) == false)
            || (IsEqualGUID!(guids.offset(1 as isize), core::ptr::addr_of!(GUID_Buffer_Reverb)) == false
                && IsEqualGUID!(guids.offset(1 as isize), core::ptr::addr_of!(GUID_Buffer_Stereo)) == false)
            || IsEqualGUID!(guids.offset(0 as isize), guids.offset(1 as isize)) != false
        {
            FIXME!("Only a stereo plus reverb buffer is supported\n");
        } else {
            (*desc).dwFlags |= DSBCAPS_CTRLPAN | DSBCAPS_CTRLFREQUENCY;
            (*format).nChannels = 2;
            (*format).nBlockAlign *= 2;
            (*format).nAvgBytesPerSec *= 2;
        }
    } else if (*pchannel_to_buffer).header.dwBufferCount == 1 {
        if IsEqualGUID!(guids, core::ptr::addr_of!(GUID_Buffer_Stereo)) != false {
            (*desc).dwFlags |= DSBCAPS_CTRLPAN | DSBCAPS_CTRLFREQUENCY;
            (*format).nChannels = 2;
            (*format).nBlockAlign *= 2;
            (*format).nAvgBytesPerSec *= 2;
        } else if IsEqualGUID!(guids, core::ptr::addr_of!(GUID_Buffer_3D_Dry)) != false {
            (*desc).dwFlags |= DSBCAPS_CTRL3D | DSBCAPS_CTRLFREQUENCY | DSBCAPS_MUTE3DATMAXDISTANCE;
        } else if IsEqualGUID!(guids, core::ptr::addr_of!(GUID_Buffer_Mono)) != false {
            (*desc).dwFlags |= DSBCAPS_CTRLPAN | DSBCAPS_CTRLFREQUENCY;
        } else {
            FIXME!("Unsupported buffer guid %s\n", debugstr_dmguid(guids));
        }
    } else {
        FIXME!("Multiple buffers not supported\n");
    }

    *params = (*port_config).params;
    if ((*params).dwValidParams & DMUS_PORTPARAMS_CHANNELGROUPS) == 0 {
        (*params).dwValidParams |= DMUS_PORTPARAMS_CHANNELGROUPS;
        (*params).dwChannelGroups = ((*port_config).header.dwPChannelCount + 15) / 16;
    }
    if ((*params).dwValidParams & DMUS_PORTPARAMS_AUDIOCHANNELS) == 0 {
        (*params).dwValidParams |= DMUS_PORTPARAMS_AUDIOCHANNELS;
        (*params).dwAudioChannels = ((*format).nChannels) as _;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmaudiopath(riid: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut IDirectMusicAudioPathImpl = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    obj = calloc(1 as usize, core::mem::size_of::<IDirectMusicAudioPathImpl>()) as *mut IDirectMusicAudioPathImpl;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicAudioPath_iface.lpVtbl = core::ptr::addr_of!(DirectMusicAudioPathVtbl) as *const IDirectMusicAudioPathVtbl;
    (*obj).ref_ = 1 as LONG;

    hr = IDirectMusicAudioPath_QueryInterface(core::ptr::addr_of_mut!((*obj).IDirectMusicAudioPath_iface), riid, ppobj);
    IDirectMusicAudioPath_Release(core::ptr::addr_of_mut!((*obj).IDirectMusicAudioPath_iface));
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmaudiopath_config(riid: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut audio_path_config = ::core::ptr::null_mut::<audio_path_config>();
    let mut hr: HRESULT = 0;

    *ppobj = core::ptr::null_mut();
    obj = calloc(1, core::mem::size_of::<audio_path_config>()) as *mut audio_path_config;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    dmobject_init(
        core::ptr::addr_of_mut!((*obj).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicAudioPathConfig),
        core::ptr::addr_of_mut!((*obj).IUnknown_iface),
    );
    (*obj).IUnknown_iface.lpVtbl = core::ptr::addr_of!(path_config_unk_vtbl);
    (*obj).dmobj.IDirectMusicObject_iface.lpVtbl = core::ptr::addr_of!(dmobject_vtbl) as *const IDirectMusicObjectVtbl;
    (*obj).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);
    (*obj).ref_ = 1;

    list_init(core::ptr::addr_of_mut!((*obj).port_config_entries));

    hr = IUnknown_QueryInterface(core::ptr::addr_of_mut!((*obj).IUnknown_iface), riid, ppobj);
    IUnknown_Release(core::ptr::addr_of_mut!((*obj).IUnknown_iface));
    return hr;
}

// COM vtable tables — generated from audiopath.c by vtbl_gen.py
/// audiopath.c:273 `static const IDirectMusicAudioPathVtbl DirectMusicAudioPathVtbl`  (slot order: rust:types_amd64.rs)
pub static DirectMusicAudioPathVtbl: IDirectMusicAudioPathVtbl = IDirectMusicAudioPathVtbl {
    QueryInterface: Some(IDirectMusicAudioPathImpl_QueryInterface),
    AddRef: Some(IDirectMusicAudioPathImpl_AddRef),
    Release: Some(IDirectMusicAudioPathImpl_Release),
    GetObjectInPath: Some(IDirectMusicAudioPathImpl_GetObjectInPath),
    Activate: Some(IDirectMusicAudioPathImpl_Activate),
    SetVolume: Some(IDirectMusicAudioPathImpl_SetVolume),
    ConvertPChannel: Some(IDirectMusicAudioPathImpl_ConvertPChannel),
};

/// audiopath.c:317 `static const IDirectMusicObjectVtbl dmobject_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmobject_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(path_config_IDirectMusicObject_ParseDescriptor),
};

/// audiopath.c:574 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(path_config_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};

/// audiopath.c:645 `static const IUnknownVtbl path_config_unk_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static path_config_unk_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(path_config_IUnknown_QueryInterface),
    AddRef: Some(path_config_IUnknown_AddRef),
    Release: Some(path_config_IUnknown_Release),
};
