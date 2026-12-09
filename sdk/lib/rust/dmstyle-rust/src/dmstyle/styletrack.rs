use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmstyle);

#[repr(C)]
pub struct style_item {
    pub entry: list,
    pub timestamp: DWORD,
    pub dmstyle: *mut IDirectMusicStyle8,
}

#[repr(C)]
pub struct IDirectMusicStyleTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub Items: list,
}

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicStyleTrack {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicStyleTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicStyleTrack;
}

unsafe extern "system" fn style_track_QueryInterface(
    iface: *mut IDirectMusicTrack8,
    riid: *const IID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL out-pointer.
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

unsafe extern "system" fn style_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    return ref_0 as ULONG;
}
unsafe extern "system" fn style_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        let mut item: *mut style_item;
        let mut item2: *mut style_item;
        item = ((*This).Items.next as *mut u8)
            .sub(core::mem::offset_of!(style_item, entry)) as *mut style_item;
        item2 = ((*item).entry.next as *mut u8)
            .sub(core::mem::offset_of!(style_item, entry)) as *mut style_item;
        while core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*This).Items) {
            list_remove(core::ptr::addr_of_mut!((*item).entry));
            IDirectMusicStyle8_Release((*item).dmstyle);
            free(item as *mut core::ffi::c_void);
            item = item2;
            item2 = ((*item).entry.next as *mut u8)
                .sub(core::mem::offset_of!(style_item, entry)) as *mut style_item;
        }

        free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn style_track_Init(
    iface: *mut IDirectMusicTrack8,
    pSegment: *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn style_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn style_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn style_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
        let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
	FIXME!("(%p, %p, %ld, %ld, %ld, %ld, %p, %p, %ld): stub\n", This, pStateData, mtStart, mtEnd, mtOffset, dwFlags, pPerf, pSegSt, dwVirtualID);
	return S_OK;
}

unsafe extern "system" fn style_track_GetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut c_void) -> HRESULT {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    let mut item: *mut style_item = core::ptr::null_mut();

    TRACE!("(%p, %s, %ld, %p, %p):\n", This, debugstr_dmguid(type_), time, next, param);

    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of!(GUID_IDirectMusicStyle), type_) != false {
        item = ((*This).Items.next as *mut u8).offset(-(core::mem::offset_of!(style_item, entry) as isize)) as *mut style_item;
        if core::ptr::addr_of_mut!((*item).entry) != core::ptr::addr_of_mut!((*This).Items) {
            // Diverges from the C, which stores the style through a NULL `param`.
            if param.is_null() {
                return E_POINTER;
            }
            IDirectMusicStyle8_AddRef((*item).dmstyle);
            *(param as *mut *mut IDirectMusicStyle8) = (*item).dmstyle;

            return S_OK;
        }

        return DMUS_E_NOT_FOUND;
    } else if IsEqualGUID!(core::ptr::addr_of!(GUID_TimeSignature), type_) != false {
        FIXME!("GUID_TimeSignature not handled yet\n");

        return S_OK;
    }

    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn style_track_SetParam(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    time: MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!(
        "(%p, %s, %ld, %p)\n",
        This,
        debugstr_dmguid(type_0),
        time,
        param
    );

    if type_0.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_DisableTimeSig)) != false {
        FIXME!("GUID_DisableTimeSig not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_EnableTimeSig)) != false {
        FIXME!("GUID_EnableTimeSig not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_IDirectMusicStyle)) != false {
        FIXME!("GUID_IDirectMusicStyle not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_SeedVariations)) != false {
        FIXME!("GUID_SeedVariations not handled yet\n");
        return S_OK;
    }

    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn style_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: *const GUID) -> HRESULT {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);

    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_DisableTimeSig)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_EnableTimeSig)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_IDirectMusicStyle)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_SeedVariations)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_TimeSignature)) != false
    {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn style_track_AddNotificationType(
    iface: *mut IDirectMusicTrack8,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn style_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, rguidNotificationType: REFGUID) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn style_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn style_track_PlayEx(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut ::core::ffi::c_void,
    rtStart: REFERENCE_TIME,
    rtEnd: REFERENCE_TIME,
    rtOffset: REFERENCE_TIME,
    dwFlags: DWORD,
    pPerf: *mut IDirectMusicPerformance,
    pSegSt: *mut IDirectMusicSegmentState,
    dwVirtualID: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn style_track_GetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, prtNext: *mut REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = rguidType;
    let _ = rtTime;
    let _ = prtNext;
    let _ = pParam;
    let _ = pStateData;
    let _ = dwFlags;
    let _ = This;
    return S_OK;
}

unsafe extern "system" fn style_track_SetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    pParam: *mut core::ffi::c_void,
    pStateData: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %s, 0x%s, %p, %p, %ld): stub\n",
        This,
        debugstr_dmguid(rguidType),
        wine_dbgstr_longlong(rtTime as u64),
        pParam,
        pStateData,
        dwFlags
    );
    return S_OK;
}
unsafe extern "system" fn style_track_Compose(
    iface: *mut IDirectMusicTrack8,
    context: *mut IUnknown,
    trackgroup: DWORD,
    track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!(
        "(%p, %p, %ld, %p): method not implemented\n",
        This,
        context,
        trackgroup,
        track
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn style_track_Join(iface: *mut IDirectMusicTrack8, pNewTrack: *mut IDirectMusicTrack, mtJoin: MUSIC_TIME, pContext: *mut IUnknown, dwTrackGroup: DWORD, ppResultTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let This: *mut IDirectMusicStyleTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p, %ld, %p, %ld, %p): stub\n", This, pNewTrack, mtJoin, pContext, dwTrackGroup, ppResultTrack);
    return S_OK;
}

unsafe extern "C" fn parse_style_ref(
    This: *mut IDirectMusicStyleTrack,
    stream: *mut IStream,
    strf: *const chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = strf;
    let mut dmobj: *mut IDirectMusicObject = core::ptr::null_mut();
    let mut item: *mut style_item = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    'error: {
        /* First chunk is a timestamp */
        if stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk)) != S_OK
            || chunk.id != DMUS_FOURCC_TIME_STAMP_CHUNK
        {
            return DMUS_E_CHUNKNOTFOUND;
        }
        item = malloc(core::mem::size_of::<style_item>() as usize) as *mut style_item;
        if item.is_null() {
            return E_OUTOFMEMORY;
        }
        hr = stream_chunk_get_data(
            stream,
            core::ptr::addr_of_mut!(chunk),
            core::ptr::addr_of_mut!((*item).timestamp) as *mut ::core::ffi::c_void,
            core::mem::size_of::<DWORD>() as ULONG,
        );
        if hr < 0 {
            break 'error;
        }

        /* Second chunk is a reference list */
        if stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk)) != S_OK
            || chunk.id != FOURCC_LIST
            || chunk.type_ != DMUS_FOURCC_REF_LIST
        {
            hr = DMUS_E_INVALID_SEGMENTTRIGGERTRACK;
            break 'error;
        }
        hr = dmobj_parsereference(stream, core::ptr::addr_of_mut!(chunk), core::ptr::addr_of_mut!(dmobj));
        if hr < 0 {
            WARN!("Failed to load reference: %#lx\n", hr);
            break 'error;
        }
        hr = IDirectMusicObject_QueryInterface(
            dmobj,
            core::ptr::addr_of!(IID_IDirectMusicStyle8),
            core::ptr::addr_of_mut!((*item).dmstyle) as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            WARN!("Reference not an IDirectMusicStyle8\n");
            IDirectMusicObject_Release(dmobj);
            break 'error;
        }

        list_add_tail(
            core::ptr::addr_of_mut!((*This).Items),
            core::ptr::addr_of_mut!((*item).entry),
        );

        return S_OK;
    }
    free(item as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicStyleTrack {
    return (iface as usize)
        .wrapping_sub(core::mem::offset_of!(IDirectMusicStyleTrack, dmobj.IPersistStream_iface))
        as *mut IDirectMusicStyleTrack;
}
unsafe extern "system" fn IPersistStreamImpl_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    let mut This: *mut IDirectMusicStyleTrack = impl_from_IPersistStream(iface);
    let mut track: chunk_entry = core::mem::zeroed();
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = core::ptr::addr_of_mut!(track);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p, %p): Loading\n", This, stream);

    if stream.is_null() {
        return E_POINTER;
    }

    if stream_get_chunk(stream, core::ptr::addr_of_mut!(track)) != S_OK
        || track.id != FOURCC_LIST
        || track.type_ != DMUS_FOURCC_STYLE_TRACK_LIST
    {
        return DMUS_E_TRACK_NOT_FOUND;
    }

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_STYLE_REF_LIST {
            hr = parse_style_ref(This, stream, core::ptr::addr_of_mut!(chunk));
            if hr < 0 {
                break;
            }
        }
    }

    return if hr >= 0 {
        S_OK
    } else {
        hr
    };
}
#[no_mangle]
pub unsafe extern "C" fn create_dmstyletrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicStyleTrack = core::ptr::null_mut::<IDirectMusicStyleTrack>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicStyleTrack>()) as *mut IDirectMusicStyleTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = core::ptr::addr_of!(dmtrack8_vtbl) as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicStyleTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);
    list_init(core::ptr::addr_of_mut!((*track).Items));

    hr = IDirectMusicTrack8_QueryInterface(
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface),
        lpcGUID,
        ppobj,
    );
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from styletrack.c by vtbl_gen.py
/// styletrack.c:281 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(style_track_QueryInterface),
    AddRef: Some(style_track_AddRef),
    Release: Some(style_track_Release),
    Init: Some(style_track_Init),
    InitPlay: Some(style_track_InitPlay),
    EndPlay: Some(style_track_EndPlay),
    Play: Some(style_track_Play),
    GetParam: Some(style_track_GetParam),
    SetParam: Some(style_track_SetParam),
    IsParamSupported: Some(style_track_IsParamSupported),
    AddNotificationType: Some(style_track_AddNotificationType),
    RemoveNotificationType: Some(style_track_RemoveNotificationType),
    Clone: Some(style_track_Clone),
    PlayEx: Some(style_track_PlayEx),
    GetParamEx: Some(style_track_GetParamEx),
    SetParamEx: Some(style_track_SetParamEx),
    Compose: Some(style_track_Compose),
    Join: Some(style_track_Join),
};

/// styletrack.c:374 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(IPersistStreamImpl_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
