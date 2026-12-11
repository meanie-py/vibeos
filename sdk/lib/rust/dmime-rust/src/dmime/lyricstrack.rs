use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug channel is provided by the crate's DPRINT/TRACE macros.

#[repr(C)]
pub struct IDirectMusicLyricsTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject,
    pub ref_: LONG,
}

const __WINE_DBCL_TRACE: ::core::ffi::c_int = 3;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(
    mut iface: *mut IDirectMusicTrack8,
) -> *mut IDirectMusicLyricsTrack {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectMusicLyricsTrack, IDirectMusicTrack8_iface),
    ) as *mut IDirectMusicLyricsTrack;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicLyricsTrack {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectMusicLyricsTrack, dmobj.IPersistStream_iface),
    ) as *mut IDirectMusicLyricsTrack;
}

unsafe extern "system" fn lyrics_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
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
unsafe extern "system" fn lyrics_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn lyrics_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn lyrics_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}

unsafe extern "system" fn lyrics_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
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
unsafe extern "system" fn lyrics_track_EndPlay(
    mut iface: *mut IDirectMusicTrack8,
    mut pStateData: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn lyrics_track_Play(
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
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn lyrics_track_GetParam(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    time: MUSIC_TIME,
    next: *mut MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);

    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn lyrics_track_SetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p): not supported\n", This, debugstr_dmguid(type_), time, param);
    return DMUS_E_SET_UNSUPPORTED;
}
unsafe extern "system" fn lyrics_track_IsParamSupported(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): param type not supported\n", This, debugstr_dmguid(type_0));
    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn lyrics_track_AddNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}
unsafe extern "system" fn lyrics_track_RemoveNotificationType(
    mut iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn lyrics_track_Clone(
    iface: *mut IDirectMusicTrack8,
    mtStart: MUSIC_TIME,
    mtEnd: MUSIC_TIME,
    ppTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn lyrics_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}
unsafe extern "system" fn lyrics_track_GetParamEx(
    mut iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    mut rtTime: REFERENCE_TIME,
    mut prtNext: *mut REFERENCE_TIME,
    mut pParam: *mut ::core::ffi::c_void,
    mut pStateData: *mut ::core::ffi::c_void,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn lyrics_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn lyrics_track_Compose(
    iface: *mut IDirectMusicTrack8,
    context: *mut IUnknown,
    trackgroup: DWORD,
    track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn lyrics_track_Join(
    mut iface: *mut IDirectMusicTrack8,
    mut newtrack: *mut IDirectMusicTrack,
    mut join: MUSIC_TIME,
    mut context: *mut IUnknown,
    mut trackgroup: DWORD,
    mut resulttrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IDirectMusicTrack8(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: ::core::ffi::c_int = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/dmime/lyricstrack.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"lyrics_track_Join\0" as *const u8 as *const ::core::ffi::c_char,
            217 as ::core::ffi::c_int,
            b"(%p, %p, %ld, %p, %ld, %p): method not implemented\n\0" as *const u8
                as *const ::core::ffi::c_char,
            This,
            newtrack,
            join,
            context,
            trackgroup,
            resulttrack,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn parse_lyrics_track_events(
    This: *mut IDirectMusicLyricsTrack,
    stream: *mut IStream,
    lyric: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = lyric;
    let mut hr: HRESULT = 0;
    let mut header: DMUS_IO_LYRICSTRACK_EVENTHEADER = core::mem::zeroed();
    let mut name: [WCHAR; 256] = [0; 256];

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_LYRICSTRACKEVENT_LIST {
            let mut child: chunk_entry = core::mem::zeroed();
            child.parent = core::ptr::addr_of_mut!(chunk);

            hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(child));
            if hr < 0 {
                return hr;
            }

            if child.id != DMUS_FOURCC_LYRICSTRACKEVENTHEADER_CHUNK {
                return DMUS_E_UNSUPPORTED_STREAM;
            }

            // Diverges from the C, which reads the whole chunk into the 16-byte header on
            // the stack whatever its size. A larger chunk gives the header its own bytes;
            // stream_next_chunk then skips the rest.
            hr = if child.size as usize > core::mem::size_of::<DMUS_IO_LYRICSTRACK_EVENTHEADER>() {
                stream_read(
                    stream,
                    core::ptr::addr_of_mut!(header) as *mut core::ffi::c_void,
                    core::mem::size_of::<DMUS_IO_LYRICSTRACK_EVENTHEADER>() as ULONG,
                )
            } else {
                stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(child),
                    core::ptr::addr_of_mut!(header) as *mut core::ffi::c_void,
                    child.size as ULONG,
                )
            };
            if hr < 0 {
                WARN!("Failed to read data of %s\n", debugstr_chunk(core::ptr::addr_of_mut!(child)));
                return hr;
            }

            hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(child));
            if hr < 0 {
                return hr;
            }

            if child.id != DMUS_FOURCC_LYRICSTRACKEVENTTEXT_CHUNK {
                return DMUS_E_UNSUPPORTED_STREAM;
            }

            // Diverges from the C, which reads the whole text chunk into the 256-WCHAR
            // array on the stack whatever its size; a longer text is cut to the array.
            hr = if child.size as usize > core::mem::size_of_val(&name) {
                stream_read(
                    stream,
                    core::ptr::addr_of_mut!(name) as *mut core::ffi::c_void,
                    core::mem::size_of_val(&name) as ULONG,
                )
            } else {
                stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(child),
                    core::ptr::addr_of_mut!(name) as *mut core::ffi::c_void,
                    child.size as ULONG,
                )
            };
            if hr < 0 {
                WARN!("Failed to read data of %s\n", debugstr_chunk(core::ptr::addr_of_mut!(child)));
                return hr;
            }
        }
    }

    return if hr >= 0 { S_OK } else { hr };
}

unsafe extern "C" fn parse_lyricstrack_list(
    mut This: *mut IDirectMusicLyricsTrack,
    mut stream: *mut IStream,
    mut lyric: *mut chunk_entry,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut chunk: chunk_entry = chunk_entry {
        id: 0,
        size: 0,
        type_: 0,
        offset: _ULARGE_INTEGER {
            __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        },
        parent: lyric,
    };
    WINE_TRACE!("Parsing segment form in %p: %s\n", stream, debugstr_chunk(lyric));
    hr = stream_next_chunk(stream, &raw mut chunk);
    if hr < 0 {
        return hr;
    }
    if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_LYRICSTRACKEVENTS_LIST {
        hr = parse_lyrics_track_events(This, stream, &raw mut chunk);
    } else {
        hr = DMUS_E_UNSUPPORTED_STREAM;
    }
    return if hr >= 0 {
        S_OK
    } else {
        hr
    };
}

unsafe extern "system" fn lyrics_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut IDirectMusicLyricsTrack = impl_from_IPersistStream(iface);
    let mut hr: HRESULT;
    let mut chunk: chunk_entry = core::mem::zeroed::<chunk_entry>();

    WINE_TRACE!("%p, %p\n", This, stream);

    if stream.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, &raw mut chunk);
    if hr != S_OK {
        return hr;
    }

    if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_LYRICSTRACK_LIST {
        hr = parse_lyricstrack_list(This, stream, &raw mut chunk);
    } else {
        hr = DMUS_E_UNSUPPORTED_STREAM;
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmlyricstrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicLyricsTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicLyricsTrack>() as usize) as *mut IDirectMusicLyricsTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = &raw const dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicLyricsTrack,
        &raw mut (*track).IDirectMusicTrack8_iface as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl;

    hr = IDirectMusicTrack8_QueryInterface(&raw mut (*track).IDirectMusicTrack8_iface, lpcGUID, ppobj);
    IDirectMusicTrack8_Release(&raw mut (*track).IDirectMusicTrack8_iface);

    return hr;
}

// COM vtable tables — generated from lyricstrack.c by vtbl_gen.py
/// lyricstrack.c:221 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(lyrics_track_QueryInterface),
    AddRef: Some(lyrics_track_AddRef),
    Release: Some(lyrics_track_Release),
    Init: Some(lyrics_track_Init),
    InitPlay: Some(lyrics_track_InitPlay),
    EndPlay: Some(lyrics_track_EndPlay),
    Play: Some(lyrics_track_Play),
    GetParam: Some(lyrics_track_GetParam),
    SetParam: Some(lyrics_track_SetParam),
    IsParamSupported: Some(lyrics_track_IsParamSupported),
    AddNotificationType: Some(lyrics_track_AddNotificationType),
    RemoveNotificationType: Some(lyrics_track_RemoveNotificationType),
    Clone: Some(lyrics_track_Clone),
    PlayEx: Some(lyrics_track_PlayEx),
    GetParamEx: Some(lyrics_track_GetParamEx),
    SetParamEx: Some(lyrics_track_SetParamEx),
    Compose: Some(lyrics_track_Compose),
    Join: Some(lyrics_track_Join),
};

/// lyricstrack.c:332 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(lyrics_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
