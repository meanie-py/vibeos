use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmstyle);
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "dmstyle";

#[repr(C)]
pub struct IDirectMusicMotifTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: LONG,
}

static mut __RUSTCONV_TRACE_DUMMY: u8 = 0;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(
    mut iface: *mut IDirectMusicTrack8,
) -> *mut IDirectMusicMotifTrack {
    return (iface as *mut u8).sub(core::mem::offset_of!(IDirectMusicMotifTrack, IDirectMusicTrack8_iface))
        as *mut IDirectMusicMotifTrack;
}

unsafe extern "system" fn motif_track_QueryInterface(
    iface: *mut IDirectMusicTrack8,
    riid: REFIID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL out-pointer.
    if ret_iface.is_null() {
        return E_POINTER;
    }
    *ret_iface = core::ptr::null_mut();

    if ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IDirectMusicTrack)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IDirectMusicTrack8)) != 0)
    {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if ((IsEqualIID!(riid, &raw const IID_IPersistStream)) != 0) {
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
unsafe extern "system" fn motif_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn motif_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn motif_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let _ = pSegment;
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn motif_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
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
unsafe extern "system" fn motif_track_EndPlay(
    mut iface: *mut IDirectMusicTrack8,
    mut pStateData: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn motif_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn motif_track_GetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = (This, time, next, param);

    if type_.is_null() {
        return E_POINTER;
    }
    if !IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Valid_Start_Time)) {
        return DMUS_E_GET_UNSUPPORTED;
    }

    return S_OK;
}
unsafe extern "system" fn motif_track_SetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(type_0), time, param);

    if type_0.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_DisableTimeSig)) != false {
        FIXME!("GUID_DisableTimeSig not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_EnableTimeSig)) != false {
        FIXME!("GUID_EnableTimeSig not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_SeedVariations)) != false {
        FIXME!("GUID_SeedVariations not handled yet\n");
        return S_OK;
    }

    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn motif_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: REFGUID) -> HRESULT {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);

    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_DisableTimeSig))
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_EnableTimeSig))
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_SeedVariations))
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_Valid_Start_Time))
    {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn motif_track_AddNotificationType(iface: *mut IDirectMusicTrack8, rguidNotificationType: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn motif_track_RemoveNotificationType(
    mut iface: *mut IDirectMusicTrack8,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn motif_track_Clone(
    iface: *mut IDirectMusicTrack8,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    ppTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "system" fn motif_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}
unsafe extern "system" fn motif_track_GetParamEx(
    mut iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    mut rtTime: REFERENCE_TIME,
    mut prtNext: *mut REFERENCE_TIME,
    mut pParam: *mut ::core::ffi::c_void,
    mut pStateData: *mut ::core::ffi::c_void,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn motif_track_SetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    pParam: *mut ::core::ffi::c_void,
    pStateData: *mut ::core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), pParam, pStateData, dwFlags);
    return S_OK;
}
unsafe extern "system" fn motif_track_Compose(
    iface: *mut IDirectMusicTrack8,
    context: *mut IUnknown,
    trackgroup: DWORD,
    track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn motif_track_Join(
    iface: *mut IDirectMusicTrack8,
    newtrack: *mut IDirectMusicTrack,
    join: MUSIC_TIME,
    context: *mut IUnknown,
    trackgroup: DWORD,
    resulttrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicMotifTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p, %ld, %p): stub\n", This, newtrack, join, context, trackgroup, resulttrack);
    return E_NOTIMPL;
}
unsafe extern "system" fn IPersistStreamImpl_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    // FIXME(": Loading not implemented yet\n");
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_dmmotiftrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicMotifTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(1 as size_t, core::mem::size_of::<IDirectMusicMotifTrack>() as size_t) as *mut IDirectMusicMotifTrack;
    if track.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = core::ptr::addr_of!(dmtrack8_vtbl) as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicMotifTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);

    hr = IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface), lpcGUID, ppobj);
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from motiftrack.c by vtbl_gen.py
/// motiftrack.c:249 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(motif_track_QueryInterface),
    AddRef: Some(motif_track_AddRef),
    Release: Some(motif_track_Release),
    Init: Some(motif_track_Init),
    InitPlay: Some(motif_track_InitPlay),
    EndPlay: Some(motif_track_EndPlay),
    Play: Some(motif_track_Play),
    GetParam: Some(motif_track_GetParam),
    SetParam: Some(motif_track_SetParam),
    IsParamSupported: Some(motif_track_IsParamSupported),
    AddNotificationType: Some(motif_track_AddNotificationType),
    RemoveNotificationType: Some(motif_track_RemoveNotificationType),
    Clone: Some(motif_track_Clone),
    PlayEx: Some(motif_track_PlayEx),
    GetParamEx: Some(motif_track_GetParamEx),
    SetParamEx: Some(motif_track_SetParamEx),
    Compose: Some(motif_track_Compose),
    Join: Some(motif_track_Join),
};

/// motiftrack.c:276 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
