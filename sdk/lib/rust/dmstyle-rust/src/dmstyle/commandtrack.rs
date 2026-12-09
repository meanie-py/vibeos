use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmstyle);
// WINE_DECLARE_DEBUG_CHANNEL(dmfile);

#[repr(C)]
pub struct IDirectMusicCommandTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: i32,
    pub Commands: list,
}

#[allow(unused_variables)]

static mut command_track_GetParamEx_dummy: u8 = 0;

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicCommandTrack {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IDirectMusicCommandTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicCommandTrack;
}

unsafe extern "system" fn command_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);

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

unsafe extern "system" fn command_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn command_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn command_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "system" fn command_track_InitPlay(
    iface: *mut IDirectMusicTrack8,
    pSegmentState: *mut IDirectMusicSegmentState,
    pPerformance: *mut IDirectMusicPerformance,
    ppStateData: *mut *mut core::ffi::c_void,
    dwVirtualTrack8ID: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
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

unsafe extern "system" fn command_track_EndPlay(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}
unsafe extern "system" fn command_track_Play(
    mut iface: *mut IDirectMusicTrack8,
    mut pStateData: *mut ::core::ffi::c_void,
    mut mtStart: MUSIC_TIME,
    mut mtEnd: MUSIC_TIME,
    mut mtOffset: MUSIC_TIME,
    mut dwFlags: DWORD,
    mut pPerf: *mut IDirectMusicPerformance,
    mut pSegSt: *mut IDirectMusicSegmentState,
    mut dwVirtualID: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, %ld, %ld, %ld, %ld, %p, %p, %ld): stub\n", This, pStateData, mtStart, mtEnd, mtOffset, dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn command_track_GetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, next: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);

    if type_0.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_CommandParam)) != false {
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_CommandParam2)) != false {
        return S_OK;
    } else if IsEqualGUID!(type_0, core::ptr::addr_of!(GUID_CommandParamNext)) != false {
        return S_OK;
    }

    return DMUS_E_GET_UNSUPPORTED;
}
unsafe extern "system" fn command_track_SetParam(iface: *mut IDirectMusicTrack8, type_: *const GUID, time: MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);

    TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(type_), time, param);

    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_CommandParam)) != false {
        FIXME!("GUID_CommandParam not handled yet\n");
        return S_OK;
    } else if IsEqualGUID!(type_, core::ptr::addr_of!(GUID_CommandParamNext)) != false {
        FIXME!("GUID_CommandParamNext not handled yet\n");
        return S_OK;
    }

    return DMUS_E_SET_UNSUPPORTED;
}

unsafe extern "system" fn command_track_IsParamSupported(iface: *mut IDirectMusicTrack8, rguidType: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);

    if rguidType.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_CommandParam))
        != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_CommandParam2)) != false
        || IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_CommandParamNext)) != false
    {
        return S_OK;
    }

    return DMUS_E_TYPE_UNSUPPORTED;
}

unsafe extern "system" fn command_track_AddNotificationType(
    iface: *mut IDirectMusicTrack8,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!(
        "(%p, %s): stub\n",
        This,
        debugstr_dmguid(rguidNotificationType)
    );
    return S_OK;
}

unsafe extern "system" fn command_track_RemoveNotificationType(
    iface: *mut IDirectMusicTrack8,
    rguidNotificationType: *const GUID,
) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = This;
    let _ = rguidNotificationType;
    return S_OK;
}

unsafe extern "system" fn command_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
        let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);

	return S_OK;
}

unsafe extern "system" fn command_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn command_track_GetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    prtNext: *mut REFERENCE_TIME,
    pParam: *mut core::ffi::c_void,
    pStateData: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), prtNext, pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn command_track_SetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    pParam: *mut ::core::ffi::c_void,
    pStateData: *mut ::core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn command_track_Compose(
    mut iface: *mut IDirectMusicTrack8,
    mut context: *mut IUnknown,
    mut trackgroup: DWORD,
    mut track: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p): method not implemented\n", This, context, trackgroup, track);
    return E_NOTIMPL;
}

unsafe extern "system" fn command_track_Join(
    iface: *mut IDirectMusicTrack8,
    pNewTrack: *mut IDirectMusicTrack,
    mtJoin: MUSIC_TIME,
    pContext: *mut IUnknown,
    dwTrackGroup: DWORD,
    ppResultTrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IDirectMusicTrack8(iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicCommandTrack {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicCommandTrack, dmobj.IPersistStream_iface)) as *mut IDirectMusicCommandTrack;
}

unsafe extern "system" fn IPersistStreamImpl_Load(iface: *mut IPersistStream, pStm: *mut IStream) -> HRESULT {
    let This: *mut IDirectMusicCommandTrack = impl_from_IPersistStream(iface);
    let mut chunkID: FOURCC = 0;
    let mut chunkSize: DWORD = 0;
    let mut dwSizeOfStruct: DWORD = 0;
    let mut nrCommands: DWORD = 0;
    let mut liMove: LARGE_INTEGER = core::mem::zeroed(); /* used when skipping chunks */

    IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(chunkID) as *mut core::ffi::c_void,
        core::mem::size_of::<FOURCC>() as ULONG,
        core::ptr::null_mut(),
    );
    IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(chunkSize) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::null_mut(),
    );
    WINE_TRACE_!(__wine_dbch_dmfile, ": %s chunk (size = %ld)", debugstr_fourcc(chunkID), chunkSize);
    match chunkID {
        DMUS_FOURCC_COMMANDTRACK_CHUNK => {
            let mut count: DWORD;
            WINE_TRACE_!(__wine_dbch_dmfile, ": command track chunk\n");
            IStream_Read(
                pStm,
                core::ptr::addr_of_mut!(dwSizeOfStruct) as *mut core::ffi::c_void,
                core::mem::size_of::<DWORD>() as ULONG,
                core::ptr::null_mut(),
            );
            if dwSizeOfStruct as usize != core::mem::size_of::<DMUS_IO_COMMAND>() {
                WINE_TRACE_!(__wine_dbch_dmfile,
                    ": declared size of struct (=%ld) != actual size; indicates older direct music version\n",
                    dwSizeOfStruct
                );
            }
            // Diverges from the C in four ways, each a fault there: a chunk too short for its
            // struct-size DWORD wrapped chunkSize to ~4G commands; a declared struct size of 0
            // divided by zero; a struct larger than DMUS_IO_COMMAND was read whole into it,
            // over the heap block's end (only DMUS_IO_COMMAND's bytes are kept now, the rest
            // skipped, so the stream lands where the C's did); and calloc went unchecked.
            if (chunkSize as usize) < core::mem::size_of::<DWORD>() || dwSizeOfStruct == 0 {
                return E_FAIL;
            }
            chunkSize = chunkSize.wrapping_sub(core::mem::size_of::<DWORD>() as DWORD); /* now chunk size is one DWORD shorter */
            nrCommands = chunkSize / dwSizeOfStruct; /* and this is the number of commands */
            let keep = (dwSizeOfStruct as usize).min(core::mem::size_of::<DMUS_IO_COMMAND>());
            /* load each command separately in new entry */
            count = 0;
            while count < nrCommands {
                let pNewCommand: LPDMUS_PRIVATE_COMMAND = calloc(
                    1 as usize,
                    core::mem::size_of::<_DMUS_PRIVATE_COMMAND>(),
                ) as LPDMUS_PRIVATE_COMMAND;
                if pNewCommand.is_null() {
                    return E_OUTOFMEMORY;
                }
                IStream_Read(
                    pStm,
                    core::ptr::addr_of_mut!((*pNewCommand).pCommand) as *mut core::ffi::c_void,
                    keep as ULONG,
                    core::ptr::null_mut(),
                );
                if (dwSizeOfStruct as usize) > keep {
                    liMove.QuadPart = (dwSizeOfStruct as usize - keep) as LONGLONG;
                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                }
                list_add_tail(
                    core::ptr::addr_of_mut!((*This).Commands),
                    core::ptr::addr_of_mut!((*pNewCommand).entry),
                );
                count = count.wrapping_add(1);
            }
            WINE_TRACE_!(__wine_dbch_dmfile, ": reading finished\n");
            (*This).dmobj.desc.dwValidData |= DMUS_OBJ_LOADED as DWORD;
        }
        _ => {
            WINE_TRACE_!(__wine_dbch_dmfile, ": unexpected chunk; loading failed)\n");
            liMove.QuadPart = chunkSize as LONGLONG;
            IStream_Seek(
                pStm,
                liMove,
                STREAM_SEEK_CUR as DWORD,
                core::ptr::null_mut(),
            ); /* skip the rest of the chunk */
            return E_FAIL;
        }
    }

    /* DEBUG: dumps whole band track object tree: */
    if TRACE_ON!(__wine_dbch_dmstyle) != 0 {
        let mut r: core::ffi::c_int = 0;
        let mut tmpEntry: *mut DMUS_PRIVATE_COMMAND = core::ptr::null_mut();
        let mut listEntry: *mut list = core::ptr::null_mut();

        listEntry = (*This).Commands.next;
        while listEntry != core::ptr::addr_of_mut!((*This).Commands) {
            tmpEntry = LIST_ENTRY!(listEntry, DMUS_PRIVATE_COMMAND, entry) as *mut DMUS_PRIVATE_COMMAND;
            WINE_TRACE_!(__wine_dbch_dmstyle, "    - Command[%i]:\n", r);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - mtTime = %li\n", (*tmpEntry).pCommand.mtTime);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - wMeasure = %d\n", (*tmpEntry).pCommand.wMeasure as core::ffi::c_int);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - bBeat = %i\n", (*tmpEntry).pCommand.bBeat as core::ffi::c_int);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - bCommand = %i\n", (*tmpEntry).pCommand.bCommand as core::ffi::c_int);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - bGrooveLevel = %i\n", (*tmpEntry).pCommand.bGrooveLevel as core::ffi::c_int);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - bGrooveRange = %i\n", (*tmpEntry).pCommand.bGrooveRange as core::ffi::c_int);
            WINE_TRACE_!(__wine_dbch_dmstyle, "       - bRepeatMode = %i\n", (*tmpEntry).pCommand.bRepeatMode as core::ffi::c_int);
            r += 1;
            listEntry = (*listEntry).next;
        }
    }

    return S_OK;
}

unsafe extern "system" fn IPersistStreamImpl_Save(iface: *mut IPersistStream, stream: *mut IStream, cleardirty: BOOL) -> HRESULT {
    let mut This: *mut IDirectMusicCommandTrack = impl_from_IPersistStream(iface);

    if stream.is_null() {
        return E_POINTER;
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmcommandtrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicCommandTrack;
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    track = calloc(
        1 as size_t,
        core::mem::size_of::<IDirectMusicCommandTrack>() as size_t,
    ) as *mut IDirectMusicCommandTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl =
        &raw const dmtrack8_vtbl as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*track).dmobj,
        &raw const CLSID_DirectMusicCommandTrack,
        &raw mut (*track).IDirectMusicTrack8_iface as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl;
    list_init(&raw mut (*track).Commands);

    hr = IDirectMusicTrack8_QueryInterface(
        &raw mut (*track).IDirectMusicTrack8_iface,
        lpcGUID,
        ppobj,
    );
    IDirectMusicTrack8_Release(&raw mut (*track).IDirectMusicTrack8_iface);

    return hr;
}

// COM vtable tables — generated from commandtrack.c by vtbl_gen.py
/// commandtrack.c:255 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(command_track_QueryInterface),
    AddRef: Some(command_track_AddRef),
    Release: Some(command_track_Release),
    Init: Some(command_track_Init),
    InitPlay: Some(command_track_InitPlay),
    EndPlay: Some(command_track_EndPlay),
    Play: Some(command_track_Play),
    GetParam: Some(command_track_GetParam),
    SetParam: Some(command_track_SetParam),
    IsParamSupported: Some(command_track_IsParamSupported),
    AddNotificationType: Some(command_track_AddNotificationType),
    RemoveNotificationType: Some(command_track_RemoveNotificationType),
    Clone: Some(command_track_Clone),
    PlayEx: Some(command_track_PlayEx),
    GetParamEx: Some(command_track_GetParamEx),
    SetParamEx: Some(command_track_SetParamEx),
    Compose: Some(command_track_Compose),
    Join: Some(command_track_Join),
};

/// commandtrack.c:356 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
