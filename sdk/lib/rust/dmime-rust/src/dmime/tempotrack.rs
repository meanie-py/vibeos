use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime) / WINE_DECLARE_DEBUG_CHANNEL(dmfile): debug-channel macros, not emitted.

#[repr(C)]
pub struct tempo_entry {
    pub entry: list,
    pub item: DMUS_IO_TEMPO_ITEM,
}

#[repr(C)]
pub struct IDirectMusicTempoTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub items: list,
}

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicTempoTrack {
    return (iface as *mut u8).sub(core::mem::offset_of!(IDirectMusicTempoTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicTempoTrack;
}

unsafe extern "system" fn tempo_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack8))) != 0)
    {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream))) != 0) {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(
            "(%p, %s, %p): not found\n",
            This,
            debugstr_dmguid(riid),
            ret_iface
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn tempo_track_AddRef(mut iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn tempo_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        let mut item: *mut tempo_entry = core::ptr::null_mut::<tempo_entry>();
        let mut next_item: *mut tempo_entry = core::ptr::null_mut::<tempo_entry>();
        item = ((*This).items.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(tempo_entry, entry) as isize),
        ) as *mut tempo_entry;
        next_item = ((*item).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(tempo_entry, entry) as isize),
        ) as *mut tempo_entry;
        while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*This).items) {
            list_remove(core::ptr::addr_of_mut!((*item).entry));
            free(item as *mut core::ffi::c_void);
            item = next_item;
            next_item = ((*item).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(tempo_entry, entry) as isize),
            ) as *mut tempo_entry;
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn tempo_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p): nothing to do here\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn tempo_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut ::core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);

    let mut pState: LPDMUS_PRIVATE_TEMPO_PLAY_STATE = core::ptr::null_mut();

    // Diverges from the C, which stores the new state through a NULL `ppStateData`.
    if ppStateData.is_null() {
        return E_POINTER;
    }

    pState = calloc(
        1 as size_t,
        core::mem::size_of::<_DMUS_PRIVATE_TEMPO_PLAY_STATE>() as size_t,
    ) as LPDMUS_PRIVATE_TEMPO_PLAY_STATE;
    if pState.is_null() {
        return E_OUTOFMEMORY;
    }

    /* TODO real fill useful data */
    (*pState).dummy = 0;
    *ppStateData = pState as *mut ::core::ffi::c_void;
    return S_OK;
}

unsafe extern "system" fn tempo_track_EndPlay(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);

    let mut pState: LPDMUS_PRIVATE_TEMPO_PLAY_STATE = pStateData as LPDMUS_PRIVATE_TEMPO_PLAY_STATE;

    if pStateData.is_null() {
        return E_POINTER;
    }
    /** TODO real clean up */
    free(pState as *mut core::ffi::c_void);
    return S_OK;
}
unsafe extern "system" fn tempo_track_Play(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut ::core::ffi::c_void,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    mtOffset: MUSIC_TIME,
    dwFlags: DWORD,
    pPerf: *mut IDirectMusicPerformance,
    pSegSt: *mut IDirectMusicSegmentState,
    dwVirtualID: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = This;
    let _ = pStateData;
    let _ = mtStart;
    let _ = mtEnd;
    let _ = mtOffset;
    let _ = dwFlags;
    let _ = pPerf;
    let _ = pSegSt;
    let _ = dwVirtualID;
    /** should use IDirectMusicPerformance_SendPMsg here */
    return S_OK;
}

unsafe extern "system" fn tempo_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: REFGUID, music_time: MUSIC_TIME, out_next_time: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    let mut item: *mut tempo_entry = core::ptr::null_mut();
    let mut next_item: *mut tempo_entry = core::ptr::null_mut();
    let tempo: *mut DMUS_TEMPO_PARAM = param as *mut DMUS_TEMPO_PARAM;
    let mut next_time: MUSIC_TIME = 0;

    TRACE!("(%p, %s, %ld, %p, %p)\n", This, debugstr_dmguid(type_0), music_time, out_next_time, param);

    if param.is_null() {
        return E_POINTER;
    }

    // Diverges from the C, which compares a NULL `type_0` against the GUIDs it handles.
    if type_0.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_TempoParam)) == false {
        return DMUS_E_GET_UNSUPPORTED;
    }
    if list_empty(core::ptr::addr_of_mut!((*This).items)) != 0 {
        return DMUS_E_NOT_FOUND;
    }

    /* if music_time is before the first item, we return the first item. */
    item = ((*This).items.next as *mut u8)
        .sub(core::mem::offset_of!(tempo_entry, entry)) as *mut tempo_entry;
    next_item = ((*item).entry.next as *mut u8)
        .sub(core::mem::offset_of!(tempo_entry, entry)) as *mut tempo_entry;
    while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*This).items) {
        (*tempo).mtTime = (*item).item.lTime - music_time;
        (*tempo).dblTempo = (*item).item.dblTempo;

        next_time = (*tempo).mtTime;
        if next_time > 0 {
            break;
        }
        next_time = 0;
        if (*item).entry.next == core::ptr::addr_of_mut!((*This).items) {
            break;
        }
        next_time = (*next_item).item.lTime - music_time;
        if next_time > 0 {
            break;
        }

        item = next_item;
        next_item = ((*item).entry.next as *mut u8)
            .sub(core::mem::offset_of!(tempo_entry, entry)) as *mut tempo_entry;
    }

    if !out_next_time.is_null() {
        *out_next_time = next_time;
    }
    return S_OK;
}
unsafe extern "system" fn tempo_track_SetParam(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    time: MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which compares a NULL `type_0` against the GUIDs it handles.
    if type_0.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_DisableTempo)) != false {
        if param.is_null() {
            return DMUS_E_TYPE_DISABLED;
        }
        return S_OK;
    }
    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_EnableTempo)) != false {
        if param.is_null() {
            return DMUS_E_TYPE_DISABLED;
        }
        return S_OK;
    }
    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_TempoParam)) != false {
        let mut item: *mut tempo_entry = core::ptr::null_mut::<tempo_entry>();
        let mut next_item: *mut tempo_entry = core::ptr::null_mut::<tempo_entry>();
        let mut tempo_param: *mut DMUS_TEMPO_PARAM = param as *mut DMUS_TEMPO_PARAM;
        let mut entry: *mut tempo_entry = core::ptr::null_mut::<tempo_entry>();
        if param.is_null() {
            return E_POINTER;
        }
        entry = calloc(
            1 as size_t,
            core::mem::size_of::<tempo_entry>() as size_t,
        ) as *mut tempo_entry;
        if entry.is_null() {
            return E_OUTOFMEMORY;
        }
        (*entry).item.lTime = time;
        (*entry).item.dblTempo = (*tempo_param).dblTempo;
        if list_empty(core::ptr::addr_of_mut!((*This).items)) != 0 {
            list_add_tail(
                core::ptr::addr_of_mut!((*This).items),
                core::ptr::addr_of_mut!((*entry).entry),
            );
        } else {
            item = ((*This).items.next as *mut u8).offset(
                -(core::mem::offset_of!(tempo_entry, entry) as isize),
            ) as *mut tempo_entry;
            next_item = ((*item).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(tempo_entry, entry) as isize),
            ) as *mut tempo_entry;
            while core::ptr::addr_of_mut!((*item).entry)
                != core::ptr::addr_of_mut!((*This).items)
            {
                if (*item).entry.next == core::ptr::addr_of_mut!((*This).items)
                    || (*next_item).item.lTime > time
                {
                    list_add_after(
                        core::ptr::addr_of_mut!((*item).entry),
                        core::ptr::addr_of_mut!((*entry).entry),
                    );
                    break;
                } else {
                    item = next_item;
                    next_item = ((*item).entry.next as *mut u8).offset(
                        -(core::mem::offset_of!(tempo_entry, entry) as isize),
                    ) as *mut tempo_entry;
                }
            }
        }
        return S_OK;
    }

    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn tempo_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: *const GUID) -> HRESULT {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which compares a NULL `rguidType` against the GUIDs it handles.
    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_DisableTempo)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_EnableTempo)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_TempoParam)) != false
    {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}
unsafe extern "system" fn tempo_track_AddNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!(
        "(%p, %s): method not implemented\n",
        This,
        debugstr_dmguid(notiftype)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn tempo_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn tempo_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "system" fn tempo_track_PlayEx(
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
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn tempo_track_GetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, prtNext: *mut REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as u64), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn tempo_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn tempo_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, trackgroup: DWORD, track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn tempo_track_Join(
    iface: *mut IDirectMusicTrack8,
    pNewTrack: *mut IDirectMusicTrack,
    mtJoin: MUSIC_TIME,
    pContext: *mut IUnknown,
    dwTrackGroup: DWORD,
    ppResultTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %p, %ld, %p, %ld, %p): stub\n",
        This,
        pNewTrack,
        mtJoin,
        pContext,
        dwTrackGroup,
        ppResultTrack
    );
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(mut iface: *mut IPersistStream) -> *mut IDirectMusicTempoTrack {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectMusicTempoTrack, dmobj.IPersistStream_iface),
    ) as *mut IDirectMusicTempoTrack;
}

unsafe extern "system" fn tempo_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut IDirectMusicTempoTrack = impl_from_IPersistStream(iface);
    let mut chunk: chunk_entry = core::mem::zeroed::<chunk_entry>();
    let mut items: *mut DMUS_IO_TEMPO_ITEM = core::ptr::null_mut();
    let mut i: ULONG = 0;
    let mut hr: HRESULT;
    let mut count: UINT = core::mem::zeroed();

    if stream.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr != S_OK {
        return hr;
    }
    if chunk.id != DMUS_FOURCC_TEMPO_TRACK {
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    hr = stream_chunk_get_array(
        stream,
        core::ptr::addr_of_mut!(chunk),
        core::ptr::addr_of_mut!(items) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(count),
        core::mem::size_of::<DMUS_IO_TEMPO_ITEM>() as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    i = 0;
    while i < count {
        let mut entry: *mut tempo_entry = calloc(
            1 as usize,
            core::mem::size_of::<tempo_entry>(),
        ) as *mut tempo_entry;
        if entry.is_null() {
            hr = E_OUTOFMEMORY;
            break;
        }

        (*entry).item = *items.offset(i as isize);
        list_add_tail(
            core::ptr::addr_of_mut!((*This).items),
            core::ptr::addr_of_mut!((*entry).entry),
        );

        WINE_TRACE_!(__wine_dbch_dmfile, "DMUS_IO_TEMPO_ITEM #%lu\n", i);
        WINE_TRACE_!(__wine_dbch_dmfile, " - lTime = %lu\n", (*items.offset(i as isize)).lTime);
        WINE_TRACE_!(__wine_dbch_dmfile, " - dblTempo = %g\n", (*items.offset(i as isize)).dblTempo);

        i = i.wrapping_add(1);
    }

    free(items as *mut core::ffi::c_void);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmtempotrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicTempoTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1 as size_t, core::mem::size_of::<IDirectMusicTempoTrack>() as size_t) as *mut IDirectMusicTempoTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = core::ptr::addr_of!(dmtrack8_vtbl) as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicTempoTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);
    list_init(core::ptr::addr_of_mut!((*track).items));

    hr = IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface), lpcGUID, ppobj);
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from tempotrack.c by vtbl_gen.py
/// tempotrack.c:319 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(tempo_track_QueryInterface),
    AddRef: Some(tempo_track_AddRef),
    Release: Some(tempo_track_Release),
    Init: Some(tempo_track_Init),
    InitPlay: Some(tempo_track_InitPlay),
    EndPlay: Some(tempo_track_EndPlay),
    Play: Some(tempo_track_Play),
    GetParam: Some(tempo_track_GetParam),
    SetParam: Some(tempo_track_SetParam),
    IsParamSupported: Some(tempo_track_IsParamSupported),
    AddNotificationType: Some(tempo_track_AddNotificationType),
    RemoveNotificationType: Some(tempo_track_RemoveNotificationType),
    Clone: Some(tempo_track_Clone),
    PlayEx: Some(tempo_track_PlayEx),
    GetParamEx: Some(tempo_track_GetParamEx),
    SetParamEx: Some(tempo_track_SetParamEx),
    Compose: Some(tempo_track_Compose),
    Join: Some(tempo_track_Join),
};

/// tempotrack.c:390 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(tempo_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
