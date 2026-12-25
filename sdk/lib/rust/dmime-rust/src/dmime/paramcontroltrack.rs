use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug channel declaration, handled by the crate's DPRINT macros.

#[repr(C)]
pub struct IDirectMusicParamControlTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
}

static paramcontrol_track_RemoveNotificationType_dummy: u8 = 0;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicParamControlTrack {
    return ((iface as *mut u8) as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicParamControlTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicParamControlTrack;
}

unsafe extern "system" fn paramcontrol_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);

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

unsafe extern "system" fn paramcontrol_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}

unsafe extern "system" fn paramcontrol_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn paramcontrol_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn paramcontrol_track_InitPlay(iface: *mut IDirectMusicTrack8, pSegmentState: *mut IDirectMusicSegmentState, pPerformance: *mut IDirectMusicPerformance, ppStateData: *mut *mut core::ffi::c_void, dwVirtualTrack8ID: DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn paramcontrol_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn paramcontrol_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn paramcontrol_track_GetParam(
    mut iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    mut time: MUSIC_TIME,
    mut next: *mut MUSIC_TIME,
    mut param: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p, %p): not supported\n", This, debugstr_dmguid(type_0), time, next, param);
    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn paramcontrol_track_SetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p): not supported\n", This, debugstr_dmguid(type_), time, param);
    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn paramcontrol_track_IsParamSupported(
    iface: *mut IDirectMusicTrack8,
    type_: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): param type not supported\n", This, debugstr_dmguid(type_));
    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn paramcontrol_track_AddNotificationType(
    iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn paramcontrol_track_RemoveNotificationType(
    iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn paramcontrol_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn paramcontrol_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn paramcontrol_track_GetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    prtNext: *mut REFERENCE_TIME,
    pParam: *mut ::core::ffi::c_void,
    pStateData: *mut ::core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn paramcontrol_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut ::core::ffi::c_void, pStateData: *mut ::core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), pParam, pStateData, dwFlags);
    return S_OK;
}
unsafe extern "system" fn paramcontrol_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, trackgroup: DWORD, track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}
unsafe extern "system" fn paramcontrol_track_Join(
    mut iface: *mut IDirectMusicTrack8,
    mut newtrack: *mut IDirectMusicTrack,
    mut join: MUSIC_TIME,
    mut context: *mut IUnknown,
    mut trackgroup: DWORD,
    mut resulttrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicParamControlTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p, %ld, %p): method not implemented\n", This, newtrack, join, context, trackgroup, resulttrack);
    return E_NOTIMPL;
}
unsafe extern "system" fn param_IPersistStream_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    // FIXME(": Loading not implemented yet\n");
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_dmparamcontroltrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicParamControlTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicParamControlTrack>()) as *mut IDirectMusicParamControlTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = &dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicParamControlTrack,
        &raw mut (*track).IDirectMusicTrack8_iface as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &persiststream_vtbl as *const IPersistStreamVtbl;

    hr = IDirectMusicTrack8_QueryInterface(&raw mut (*track).IDirectMusicTrack8_iface, lpcGUID, ppobj);
    IDirectMusicTrack8_Release(&raw mut (*track).IDirectMusicTrack8_iface);

    return hr;
}

// COM vtable tables — generated from paramcontroltrack.c by vtbl_gen.py
/// paramcontroltrack.c:219 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(paramcontrol_track_QueryInterface),
    AddRef: Some(paramcontrol_track_AddRef),
    Release: Some(paramcontrol_track_Release),
    Init: Some(paramcontrol_track_Init),
    InitPlay: Some(paramcontrol_track_InitPlay),
    EndPlay: Some(paramcontrol_track_EndPlay),
    Play: Some(paramcontrol_track_Play),
    GetParam: Some(paramcontrol_track_GetParam),
    SetParam: Some(paramcontrol_track_SetParam),
    IsParamSupported: Some(paramcontrol_track_IsParamSupported),
    AddNotificationType: Some(paramcontrol_track_AddNotificationType),
    RemoveNotificationType: Some(paramcontrol_track_RemoveNotificationType),
    Clone: Some(paramcontrol_track_Clone),
    PlayEx: Some(paramcontrol_track_PlayEx),
    GetParamEx: Some(paramcontrol_track_GetParamEx),
    SetParamEx: Some(paramcontrol_track_SetParamEx),
    Compose: Some(paramcontrol_track_Compose),
    Join: Some(paramcontrol_track_Join),
};

/// paramcontroltrack.c:246 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(param_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
