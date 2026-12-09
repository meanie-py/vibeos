use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug channel declaration.

#[repr(C)]
pub struct IDirectMusicMarkerTrack {
    pub IDirectMusicTrack_iface: IDirectMusicTrack,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: LONG,
}

pub type PIDirectMusicMarkerTrack = *mut IDirectMusicMarkerTrack;

unsafe extern "C" fn impl_from_IDirectMusicTrack(
    mut iface: *mut IDirectMusicTrack,
) -> *mut IDirectMusicMarkerTrack {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectMusicMarkerTrack, IDirectMusicTrack_iface),
    ) as *mut IDirectMusicMarkerTrack;
}

unsafe extern "system" fn IDirectMusicTrackImpl_QueryInterface(iface: *mut IDirectMusicTrack, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicTrack)) != 0 {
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
unsafe extern "system" fn IDirectMusicTrackImpl_AddRef(iface: *mut IDirectMusicTrack) -> ULONG {
    let This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Release(iface: *mut IDirectMusicTrack) -> ULONG {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Init(
    iface: *mut IDirectMusicTrack,
    pSegment: *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_InitPlay(iface: *mut IDirectMusicTrack, pSegmentState: *mut IDirectMusicSegmentState, pPerformance: *mut IDirectMusicPerformance, ppStateData: *mut *mut core::ffi::c_void, dwVirtualTrack8ID: u32, dwFlags: u32) -> HRESULT {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_EndPlay(iface: *mut IDirectMusicTrack, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Play(iface: *mut IDirectMusicTrack, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    let _ = (This, pStateData, mtStart, mtEnd, mtOffset, dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_GetParam(iface: *mut IDirectMusicTrack, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);

    if param.is_null() {
        return E_POINTER;
    }

    // Diverges from the C, which compares a NULL `type_0` against the GUIDs it handles.
    if type_0.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_0, &raw const GUID_Play_Marker) != false {
        return S_FALSE;
    }
    if IsEqualGUID!(type_0, &raw const GUID_Valid_Start_Time) != false {
        return DMUS_E_NOT_FOUND;
    }

    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn IDirectMusicTrackImpl_SetParam(iface: *mut IDirectMusicTrack, type_0: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);

    TRACE!("(%p, %s, %ld, %p): not supported\n", This, debugstr_dmguid(type_0), time, param);
    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn IDirectMusicTrackImpl_IsParamSupported(
    iface: *mut IDirectMusicTrack,
    rguidType: *const GUID,
) -> HRESULT {
    let This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);

    // Diverges from the C, which compares a NULL `rguidType` against the GUIDs it handles.
    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Play_Marker)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Valid_Start_Time)) != false
    {
        return S_OK;
    }
    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn IDirectMusicTrackImpl_AddNotificationType(
    iface: *mut IDirectMusicTrack,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_RemoveNotificationType(
    iface: *mut IDirectMusicTrack,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    FIXME!(
        "(%p, %s): stub\n",
        This,
        debugstr_dmguid(rguidNotificationType)
    );
    return S_OK;
}

unsafe extern "system" fn IDirectMusicTrackImpl_Clone(iface: *mut IDirectMusicTrack, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicMarkerTrack = impl_from_IDirectMusicTrack(iface);
    return S_OK;
}
unsafe extern "system" fn marker_IPersistStream_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    // FIXME(": Loading not implemented yet\n");
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_dmmarkertrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicMarkerTrack;
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicMarkerTrack>()) as *mut IDirectMusicMarkerTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack_iface.lpVtbl = core::ptr::addr_of!(dmtrack_vtbl) as *const IDirectMusicTrackVtbl;
    (*track).ref_ = 1;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicMarkerTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);

    hr = IDirectMusicTrack_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack_iface), lpcGUID, ppobj);
    IDirectMusicTrack_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack_iface));

    return hr;
}

// COM vtable tables — generated from markertrack.c by vtbl_gen.py
/// markertrack.c:188 `static const IDirectMusicTrackVtbl dmtrack_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack_vtbl: IDirectMusicTrackVtbl = IDirectMusicTrackVtbl {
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

/// markertrack.c:210 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(marker_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
