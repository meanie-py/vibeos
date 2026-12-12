use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct IDirectMusicMuteTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
}

pub type PIDirectMusicMuteTrack = *mut IDirectMusicMuteTrack;

// WINE_DEFAULT_DEBUG_CHANNEL(dmstyle)

unsafe extern "C" fn impl_from_IDirectMusicTrack8(
    mut iface: *mut IDirectMusicTrack8,
) -> *mut IDirectMusicMuteTrack {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectMusicMuteTrack, IDirectMusicTrack8_iface),
    ) as *mut IDirectMusicMuteTrack;
}

unsafe extern "system" fn mute_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);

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
unsafe extern "system" fn mute_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}

unsafe extern "system" fn mute_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    // TRACE("(%p) ref=%ld\n", This, ref);

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn mute_track_Init(
    mut iface: *mut IDirectMusicTrack8,
    mut pSegment: *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn mute_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, %p, %p, %ld, %ld): stub\n", This, pSegmentState, pPerformance, ppStateData, dwVirtualTrack8ID, dwFlags);
    return S_OK;
}

unsafe extern "system" fn mute_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int & ((1 as core::ffi::c_int) << (2 as core::ffi::c_int))) != 0 {
        // __WINE_DBCL_FIXME
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 2 as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/dmstyle/mutetrack.c\0".as_ptr() as *const core::ffi::c_char,
            b"mute_track_EndPlay\0".as_ptr() as *const core::ffi::c_char,
            104 as core::ffi::c_int,
            b"(%p, %p): stub\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            pStateData,
        );
    }
    return S_OK;
}

unsafe extern "system" fn mute_track_Play(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut core::ffi::c_void,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    mtOffset: MUSIC_TIME,
    dwFlags: DWORD,
    pPerf: *mut IDirectMusicPerformance,
    pSegSt: *mut IDirectMusicSegmentState,
    dwVirtualID: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %p, %ld, %ld, %ld, %ld, %p, %p, %ld): stub\n",
        This,
        pStateData,
        mtStart,
        mtEnd,
        mtOffset,
        dwFlags,
        pPerf,
        pSegSt,
        dwVirtualID
    );
    return S_OK;
}

unsafe extern "system" fn mute_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);

    if type_0.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_0, &raw const GUID_MuteParam) == false {
        return DMUS_E_TYPE_UNSUPPORTED;
    }

    return S_OK;
}

unsafe extern "system" fn mute_track_SetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);

    if type_0.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_MuteParam)) == false {
        return DMUS_E_TYPE_UNSUPPORTED;
    }

    return S_OK;
}

unsafe extern "system" fn mute_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: REFGUID) -> HRESULT {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);

    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_MuteParam)) != false {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn mute_track_AddNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}
unsafe extern "system" fn mute_track_RemoveNotificationType(
    mut iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn mute_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}
unsafe extern "system" fn mute_track_PlayEx(
    mut iface: *mut IDirectMusicTrack8,
    mut pStateData: *mut ::core::ffi::c_void,
    mut rtStart: REFERENCE_TIME,
    mut rtEnd: REFERENCE_TIME,
    mut rtOffset: REFERENCE_TIME,
    mut dwFlags: DWORD,
    mut pPerf: *mut IDirectMusicPerformance,
    mut pSegSt: *mut IDirectMusicSegmentState,
    mut dwVirtualID: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn mute_track_GetParamEx(iface: *mut IDirectMusicTrack8, rguidType: REFGUID, rtTime: REFERENCE_TIME, prtNext: *mut REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n",
        This,
        debugstr_dmguid(rguidType),
        wine_dbgstr_longlong(rtTime as u64),
        prtNext,
        pParam,
        pStateData,
        dwFlags
    );
    return S_OK;
}

unsafe extern "system" fn mute_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn mute_track_Compose(
    iface: *mut IDirectMusicTrack8,
    context: *mut IUnknown,
    trackgroup: DWORD,
    track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn mute_track_Join(iface: *mut IDirectMusicTrack8, newtrack: *mut IDirectMusicTrack, join: MUSIC_TIME, context: *mut IUnknown, trackgroup: DWORD, resulttrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IDirectMusicTrack8(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicMuteTrack {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicMuteTrack, dmobj.IPersistStream_iface)) as *mut IDirectMusicMuteTrack;
}
unsafe extern "system" fn IPersistStreamImpl_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    // FIXME(": Loading not implemented yet\n");
    S_OK
}

unsafe extern "system" fn IPersistStreamImpl_Save(iface: *mut IPersistStream, stream: *mut IStream, cleardirty: BOOL) -> HRESULT {
    let mut This: *mut IDirectMusicMuteTrack = impl_from_IPersistStream(iface);

    if stream.is_null() {
        return E_POINTER;
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmmutetrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicMuteTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(1 as usize, core::mem::size_of::<IDirectMusicMuteTrack>() as usize) as *mut IDirectMusicMuteTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = core::ptr::addr_of!(dmtrack8_vtbl) as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicMuteTrack),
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

// COM vtable tables — generated from mutetrack.c by vtbl_gen.py
/// mutetrack.c:240 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(mute_track_QueryInterface),
    AddRef: Some(mute_track_AddRef),
    Release: Some(mute_track_Release),
    Init: Some(mute_track_Init),
    InitPlay: Some(mute_track_InitPlay),
    EndPlay: Some(mute_track_EndPlay),
    Play: Some(mute_track_Play),
    GetParam: Some(mute_track_GetParam),
    SetParam: Some(mute_track_SetParam),
    IsParamSupported: Some(mute_track_IsParamSupported),
    AddNotificationType: Some(mute_track_AddNotificationType),
    RemoveNotificationType: Some(mute_track_RemoveNotificationType),
    Clone: Some(mute_track_Clone),
    PlayEx: Some(mute_track_PlayEx),
    GetParamEx: Some(mute_track_GetParamEx),
    SetParamEx: Some(mute_track_SetParamEx),
    Compose: Some(mute_track_Compose),
    Join: Some(mute_track_Join),
};

/// mutetrack.c:285 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
