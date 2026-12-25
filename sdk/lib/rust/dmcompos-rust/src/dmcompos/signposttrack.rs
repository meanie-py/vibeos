use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmcompos): debug channel declaration, handled by the crate's DPRINT/WARN/ERR macros.

#[repr(C)]
pub struct IDirectMusicSignPostTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
}
unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicSignPostTrack {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicSignPostTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicSignPostTrack;
}

unsafe extern "system" fn signpost_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);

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
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn signpost_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}
unsafe extern "system" fn signpost_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn signpost_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn signpost_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn signpost_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn signpost_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn signpost_track_GetParam(
    mut iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    mut time: MUSIC_TIME,
    mut next: *mut MUSIC_TIME,
    mut param: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p, %p): method not implemented\n", This, debugstr_dmguid(type_0), time, next, param);
    return E_NOTIMPL;
}

unsafe extern "system" fn signpost_track_SetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn signpost_track_IsParamSupported(iface: *mut IDirectMusicTrack8, type_0: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(type_0));
    return E_NOTIMPL;
}

unsafe extern "system" fn signpost_track_AddNotificationType(iface: *mut IDirectMusicTrack8, rguidNotificationType: *const GUID) -> HRESULT {
        let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
	return S_OK;
}

unsafe extern "system" fn signpost_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, rguidNotificationType: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn signpost_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = (mtStart, mtEnd, ppTrack, This);
    return S_OK;
}

unsafe extern "system" fn signpost_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn signpost_track_GetParamEx(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    time: REFERENCE_TIME,
    next: *mut REFERENCE_TIME,
    param: *mut ::core::ffi::c_void,
    state: *mut ::core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %s, %p, %p, %p, %lx): method not implemented\n", This, debugstr_dmguid(type_0), wine_dbgstr_longlong(time as ULONGLONG), next, param, state, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn signpost_track_SetParamEx(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: REFERENCE_TIME, param: *mut core::ffi::c_void, state: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn signpost_track_Compose(iface: *mut IDirectMusicTrack8, pContext: *mut IUnknown, dwTrackGroup: DWORD, ppResultTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn signpost_track_Join(
    iface: *mut IDirectMusicTrack8,
    pNewTrack: *mut IDirectMusicTrack,
    mtJoin: MUSIC_TIME,
    pContext: *mut IUnknown,
    dwTrackGroup: DWORD,
    ppResultTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicSignPostTrack {
    return (iface as *mut u8).sub(core::mem::offset_of!(IDirectMusicSignPostTrack, dmobj.IPersistStream_iface)) as *mut IDirectMusicSignPostTrack;
}

unsafe extern "system" fn IPersistStreamImpl_Load(iface: *mut IPersistStream, pStm: *mut IStream) -> HRESULT {
        let mut This: *mut IDirectMusicSignPostTrack = impl_from_IPersistStream(iface);

	return S_OK;
}

unsafe extern "system" fn IPersistStreamImpl_Save(iface: *mut IPersistStream, stream: *mut IStream, cleardirty: BOOL) -> HRESULT {
    let This: *mut IDirectMusicSignPostTrack = impl_from_IPersistStream(iface);

    if stream.is_null() {
        return E_POINTER;
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmsignposttrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicSignPostTrack =
        ::core::ptr::null_mut::<IDirectMusicSignPostTrack>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(
        1 as size_t,
        core::mem::size_of::<IDirectMusicSignPostTrack>() as size_t,
    ) as *mut IDirectMusicSignPostTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl =
        &raw const dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicSignPostTrack,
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

// COM vtable tables — generated from signposttrack.c by vtbl_gen.py
/// signposttrack.c:215 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(signpost_track_QueryInterface),
    AddRef: Some(signpost_track_AddRef),
    Release: Some(signpost_track_Release),
    Init: Some(signpost_track_Init),
    InitPlay: Some(signpost_track_InitPlay),
    EndPlay: Some(signpost_track_EndPlay),
    Play: Some(signpost_track_Play),
    GetParam: Some(signpost_track_GetParam),
    SetParam: Some(signpost_track_SetParam),
    IsParamSupported: Some(signpost_track_IsParamSupported),
    AddNotificationType: Some(signpost_track_AddNotificationType),
    RemoveNotificationType: Some(signpost_track_RemoveNotificationType),
    Clone: Some(signpost_track_Clone),
    PlayEx: Some(signpost_track_PlayEx),
    GetParamEx: Some(signpost_track_GetParamEx),
    SetParamEx: Some(signpost_track_SetParamEx),
    Compose: Some(signpost_track_Compose),
    Join: Some(signpost_track_Join),
};

/// signposttrack.c:261 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
