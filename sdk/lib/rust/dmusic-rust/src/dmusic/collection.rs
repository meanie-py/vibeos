use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmusic): debug-channel registration, no Rust declaration emitted.

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct instrument_entry {
    pub entry: list,
    pub patch: DWORD,
    pub desc: DMUS_OBJECTDESC,
    pub instrument: *mut IDirectMusicInstrument,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct pool {
    pub table: POOLTABLE,
    pub cues: [POOLCUE; 0],
}

const _: () = assert!(core::mem::size_of::<pool>() == core::mem::offset_of!(pool, cues));

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct wave_entry {
    pub entry: list,
    pub wave: *mut IDirectMusicObject,
    pub offset: DWORD,
}

#[no_mangle]
pub unsafe extern "C" fn collection_internal_addref(collection: *mut collection) {
    let ref_0: ULONG = InterlockedIncrement(&raw mut (*collection).internal_ref) as ULONG;
    WINE_TRACE!("collection %p, internal ref %lu.\n", collection, ref_0);
}
#[no_mangle]
pub unsafe extern "C" fn collection_internal_release(collection: *mut collection) {
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*collection).internal_ref)) as ULONG;

    if ref_0 == 0 {
        free(collection as *mut core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn collection_get_wave(collection: *mut collection, index: DWORD, out: *mut *mut IDirectMusicObject) -> HRESULT {
    let mut wave_entry: *mut wave_entry = core::ptr::null_mut::<wave_entry>();
    let mut offset: DWORD = 0;
    if index >= (*(*collection).pool).table.cCues {
        return E_INVALIDARG;
    }
    offset = (*(&raw mut (*(*collection).pool).cues as *mut POOLCUE).offset(index as isize))
        .ulOffset as DWORD;
    // LIST_FOR_EACH_ENTRY(wave_entry, &collection->waves, struct wave_entry, entry) expanded
    wave_entry = ((*collection).waves.next as *mut u8)
        .offset(-(core::mem::offset_of!(wave_entry, entry) as isize)) as *mut wave_entry;
    while (&raw mut (*wave_entry).entry) != (&raw mut (*collection).waves) {
        if offset == (*wave_entry).offset {
            *out = (*wave_entry).wave;
            IUnknown_AddRef(((*wave_entry).wave).cast());
            return S_OK;
        }
        wave_entry = ((*wave_entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(wave_entry, entry) as isize)) as *mut wave_entry;
    }
    return E_FAIL;
}

unsafe extern "C" fn impl_from_IDirectMusicCollection(iface: *mut IDirectMusicCollection) -> *mut collection {
    return CONTAINING_RECORD!(iface, collection, IDirectMusicCollection_iface);
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut collection {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(collection, dmobj.IPersistStream_iface)) as *mut collection;
}

unsafe extern "system" fn collection_QueryInterface(
    iface: *mut IDirectMusicCollection,
    riid: *const IID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut collection = impl_from_IDirectMusicCollection(iface);

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicCollection)) != 0
    {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicObject)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(
            "(%p, %s, %p): not found\n",
            iface,
            debugstr_dmguid(riid),
            ret_iface
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn collection_AddRef(iface: *mut IDirectMusicCollection) -> ULONG {
    let mut This: *mut collection = impl_from_IDirectMusicCollection(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    return ref_0;
}

unsafe extern "system" fn collection_Release(iface: *mut IDirectMusicCollection) -> ULONG {
    let mut This: *mut collection = impl_from_IDirectMusicCollection(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", iface, ref_0);
    if ref_0 == 0 {
        let mut instrument_entry: *mut instrument_entry =
            ::core::ptr::null_mut::<instrument_entry>();
        let mut wave_entry: *mut wave_entry = ::core::ptr::null_mut::<wave_entry>();
        let mut next: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

        // LIST_FOR_EACH_ENTRY_SAFE(instrument_entry, next, &This->instruments, struct instrument_entry, entry)
        instrument_entry = ((*This).instruments.next as *mut u8)
            .sub(core::mem::offset_of!(instrument_entry, entry))
            as *mut instrument_entry;
        next = ((*instrument_entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(instrument_entry, entry))
            as *mut instrument_entry as *mut ::core::ffi::c_void;
        while core::ptr::addr_of_mut!((*instrument_entry).entry)
            != core::ptr::addr_of_mut!((*This).instruments)
        {
            list_remove(core::ptr::addr_of_mut!((*instrument_entry).entry));
            IDirectMusicInstrument_Release((*instrument_entry).instrument);
            free(instrument_entry as *mut ::core::ffi::c_void);
            instrument_entry = next as *mut instrument_entry;
            next = ((*instrument_entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(instrument_entry, entry))
                as *mut instrument_entry as *mut ::core::ffi::c_void;
        }

        // LIST_FOR_EACH_ENTRY_SAFE(wave_entry, next, &This->waves, struct wave_entry, entry)
        wave_entry = ((*This).waves.next as *mut u8)
            .sub(core::mem::offset_of!(wave_entry, entry))
            as *mut wave_entry;
        next = ((*wave_entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(wave_entry, entry))
            as *mut wave_entry as *mut ::core::ffi::c_void;
        while core::ptr::addr_of_mut!((*wave_entry).entry)
            != core::ptr::addr_of_mut!((*This).waves)
        {
            list_remove(core::ptr::addr_of_mut!((*wave_entry).entry));
            IDirectMusicInstrument_Release(((*wave_entry).wave).cast());
            free(wave_entry as *mut ::core::ffi::c_void);
            wave_entry = next as *mut wave_entry;
            next = ((*wave_entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(wave_entry, entry))
                as *mut wave_entry as *mut ::core::ffi::c_void;
        }

        collection_internal_release(This);
    }
    return ref_0;
}
unsafe extern "system" fn collection_GetInstrument(
    iface: *mut IDirectMusicCollection,
    patch: DWORD,
    instrument: *mut *mut IDirectMusicInstrument,
) -> HRESULT {
    let This: *mut collection = impl_from_IDirectMusicCollection(iface);
    let mut entry: *mut instrument_entry = core::ptr::null_mut::<instrument_entry>();
    WINE_TRACE!("(%p, %lu, %p)\n", iface, patch, instrument);
    entry = ((*This).instruments.next as *mut u8)
        .sub(core::mem::offset_of!(instrument_entry, entry)) as *mut instrument_entry;
    while &raw mut (*entry).entry != &raw mut (*This).instruments {
        if patch == (*entry).patch {
            *instrument = (*entry).instrument;
            IDirectMusicInstrument_AddRef((*entry).instrument);
            WINE_TRACE!(": returning instrument %p\n", (*entry).instrument);
            return S_OK;
        }
        entry = ((*entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(instrument_entry, entry)) as *mut instrument_entry;
    }
    WINE_TRACE!(": instrument not found\n");
    return DMUS_E_INVALIDPATCH;
}
unsafe extern "system" fn collection_EnumInstrument(
    mut iface: *mut IDirectMusicCollection,
    mut index: DWORD,
    mut patch: *mut DWORD,
    mut name: LPWSTR,
    mut name_length: DWORD,
) -> HRESULT {
    let mut This: *mut collection = impl_from_IDirectMusicCollection(iface);
    let mut entry: *mut instrument_entry = ((*This).instruments.next as *mut u8).offset(
        -(core::mem::offset_of!(instrument_entry, entry) as isize),
    ) as *mut instrument_entry;
    while &raw mut (*entry).entry != &raw mut (*This).instruments {
        let fresh15 = index;
        index = index.wrapping_sub(1);
        if fresh15 != 0 {
            entry = ((*entry).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(instrument_entry, entry) as isize),
            ) as *mut instrument_entry;
        } else {
            *patch = (*entry).patch;
            if !name.is_null() {
                lstrcpynW(
                    name,
                    core::ptr::addr_of_mut!((*entry).desc.wszName) as *mut WCHAR as LPCWSTR,
                    name_length as ::core::ffi::c_int,
                );
            }
            return S_OK;
        }
    }
    return S_FALSE;
}

unsafe extern "C" fn parse_lins_list(
    mut This: *mut collection,
    mut stream: *mut IStream,
    mut parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut entry: *mut instrument_entry = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    loop {
        hr = stream_next_chunk(stream, &raw mut chunk);
        if !(hr == S_OK) {
            break;
        }
        let key = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if key == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_INS) {
            entry = malloc(core::mem::size_of::<instrument_entry>() as size_t)
                as *mut instrument_entry;
            if entry.is_null() {
                return E_OUTOFMEMORY;
            }
            hr = instrument_create_from_chunk(
                stream,
                &raw mut chunk,
                This,
                &raw mut (*entry).desc,
                &raw mut (*entry).instrument,
            );
            if hr >= 0 {
                hr = IDirectMusicInstrument_GetPatch(
                    (*entry).instrument,
                    &raw mut (*entry).patch,
                );
            }
            if hr >= 0 {
                list_add_tail(&raw mut (*This).instruments, &raw mut (*entry).entry);
            } else {
                free(entry as *mut core::ffi::c_void);
            }
        } else {
            FIXME!(
                "Ignoring chunk %s %s\n",
                debugstr_fourcc(chunk.id),
                debugstr_fourcc(chunk.type_)
            );
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "C" fn parse_wvpl_list(
    mut This: *mut collection,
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
    let mut entry: *mut wave_entry = core::ptr::null_mut::<wave_entry>();
    let mut hr: HRESULT = 0;
    while {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        hr
    } == S_OK
    {
        match (chunk.type_ as UINT64) << 32 | chunk.id as UINT64 {
            // MAKE_IDTYPE(FACT_0001, FOURCC_wave): FOURCC_wave = 'wave' (0x65766177)
            k if k == ((0x65766177 as UINT64) << 32 | FOURCC_LIST as UINT64) => {
                entry = malloc(core::mem::size_of::<wave_entry>() as usize)
                    as *mut wave_entry;
                if entry.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = wave_create_from_chunk(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*entry).wave),
                );
                if hr < 0 {
                    free(entry as *mut core::ffi::c_void);
                } else {
                    (*entry).offset = chunk
                        .offset
                        .QuadPart
                        .wrapping_sub((*parent).offset.QuadPart)
                        .wrapping_sub(12 as ULONGLONG)
                        as DWORD;
                    list_add_tail(
                        core::ptr::addr_of_mut!((*This).waves),
                        core::ptr::addr_of_mut!((*entry).entry),
                    );
                }
            }
            _ => {
                FIXME!(
                    "Skipping unknown chunk %s %s\n",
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

unsafe extern "C" fn parse_ptbl_chunk(
    mut This: *mut collection,
    mut stream: *mut IStream,
    mut chunk: *mut chunk_entry,
) -> HRESULT {
    let mut pool: *mut pool = core::ptr::null_mut::<pool>();
    let mut table: POOLTABLE = core::mem::zeroed::<POOLTABLE>();
    let mut hr: HRESULT = 0;
    let mut size: UINT = 0;

    if ((*chunk).size as usize) < core::mem::size_of::<POOLTABLE>() as usize {
        return E_INVALIDARG;
    }
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!(table) as *mut core::ffi::c_void,
        core::mem::size_of::<POOLTABLE>() as ULONG,
    );
    if hr < 0 {
        return hr;
    }
    if (*chunk).size as usize
        != (table.cbSize as usize).wrapping_add(
            (core::mem::size_of::<POOLCUE>() as usize).wrapping_mul(table.cCues as usize),
        )
    {
        return E_INVALIDARG;
    }
    if table.cbSize as usize != core::mem::size_of::<POOLTABLE>() as usize {
        return E_INVALIDARG;
    }

    size = (core::mem::offset_of!(pool, cues) as usize)
        .wrapping_add((core::mem::size_of::<POOLCUE>() as usize).wrapping_mul(table.cCues as usize))
        as UINT;
    pool = malloc(size as size_t) as *mut pool;
    if pool.is_null() {
        return E_OUTOFMEMORY;
    }
    (*pool).table = table;

    size = (core::mem::size_of::<POOLCUE>() as usize).wrapping_mul(table.cCues as usize) as UINT;
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!((*pool).cues) as *mut POOLCUE as *mut core::ffi::c_void,
        size as ULONG,
    );
    if hr < 0 {
        free(pool as *mut core::ffi::c_void);
    } else {
        (*This).pool = pool;
    }

    return hr;
}

unsafe extern "C" fn parse_dls_chunk(This: *mut collection, stream: *mut IStream, parent: *mut chunk_entry) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT;

    hr = dmobj_parsedescriptor(
        stream,
        parent,
        core::ptr::addr_of_mut!((*This).dmobj.desc),
        DMUS_OBJ_NAME_INFO | DMUS_OBJ_VERSION | DMUS_OBJ_OBJECT | DMUS_OBJ_GUID_DLID,
    );
    if (hr < 0) || {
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

        let key: UINT64 = MAKE_IDTYPE!(chunk.id as UINT64, chunk.type_ as UINT64);
        match key {
            __c if __c == FOURCC_DLID as _ || __c == FOURCC_VERS as _ => {
                /* already parsed by dmobj_parsedescriptor */
            }
            k if k == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_INFO_LIST) => {
                /* already parsed by dmobj_parsedescriptor */
            }
            __c if __c == FOURCC_COLH as _ => {
                hr = stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*This).header) as *mut core::ffi::c_void,
                    core::mem::size_of::<DLSHEADER>() as ULONG,
                );
            }
            __c if __c == FOURCC_PTBL as _ => {
                hr = parse_ptbl_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            k if k == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_LINS) => {
                hr = parse_lins_list(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            k if k == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_WVPL) => {
                hr = parse_wvpl_list(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            _ => {
                FIXME!(
                    "Ignoring chunk %s %s\n",
                    debugstr_fourcc(chunk.id as UINT),
                    debugstr_fourcc(chunk.type_ as UINT)
                );
            }
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "C" fn parse_sdta_list(
    This: *mut collection,
    stream: *mut IStream,
    parent: *mut chunk_entry,
    soundfont: *mut soundfont,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        match (chunk.type_ as UINT64) << 32 | chunk.id as UINT64 {
            1819307379 => {
                if !(*soundfont).sdta.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).sdta = malloc(chunk.size as size_t) as *mut BYTE;
                if (*soundfont).sdta.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    (*soundfont).sdta as *mut core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            _ => {
                FIXME!(
                    "Skipping unknown chunk %s %s\n",
                    debugstr_fourcc(chunk.id as core::ffi::c_uint),
                    debugstr_fourcc(chunk.type_ as core::ffi::c_uint)
                );
            }
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "C" fn parse_pdta_list(
    mut This: *mut collection,
    mut stream: *mut IStream,
    mut parent: *mut chunk_entry,
    mut soundfont: *mut soundfont,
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
        match (chunk.type_ as UINT64) << 32 | chunk.id as UINT64 {
            1919182960 => {
                if !(*soundfont).phdr.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).phdr = malloc(chunk.size as size_t) as *mut sf_preset;
                if (*soundfont).phdr.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).phdr as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
                (*soundfont).preset_count = (chunk.size as usize)
                    .wrapping_div(::core::mem::size_of::<sf_preset>() as usize)
                    .wrapping_sub(1 as usize) as UINT;
            }
            1734435440 => {
                if !(*soundfont).pbag.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).pbag = malloc(chunk.size as size_t) as *mut sf_bag;
                if (*soundfont).pbag.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).pbag as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1685024112 => {
                if !(*soundfont).pmod.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).pmod = malloc(chunk.size as size_t) as *mut sf_mod;
                if (*soundfont).pmod.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).pmod as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1852139376 => {
                if !(*soundfont).pgen.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).pgen = malloc(chunk.size as size_t) as *mut sf_gen;
                if (*soundfont).pgen.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).pgen as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1953721961 => {
                if !(*soundfont).inst.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).inst = malloc(chunk.size as size_t) as *mut sf_instrument;
                if (*soundfont).inst.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).inst as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
                (*soundfont).instrument_count = (chunk.size as usize)
                    .wrapping_div(::core::mem::size_of::<sf_instrument>() as usize)
                    .wrapping_sub(1 as usize)
                    as UINT;
            }
            1734435433 => {
                if !(*soundfont).ibag.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).ibag = malloc(chunk.size as size_t) as *mut sf_bag;
                if (*soundfont).ibag.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).ibag as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1685024105 => {
                if !(*soundfont).imod.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).imod = malloc(chunk.size as size_t) as *mut sf_mod;
                if (*soundfont).imod.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).imod as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1852139369 => {
                if !(*soundfont).igen.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).igen = malloc(chunk.size as size_t) as *mut sf_gen;
                if (*soundfont).igen.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).igen as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1919182963 => {
                if !(*soundfont).shdr.is_null() {
                    return E_INVALIDARG;
                }
                (*soundfont).shdr = malloc(chunk.size as size_t) as *mut sf_sample;
                if (*soundfont).shdr.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    &raw mut chunk,
                    (*soundfont).shdr as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
                (*soundfont).sample_count = (chunk.size as usize)
                    .wrapping_div(::core::mem::size_of::<sf_sample>() as usize)
                    .wrapping_sub(1 as usize) as UINT;
            }
            _ => {
                FIXME!(
                    "Skipping unknown chunk %s %s\n",
                    debugstr_fourcc(chunk.id as ::core::ffi::c_uint),
                    debugstr_fourcc(chunk.type_ as ::core::ffi::c_uint)
                );
            }
        }
        if hr < 0 {
            break;
        }
    }
    return hr;
}

unsafe extern "C" fn parse_sfbk_chunk(This: *mut collection, stream: *mut IStream, parent: *mut chunk_entry) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut soundfont: soundfont = core::mem::zeroed();
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut k: UINT = 0;
    let mut hr: HRESULT = 0;

    hr = dmobj_parsedescriptor(stream, parent, core::ptr::addr_of_mut!((*This).dmobj.desc),
        (DMUS_OBJ_NAME_INFO | DMUS_OBJ_VERSION | DMUS_OBJ_OBJECT | DMUS_OBJ_GUID_DLID) as DWORD);
    if hr < 0 || { hr = stream_reset_chunk_data(stream, parent); hr < 0 } {
        return hr;
    }

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        if MAKE_IDTYPE!(chunk.id, chunk.type_) == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_INFO_LIST) {
            /* already parsed by dmobj_parsedescriptor */
        } else if MAKE_IDTYPE!(chunk.id, chunk.type_)
            == MAKE_IDTYPE!(FOURCC_LIST, mmioFOURCC!('s', 'd', 't', 'a'))
        {
            hr = parse_sdta_list(This, stream, core::ptr::addr_of_mut!(chunk), core::ptr::addr_of_mut!(soundfont));
        } else if MAKE_IDTYPE!(chunk.id, chunk.type_)
            == MAKE_IDTYPE!(FOURCC_LIST, mmioFOURCC!('p', 'd', 't', 'a'))
        {
            hr = parse_pdta_list(This, stream, core::ptr::addr_of_mut!(chunk), core::ptr::addr_of_mut!(soundfont));
        } else {
            FIXME!("Ignoring chunk %s %s\n", debugstr_fourcc(chunk.id), debugstr_fourcc(chunk.type_));
        }

        if hr < 0 {
            break;
        }
    }

    if hr >= 0 {
        i = 0;
        while i < soundfont.preset_count {
            let preset: *mut sf_preset = soundfont.phdr.offset(i as isize);

            j = (*preset).bag_ndx as UINT;
            while j < (*preset.offset(1 as isize)).bag_ndx as UINT {
                let bag: *mut sf_bag = soundfont.pbag.offset(j as isize);

                k = (*bag).gen_ndx as UINT;
                while k < (*bag.offset(1 as isize)).gen_ndx as UINT {
                    let gen_0: *mut sf_gen = soundfont.pgen.offset(k as isize);
                    k = k.wrapping_add(1);
                }

                k = (*bag).mod_ndx as UINT;
                while k < (*bag.offset(1 as isize)).mod_ndx as UINT {
                    let mod_0: *mut sf_mod = soundfont.pmod.offset(k as isize);
                    k = k.wrapping_add(1);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < soundfont.instrument_count {
            let instrument: *mut sf_instrument = soundfont.inst.offset(i as isize);

            j = (*instrument).bag_ndx as UINT;
            while j < (*instrument.offset(1 as isize)).bag_ndx as UINT {
                let bag_0: *mut sf_bag = soundfont.ibag.offset(j as isize);

                k = (*bag_0).gen_ndx as UINT;
                while k < (*bag_0.offset(1 as isize)).gen_ndx as UINT {
                    let gen_1: *mut sf_gen = soundfont.igen.offset(k as isize);
                    k = k.wrapping_add(1);
                }

                k = (*bag_0).mod_ndx as UINT;
                while k < (*bag_0.offset(1 as isize)).mod_ndx as UINT {
                    let mod_1: *mut sf_mod = soundfont.imod.offset(k as isize);
                    k = k.wrapping_add(1);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < soundfont.sample_count {
            let sample: *mut sf_sample = soundfont.shdr.offset(i as isize);
            i = i.wrapping_add(1);
        }
    }

    i = 0;
    while hr >= 0 && i < soundfont.preset_count {
        let mut entry: *mut instrument_entry = core::ptr::null_mut();

        entry = malloc(core::mem::size_of::<instrument_entry>() as size_t) as *mut instrument_entry;
        if entry.is_null() {
            return E_OUTOFMEMORY;
        }
        hr = instrument_create_from_soundfont(core::ptr::addr_of_mut!(soundfont), i, This,
            core::ptr::addr_of_mut!((*entry).desc), core::ptr::addr_of_mut!((*entry).instrument));
        if hr >= 0 {
            hr = IDirectMusicInstrument_GetPatch((*entry).instrument, core::ptr::addr_of_mut!((*entry).patch));
        }
        if hr >= 0 {
            list_add_tail(core::ptr::addr_of_mut!((*This).instruments), core::ptr::addr_of_mut!((*entry).entry));
        } else {
            free(entry as *mut ::core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }

    if hr >= 0 {
        let size: UINT = (core::mem::offset_of!(pool, cues) as usize
            + (soundfont.sample_count as usize) * core::mem::size_of::<POOLCUE>()) as UINT;
        (*This).pool = calloc((1 as size_t) as _, (size as size_t) as _) as *mut pool;
        if (*This).pool.is_null() {
            return E_OUTOFMEMORY;
        }
        (*(*This).pool).table.cbSize = core::mem::size_of::<POOLTABLE>() as ULONG;
    }

    i = 0;
    while hr >= 0 && i < soundfont.sample_count {
        let mut entry_0: *mut wave_entry = core::ptr::null_mut();

        entry_0 = malloc(core::mem::size_of::<wave_entry>() as size_t) as *mut wave_entry;
        if entry_0.is_null() {
            return E_OUTOFMEMORY;
        }
        hr = wave_create_from_soundfont(core::ptr::addr_of_mut!(soundfont), i, core::ptr::addr_of_mut!((*entry_0).wave));
        if hr < 0 {
            free(entry_0 as *mut ::core::ffi::c_void);
        } else {
            (*entry_0).offset = i as DWORD;
            (*(*This).pool).table.cCues = (*(*This).pool).table.cCues.wrapping_add(1);
            (*(core::ptr::addr_of_mut!((*(*This).pool).cues) as *mut POOLCUE).offset(i as isize)).ulOffset = i as ULONG;
            list_add_tail(core::ptr::addr_of_mut!((*This).waves), core::ptr::addr_of_mut!((*entry_0).entry));
        }
        i = i.wrapping_add(1);
    }

    free(soundfont.phdr as *mut ::core::ffi::c_void);
    free(soundfont.pbag as *mut ::core::ffi::c_void);
    free(soundfont.pmod as *mut ::core::ffi::c_void);
    free(soundfont.pgen as *mut ::core::ffi::c_void);
    free(soundfont.inst as *mut ::core::ffi::c_void);
    free(soundfont.ibag as *mut ::core::ffi::c_void);
    free(soundfont.imod as *mut ::core::ffi::c_void);
    free(soundfont.igen as *mut ::core::ffi::c_void);
    free(soundfont.shdr as *mut ::core::ffi::c_void);
    free(soundfont.sdta as *mut ::core::ffi::c_void);

    return hr;
}
unsafe extern "system" fn collection_object_ParseDescriptor(
    mut iface: *mut IDirectMusicObject,
    mut stream: *mut IStream,
    mut desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p, %p, %p)\n", iface, stream, desc);

    if stream.is_null() || desc.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(riff));
    if hr != S_OK {
        return hr;
    }
    if riff.id != FOURCC_RIFF
        || (riff.type_ != FOURCC_DLS
            && riff.type_ != mmioFOURCC!('s' as i32, 'f' as i32, 'b' as i32, 'k' as i32))
    {
        WINE_TRACE!("loading failed: unexpected %s\n", debugstr_chunk(core::ptr::addr_of_mut!(riff)));
        stream_skip_chunk(stream, core::ptr::addr_of_mut!(riff));
        return DMUS_E_NOTADLSCOL;
    }

    hr = dmobj_parsedescriptor(
        stream,
        core::ptr::addr_of_mut!(riff),
        desc,
        (DMUS_OBJ_NAME_INFO | DMUS_OBJ_VERSION) as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    (*desc).guidClass = CLSID_DirectMusicCollection;
    (*desc).dwValidData |= DMUS_OBJ_CLASS as DWORD;

    WINE_TRACE!("returning descriptor:\n");
    dump_DMUS_OBJECTDESC(desc);
    return S_OK;
}

unsafe extern "system" fn collection_stream_Load(
    iface: *mut IPersistStream,
    stream: *mut IStream,
) -> HRESULT {
    let This: *mut collection = impl_from_IPersistStream(iface);
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr == S_OK {
        let idtype = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if idtype == MAKE_IDTYPE!(FOURCC_RIFF, FOURCC_DLS) {
            hr = parse_dls_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
        } else if idtype
            == MAKE_IDTYPE!(FOURCC_RIFF, mmioFOURCC!(b's', b'f', b'b', b'k'))
        {
            hr = parse_sfbk_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            WARN!(
                "Invalid collection chunk %s %s\n",
                debugstr_fourcc(chunk.id),
                debugstr_fourcc(chunk.type_)
            );
            hr = DMUS_E_UNSUPPORTED_STREAM;
        }
    }

    if hr < 0 {
        return hr;
    }

    if TRACE_ON!(__wine_dbch_dmusic) != 0 {
        let mut entry: *mut instrument_entry;
        let mut wave_entry: *mut wave_entry;
        let mut i: i32 = 0;

        dump_DMUS_OBJECTDESC(core::ptr::addr_of_mut!((*This).dmobj.desc));

        TRACE!(
            "*** IDirectMusicCollection (%p) ***\n",
            core::ptr::addr_of_mut!((*This).IDirectMusicCollection_iface)
        );
        TRACE!(" - Collection header:\n");
        TRACE!("    - cInstruments: %ld\n", (*This).header.cInstruments);
        TRACE!(" - Instruments:\n");

        entry = ((*This).instruments.next as *mut u8)
            .offset(-(core::mem::offset_of!(instrument_entry, entry) as isize))
            as *mut instrument_entry;
        while core::ptr::addr_of_mut!((*entry).entry)
            != core::ptr::addr_of_mut!((*This).instruments)
        {
            TRACE!("    - Instrument[%i]: %p\n", i, (*entry).instrument);
            i += 1;
            entry = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(instrument_entry, entry) as isize))
                as *mut instrument_entry;
        }

        TRACE!(" - cues:\n");
        i = 0;
        while !(*This).pool.is_null() && (i as ULONG) < (*(*This).pool).table.cCues {
            TRACE!(
                "    - index: %u, offset: %lu\n",
                i,
                (*(core::ptr::addr_of_mut!((*(*This).pool).cues) as *mut POOLCUE)
                    .offset(i as isize))
                .ulOffset
            );
            i += 1;
        }

        TRACE!(" - waves:\n");
        wave_entry = ((*This).waves.next as *mut u8)
            .offset(-(core::mem::offset_of!(wave_entry, entry) as isize))
            as *mut wave_entry;
        while core::ptr::addr_of_mut!((*wave_entry).entry)
            != core::ptr::addr_of_mut!((*This).waves)
        {
            TRACE!(
                "    - offset: %lu, wave %p\n",
                (*wave_entry).offset,
                (*wave_entry).wave
            );
            wave_entry = ((*wave_entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(wave_entry, entry) as isize))
                as *mut wave_entry;
        }
    }

    stream_skip_chunk(stream, core::ptr::addr_of_mut!(chunk));
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn collection_create(ret_iface: *mut *mut IUnknown) -> HRESULT {
    let mut collection: *mut collection = core::ptr::null_mut();

    *ret_iface = core::ptr::null_mut();
    collection = calloc(1, (core::mem::size_of::<collection>() as size_t) as _) as *mut collection;
    if collection.is_null() {
        return E_OUTOFMEMORY;
    }
    (*collection).IDirectMusicCollection_iface.lpVtbl =
        core::ptr::addr_of!(collection_vtbl) as *const IDirectMusicCollectionVtbl;
    (*collection).internal_ref = 1 as LONG;
    (*collection).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*collection).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicCollection),
        core::ptr::addr_of_mut!((*collection).IDirectMusicCollection_iface) as *mut IUnknown,
    );
    (*collection).dmobj.IDirectMusicObject_iface.lpVtbl =
        core::ptr::addr_of!(collection_object_vtbl) as *const IDirectMusicObjectVtbl;
    (*collection).dmobj.IPersistStream_iface.lpVtbl =
        core::ptr::addr_of!(collection_stream_vtbl);
    list_init(core::ptr::addr_of_mut!((*collection).instruments));
    list_init(core::ptr::addr_of_mut!((*collection).waves));

    WINE_TRACE!("Created DirectMusicCollection %p\n", collection);

    *ret_iface = core::ptr::addr_of_mut!((*collection).IDirectMusicCollection_iface) as *mut IUnknown;
    return S_OK;
}

// COM vtable tables — generated from collection.c by vtbl_gen.py
/// collection.c:222 `static const IDirectMusicCollectionVtbl collection_vtbl`  (slot order: rust:types_amd64.rs)
pub static collection_vtbl: IDirectMusicCollectionVtbl = IDirectMusicCollectionVtbl {
    QueryInterface: Some(collection_QueryInterface),
    AddRef: Some(collection_AddRef),
    Release: Some(collection_Release),
    GetInstrument: Some(collection_GetInstrument),
    EnumInstrument: Some(collection_EnumInstrument),
};

/// collection.c:666 `static const IDirectMusicObjectVtbl collection_object_vtbl`  (slot order: rust:types_amd64.rs)
pub static collection_object_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(collection_object_ParseDescriptor),
};

/// collection.c:737 `static const IPersistStreamVtbl collection_stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static collection_stream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(unimpl_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(collection_stream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
