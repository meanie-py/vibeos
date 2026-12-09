use crate::dmime::segment::segment;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime);


#[repr(C)]
pub struct segment_item {
    pub entry: list,
    pub header: DMUS_IO_SEGMENT_ITEM_HEADER,
    pub dmobj: *mut IDirectMusicObject,
    pub name: [WCHAR; (DMUS_MAX_NAME as _)],
}

#[repr(C)]
pub struct IDirectMusicSegTriggerTrack {
    pub IDirectMusicTrack8_iface: IDirectMusicTrack8,
    pub dmobj: dmobject, /* IPersistStream only */
    pub ref_: LONG,
    pub Items: list,
}

unsafe extern "C" fn impl_from_IDirectMusicTrack8(iface: *mut IDirectMusicTrack8) -> *mut IDirectMusicSegTriggerTrack {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IDirectMusicSegTriggerTrack, IDirectMusicTrack8_iface)) as *mut IDirectMusicSegTriggerTrack;
}

unsafe extern "system" fn segment_track_QueryInterface(iface: *mut IDirectMusicTrack8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IDirectMusicTrack) != 0 ||
            IsEqualIID!(riid, &raw const IID_IDirectMusicTrack8) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IPersistStream) != 0 {
        *ret_iface = &raw mut (*This).dmobj.IPersistStream_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn segment_track_AddRef(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_ as ULONG;
}
unsafe extern "system" fn segment_track_Release(iface: *mut IDirectMusicTrack8) -> ULONG {
    let This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        let mut cursor: *mut list = core::ptr::null_mut::<list>();
        let mut cursor2: *mut list = core::ptr::null_mut::<list>();
        let mut item: *mut segment_item = core::ptr::null_mut::<segment_item>();

        cursor = (*This).Items.next;
        cursor2 = (*cursor).next;
        while cursor != core::ptr::addr_of_mut!((*This).Items) {
            item = (cursor as *mut ::core::ffi::c_char)
                .offset(-(core::mem::offset_of!(segment_item, entry) as isize))
                as *mut segment_item;

            list_remove(cursor);

            if !(*item).dmobj.is_null() {
                IDirectMusicObject_Release((*item).dmobj);
            }
            free(item as *mut ::core::ffi::c_void);

            cursor = cursor2;
            cursor2 = (*cursor).next;
        }

        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn segment_track_Init(iface: *mut IDirectMusicTrack8, pSegment: *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p): stub\n", This, pSegment);
    return S_OK;
}
unsafe extern "system" fn segment_track_InitPlay(
    mut iface: *mut IDirectMusicTrack8,
    mut pSegmentState: *mut IDirectMusicSegmentState,
    mut pPerformance: *mut IDirectMusicPerformance,
    mut ppStateData: *mut *mut ::core::ffi::c_void,
    mut dwVirtualTrack8ID: DWORD,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, %p, %p, %ld, %ld): stub\n", This, pSegmentState, pPerformance, ppStateData, dwVirtualTrack8ID, dwFlags);
    return S_OK;
}

unsafe extern "system" fn segment_track_EndPlay(
    iface: *mut IDirectMusicTrack8,
    pStateData: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pStateData);
    return S_OK;
}

unsafe extern "system" fn segment_track_Play(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, mtOffset: MUSIC_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %p, %ld, %ld, %ld, %ld, %p, %p, %ld): stub\n", This, pStateData, mtStart, mtEnd, mtOffset, dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}

unsafe extern "system" fn segment_track_GetParam(
    iface: *mut IDirectMusicTrack8,
    type_0: *const GUID,
    time: MUSIC_TIME,
    next: *mut MUSIC_TIME,
    param: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p, %p): not supported\n", This, debugstr_dmguid(type_0), time, next, param);
    return DMUS_E_GET_UNSUPPORTED;
}

unsafe extern "system" fn segment_track_SetParam(iface: *mut IDirectMusicTrack8, type_0: *const GUID, time: MUSIC_TIME, param: *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s, %ld, %p): not supported\n", This, debugstr_dmguid(type_0), time, param);
    return S_OK;
}

unsafe extern "system" fn segment_track_IsParamSupported(iface: *mut IDirectMusicTrack8, type_0: *const GUID) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    let _ = This;
    let _ = type_0;
    return S_OK;
}

unsafe extern "system" fn segment_track_AddNotificationType(
    iface: *mut IDirectMusicTrack8,
    notiftype: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn segment_track_RemoveNotificationType(iface: *mut IDirectMusicTrack8, notiftype: *const GUID) -> HRESULT {
    let This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    TRACE!("(%p, %s): method not implemented\n", This, debugstr_dmguid(notiftype));
    return E_NOTIMPL;
}

unsafe extern "system" fn segment_track_Clone(iface: *mut IDirectMusicTrack8, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, mtStart, mtEnd, ppTrack);
    return S_OK;
}

unsafe extern "system" fn segment_track_PlayEx(iface: *mut IDirectMusicTrack8, pStateData: *mut core::ffi::c_void, rtStart: REFERENCE_TIME, rtEnd: REFERENCE_TIME, rtOffset: REFERENCE_TIME, dwFlags: DWORD, pPerf: *mut IDirectMusicPerformance, pSegSt: *mut IDirectMusicSegmentState, dwVirtualID: DWORD) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %p, 0x%s, 0x%s, 0x%s, %ld, %p, %p, %ld): stub\n", This, pStateData, wine_dbgstr_longlong(rtStart as ULONGLONG), wine_dbgstr_longlong(rtEnd as ULONGLONG), wine_dbgstr_longlong(rtOffset as ULONGLONG), dwFlags, pPerf, pSegSt, dwVirtualID);
    return S_OK;
}
unsafe extern "system" fn segment_track_GetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    prtNext: *mut REFERENCE_TIME,
    pParam: *mut core::ffi::c_void,
    pStateData: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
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
unsafe extern "system" fn segment_track_SetParamEx(
    iface: *mut IDirectMusicTrack8,
    rguidType: *const GUID,
    rtTime: REFERENCE_TIME,
    pParam: *mut ::core::ffi::c_void,
    pStateData: *mut ::core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_FIXME!("(%p, %s, 0x%s, %p, %p, %ld): stub\n", This, debugstr_dmguid(rguidType), wine_dbgstr_longlong(rtTime as ULONGLONG), pParam, pStateData, dwFlags);
    return S_OK;
}

unsafe extern "system" fn segment_track_Compose(iface: *mut IDirectMusicTrack8, context: *mut IUnknown, trackgroup: DWORD, track: *mut *mut IDirectMusicTrack) -> HRESULT {
    let This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn segment_track_Join(
    iface: *mut IDirectMusicTrack8,
    newtrack: *mut IDirectMusicTrack,
    join: MUSIC_TIME,
    context: *mut IUnknown,
    trackgroup: DWORD,
    resulttrack: *mut *mut IDirectMusicTrack,
) -> HRESULT {
    let This: *mut IDirectMusicSegTriggerTrack = impl_from_IDirectMusicTrack8(iface);
    WINE_TRACE!("(%p, %p, %ld, %p, %ld, %p): method not implemented\n", This, newtrack, join, context, trackgroup, resulttrack);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicSegTriggerTrack {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectMusicSegTriggerTrack, dmobj.IPersistStream_iface),
    ) as *mut IDirectMusicSegTriggerTrack;
}

unsafe extern "C" fn parse_segment_item(mut This: *mut IDirectMusicSegTriggerTrack, mut stream: *mut IStream, mut lseg: *const chunk_entry) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = lseg;
    let mut item: *mut segment_item = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    /* First chunk is a header */
    if stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk)) != S_OK || chunk.id != DMUS_FOURCC_SEGMENTITEM_CHUNK {
        return DMUS_E_TRACK_HDR_NOT_FIRST_CK;
    }
    item = calloc(1, core::mem::size_of::<segment_item>()) as *mut segment_item;
    if item.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = stream_chunk_get_data(
        stream,
        core::ptr::addr_of_mut!(chunk),
        core::ptr::addr_of_mut!((*item).header) as *mut ::core::ffi::c_void,
        core::mem::size_of::<DMUS_IO_SEGMENT_ITEM_HEADER>() as ULONG,
    );

    'error: {
        if hr < 0 {
            break 'error;
        }

        if ((*__wine_dbch___default).flags & (1u8 << __WINE_DBCL_TRACE as u32)) != 0 {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/directx/wine/dmime/segtriggertrack.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"parse_segment_item\0" as *const u8 as *const ::core::ffi::c_char,
                279 as ::core::ffi::c_int,
                b"Found DMUS_IO_SEGMENT_ITEM_HEADER\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if ((*__wine_dbch___default).flags & (1u8 << __WINE_DBCL_TRACE as u32)) != 0 {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/directx/wine/dmime/segtriggertrack.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"parse_segment_item\0" as *const u8 as *const ::core::ffi::c_char,
                280 as ::core::ffi::c_int,
                b"\tlTimePhysical: %lu\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*item).header.lTimeLogical,
            );
        }
        if ((*__wine_dbch___default).flags & (1u8 << __WINE_DBCL_TRACE as u32)) != 0 {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/directx/wine/dmime/segtriggertrack.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"parse_segment_item\0" as *const u8 as *const ::core::ffi::c_char,
                281 as ::core::ffi::c_int,
                b"\tlTimePhysical: %lu\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*item).header.lTimePhysical,
            );
        }
        if ((*__wine_dbch___default).flags & (1u8 << __WINE_DBCL_TRACE as u32)) != 0 {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/directx/wine/dmime/segtriggertrack.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"parse_segment_item\0" as *const u8 as *const ::core::ffi::c_char,
                282 as ::core::ffi::c_int,
                b"\tdwPlayFlags: %#08lx\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*item).header.dwPlayFlags,
            );
        }
        if ((*__wine_dbch___default).flags & (1u8 << __WINE_DBCL_TRACE as u32)) != 0 {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/directx/wine/dmime/segtriggertrack.c\0" as *const u8 as *const ::core::ffi::c_char,
                b"parse_segment_item\0" as *const u8 as *const ::core::ffi::c_char,
                283 as ::core::ffi::c_int,
                b"\tdwFlags: %#08lx\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*item).header.dwFlags,
            );
        }

        /* Second chunk is a reference list */
        if stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk)) != S_OK
            || chunk.id != FOURCC_LIST
            || chunk.type_ != DMUS_FOURCC_REF_LIST
        {
            hr = DMUS_E_INVALID_SEGMENTTRIGGERTRACK;
            break 'error;
        }
        hr = dmobj_parsereference(stream, core::ptr::addr_of_mut!(chunk), core::ptr::addr_of_mut!((*item).dmobj));
        if hr < 0 {
            break 'error;
        }

        /* Optional third chunk if the reference is a motif */
        if ((*item).header.dwFlags & DMUS_SEGMENTTRACKF_MOTIF) != 0 {
            hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
            if hr < 0 {
                break 'error;
            }
            if chunk.id == DMUS_FOURCC_SEGMENTITEMNAME_CHUNK {
                hr = stream_chunk_get_wstr(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*item).name) as *mut WCHAR,
                    DMUS_MAX_NAME,
                );
                if hr < 0 {
                    break 'error;
                }
            }
            if ((*__wine_dbch___default).flags & (1u8 << __WINE_DBCL_TRACE as u32)) != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/directx/wine/dmime/segtriggertrack.c\0" as *const u8 as *const ::core::ffi::c_char,
                    b"parse_segment_item\0" as *const u8 as *const ::core::ffi::c_char,
                    302 as ::core::ffi::c_int,
                    b"Found motif name: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    debugstr_w(core::ptr::addr_of_mut!((*item).name) as *mut WCHAR),
                );
            }
        }

        list_add_tail(core::ptr::addr_of_mut!((*This).Items), core::ptr::addr_of_mut!((*item).entry));

        return S_OK;
    }

    // error:
    free(item as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn parse_segments_list(
    This: *mut IDirectMusicSegTriggerTrack,
    stream: *mut IStream,
    lsgl: *const chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = chunk_entry {
        id: 0,
        size: 0,
        type_: 0,
        offset: _ULARGE_INTEGER {
            __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        },
        parent: lsgl,
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("Parsing segment list in %p: %s\n", stream, debugstr_chunk(lsgl));
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        if chunk.id == FOURCC_LIST && chunk.type_ == DMUS_FOURCC_SEGMENT_LIST {
            hr = parse_segment_item(This, stream, core::ptr::addr_of_mut!(chunk));
            if hr < 0 {
                break;
            }
        }
    }
    return if hr >= 0 {
        S_OK
    } else {
        hr
    };
}

unsafe extern "system" fn trigger_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut IDirectMusicSegTriggerTrack = impl_from_IPersistStream(iface);
    let mut segt: chunk_entry = core::mem::zeroed();
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = core::ptr::addr_of_mut!(segt);
    let mut header: DMUS_IO_SEGMENT_TRACK_HEADER = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    TRACE!("(%p, %p): Loading\n", This, stream);

    if stream.is_null() {
        return E_POINTER;
    }

    if stream_get_chunk(stream, core::ptr::addr_of_mut!(segt)) != S_OK
        || segt.id != FOURCC_LIST
        || segt.type_ != DMUS_FOURCC_SEGTRACK_LIST
    {
        return DMUS_E_INVALID_SEGMENTTRIGGERTRACK;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr != S_OK {
        return if hr < 0 {
            hr
        } else {
            DMUS_E_INVALID_SEGMENTTRIGGERTRACK
        };
    }

    /* Optional and useless header chunk */
    if chunk.id == DMUS_FOURCC_SEGTRACK_CHUNK {
        hr = stream_chunk_get_data(
            stream,
            core::ptr::addr_of_mut!(chunk),
            core::ptr::addr_of_mut!(header) as *mut core::ffi::c_void,
            core::mem::size_of::<DMUS_IO_SEGMENT_TRACK_HEADER>() as ULONG,
        );
        if hr < 0 {
            return hr;
        }
        if header.dwFlags != 0 {
            WARN!("Got flags %#lx; must be zero\n", header.dwFlags);
        }

        hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if hr != S_OK {
            return if hr < 0 {
                hr
            } else {
                DMUS_E_INVALID_SEGMENTTRIGGERTRACK
            };
        }
    }

    if chunk.id != FOURCC_LIST || chunk.type_ != DMUS_FOURCC_SEGMENTS_LIST {
        return DMUS_E_INVALID_SEGMENTTRIGGERTRACK;
    }

    return parse_segments_list(This, stream, core::ptr::addr_of_mut!(chunk));
}
#[no_mangle]
pub unsafe extern "C" fn create_dmsegtriggertrack(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut track: *mut IDirectMusicSegTriggerTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppobj = core::ptr::null_mut();
    track = calloc(1, core::mem::size_of::<IDirectMusicSegTriggerTrack>()) as *mut IDirectMusicSegTriggerTrack;
    if track.is_null() {
        return E_OUTOFMEMORY;
    }
    (*track).IDirectMusicTrack8_iface.lpVtbl = &dmtrack8_vtbl as *const _ as *const IDirectMusicTrack8Vtbl;
    (*track).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*track).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicSegTriggerTrack),
        core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface) as *mut IUnknown,
    );
    (*track).dmobj.IPersistStream_iface.lpVtbl = &persiststream_vtbl as *const _;
    list_init(core::ptr::addr_of_mut!((*track).Items));

    hr = IDirectMusicTrack8_QueryInterface(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface), lpcGUID, ppobj);
    IDirectMusicTrack8_Release(core::ptr::addr_of_mut!((*track).IDirectMusicTrack8_iface));

    return hr;
}

// COM vtable tables — generated from segtriggertrack.c by vtbl_gen.py
/// segtriggertrack.c:238 `static const IDirectMusicTrack8Vtbl dmtrack8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmtrack8_vtbl: IDirectMusicTrack8Vtbl = IDirectMusicTrack8Vtbl {
    QueryInterface: Some(segment_track_QueryInterface),
    AddRef: Some(segment_track_AddRef),
    Release: Some(segment_track_Release),
    Init: Some(segment_track_Init),
    InitPlay: Some(segment_track_InitPlay),
    EndPlay: Some(segment_track_EndPlay),
    Play: Some(segment_track_Play),
    GetParam: Some(segment_track_GetParam),
    SetParam: Some(segment_track_SetParam),
    IsParamSupported: Some(segment_track_IsParamSupported),
    AddNotificationType: Some(segment_track_AddNotificationType),
    RemoveNotificationType: Some(segment_track_RemoveNotificationType),
    Clone: Some(segment_track_Clone),
    PlayEx: Some(segment_track_PlayEx),
    GetParamEx: Some(segment_track_GetParamEx),
    SetParamEx: Some(segment_track_SetParamEx),
    Compose: Some(segment_track_Compose),
    Join: Some(segment_track_Join),
};

/// segtriggertrack.c:368 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(trigger_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
