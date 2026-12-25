use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmscript)
pub const __WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "dmscript";

#[repr(C)]
pub struct DirectMusicScriptTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub IPersistStream_iface: IPersistStream,
    pub ref_: LONG,
    pub desc: DMUS_OBJECTDESC,
}
pub type PDirectMusicScriptTrack = *mut DirectMusicScriptTrack;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(
    mut iface: *mut IDirectMusicTrack8,
) -> *mut DirectMusicScriptTrack {
    return (iface as *mut u8).sub(core::mem::offset_of!(DirectMusicScriptTrack, IDirectMusicTrack8_iface))
        as *mut DirectMusicScriptTrack;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut DirectMusicScriptTrack {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(DirectMusicScriptTrack, IPersistStream_iface)) as *mut DirectMusicScriptTrack;
}

unsafe extern "system" fn script_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);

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
        *ret_iface = core::ptr::addr_of_mut!((*This).IPersistStream_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn script_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn script_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn script_track_Init(
    iface: *mut IDirectMusicTrack8,
    pSegment: *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn script_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut ::core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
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

unsafe extern "system" fn script_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn script_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn script_track_GetParam(
    mut iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    mut time: MUSIC_TIME,
    mut next: *mut MUSIC_TIME,
    mut param: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p, %p): not supported\n", This, debugstr_dmguid(type_0), time, next, param);
    return DMUS_E_GET_UNSUPPORTED;
}
unsafe extern "system" fn script_track_SetParam(
    mut iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    mut time: MUSIC_TIME,
    mut param: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p): not supported\n", This, debugstr_dmguid(type_0), time, param);
    return DMUS_E_SET_UNSUPPORTED;
}
unsafe extern "system" fn script_track_IsParamSupported(
    mut iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): param type not supported\n", This, debugstr_dmguid(type_0));
    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn script_track_AddNotificationType(iface: *mut IDirectMusicTrack8, type_: *const GUID) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(type_));
    return E_NOTIMPL;
}

unsafe extern "system" fn script_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, type_: *const GUID) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(type_));
    return E_NOTIMPL;
}

unsafe extern "system" fn script_track_Clone(
    iface: *mut IDirectMusicTrack8,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    ppTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "system" fn script_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn script_track_GetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, prtNext: *mut REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}
unsafe extern "system" fn script_track_SetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    pParam: *mut core::ffi::c_void,
    pStateData: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as u64), pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn script_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, group: DWORD, res_track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn script_track_Join(iface: *mut IDirectMusicTrack8, track2: *mut IDirectMusicTrack, join: MUSIC_TIME, context: *mut IUnknown, group: DWORD, res_track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut DirectMusicScriptTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %p, %ld, %p, %ld, %p): method not implemented\n", This, track2, join, context, group, res_track);
    return E_NOTIMPL;
}

unsafe extern "system" fn IPersistStreamImpl_QueryInterface(iface: *mut IPersistStream, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IPersistStream(iface);
    return IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicTrack8_iface), riid, ret_iface);
}

unsafe extern "system" fn IPersistStreamImpl_AddRef(iface: *mut IPersistStream) -> ULONG {
    let This: *mut DirectMusicScriptTrack = impl_from_IPersistStream(iface);
    return IDirectMusicTrack8_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicTrack8_iface));
}

unsafe extern "system" fn IPersistStreamImpl_Release(iface: *mut IPersistStream) -> ULONG {
    let This: *mut DirectMusicScriptTrack = impl_from_IPersistStream(iface);
    return IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*This).IDirectMusicTrack8_iface));
}

unsafe extern "system" fn IPersistStreamImpl_GetClassID(iface: *mut IPersistStream, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut DirectMusicScriptTrack = impl_from_IPersistStream(iface);

    if pClassID.is_null() {
        return E_POINTER;
    }

    *pClassID = (*This).desc.guidClass;
    return S_OK;
}
unsafe extern "system" fn IPersistStreamImpl_IsDirty(iface: *mut IPersistStream) -> HRESULT {
    S_FALSE
}
unsafe extern "system" fn IPersistStreamImpl_Load(
    iface: *mut IPersistStream,
    pStm: *mut IStream,
) -> HRESULT {
    // FIXME(": Loading not implemented yet\n");
    S_OK
}
unsafe extern "system" fn IPersistStreamImpl_Save(
    iface: *mut IPersistStream,
    pStm: *mut IStream,
    fClearDirty: BOOL,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn IPersistStreamImpl_GetSizeMax(
    iface: *mut IPersistStream,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn DMUSIC_CreateDirectMusicScriptTrack(riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void, pUnkOuter: *mut IUnknown) -> HRESULT {
    let mut track: *mut DirectMusicScriptTrack = core::ptr::null_mut::<DirectMusicScriptTrack>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ret_iface.is_null() {
        return E_POINTER;
    }
    *ret_iface = core::ptr::null_mut();

    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION as HRESULT;
    }

    track = calloc(
        1 as usize,
        core::mem::size_of::<DirectMusicScriptTrack>() as usize,
    ) as *mut DirectMusicScriptTrack;
    if track.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl =
        &raw const dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).IPersistStream_iface.lpVtbl = &raw const persist_vtbl;
    (*track).desc.dwSize = core::mem::size_of::<DMUS_OBJECTDESC>() as DWORD;
    (*track).desc.dwValidData = DMUS_OBJ_CLASS as DWORD;
    (*track).desc.guidClass = CLSID_DirectMusicScriptTrack;
    (*track).ref_ = 1 as LONG;

    hr = IDirectMusicTrack8_QueryInterface(
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface),
        riid,
        ret_iface,
    );
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from scripttrack.c by vtbl_gen.py
/// scripttrack.c:229 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(script_track_QueryInterface),
    AddRef: Some(script_track_AddRef),
    Release: Some(script_track_Release),
    Init: Some(script_track_Init),
    InitPlay: Some(script_track_InitPlay),
    EndPlay: Some(script_track_EndPlay),
    Play: Some(script_track_Play),
    GetParam: Some(script_track_GetParam),
    SetParam: Some(script_track_SetParam),
    IsParamSupported: Some(script_track_IsParamSupported),
    AddNotificationType: Some(script_track_AddNotificationType),
    RemoveNotificationType: Some(script_track_RemoveNotificationType),
    Clone: Some(script_track_Clone),
    PlayEx: Some(script_track_PlayEx),
    GetParamEx: Some(script_track_GetParamEx),
    SetParamEx: Some(script_track_SetParamEx),
    Compose: Some(script_track_Compose),
    Join: Some(script_track_Join),
};

/// scripttrack.c:305 `static const IPersistStreamVtbl persist_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persist_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(IPersistStreamImpl_QueryInterface),
    AddRef: Some(IPersistStreamImpl_AddRef),
    Release: Some(IPersistStreamImpl_Release),
    GetClassID: Some(IPersistStreamImpl_GetClassID),
    IsDirty: Some(IPersistStreamImpl_IsDirty),
    Load: Some(IPersistStreamImpl_Load),
    Save: Some(IPersistStreamImpl_Save),
    GetSizeMax: Some(IPersistStreamImpl_GetSizeMax),
};
