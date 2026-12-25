use crate::dmstyle::dmutils::IDirectMusicUtils_IPersistStream_ParseDescGeneric;
use crate::dmstyle::dmutils::IDirectMusicUtils_IPersistStream_ParseUNFOGeneric;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
pub const __WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "dmstyle";
pub const __WINE_DECLARE_DEBUG_CHANNEL_NAME: &str = "dmfile";

#[repr(C)]
pub struct style_band {
    pub entry: list,
    pub pBand: *mut IDirectMusicBand,
}

#[repr(C)]
pub struct style_part_ref {
    pub entry: list,
    pub desc: DMUS_OBJECTDESC,
    pub header: DMUS_IO_PARTREF,
}

#[repr(C)]
pub struct style_part {
    pub entry: list,
    pub desc: DMUS_OBJECTDESC,
    pub header: DMUS_IO_STYLEPART,
    pub notes: *mut DMUS_IO_STYLENOTE,
    pub notes_count: u32,
    pub curves: *mut DMUS_IO_STYLECURVE,
    pub curves_count: u32,
    pub markers: *mut DMUS_IO_STYLEMARKER,
    pub markers_count: u32,
    pub resolutions: *mut DMUS_IO_STYLERESOLUTION,
    pub resolutions_count: u32,
    pub anticipations: *mut DMUS_IO_STYLE_ANTICIPATION,
    pub anticipations_count: u32,
}

#[repr(C)]
pub struct style_pattern {
    pub entry: list,
    pub dwRhythm: DWORD,
    pub pattern: DMUS_IO_PATTERN,
    pub desc: DMUS_OBJECTDESC,
    pub settings: DMUS_IO_MOTIFSETTINGS,
    pub band: *mut IDirectMusicBand,
    pub part_refs: list,
}

#[repr(C)]
pub struct style {
    pub IDirectMusicStyle8_iface: IDirectMusicStyle8,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub style: DMUS_IO_STYLE,
    pub patterns: list,
    pub bands: list,
    pub parts: list,
}
unsafe extern "C" fn style_part_destroy(part: *mut style_part) {
    free((*part).notes as *mut ::core::ffi::c_void);
    free((*part).curves as *mut ::core::ffi::c_void);
    free((*part).markers as *mut ::core::ffi::c_void);
    free((*part).resolutions as *mut ::core::ffi::c_void);
    free((*part).anticipations as *mut ::core::ffi::c_void);
    free(part as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn style_pattern_destroy(pattern: *mut style_pattern) {
    let mut part_ref: *mut style_part_ref = core::ptr::null_mut::<style_part_ref>();
    let mut next: *mut style_part_ref = core::ptr::null_mut::<style_part_ref>();
    part_ref = ((*pattern).part_refs.next as *mut u8)
        .sub(core::mem::offset_of!(style_part_ref, entry)) as *mut style_part_ref;
    next = ((*part_ref).entry.next as *mut u8)
        .sub(core::mem::offset_of!(style_part_ref, entry)) as *mut style_part_ref;
    while core::ptr::addr_of_mut!((*part_ref).entry) != core::ptr::addr_of_mut!((*pattern).part_refs) {
        list_remove(core::ptr::addr_of_mut!((*part_ref).entry));
        free(part_ref as *mut core::ffi::c_void);
        part_ref = next;
        next = ((*part_ref).entry.next as *mut u8)
            .sub(core::mem::offset_of!(style_part_ref, entry)) as *mut style_part_ref;
    }
    if !(*pattern).band.is_null() {
        IDirectMusicBand_Release((*pattern).band);
    }
    free(pattern as *mut core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IDirectMusicStyle8(mut iface: *mut IDirectMusicStyle8) -> *mut style {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(style, IDirectMusicStyle8_iface))
        as *mut style;
}

unsafe extern "system" fn style_QueryInterface(
    iface: *mut IDirectMusicStyle8,
    riid: REFIID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);

    // Diverges from the C, which stores through a NULL out-pointer.
    if ret_iface.is_null() {
        return E_POINTER;
    }
    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicStyle)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicStyle8)) != 0
    {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicObject)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn style_AddRef(iface: *mut IDirectMusicStyle8) -> ULONG {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn style_Release(iface: *mut IDirectMusicStyle8) -> ULONG {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);
    let ref_0: LONG = InterlockedDecrement(&raw mut (*This).ref_);

    if ref_0 == 0 {
        let mut band: *mut style_band;
        let mut band2: *mut style_band;
        let mut pattern: *mut style_pattern;
        let mut part: *mut style_part;
        let mut next: *mut c_void;

        band = ((*This).bands.next as *mut u8)
            .offset(-(core::mem::offset_of!(style_band, entry) as isize)) as *mut style_band;
        band2 = ((*band).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(style_band, entry) as isize)) as *mut style_band;
        while &raw mut (*band).entry != &raw mut (*This).bands {
            list_remove(&raw mut (*band).entry);
            if !(*band).pBand.is_null() {
                IDirectMusicBand_Release((*band).pBand);
            }
            free(band as *mut c_void);
            band = band2;
            band2 = ((*band).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(style_band, entry) as isize)) as *mut style_band;
        }

        pattern = ((*This).patterns.next as *mut u8)
            .offset(-(core::mem::offset_of!(style_pattern, entry) as isize)) as *mut style_pattern;
        next = ((*pattern).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(style_pattern, entry) as isize)) as *mut c_void;
        while &raw mut (*pattern).entry != &raw mut (*This).patterns {
            list_remove(&raw mut (*pattern).entry);
            style_pattern_destroy(pattern);
            pattern = next as *mut style_pattern;
            next = ((*pattern).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(style_pattern, entry) as isize)) as *mut c_void;
        }

        part = ((*This).parts.next as *mut u8)
            .offset(-(core::mem::offset_of!(style_part, entry) as isize)) as *mut style_part;
        next = ((*part).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(style_part, entry) as isize)) as *mut c_void;
        while &raw mut (*part).entry != &raw mut (*This).parts {
            list_remove(&raw mut (*part).entry);
            style_part_destroy(part);
            part = next as *mut style_part;
            next = ((*part).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(style_part, entry) as isize)) as *mut c_void;
        }

        free(This as *mut c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn style_GetBand(
    iface: *mut IDirectMusicStyle8,
    name: *mut WCHAR,
    band: *mut *mut IDirectMusicBand,
) -> HRESULT {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);
    let mut sband: *mut style_band = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("(%p, %s, %p)\n", This, debugstr_w(name), band);

    if name.is_null() {
        return E_POINTER;
    }

    sband = ((*This).bands.next as *mut u8).offset(
        -(core::mem::offset_of!(style_band, entry) as isize),
    ) as *mut style_band;
    while &raw mut (*sband).entry != &raw mut (*This).bands {
        let mut obj: *mut IDirectMusicObject = core::ptr::null_mut();
        hr = ((*(*(*sband).pBand).lpVtbl).QueryInterface)
            .unwrap_unchecked()(
            (*sband).pBand,
            &raw const IID_IDirectMusicObject,
            &raw mut obj as *mut *mut core::ffi::c_void,
        );
        if hr >= 0 {
            let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();

            if ((*(*obj).lpVtbl).GetDescriptor).unwrap_unchecked()(
                obj,
                &raw mut desc,
            ) == S_OK
            {
                if desc.dwValidData & DMUS_OBJ_NAME as DWORD != 0
                    && lstrcmpW(
                        name as LPCWSTR,
                        &raw mut desc.wszName as *mut WCHAR as LPCWSTR,
                    ) == 0
                {
                    ((*(*obj).lpVtbl).Release).unwrap_unchecked()(obj);
                    ((*(*(*sband).pBand).lpVtbl).AddRef).unwrap_unchecked()(
                        (*sband).pBand,
                    );
                    *band = (*sband).pBand;
                    return S_OK;
                }
            }

            ((*(*obj).lpVtbl).Release).unwrap_unchecked()(obj);
        }
        sband = ((*sband).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(style_band, entry) as isize),
        ) as *mut style_band;
    }

    return S_FALSE;
}

unsafe extern "system" fn style_EnumBand(
    iface: *mut IDirectMusicStyle8,
    dwIndex: DWORD,
    pwszName: *mut WCHAR,
) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    WINE_FIXME!("(%p, %ld, %p): stub\n", This, dwIndex, pwszName);
    return S_OK;
}
unsafe extern "system" fn style_GetDefaultBand(iface: *mut IDirectMusicStyle8, band: *mut *mut IDirectMusicBand) -> HRESULT {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);

    FIXME!("(%p, %p): stub\n", This, band);

    if band.is_null() {
        return E_POINTER;
    }

    *band = core::ptr::null_mut();

    return S_FALSE;
}
unsafe extern "system" fn style_EnumMotif(
    iface: *mut IDirectMusicStyle8,
    index: DWORD,
    name: *mut WCHAR,
) -> HRESULT {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);
    let mut pattern: *const style_pattern = core::ptr::null();
    let mut cursor: *const list;
    let mut i: u32 = 0;
    WINE_TRACE!("(%p, %lu, %p)\n", This, index, name);
    if name.is_null() {
        return E_POINTER;
    }
    cursor = (*This).patterns.next;
    while cursor != core::ptr::addr_of!((*This).patterns) as *const list {
        if i == index {
            pattern = (cursor as *mut u8)
                .sub(core::mem::offset_of!(style_pattern, entry))
                as *const style_pattern;
            break;
        } else {
            i = i.wrapping_add(1);
            cursor = (*cursor).next;
        }
    }
    if pattern.is_null() {
        return S_FALSE;
    }
    if (*pattern).desc.dwValidData & (DMUS_OBJ_NAME as DWORD) != 0 {
        lstrcpynW(
            name as LPWSTR,
            core::ptr::addr_of!((*pattern).desc.wszName) as LPCWSTR,
            (DMUS_MAX_NAME as i32),
        );
    } else {
        *name.offset(0 as isize) = 0;
    }
    WINE_TRACE!("returning name: %s\n", debugstr_w(name));
    return S_OK;
}

unsafe extern "system" fn style_GetMotif(iface: *mut IDirectMusicStyle8, pwszName: *mut WCHAR, ppSegment: *mut *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    FIXME!("(%p, %s, %p): stub\n", This, debugstr_w(pwszName), ppSegment);
    return S_FALSE;
}

unsafe extern "system" fn style_GetDefaultChordMap(
    iface: *mut IDirectMusicStyle8,
    ppChordMap: *mut *mut IDirectMusicChordMap,
) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    FIXME!("(%p, %p): stub\n", This, ppChordMap);
    return S_OK;
}

unsafe extern "system" fn style_EnumChordMap(
    iface: *mut IDirectMusicStyle8,
    dwIndex: DWORD,
    pwszName: *mut WCHAR,
) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    FIXME!("(%p, %ld, %p): stub\n", This, dwIndex, pwszName);
    return S_OK;
}

unsafe extern "system" fn style_GetChordMap(iface: *mut IDirectMusicStyle8, pwszName: *mut WCHAR, ppChordMap: *mut *mut IDirectMusicChordMap) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    FIXME!("(%p, %p, %p): stub\n", This, pwszName, ppChordMap);
    return S_OK;
}

unsafe extern "system" fn style_GetTimeSignature(
    iface: *mut IDirectMusicStyle8,
    pTimeSig: *mut DMUS_TIMESIGNATURE,
) -> HRESULT {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pTimeSig);
    return S_OK;
}

unsafe extern "system" fn style_GetEmbellishmentLength(
    mut iface: *mut IDirectMusicStyle8,
    mut dwType: DWORD,
    mut dwLevel: DWORD,
    mut pdwMin: *mut DWORD,
    mut pdwMax: *mut DWORD,
) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    WINE_FIXME!("(%p, %ld, %ld, %p, %p): stub\n", This, dwType, dwLevel, pdwMin, pdwMax);
    return S_OK;
}

unsafe extern "system" fn style_GetTempo(iface: *mut IDirectMusicStyle8, pTempo: *mut f64) -> HRESULT {
    let mut This: *mut style = impl_from_IDirectMusicStyle8(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pTempo);
    return S_OK;
}

unsafe extern "system" fn style_EnumPattern(iface: *mut IDirectMusicStyle8, dwIndex: DWORD, dwPatternType: DWORD, pwszName: *mut WCHAR) -> HRESULT {
    let This: *mut style = impl_from_IDirectMusicStyle8(iface);
    FIXME!("(%p, %ld, %ld, %p): stub\n", This, dwIndex, dwPatternType, pwszName);
    return S_OK;
}

unsafe extern "system" fn style_IDirectMusicObject_ParseDescriptor(
    iface: *mut IDirectMusicObject,
    stream: *mut IStream,
    desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if stream.is_null() || desc.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(riff));
    if hr != S_OK {
        return hr;
    }
    if riff.id != FOURCC_RIFF || riff.type_ != DMUS_FOURCC_STYLE_FORM {
        stream_skip_chunk(stream, core::ptr::addr_of_mut!(riff));
        return DMUS_E_CHUNKNOTFOUND;
    }

    hr = dmobj_parsedescriptor(
        stream,
        core::ptr::addr_of_mut!(riff),
        desc,
        DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_NAME_INAM | DMUS_OBJ_VERSION,
    );
    if hr < 0 {
        return hr;
    }

    (*desc).guidClass = CLSID_DirectMusicStyle;
    (*desc).dwValidData |= DMUS_OBJ_CLASS;

    dump_DMUS_OBJECTDESC(desc);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut style {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(style, dmobj.IPersistStream_iface)) as *mut style;
}

unsafe extern "C" fn load_band(pClonedStream: *mut IStream, ppBand: *mut *mut IDirectMusicBand) -> HRESULT {
    let mut hr: HRESULT = E_FAIL;
    let mut pPersistStream: *mut IPersistStream = core::ptr::null_mut();

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_DirectMusicBand),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IDirectMusicBand),
        ppBand as *mut LPVOID,
    );
    if hr < 0 {
        ERR!(": could not create object\n");
        return hr;
    }
    /* acquire PersistStream interface */
    hr = IDirectMusicBand_QueryInterface(
        *ppBand,
        core::ptr::addr_of!(IID_IPersistStream),
        core::ptr::addr_of_mut!(pPersistStream) as *mut LPVOID,
    );
    if hr < 0 {
        ERR!(": could not acquire IPersistStream\n");
        return hr;
    }
    /* load */
    hr = IPersistStream_Load(pPersistStream, pClonedStream);
    if hr < 0 {
        ERR!(": failed to load object\n");
        return hr;
    }

    /* release all loading-related stuff */
    IPersistStream_Release(pPersistStream);

    return S_OK;
}

unsafe extern "C" fn parse_pref_list(
    This: *mut style,
    stream: *mut IStream,
    parent: *mut chunk_entry,
    list: *mut list,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut part_ref: *mut style_part_ref = core::ptr::null_mut();
    let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if {
        hr = dmobj_parsedescriptor(stream, parent, core::ptr::addr_of_mut!(desc), DMUS_OBJ_NAME);
        hr < 0
    } || {
        hr = stream_reset_chunk_data(stream, parent);
        hr < 0
    } {
        return hr;
    }

    part_ref = calloc(1 as size_t, core::mem::size_of::<style_part_ref>() as size_t) as *mut style_part_ref;
    if part_ref.is_null() {
        return E_OUTOFMEMORY;
    }
    (*part_ref).desc = desc;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        let key = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if key == (DMUS_FOURCC_PARTREF_CHUNK as _) {
            hr = stream_chunk_get_data(
                stream,
                core::ptr::addr_of_mut!(chunk),
                core::ptr::addr_of_mut!((*part_ref).header) as *mut core::ffi::c_void,
                core::mem::size_of::<DMUS_IO_PARTREF>() as ULONG,
            );
        } else if key == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST) {
            /* already parsed by dmobj_parsedescriptor */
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

    if hr < 0 {
        free(part_ref as *mut core::ffi::c_void);
    } else {
        list_add_tail(list, core::ptr::addr_of_mut!((*part_ref).entry));
    }

    return S_OK;
}

unsafe extern "C" fn parse_part_list(This: *mut style, stream: *mut IStream, parent: *mut chunk_entry) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut part: *mut style_part = core::ptr::null_mut();
    let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = dmobj_parsedescriptor(stream, parent, core::ptr::addr_of_mut!(desc), DMUS_OBJ_NAME);
    if hr < 0 || {
        hr = stream_reset_chunk_data(stream, parent);
        hr < 0
    } {
        return hr;
    }

    part = calloc(1, core::mem::size_of::<style_part>()) as *mut style_part;
    if part.is_null() {
        return E_OUTOFMEMORY;
    }
    (*part).desc = desc;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        let key: u64 = ((chunk.type_ as u64) << 32) | (chunk.id as u64);
        match key {
            __c if __c == DMUS_FOURCC_PART_CHUNK as _ => {
                hr = stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*part).header) as *mut core::ffi::c_void,
                    core::mem::size_of::<DMUS_IO_STYLEPART>() as DWORD,
                );
            }
            _ if key == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST) as u64 => {
                /* already parsed by dmobj_parsedescriptor */
            }
            __c if __c == DMUS_FOURCC_NOTE_CHUNK as _ => {
                hr = stream_chunk_get_array(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*part).notes) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*part).notes_count),
                    core::mem::size_of::<DMUS_IO_STYLENOTE>() as DWORD,
                );
            }
            __c if __c == DMUS_FOURCC_CURVE_CHUNK as _ => {
                hr = stream_chunk_get_array(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*part).curves) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*part).curves_count),
                    core::mem::size_of::<DMUS_IO_STYLECURVE>() as DWORD,
                );
            }
            __c if __c == DMUS_FOURCC_MARKER_CHUNK as _ => {
                hr = stream_chunk_get_array(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*part).markers) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*part).markers_count),
                    core::mem::size_of::<DMUS_IO_STYLEMARKER>() as DWORD,
                );
            }
            __c if __c == DMUS_FOURCC_RESOLUTION_CHUNK as _ => {
                hr = stream_chunk_get_array(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*part).resolutions) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*part).resolutions_count),
                    core::mem::size_of::<DMUS_IO_STYLERESOLUTION>() as DWORD,
                );
            }
            __c if __c == DMUS_FOURCC_ANTICIPATION_CHUNK as _ => {
                hr = stream_chunk_get_array(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*part).anticipations) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*part).anticipations_count),
                    core::mem::size_of::<DMUS_IO_STYLE_ANTICIPATION>() as DWORD,
                );
            }
            _ => {
                FIXME!("Ignoring chunk %s %s\n", debugstr_fourcc(chunk.id), debugstr_fourcc(chunk.type_));
            }
        }

        if hr < 0 {
            break;
        }
    }

    if hr < 0 {
        style_part_destroy(part);
    } else {
        list_add_tail(core::ptr::addr_of_mut!((*This).parts), core::ptr::addr_of_mut!((*part).entry));
    }

    return hr;
}

unsafe extern "C" fn parse_pttn_list(This: *mut style, stream: *mut IStream, parent: *mut chunk_entry) -> HRESULT {
    const CASE_IGNORED_CHUNK: u64 = ((DMUS_FOURCC_UNFO_LIST as u64) << 32) | (FOURCC_LIST as u64);
    const CASE_PATTERN_CHUNK: u64 = DMUS_FOURCC_PATTERN_CHUNK as u64;
    const CASE_RHYTHM_CHUNK: u64 = DMUS_FOURCC_RHYTHM_CHUNK as u64;
    const CASE_SETTINGS_CHUNK: u64 = DMUS_FOURCC_MOTIFSETTINGS_CHUNK as u64;
    const CASE_BAND_CHUNK: u64 = ((DMUS_FOURCC_BAND_FORM as u64) << 32) | (FOURCC_RIFF as u64);
    const CASE_PARTREF_CHUNK: u64 = ((DMUS_FOURCC_PARTREF_LIST as u64) << 32) | (FOURCC_LIST as u64);

    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut pattern: *mut style_pattern = core::ptr::null_mut();
    let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = dmobj_parsedescriptor(stream, parent, core::ptr::addr_of_mut!(desc), DMUS_OBJ_NAME as DWORD);
    if hr < 0 {
        return hr;
    }
    hr = stream_reset_chunk_data(stream, parent);
    if hr < 0 {
        return hr;
    }

    pattern = calloc(1 as usize, core::mem::size_of::<style_pattern>()) as *mut style_pattern;
    if pattern.is_null() {
        return E_OUTOFMEMORY;
    }
    list_init(core::ptr::addr_of_mut!((*pattern).part_refs));
    (*pattern).desc = desc;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        'sw: {
            let key: u64 = ((chunk.type_ as u64) << 32) | (chunk.id as u64);
            match key {
                CASE_IGNORED_CHUNK => {
                    // already parsed by dmobj_parsedescriptor
                }
                CASE_PATTERN_CHUNK => {
                    hr = stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*pattern).pattern) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_PATTERN>() as ULONG,
                    );
                }
                CASE_RHYTHM_CHUNK => {
                    if (chunk.size as usize) > core::mem::size_of::<DWORD>() {
                        FIXME!("Unsupported rythm chunk size\n");
                    }
                    hr = stream_read(
                        stream,
                        core::ptr::addr_of_mut!((*pattern).dwRhythm) as *mut core::ffi::c_void,
                        core::mem::size_of::<DWORD>() as ULONG,
                    );
                }
                CASE_SETTINGS_CHUNK => {
                    hr = stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*pattern).settings) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_MOTIFSETTINGS>() as ULONG,
                    );
                }
                CASE_BAND_CHUNK => {
                    let mut persist: *mut IPersistStream = core::ptr::null_mut();

                    if !(*pattern).band.is_null() {
                        IDirectMusicBand_Release((*pattern).band);
                    }

                    hr = CoCreateInstance(
                        core::ptr::addr_of!(CLSID_DirectMusicBand),
                        core::ptr::null_mut(),
                        CLSCTX_INPROC_SERVER as DWORD,
                        core::ptr::addr_of!(IID_IDirectMusicBand),
                        core::ptr::addr_of_mut!((*pattern).band) as *mut LPVOID,
                    );
                    if hr < 0 {
                        break 'sw;
                    }

                    hr = IDirectMusicBand_QueryInterface(
                        (*pattern).band,
                        core::ptr::addr_of!(IID_IPersistStream),
                        core::ptr::addr_of_mut!(persist) as *mut *mut core::ffi::c_void,
                    );
                    if hr >= 0 {
                        hr = stream_reset_chunk_start(stream, core::ptr::addr_of_mut!(chunk));
                        if hr >= 0 {
                            hr = IPersistStream_Load(persist, stream);
                        }
                        IPersistStream_Release(persist);
                    }
                }
                CASE_PARTREF_CHUNK => {
                    hr = parse_pref_list(
                        This,
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*pattern).part_refs),
                    );
                }
                _ => {
                    FIXME!(
                        "Ignoring chunk %s %s\n",
                        debugstr_fourcc(chunk.id as ::core::ffi::c_uint),
                        debugstr_fourcc(chunk.type_ as ::core::ffi::c_uint)
                    );
                }
            }
        }

        if hr < 0 {
            break;
        }
    }

    if hr < 0 {
        style_pattern_destroy(pattern);
    } else {
        list_add_tail(
            core::ptr::addr_of_mut!((*This).patterns),
            core::ptr::addr_of_mut!((*pattern).entry),
        );
    }

    return hr;
}

unsafe extern "C" fn parse_style_form(This: *mut style, pChunk: *mut DMUS_PRIVATE_CHUNK, pStm: *mut IStream) -> HRESULT {
    let mut hr: HRESULT = E_FAIL;
    let mut Chunk: DMUS_PRIVATE_CHUNK = core::mem::zeroed();
    let mut StreamSize: DWORD;
    let mut StreamCount: DWORD;
    let mut ListSize: [DWORD; 3 as usize] = [0; 3 as usize];
    let mut ListCount: [DWORD; 3 as usize] = [0; 3 as usize];
    let mut liMove: LARGE_INTEGER = core::mem::zeroed();

    let mut pBand: *mut IDirectMusicBand = core::ptr::null_mut();

    if (*pChunk).fccID != DMUS_FOURCC_STYLE_FORM {
        WINE_ERR_!(__wine_dbch_dmfile, ": %s chunk should be a STYLE form\n", debugstr_fourcc((*pChunk).fccID));
        return E_FAIL;
    }

    StreamSize = (*pChunk).dwSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD);
    StreamCount = 0;

    loop {
        IStream_Read(
            pStm,
            core::ptr::addr_of_mut!(Chunk) as *mut core::ffi::c_void,
            (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as ULONG,
            core::ptr::null_mut(),
        );
        StreamCount = StreamCount
            .wrapping_add((core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as DWORD)
            .wrapping_add(Chunk.dwSize);
        WINE_TRACE_!(__wine_dbch_dmfile, ": %s chunk (size = %ld)", debugstr_fourcc(Chunk.fccID), Chunk.dwSize);

        hr = IDirectMusicUtils_IPersistStream_ParseDescGeneric(
            core::ptr::addr_of_mut!(Chunk),
            pStm,
            core::ptr::addr_of_mut!((*This).dmobj.desc),
        );
        if hr < 0 {
            return hr;
        }

        if hr == S_FALSE {
            match Chunk.fccID {
                DMUS_FOURCC_STYLE_CHUNK => {
                    WINE_TRACE_!(__wine_dbch_dmfile, ": Style chunk\n");
                    IStream_Read(
                        pStm,
                        core::ptr::addr_of_mut!((*This).style) as *mut core::ffi::c_void,
                        core::mem::size_of::<DMUS_IO_STYLE>() as ULONG,
                        core::ptr::null_mut(),
                    );
                    /** TODO dump DMUS_IO_TIMESIG style.timeSig */
                    WINE_TRACE_!(__wine_dbch_dmfile, " - dblTempo: %g\n", (*This).style.dblTempo);
                }
                FOURCC_RIFF => {
                    /**
                     * should be embedded Bands into style
                     */
                    IStream_Read(
                        pStm,
                        core::ptr::addr_of_mut!(Chunk.fccID) as *mut core::ffi::c_void,
                        core::mem::size_of::<FOURCC>() as ULONG,
                        core::ptr::null_mut(),
                    );
                    WINE_TRACE_!(__wine_dbch_dmfile, ": RIFF chunk of type %s", debugstr_fourcc(Chunk.fccID));
                    ListSize[0 as usize] =
                        Chunk.dwSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD);
                    ListCount[0 as usize] = 0;
                    match Chunk.fccID {
                        DMUS_FOURCC_BAND_FORM => {
                            let mut save: ULARGE_INTEGER = core::mem::zeroed();
                            let mut pNewBand: *mut style_band = core::ptr::null_mut();

                            WINE_TRACE_!(__wine_dbch_dmfile, ": BAND RIFF\n");

                            /* Can be application provided IStream without Clone method */
                            liMove.QuadPart = 0;
                            liMove.QuadPart = liMove.QuadPart.wrapping_sub(
                                (core::mem::size_of::<FOURCC>()
                                    + (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()))
                                    as LONGLONG,
                            );
                            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::addr_of_mut!(save));

                            hr = load_band(pStm, core::ptr::addr_of_mut!(pBand));
                            if hr < 0 {
                                ERR!(": could not load track\n");
                                return hr;
                            }

                            pNewBand = calloc(
                                1 as size_t,
                                core::mem::size_of::<style_band>() as size_t,
                            ) as *mut style_band;
                            if pNewBand.is_null() {
                                return E_OUTOFMEMORY;
                            }
                            (*pNewBand).pBand = pBand;
                            IDirectMusicBand_AddRef(pBand);
                            list_add_tail(
                                core::ptr::addr_of_mut!((*This).bands),
                                core::ptr::addr_of_mut!((*pNewBand).entry),
                            );

                            IDirectMusicTrack_Release((pBand).cast());
                            pBand = core::ptr::null_mut(); /* now we can release it as it's inserted */

                            /* now safely move the cursor */
                            liMove.QuadPart = save
                                .QuadPart
                                .wrapping_sub(liMove.QuadPart as ULONGLONG)
                                .wrapping_add(ListSize[0 as usize] as ULONGLONG)
                                as LONGLONG;
                            IStream_Seek(pStm, liMove, STREAM_SEEK_SET, core::ptr::null_mut());
                        }
                        _ => {
                            WINE_TRACE_!(__wine_dbch_dmfile, ": unknown chunk (irrelevant & skipping)\n");
                            liMove.QuadPart = ListSize[0 as usize] as LONGLONG;
                            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
                        }
                    }
                }
                FOURCC_LIST => {
                    IStream_Read(
                        pStm,
                        core::ptr::addr_of_mut!(Chunk.fccID) as *mut core::ffi::c_void,
                        core::mem::size_of::<FOURCC>() as ULONG,
                        core::ptr::null_mut(),
                    );
                    WINE_TRACE_!(__wine_dbch_dmfile, ": LIST chunk of type %s", debugstr_fourcc(Chunk.fccID));
                    ListSize[0 as usize] =
                        Chunk.dwSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD);
                    ListCount[0 as usize] = 0;
                    match Chunk.fccID {
                        DMUS_FOURCC_UNFO_LIST => {
                            WINE_TRACE_!(__wine_dbch_dmfile, ": UNFO list\n");
                            loop {
                                IStream_Read(
                                    pStm,
                                    core::ptr::addr_of_mut!(Chunk) as *mut core::ffi::c_void,
                                    (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as ULONG,
                                    core::ptr::null_mut(),
                                );
                                ListCount[0 as usize] = ListCount[0 as usize]
                                    .wrapping_add(
                                        (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as DWORD,
                                    )
                                    .wrapping_add(Chunk.dwSize);
                                WINE_TRACE_!(__wine_dbch_dmfile, ": %s chunk (size = %ld)", debugstr_fourcc(Chunk.fccID), Chunk.dwSize);

                                hr = IDirectMusicUtils_IPersistStream_ParseUNFOGeneric(
                                    core::ptr::addr_of_mut!(Chunk),
                                    pStm,
                                    core::ptr::addr_of_mut!((*This).dmobj.desc),
                                );
                                if hr < 0 {
                                    return hr;
                                }

                                if hr == S_FALSE {
                                    match Chunk.fccID {
                                        _ => {
                                            WINE_TRACE_!(__wine_dbch_dmfile, ": unknown chunk (irrelevant & skipping)\n");
                                            liMove.QuadPart = Chunk.dwSize as LONGLONG;
                                            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
                                        }
                                    }
                                }
                                WINE_TRACE_!(__wine_dbch_dmfile,
                                    ": ListCount[0] = %ld < ListSize[0] = %ld\n",
                                    ListCount[0 as usize],
                                    ListSize[0 as usize]
                                );
                                if !(ListCount[0 as usize] < ListSize[0 as usize]) {
                                    break;
                                }
                            }
                        }
                        DMUS_FOURCC_PART_LIST => {
                            let zero: LARGE_INTEGER = core::mem::zeroed();
                            let mut chunk: chunk_entry = chunk_entry {
                                id: FOURCC_LIST,
                                size: Chunk.dwSize,
                                type_: Chunk.fccID,
                                offset: core::mem::zeroed(),
                                parent: core::ptr::null::<chunk_entry>(),
                            };
                            WINE_TRACE_!(__wine_dbch_dmfile, ": PART list\n");
                            IStream_Seek(pStm, zero, STREAM_SEEK_CUR, core::ptr::addr_of_mut!(chunk.offset));
                            chunk.offset.QuadPart = chunk.offset.QuadPart.wrapping_sub(12 as ULONGLONG);
                            hr = parse_part_list(This, pStm, core::ptr::addr_of_mut!(chunk));
                            if hr < 0 {
                                return hr;
                            }
                        }
                        DMUS_FOURCC_PATTERN_LIST => {
                            let zero_0: LARGE_INTEGER = core::mem::zeroed();
                            let mut chunk_0: chunk_entry = chunk_entry {
                                id: FOURCC_LIST,
                                size: Chunk.dwSize,
                                type_: Chunk.fccID,
                                offset: core::mem::zeroed(),
                                parent: core::ptr::null::<chunk_entry>(),
                            };
                            WINE_TRACE_!(__wine_dbch_dmfile, ": PATTERN list\n");
                            IStream_Seek(pStm, zero_0, STREAM_SEEK_CUR, core::ptr::addr_of_mut!(chunk_0.offset));
                            chunk_0.offset.QuadPart = chunk_0.offset.QuadPart.wrapping_sub(12 as ULONGLONG);
                            hr = parse_pttn_list(This, pStm, core::ptr::addr_of_mut!(chunk_0));
                            if hr < 0 {
                                return hr;
                            }
                        }
                        _ => {
                            WINE_TRACE_!(__wine_dbch_dmfile, ": unknown (skipping)\n");
                            liMove.QuadPart = Chunk.dwSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD) as LONGLONG;
                            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
                        }
                    }
                }
                _ => {
                    WINE_TRACE_!(__wine_dbch_dmfile, ": unknown chunk (irrelevant & skipping)\n");
                    liMove.QuadPart = Chunk.dwSize as LONGLONG;
                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
                }
            }
        }
        WINE_TRACE_!(__wine_dbch_dmfile, ": StreamCount[0] = %ld < StreamSize[0] = %ld\n", StreamCount, StreamSize);
        if !(StreamCount < StreamSize) {
            break;
        }
    }

    return S_OK;
}

unsafe extern "system" fn IPersistStreamImpl_Load(
    iface: *mut IPersistStream,
    pStm: *mut IStream,
) -> HRESULT {
    let This: *mut style = impl_from_IPersistStream(iface);
    let mut Chunk: DMUS_PRIVATE_CHUNK = core::mem::zeroed();
    let mut liMove: LARGE_INTEGER = core::mem::zeroed(); /* used when skipping chunks */
    let mut hr: HRESULT = 0;

    IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(Chunk) as LPVOID,
        (core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as ULONG,
        core::ptr::null_mut(),
    );
    WINE_TRACE_!(__wine_dbch_dmfile, ": %s chunk (size = %ld)", debugstr_fourcc(Chunk.fccID), Chunk.dwSize);
    match Chunk.fccID {
        FOURCC_RIFF => {
            IStream_Read(
                pStm,
                core::ptr::addr_of_mut!(Chunk.fccID) as LPVOID,
                core::mem::size_of::<FOURCC>() as ULONG,
                core::ptr::null_mut(),
            );
            WINE_TRACE_!(__wine_dbch_dmfile, ": %s chunk (size = %ld)", debugstr_fourcc(Chunk.fccID), Chunk.dwSize);
            match Chunk.fccID {
                DMUS_FOURCC_STYLE_FORM => {
                    WINE_TRACE_!(__wine_dbch_dmfile, ": Style form\n");
                    hr = parse_style_form(This, core::ptr::addr_of_mut!(Chunk), pStm);
                    if hr < 0 {
                        return hr;
                    }
                }
                _ => {
                    WINE_TRACE_!(__wine_dbch_dmfile, ": unexpected chunk; loading failed)\n");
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
            WINE_TRACE_!(__wine_dbch_dmfile, ": reading finished\n");
        }
        _ => {
            WINE_TRACE_!(__wine_dbch_dmfile, ": unexpected chunk; loading failed)\n");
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
#[no_mangle]
pub unsafe extern "C" fn create_dmstyle(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut style = core::ptr::null_mut::<style>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    obj = calloc(1, core::mem::size_of::<style>()) as *mut style;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicStyle8_iface.lpVtbl = core::ptr::addr_of!(dmstyle8_vtbl) as *const IDirectMusicStyle8Vtbl;
    (*obj).ref_ = 1 as LONG;
    dmobject_init(
        core::ptr::addr_of_mut!((*obj).dmobj),
        core::ptr::addr_of!(CLSID_DirectMusicStyle),
        core::ptr::addr_of_mut!((*obj).IDirectMusicStyle8_iface) as *mut IUnknown,
    );
    (*obj).dmobj.IDirectMusicObject_iface.lpVtbl = core::ptr::addr_of!(dmobject_vtbl) as *const IDirectMusicObjectVtbl;
    (*obj).dmobj.IPersistStream_iface.lpVtbl = core::ptr::addr_of!(persiststream_vtbl);
    list_init(core::ptr::addr_of_mut!((*obj).parts));
    list_init(core::ptr::addr_of_mut!((*obj).bands));
    list_init(core::ptr::addr_of_mut!((*obj).patterns));

    hr = IDirectMusicStyle8_QueryInterface(core::ptr::addr_of_mut!((*obj).IDirectMusicStyle8_iface), lpcGUID, ppobj);
    IDirectMusicStyle8_Release(core::ptr::addr_of_mut!((*obj).IDirectMusicStyle8_iface));

    return hr;
}

// COM vtable tables — generated from style.c by vtbl_gen.py
/// style.c:333 `static const IDirectMusicStyle8Vtbl dmstyle8_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmstyle8_vtbl: IDirectMusicStyle8Vtbl = IDirectMusicStyle8Vtbl {
    QueryInterface: Some(style_QueryInterface),
    AddRef: Some(style_AddRef),
    Release: Some(style_Release),
    GetBand: Some(style_GetBand),
    EnumBand: Some(style_EnumBand),
    GetDefaultBand: Some(style_GetDefaultBand),
    EnumMotif: Some(style_EnumMotif),
    GetMotif: Some(style_GetMotif),
    GetDefaultChordMap: Some(style_GetDefaultChordMap),
    EnumChordMap: Some(style_EnumChordMap),
    GetChordMap: Some(style_GetChordMap),
    GetTimeSignature: Some(style_GetTimeSignature),
    GetEmbellishmentLength: Some(style_GetEmbellishmentLength),
    GetTempo: Some(style_GetTempo),
    EnumPattern: Some(style_EnumPattern),
};

/// style.c:382 `static const IDirectMusicObjectVtbl dmobject_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmobject_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(style_IDirectMusicObject_ParseDescriptor),
};

/// style.c:803 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
