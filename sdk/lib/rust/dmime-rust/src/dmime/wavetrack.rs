use crate::dmime::graph::graph;
use crate::dmime::performance::performance;
use crate::dmime::performance::performance_get_dsound;
use crate::dmime::segmentstate::segment_state;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug channel declaration, handled by the crate's DPRINT macros.

#[repr(C)]
pub struct wave_item {
    pub entry: list,
    pub header: DMUS_IO_WAVE_ITEM_HEADER,
    pub object: *mut IDirectMusicObject,
    pub buffer: *mut IDirectSoundBuffer,
}

#[repr(C)]
pub struct wave_part {
    pub entry: list,
    pub header: DMUS_IO_WAVE_PART_HEADER,
    pub items: list,
}

#[repr(C)]
pub struct wave_track {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, // IPersistStream only
    pub ref_: LONG,
    pub header: DMUS_IO_WAVE_TRACK_HEADER,
    pub parts: list,
}

pub type LONG = i32;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut wave_track {
    return (iface as *mut u8).sub(core::mem::offset_of!(wave_track, IDirectMusicTrack8_iface)) as *mut wave_track;
}

unsafe extern "C" fn impl_from_IPersistStream(mut iface: *mut IPersistStream) -> *mut wave_track {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(wave_track, dmobj.IPersistStream_iface),
    ) as *mut wave_track;
}

unsafe extern "system" fn wave_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack8)) != 0
    {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn wave_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn wave_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as LONG;

    if ref_0 == 0 {
        let mut item: *mut wave_item = core::ptr::null_mut::<wave_item>();
        let mut item2: *mut wave_item = core::ptr::null_mut::<wave_item>();
        let mut part: *mut wave_part = core::ptr::null_mut::<wave_part>();
        let mut part2: *mut wave_part = core::ptr::null_mut::<wave_part>();

        part = ((*This).parts.next as *mut u8)
            .offset(-(core::mem::offset_of!(wave_part, entry) as isize)) as *mut wave_part;
        part2 = ((*part).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(wave_part, entry) as isize)) as *mut wave_part;
        while &raw mut (*part).entry != &raw mut (*This).parts {
            list_remove(&raw mut (*part).entry);

            item = ((*part).items.next as *mut u8)
                .offset(-(core::mem::offset_of!(wave_item, entry) as isize)) as *mut wave_item;
            item2 = ((*item).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(wave_item, entry) as isize)) as *mut wave_item;
            while &raw mut (*item).entry != &raw mut (*part).items {
                list_remove(&raw mut (*item).entry);
                if !(*item).buffer.is_null() {
                    IDirectSoundBuffer_Release((*item).buffer);
                }
                if !(*item).object.is_null() {
                    IDirectMusicObject_Release((*item).object);
                }
                free(item as *mut ::core::ffi::c_void);
                item = item2;
                item2 = ((*item).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(wave_item, entry) as isize)) as *mut wave_item;
            }

            free(part as *mut ::core::ffi::c_void);
            part = part2;
            part2 = ((*part).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(wave_part, entry) as isize)) as *mut wave_part;
        }

        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn wave_track_Init(
    iface: *mut IDirectMusicTrack8,
    pSegment: *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn wave_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %p, %p, %p, %ld, %ld): stub\n",
        This,
        pSegmentState,
        pPerformance,
        ppStateData,
        dwVirtualTrack8ID,
        dwFlags
    );
    return S_OK;
}

unsafe extern "system" fn wave_track_EndPlay(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    if true {
        FIXME!("(%p, %p): stub\n", This, pStateData);
    }
    return S_OK;
}
unsafe extern "system" fn wave_track_Play(
    iface: *mut IDirectMusicTrack8,
    state_data: *mut core::ffi::c_void,
    start_time: MUSIC_TIME,
    end_time: MUSIC_TIME,
    time_offset: MUSIC_TIME,
    track_flags: DWORD,
    performance: *mut IDirectMusicPerformance,
    segment_state: *mut IDirectMusicSegmentState,
    track_id: DWORD,
) -> HRESULT {
    static handled_track_flags: DWORD = DMUS_TRACKF_START | DMUS_TRACKF_SEEK | DMUS_TRACKF_DIRTY | DMUS_TRACKF_LOOP;
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    let mut volume: LONG = (*This).header.lVolume;
    let mut graph: *mut IDirectMusicGraph = core::ptr::null_mut::<IDirectMusicGraph>();
    let mut part: *mut wave_part = core::ptr::null_mut::<wave_part>();
    let mut item: *mut wave_item = core::ptr::null_mut::<wave_item>();
    let mut hr: HRESULT = 0;

    if track_flags & !handled_track_flags != 0 {
        FIXME!("track_flags %#lx not implemented\n", track_flags & !handled_track_flags);
    }
    if (track_flags & (DMUS_TRACKF_START | DMUS_TRACKF_LOOP)) == 0 {
        return S_OK;
    }

    // Diverges from the C, which queries a NULL `segment_state` for its graph. With no
    // segment state the performance's graph is the one the C falls back to anyway.
    hr = if segment_state.is_null() {
        E_POINTER
    } else {
        (*(*segment_state).lpVtbl)
            .QueryInterface
            .unwrap_unchecked()(
            segment_state,
            core::ptr::addr_of!(IID_IDirectMusicGraph),
            core::ptr::addr_of_mut!(graph) as *mut *mut core::ffi::c_void,
        )
    };
    if hr < 0 && {
        hr = (*(*performance).lpVtbl)
            .QueryInterface
            .unwrap_unchecked()(
            performance,
            core::ptr::addr_of!(IID_IDirectMusicGraph),
            core::ptr::addr_of_mut!(graph) as *mut *mut core::ffi::c_void,
        );
        hr < 0
    } {
        return hr;
    }

    part = ((*This).parts.next as *mut u8)
        .sub(core::mem::offset_of!(wave_part, entry)) as *mut wave_part;
    while core::ptr::addr_of_mut!((*part).entry) != core::ptr::addr_of_mut!((*This).parts) {
        volume += (*part).header.lVolume;

        item = ((*part).items.next as *mut u8)
            .sub(core::mem::offset_of!(wave_item, entry)) as *mut wave_item;
        while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*part).items) {
            let mut msg: *mut DMUS_WAVE_PMSG = core::ptr::null_mut::<DMUS_WAVE_PMSG>();

            if !(*item).buffer.is_null() {
                if !((*item).header.rtTime < start_time as REFERENCE_TIME) {
                    if !((*item).header.rtTime >= end_time as REFERENCE_TIME) {
                        hr = (*(*performance).lpVtbl)
                            .AllocPMsg
                            .unwrap_unchecked()(
                            performance,
                            core::mem::size_of::<DMUS_WAVE_PMSG>() as ULONG,
                            core::ptr::addr_of_mut!(msg) as *mut *mut DMUS_PMSG,
                        );
                        if hr < 0 {
                            break;
                        }

                        (*msg).mtTime =
                            ((*item).header.rtTime + time_offset as REFERENCE_TIME) as MUSIC_TIME;
                        (*msg).dwFlags = DMUS_PMSGF_MUSICTIME;
                        (*msg).dwPChannel = (*part).header.dwPChannel;
                        (*msg).dwVirtualTrackID = track_id;
                        (*msg).dwType = DMUS_PMSGT_WAVE;
                        (*msg).punkUser = (*item).buffer as *mut IUnknown;
                        (*(*(*item).buffer).lpVtbl)
                            .AddRef
                            .unwrap_unchecked()(
                            (*item).buffer
                        );

                        (*msg).rtStartOffset = (*item).header.rtStartOffset;
                        (*msg).rtDuration = (*item).header.rtDuration;
                        (*msg).lVolume = volume + (*item).header.lVolume;
                        (*msg).lPitch = (*item).header.lPitch;

                        hr = (*(*graph).lpVtbl)
                            .StampPMsg
                            .unwrap_unchecked()(
                            graph, msg as *mut DMUS_PMSG
                        );
                        if hr < 0 || {
                            hr = (*(*performance).lpVtbl)
                                .SendPMsg
                                .unwrap_unchecked()(
                                performance,
                                msg as *mut DMUS_PMSG,
                            );
                            hr < 0
                        } {
                            (*(*performance).lpVtbl)
                                .FreePMsg
                                .unwrap_unchecked()(
                                performance,
                                msg as *mut DMUS_PMSG,
                            );
                            break;
                        }
                    }
                }
            }

            item = ((*item).entry.next as *mut u8)
                .sub(core::mem::offset_of!(wave_item, entry)) as *mut wave_item;
        }

        volume -= (*part).header.lVolume;

        part = ((*part).entry.next as *mut u8)
            .sub(core::mem::offset_of!(wave_part, entry)) as *mut wave_part;
    }

    (*(*graph).lpVtbl)
        .Release
        .unwrap_unchecked()(graph);
    return hr;
}

unsafe extern "system" fn wave_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p, %p): not supported\n", This, debugstr_dmguid(type_0), time, next, param);
    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn wave_track_SetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, param: *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which compares a NULL `type_` against each GUID it handles.
    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, &raw const GUID_Disable_Auto_Download) != false {
        return S_OK;
    }
    if IsEqualGUID!(type_, &raw const GUID_Download) != false {
        return S_OK;
    }
    if IsEqualGUID!(type_, &raw const GUID_DownloadToAudioPath) != false {
        let mut performance: *mut IDirectMusicPerformance8 = ::core::ptr::null_mut::<IDirectMusicPerformance8>();
        let mut audio_path: *mut IDirectMusicAudioPath = ::core::ptr::null_mut::<IDirectMusicAudioPath>();
        let mut object: *mut IUnknown = param as *mut IUnknown;
        let mut part: *mut wave_part = ::core::ptr::null_mut::<wave_part>();
        let mut item: *mut wave_item = ::core::ptr::null_mut::<wave_item>();
        let mut dsound: *mut IDirectSound = ::core::ptr::null_mut::<IDirectSound>();
        let mut hr: HRESULT = 0;

        // Diverges from the C, which queries a NULL `object` for an interface.
        if object.is_null() {
            return E_POINTER;
        }

        if ({ hr = IDirectMusicAudioPath_QueryInterface((object).cast(), &raw const IID_IDirectMusicPerformance8, &raw mut performance as *mut *mut ::core::ffi::c_void); hr } < 0)
            && ({
                hr = IDirectMusicAudioPath_QueryInterface((object).cast(), &raw const IID_IDirectMusicAudioPath, &raw mut audio_path as *mut *mut ::core::ffi::c_void);
                hr >= 0
            })
        {
            hr = IDirectMusicAudioPath_GetObjectInPath(
                audio_path,
                DMUS_PCHANNEL_ALL as DWORD,
                DMUS_PATH_PERFORMANCE as DWORD,
                0 as DWORD,
                &raw const GUID_All_Objects,
                0 as DWORD,
                &raw const IID_IDirectMusicPerformance8,
                &raw mut performance as *mut *mut ::core::ffi::c_void,
            );
            IDirectMusicAudioPath_Release(audio_path);
        }

        if hr >= 0 {
            hr = performance_get_dsound(performance, &raw mut dsound);
        }
        // Diverges from the C, which releases `performance` even when neither query
        // produced one (an object that is not a performance or an audio path).
        if !performance.is_null() {
            IDirectMusicPerformance_Release((performance).cast());
        }

        if hr < 0 {
            WARN!("Failed to get direct sound from param %p, hr %#lx\n", param, hr);
            return hr;
        }

        part = ((*This).parts.next as *mut u8).sub(core::mem::offset_of!(wave_part, entry)) as *mut wave_part;
        while &raw mut (*part).entry != &raw mut (*This).parts {
            item = ((*part).items.next as *mut u8).sub(core::mem::offset_of!(wave_item, entry)) as *mut wave_item;
            while &raw mut (*item).entry != &raw mut (*part).items {
                'body: {
                    if !(*item).buffer.is_null() {
                        break 'body;
                    }
                    if {
                        hr = wave_download_to_dsound((*item).object, dsound, &raw mut (*item).buffer);
                        hr < 0
                    } {
                        WARN!("Failed to download wave %p to direct sound, hr %#lx\n", (*item).object, hr);
                        return hr;
                    }
                }
                item = ((*item).entry.next as *mut u8).sub(core::mem::offset_of!(wave_item, entry)) as *mut wave_item;
            }
            part = ((*part).entry.next as *mut u8).sub(core::mem::offset_of!(wave_part, entry)) as *mut wave_part;
        }

        return hr;
    }
    if IsEqualGUID!(type_, &raw const GUID_Enable_Auto_Download) != false {
        return S_OK;
    }
    if IsEqualGUID!(type_, &raw const GUID_Unload) != false {
        return S_OK;
    }
    if IsEqualGUID!(type_, &raw const GUID_UnloadFromAudioPath) != false {
        let mut part_0: *mut wave_part = ::core::ptr::null_mut::<wave_part>();
        let mut item_0: *mut wave_item = ::core::ptr::null_mut::<wave_item>();

        part_0 = ((*This).parts.next as *mut u8).sub(core::mem::offset_of!(wave_part, entry)) as *mut wave_part;
        while &raw mut (*part_0).entry != &raw mut (*This).parts {
            item_0 = ((*part_0).items.next as *mut u8).sub(core::mem::offset_of!(wave_item, entry)) as *mut wave_item;
            while &raw mut (*item_0).entry != &raw mut (*part_0).items {
                'body: {
                    if (*item_0).buffer.is_null() {
                        break 'body;
                    }
                    IDirectSoundBuffer_Release((*item_0).buffer);
                    (*item_0).buffer = ::core::ptr::null_mut::<IDirectSoundBuffer>();
                }
                item_0 = ((*item_0).entry.next as *mut u8).sub(core::mem::offset_of!(wave_item, entry)) as *mut wave_item;
            }
            part_0 = ((*part_0).entry.next as *mut u8).sub(core::mem::offset_of!(wave_part, entry)) as *mut wave_part;
        }

        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn wave_track_IsParamSupported(iface: *mut IDirectMusicTrack8, type_: *const GUID) -> HRESULT {
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    let valid: [*const GUID; 6] = [
        &raw const GUID_Disable_Auto_Download,
        &raw const GUID_Download,
        &raw const GUID_DownloadToAudioPath,
        &raw const GUID_Enable_Auto_Download,
        &raw const GUID_Unload,
        &raw const GUID_UnloadFromAudioPath,
    ];
    let mut i: u32;

    // Diverges from the C, which compares a NULL `type_` against its table.
    if type_.is_null() {
        return E_POINTER;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(valid) as usize {
        if IsEqualGUID!(type_, valid[i as usize]) != false {
            return S_OK;
        }
        i += 1;
    }
    return DMUS_E_TYPE_UNSUPPORTED;
}
unsafe extern "system" fn wave_track_AddNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}
unsafe extern "system" fn wave_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    WARN!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn wave_track_Clone(
    iface: *mut IDirectMusicTrack8,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    ppTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "system" fn wave_track_PlayEx(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut core::ffi::c_void,
    rtStart: REFERENCE_TIME,
    rtEnd: REFERENCE_TIME,
    rtOffset: REFERENCE_TIME,
    dwFlags: DWORD,
    pPerf: *mut IDirectMusicPerformance,
    pSegSt: *mut IDirectMusicSegmentState,
    dwVirtualID: DWORD,
) -> HRESULT {
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn wave_track_GetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    mut rtTime: REFERENCE_TIME,
    prtNext: *mut REFERENCE_TIME,
    pParam: *mut ::core::ffi::c_void,
    pStateData: *mut ::core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn wave_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: REFGUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn wave_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, trackgroup: DWORD, track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    let _ = (context, trackgroup, track, This);
    return E_NOTIMPL;
}

unsafe extern "system" fn wave_track_Join(iface: *mut IDirectMusicTrack8, newtrack: *mut IDirectMusicTrack, join: MUSIC_TIME, context: *mut IUnknown, trackgroup: DWORD, resulttrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %p, %ld, %p, %ld, %p): method not implemented\n", This, newtrack, join, context, trackgroup, resulttrack);
    return E_NOTIMPL;
}

unsafe extern "C" fn parse_wave_item(part: *mut wave_part, stream: *mut IStream, wavi: *mut chunk_entry) -> HRESULT {
    let mut wave: chunk_entry = core::mem::zeroed();
    wave.parent = wavi;
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = core::ptr::addr_of_mut!(wave);
    let mut item: *mut wave_item;
    let mut hr: HRESULT;

    /* Nested list with two chunks */
    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(wave));
    if hr < 0 {
        return hr;
    }
    if wave.id != FOURCC_LIST || wave.type_ != DMUS_FOURCC_WAVE_LIST {
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    item = calloc(1 as usize, core::mem::size_of::<wave_item>() as usize) as *mut wave_item;
    if item.is_null() {
        return E_OUTOFMEMORY;
    }

    /* Wave item header chunk */
    'error: {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if hr < 0 {
            break 'error;
        }
        if chunk.id != DMUS_FOURCC_WAVEITEM_CHUNK {
            hr = DMUS_E_UNSUPPORTED_STREAM;
            break 'error;
        }

        hr = stream_chunk_get_data(
            stream,
            core::ptr::addr_of_mut!(chunk),
            core::ptr::addr_of_mut!((*item).header) as *mut core::ffi::c_void,
            core::mem::size_of::<DMUS_IO_WAVE_ITEM_HEADER>() as ULONG,
        );
        if hr < 0 {
            WARN!(
                "Failed to read data of %s\n",
                debugstr_chunk(core::ptr::addr_of_mut!(chunk))
            );
            break 'error;
        }

        /* Second chunk is a reference list */
        if stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk)) != S_OK
            || chunk.id != FOURCC_LIST
            || chunk.type_ != DMUS_FOURCC_REF_LIST
        {
            hr = DMUS_E_UNSUPPORTED_STREAM;
            break 'error;
        }
        hr = dmobj_parsereference(stream, core::ptr::addr_of_mut!(chunk), core::ptr::addr_of_mut!((*item).object));
        if hr < 0 {
            break 'error;
        }

        list_add_tail(core::ptr::addr_of_mut!((*part).items), core::ptr::addr_of_mut!((*item).entry));

        return S_OK;
    }

    /* error: */
    free(item as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn parse_wave_part(This: *mut wave_track, stream: *mut IStream, wavp: *mut chunk_entry) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = wavp;
    let mut part: *mut wave_part = core::ptr::null_mut();
    let mut hr: HRESULT;

    /* Wave part header chunk */
    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr < 0 {
        return hr;
    }
    if chunk.id != DMUS_FOURCC_WAVEPART_CHUNK {
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    part = calloc(1, core::mem::size_of::<wave_part>()) as *mut wave_part;
    if part.is_null() {
        return E_OUTOFMEMORY;
    }
    list_init(core::ptr::addr_of_mut!((*part).items));

    'error: {
        hr = stream_chunk_get_data(
            stream,
            core::ptr::addr_of_mut!(chunk),
            core::ptr::addr_of_mut!((*part).header) as *mut core::ffi::c_void,
            core::mem::size_of::<DMUS_IO_WAVE_PART_HEADER>() as ULONG,
        );
        if hr < 0 {
            WARN!("Failed to read data of %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
            break 'error;
        }

        TRACE!("Found DMUS_IO_WAVE_PART_HEADER\n");
        TRACE!("\tlVolume %ld\n", (*part).header.lVolume);
        TRACE!("\tdwVariations %ld\n", (*part).header.dwVariations);
        TRACE!("\tdwPChannel %ld\n", (*part).header.dwPChannel);
        TRACE!("\tdwLockToPart %ld\n", (*part).header.dwLockToPart);
        TRACE!("\tdwFlags %#08lx\n", (*part).header.dwFlags);
        TRACE!("\tdwIndex %ld\n", (*part).header.dwIndex);

        /* Array of wave items */
        loop {
            hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
            if !(hr == S_OK) {
                break;
            }
            if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_WAVEITEM_LIST {
                hr = parse_wave_item(part, stream, core::ptr::addr_of_mut!(chunk));
                if hr < 0 {
                    break;
                }
            }
        }

        if hr < 0 {
            break 'error;
        }

        list_add_tail(core::ptr::addr_of_mut!((*This).parts), core::ptr::addr_of_mut!((*part).entry));

        return S_OK;
    }

    /* error: */
    free(part as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn wave_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut wave_track = impl_from_IPersistStream(iface);
    let mut wavt: chunk_entry = core::mem::zeroed();
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = core::ptr::addr_of_mut!(wavt);
    let mut hr: HRESULT = 0;

    if stream.is_null() {
        return E_POINTER;
    }

    hr = (stream_get_chunk(stream, core::ptr::addr_of_mut!(wavt)) != S_OK) as HRESULT;
    if hr != 0 {
        return hr;
    }
    if wavt.id != FOURCC_LIST || wavt.type_ != DMUS_FOURCC_WAVETRACK_LIST {
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    /* Track header chunk */
    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr < 0 {
        return hr;
    }
    if chunk.id != DMUS_FOURCC_WAVETRACK_CHUNK {
        return DMUS_E_UNSUPPORTED_STREAM;
    }
    hr = stream_chunk_get_data(
        stream,
        core::ptr::addr_of_mut!(chunk),
        core::ptr::addr_of_mut!((*This).header) as *mut core::ffi::c_void,
        core::mem::size_of::<DMUS_IO_WAVE_TRACK_HEADER>() as ULONG,
    );
    if hr < 0 {
        return hr;
    }

    /* Array of wave parts */
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_WAVEPART_LIST {
            hr = parse_wave_part(This, stream, core::ptr::addr_of_mut!(chunk));
            if hr < 0 {
                break;
            }
        }
    }

    return if hr >= 0 { S_OK } else { hr };
}
#[no_mangle]
pub unsafe extern "C" fn create_dmwavetrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut wave_track = core::ptr::null_mut::<wave_track>();
    let mut hr: HRESULT = 0;
    *ppobj = core::ptr::null_mut();
    track = calloc(1 as size_t, core::mem::size_of::<wave_track>() as size_t) as *mut wave_track;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = &dmtrack8_vtbl as *const _ as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicWaveTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &persiststream_vtbl as *const _;
    list_init(core::ptr::addr_of_mut!((*track).parts));

    hr = IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface), lpcGUID, ppobj);
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn wave_track_create_from_chunk(stream: *mut IStream, parent: *mut chunk_entry, ret_iface: *mut *mut IDirectMusicTrack8) -> HRESULT {
    let mut iface: *mut IDirectMusicTrack8 = core::ptr::null_mut();
    let mut This: *mut wave_track = core::ptr::null_mut();
    let mut item: *mut wave_item = core::ptr::null_mut();
    let mut part: *mut wave_part = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = create_dmwavetrack(&raw const IID_IDirectMusicTrack8, &raw mut iface as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }
    This = impl_from_IDirectMusicTrack8(iface);

    part = calloc(1, core::mem::size_of::<wave_part>()) as *mut wave_part;
    if part.is_null() {
        IDirectMusicTrack8_Release(iface);
        return E_OUTOFMEMORY;
    }
    list_init(&raw mut (*part).items);
    list_add_tail(&raw mut (*This).parts, &raw mut (*part).entry);

    item = calloc(1, core::mem::size_of::<wave_item>()) as *mut wave_item;
    if item.is_null() || {
        hr = wave_create_from_chunk(stream, parent, &raw mut (*item).object);
        hr < 0
    } {
        IDirectMusicTrack8_Release(iface);
        free(item as *mut core::ffi::c_void);
        return hr;
    }
    hr = wave_get_duration((*item).object, &raw mut (*item).header.rtDuration);
    if hr < 0 {
        WARN!("Failed to get wave duration, hr %#lx\n", hr);
    }
    list_add_tail(&raw mut (*part).items, &raw mut (*item).entry);

    *ret_iface = iface;
    return S_OK;
}

// COM vtable tables — generated from wavetrack.c by vtbl_gen.py
/// wavetrack.c:407 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(wave_track_QueryInterface),
    AddRef: Some(wave_track_AddRef),
    Release: Some(wave_track_Release),
    Init: Some(wave_track_Init),
    InitPlay: Some(wave_track_InitPlay),
    EndPlay: Some(wave_track_EndPlay),
    Play: Some(wave_track_Play),
    GetParam: Some(wave_track_GetParam),
    SetParam: Some(wave_track_SetParam),
    IsParamSupported: Some(wave_track_IsParamSupported),
    AddNotificationType: Some(wave_track_AddNotificationType),
    RemoveNotificationType: Some(wave_track_RemoveNotificationType),
    Clone: Some(wave_track_Clone),
    PlayEx: Some(wave_track_PlayEx),
    GetParamEx: Some(wave_track_GetParamEx),
    SetParamEx: Some(wave_track_SetParamEx),
    Compose: Some(wave_track_Compose),
    Join: Some(wave_track_Join),
};

/// wavetrack.c:573 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(wave_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
