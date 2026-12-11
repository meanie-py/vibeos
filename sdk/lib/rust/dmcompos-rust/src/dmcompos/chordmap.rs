use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmcompos) and WINE_DECLARE_DEBUG_CHANNEL(dmfile):
// function-like debug-channel macros, skipped.

#[repr(C)]
pub struct IDirectMusicChordMapImpl {
    pub IDirectMusicChordMap_iface: IDirectMusicChordMap,
    pub dmobj: dmobject,
    pub ref_: LONG,
}

unsafe extern "C" fn impl_from_IDirectMusicChordMap(iface: *mut IDirectMusicChordMap) -> *mut IDirectMusicChordMapImpl {
    return CONTAINING_RECORD!(iface, IDirectMusicChordMapImpl, IDirectMusicChordMap_iface);
}
unsafe extern "system" fn IDirectMusicChordMapImpl_QueryInterface(iface: *mut IDirectMusicChordMap, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectMusicChordMapImpl = impl_from_IDirectMusicChordMap(iface);

    // Diverges from the C, which stores through a NULL out-pointer.
    if ret_iface.is_null() {
        return E_POINTER;
    }
    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicChordMap)) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicObject)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid as *const GUID), ret_iface);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn IDirectMusicChordMapImpl_AddRef(iface: *mut IDirectMusicChordMap) -> ULONG {
    let mut This: *mut IDirectMusicChordMapImpl = impl_from_IDirectMusicChordMap(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}
unsafe extern "system" fn IDirectMusicChordMapImpl_Release(iface: *mut IDirectMusicChordMap) -> ULONG {
    let This: *mut IDirectMusicChordMapImpl = impl_from_IDirectMusicChordMap(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn IDirectMusicChordMapImpl_GetScale(
    mut iface: *mut IDirectMusicChordMap,
    mut pdwScale: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapImpl = impl_from_IDirectMusicChordMap(iface);
    WINE_FIXME!("(%p, %p): stub\n", This, pdwScale);
    return S_OK;
}

unsafe extern "system" fn chord_IDirectMusicObject_ParseDescriptor(
    iface: *mut IDirectMusicObject,
    stream: *mut IStream,
    desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT;

    TRACE!("(%p, %p, %p)\n", iface, stream, desc);

    if stream.is_null() || desc.is_null() {
        return E_POINTER;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(riff));
    if hr != S_OK {
        return hr;
    }
    if riff.id != FOURCC_RIFF || riff.type_ != DMUS_FOURCC_CHORDMAP_FORM {
        TRACE!("loading failed: unexpected %s\n", debugstr_chunk(core::ptr::addr_of_mut!(riff)));
        stream_skip_chunk(stream, core::ptr::addr_of_mut!(riff));
        return DMUS_E_CHUNKNOTFOUND;
    }

    hr = dmobj_parsedescriptor(
        stream,
        core::ptr::addr_of_mut!(riff),
        desc,
        DMUS_OBJ_OBJECT,
    );
    if hr < 0 {
        return hr;
    }

    (*desc).guidClass = CLSID_DirectMusicChordMap;
    (*desc).dwValidData |= DMUS_OBJ_CLASS;

    TRACE!("returning descriptor:\n");
    dump_DMUS_OBJECTDESC(desc);

    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut IDirectMusicChordMapImpl {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectMusicChordMapImpl, dmobj.IPersistStream_iface),
    ) as *mut IDirectMusicChordMapImpl;
}

/// Reads a chunk of `size` bytes into a descriptor field of `cap` bytes, skipping what does
/// not fit. Diverges from the C, which read `size` bytes straight into the field: a 32-byte
/// `guid` chunk overran guidObject into guidClass, a long name wszName into wszCategory, and a
/// big enough chunk ran off the end of the object.
unsafe fn read_field(stm: *mut IStream, dst: *mut core::ffi::c_void, cap: usize, size: DWORD) {
    let take = (size as usize).min(cap);
    IStream_Read(stm, dst, take as ULONG, core::ptr::null_mut());
    if (size as usize) > take {
        let mut rest: LARGE_INTEGER = core::mem::zeroed();
        rest.QuadPart = (size as usize - take) as LONGLONG;
        IStream_Seek(stm, rest, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
    }
}

unsafe extern "system" fn IPersistStreamImpl_Load(iface: *mut IPersistStream, pStm: *mut IStream) -> HRESULT {
    let mut This: *mut IDirectMusicChordMapImpl = impl_from_IPersistStream(iface);
    let mut chunkID: FOURCC = 0;
    let mut chunkSize: DWORD = 0;
    let mut StreamSize: DWORD = 0;
    let mut StreamCount: DWORD = 0;
    let mut ListSize: [DWORD; 3] = [0; 3];
    let mut ListCount: [DWORD; 3] = [0; 3];
    let mut liMove: LARGE_INTEGER = core::mem::zeroed(); /* used when skipping chunks */

    // Diverges from the C, which reads through a NULL stream.
    if pStm.is_null() {
        return E_POINTER;
    }
    IStream_Read(pStm, core::ptr::addr_of_mut!(chunkID) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
    IStream_Read(pStm, core::ptr::addr_of_mut!(chunkSize) as *mut core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, core::ptr::null_mut());
    WINE_TRACE_!(__wine_dbch_dmfile, b": %s chunk (size = %ld)\0".as_ptr() as *const i8, debugstr_fourcc(chunkID), chunkSize);
    match chunkID {
        FOURCC_RIFF => {
            IStream_Read(pStm, core::ptr::addr_of_mut!(chunkID) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
            WINE_TRACE_!(__wine_dbch_dmfile, b": RIFF chunk of type %s\0".as_ptr() as *const i8, debugstr_fourcc(chunkID));
            StreamSize = chunkSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD);
            StreamCount = 0 as DWORD;
            match chunkID {
                DMUS_FOURCC_CHORDMAP_FORM => {
                    WINE_TRACE_!(__wine_dbch_dmfile, b": chordmap form\n\0".as_ptr() as *const i8);
                    loop {
                        IStream_Read(pStm, core::ptr::addr_of_mut!(chunkID) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
                        IStream_Read(pStm, core::ptr::addr_of_mut!(chunkSize) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
                        StreamCount = StreamCount
                            .wrapping_add((core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as DWORD)
                            .wrapping_add(chunkSize);
                        WINE_TRACE_!(__wine_dbch_dmfile, b": %s chunk (size = %ld)\0".as_ptr() as *const i8, debugstr_fourcc(chunkID), chunkSize);
                        match chunkID {
                            DMUS_FOURCC_GUID_CHUNK => {
                                WINE_TRACE_!(__wine_dbch_dmfile, b": GUID chunk\n\0".as_ptr() as *const i8);
                                (*This).dmobj.desc.dwValidData |= DMUS_OBJ_OBJECT as DWORD;
                                read_field(pStm, core::ptr::addr_of_mut!((*This).dmobj.desc.guidObject) as *mut core::ffi::c_void, core::mem::size_of_val(&(*This).dmobj.desc.guidObject), chunkSize);
                            }
                            DMUS_FOURCC_VERSION_CHUNK => {
                                WINE_TRACE_!(__wine_dbch_dmfile, b": version chunk\n\0".as_ptr() as *const i8);
                                (*This).dmobj.desc.dwValidData |= DMUS_OBJ_VERSION as DWORD;
                                read_field(pStm, core::ptr::addr_of_mut!((*This).dmobj.desc.vVersion) as *mut core::ffi::c_void, core::mem::size_of_val(&(*This).dmobj.desc.vVersion), chunkSize);
                            }
                            DMUS_FOURCC_CATEGORY_CHUNK => {
                                WINE_TRACE_!(__wine_dbch_dmfile, b": category chunk\n\0".as_ptr() as *const i8);
                                (*This).dmobj.desc.dwValidData |= DMUS_OBJ_CATEGORY as DWORD;
                                read_field(pStm, core::ptr::addr_of_mut!((*This).dmobj.desc.wszCategory) as *mut core::ffi::c_void, core::mem::size_of_val(&(*This).dmobj.desc.wszCategory), chunkSize);
                            }
                            FOURCC_LIST => {
                                IStream_Read(pStm, core::ptr::addr_of_mut!(chunkID) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
                                WINE_TRACE_!(__wine_dbch_dmfile, b": LIST chunk of type %s\0".as_ptr() as *const i8, debugstr_fourcc(chunkID));
                                ListSize[0 as usize] = chunkSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD);
                                ListCount[0 as usize] = 0 as DWORD;
                                match chunkID {
                                    DMUS_FOURCC_UNFO_LIST => {
                                        WINE_TRACE_!(__wine_dbch_dmfile, b": UNFO list\n\0".as_ptr() as *const i8);
                                        loop {
                                            IStream_Read(pStm, core::ptr::addr_of_mut!(chunkID) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
                                            IStream_Read(pStm, core::ptr::addr_of_mut!(chunkSize) as *mut core::ffi::c_void, core::mem::size_of::<FOURCC>() as ULONG, core::ptr::null_mut());
                                            ListCount[0 as usize] = ListCount[0 as usize]
                                                .wrapping_add((core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as DWORD)
                                                .wrapping_add(chunkSize);
                                            WINE_TRACE_!(__wine_dbch_dmfile, b": %s chunk (size = %ld)\0".as_ptr() as *const i8, debugstr_fourcc(chunkID), chunkSize);
                                            match chunkID {
                                                // mmioFOURCC('I','N','A','M')
                                                1296125513 | DMUS_FOURCC_UNAM_CHUNK => {
                                                    WINE_TRACE_!(__wine_dbch_dmfile, b": name chunk\n\0".as_ptr() as *const i8);
                                                    (*This).dmobj.desc.dwValidData |= DMUS_OBJ_NAME as DWORD;
                                                    read_field(pStm, core::ptr::addr_of_mut!((*This).dmobj.desc.wszName) as *mut core::ffi::c_void, core::mem::size_of_val(&(*This).dmobj.desc.wszName), chunkSize);
                                                }
                                                // mmioFOURCC('I','A','R','T')
                                                1414676809 | DMUS_FOURCC_UART_CHUNK => {
                                                    WINE_TRACE_!(__wine_dbch_dmfile, b": artist chunk (ignored)\n\0".as_ptr() as *const i8);
                                                    liMove.QuadPart = chunkSize as LONGLONG;
                                                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                                                }
                                                // mmioFOURCC('I','C','O','P')
                                                1347371849 | DMUS_FOURCC_UCOP_CHUNK => {
                                                    WINE_TRACE_!(__wine_dbch_dmfile, b": copyright chunk (ignored)\n\0".as_ptr() as *const i8);
                                                    liMove.QuadPart = chunkSize as LONGLONG;
                                                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                                                }
                                                // mmioFOURCC('I','S','B','J')
                                                1245860681 | DMUS_FOURCC_USBJ_CHUNK => {
                                                    WINE_TRACE_!(__wine_dbch_dmfile, b": subject chunk (ignored)\n\0".as_ptr() as *const i8);
                                                    liMove.QuadPart = chunkSize as LONGLONG;
                                                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                                                }
                                                // mmioFOURCC('I','C','M','T')
                                                1414349641 | DMUS_FOURCC_UCMT_CHUNK => {
                                                    WINE_TRACE_!(__wine_dbch_dmfile, b": comment chunk (ignored)\n\0".as_ptr() as *const i8);
                                                    liMove.QuadPart = chunkSize as LONGLONG;
                                                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                                                }
                                                _ => {
                                                    WINE_TRACE_!(__wine_dbch_dmfile, b": unknown chunk (irrelevant & skipping)\n\0".as_ptr() as *const i8);
                                                    liMove.QuadPart = chunkSize as LONGLONG;
                                                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                                                }
                                            }
                                            WINE_TRACE_!(__wine_dbch_dmfile, b": ListCount[0] = %ld < ListSize[0] = %ld\n\0".as_ptr() as *const i8, ListCount[0 as usize], ListSize[0 as usize]);
                                            if !(ListCount[0 as usize] < ListSize[0 as usize]) {
                                                break;
                                            }
                                        }
                                    }
                                    _ => {
                                        WINE_TRACE_!(__wine_dbch_dmfile, b": unknown (skipping)\n\0".as_ptr() as *const i8);
                                        liMove.QuadPart = chunkSize.wrapping_sub(core::mem::size_of::<FOURCC>() as DWORD) as LONGLONG;
                                        IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                                    }
                                }
                            }
                            _ => {
                                WINE_TRACE_!(__wine_dbch_dmfile, b": unknown chunk (irrelevant & skipping)\n\0".as_ptr() as *const i8);
                                liMove.QuadPart = chunkSize as LONGLONG;
                                IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
                            }
                        }
                        WINE_TRACE_!(__wine_dbch_dmfile, b": StreamCount[0] = %ld < StreamSize[0] = %ld\n\0".as_ptr() as *const i8, StreamCount, StreamSize);
                        if !(StreamCount < StreamSize) {
                            break;
                        }
                    }
                }
                _ => {
                    WINE_TRACE_!(__wine_dbch_dmfile, b": unexpected chunk; loading failed)\n\0".as_ptr() as *const i8);
                    liMove.QuadPart = StreamSize as LONGLONG;
                    IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut()); /* skip the rest of the chunk */
                    return E_FAIL as HRESULT;
                }
            }
            WINE_TRACE_!(__wine_dbch_dmfile, b": reading finished\n\0".as_ptr() as *const i8);
        }
        _ => {
            WINE_TRACE_!(__wine_dbch_dmfile, b": unexpected chunk; loading failed)\n\0".as_ptr() as *const i8);
            liMove.QuadPart = chunkSize as LONGLONG;
            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut()); /* skip the rest of the chunk */
            return E_FAIL as HRESULT;
        }
    }

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmchordmap(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut IDirectMusicChordMapImpl = core::ptr::null_mut::<IDirectMusicChordMapImpl>();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = core::ptr::null_mut();
    obj = calloc(1 as size_t, core::mem::size_of::<IDirectMusicChordMapImpl>() as size_t) as *mut IDirectMusicChordMapImpl;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicChordMap_iface.lpVtbl = &raw const dmchordmap_vtbl as *const IDirectMusicChordMapVtbl;
    (*obj).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*obj).dmobj,
        &raw const CLSID_DirectMusicChordMap,
        &raw mut (*obj).IDirectMusicChordMap_iface as *mut IUnknown,
    );
    (*obj).dmobj.IDirectMusicObject_iface.lpVtbl = &raw const dmobject_vtbl as *const IDirectMusicObjectVtbl;
    (*obj).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl;

    hr = IDirectMusicChordMap_QueryInterface(&raw mut (*obj).IDirectMusicChordMap_iface, lpcGUID, ppobj);
    IDirectMusicChordMap_Release(&raw mut (*obj).IDirectMusicChordMap_iface);

    return hr;
}

// COM vtable tables — generated from chordmap.c by vtbl_gen.py
/// chordmap.c:95 `static const IDirectMusicChordMapVtbl dmchordmap_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmchordmap_vtbl: IDirectMusicChordMapVtbl = IDirectMusicChordMapVtbl {
    QueryInterface: Some(IDirectMusicChordMapImpl_QueryInterface),
    AddRef: Some(IDirectMusicChordMapImpl_AddRef),
    Release: Some(IDirectMusicChordMapImpl_Release),
    GetScale: Some(IDirectMusicChordMapImpl_GetScale),
};

/// chordmap.c:135 `static const IDirectMusicObjectVtbl dmobject_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmobject_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(chord_IDirectMusicObject_ParseDescriptor),
};

/// chordmap.c:297 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
