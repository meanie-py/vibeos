use crate::dmime::graph::graph;
use crate::dmime::performance::performance;
use crate::dmime::segmentstate::segment_state;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime);

#[repr(C)]
pub struct sequence_track {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: LONG,
    pub items: *mut DMUS_IO_SEQ_ITEM,
    pub count: core::ffi::c_uint,
    pub curve_items: *mut DMUS_IO_CURVE_ITEM,
    pub curve_count: core::ffi::c_uint,
}

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut sequence_track {
    return (iface as *mut u8).sub(core::mem::offset_of!(sequence_track, IDirectMusicTrack8_iface)) as *mut sequence_track;
}

unsafe extern "system" fn sequence_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack)) != 0 ||
            IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack8)) != 0 {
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
unsafe extern "system" fn sequence_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    return ref_0 as ULONG;
}
unsafe extern "system" fn sequence_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        free((This).cast());
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn sequence_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn sequence_track_InitPlay(iface: *mut IDirectMusicTrack8, pSegmentState: *mut IDirectMusicSegmentState, pPerformance: *mut IDirectMusicPerformance, ppStateData: *mut *mut core::ffi::c_void, dwVirtualTrack8ID: DWORD, dwFlags: DWORD) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p, %p, %p, %ld, %ld): stub\n", This, pSegmentState, pPerformance, ppStateData, dwVirtualTrack8ID, dwFlags);
    return S_OK;
}

unsafe extern "system" fn sequence_track_EndPlay(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn sequence_track_Play(iface: *mut IDirectMusicTrack8, state_data: *mut ::core::ffi::c_void, start_time: MUSIC_TIME, end_time: MUSIC_TIME, time_offset: MUSIC_TIME, segment_flags: DWORD, performance: *mut IDirectMusicPerformance, segment_state: *mut IDirectMusicSegmentState, track_id: DWORD) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    let mut graph: *mut IDirectMusicGraph = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut i: UINT = 0;

    if segment_flags != 0 {
        FIXME!("segment_flags %#lx not implemented\n", segment_flags);
    }
    if !segment_state.is_null() {
        FIXME!("segment_state %p not implemented\n", segment_state);
    }
    // Diverges from the C, which queries a NULL `performance` for its graph.
    if performance.is_null() {
        return E_POINTER;
    }

    hr = IDirectMusicPerformance_QueryInterface(performance, &raw const IID_IDirectMusicGraph, &raw mut graph as *mut *mut ::core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    i = 0;
    'items: while hr >= 0 && i < (*This).count {
        'item_body: {
            let item: *mut DMUS_IO_SEQ_ITEM = (*This).items.offset(i as isize);
            let mut msg: *mut DMUS_PMSG = core::ptr::null_mut();

            if (*item).mtTime < start_time {
                break 'item_body;
            }
            if (*item).mtTime >= end_time {
                break 'item_body;
            }

            if ((*item).bStatus) as u32 == MIDI_NOTE_ON {
                let mut note: *mut DMUS_NOTE_PMSG = core::ptr::null_mut();
                hr = IDirectMusicPerformance_AllocPMsg(performance, core::mem::size_of::<DMUS_NOTE_PMSG>() as ULONG, &raw mut note as *mut *mut DMUS_PMSG);
                if hr < 0 {
                    break 'items;
                }

                (*note).dwType = DMUS_PMSGT_NOTE;
                (*note).mtDuration = (*item).mtDuration;
                (*note).wMusicValue = (*item).bByte1 as WORD;
                (*note).nOffset = (*item).nOffset;
                (*note).bVelocity = (*item).bByte2;
                (*note).bFlags = 1;
                (*note).bMidiValue = (*item).bByte1;
                msg = note as *mut DMUS_PMSG;
            } else {
                let mut midi: *mut DMUS_MIDI_PMSG = core::ptr::null_mut();
                hr = IDirectMusicPerformance_AllocPMsg(performance, core::mem::size_of::<DMUS_MIDI_PMSG>() as ULONG, &raw mut midi as *mut *mut DMUS_PMSG);
                if hr < 0 {
                    break 'items;
                }

                (*midi).dwType = DMUS_PMSGT_MIDI;
                (*midi).bStatus = (*item).bStatus;
                (*midi).bByte1 = (*item).bByte1;
                (*midi).bByte2 = (*item).bByte2;
                msg = midi as *mut DMUS_PMSG;
            }

            (*msg).mtTime = (*item).mtTime + time_offset;
            (*msg).dwFlags = DMUS_PMSGF_MUSICTIME;
            (*msg).dwPChannel = (*item).dwPChannel;
            (*msg).dwVirtualTrackID = track_id;
            (*msg).dwGroupID = 1;

            // The translation lost this StampPMsg (it kept only the `hr < 0` it fed), so
            // notes and MIDI messages skipped the graph's tools; modrun's dmime diff showed it.
            if {
                hr = IDirectMusicGraph_StampPMsg(graph, msg);
                hr < 0
            } || {
                hr = IDirectMusicPerformance_SendPMsg(performance, msg);
                hr < 0
            } {
                IDirectMusicPerformance_FreePMsg(performance, msg);
                break 'items;
            }
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    'curves: while hr >= 0 && i < (*This).curve_count {
        'curve_body: {
            let item_0: *mut DMUS_IO_CURVE_ITEM = (*This).curve_items.offset(i as isize);
            let mut msg_0: *mut DMUS_CURVE_PMSG = core::ptr::null_mut();

            if (*item_0).mtStart < start_time {
                break 'curve_body;
            }
            if (*item_0).mtStart >= end_time {
                break 'curve_body;
            }

            hr = IDirectMusicPerformance_AllocPMsg(performance, core::mem::size_of::<DMUS_CURVE_PMSG>() as ULONG, &raw mut msg_0 as *mut *mut DMUS_PMSG);
            if hr < 0 {
                break 'curves;
            }

            (*msg_0).mtTime = (*item_0).mtStart + time_offset;
            (*msg_0).dwFlags = DMUS_PMSGF_MUSICTIME;
            (*msg_0).dwPChannel = (*item_0).dwPChannel;
            (*msg_0).dwVirtualTrackID = track_id;
            (*msg_0).dwType = DMUS_PMSGT_CURVE;
            (*msg_0).mtDuration = (*item_0).mtDuration;
            (*msg_0).mtOriginalStart = (*item_0).mtStart;
            (*msg_0).mtResetDuration = (*item_0).mtResetDuration;
            (*msg_0).nStartValue = (*item_0).nStartValue;
            (*msg_0).nEndValue = (*item_0).nEndValue;
            (*msg_0).nResetValue = (*item_0).nResetValue;
            (*msg_0).nOffset = (*item_0).nOffset;
            (*msg_0).bType = (*item_0).bType;
            (*msg_0).bCurveShape = (*item_0).bCurveShape;
            (*msg_0).bCCData = (*item_0).bCCData;
            (*msg_0).bFlags = (*item_0).bFlags;
            (*msg_0).wParamType = (*item_0).wParamType;
            (*msg_0).wMergeIndex = (*item_0).wMergeIndex;

            hr = IDirectMusicGraph_StampPMsg(graph, msg_0 as *mut DMUS_PMSG);
            if hr < 0 || {
                hr = IDirectMusicPerformance_SendPMsg(performance, msg_0 as *mut DMUS_PMSG);
                hr < 0
            } {
                IDirectMusicPerformance_FreePMsg(performance, msg_0 as *mut DMUS_PMSG);
                break 'curves;
            }
        }
        i = i.wrapping_add(1);
    }

    IDirectMusicGraph_Release(graph);
    return hr;
}

unsafe extern "system" fn sequence_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p, %p): method not implemented\n", This, debugstr_dmguid(type_0), time, next, param);
    return E_NOTIMPL;
}
unsafe extern "system" fn sequence_track_SetParam(
    iface: *mut IDirectMusicTrack8,
    type_: *const GUID,
    time: MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    TRACE!(
        "(%p, %s, %ld, %p): method not implemented\n",
        This,
        debugstr_dmguid(type_),
        time,
        param
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_IsParamSupported(iface: *mut IDirectMusicTrack8, type_0: *const GUID) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    let _ = This;
    let _ = type_0;
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_AddNotificationType(
    mut iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    let _ = notiftype;
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
	let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
	let _ = (This, mtStart, mtEnd, ppTrack);
	return S_OK;
}

unsafe extern "system" fn sequence_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn sequence_track_GetParamEx(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: REFERENCE_TIME, next: *mut REFERENCE_TIME, param: *mut core::ffi::c_void, state: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);

    FIXME!(
        "(%p, %s, %s, %p, %p, %p, %lx): method not implemented\n",
        This,
        debugstr_dmguid(type_0),
        wine_dbgstr_longlong(time as u64),
        next,
        param,
        state,
        flags
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_SetParamEx(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: REFERENCE_TIME, param: *mut core::ffi::c_void, state: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);

    FIXME!("(%p, %s, %s, %p, %p, %lx): method not implemented\n", This, debugstr_dmguid(type_0), wine_dbgstr_longlong(time as ULONGLONG), param, state, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_Compose(
    iface: *mut IDirectMusicTrack8,
    context: *mut IUnknown,
    trackgroup: DWORD,
    track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn sequence_track_Join(
    iface: *mut IDirectMusicTrack8,
    newtrack: *mut IDirectMusicTrack,
    join: MUSIC_TIME,
    context: *mut IUnknown,
    trackgroup: DWORD,
    resulttrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut sequence_track = impl_from_IDirectMusicTrack8(iface);
    TRACE!(
        "(%p, %p, %ld, %p, %ld, %p): method not implemented\n",
        This,
        newtrack,
        join,
        context,
        trackgroup,
        resulttrack
    );
    return E_NOTIMPL;
}

unsafe extern "C" fn parse_curl_list(This: *mut sequence_track, stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: UINT;

    hr = stream_chunk_get_array(
        stream,
        chunk,
        core::ptr::addr_of_mut!((*This).curve_items) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).curve_count),
        core::mem::size_of::<DMUS_IO_CURVE_ITEM>() as DWORD,
    );
    if hr < 0 {
        // Diverges from the C, which keeps the count stream_chunk_get_array set before a
        // failed read beside a NULL array, for Play to walk.
        (*This).curve_count = 0;
        /* try again with the older DMUS_IO_CURVE_ITEM size */
        let size: UINT = core::mem::offset_of!(DMUS_IO_CURVE_ITEM, wParamType) as UINT;
        let mut buffer: *mut BYTE = core::ptr::null_mut::<BYTE>();

        hr = stream_reset_chunk_data(stream, chunk);
        if hr < 0 {
            return hr;
        }
        hr = stream_chunk_get_array(
            stream,
            chunk,
            core::ptr::addr_of_mut!(buffer) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*This).curve_count),
            size as DWORD,
        );
        if hr < 0 {
            // Diverges from the C, as above: no count without its array.
            (*This).curve_count = 0;
            return hr;
        }

        (*This).curve_items = calloc(
            (*This).curve_count as size_t,
            core::mem::size_of::<DMUS_IO_CURVE_ITEM>() as size_t,
        ) as *mut DMUS_IO_CURVE_ITEM;
        if (*This).curve_items.is_null() {
            return E_OUTOFMEMORY;
        }
        i = 0 as UINT;
        while i < (*This).curve_count {
            memcpy(
                (*This).curve_items.offset(i as isize) as *mut core::ffi::c_void,
                buffer.offset(size.wrapping_mul(i) as isize) as *const core::ffi::c_void,
                size as size_t,
            );
            i = i.wrapping_add(1);
        }
        free(buffer as *mut core::ffi::c_void);
    }

    return S_OK;
}

unsafe extern "C" fn parse_seqt_chunk(
    This: *mut sequence_track,
    stream: *mut IStream,
    parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        match MAKE_IDTYPE!(chunk.id, chunk.type_) {
            __c if __c == DMUS_FOURCC_SEQ_LIST as _ => {
                hr = stream_chunk_get_array(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*This).items) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*This).count),
                    core::mem::size_of::<DMUS_IO_SEQ_ITEM>() as DWORD,
                );
                // Diverges from the C, which keeps the count stream_chunk_get_array set
                // before a failed read beside a NULL array, for Play to walk.
                if hr < 0 {
                    (*This).count = 0;
                }
            }
            __c if __c == DMUS_FOURCC_CURVE_LIST as _ => {
                hr = parse_curl_list(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            _ => {
                FIXME!(
                    "Ignoring chunk %s %s\n",
                    debugstr_fourcc(chunk.id),
                    debugstr_fourcc(chunk.type_)
                );
            }
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut sequence_track {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(sequence_track, dmobj.IPersistStream_iface)) as *mut sequence_track;
}

unsafe extern "system" fn track_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let This: *mut sequence_track = impl_from_IPersistStream(iface);
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which reads from a NULL `stream`.
    if stream.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr == S_OK {
        match MAKE_IDTYPE!(chunk.id, chunk.type_) {
            __c if __c == DMUS_FOURCC_SEQ_TRACK as _ => {
                hr = parse_seqt_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            _ => {
                WARN!(
                    "Invalid seq track chunk %s %s\n",
                    debugstr_fourcc(chunk.id),
                    debugstr_fourcc(chunk.type_)
                );
                hr = DMUS_E_UNSUPPORTED_STREAM;
            }
        }
    }

    stream_skip_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr < 0 {
        return hr;
    }

    if TRACE_ON!(__wine_dbch_dmime) != 0 {
        let mut i: UINT;

        i = 0;
        while i < (*This).count {
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < (*This).curve_count {
            i = i.wrapping_add(1);
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmseqtrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut sequence_track = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<sequence_track>()) as *mut sequence_track;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = &raw const dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicSeqTrack,
        &raw mut (*track).IDirectMusicTrack8_iface as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl;

    hr = IDirectMusicTrack8_QueryInterface(&raw mut (*track).IDirectMusicTrack8_iface, lpcGUID, ppobj);
    IDirectMusicTrack8_Release(&raw mut (*track).IDirectMusicTrack8_iface);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn sequence_track_set_items(
    track: *mut IDirectMusicTrack8,
    items: *mut DMUS_IO_SEQ_ITEM,
    count: u32,
) {
    let This: *mut sequence_track = impl_from_IDirectMusicTrack8(track);
    free((*This).items as *mut core::ffi::c_void);
    (*This).items = items;
    (*This).count = count;
}

// COM vtable tables — generated from seqtrack.c by vtbl_gen.py
/// seqtrack.c:327 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(sequence_track_QueryInterface),
    AddRef: Some(sequence_track_AddRef),
    Release: Some(sequence_track_Release),
    Init: Some(sequence_track_Init),
    InitPlay: Some(sequence_track_InitPlay),
    EndPlay: Some(sequence_track_EndPlay),
    Play: Some(sequence_track_Play),
    GetParam: Some(sequence_track_GetParam),
    SetParam: Some(sequence_track_SetParam),
    IsParamSupported: Some(sequence_track_IsParamSupported),
    AddNotificationType: Some(sequence_track_AddNotificationType),
    RemoveNotificationType: Some(sequence_track_RemoveNotificationType),
    Clone: Some(sequence_track_Clone),
    PlayEx: Some(sequence_track_PlayEx),
    GetParamEx: Some(sequence_track_GetParamEx),
    SetParamEx: Some(sequence_track_SetParamEx),
    Compose: Some(sequence_track_Compose),
    Join: Some(sequence_track_Join),
};

/// seqtrack.c:476 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(track_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
