use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmstyle);
// WINE_DECLARE_DEBUG_CHANNEL(dmfile);

#[repr(C)]
pub struct IDirectMusicChordTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, // IPersistStream only
    pub ref_: LONG,
    pub dwScale: DWORD,
}

pub type PIDirectMusicChordTrack = *mut IDirectMusicChordTrack;

// static const IDirectMusicTrack8Vtbl dmtrack8_vtbl = {...};   -- skipped (vtbl_gen.py)
// static const IPersistStreamVtbl persiststream_vtbl = {...};  -- skipped (vtbl_gen.py)

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicChordTrack {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IDirectMusicChordTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicChordTrack;
}

unsafe extern "system" fn chord_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL out-pointer.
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

unsafe extern "system" fn chord_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedIncrement(&raw mut (*This).ref_) as LONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn chord_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn chord_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn chord_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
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
unsafe extern "system" fn chord_track_EndPlay(
    mut iface: *mut IDirectMusicTrack8,
    mut pStateData: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn chord_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn chord_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);

    if type_0.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_ChordParam)) != false {
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_RhythmParam)) != false {
        return S_OK;
    }

    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn chord_track_SetParam(iface: *mut IDirectMusicTrack8, r#type: REFGUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(r#type), time, param);
    if r#type.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(r#type, core::ptr::addr_of!(GUID_ChordParam)) == false {
        return DMUS_E_SET_UNSUPPORTED;
    }
    FIXME!("GUID_ChordParam not handled yet\n");
    return S_OK;
}
unsafe extern "system" fn chord_track_IsParamSupported(iface: *mut IDirectMusicTrack8, type_0: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s)\n", This, debugstr_dmguid(type_0));
    if type_0.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(type_0, &raw const GUID_ChordParam) != false
        || IsEqualGUID!(type_0, &raw const GUID_RhythmParam) != false
    {
        return S_OK;
    }
    WINE_TRACE!("param unsupported\n");
    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn chord_track_AddNotificationType(iface: *mut IDirectMusicTrack8, rguidNotificationType: *const GUID) -> HRESULT {
    let This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %s): stub\n", This, debugstr_dmguid(rguidNotificationType));
    return S_OK;
}

unsafe extern "system" fn chord_track_RemoveNotificationType(
    iface: *mut IDirectMusicTrack8,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %s): stub\n",
        This,
        debugstr_dmguid(rguidNotificationType)
    );
    return S_OK;
}

unsafe extern "system" fn chord_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn chord_track_PlayEx(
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
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn chord_track_GetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, prtNext: *mut REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = (This, rguidType, rtTime, prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn chord_track_SetParamEx(iface: *mut IDirectMusicTrack8, rguidType: *const GUID, rtTime: REFERENCE_TIME, pParam: *mut core::ffi::c_void, pStateData: *mut core::ffi::c_void, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as u64), pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn chord_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, trackgroup: DWORD, track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn chord_track_Join(
    iface: *mut IDirectMusicTrack8,
    pNewTrack: *mut IDirectMusicTrack,
    mtJoin: MUSIC_TIME,
    pContext: *mut IUnknown,
    dwTrackGroup: DWORD,
    ppResultTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "C" fn parse_chordtrack_list(This: *mut IDirectMusicChordTrack, pChunk: *mut DMUS_PRIVATE_CHUNK, pStm: *mut IStream) -> HRESULT {
    let mut Chunk: DMUS_PRIVATE_CHUNK = core::mem::zeroed();
    let mut ListSize: [DWORD; 3] = [0; 3];
    let mut ListCount: [DWORD; 3] = [0; 3];
    let mut liMove: LARGE_INTEGER = core::mem::zeroed(); /* used when skipping chunks */

    if (*pChunk).fccID != DMUS_FOURCC_CHORDTRACK_LIST {
        WINE_ERR_!(__wine_dbch_dmfile, b": %s chunk should be a CHORDTRACK list\n\0".as_ptr() as *const i8, debugstr_fourcc((*pChunk).fccID));
        return E_FAIL;
    }

    ListSize[0] = (*pChunk).dwSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD);
    ListCount[0] = 0;

    loop {
        IStream_Read(pStm, core::ptr::addr_of_mut!(Chunk) as *mut core::ffi::c_void, (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as ULONG, core::ptr::null_mut());
        ListCount[0] = (ListCount[0] as usize)
            .wrapping_add(core::mem::size_of::<FOURCC>())
            .wrapping_add(core::mem::size_of::<DWORD>())
            .wrapping_add(Chunk.dwSize as usize) as DWORD;
        WINE_TRACE_!(__wine_dbch_dmfile, b": %s chunk (size = %ld)\0".as_ptr() as *const i8, debugstr_fourcc(Chunk.fccID), Chunk.dwSize);
        match Chunk.fccID {
            DMUS_FOURCC_CHORDTRACKHEADER_CHUNK => {
                WINE_TRACE_!(__wine_dbch_dmfile, b": Chord track header chunk\n\0".as_ptr() as *const i8);
                IStream_Read(pStm, core::ptr::addr_of_mut!((*This).dwScale) as *mut core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, core::ptr::null_mut());
                WINE_TRACE_!(__wine_dbch_dmfile, b" - dwScale: %ld\n\0".as_ptr() as *const i8, (*This).dwScale);
            }
            DMUS_FOURCC_CHORDTRACKBODY_CHUNK => {
                let mut sz: DWORD = 0;
                let mut it: DWORD = 0;
                let mut num: DWORD = 0;
                let mut body: DMUS_IO_CHORD = core::mem::zeroed();
                let mut subchords: DMUS_IO_SUBCHORD = core::mem::zeroed();

                WINE_TRACE_!(__wine_dbch_dmfile, b": Chord track body chunk\n\0".as_ptr() as *const i8);

                IStream_Read(pStm, core::ptr::addr_of_mut!(sz) as *mut core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, core::ptr::null_mut());
                WINE_TRACE_!(__wine_dbch_dmfile, b" - sizeof(core::mem::size_of::<DMUS_IO_CHORD>()): %ld\n\0".as_ptr() as *const i8, sz);
                if sz as usize != core::mem::size_of::<DMUS_IO_CHORD>() {
                    return E_FAIL;
                }
                IStream_Read(pStm, core::ptr::addr_of_mut!(body) as *mut core::ffi::c_void, core::mem::size_of::<DMUS_IO_CHORD>() as ULONG, core::ptr::null_mut());
                WINE_TRACE_!(__wine_dbch_dmfile, b" - wszName: %s\n\0".as_ptr() as *const i8, debugstr_w(core::ptr::addr_of_mut!(body.wszName) as *mut WCHAR));
                WINE_TRACE_!(__wine_dbch_dmfile, b" - mtTime: %lu\n\0".as_ptr() as *const i8, body.mtTime);
                WINE_TRACE_!(__wine_dbch_dmfile, b" - wMeasure: %u\n\0".as_ptr() as *const i8, body.wMeasure as core::ffi::c_int);
                WINE_TRACE_!(__wine_dbch_dmfile, b" - bBeat:  %u\n\0".as_ptr() as *const i8, body.bBeat as core::ffi::c_int);
                WINE_TRACE_!(__wine_dbch_dmfile, b" - bFlags: 0x%02x\n\0".as_ptr() as *const i8, body.bFlags as core::ffi::c_int);

                IStream_Read(pStm, core::ptr::addr_of_mut!(num) as *mut core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, core::ptr::null_mut());
                WINE_TRACE_!(__wine_dbch_dmfile, b" - # DMUS_IO_SUBCHORDS: %ld\n\0".as_ptr() as *const i8, num);
                IStream_Read(pStm, core::ptr::addr_of_mut!(sz) as *mut core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, core::ptr::null_mut());
                WINE_TRACE_!(__wine_dbch_dmfile, b" - sizeof(DMUS_IO_SUBCHORDS): %ld\n\0".as_ptr() as *const i8, sz);
                if sz as usize != core::mem::size_of::<DMUS_IO_SUBCHORD>() {
                    return E_FAIL;
                }

                it = 0;
                while it < num {
                    IStream_Read(pStm, core::ptr::addr_of_mut!(subchords) as *mut core::ffi::c_void, core::mem::size_of::<DMUS_IO_SUBCHORD>() as ULONG, core::ptr::null_mut());
                    WINE_TRACE_!(__wine_dbch_dmfile, b"DMUS_IO_SUBCHORD #%ld\n\0".as_ptr() as *const i8, it.wrapping_add(1));
                    WINE_TRACE_!(__wine_dbch_dmfile, b" - dwChordPattern: %lu\n\0".as_ptr() as *const i8, subchords.dwChordPattern);
                    WINE_TRACE_!(__wine_dbch_dmfile, b" - dwScalePattern: %lu\n\0".as_ptr() as *const i8, subchords.dwScalePattern);
                    WINE_TRACE_!(__wine_dbch_dmfile, b" - dwInversionPoints: %lu\n\0".as_ptr() as *const i8, subchords.dwInversionPoints);
                    WINE_TRACE_!(__wine_dbch_dmfile, b" - dwLevels: %lu\n\0".as_ptr() as *const i8, subchords.dwLevels);
                    WINE_TRACE_!(__wine_dbch_dmfile, b" - bChordRoot:  %u\n\0".as_ptr() as *const i8, subchords.bChordRoot as core::ffi::c_int);
                    WINE_TRACE_!(__wine_dbch_dmfile, b" - bScaleRoot: %u\n\0".as_ptr() as *const i8, subchords.bScaleRoot as core::ffi::c_int);
                    it = it.wrapping_add(1);
                }
            }
            _ => {
                WINE_TRACE_!(__wine_dbch_dmfile, b": unknown chunk (irrelevant & skipping)\n\0".as_ptr() as *const i8);
                liMove.QuadPart = Chunk.dwSize as LONGLONG;
                IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
            }
        }
        WINE_TRACE_!(__wine_dbch_dmfile, b": ListCount[0] = %ld < ListSize[0] = %ld\n\0".as_ptr() as *const i8, ListCount[0], ListSize[0]);
        if !(ListCount[0] < ListSize[0]) {
            break;
        }
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicChordTrack {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(IDirectMusicChordTrack, dmobj.IPersistStream_iface) as ULONG_PTR,
    ) as *mut IDirectMusicChordTrack;
}

unsafe extern "system" fn IPersistStreamImpl_Load(iface: *mut IPersistStream, pStm: *mut IStream) -> HRESULT {
    let This: *mut IDirectMusicChordTrack = impl_from_IPersistStream(iface);
    let mut Chunk: DMUS_PRIVATE_CHUNK = core::mem::zeroed();
    let mut liMove: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(Chunk) as *mut core::ffi::c_void,
        (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as ULONG,
        core::ptr::null_mut(),
    );
    WINE_TRACE_!(__wine_dbch_dmfile,": %s chunk (size = %ld)", debugstr_fourcc(Chunk.fccID), Chunk.dwSize);
    match Chunk.fccID {
        FOURCC_LIST => {
            IStream_Read(
                pStm,
                core::ptr::addr_of_mut!(Chunk.fccID) as *mut core::ffi::c_void,
                core::mem::size_of::<FOURCC>() as ULONG,
                core::ptr::null_mut(),
            );
            WINE_TRACE_!(__wine_dbch_dmfile,": %s chunk (size = %ld)", debugstr_fourcc(Chunk.fccID), Chunk.dwSize);
            match Chunk.fccID {
                DMUS_FOURCC_CHORDTRACK_LIST => {
                    WINE_TRACE_!(__wine_dbch_dmfile,": Chord track list\n");
                    hr = parse_chordtrack_list(This, core::ptr::addr_of_mut!(Chunk), pStm);
                    if hr < 0 {
                        return hr;
                    }
                }
                _ => {
                    WINE_TRACE_!(__wine_dbch_dmfile,": unexpected chunk; loading failed)\n");
                    liMove.QuadPart = Chunk.dwSize as LONGLONG;
                    IStream_Seek(
                        pStm,
                        liMove,
                        STREAM_SEEK_CUR as DWORD,
                        core::ptr::null_mut(),
                    );
                    return E_FAIL;
                }
            }
            WINE_TRACE_!(__wine_dbch_dmfile,": reading finished\n");
        }
        _ => {
            WINE_TRACE_!(__wine_dbch_dmfile,": unexpected chunk; loading failed)\n");
            liMove.QuadPart = Chunk.dwSize as LONGLONG;
            IStream_Seek(
                pStm,
                liMove,
                STREAM_SEEK_CUR as DWORD,
                core::ptr::null_mut(),
            ); /* skip the rest of the chunk */
            return E_FAIL;
        }
    }

    return S_OK;
}
unsafe extern "system" fn IPersistStreamImpl_Save(
    mut iface: *mut IPersistStream,
    mut stream: *mut IStream,
    mut cleardirty: BOOL,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordTrack = impl_from_IPersistStream(iface);
    WINE_FIXME!("(%p, %p, %d): stub\n", This, stream, cleardirty);
    if stream.is_null() {
        return E_POINTER;
    }
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmchordtrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicChordTrack;
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicChordTrack>()) as *mut IDirectMusicChordTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = core::ptr::addr_of!(dmtrack8_vtbl);
    (*track).ref_ = 1;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicChordTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);

    hr = IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface), lpcGUID, ppobj);
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from chordtrack.c by vtbl_gen.py
/// chordtrack.c:245 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(chord_track_QueryInterface),
    AddRef: Some(chord_track_AddRef),
    Release: Some(chord_track_Release),
    Init: Some(chord_track_Init),
    InitPlay: Some(chord_track_InitPlay),
    EndPlay: Some(chord_track_EndPlay),
    Play: Some(chord_track_Play),
    GetParam: Some(chord_track_GetParam),
    SetParam: Some(chord_track_SetParam),
    IsParamSupported: Some(chord_track_IsParamSupported),
    AddNotificationType: Some(chord_track_AddNotificationType),
    RemoveNotificationType: Some(chord_track_RemoveNotificationType),
    Clone: Some(chord_track_Clone),
    PlayEx: Some(chord_track_PlayEx),
    GetParamEx: Some(chord_track_GetParamEx),
    SetParamEx: Some(chord_track_SetParamEx),
    Compose: Some(chord_track_Compose),
    Join: Some(chord_track_Join),
};

/// chordtrack.c:403 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
