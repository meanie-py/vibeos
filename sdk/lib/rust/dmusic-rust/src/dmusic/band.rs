use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmband): debug channel declaration macro, no Rust equivalent emitted here.
// dmusicf.h: #define DMUS_FOURCC_REF_LIST mmioFOURCC('D','M','R','F'); not in the generated facts, so spelled out
// (little-endian: 'D' | 'M'<<8 | 'R'<<16 | 'F'<<24). Used as a MAKE_IDTYPE operand in a match guard.
const DMUS_FOURCC_REF_LIST: DWORD = 0x46524D44;

#[repr(C)]
pub struct instrument_entry {
    pub entry: list,
    pub instrument: DMUS_IO_INSTRUMENT,
    pub collection: *mut IDirectMusicCollection,
    pub download: *mut IDirectMusicDownloadedInstrument,
    pub download_port: *mut IDirectMusicPort,
}

#[repr(C)]
pub struct band {
    pub IDirectMusicBand_iface: IDirectMusicBand,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub instruments: list,
    pub collection: *mut IDirectMusicCollection,
}

#[allow(non_upper_case_globals)]
#[no_mangle]
pub unsafe extern "C" fn dump_DMUS_IO_INSTRUMENT(inst: *mut DMUS_IO_INSTRUMENT) {
    // TRACE("DMUS_IO_INSTRUMENT: %p\n", inst);
    // TRACE(" - dwPatch: %lu\n", inst->dwPatch);
    // TRACE(" - dwAssignPatch: %lu\n", inst->dwAssignPatch);
    // TRACE(" - dwNoteRanges[0]: %lu\n", inst->dwNoteRanges[0]);
    // TRACE(" - dwNoteRanges[1]: %lu\n", inst->dwNoteRanges[1]);
    // TRACE(" - dwNoteRanges[2]: %lu\n", inst->dwNoteRanges[2]);
    // TRACE(" - dwNoteRanges[3]: %lu\n", inst->dwNoteRanges[3]);
    // TRACE(" - dwPChannel: %lu\n", inst->dwPChannel);
    // TRACE(" - dwFlags: %lx\n", inst->dwFlags);
    // TRACE(" - bPan: %u\n", inst->bPan);
    // TRACE(" - bVolume: %u\n", inst->bVolume);
    // TRACE(" - nTranspose: %d\n", inst->nTranspose);
    // TRACE(" - dwChannelPriority: %lu\n", inst->dwChannelPriority);
    // TRACE(" - nPitchBendRange: %d\n", inst->nPitchBendRange);
}

unsafe extern "C" fn instrument_entry_unload(entry: *mut instrument_entry) -> HRESULT {
    let mut hr: HRESULT;

    if (*entry).download.is_null() {
        return S_OK;
    }

    hr = IDirectMusicPort_UnloadInstrument((*entry).download_port, (*entry).download);
    if hr < 0 {
        WARN!("Failed to unload entry instrument, hr %#lx\n", hr);
    }
    IDirectMusicDownloadedInstrument_Release((*entry).download);
    (*entry).download = core::ptr::null_mut();
    IDirectMusicPort_Release((*entry).download_port);
    (*entry).download_port = core::ptr::null_mut();

    return hr;
}

unsafe extern "C" fn instrument_entry_destroy(entry: *mut instrument_entry) {
    instrument_entry_unload(entry);
    if !(*entry).collection.is_null() {
        IDirectMusicCollection_Release((*entry).collection);
    }
    free(entry as *mut core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IDirectMusicBand(iface: *mut IDirectMusicBand) -> *mut band {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(band, IDirectMusicBand_iface)) as *mut band;
}

unsafe extern "system" fn band_QueryInterface(iface: *mut IDirectMusicBand, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut band = impl_from_IDirectMusicBand(iface);

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IDirectMusicBand) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDirectMusicObject) != 0 {
        *ret_iface = &raw mut (*This).dmobj.IDirectMusicObject_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IPersistStream) != 0 {
        *ret_iface = &raw mut (*This).dmobj.IPersistStream_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IDirectMusicBand_AddRef((*ret_iface as *mut IUnknown).cast());
    return S_OK;
}

unsafe extern "system" fn band_AddRef(iface: *mut IDirectMusicBand) -> ULONG {
    let This: *mut band = impl_from_IDirectMusicBand(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    return ref_ as ULONG;
}

unsafe extern "system" fn band_Release(iface: *mut IDirectMusicBand) -> ULONG {
    let This: *mut band = impl_from_IDirectMusicBand(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        let mut entry: *mut instrument_entry = core::ptr::null_mut::<instrument_entry>();
        let mut next: *mut instrument_entry = core::ptr::null_mut::<instrument_entry>();
        entry = ((*This).instruments.next as *mut u8)
            .offset(-(core::mem::offset_of!(instrument_entry, entry) as isize))
            as *mut instrument_entry;
        next = ((*entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(instrument_entry, entry) as isize))
            as *mut instrument_entry;
        while core::ptr::addr_of_mut!((*entry).entry)
            != core::ptr::addr_of_mut!((*This).instruments)
        {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            instrument_entry_destroy(entry);
            entry = next;
            next = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(instrument_entry, entry) as isize))
                as *mut instrument_entry;
        }

        if !(*This).collection.is_null() {
            IDirectMusicCollection_Release((*This).collection);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn band_CreateSegment(
    iface: *mut IDirectMusicBand,
    segment: *mut *mut IDirectMusicSegment,
) -> HRESULT {
    let This: *mut band = impl_from_IDirectMusicBand(iface);
    let mut hr: HRESULT;
    let mut bandparam: DMUS_BAND_PARAM = core::mem::zeroed();

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_DirectMusicSegment),
        core::ptr::null_mut(),
        CLSCTX_INPROC,
        core::ptr::addr_of!(IID_IDirectMusicSegment),
        segment as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    bandparam.mtTimePhysical = 0;
    bandparam.pBand = core::ptr::addr_of_mut!((*This).IDirectMusicBand_iface) as *mut IDirectMusicBand;
    IDirectMusicBand_AddRef(bandparam.pBand);
    hr = IDirectMusicSegment_SetParam(
        *segment,
        core::ptr::addr_of!(GUID_BandParam),
        0xffffffff,
        DMUS_SEG_ALLTRACKS,
        0,
        core::ptr::addr_of_mut!(bandparam) as *mut core::ffi::c_void,
    );
    IDirectMusicBand_Release(bandparam.pBand);

    return hr;
}
unsafe extern "system" fn band_Download(
    iface: *mut IDirectMusicBand,
    performance: *mut IDirectMusicPerformance,
) -> HRESULT {
    let This: *mut band = impl_from_IDirectMusicBand(iface);
    let mut entry: *mut instrument_entry;
    let mut hr: HRESULT = S_OK;

    entry = ((*This).instruments.next as *mut u8).offset(
        -(core::mem::offset_of!(instrument_entry, entry) as isize),
    ) as *mut instrument_entry;
    'entries: while &raw mut (*entry).entry != &raw mut (*This).instruments {
        'next: {
            let mut collection: *mut IDirectMusicCollection =
                core::ptr::null_mut::<IDirectMusicCollection>();
            let mut instrument: *mut IDirectMusicInstrument =
                core::ptr::null_mut::<IDirectMusicInstrument>();

            hr = instrument_entry_unload(entry);
            if hr < 0 {
                break 'entries;
            }
            collection = (*entry).collection;
            if collection.is_null() {
                collection = (*This).collection;
                if collection.is_null() {
                    break 'next;
                }
            }

            hr = IDirectMusicCollection_GetInstrument(
                collection,
                (*entry).instrument.dwPatch,
                &raw mut instrument,
            );
            if hr >= 0 {
                hr = IDirectMusicPerformance_DownloadInstrument(
                    performance,
                    instrument,
                    (*entry).instrument.dwPChannel,
                    &raw mut (*entry).download,
                    core::ptr::null_mut::<DMUS_NOTERANGE>(),
                    0,
                    &raw mut (*entry).download_port,
                    core::ptr::null_mut::<DWORD>(),
                    core::ptr::null_mut::<DWORD>(),
                );
                IDirectMusicInstrument_Release(instrument);
            }

            if hr < 0 {
                break 'entries;
            }
        }
        entry = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(instrument_entry, entry) as isize),
        ) as *mut instrument_entry;
    }

    if hr < 0 {
        WARN!("Failed to download instruments, hr %#lx\n", hr);
    }
    return hr;
}

unsafe extern "system" fn band_Unload(
    iface: *mut IDirectMusicBand,
    performance: *mut IDirectMusicPerformance,
) -> HRESULT {
    let This: *mut band = impl_from_IDirectMusicBand(iface);
    let mut entry: *mut instrument_entry;
    let mut hr: HRESULT = S_OK;

    if !performance.is_null() {
        FIXME!("performance parameter not implemented\n");
    }

    entry = ((*This).instruments.next as *mut u8)
        .sub(core::mem::offset_of!(instrument_entry, entry)) as *mut instrument_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).instruments) {
        hr = instrument_entry_unload(entry);
        if hr < 0 {
            break;
        }
        entry = ((*entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(instrument_entry, entry)) as *mut instrument_entry;
    }

    if hr < 0 {
        WARN!("Failed to unload instruments, hr %#lx\n", hr);
    }
    return hr;
}

unsafe extern "C" fn parse_lbin_list(
    mut This: *mut band,
    mut stream: *mut IStream,
    mut parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut collection: *mut IDirectMusicCollection = core::ptr::null_mut();
    let mut entry: *mut instrument_entry = core::ptr::null_mut();
    let mut inst: DMUS_IO_INSTRUMENT = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    loop {
        hr = stream_next_chunk(stream, &raw mut chunk);
        if !(hr == S_OK) {
            break;
        }
        match MAKE_IDTYPE!(chunk.id, chunk.type_) {
            __c if __c == DMUS_FOURCC_INSTRUMENT_CHUNK as _ => {
                let mut size: UINT = core::mem::size_of::<DMUS_IO_INSTRUMENT>() as UINT;
                if chunk.size as usize == core::mem::offset_of!(DMUS_IO_INSTRUMENT, nPitchBendRange) {
                    size = chunk.size as UINT;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    &raw mut inst as *mut core::ffi::c_void,
                    size as ULONG,
                );
                if hr < 0 {
                }
            }
            __c if __c == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_REF_LIST) => {
                let mut object: *mut IDirectMusicObject = core::ptr::null_mut();
                hr = dmobj_parsereference(stream, &raw mut chunk, &raw mut object);
                if !(hr < 0) {
                    hr = IDirectMusicObject_QueryInterface(
                        object,
                        &raw const IID_IDirectMusicCollection,
                        &raw mut collection as *mut *mut core::ffi::c_void,
                    );
                    IDirectMusicObject_Release(object);
                }
            }
            _ => {
                FIXME!(
                    "Ignoring chunk %s %s\n",
                    debugstr_fourcc(chunk.id),
                    debugstr_fourcc(chunk.type_)
                );
            }
        }

        if hr < 0 {
            break;
        }
    }

    if hr < 0 {
        return hr;
    }

    entry = calloc(
        1,
        (core::mem::size_of::<instrument_entry>() as size_t) as _,
    ) as *mut instrument_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        &raw mut (*entry).instrument as *mut core::ffi::c_void,
        &raw mut inst as *const core::ffi::c_void,
        core::mem::size_of::<DMUS_IO_INSTRUMENT>() as size_t,
    );
    (*entry).collection = collection;
    list_add_tail(&raw mut (*This).instruments, &raw mut (*entry).entry);

    return hr;
}

unsafe extern "C" fn parse_lbil_list(
    mut This: *mut band,
    mut stream: *mut IStream,
    mut parent: *mut chunk_entry,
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
        parent: parent,
    };
    let mut hr: HRESULT = 0;
    loop {
        hr = stream_next_chunk(stream, &raw mut chunk);
        if !(hr == S_OK) {
            break;
        }
        match MAKE_IDTYPE!(chunk.id, chunk.type_) {
            v if v == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_INSTRUMENT_LIST) => {
                hr = parse_lbin_list(This, stream, &raw mut chunk);
            }
            _ => {
                FIXME!(
                    "Ignoring chunk %s %s\n",
                    debugstr_fourcc(chunk.id),
                    debugstr_fourcc(chunk.type_)
                );
            }
        }
        if hr < 0 {
            break;
        }
    }
    return hr;
}

unsafe extern "C" fn parse_dmbd_chunk(
    This: *mut band,
    stream: *mut IStream,
    parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT = 0;

    if {
        hr = dmobj_parsedescriptor(
            stream,
            parent,
            core::ptr::addr_of_mut!((*This).dmobj.desc),
            (DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_NAME_INAM | DMUS_OBJ_CATEGORY | DMUS_OBJ_VERSION) as DWORD,
        );
        hr < 0
    } || {
        hr = stream_reset_chunk_data(stream, parent);
        hr < 0
    } {
        return hr;
    }

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        let key = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if key == (DMUS_FOURCC_GUID_CHUNK as _)
            || key == (DMUS_FOURCC_VERSION_CHUNK as _)
            || key == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST)
        {
            /* already parsed by dmobj_parsedescriptor */
        } else if key == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_INSTRUMENTS_LIST) {
            hr = parse_lbil_list(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            FIXME!(
                "Ignoring chunk %s %s\n",
                debugstr_fourcc(chunk.id as DWORD),
                debugstr_fourcc(chunk.type_ as DWORD)
            );
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "system" fn band_object_ParseDescriptor(
    iface: *mut IDirectMusicObject,
    stream: *mut IStream,
    desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p, %p, %p)\n", iface, stream, desc);

    if stream.is_null() || desc.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(riff));
    if hr != S_OK {
        return hr;
    }
    if riff.id != FOURCC_RIFF || riff.type_ != DMUS_FOURCC_BAND_FORM {
        WINE_TRACE!("loading failed: unexpected %s\n", debugstr_chunk(core::ptr::addr_of_mut!(riff)));
        stream_skip_chunk(stream, core::ptr::addr_of_mut!(riff));
        return DMUS_E_INVALID_BAND;
    }

    hr = dmobj_parsedescriptor(
        stream,
        core::ptr::addr_of_mut!(riff),
        desc,
        DMUS_OBJ_OBJECT
            | DMUS_OBJ_NAME
            | DMUS_OBJ_NAME_INAM
            | DMUS_OBJ_CATEGORY
            | DMUS_OBJ_VERSION,
    );
    if hr < 0 {
        return hr;
    }

    (*desc).guidClass = CLSID_DirectMusicBand;
    (*desc).dwValidData |= DMUS_OBJ_CLASS;

    if (*desc).dwValidData & DMUS_OBJ_CATEGORY != 0 {
        IStream_Stat(
            stream,
            core::ptr::addr_of_mut!(stat),
            STATFLAG_NONAME,
        );
        (*desc).ftDate = stat.mtime;
        (*desc).dwValidData |= DMUS_OBJ_DATE;
    }

    WINE_TRACE!("returning descriptor:\n");

    dump_DMUS_OBJECTDESC(desc);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut band {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(band, dmobj.IPersistStream_iface)) as *mut band;
}
unsafe extern "system" fn band_persist_stream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let This: *mut band = impl_from_IPersistStream(iface);
    let mut default_desc: DMUS_OBJECTDESC = core::mem::zeroed();
    default_desc.dwSize = core::mem::size_of::<DMUS_OBJECTDESC>() as DWORD;
    default_desc.dwValidData = (DMUS_OBJ_OBJECT | DMUS_OBJ_CLASS) as DWORD;
    default_desc.guidClass = CLSID_DirectMusicCollection;
    default_desc.guidObject = GUID_DefaultGMCollection;
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT;

    TRACE!(b"%p, %p\n\0".as_ptr() as *const i8, iface, stream);

    if !(*This).collection.is_null() {
        IDirectMusicCollection_Release((*This).collection);
    }
    if ({
        hr = stream_get_object(
            stream,
            core::ptr::addr_of_mut!(default_desc),
            core::ptr::addr_of!(IID_IDirectMusicCollection),
            core::ptr::addr_of_mut!((*This).collection) as *mut *mut core::ffi::c_void,
        );
        hr
    }) < 0
    {
        WARN!(
            b"Failed to load default collection from loader, hr %#lx\n\0".as_ptr() as *const i8,
            hr,
        );
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr == S_OK {
        let __key = MAKE_IDTYPE!(chunk.id, chunk.type_);
        match __key {
            k if k == MAKE_IDTYPE!(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM) => {
                hr = parse_dmbd_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            _ => {
                WARN!(
                    b"Invalid band chunk %s %s\n\0".as_ptr() as *const i8,
                    debugstr_fourcc(chunk.id),
                    debugstr_fourcc(chunk.type_),
                );
                hr = DMUS_E_UNSUPPORTED_STREAM;
            }
        }
    }

    stream_skip_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr < 0 {
        return hr;
    }

    if TRACE_ON!(__wine_dbch_dmband) != 0 {
        let mut entry: *mut instrument_entry = core::ptr::null_mut();

        TRACE!(b"Loaded IDirectMusicBand %p\n\0".as_ptr() as *const i8, This);
        dump_DMUS_OBJECTDESC(core::ptr::addr_of_mut!((*This).dmobj.desc));
        TRACE!(b" - Instruments:\n\0".as_ptr() as *const i8);

        entry = ((*This).instruments.next as *mut u8).offset(
            -(core::mem::offset_of!(instrument_entry, entry) as isize),
        ) as *mut instrument_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).instruments) {
            dump_DMUS_IO_INSTRUMENT(core::ptr::addr_of_mut!((*entry).instrument));
            TRACE!(
                b" - collection: %p\n\0".as_ptr() as *const i8,
                (*entry).collection,
            );
            entry = ((*entry).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(instrument_entry, entry) as isize),
            ) as *mut instrument_entry;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmband(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut band = core::ptr::null_mut::<band>();
    let mut hr: HRESULT = 0;

    *ppobj = core::ptr::null_mut();
    obj = calloc((1 as size_t) as _, (core::mem::size_of::<band>() as size_t) as _) as *mut band;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicBand_iface.lpVtbl = &raw const band_vtbl as *const IDirectMusicBandVtbl;
    (*obj).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*obj).dmobj,
        &raw const CLSID_DirectMusicBand,
        &raw mut (*obj).IDirectMusicBand_iface as *mut IUnknown,
    );
    (*obj).dmobj.IDirectMusicObject_iface.lpVtbl = &raw const band_object_vtbl as *const IDirectMusicObjectVtbl;
    (*obj).dmobj.IPersistStream_iface.lpVtbl = &raw const band_persist_stream_vtbl;
    list_init(&raw mut (*obj).instruments);

    hr = IDirectMusicBand_QueryInterface(&raw mut (*obj).IDirectMusicBand_iface, lpcGUID, ppobj);
    IDirectMusicBand_Release(&raw mut (*obj).IDirectMusicBand_iface);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn band_connect_to_collection(iface: *mut IDirectMusicBand, collection: *mut IDirectMusicCollection) -> HRESULT {
    let This: *mut band = impl_from_IDirectMusicBand(iface);

    if !(*This).collection.is_null() {
        IDirectMusicCollection_Release((*This).collection);
    }
    (*This).collection = collection;
    if !(*This).collection.is_null() {
        IDirectMusicCollection_AddRef((*This).collection);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn band_send_messages(
    iface: *mut IDirectMusicBand,
    performance: *mut IDirectMusicPerformance,
    graph: *mut IDirectMusicGraph,
    time: MUSIC_TIME,
    track_id: DWORD,
) -> HRESULT {
    let This: *mut band = impl_from_IDirectMusicBand(iface);
    let mut entry: *mut instrument_entry;
    let mut hr: HRESULT = S_OK;

    entry = ((*This).instruments.prev as *mut u8)
        .sub(core::mem::offset_of!(instrument_entry, entry)) as *mut instrument_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).instruments) {
        let mut patch: DWORD = (*entry).instrument.dwPatch;
        let mut msg: *mut DMUS_PATCH_PMSG = core::ptr::null_mut();

        hr = IDirectMusicPerformance_AllocPMsg(
            performance,
            core::mem::size_of::<DMUS_PATCH_PMSG>() as ULONG,
            core::ptr::addr_of_mut!(msg) as *mut *mut DMUS_PMSG,
        );
        if hr < 0 {
            break;
        }

        (*msg).mtTime = time;
        (*msg).dwFlags = DMUS_PMSGF_MUSICTIME;
        (*msg).dwPChannel = (*entry).instrument.dwPChannel;
        (*msg).dwVirtualTrackID = track_id;
        (*msg).dwType = DMUS_PMSGT_PATCH;
        (*msg).dwGroupID = 1;
        (*msg).byInstrument = (*entry).instrument.dwPatch as BYTE;

        (*msg).byInstrument = (patch & 0x7F) as BYTE;
        patch >>= 8;
        (*msg).byLSB = (patch & 0x7f) as BYTE;
        patch >>= 8;
        (*msg).byMSB = (patch & 0x7f) as BYTE;
        patch >>= 8;

        if IDirectMusicGraph_StampPMsg(graph, msg as *mut DMUS_PMSG) < 0 || {
            hr = IDirectMusicPerformance_SendPMsg(performance, msg as *mut DMUS_PMSG);
            hr < 0
        } {
            IDirectMusicPerformance_FreePMsg(performance, msg as *mut DMUS_PMSG);
            break;
        }

        entry = ((*entry).entry.prev as *mut u8)
            .sub(core::mem::offset_of!(instrument_entry, entry)) as *mut instrument_entry;
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn band_add_instrument(iface: *mut IDirectMusicBand, instrument: *mut DMUS_IO_INSTRUMENT) -> HRESULT {
    let mut This: *mut band = impl_from_IDirectMusicBand(iface);
    let mut entry: *mut instrument_entry = core::ptr::null_mut();

    entry = calloc(1, (core::mem::size_of::<instrument_entry>()) as _) as *mut instrument_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }
    (*entry).instrument = *instrument;
    list_add_tail(core::ptr::addr_of_mut!((*This).instruments), core::ptr::addr_of_mut!((*entry).entry));

    return S_OK;
}

// COM vtable tables — generated from band.c by vtbl_gen.py
/// band.c:219 `static const IDirectMusicBandVtbl band_vtbl`  (slot order: rust:types_amd64.rs)
pub static band_vtbl: IDirectMusicBandVtbl = IDirectMusicBandVtbl {
    QueryInterface: Some(band_QueryInterface),
    AddRef: Some(band_AddRef),
    Release: Some(band_Release),
    CreateSegment: Some(band_CreateSegment),
    Download: Some(band_Download),
    Unload: Some(band_Unload),
};

/// band.c:374 `static const IDirectMusicObjectVtbl band_object_vtbl`  (slot order: rust:types_amd64.rs)
pub static band_object_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(band_object_ParseDescriptor),
};

/// band.c:445 `static const IPersistStreamVtbl band_persist_stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static band_persist_stream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(unimpl_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(band_persist_stream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
