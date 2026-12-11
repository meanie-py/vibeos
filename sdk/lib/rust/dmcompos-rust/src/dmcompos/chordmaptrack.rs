use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmcompos): debug channel macro, handled by the crate's DPRINT/WARN/ERR macros.

#[repr(C)]
pub struct IDirectMusicChordMapTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: LONG,
}

pub type PIDirectMusicChordMapTrack = *mut IDirectMusicChordMapTrack;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicChordMapTrack {
    return CONTAINING_RECORD!(iface, IDirectMusicChordMapTrack, IDirectMusicTrack8_iface);
}

unsafe extern "system" fn chordmap_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s, %p)\n", This, debugstr_dmguid(riid), ret_iface);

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
unsafe extern "system" fn chordmap_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}

unsafe extern "system" fn chordmap_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn chordmap_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn chordmap_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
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

unsafe extern "system" fn chordmap_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn chordmap_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn chordmap_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = (This, time, next, param);

    if type_0.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_IDirectMusicChordMap)) == false {
        return DMUS_E_GET_UNSUPPORTED;
    }

    return S_OK;
}

unsafe extern "system" fn chordmap_track_SetParam(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    time: MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(type_0), time, param);

    if type_0.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_IDirectMusicChordMap)) == false {
        return DMUS_E_SET_UNSUPPORTED;
    }

    FIXME!("GUID_IDirectMusicChordMap not handled yet\n");

    return S_OK;
}

unsafe extern "system" fn chordmap_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: *const GUID) -> HRESULT {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = This;

    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_IDirectMusicChordMap)) != false {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn chordmap_track_AddNotificationType(
    iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!(
        "(%p, %s): method not implemented\n",
        This,
        debugstr_dmguid(notiftype)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn chordmap_track_RemoveNotificationType(
    iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn chordmap_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}
unsafe extern "system" fn chordmap_track_PlayEx(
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
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn chordmap_track_GetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, prtNext: *mut REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn chordmap_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int != 0 {
        let __dbch = __wine_dbch___default;
        let __dbcl = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/dmcompos/chordmaptrack.c\0".as_ptr() as *const core::ffi::c_char,
            b"chordmap_track_SetParamEx\0".as_ptr() as *const core::ffi::c_char,
            218 as core::ffi::c_int,
            b"(%p, %s, 0x%s, %p, %p, %ld): stub\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            debugstr_dmguid(rguidType),
            wine_dbgstr_longlong(rtTime as ULONGLONG),
            pParam,
            pStateData,
            dwFlags,
        );
    }
    return S_OK;
}
unsafe extern "system" fn chordmap_track_Compose(
    iface: *mut IDirectMusicTrack8,
    context: *mut IUnknown,
    trackgroup: DWORD,
    track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn chordmap_track_Join(
    iface: *mut IDirectMusicTrack8,
    pNewTrack: *mut IDirectMusicTrack,
    mtJoin: MUSIC_TIME,
    pContext: *mut IUnknown,
    dwTrackGroup: DWORD,
    ppResultTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, %ld, %p, %ld, %p): stub\n", This, pNewTrack, mtJoin, pContext, dwTrackGroup, ppResultTrack);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicChordMapTrack {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectMusicChordMapTrack, dmobj.IPersistStream_iface),
    ) as *mut IDirectMusicChordMapTrack;
}

unsafe extern "system" fn IPersistStreamImpl_Load(iface: *mut IPersistStream, pStm: *mut IStream) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapTrack = impl_from_IPersistStream(iface);
    FIXME!("(%p, %p): Loading not implemented yet\n", This, pStm);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmchordmaptrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicChordMapTrack = core::ptr::null_mut::<IDirectMusicChordMapTrack>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(
        1 as size_t,
        core::mem::size_of::<IDirectMusicChordMapTrack>() as size_t,
    ) as *mut IDirectMusicChordMapTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl =
        core::ptr::addr_of!(dmtrack8_vtbl) as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicChordMapTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);

    hr = IDirectMusicTrack8_QueryInterface(
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface),
        lpcGUID,
        ppobj,
    );
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from chordmaptrack.c by vtbl_gen.py
/// chordmaptrack.c:240 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(chordmap_track_QueryInterface),
    AddRef: Some(chordmap_track_AddRef),
    Release: Some(chordmap_track_Release),
    Init: Some(chordmap_track_Init),
    InitPlay: Some(chordmap_track_InitPlay),
    EndPlay: Some(chordmap_track_EndPlay),
    Play: Some(chordmap_track_Play),
    GetParam: Some(chordmap_track_GetParam),
    SetParam: Some(chordmap_track_SetParam),
    IsParamSupported: Some(chordmap_track_IsParamSupported),
    AddNotificationType: Some(chordmap_track_AddNotificationType),
    RemoveNotificationType: Some(chordmap_track_RemoveNotificationType),
    Clone: Some(chordmap_track_Clone),
    PlayEx: Some(chordmap_track_PlayEx),
    GetParamEx: Some(chordmap_track_GetParamEx),
    SetParamEx: Some(chordmap_track_SetParamEx),
    Compose: Some(chordmap_track_Compose),
    Join: Some(chordmap_track_Join),
};

/// chordmaptrack.c:273 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
