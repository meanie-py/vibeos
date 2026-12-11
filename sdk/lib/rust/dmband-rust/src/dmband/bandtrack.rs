use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmband): debug channel declaration, no Rust equivalent emitted.

#[repr(C)]
pub struct band_entry {
    pub entry: list,
    pub head: DMUS_IO_BAND_ITEM_HEADER2,
    pub band: *mut IDirectMusicBand,
}
pub type Pband_entry = *mut band_entry;

#[repr(C)]
pub struct band_track {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub header: DMUS_IO_BAND_TRACK_HEADER,
    pub bands: list,
}
pub type Pband_track = *mut band_track;

unsafe extern "C" fn band_entry_destroy(entry: *mut band_entry) {
    IDirectMusicTrack_Release(((*entry).band).cast());
    free(entry as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut band_track {
    return (iface as *mut u8).sub(core::mem::offset_of!(band_track, IDirectMusicTrack8_iface)) as *mut band_track;
}

unsafe extern "system" fn band_track_QueryInterface(
    iface: *mut IDirectMusicTrack8,
    riid: *const IID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);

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

unsafe extern "system" fn band_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn band_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        let mut entry: *mut band_entry = core::ptr::null_mut::<band_entry>();
        let mut next: *mut band_entry = core::ptr::null_mut::<band_entry>();
        entry = ((*This).bands.next as *mut u8)
            .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        next = ((*entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).bands) {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            band_entry_destroy(entry);
            entry = next;
            next = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        }

        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn band_track_Init(iface: *mut IDirectMusicTrack8, segment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, segment);
    if segment.is_null() {
        return E_POINTER;
    }
    return S_OK;
}
unsafe extern "system" fn band_track_InitPlay(
    mut iface: *mut IDirectMusicTrack8,
    mut segment_state: *mut IDirectMusicSegmentState,
    mut performance: *mut IDirectMusicPerformance,
    mut state_data: *mut *mut ::core::ffi::c_void,
    mut virtual_track8id: DWORD,
    mut flags: DWORD,
) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let mut entry: *mut band_entry = ::core::ptr::null_mut::<band_entry>();
    let mut hr: HRESULT = 0;
    WINE_FIXME!("(%p, %p, %p, %p, %ld, %lx): semi-stub\n", This, segment_state, performance, state_data, virtual_track8id, flags);

    if performance.is_null() {
        return E_POINTER;
    }

    if (*This).header.bAutoDownload != 0 {
        entry = ((*This).bands.next as *mut u8)
            .offset(-(core::mem::offset_of!(band_entry, entry) as isize))
            as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry)
            != core::ptr::addr_of_mut!((*This).bands)
        {
            hr = IDirectMusicBand_Download(
                (*entry).band,
                performance as *mut IDirectMusicPerformance,
            );
            if hr < 0 {
                return hr;
            }
            entry = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(band_entry, entry) as isize))
                as *mut band_entry;
        }
    }

    return S_OK;
}

unsafe extern "system" fn band_track_EndPlay(iface: *mut IDirectMusicTrack8, state_data: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let mut entry: *mut band_entry;
    let mut hr: HRESULT;

    if (*This).header.bAutoDownload != 0 {
        entry = ((*This).bands.next as *mut u8).sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).bands) {
            hr = IDirectMusicBand_Unload((*entry).band, core::ptr::null_mut());
            if hr < 0 {
                return hr;
            }
            entry = ((*entry).entry.next as *mut u8).sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        }
    }

    return S_OK;
}

unsafe extern "system" fn band_track_Play(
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
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let mut graph: *mut IDirectMusicGraph = core::ptr::null_mut();
    let mut entry: *mut band_entry;
    let mut hr: HRESULT;

    if performance.is_null() {
        return DMUS_S_END;
    }

    if track_flags != 0 {
        FIXME!("track_flags %#lx not implemented\n", track_flags);
    }
    if !segment_state.is_null() {
        FIXME!("segment_state %p not implemented\n", segment_state);
    }

    hr = IDirectMusicPerformance_QueryInterface(
        performance,
        core::ptr::addr_of!(IID_IDirectMusicGraph),
        core::ptr::addr_of_mut!(graph) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    entry = ((*This).bands.next as *mut u8)
        .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
    'list: while core::ptr::addr_of_mut!((*entry).entry)
        != core::ptr::addr_of_mut!((*This).bands)
    {
        let mut music_time: MUSIC_TIME = (*entry).head.lBandTimeLogical;
        'next: {
            if music_time == -1
                && (track_flags & DMUS_TRACKF_START) == 0
            {
                break 'next;
            } else if music_time != -1 {
                if music_time < start_time || music_time >= end_time {
                    break 'next;
                }
                music_time += time_offset;
            }

            hr = band_send_messages(
                (*entry).band,
                performance,
                graph,
                music_time,
                track_id,
            );
            if hr < 0 {
                break 'list;
            }
        }

        entry = ((*entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
    }

    IDirectMusicGraph_Release(graph);
    return hr;
}

unsafe extern "system" fn band_track_GetParam(
    iface: *mut IDirectMusicTrack8,
    type_: REFGUID,
    time: MUSIC_TIME,
    out_next: *mut MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let mut band: *mut band_entry = core::ptr::null_mut::<band_entry>();
    let mut next_band: *mut band_entry = core::ptr::null_mut::<band_entry>();
    let mut bandparam: *mut DMUS_BAND_PARAM = core::ptr::null_mut::<DMUS_BAND_PARAM>();

    WINE_TRACE!("(%p, %s, %ld, %p, %p)\n", This, debugstr_dmguid(type_), time, out_next, param);

    if type_.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_, &raw const GUID_BandParam as *const GUID) == false {
        return DMUS_E_GET_UNSUPPORTED;
    }
    if list_empty(&raw mut (*This).bands) != 0 {
        return DMUS_E_NOT_FOUND;
    }

    bandparam = param as *mut DMUS_BAND_PARAM;
    // Diverges from the C, which stores the band through a NULL `param`.
    if bandparam.is_null() {
        return E_POINTER;
    }
    if !out_next.is_null() {
        *out_next = 0;
    }

    band = ((*This).bands.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(band_entry, entry) as isize),
    ) as *mut band_entry;
    next_band = ((*band).entry.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(band_entry, entry) as isize),
    ) as *mut band_entry;
    while &raw mut (*band).entry != &raw mut (*This).bands {
        /* we want to return the first band even when there's nothing with lBandTime <= time */
        (*bandparam).pBand = (*band).band;
        (*bandparam).mtTimePhysical = (*band).head.lBandTimePhysical;
        if (*band).entry.next == &raw mut (*This).bands {
            break;
        }
        if !out_next.is_null() {
            *out_next = (*next_band).head.lBandTimeLogical;
        }
        if (*next_band).head.lBandTimeLogical > time {
            break;
        }
        band = next_band;
        next_band = ((*band).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(band_entry, entry) as isize),
        ) as *mut band_entry;
    }

    IDirectMusicBand_AddRef((*bandparam).pBand);
    return S_OK;
}

unsafe extern "system" fn band_track_SetParam(
    iface: *mut IDirectMusicTrack8,
    type_: *const GUID,
    time: MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(type_), time, param);

    if type_.is_null() {
        return E_POINTER;
    }
    if (IDirectMusicTrack8_IsParamSupported(iface, type_)) < 0 {
        return DMUS_E_TYPE_UNSUPPORTED;
    }

    if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_BandParam)) != false {
        let mut new_entry: *mut band_entry = core::ptr::null_mut();
        let mut entry: *mut band_entry = core::ptr::null_mut();
        let mut next_entry: *mut band_entry = core::ptr::null_mut();
        let band_param: *mut DMUS_BAND_PARAM = param as *mut DMUS_BAND_PARAM;
        if band_param.is_null() || (*band_param).pBand.is_null() {
            return E_POINTER;
        }
        new_entry = calloc(
            1,
            core::mem::size_of::<band_entry>(),
        ) as *mut band_entry;
        if new_entry.is_null() {
            return E_OUTOFMEMORY;
        }
        (*new_entry).band = (*band_param).pBand;
        (*new_entry).head.lBandTimeLogical = time;
        (*new_entry).head.lBandTimePhysical = (*band_param).mtTimePhysical;
        IDirectMusicBand_AddRef((*new_entry).band);
        if list_empty(core::ptr::addr_of_mut!((*This).bands)) != 0 {
            list_add_tail(
                core::ptr::addr_of_mut!((*This).bands),
                core::ptr::addr_of_mut!((*new_entry).entry),
            );
        } else if (*(((*This).bands.next as *mut u8).sub(core::mem::offset_of!(band_entry, entry))
            as *mut band_entry))
            .head
            .lBandTimeLogical
            > time
        {
            // Diverges from the C, whose walk only ever inserts AFTER an entry: a band earlier
            // than the first one landed second, out of the time order GetParam's walk (and
            // Play's) assumes.
            list_add_head(
                core::ptr::addr_of_mut!((*This).bands),
                core::ptr::addr_of_mut!((*new_entry).entry),
            );
        } else {
            entry = ((*This).bands.next as *mut u8)
                .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
            next_entry = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
            while core::ptr::addr_of_mut!((*entry).entry)
                != core::ptr::addr_of_mut!((*This).bands)
            {
                if (*entry).entry.next == core::ptr::addr_of_mut!((*This).bands)
                    || (*next_entry).head.lBandTimeLogical > time
                {
                    list_add_after(
                        core::ptr::addr_of_mut!((*entry).entry),
                        core::ptr::addr_of_mut!((*new_entry).entry),
                    );
                    break;
                }
                entry = next_entry;
                next_entry = ((*entry).entry.next as *mut u8)
                    .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
            }
        }
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Clear_All_Bands)) != false {
        FIXME!("GUID_Clear_All_Bands not handled yet\n");
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_ConnectToDLSCollection)) != false {
        let mut entry: *mut band_entry = core::ptr::null_mut();

        entry = ((*This).bands.next as *mut u8)
            .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry)
            != core::ptr::addr_of_mut!((*This).bands)
        {
            band_connect_to_collection((*entry).band, param as *mut IDirectMusicCollection);
            entry = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        }
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Disable_Auto_Download)) != false {
        (*This).header.bAutoDownload = (FALSE as i32);
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Download)) != false {
        FIXME!("GUID_Download not handled yet\n");
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_DownloadToAudioPath)) != false {
        let mut performance: *mut IDirectMusicPerformance = core::ptr::null_mut();
        let mut audio_path: *mut IDirectMusicAudioPath = core::ptr::null_mut();
        let object: *mut IUnknown = param as *mut IUnknown;
        let mut entry: *mut band_entry = core::ptr::null_mut();
        let mut hr: HRESULT = 0;

        // Diverges from the C, which calls QueryInterface through a NULL `param`.
        if object.is_null() {
            return E_POINTER;
        }

        hr = IDirectMusicAudioPath_QueryInterface(
            (object).cast(),
            core::ptr::addr_of!(IID_IDirectMusicPerformance8),
            core::ptr::addr_of_mut!(performance) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 && {
            hr = IDirectMusicAudioPath_QueryInterface(
                (object).cast(),
                core::ptr::addr_of!(IID_IDirectMusicAudioPath),
                core::ptr::addr_of_mut!(audio_path) as *mut *mut core::ffi::c_void,
            );
            hr >= 0
        } {
            hr = IDirectMusicAudioPath_GetObjectInPath(
                audio_path,
                DMUS_PCHANNEL_ALL,
                DMUS_PATH_PERFORMANCE,
                0,
                core::ptr::addr_of!(GUID_All_Objects),
                0,
                core::ptr::addr_of!(IID_IDirectMusicPerformance8),
                core::ptr::addr_of_mut!(performance) as *mut *mut core::ffi::c_void,
            );
            IDirectMusicAudioPath_Release(audio_path);
        }

        if hr < 0 {
            WARN!("Failed to get IDirectMusicPerformance from param %p\n", param);
            return hr;
        }

        entry = ((*This).bands.next as *mut u8)
            .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry)
            != core::ptr::addr_of_mut!((*This).bands)
        {
            hr = IDirectMusicBand_Download((*entry).band, performance as *mut IDirectMusicPerformance);
            if hr < 0 {
                break;
            }
            entry = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        }

        IDirectMusicPerformance_Release(performance);
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Enable_Auto_Download)) != false {
        (*This).header.bAutoDownload = (TRUE as i32);
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_IDirectMusicBand)) != false {
        FIXME!("GUID_IDirectMusicBand not handled yet\n");
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_StandardMIDIFile)) != false {
        FIXME!("GUID_StandardMIDIFile not handled yet\n");
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_UnloadFromAudioPath)) != false {
        let mut entry: *mut band_entry = core::ptr::null_mut();
        let mut hr: HRESULT = 0;

        entry = ((*This).bands.next as *mut u8)
            .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry)
            != core::ptr::addr_of_mut!((*This).bands)
        {
            hr = IDirectMusicBand_Unload((*entry).band, core::ptr::null_mut());
            if hr < 0 {
                break;
            }
            entry = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(band_entry, entry)) as *mut band_entry;
        }
    }

    return S_OK;
}
unsafe extern "system" fn band_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: *const GUID) -> HRESULT {
    let This: *mut band_track = impl_from_IDirectMusicTrack8(iface);

    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_BandParam)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Clear_All_Bands)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_ConnectToDLSCollection)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Disable_Auto_Download)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Download)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_DownloadToAudioPath)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Enable_Auto_Download)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_IDirectMusicBand)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_StandardMIDIFile)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Unload)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_UnloadFromAudioPath)) != false
    {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn band_track_AddNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    let _ = notiftype;
    return E_NOTIMPL;
}

unsafe extern "system" fn band_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn band_track_Clone(
    iface: *mut IDirectMusicTrack8,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    ppTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    WARN!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "system" fn band_track_PlayEx(iface: *mut IDirectMusicTrack8, state_data: *mut ::core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, flags: DWORD, performance: *mut IDirectMusicPerformance, segment_state: *mut IDirectMusicSegmentState, virtual_id: DWORD) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %lx, %p, %p, %ld): stub\n", This, state_data, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), flags, performance, segment_state, virtual_id);
    return S_OK;
}
unsafe extern "system" fn band_track_GetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: REFGUID,
    rtTime: REFERENCE_TIME,
    rtNext: *mut REFERENCE_TIME,
    param: *mut core::ffi::c_void,
    state_data: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %lx): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), rtNext, param, state_data, flags);
    return S_OK;
}

unsafe extern "system" fn band_track_SetParamEx(
    mut iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    mut rtTime: REFERENCE_TIME,
    mut param: *mut ::core::ffi::c_void,
    mut state_data: *mut ::core::ffi::c_void,
    mut flags: DWORD,
) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %lx): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), param, state_data, flags);
    return S_OK;
}

unsafe extern "system" fn band_track_Compose(
    mut iface: *mut IDirectMusicTrack8,
    mut context: *mut IUnknown,
    mut trackgroup: DWORD,
    mut track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn band_track_Join(iface: *mut IDirectMusicTrack8, pNewTrack: *mut IDirectMusicTrack, mtJoin: MUSIC_TIME, pContext: *mut IUnknown, dwTrackGroup: DWORD, ppResultTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut band_track = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "C" fn parse_lbnd_list(
    mut This: *mut band_track,
    mut stream: *mut IStream,
    mut parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut header2: DMUS_IO_BAND_ITEM_HEADER2 = core::mem::zeroed();
    let mut entry: *mut band_entry = core::ptr::null_mut::<band_entry>();
    let mut band: *mut IDirectMusicBand = core::ptr::null_mut::<IDirectMusicBand>();
    let mut hr: HRESULT = 0;
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        let idtype = MAKE_IDTYPE!(chunk.id, chunk.type_);
        'sw: {
            match idtype {
                __c if __c == DMUS_FOURCC_BANDITEM_CHUNK as _ => {
                    let mut header: DMUS_IO_BAND_ITEM_HEADER = core::mem::zeroed();

                    hr = stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!(header) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_BAND_ITEM_HEADER>() as ULONG,
                    );
                    if hr >= 0 {
                        header2.lBandTimeLogical = header.lBandTime;
                        header2.lBandTimePhysical = header.lBandTime;
                    }

                    break 'sw;
                }

                __c if __c == DMUS_FOURCC_BANDITEM_CHUNK2 as _ => {
                    hr = stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!(header2) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_BAND_ITEM_HEADER2>() as ULONG,
                    );
                    break 'sw;
                }

                _ if idtype == MAKE_IDTYPE!(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM) => {
                    let mut persist: *mut IPersistStream =
                        core::ptr::null_mut::<IPersistStream>();

                    // A second band form in one item replaces the first; the C leaked it.
                    if !band.is_null() {
                        IDirectMusicBand_Release(band);
                        band = core::ptr::null_mut();
                    }
                    hr = CoCreateInstance(
                        core::ptr::addr_of!(CLSID_DirectMusicBand),
                        core::ptr::null_mut::<IUnknown>(),
                        CLSCTX_INPROC_SERVER as DWORD,
                        core::ptr::addr_of!(IID_IDirectMusicBand),
                        core::ptr::addr_of_mut!(band) as *mut LPVOID,
                    );
                    if hr < 0 {
                        break 'sw;
                    }

                    hr = IDirectMusicBand_QueryInterface(
                        band,
                        core::ptr::addr_of!(IID_IPersistStream),
                        core::ptr::addr_of_mut!(persist) as *mut *mut core::ffi::c_void,
                    );
                    if hr >= 0 {
                        hr = stream_reset_chunk_start(stream, core::ptr::addr_of_mut!(chunk));
                        if hr >= 0 {
                            hr = IPersistStream_Load(persist, stream);
                        }
                        IPersistStream_Release(persist);
                    }

                    break 'sw;
                }

                _ => {
                    FIXME!(
                        "Ignoring chunk %s %s\n",
                        debugstr_fourcc(chunk.id),
                        debugstr_fourcc(chunk.type_)
                    );
                    break 'sw;
                }
            }
        }

        if hr < 0 {
            break;
        }
    }

    // Diverges from the C in two ways. An item with no band form reached AddRef with an
    // uninitialized `band` there; here it is refused, as the band object refuses a stream
    // that is not a band. And the entry takes over CoCreateInstance's reference instead of
    // adding one -- band_entry_destroy releases once, so the C leaked every loaded band, plus
    // the band of any item whose load failed.
    if hr < 0 {
        if !band.is_null() {
            IDirectMusicBand_Release(band);
        }
        return hr;
    }
    if band.is_null() {
        return DMUS_E_INVALID_BAND;
    }

    entry = calloc(
        1,
        core::mem::size_of::<band_entry>() as size_t,
    ) as *mut band_entry;
    if entry.is_null() {
        IDirectMusicBand_Release(band);
        return E_OUTOFMEMORY;
    }
    (*entry).head = header2;
    (*entry).band = band;
    list_add_tail(
        core::ptr::addr_of_mut!((*This).bands),
        core::ptr::addr_of_mut!((*entry).entry),
    );

    return S_OK;
}

unsafe extern "C" fn parse_lbdl_list(
    This: *mut band_track,
    stream: *mut IStream,
    parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT = 0;
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        if MAKE_IDTYPE!(chunk.id, chunk.type_) == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_BAND_LIST) {
            hr = parse_lbnd_list(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            WINE_FIXME!("Ignoring chunk %s %s\n", debugstr_fourcc(chunk.id as ::core::ffi::c_uint), debugstr_fourcc(chunk.type_ as ::core::ffi::c_uint));
        }
        if hr < 0 {
            break;
        }
    }
    return S_OK;
}

unsafe extern "C" fn parse_dmbt_chunk(
    This: *mut band_track,
    stream: *mut IStream,
    parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT;

    if {
        hr = dmobj_parsedescriptor(
            stream,
            parent,
            core::ptr::addr_of_mut!((*This).dmobj.desc),
            DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_NAME_INAM | DMUS_OBJ_VERSION,
        );
        hr < 0
    } || {
        hr = stream_reset_chunk_data(stream, parent);
        hr < 0
    } {
        return hr;
    }

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        // The translation hand-expanded MAKE_IDTYPE for the LIST arms with id and type
        // swapped, so the bands LIST was "ignored" and every track loaded empty; the
        // module's own macro cannot be spelled backwards.
        let key: UINT64 = MAKE_IDTYPE!(chunk.id, chunk.type_);

        if key == (DMUS_FOURCC_GUID_CHUNK as UINT64)
            || key == (DMUS_FOURCC_VERSION_CHUNK as UINT64)
            || key == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST)
        {
            // already parsed by dmobj_parsedescriptor
        } else if key == (DMUS_FOURCC_BANDTRACK_CHUNK as UINT64) {
            hr = stream_chunk_get_data(
                stream,
                core::ptr::addr_of_mut!(chunk),
                core::ptr::addr_of_mut!((*This).header) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<DMUS_IO_BAND_TRACK_HEADER>() as ULONG,
            );
        } else if key == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_BANDS_LIST) {
            hr = parse_lbdl_list(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            FIXME!(
                "Ignoring chunk %s %s\n",
                debugstr_fourcc(chunk.id as ::core::ffi::c_uint),
                debugstr_fourcc(chunk.type_ as ::core::ffi::c_uint)
            );
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut band_track {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(band_track, dmobj.IPersistStream_iface)) as *mut band_track;
}

unsafe extern "system" fn band_track_persist_stream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut band_track = impl_from_IPersistStream(iface);
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr == S_OK {
        if MAKE_IDTYPE!(chunk.id, chunk.type_) == MAKE_IDTYPE!(FOURCC_RIFF, DMUS_FOURCC_BANDTRACK_FORM) {
            hr = parse_dmbt_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            WARN!("Invalid band track chunk %s %s\n", debugstr_fourcc(chunk.id as u32), debugstr_fourcc(chunk.type_ as u32));
            hr = DMUS_E_UNSUPPORTED_STREAM;
        }
    }

    stream_skip_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr < 0 {
        return hr;
    }

    if ((TRACE_ON!(__wine_dbch_dmband)) != 0) {
        let mut entry: *mut band_entry = core::ptr::null_mut();
        let mut i: i32 = 0;

        dump_DMUS_OBJECTDESC(core::ptr::addr_of_mut!((*This).dmobj.desc));

        TRACE!("Loaded DirectMusicBandTrack %p\n", This);
        TRACE!(" - header:\n");
        TRACE!("    - bAutoDownload: %u\n", (*This).header.bAutoDownload);
        TRACE!(" - bands:\n");

        entry = ((*This).bands.next as *mut u8)
            .offset(-(core::mem::offset_of!(band_entry, entry) as isize)) as *mut band_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).bands) {
            let fresh15 = i;
            i = i + 1;
            TRACE!("    - band[%u]: %p\n", fresh15, (*entry).band);
            TRACE!("        - lBandTimeLogical: %ld\n", (*entry).head.lBandTimeLogical);
            TRACE!("        - lBandTimePhysical: %ld\n", (*entry).head.lBandTimePhysical);
            entry = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(band_entry, entry) as isize)) as *mut band_entry;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmbandtrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut band_track = core::ptr::null_mut();
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL `ppobj`.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<band_track>()) as *mut band_track;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = core::ptr::addr_of!(band_track_vtbl) as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicBandTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(band_track_persist_stream_vtbl) as *const IPersistStreamVtbl;
    list_init(core::ptr::addr_of_mut!((*track).bands));

    hr = IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface), lpcGUID, ppobj);
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from bandtrack.c by vtbl_gen.py
/// bandtrack.c:435 `static const IDirectMusicTrack8Vtbl band_track_vtbl`  (slot order: rust:types_amd64.rs)
pub static band_track_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(band_track_QueryInterface),
    AddRef: Some(band_track_AddRef),
    Release: Some(band_track_Release),
    Init: Some(band_track_Init),
    InitPlay: Some(band_track_InitPlay),
    EndPlay: Some(band_track_EndPlay),
    Play: Some(band_track_Play),
    GetParam: Some(band_track_GetParam),
    SetParam: Some(band_track_SetParam),
    IsParamSupported: Some(band_track_IsParamSupported),
    AddNotificationType: Some(band_track_AddNotificationType),
    RemoveNotificationType: Some(band_track_RemoveNotificationType),
    Clone: Some(band_track_Clone),
    PlayEx: Some(band_track_PlayEx),
    GetParamEx: Some(band_track_GetParamEx),
    SetParamEx: Some(band_track_SetParamEx),
    Compose: Some(band_track_Compose),
    Join: Some(band_track_Join),
};

/// bandtrack.c:640 `static const IPersistStreamVtbl band_track_persist_stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static band_track_persist_stream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(band_track_persist_stream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
