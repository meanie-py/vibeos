use crate::dmusic::dmobject::debugstr_dmguid;
use crate::dmusic::dmobject::dmobj_IDirectMusicObject_AddRef;
use crate::dmusic::dmobject::dmobj_IDirectMusicObject_GetDescriptor;
use crate::dmusic::dmobject::dmobj_IDirectMusicObject_QueryInterface;
use crate::dmusic::dmobject::dmobj_IDirectMusicObject_Release;
use crate::dmusic::dmobject::dmobj_IDirectMusicObject_SetDescriptor;
use crate::dmusic::dmobject::dmobj_IPersistStream_AddRef;
use crate::dmusic::dmobject::dmobj_IPersistStream_GetClassID;
use crate::dmusic::dmobject::dmobj_IPersistStream_QueryInterface;
use crate::dmusic::dmobject::dmobj_IPersistStream_Release;
use crate::dmusic::dmobject::dmobj_parsedescriptor;
use crate::dmusic::dmobject::dmobject_init;
use crate::dmusic::download::download;
use crate::dmusic::dmobject::dump_DMUS_OBJECTDESC;
use crate::dmusic::dmobject::stream_chunk_get_data;
use crate::dmusic::dmobject::stream_next_chunk;
use crate::dmusic::dmobject::stream_read;
use crate::dmusic::dmobject::stream_skip_chunk;
use crate::dmusic::dmobject::unimpl_IPersistStream_GetSizeMax;
use crate::dmusic::dmobject::unimpl_IPersistStream_IsDirty;
use crate::dmusic::dmobject::unimpl_IPersistStream_Save;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[repr(C)]
pub struct sample {
    pub head: WSMPL,
    pub loops: [WLOOP; 0],
}
pub type Psample = *mut sample;

const _: () = assert!(core::mem::size_of::<sample>() == core::mem::offset_of!(sample, loops));

#[repr(C)]
pub struct wave {
    pub IUnknown_iface: IUnknown,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub sample: *mut sample,
    pub format: *mut WAVEFORMATEX,
    pub data_size: UINT,
    pub data: *mut IStream,
}

unsafe extern "C" fn impl_from_IUnknown(mut iface: *mut IUnknown) -> *mut wave {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(wave, IUnknown_iface)) as *mut wave;
}

unsafe extern "system" fn wave_QueryInterface(iface: *mut IUnknown, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut wave = impl_from_IUnknown(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).IUnknown_iface) as *mut core::ffi::c_void;
        IUnknown_AddRef(core::ptr::addr_of_mut!((*This).IUnknown_iface));
        return S_OK;
    }

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicObject)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface) as *mut core::ffi::c_void;
        IDirectMusicObject_AddRef(core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface));
        return S_OK;
    }

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface) as *mut core::ffi::c_void;
        IDirectMusicObject_AddRef((core::ptr::addr_of_mut!((*This).dmobj.IPersistStream_iface)).cast());
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid as *const GUID), ret_iface);
    *ret_iface = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn wave_AddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut wave = impl_from_IUnknown(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);
    return ref_ as ULONG;
}

unsafe extern "system" fn wave_Release(iface: *mut IUnknown) -> ULONG {
    let This: *mut wave = impl_from_IUnknown(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        free((*This).format as *mut core::ffi::c_void);
        if !(*This).data.is_null() {
            IStream_Release((*This).data);
        }
        free((*This).sample as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "C" fn parse_wsmp_chunk(
    This: *mut wave,
    stream: *mut IStream,
    chunk: *mut chunk_entry,
) -> HRESULT {
    let mut sample: *mut sample = core::ptr::null_mut();
    let mut wsmpl: WSMPL = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut size: UINT = 0;

    if ((*chunk).size as usize) < core::mem::size_of::<WSMPL>() {
        return E_INVALIDARG;
    }
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!(wsmpl) as *mut core::ffi::c_void,
        core::mem::size_of::<WSMPL>() as ULONG,
    );
    if hr < 0 {
        return hr;
    }
    if (*chunk).size as usize
        != (wsmpl.cbSize as usize).wrapping_add(
            core::mem::size_of::<WLOOP>().wrapping_mul(wsmpl.cSampleLoops as usize),
        )
    {
        return E_INVALIDARG;
    }
    if wsmpl.cbSize as usize != core::mem::size_of::<WSMPL>() {
        return E_INVALIDARG;
    }
    if wsmpl.cSampleLoops > 1 {
        FIXME!("Not implemented: found more than one wave loop\n");
    }

    size = (core::mem::offset_of!(sample, loops)
        + (wsmpl.cSampleLoops as usize).wrapping_mul(core::mem::size_of::<WLOOP>()))
        as UINT;
    sample = malloc(size as usize) as *mut sample;
    if sample.is_null() {
        return E_OUTOFMEMORY;
    }
    (*sample).head = wsmpl;

    size = core::mem::size_of::<WLOOP>().wrapping_mul(wsmpl.cSampleLoops as usize) as UINT;
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!((*sample).loops) as *mut core::ffi::c_void,
        size as ULONG,
    );
    if hr < 0 {
        free(sample as *mut core::ffi::c_void);
    } else {
        (*This).sample = sample;
    }

    return hr;
}

unsafe extern "C" fn parse_wave_chunk(
    This: *mut wave,
    stream: *mut IStream,
    parent: *mut chunk_entry,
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
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        let key: UINT64 = MAKE_IDTYPE!(chunk.id, chunk.type_) as UINT64;
        match key {
            544501094 => {
                // mmioFOURCC('f','m','t',' ')
                (*This).format = malloc(chunk.size as size_t) as *mut WAVEFORMATEX;
                if (*This).format.is_null() {
                    return E_OUTOFMEMORY;
                }
                hr = stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    (*This).format as *mut ::core::ffi::c_void,
                    chunk.size as ULONG,
                );
            }
            1635017060 => {
                // mmioFOURCC('d','a','t','a')
                if !(*This).data.is_null() {
                    IStream_Release((*This).data);
                }
                hr = IStream_Clone(stream, core::ptr::addr_of_mut!((*This).data));
                if hr >= 0 {
                    (*This).data_size = chunk.size as UINT;
                }
            }
            __c if __c == FOURCC_WSMP as _ => {
                hr = parse_wsmp_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
            }
            1970692471 | 1819307379 => {
                // mmioFOURCC('w','a','v','u'), mmioFOURCC('s','m','p','l')
            }
            k if k == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_INFO_LIST) as UINT64 => {
                // MAKE_IDTYPE(FACT_0004, FACT_0005)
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

    if !(*This).format.is_null() && !(*This).data.is_null() {
        return S_OK;
    }
    return hr;
}

unsafe extern "C" fn impl_from_IDirectMusicObject(iface: *mut IDirectMusicObject) -> *mut wave {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(wave, dmobj.IDirectMusicObject_iface),
    ) as *mut wave;
}

unsafe extern "system" fn wave_object_ParseDescriptor(
    iface: *mut IDirectMusicObject,
    stream: *mut IStream,
    desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    TRACE!("(%p, %p, %p)\n", iface, stream, desc);

    if stream.is_null() || desc.is_null() {
        return E_POINTER;
    }

    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr == S_OK {
        let idtype = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if idtype == MAKE_IDTYPE!(FOURCC_RIFF, mmioFOURCC!('W', 'A', 'V', 'E')) {
            hr = dmobj_parsedescriptor(
                stream,
                core::ptr::addr_of_mut!(chunk),
                desc,
                DMUS_OBJ_NAME_INFO | DMUS_OBJ_OBJECT | DMUS_OBJ_VERSION,
            );
        } else {
            WARN!(
                "Invalid wave chunk %s %s\n",
                debugstr_fourcc(chunk.id),
                debugstr_fourcc(chunk.type_)
            );
            hr = DMUS_E_CHUNKNOTFOUND;
        }
    }

    if hr < 0 {
        return hr;
    }

    TRACE!("returning descriptor:\n");
    dump_DMUS_OBJECTDESC(desc);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistStream(mut iface: *mut IPersistStream) -> *mut wave {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(wave, dmobj.IPersistStream_iface)) as *mut wave;
}

unsafe extern "system" fn wave_persist_stream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut wave = impl_from_IPersistStream(iface);
    let mut chunk: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    TRACE!("(%p, %p)\n", This, stream);
    if stream.is_null() {
        return E_POINTER;
    }
    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr == S_OK {
        let key = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if key == MAKE_IDTYPE!(FOURCC_RIFF, mmioFOURCC!('W', 'A', 'V', 'E')) {
            hr = parse_wave_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            WARN!(
                "Invalid wave chunk %s %s\n",
                debugstr_fourcc(chunk.id),
                debugstr_fourcc(chunk.type_)
            );
            hr = DMUS_E_UNSUPPORTED_STREAM;
        }
    }
    stream_skip_chunk(stream, core::ptr::addr_of_mut!(chunk));
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn wave_create(ret_iface: *mut *mut IDirectMusicObject) -> HRESULT {
    let mut obj: *mut wave = core::ptr::null_mut();
    obj = calloc((1 as size_t) as _, (core::mem::size_of::<wave>() as size_t) as _) as *mut wave;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IUnknown_iface.lpVtbl = &raw const unknown_vtbl;
    (*obj).ref_ = 1 as LONG;
    dmobject_init(
        &raw mut (*obj).dmobj,
        &raw const CLSID_DirectSoundWave,
        &raw mut (*obj).IUnknown_iface,
    );
    (*obj).dmobj.IDirectMusicObject_iface.lpVtbl =
        &raw const wave_object_vtbl as *const IDirectMusicObjectVtbl;
    (*obj).dmobj.IPersistStream_iface.lpVtbl = &raw const wave_persist_stream_vtbl;

    *ret_iface = &raw mut (*obj).dmobj.IDirectMusicObject_iface;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wave_create_from_chunk(stream: *mut IStream, parent: *mut chunk_entry, ret_iface: *mut *mut IDirectMusicObject) -> HRESULT {
    let mut This: *mut wave = core::ptr::null_mut();
    let mut iface: *mut IDirectMusicObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = wave_create(core::ptr::addr_of_mut!(iface));
    if hr < 0 {
        return hr;
    }
    This = impl_from_IDirectMusicObject(iface);

    hr = parse_wave_chunk(This, stream, parent);
    if hr < 0 {
        IDirectMusicObject_Release(iface);
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    if TRACE_ON!(__wine_dbch_dmusic) != 0 {
        let mut i: UINT = 0;

        if !(*This).format.is_null() {
            TRACE!(b"    - wFormatTag: %u\n\0" as *const u8 as *const i8, (*(*This).format).wFormatTag as i32);
            TRACE!(b"    - nChannels: %u\n\0" as *const u8 as *const i8, (*(*This).format).nChannels as i32);
            TRACE!(b"    - nSamplesPerSec: %lu\n\0" as *const u8 as *const i8, (*(*This).format).nSamplesPerSec);
            TRACE!(b"    - nAvgBytesPerSec: %lu\n\0" as *const u8 as *const i8, (*(*This).format).nAvgBytesPerSec);
            TRACE!(b"    - nBlockAlign: %u\n\0" as *const u8 as *const i8, (*(*This).format).nBlockAlign as i32);
            TRACE!(b"    - wBitsPerSample: %u\n\0" as *const u8 as *const i8, (*(*This).format).wBitsPerSample as i32);
            TRACE!(b"    - cbSize: %u\n\0" as *const u8 as *const i8, (*(*This).format).cbSize as i32);
        }

        if !(*This).sample.is_null() {
            TRACE!(
                b" - sample: {size: %lu, unity_note: %u, fine_tune: %d, attenuation: %ld, options: %#lx, loops: %lu}\n\0" as *const u8 as *const i8,
                (*(*This).sample).head.cbSize,
                (*(*This).sample).head.usUnityNote as i32,
                (*(*This).sample).head.sFineTune as i32,
                (*(*This).sample).head.lAttenuation,
                (*(*This).sample).head.fulOptions,
                (*(*This).sample).head.cSampleLoops,
            );
            i = 0;
            while i < (*(*This).sample).head.cSampleLoops {
                TRACE!(
                    b" - loops[%u]: {size: %lu, type: %lu, start: %lu, length: %lu}\n\0" as *const u8 as *const i8,
                    i,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP).offset(i as isize)).cbSize,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP).offset(i as isize)).ulType,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP).offset(i as isize)).ulStart,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP).offset(i as isize)).ulLength,
                );
                i = i.wrapping_add(1);
            }
        }
    }

    *ret_iface = iface;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wave_create_from_soundfont(
    soundfont: *mut soundfont,
    index: UINT,
    ret_iface: *mut *mut IDirectMusicObject,
) -> HRESULT {
    let sf_sample: *mut sf_sample = (*soundfont).shdr.offset(index as isize);
    let mut sample: *mut sample = core::ptr::null_mut();
    let mut format: *mut WAVEFORMATEX = core::ptr::null_mut();
    let mut hr: HRESULT = E_OUTOFMEMORY;
    let mut data_size: DWORD;
    let mut offset: DWORD;
    let mut This: *mut wave;
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut iface: *mut IDirectMusicObject = core::ptr::null_mut();
    let zero: LARGE_INTEGER = LARGE_INTEGER {
        QuadPart: 0 as i64,
    };

    if (*sf_sample).sample_link != 0 {
        FIXME!("Stereo sample not supported\n");
    }

    format = calloc(
        1,
        (core::mem::size_of::<WAVEFORMATEX>()) as _,
    ) as *mut WAVEFORMATEX;
    'failed: {
        if format.is_null() {
            break 'failed;
        }
        (*format).wFormatTag = (WAVE_FORMAT_PCM as u16);
        (*format).nChannels = 1;
        (*format).wBitsPerSample = 16;
        (*format).nSamplesPerSec = (*sf_sample).sample_rate;
        (*format).nBlockAlign = (((*format).wBitsPerSample as i32
            * (*format).nChannels as i32)
            / 8) as WORD;
        (*format).nAvgBytesPerSec =
            ((*format).nBlockAlign as DWORD).wrapping_mul((*format).nSamplesPerSec);

        sample = calloc(
            1,
            (core::mem::offset_of!(sample, loops)
                + 1 * core::mem::size_of::<WLOOP>()) as _,
        ) as *mut sample;
        if sample.is_null() {
            break 'failed;
        }
        (*sample).head.cbSize = core::mem::size_of::<WSMPL>() as ULONG;
        (*sample).head.cSampleLoops = 1;
        (*(core::ptr::addr_of_mut!((*sample).loops) as *mut WLOOP)
            .offset(0 as isize))
        .ulStart = (*sf_sample).start_loop.wrapping_sub((*sf_sample).start) as ULONG;
        (*(core::ptr::addr_of_mut!((*sample).loops) as *mut WLOOP)
            .offset(0 as isize))
        .ulLength = (*sf_sample).end_loop.wrapping_sub((*sf_sample).start_loop) as ULONG;

        data_size = (*sf_sample).end.wrapping_sub((*sf_sample).start);
        hr = CreateStreamOnHGlobal(
            core::ptr::null_mut(),
            TRUE as BOOL,
            core::ptr::addr_of_mut!(stream),
        );
        if hr < 0 {
            break 'failed;
        }
        offset = (*sf_sample)
            .start
            .wrapping_mul((*format).nBlockAlign as DWORD)
            .wrapping_div((*format).nChannels as DWORD);
        hr = IStream_Write(
            stream,
            (*soundfont).sdta.offset(offset as isize) as *const core::ffi::c_void,
            data_size as ULONG,
            core::ptr::addr_of_mut!(data_size),
        );
        if hr < 0 {
            break 'failed;
        }
        hr = IStream_Seek(
            stream,
            zero,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'failed;
        }

        hr = wave_create(core::ptr::addr_of_mut!(iface));
        if hr < 0 {
            break 'failed;
        }

        This = impl_from_IDirectMusicObject(iface);
        (*This).format = format;
        (*This).sample = sample;
        (*This).data_size = data_size as UINT;
        (*This).data = stream;

        if ((TRACE_ON!(__wine_dbch_dmusic)) != 0) {
            let mut i: UINT;

            if !(*This).format.is_null() {
            }

            i = 0;
            while i < (*(*This).sample).head.cSampleLoops {
                TRACE!(
                    " - loops[%u]: {size: %lu, type: %lu, start: %lu, length: %lu}\n",
                    i,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP)
                        .offset(i as isize))
                    .cbSize,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP)
                        .offset(i as isize))
                    .ulType,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP)
                        .offset(i as isize))
                    .ulStart,
                    (*(core::ptr::addr_of_mut!((*(*This).sample).loops) as *mut WLOOP)
                        .offset(i as isize))
                    .ulLength,
                );
                i = i.wrapping_add(1);
            }
        }

        *ret_iface = iface;
        return S_OK;
    }

    // failed:
    if !stream.is_null() {
        IStream_Release(stream);
    }
    free(sample as *mut core::ffi::c_void);
    free(format as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn wave_read_data(This: *mut wave, data: *mut core::ffi::c_void, data_size: *mut DWORD) -> HRESULT {
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = IStream_Clone((*This).data, core::ptr::addr_of_mut!(stream));
    if hr >= 0 {
        hr = IStream_Read(stream, data, (*This).data_size, data_size);
        IStream_Release(stream);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn wave_download_to_port(
    iface: *mut IDirectMusicObject,
    port: *mut IDirectMusicPortDownload,
    id: *mut DWORD,
) -> HRESULT {
    #[repr(C)]
    struct download_buffer {
        info: DMUS_DOWNLOADINFO,
        offsets: [ULONG; 2],
        wave: DMUS_WAVE,
        data: DMUS_WAVEDATA,
    }

    let mut buffer: *mut download_buffer = core::ptr::null_mut();
    let This: *mut wave = impl_from_IDirectMusicObject(iface);
    let mut size: DWORD = (core::mem::offset_of!(download_buffer, data)
        + core::mem::offset_of!(DMUS_WAVEDATA, byData)
        + (*This).data_size as usize) as DWORD;
    let mut download: *mut IDirectMusicDownload = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IDirectMusicPortDownload_AllocateBuffer(port, size, core::ptr::addr_of_mut!(download));
    if hr < 0 {
        return hr;
    }

    if {
        hr = IDirectMusicDownload_GetBuffer(
            download,
            core::ptr::addr_of_mut!(buffer) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        );
        hr >= 0
    } && {
        hr = IDirectMusicPortDownload_GetDLId(
            port,
            core::ptr::addr_of_mut!((*buffer).info.dwDLId),
            1,
        );
        hr >= 0
    } {
        (*buffer).info.dwDLType = DMUS_DOWNLOADINFO_WAVE;
        (*buffer).info.dwNumOffsetTableEntries = 2;
        (*buffer).info.cbSize = size;

        (*buffer).offsets[0] = core::mem::offset_of!(download_buffer, wave) as ULONG;
        (*buffer).offsets[1] = core::mem::offset_of!(download_buffer, data) as ULONG;

        (*buffer).wave.WaveformatEx = *(*This).format;
        (*buffer).wave.ulWaveDataIdx = 1;
        (*buffer).wave.ulCopyrightIdx = 0;
        (*buffer).wave.ulFirstExtCkIdx = 0;

        if {
            hr = wave_read_data(
                This,
                core::ptr::addr_of_mut!((*buffer).data.byData) as *mut BYTE as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!((*buffer).data.cbSize),
            );
            hr < 0
        } {
            WARN!("Failed to read wave data from stream, hr %#lx\n", hr);
        } else if {
            hr = IDirectMusicPortDownload_Download(port, download);
            hr < 0
        } {
            WARN!("Failed to download wave to port, hr %#lx\n", hr);
        } else {
            *id = (*buffer).info.dwDLId;
        }
    }

    IDirectMusicDownload_Release(download);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn wave_download_to_dsound(iface: *mut IDirectMusicObject, dsound: *mut IDirectSound, ret_iface: *mut *mut IDirectSoundBuffer) -> HRESULT {
    let This: *mut wave = impl_from_IDirectMusicObject(iface);
    let mut desc: DSBUFFERDESC = core::mem::zeroed();
    desc.dwSize = core::mem::size_of::<DSBUFFERDESC>() as DWORD;
    desc.dwBufferBytes = (*This).data_size as DWORD;
    desc.lpwfxFormat = (*This).format as LPWAVEFORMATEX;
    let mut buffer: *mut IDirectSoundBuffer = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    hr = IDirectSound_CreateSoundBuffer(dsound, core::ptr::addr_of_mut!(desc) as LPCDSBUFFERDESC, core::ptr::addr_of_mut!(buffer), core::ptr::null_mut());
    if hr < 0 {
        WARN!("Failed to create direct sound buffer, hr %#lx\n", hr);
        return hr;
    }

    hr = IDirectSoundBuffer_Lock(buffer, 0, (*This).data_size as DWORD, core::ptr::addr_of_mut!(data), core::ptr::addr_of_mut!(size), core::ptr::null_mut(), 0 as *mut DWORD, 0);
    if hr >= 0 {
        hr = wave_read_data(This, data, core::ptr::addr_of_mut!(size));
        if hr < 0 {
            WARN!("Failed to read wave data from stream, hr %#lx\n", hr);
        }
        hr = IDirectSoundBuffer_Unlock(buffer, data as LPVOID, size, core::ptr::null_mut(), 0);
    }

    if hr < 0 {
        WARN!("Failed to download wave to dsound, hr %#lx\n", hr);
        IDirectSoundBuffer_Release(buffer);
        return hr;
    }

    *ret_iface = buffer;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wave_get_duration(iface: *mut IDirectMusicObject, duration: *mut REFERENCE_TIME) -> HRESULT {
    let This: *mut wave = impl_from_IDirectMusicObject(iface);
    *duration = (*This).data_size as REFERENCE_TIME * 10000000 as REFERENCE_TIME / (*(*This).format).nAvgBytesPerSec as REFERENCE_TIME;
    return S_OK;
}

// COM vtable tables — generated from wave.c by vtbl_gen.py
/// wave.c:111 `static const IUnknownVtbl unknown_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static unknown_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(wave_QueryInterface),
    AddRef: Some(wave_AddRef),
    Release: Some(wave_Release),
};

/// wave.c:221 `static const IDirectMusicObjectVtbl wave_object_vtbl`  (slot order: rust:types_amd64.rs)
pub static wave_object_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(wave_object_ParseDescriptor),
};

/// wave.c:265 `static const IPersistStreamVtbl wave_persist_stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static wave_persist_stream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(wave_persist_stream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
