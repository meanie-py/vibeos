use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime);

#[repr(C)]
pub struct IDirectMusicTimeSigTrack {
    pub IDirectMusicTrack_iface: IDirectMusicTrack,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub items: *mut DMUS_IO_TIMESIGNATURE_ITEM,
    pub count: u32,
}
pub type PIDirectMusicTimeSigTrack = *mut IDirectMusicTimeSigTrack;

unsafe extern "C" fn impl_from_IDirectMusicTrack(mut iface: *mut IDirectMusicTrack) -> *mut IDirectMusicTimeSigTrack {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicTimeSigTrack, IDirectMusicTrack_iface)) as *mut IDirectMusicTimeSigTrack;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicTimeSigTrack {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectMusicTimeSigTrack, dmobj.IPersistStream_iface),
    ) as *mut IDirectMusicTimeSigTrack;
}
unsafe extern "system" fn IDirectMusicTrackImpl_QueryInterface(iface: *mut IDirectMusicTrack, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IDirectMusicTrack) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IPersistStream) != 0 {
        *ret_iface = &raw mut (*This).dmobj.IPersistStream_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid as *const GUID), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_AddRef(mut iface: *mut IDirectMusicTrack) -> ULONG {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Release(iface: *mut IDirectMusicTrack) -> ULONG {
    let This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        free((*This).items as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Init(
    iface: *mut IDirectMusicTrack,
    pSegment: *mut IDirectMusicSegment,
) -> HRESULT {
    let This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_InitPlay(iface: *mut IDirectMusicTrack, pSegmentState: *mut IDirectMusicSegmentState, pPerformance: *mut IDirectMusicPerformance, ppStateData: *mut *mut core::ffi::c_void, dwVirtualTrack8ID: DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    let _ = (pSegmentState, pPerformance, ppStateData, dwVirtualTrack8ID, dwFlags, This);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_EndPlay(iface: *mut IDirectMusicTrack, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    let _ = pStateData;
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Play(iface: *mut IDirectMusicTrack, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        FIXME!("(%p, %p, %ld, %ld, %ld, %ld, %p, %p, %ld): stub\n", This, pStateData, mtStart, mtEnd, mtOffset, dwFlags, pPerf, pSegSt, dwVirtualID);
    }
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_GetParam(
    iface: *mut IDirectMusicTrack,
    type_0: *const GUID,
    time: MUSIC_TIME,
    next: *mut MUSIC_TIME,
    param: *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);

    // Diverges from the C, which compares a NULL `type_0` against the GUIDs it handles.
    if type_0.is_null() {
        return E_POINTER;
    }
    WINE_TRACE!("(%p, %s, %ld, %p, %p)\n", This, debugstr_dmguid(type_0), time, next, param);

    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_TimeSignature)) {
        WINE_FIXME!("GUID_TimeSignature not handled yet\n");
        return DMUS_E_NOT_FOUND;
    }

    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn IDirectMusicTrackImpl_SetParam(iface: *mut IDirectMusicTrack, type_: REFGUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);

    // Diverges from the C, which compares a NULL `type_` against the GUIDs it handles.
    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_DisableTimeSig)) != false {
        return S_OK;
    }
    if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_EnableTimeSig)) != false {
        return S_OK;
    }

    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn IDirectMusicTrackImpl_IsParamSupported(iface: *mut IDirectMusicTrack, rguidType: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);

    // Diverges from the C, which compares a NULL `rguidType` against the GUIDs it handles.
    if rguidType.is_null() {
        return E_POINTER;
    }
    TRACE!("(%p, %s)\n", This, debugstr_dmguid(rguidType));
    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_DisableTimeSig))
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_EnableTimeSig))
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_TimeSignature)) {
        TRACE!("param supported\n");
        return S_OK;
    }
    TRACE!("param unsupported\n");
    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn IDirectMusicTrackImpl_AddNotificationType(
    iface: *mut IDirectMusicTrack,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_RemoveNotificationType(
    mut iface: *mut IDirectMusicTrack,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    WINE_FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Clone(iface: *mut IDirectMusicTrack, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IDirectMusicTrack(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "C" fn parse_timetrack_list(
    This: *mut IDirectMusicTimeSigTrack,
    stream: *mut IStream,
    timesig: *mut chunk_entry,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = timesig;
    let mut i: core::ffi::c_int;

    if {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        hr
    } < 0
    {
        WARN!(
            "Failed to read data of %s\n",
            debugstr_chunk(core::ptr::addr_of_mut!(chunk))
        );
        return hr;
    }

    if chunk.id != DMUS_FOURCC_TIMESIGNATURE_TRACK {
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    hr = stream_chunk_get_array(
        stream,
        core::ptr::addr_of_mut!(chunk),
        core::ptr::addr_of_mut!((*This).items) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).count),
        core::mem::size_of::<DMUS_IO_TIMESIGNATURE_ITEM>() as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    i = 0;
    while (i as core::ffi::c_uint) < (*This).count {
        TRACE!("Found DMUS_IO_TIMESIGNATURE_ITEM\n");
        TRACE!(
            "  - lTime %ld\n",
            (*(*This).items.offset(i as isize)).lTime
        );
        TRACE!(
            "  - bBeatsPerMeasure %d\n",
            (*(*This).items.offset(i as isize)).bBeatsPerMeasure as core::ffi::c_int
        );
        TRACE!(
            "  - bBeat %d\n",
            (*(*This).items.offset(i as isize)).bBeat as core::ffi::c_int
        );
        TRACE!(
            "  - wGridsPerBeat %d\n",
            (*(*This).items.offset(i as isize)).wGridsPerBeat as core::ffi::c_int
        );
        i += 1;
    }

    return S_OK;
}

unsafe extern "system" fn time_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut IDirectMusicTimeSigTrack = impl_from_IPersistStream(iface);
    let mut hr: HRESULT;
    let mut chunk: chunk_entry = core::mem::zeroed();
    WINE_TRACE!("%p, %p\n", This, stream);
    if stream.is_null() {
        return E_POINTER;
    }
    hr = stream_get_chunk(stream, &raw mut chunk);
    if hr != S_OK {
        return hr;
    }
    if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_TIMESIGTRACK_LIST {
        hr = parse_timetrack_list(This, stream, &raw mut chunk);
    } else {
        hr = DMUS_E_UNSUPPORTED_STREAM;
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmtimesigtrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicTimeSigTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicTimeSigTrack>() as usize) as *mut IDirectMusicTimeSigTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack_iface.lpVtbl = &raw const dmtack_vtbl as *const IDirectMusicTrackVtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicTimeSigTrack,
        &raw mut (*track).IDirectMusicTrack_iface as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl;

    hr = IDirectMusicTrack_QueryInterface(&raw mut (*track).IDirectMusicTrack_iface, lpcGUID, ppobj);
    IDirectMusicTrack_Release(&raw mut (*track).IDirectMusicTrack_iface);

    return hr;
}

// COM vtable tables — generated from timesigtrack.c by vtbl_gen.py
/// timesigtrack.c:201 `static const IDirectMusicTrackVtbl dmtack_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtack_vtbl: IDirectMusicTrackVtbl = IDirectMusicTrackVtbl {
    QueryInterface: Some(IDirectMusicTrackImpl_QueryInterface),
    AddRef: Some(IDirectMusicTrackImpl_AddRef),
    Release: Some(IDirectMusicTrackImpl_Release),
    Init: Some(IDirectMusicTrackImpl_Init),
    InitPlay: Some(IDirectMusicTrackImpl_InitPlay),
    EndPlay: Some(IDirectMusicTrackImpl_EndPlay),
    Play: Some(IDirectMusicTrackImpl_Play),
    GetParam: Some(IDirectMusicTrackImpl_GetParam),
    SetParam: Some(IDirectMusicTrackImpl_SetParam),
    IsParamSupported: Some(IDirectMusicTrackImpl_IsParamSupported),
    AddNotificationType: Some(IDirectMusicTrackImpl_AddNotificationType),
    RemoveNotificationType: Some(IDirectMusicTrackImpl_RemoveNotificationType),
    Clone: Some(IDirectMusicTrackImpl_Clone),
};

/// timesigtrack.c:273 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(time_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
