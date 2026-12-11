use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmstyle); -- debug channel macro invocation, no Rust declaration emitted

#[repr(C)]
pub struct IDirectMusicAuditionTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: LONG,
}
unsafe extern "C" fn impl_from_IDirectMusicTrack8(
    iface: *mut IDirectMusicTrack8,
) -> *mut IDirectMusicAuditionTrack {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectMusicAuditionTrack, IDirectMusicTrack8_iface),
    ) as *mut IDirectMusicAuditionTrack;
}

unsafe extern "system" fn audition_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL out-pointer.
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
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef((*ret_iface) as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn audition_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}
unsafe extern "system" fn audition_track_Release(mut iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}
unsafe extern "system" fn audition_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn audition_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn audition_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn audition_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p, %ld, %ld, %ld, %ld, %p, %p, %ld): stub\n", This, pStateData, mtStart, mtEnd, mtOffset, dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn audition_track_GetParam(iface: *mut IDirectMusicTrack8, type_: REFGUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p, %p):\n", This, debugstr_dmguid(type_), time, next, param);

    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Valid_Start_Time)) {
        FIXME!("GUID_Valid_Start_Time not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_Variations)) {
        FIXME!("GUID_Variations not handled yet\n");
        return S_OK;
    }

    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn audition_track_SetParam(
    iface: *mut IDirectMusicTrack8,
    type_: *const GUID,
    time: MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(type_), time, param);

    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_DisableTimeSig)) != false {
        FIXME!("GUID_DisableTimeSig not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_EnableTimeSig)) != false {
        FIXME!("GUID_EnableTimeSig not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_SeedVariations)) != false {
        FIXME!("GUID_SeedVariations not handled yet\n");
        return S_OK;
    }

    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn audition_track_IsParamSupported(iface: *mut IDirectMusicTrack8, type_: REFGUID) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    static mut valid: [*const GUID; 5] = [
        core::ptr::addr_of!(GUID_DisableTimeSig),
        core::ptr::addr_of!(GUID_EnableTimeSig),
        core::ptr::addr_of!(GUID_SeedVariations),
        core::ptr::addr_of!(GUID_Valid_Start_Time),
        core::ptr::addr_of!(GUID_Variations),
    ];
    let mut i: u32;

    if type_.is_null() {
        return E_POINTER;
    }

    i = 0;
    while i < ARRAY_SIZE!(valid) as u32 {
        if IsEqualGUID!(type_, valid[i as usize]) != false {
            return S_OK;
        }
        i += 1;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn audition_track_AddNotificationType(iface: *mut IDirectMusicTrack8, rguidNotificationType: *const GUID) -> HRESULT {
        let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);

	let _ = rguidNotificationType;
	return S_OK;
}

unsafe extern "system" fn audition_track_RemoveNotificationType(
    mut iface: *mut IDirectMusicTrack8,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}
unsafe extern "system" fn audition_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn audition_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn audition_track_GetParamEx(
    mut iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    mut rtTime: REFERENCE_TIME,
    mut prtNext: *mut REFERENCE_TIME,
    mut pParam: *mut ::core::ffi::c_void,
    mut pStateData: *mut ::core::ffi::c_void,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn audition_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn audition_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, trackgroup: DWORD, track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn audition_track_Join(
    iface: *mut IDirectMusicTrack8,
    newtrack: *mut IDirectMusicTrack,
    join: MUSIC_TIME,
    context: *mut IUnknown,
    trackgroup: DWORD,
    resulttrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = (newtrack, join, context, trackgroup, resulttrack, This);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicAuditionTrack {
    return CONTAINING_RECORD!(iface, IDirectMusicAuditionTrack, dmobj.IPersistStream_iface);
}
unsafe extern "system" fn IPersistStreamImpl_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    // FIXME(": Loading not implemented yet\n");
    S_OK
}
unsafe extern "system" fn IPersistStreamImpl_Save(iface: *mut IPersistStream, stream: *mut IStream, cleardirty: BOOL) -> HRESULT {
    let This: *mut IDirectMusicAuditionTrack = impl_from_IPersistStream(iface);

    if stream.is_null() {
        return E_POINTER;
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmauditiontrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicAuditionTrack =
        ::core::ptr::null_mut::<IDirectMusicAuditionTrack>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(
        1 as size_t,
        core::mem::size_of::<IDirectMusicAuditionTrack>() as size_t,
    ) as *mut IDirectMusicAuditionTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl =
        &raw const dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicAuditionTrack,
        &raw mut (*track).IDirectMusicTrack8_iface as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl;

    hr = IDirectMusicTrack8_QueryInterface(
        &raw mut (*track).IDirectMusicTrack8_iface,
        lpcGUID,
        ppobj,
    );
    IDirectMusicTrack8_Release(&raw mut (*track).IDirectMusicTrack8_iface);

    return hr;
}

// COM vtable tables — generated from auditiontrack.c by vtbl_gen.py
/// auditiontrack.c:259 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(audition_track_QueryInterface),
    AddRef: Some(audition_track_AddRef),
    Release: Some(audition_track_Release),
    Init: Some(audition_track_Init),
    InitPlay: Some(audition_track_InitPlay),
    EndPlay: Some(audition_track_EndPlay),
    Play: Some(audition_track_Play),
    GetParam: Some(audition_track_GetParam),
    SetParam: Some(audition_track_SetParam),
    IsParamSupported: Some(audition_track_IsParamSupported),
    AddNotificationType: Some(audition_track_AddNotificationType),
    RemoveNotificationType: Some(audition_track_RemoveNotificationType),
    Clone: Some(audition_track_Clone),
    PlayEx: Some(audition_track_PlayEx),
    GetParamEx: Some(audition_track_GetParamEx),
    SetParamEx: Some(audition_track_SetParamEx),
    Compose: Some(audition_track_Compose),
    Join: Some(audition_track_Join),
};

/// auditiontrack.c:304 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(IPersistStreamImpl_Load),
    Save: Some(IPersistStreamImpl_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
