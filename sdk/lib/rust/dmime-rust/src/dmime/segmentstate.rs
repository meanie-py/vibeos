use crate::dmime::graph::graph;
use crate::dmime::performance::performance;
use crate::dmime::performance::performance_send_segment_end;
use crate::dmime::performance::performance_send_segment_start;
use crate::dmime::performance::performance_send_segment_tick;
use crate::dmime::segment::segment;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut next_track_id: DWORD = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(dmime): handled by the crate's DPRINT/TRACE macros.

#[repr(C)]
pub struct track_entry {
    pub entry: list,
    pub track: *mut IDirectMusicTrack,
    pub state_data: *mut core::ffi::c_void,
    pub track_id: DWORD,
}
pub type Ptrack_entry = *mut track_entry;

#[repr(C)]
pub struct segment_state {
    pub IDirectMusicSegmentState8_iface: IDirectMusicSegmentState8,
    pub IDirectMusicGraph_iface: IDirectMusicGraph,
    pub ref_: LONG,

    pub parent_graph: *mut IDirectMusicGraph,
    pub segment: *mut IDirectMusicSegment,
    pub start_time: MUSIC_TIME,
    pub start_point: MUSIC_TIME,
    pub end_point: MUSIC_TIME,
    pub played: MUSIC_TIME,

    pub actual_duration: REFERENCE_TIME,
    pub actual_end_point: MUSIC_TIME,

    pub auto_download: BOOL,
    pub repeats: DWORD,
    pub actual_repeats: DWORD,
    pub track_flags: DWORD,

    pub tracks: list,
}
pub type Psegment_state = *mut segment_state;

unsafe extern "C" fn track_entry_destroy(entry: *mut track_entry) {
    let mut hr: HRESULT = 0;

    hr = IDirectMusicTrack_EndPlay((*entry).track, (*entry).state_data);
    if hr < 0 {
        WARN!("track %p EndPlay failed, hr %#lx\n", (*entry).track, hr);
    }

    IDirectMusicTrack_Release((*entry).track);
    free(entry as *mut core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IDirectMusicSegmentState8(iface: *mut IDirectMusicSegmentState8) -> *mut segment_state {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(segment_state, IDirectMusicSegmentState8_iface))) as *mut segment_state;
}
unsafe extern "system" fn segment_state_QueryInterface(iface: *mut IDirectMusicSegmentState8, riid: *const IID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);

    if ppobj.is_null() {
        return E_POINTER;
    }

    *ppobj = core::ptr::null_mut();

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicSegmentState))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicSegmentState8))) != 0)
    {
        IDirectMusicSegmentState8_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IDirectMusicSegmentState8_iface) as *mut core::ffi::c_void;
        return S_OK;
    }
    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicGraph))) != 0) {
        IDirectMusicSegmentState8_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IDirectMusicGraph_iface) as *mut core::ffi::c_void;
        return S_OK;
    }
    WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn segment_state_AddRef(iface: *mut IDirectMusicSegmentState8) -> ULONG {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    return ref_0;
}

unsafe extern "system" fn segment_state_Release(iface: *mut IDirectMusicSegmentState8) -> ULONG {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut _) as ULONG;
    WINE_TRACE!("(%p): %ld\n", This, ref_0);
    if ref_0 == 0 {
        segment_state_end_play(
            iface as *mut IDirectMusicSegmentState,
            core::ptr::null_mut::<IDirectMusicPerformance8>(),
        );
        if !(*This).segment.is_null() {
            (*(*(*This).segment).lpVtbl)
                .Release
                .unwrap_unchecked()((*This).segment);
        }
        if !(*This).parent_graph.is_null() {
            (*(*(*This).parent_graph).lpVtbl)
                .Release
                .unwrap_unchecked()((*This).parent_graph);
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn segment_state_GetRepeats(iface: *mut IDirectMusicSegmentState8, repeats: *mut DWORD) -> HRESULT {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);

    // Diverges from the C, which stores through a NULL `repeats`.
    if repeats.is_null() {
        return E_POINTER;
    }
    *repeats = (*This).repeats;
    return S_OK;
}

unsafe extern "system" fn segment_state_GetSegment(iface: *mut IDirectMusicSegmentState8, segment: *mut *mut IDirectMusicSegment) -> HRESULT {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);

    // Diverges from the C, which stores through a NULL `segment`.
    if segment.is_null() {
        return E_POINTER;
    }

    if { *segment = (*This).segment; (*segment).is_null() } {
        return DMUS_E_NOT_FOUND;
    }

    IDirectMusicSegment_AddRef((*This).segment);
    return S_OK;
}

unsafe extern "system" fn segment_state_GetStartTime(iface: *mut IDirectMusicSegmentState8, start_time: *mut MUSIC_TIME) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);

    // Diverges from the C, which stores through a NULL `start_time`.
    if start_time.is_null() {
        return E_POINTER;
    }

    *start_time = (*This).start_time;
    return S_OK;
}

unsafe extern "system" fn segment_state_GetSeek(iface: *mut IDirectMusicSegmentState8, seek_time: *mut MUSIC_TIME) -> HRESULT {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);

    // Diverges from the C, which stores through a NULL `seek_time`.
    if seek_time.is_null() {
        return E_POINTER;
    }
    *seek_time = 0;
    return S_OK;
}
unsafe extern "system" fn segment_state_GetStartPoint(
    iface: *mut IDirectMusicSegmentState8,
    start_point: *mut MUSIC_TIME,
) -> HRESULT {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);

    // Diverges from the C, which stores through a NULL `start_point`.
    if start_point.is_null() {
        return E_POINTER;
    }
    TRACE!("(%p, %p)\n", This, start_point);
    *start_point = (*This).start_point;
    return S_OK;
}

unsafe extern "system" fn segment_state_SetTrackConfig(
    iface: *mut IDirectMusicSegmentState8,
    rguidTrackClassID: *const GUID,
    dwGroupBits: DWORD,
    dwIndex: DWORD,
    dwFlagsOn: DWORD,
    dwFlagsOff: DWORD,
) -> HRESULT {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);
    FIXME!(
        "(%p, %s, %ld, %ld, %ld, %ld): stub\n",
        This,
        debugstr_dmguid(rguidTrackClassID),
        dwGroupBits,
        dwIndex,
        dwFlagsOn,
        dwFlagsOff
    );
    return S_OK;
}

unsafe extern "system" fn segment_state_GetObjectInPath(
    iface: *mut IDirectMusicSegmentState8,
    dwPChannel: DWORD,
    dwStage: DWORD,
    dwBuffer: DWORD,
    guidObject: REFGUID,
    dwIndex: DWORD,
    iidInterface: REFGUID,
    ppObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface);
    WINE_FIXME!("(%p, %ld, %ld, %ld, %s, %ld, %s, %p): stub\n", This, dwPChannel, dwStage, dwBuffer, debugstr_dmguid(guidObject), dwIndex, debugstr_dmguid(iidInterface), ppObject);
    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectMusicGraph(iface: *mut IDirectMusicGraph) -> *mut segment_state {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(segment_state, IDirectMusicGraph_iface)) as *mut segment_state;
}

unsafe extern "system" fn segment_state_graph_QueryInterface(iface: *mut IDirectMusicGraph, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    return IDirectMusicSegmentState8_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicSegmentState8_iface), riid, ret_iface);
}

unsafe extern "system" fn segment_state_graph_AddRef(iface: *mut IDirectMusicGraph) -> ULONG {
    let This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    return IDirectMusicSegmentState8_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicSegmentState8_iface));
}
unsafe extern "system" fn segment_state_graph_Release(iface: *mut IDirectMusicGraph) -> ULONG {
    let This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    return IDirectMusicSegmentState8_Release(core::ptr::addr_of_mut!((*This).IDirectMusicSegmentState8_iface));
}
unsafe extern "system" fn segment_state_graph_StampPMsg(
    mut iface: *mut IDirectMusicGraph,
    mut msg: *mut DMUS_PMSG,
) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    let mut hr: HRESULT;

    if msg.is_null() {
        return E_POINTER;
    }
    // Diverges from the C, which stamps through the parent graph of a segment state that
    // has none (one made by the class factory or Segment::InitPlay, not by a performance).
    if (*This).parent_graph.is_null() {
        return DMUS_E_NOT_INIT;
    }

    hr = IDirectMusicGraph_StampPMsg((*This).parent_graph, msg);
    if hr >= 0 {
        match (*msg).dwType {
            DMUS_PMSGT_WAVE => {
                if ((*msg).dwFlags & (DMUS_PMSGF_REFTIME | DMUS_PMSGF_MUSICTIME)) != 0 {
                    if (*(msg as *mut DMUS_WAVE_PMSG)).rtDuration > (*This).actual_duration {
                        (*This).actual_duration = (*(msg as *mut DMUS_WAVE_PMSG)).rtDuration;
                    }
                }
            }
            _ => {}
        }
    }

    return hr;
}

unsafe extern "system" fn segment_state_graph_InsertTool(iface: *mut IDirectMusicGraph, tool: *mut IDirectMusicTool, channels: *mut DWORD, channels_count: DWORD, index: LONG) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn segment_state_graph_GetTool(
    mut iface: *mut IDirectMusicGraph,
    mut index: DWORD,
    mut tool: *mut *mut IDirectMusicTool,
) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    WINE_TRACE!("(%p, %lu, %p)\n", This, index, tool);
    return E_NOTIMPL;
}
unsafe extern "system" fn segment_state_graph_RemoveTool(iface: *mut IDirectMusicGraph, tool: *mut IDirectMusicTool) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicGraph(iface);
    let _ = tool;
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmsegmentstate(riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut segment_state = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret_iface = core::ptr::null_mut();
    obj = calloc(1, core::mem::size_of::<segment_state>()) as *mut segment_state;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicSegmentState8_iface.lpVtbl = core::ptr::addr_of!(segment_state_vtbl) as *const IDirectMusicSegmentState8Vtbl;
    (*obj).IDirectMusicGraph_iface.lpVtbl = core::ptr::addr_of!(segment_state_graph_vtbl) as *const IDirectMusicGraphVtbl;
    (*obj).ref_ = 1 as LONG;
    (*obj).start_time = -(1) as MUSIC_TIME;
    list_init(core::ptr::addr_of_mut!((*obj).tracks));

    hr = IDirectMusicSegmentState8_QueryInterface(core::ptr::addr_of_mut!((*obj).IDirectMusicSegmentState8_iface), riid, ret_iface);
    IDirectMusicSegmentState8_Release(core::ptr::addr_of_mut!((*obj).IDirectMusicSegmentState8_iface));
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn segment_state_create(
    mut segment: *mut IDirectMusicSegment,
    mut start_time: MUSIC_TIME,
    mut performance: *mut IDirectMusicPerformance8,
    mut ret_iface: *mut *mut IDirectMusicSegmentState,
) -> HRESULT {
    let mut iface: *mut IDirectMusicSegmentState = core::ptr::null_mut::<IDirectMusicSegmentState>();
    let mut This: *mut segment_state = core::ptr::null_mut::<segment_state>();
    let mut graph: *mut IDirectMusicGraph = core::ptr::null_mut::<IDirectMusicGraph>();
    let mut track: *mut IDirectMusicTrack = core::ptr::null_mut::<IDirectMusicTrack>();
    let mut hr: HRESULT = 0;
    let mut i: UINT = 0;

    TRACE!("(%p, %lu, %p)\n", segment, start_time, ret_iface);

    hr = create_dmsegmentstate(
        &raw const IID_IDirectMusicSegmentState,
        &raw mut iface as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }
    This = impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);

    (*This).segment = segment;
    IDirectMusicSegment_AddRef((*This).segment);

    hr = IDirectMusicPerformance8_QueryInterface(
        performance,
        &raw const IID_IDirectMusicGraph,
        &raw mut graph as *mut *mut core::ffi::c_void,
    );

    if hr >= 0
        && {
            hr = IDirectMusicPerformance8_GetGlobalParam(
                performance,
                &raw const GUID_PerfAutoDownload,
                &raw mut (*This).auto_download as *mut core::ffi::c_void,
                core::mem::size_of::<BOOL>() as DWORD,
            );
            hr >= 0
        }
        && (*This).auto_download != 0
    {
        hr = IDirectMusicSegment_SetParam(
            segment,
            &raw const GUID_DownloadToAudioPath,
            -(1 as core::ffi::c_int) as DWORD,
            DMUS_SEG_ALLTRACKS as DWORD,
            0 as MUSIC_TIME,
            performance as *mut core::ffi::c_void,
        );
    }

    (*This).start_time = start_time;
    if hr >= 0 {
        hr = IDirectMusicSegment_GetStartPoint(segment, &raw mut (*This).start_point);
    }
    if hr >= 0 {
        hr = IDirectMusicSegment_GetLength(segment, &raw mut (*This).end_point);
    }
    if hr >= 0 {
        hr = IDirectMusicSegment_GetRepeats(segment, &raw mut (*This).repeats);
    }
    if hr >= 0 {
        (*This).actual_repeats = (*This).repeats;
    }

    i = 0 as UINT;
    while hr >= 0 {
        next_track_id = next_track_id.wrapping_add(1);
        let mut track_id: DWORD = next_track_id;
        let mut entry: *mut track_entry = core::ptr::null_mut::<track_entry>();

        hr = IDirectMusicSegment_GetTrack(
            segment,
            &raw const GUID_NULL,
            -(1 as core::ffi::c_int) as DWORD,
            i as DWORD,
            &raw mut track,
        );
        if hr != S_OK {
            if hr == DMUS_E_NOT_FOUND {
                hr = S_OK;
            }
            break;
        }

        entry = malloc(core::mem::size_of::<track_entry>() as size_t) as *mut track_entry;
        if entry.is_null() {
            hr = E_OUTOFMEMORY;
        } else {
            hr = IDirectMusicTrack_InitPlay(
                track,
                iface as *mut IDirectMusicSegmentState,
                performance as *mut IDirectMusicPerformance,
                &raw mut (*entry).state_data,
                track_id,
                0 as DWORD,
            );
            if hr >= 0 {
                (*entry).track = track;
                (*entry).track_id = track_id;
                list_add_tail(&raw mut (*This).tracks, &raw mut (*entry).entry);
            }
        }

        if hr < 0 {
            WARN!("Failed to initialize track %p, hr %#lx\n", track, hr);
            IDirectMusicTrack_Release(track);
            free(entry as *mut core::ffi::c_void);
        }

        i = i.wrapping_add(1);
    }

    if hr >= 0 {
        *ret_iface = iface;
        (*This).parent_graph = graph;
    } else {
        IDirectMusicSegmentState_Release(iface);
        IDirectMusicGraph_Release(graph);
    }

    return hr;
}

unsafe extern "C" fn segment_state_play_until(
    This: *mut segment_state,
    performance: *mut IDirectMusicPerformance8,
    end_time: MUSIC_TIME,
    track_flags: DWORD,
) -> HRESULT {
    let iface: *mut IDirectMusicSegmentState =
        &raw mut (*This).IDirectMusicSegmentState8_iface as *mut IDirectMusicSegmentState;
    let mut entry: *mut track_entry = core::ptr::null_mut::<track_entry>();
    let mut hr: HRESULT = S_OK;
    let mut played: MUSIC_TIME = 0;

    played = if end_time - (*This).start_time < (*This).end_point - (*This).start_point {
        end_time - (*This).start_time
    } else {
        (*This).end_point - (*This).start_point
    };

    if ((*This).track_flags & DMUS_TRACKF_DIRTY) != 0 {
        (*This).actual_duration = 0;
    }

    entry = ((*This).tracks.next as *mut i8)
        .offset(-(core::mem::offset_of!(track_entry, entry) as isize))
        as *mut track_entry;
    while &raw mut (*entry).entry != &raw mut (*This).tracks {
        hr = (*(*(*entry).track).lpVtbl)
            .Play
            .unwrap_unchecked()(
            (*entry).track,
            (*entry).state_data,
            (*This).start_point + (*This).played,
            (*This).start_point + played,
            (*This).start_time,
            track_flags,
            performance as *mut IDirectMusicPerformance,
            iface as *mut IDirectMusicSegmentState,
            (*entry).track_id,
        );
        if hr < 0 {
            WARN!("Failed to play track %p, hr %#lx\n", (*entry).track, hr);
            break;
        } else {
            entry = ((*entry).entry.next as *mut i8)
                .offset(-(core::mem::offset_of!(track_entry, entry) as isize))
                as *mut track_entry;
        }
    }

    (*This).played = played;
    (*This).track_flags &= !(DMUS_TRACKF_START | DMUS_TRACKF_DIRTY);
    if (*This).start_point + (*This).played >= (*This).end_point {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "C" fn segment_state_play_chunk(
    This: *mut segment_state,
    performance: *mut IDirectMusicPerformance8,
    duration: REFERENCE_TIME,
) -> HRESULT {
    let iface: *mut IDirectMusicSegmentState =
        core::ptr::addr_of_mut!((*This).IDirectMusicSegmentState8_iface) as *mut IDirectMusicSegmentState;
    let mut next_time: MUSIC_TIME = 0;
    let mut time: REFERENCE_TIME = 0;
    let mut hr: HRESULT = 0;

    hr = IDirectMusicPerformance8_MusicToReferenceTime(
        performance,
        (*This).start_time + (*This).played,
        core::ptr::addr_of_mut!(time),
    );
    if hr < 0 {
        return hr;
    }
    hr = IDirectMusicPerformance8_ReferenceToMusicTime(
        performance,
        time + duration,
        core::ptr::addr_of_mut!(next_time),
    );
    if hr < 0 {
        return hr;
    }

    loop {
        hr = segment_state_play_until(This, performance, next_time, (*This).track_flags);
        if !(hr == S_FALSE) {
            break;
        }

        if (*This).actual_repeats == 0 {
            let end_time: MUSIC_TIME = (*This).start_time + (*This).played;

            hr = performance_send_segment_end(performance, end_time, iface, FALSE as BOOL);
            if hr < 0 {
                ERR!("Failed to send segment end, hr %#lx\n", hr);
                return hr;
            }

            return S_FALSE;
        }

        hr = IDirectMusicSegment_GetLoopPoints(
            (*This).segment,
            core::ptr::addr_of_mut!((*This).played),
            core::ptr::addr_of_mut!((*This).end_point),
        );
        if hr < 0 {
            break;
        }
        if (*This).played == 0 && (*This).end_point == 0 {
            if (*This).actual_end_point == 0 && (*This).actual_duration != 0 {
                IDirectMusicPerformance_ReferenceToMusicTime(
                    (performance).cast(),
                    time + (*This).actual_duration,
                    core::ptr::addr_of_mut!((*This).actual_end_point),
                );
                (*This).actual_end_point -= (*This).start_time + (*This).played;
            }
            (*This).end_point = (*This).actual_end_point;
            if next_time < (*This).start_time + (*This).end_point {
                next_time += (*This).end_point - (*This).start_point;
            }
        }
        (*This).start_time += (*This).end_point - (*This).start_point;
        (*This).actual_repeats = (*This).actual_repeats.wrapping_sub(1);
        (*This).track_flags |= DMUS_TRACKF_LOOP | DMUS_TRACKF_SEEK;

        if next_time <= (*This).start_time || (*This).end_point <= (*This).start_point {
            break;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn segment_state_play(iface: *mut IDirectMusicSegmentState, performance: *mut IDirectMusicPerformance8) -> HRESULT {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);
    let mut hr: HRESULT;

    hr = performance_send_segment_start(performance, (*This).start_time, iface);
    if hr < 0 {
        ERR!("Failed to send segment start, hr %#lx\n", hr);
        return hr;
    }

    (*This).track_flags = (DMUS_TRACKF_START | DMUS_TRACKF_SEEK | DMUS_TRACKF_DIRTY) as DWORD;
    hr = segment_state_play_chunk(This, performance, 10000000);
    if hr < 0 {
        return hr;
    }

    if hr == S_FALSE {
        return S_OK;
    }
    return performance_send_segment_tick(performance, (*This).start_time, iface);
}
#[no_mangle]
pub unsafe extern "C" fn segment_state_tick(mut iface: *mut IDirectMusicSegmentState, mut performance: *mut IDirectMusicPerformance8) -> HRESULT {
    let mut This: *mut segment_state =
        impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);
    TRACE!("%p %p\n", iface, performance);
    return segment_state_play_chunk(This, performance, 10000000 as REFERENCE_TIME);
}
#[no_mangle]
pub unsafe extern "C" fn segment_state_stop(
    mut iface: *mut IDirectMusicSegmentState,
    mut performance: *mut IDirectMusicPerformance8,
) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);
    TRACE!("%p %p\n", iface, performance);
    (*This).played = (*This).end_point - (*This).start_point;
    return performance_send_segment_end(
        performance,
        (*This).start_time + (*This).played,
        iface,
        (TRUE) as BOOL,
    );
}
#[no_mangle]
pub unsafe extern "C" fn segment_state_end_play(
    iface: *mut IDirectMusicSegmentState,
    performance: *mut IDirectMusicPerformance8,
) -> HRESULT {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);
    let mut entry: *mut track_entry = core::ptr::null_mut::<track_entry>();
    let mut next: *mut track_entry = core::ptr::null_mut::<track_entry>();
    let mut hr: HRESULT = 0;

    entry = ((*This).tracks.next as *mut u8).offset(
        -(core::mem::offset_of!(track_entry, entry) as isize),
    ) as *mut track_entry;
    next = ((*entry).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(track_entry, entry) as isize),
    ) as *mut track_entry;
    while &raw mut (*entry).entry != &raw mut (*This).tracks {
        list_remove(&raw mut (*entry).entry);
        track_entry_destroy(entry);
        entry = next;
        next = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(track_entry, entry) as isize),
        ) as *mut track_entry;
    }

    if !performance.is_null() && (*This).auto_download != 0 && {
        hr = IDirectMusicSegment_SetParam(
            (*This).segment,
            &raw const GUID_UnloadFromAudioPath,
            -(1 as i32) as DWORD,
            DMUS_SEG_ALLTRACKS as DWORD,
            0 as MUSIC_TIME,
            performance as *mut core::ffi::c_void,
        );
        hr < 0
    } {
        ERR!("Failed to unload segment from performance, hr %#lx\n", hr);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn segment_state_has_segment(iface: *mut IDirectMusicSegmentState, segment: *mut IDirectMusicSegment) -> BOOL {
    let mut This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);
    return (segment.is_null() || (*This).segment == segment) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn segment_state_has_track(iface: *mut IDirectMusicSegmentState, track_id: DWORD) -> BOOL {
    let This: *mut segment_state = impl_from_IDirectMusicSegmentState8(iface as *mut IDirectMusicSegmentState8);
    let mut entry: *mut track_entry;

    entry = ((*This).tracks.next as *mut u8).sub(core::mem::offset_of!(track_entry, entry)) as *mut track_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).tracks) {
        if (*entry).track_id == track_id {
            return (TRUE) as BOOL;
        }
        entry = ((*entry).entry.next as *mut u8).sub(core::mem::offset_of!(track_entry, entry)) as *mut track_entry;
    }

    return (FALSE) as BOOL;
}

// COM vtable tables — generated from segmentstate.c by vtbl_gen.py
/// segmentstate.c:194 `static const IDirectMusicSegmentState8Vtbl segment_state_vtbl`  (slot order: rust:types_amd64.rs)
pub static segment_state_vtbl: IDirectMusicSegmentState8Vtbl = IDirectMusicSegmentState8Vtbl {
    QueryInterface: Some(segment_state_QueryInterface),
    AddRef: Some(segment_state_AddRef),
    Release: Some(segment_state_Release),
    GetRepeats: Some(segment_state_GetRepeats),
    GetSegment: Some(segment_state_GetSegment),
    GetStartTime: Some(segment_state_GetStartTime),
    GetSeek: Some(segment_state_GetSeek),
    GetStartPoint: Some(segment_state_GetStartPoint),
    SetTrackConfig: Some(segment_state_SetTrackConfig),
    GetObjectInPath: Some(segment_state_GetObjectInPath),
};

/// segmentstate.c:281 `static const IDirectMusicGraphVtbl segment_state_graph_vtbl`  (slot order: rust:types_amd64.rs)
pub static segment_state_graph_vtbl: IDirectMusicGraphVtbl = IDirectMusicGraphVtbl {
    QueryInterface: Some(segment_state_graph_QueryInterface),
    AddRef: Some(segment_state_graph_AddRef),
    Release: Some(segment_state_graph_Release),
    StampPMsg: Some(segment_state_graph_StampPMsg),
    InsertTool: Some(segment_state_graph_InsertTool),
    GetTool: Some(segment_state_graph_GetTool),
    RemoveTool: Some(segment_state_graph_RemoveTool),
};
