use crate::dmusic::dmusic_main::MIDILOCALE2Patch;
use crate::dmusic::dmusic_main::Patch2MIDILOCALE;
use crate::dmusic::collection::collection_get_wave;
use crate::dmusic::collection::collection_internal_addref;
use crate::dmusic::collection::collection_internal_release;
use crate::dmusic::dmobject::debugstr_dmguid;
use crate::dmusic::dmobject::dmobj_parsedescriptor;
use crate::dmusic::download::download;
use crate::dmusic::dmobject::stream_chunk_get_data;
use crate::dmusic::dmobject::stream_next_chunk;
use crate::dmusic::dmobject::stream_read;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut IID_IDirectMusicInstrumentPRIVATE: GUID = _GUID {
    Data1: 0xbcb20080 as ::core::ffi::c_uint,
    Data2: 0xa40c as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut SF_DEFAULT_GENERATORS: sf_generators = sf_generators {
    amount: [
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: 13500 as ::core::ffi::c_int as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(12000 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range {
                low: 0 as BYTE,
                high: 127 as BYTE,
            },
        },
        sf_amount {
            range: sf_range {
                low: 0 as BYTE,
                high: 127 as BYTE,
            },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(1 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            value: -(1 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: 100 as ::core::ffi::c_int as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
        sf_amount {
            value: -(1 as ::core::ffi::c_int) as WORD,
        },
        sf_amount {
            range: sf_range { low: 0, high: 0 },
        },
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(dmusic) is a debug-channel macro invocation, not a declaration; omitted.

pub const CONN_SRC_CC2: u32 = 0x0082;

pub const CONN_SRC_RPN0: u32 = 0x0100;

pub const CONN_TRN_BIPOLAR: u32 = 1 << 4;

pub const CONN_TRN_INVERT: u32 = 1 << 5;

// CONN_TRANSFORM(src, ctrl, dst) is a function-like macro; the functions inline it.

// SF_GEN_END_OPER comes from the SoundFont headers (value 60).

#[repr(C)]
pub struct articulation {
    pub entry: list,
    pub list: CONNECTIONLIST,
    pub connections: [CONNECTION; 0],
}
pub type PARTICULATION = *mut articulation;

const _: () = assert!(
    core::mem::size_of::<articulation>() == core::mem::offset_of!(articulation, connections)
);

#[repr(C)]
pub struct region {
    pub entry: list,
    pub articulations: list,
    pub header: RGNHEADER,
    pub wave_link: WAVELINK,
    pub wave_sample: WSMPL,
    pub wave_loop: WLOOP,
    pub loop_present: BOOL,
}
pub type PREGION = *mut region;

#[repr(C)]
pub struct instrument {
    pub IDirectMusicInstrument_iface: IDirectMusicInstrument,
    pub IDirectMusicDownloadedInstrument_iface: IDirectMusicDownloadedInstrument,
    pub ref_: LONG,

    pub header: INSTHEADER,
    pub download: *mut IDirectMusicDownload,
    pub collection: *mut collection,
    pub articulations: list,
    pub regions: list,
}
pub type PINSTRUMENT = *mut instrument;

// static const IDirectMusicInstrumentVtbl instrument_vtbl = {...};
// static const IDirectMusicDownloadedInstrumentVtbl downloaded_instrument_vtbl = {...};
// Skipped: COM vtable tables are generated by vtbl_gen.py.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct sf_generators {
    pub amount: [sf_amount; (SF_GEN_END_OPER as _)],
}
pub type Psf_generators = *mut sf_generators;

// SF_DEFAULT_GENERATORS: defined by c2rust's file-scope data; not emitted here.

#[repr(C)]
pub struct download_buffer {
    pub info: DMUS_DOWNLOADINFO,
    pub offsets: [ULONG; 0],
}
pub type Pdownload_buffer = *mut download_buffer;

const _: () = assert!(
    core::mem::size_of::<download_buffer>() == core::mem::offset_of!(download_buffer, offsets)
);

unsafe extern "C" fn region_destroy(region: *mut region) {
    let mut articulation: *mut articulation = core::ptr::null_mut();
    let mut next: *mut articulation = core::ptr::null_mut();
    articulation = ((*region).articulations.next as *mut u8)
        .offset(-(core::mem::offset_of!(articulation, entry) as isize)) as *mut articulation;
    next = ((*articulation).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(articulation, entry) as isize)) as *mut articulation;
    while core::ptr::addr_of_mut!((*articulation).entry)
        != core::ptr::addr_of_mut!((*region).articulations)
    {
        list_remove(core::ptr::addr_of_mut!((*articulation).entry));
        free(articulation as *mut core::ffi::c_void);
        articulation = next;
        next = ((*articulation).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(articulation, entry) as isize)) as *mut articulation;
    }
    free(region as *mut core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IDirectMusicInstrument(
    mut iface: *mut IDirectMusicInstrument,
) -> *mut instrument {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(instrument, IDirectMusicInstrument_iface),
    ) as *mut instrument;
}

unsafe extern "system" fn instrument_QueryInterface(iface: LPDIRECTMUSICINSTRUMENT, riid: REFIID, ret_iface: *mut LPVOID) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicInstrument)) != 0
    {
        *ret_iface = iface as LPVOID;
        IDirectMusicInstrument_AddRef(iface);
        return S_OK;
    }
    else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicInstrumentPRIVATE)) != 0
    {
        *ret_iface = iface as LPVOID;
        IDirectMusicInstrument_AddRef(iface);
        return S_OK;
    }

    WARN!("(%p)->(%s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);

    return E_NOINTERFACE;
}

unsafe extern "system" fn instrument_AddRef(iface: LPDIRECTMUSICINSTRUMENT) -> ULONG {
    let This: *mut instrument = impl_from_IDirectMusicInstrument(iface as *mut IDirectMusicInstrument);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn instrument_Release(iface: LPDIRECTMUSICINSTRUMENT) -> ULONG {
    let This: *mut instrument = impl_from_IDirectMusicInstrument(iface as *mut IDirectMusicInstrument);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    // C TRACE("(%p): new ref = %lu\n", iface, ref); is absent from the supplied source
    // (blank line left behind); not reproduced here.

    if ref_0 == 0 {
        let mut articulation: *mut articulation = core::ptr::null_mut::<articulation>();
        let mut next_articulation: *mut articulation = core::ptr::null_mut::<articulation>();
        let mut region: *mut region = core::ptr::null_mut::<region>();
        let mut next_region: *mut region = core::ptr::null_mut::<region>();

        articulation = ((*This).articulations.next as *mut u8)
            .offset(-(core::mem::offset_of!(articulation, entry) as isize))
            as *mut articulation;
        next_articulation = ((*articulation).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(articulation, entry) as isize))
            as *mut articulation;
        while core::ptr::addr_of_mut!((*articulation).entry)
            != core::ptr::addr_of_mut!((*This).articulations)
        {
            list_remove(core::ptr::addr_of_mut!((*articulation).entry));
            free(articulation as *mut core::ffi::c_void);
            articulation = next_articulation;
            next_articulation = ((*articulation).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(articulation, entry) as isize))
                as *mut articulation;
        }

        region = ((*This).regions.next as *mut u8)
            .offset(-(core::mem::offset_of!(region, entry) as isize)) as *mut region;
        next_region = ((*region).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(region, entry) as isize)) as *mut region;
        while core::ptr::addr_of_mut!((*region).entry)
            != core::ptr::addr_of_mut!((*This).regions)
        {
            list_remove(core::ptr::addr_of_mut!((*region).entry));
            region_destroy(region);
            region = next_region;
            next_region = ((*region).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(region, entry) as isize))
                as *mut region;
        }

        collection_internal_release((*This).collection);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn instrument_GetPatch(iface: LPDIRECTMUSICINSTRUMENT, pdwPatch: *mut DWORD) -> HRESULT {
    let mut This: *mut instrument = impl_from_IDirectMusicInstrument(iface as *mut IDirectMusicInstrument);

    *pdwPatch = MIDILOCALE2Patch(core::ptr::addr_of_mut!((*This).header.Locale));

    return S_OK;
}

unsafe extern "system" fn instrument_SetPatch(iface: LPDIRECTMUSICINSTRUMENT, dwPatch: DWORD) -> HRESULT {
    let This: *mut instrument = impl_from_IDirectMusicInstrument(iface as *mut IDirectMusicInstrument);

    Patch2MIDILOCALE(dwPatch, core::ptr::addr_of_mut!((*This).header.Locale));

    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectMusicDownloadedInstrument(iface: *mut IDirectMusicDownloadedInstrument) -> *mut instrument {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(instrument, IDirectMusicDownloadedInstrument_iface)) as *mut instrument;
}

unsafe extern "system" fn downloaded_instrument_QueryInterface(iface: *mut IDirectMusicDownloadedInstrument, riid: REFIID, ret_iface: *mut LPVOID) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicDownloadedInstrument)) != 0
    {
        IDirectMusicDownloadedInstrument_AddRef(iface);
        *ret_iface = iface as LPVOID;
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);

    return E_NOINTERFACE;
}

unsafe extern "system" fn downloaded_instrument_AddRef(iface: *mut IDirectMusicDownloadedInstrument) -> ULONG {
    let This: *mut instrument = impl_from_IDirectMusicDownloadedInstrument(iface);
    return IDirectMusicInstrument_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicInstrument_iface));
}

unsafe extern "system" fn downloaded_instrument_Release(iface: *mut IDirectMusicDownloadedInstrument) -> ULONG {
    let This: *mut instrument = impl_from_IDirectMusicDownloadedInstrument(iface);
    return IDirectMusicInstrument_Release(core::ptr::addr_of_mut!((*This).IDirectMusicInstrument_iface));
}

unsafe extern "C" fn instrument_create(
    mut collection: *mut collection,
    mut ret_iface: *mut *mut IDirectMusicInstrument,
) -> HRESULT {
    let mut instrument: *mut instrument = core::ptr::null_mut::<instrument>();
    *ret_iface = core::ptr::null_mut::<IDirectMusicInstrument>();
    instrument = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<instrument>()) as _,
    ) as *mut instrument;
    if instrument.is_null() {
        return E_OUTOFMEMORY;
    }
    (*instrument).IDirectMusicInstrument_iface.lpVtbl =
        core::ptr::addr_of!(instrument_vtbl) as *const IDirectMusicInstrumentVtbl;
    (*instrument).IDirectMusicDownloadedInstrument_iface.lpVtbl =
        core::ptr::addr_of!(downloaded_instrument_vtbl) as *const IDirectMusicDownloadedInstrumentVtbl;
    (*instrument).ref_ = 1 as LONG;
    (*instrument).collection = collection;
    collection_internal_addref((*instrument).collection);
    list_init(core::ptr::addr_of_mut!((*instrument).articulations));
    list_init(core::ptr::addr_of_mut!((*instrument).regions));
    WINE_TRACE!("Created DirectMusicInstrument %p\n", instrument);
    *ret_iface = core::ptr::addr_of_mut!((*instrument).IDirectMusicInstrument_iface);
    return S_OK;
}

unsafe extern "C" fn parse_art1_chunk(
    This: *mut instrument,
    stream: *mut IStream,
    chunk: *mut chunk_entry,
    articulations: *mut list,
) -> HRESULT {
    let mut articulation: *mut articulation = core::ptr::null_mut();
    let mut list: CONNECTIONLIST = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut size: UINT;

    if ((*chunk).size as usize) < core::mem::size_of::<CONNECTIONLIST>() as usize {
        return E_INVALIDARG;
    }
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!(list) as *mut core::ffi::c_void,
        core::mem::size_of::<CONNECTIONLIST>() as ULONG,
    );
    if hr < 0 {
        return hr;
    }
    if ((*chunk).size as usize)
        != (list.cbSize as usize)
            .wrapping_add(core::mem::size_of::<CONNECTION>().wrapping_mul(list.cConnections as usize))
    {
        return E_INVALIDARG;
    }
    if list.cbSize as usize != core::mem::size_of::<CONNECTIONLIST>() as usize {
        return E_INVALIDARG;
    }

    size = (core::mem::offset_of!(articulation, connections) as usize)
        .wrapping_add(core::mem::size_of::<CONNECTION>().wrapping_mul(list.cConnections as usize))
        as UINT;
    articulation = malloc(size as usize) as *mut articulation;
    if articulation.is_null() {
        return E_OUTOFMEMORY;
    }
    (*articulation).list = list;

    size = core::mem::size_of::<CONNECTION>().wrapping_mul(list.cConnections as usize) as UINT;
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!((*articulation).connections) as *mut CONNECTION
            as *mut core::ffi::c_void,
        size as ULONG,
    );
    if hr < 0 {
        free(articulation as *mut core::ffi::c_void);
    } else {
        list_add_tail(articulations, core::ptr::addr_of_mut!((*articulation).entry));
    }

    return hr;
}

unsafe extern "C" fn parse_lart_list(
    This: *mut instrument,
    stream: *mut IStream,
    parent: *mut chunk_entry,
    articulations: *mut list,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT = 0;
    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        match MAKE_IDTYPE!(chunk.id, chunk.type_) {
            __c if __c == FOURCC_ART1 as _ => {
                hr = parse_art1_chunk(
                    This,
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    articulations,
                );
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

unsafe extern "C" fn parse_rgn_chunk(
    This: *mut instrument,
    stream: *mut IStream,
    parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut region: *mut region = core::ptr::null_mut();
    let mut hr: HRESULT;

    region = malloc(core::mem::size_of::<region>() as usize) as *mut region;
    if region.is_null() {
        return E_OUTOFMEMORY;
    }
    list_init(core::ptr::addr_of_mut!((*region).articulations));

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        match MAKE_IDTYPE!(chunk.id, chunk.type_) {
            __c if __c == FOURCC_RGNH as _ => {
                hr = stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*region).header) as *mut core::ffi::c_void,
                    core::mem::size_of::<RGNHEADER>() as ULONG,
                );
            }
            __c if __c == FOURCC_WSMP as _ => {
                if (chunk.size as usize) < core::mem::size_of::<WSMPL>() {
                    hr = E_INVALIDARG;
                } else {
                    hr = stream_read(
                        stream,
                        core::ptr::addr_of_mut!((*region).wave_sample) as *mut core::ffi::c_void,
                        core::mem::size_of::<WSMPL>() as ULONG,
                    );
                }
                if hr >= 0 && (*region).wave_sample.cSampleLoops != 0 {
                    if (*region).wave_sample.cSampleLoops > 1 {
                        FIXME!("More than one wave loop is not implemented\n");
                    }
                    if chunk.size as usize
                        != (core::mem::size_of::<WSMPL>()).wrapping_add(
                            ((*region).wave_sample.cSampleLoops as usize)
                                .wrapping_mul(core::mem::size_of::<WLOOP>() as usize),
                        )
                    {
                        hr = E_INVALIDARG;
                    } else {
                        hr = stream_read(
                            stream,
                            core::ptr::addr_of_mut!((*region).wave_loop) as *mut core::ffi::c_void,
                            core::mem::size_of::<WLOOP>() as ULONG,
                        );
                    }
                }
            }
            __c if __c == FOURCC_WLNK as _ => {
                hr = stream_chunk_get_data(
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*region).wave_link) as *mut core::ffi::c_void,
                    core::mem::size_of::<WAVELINK>() as ULONG,
                );
            }
            v if v == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_LART) => {
                hr = parse_lart_list(
                    This,
                    stream,
                    core::ptr::addr_of_mut!(chunk),
                    core::ptr::addr_of_mut!((*region).articulations),
                );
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
        region_destroy(region);
    } else {
        list_add_tail(
            core::ptr::addr_of_mut!((*This).regions),
            core::ptr::addr_of_mut!((*region).entry),
        );
    }

    return hr;
}

unsafe extern "C" fn parse_lrgn_list(
    This: *mut instrument,
    stream: *mut IStream,
    parent: *mut chunk_entry,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = parent;
    let mut hr: HRESULT;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }

        let __idtype = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if __idtype == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_RGN) {
            hr = parse_rgn_chunk(This, stream, core::ptr::addr_of_mut!(chunk));
        } else {
            FIXME!(
                "Ignoring chunk %s %s\n",
                debugstr_fourcc(chunk.id as ::core::ffi::c_uint),
                debugstr_fourcc(chunk.type_ as ::core::ffi::c_uint)
            );
        }

        if hr < 0 {
            break;
        }
    }

    return hr;
}

unsafe extern "C" fn parse_ins_chunk(
    This: *mut instrument,
    stream: *mut IStream,
    parent: *mut chunk_entry,
    desc: *mut DMUS_OBJECTDESC,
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

    hr = dmobj_parsedescriptor(stream, parent, desc, DMUS_OBJ_NAME_INFO | DMUS_OBJ_GUID_DLID);
    if hr < 0 || {
        hr = stream_reset_chunk_data(stream, parent);
        hr < 0
    } {
        return hr;
    }

    loop {
        hr = stream_next_chunk(stream, &raw mut chunk);
        if !(hr == S_OK) {
            break;
        }

        let idtype = MAKE_IDTYPE!(chunk.id, chunk.type_);
        if idtype == (FOURCC_INSH as _) {
            hr = stream_chunk_get_data(
                stream,
                &raw mut chunk,
                &raw mut (*This).header as *mut core::ffi::c_void,
                core::mem::size_of::<INSTHEADER>() as ULONG,
            );
        } else if idtype == (FOURCC_DLID as _)
            || idtype == MAKE_IDTYPE!(FOURCC_LIST, DMUS_FOURCC_INFO_LIST)
        {
            /* already parsed by dmobj_parsedescriptor */
        } else if idtype == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_LRGN) {
            hr = parse_lrgn_list(This, stream, &raw mut chunk);
        } else if idtype == MAKE_IDTYPE!(FOURCC_LIST, FOURCC_LART) {
            hr = parse_lart_list(
                This,
                stream,
                &raw mut chunk,
                &raw mut (*This).articulations,
            );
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
#[no_mangle]
pub unsafe extern "C" fn instrument_create_from_chunk(
    stream: *mut IStream,
    parent: *mut chunk_entry,
    collection: *mut collection,
    desc: *mut DMUS_OBJECTDESC,
    ret_iface: *mut *mut IDirectMusicInstrument,
) -> HRESULT {
    let mut iface: *mut IDirectMusicInstrument = core::ptr::null_mut();
    let mut This: *mut instrument = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("(%p, %p, %p, %p, %p)\n", stream, parent, collection, desc, ret_iface);

    hr = instrument_create(collection, &raw mut iface);
    if hr < 0 {
        return hr;
    }
    This = impl_from_IDirectMusicInstrument(iface);

    hr = parse_ins_chunk(This, stream, parent, desc);
    if hr < 0 {
        IDirectMusicInstrument_Release(iface);
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    if TRACE_ON!(__wine_dbch_dmusic) != 0 {
        let mut region: *mut region = core::ptr::null_mut();
        let mut i: UINT = 0;

        TRACE!("Created DirectMusicInstrument %p\n", This);
        TRACE!(" - header:\n");
        TRACE!("    - regions: %ld\n", (*This).header.cRegions);
        TRACE!(
            "    - locale: {bank: %#lx, instrument: %#lx} (patch %#lx)\n",
            (*This).header.Locale.ulBank,
            (*This).header.Locale.ulInstrument,
            MIDILOCALE2Patch(core::ptr::addr_of_mut!((*This).header.Locale))
        );
        if ((*desc).dwValidData & DMUS_OBJ_OBJECT) != 0 {
            TRACE!(" - guid: %s\n", debugstr_dmguid(core::ptr::addr_of_mut!((*desc).guidObject)));
        }
        if ((*desc).dwValidData & DMUS_OBJ_NAME) != 0 {
            TRACE!(" - name: %s\n", debugstr_w(core::ptr::addr_of_mut!((*desc).wszName) as *mut WCHAR));
        }
        TRACE!(" - regions:\n");

        region = ((*This).regions.next as *mut u8)
            .sub(core::mem::offset_of!(region, entry)) as *mut region;
        while core::ptr::addr_of_mut!((*region).entry) != core::ptr::addr_of_mut!((*This).regions) {
            TRACE!("   - region:\n");
            TRACE!(
                "     - header: {key: %u - %u, vel: %u - %u, options: %#x, group: %#x}\n",
                (*region).header.RangeKey.usLow as i32,
                (*region).header.RangeKey.usHigh as i32,
                (*region).header.RangeVelocity.usLow as i32,
                (*region).header.RangeVelocity.usHigh as i32,
                (*region).header.fusOptions as i32,
                (*region).header.usKeyGroup as i32
            );
            TRACE!(
                "     - wave_link: {options: %#x, group: %u, channel: %lu, index: %lu}\n",
                (*region).wave_link.fusOptions as i32,
                (*region).wave_link.usPhaseGroup as i32,
                (*region).wave_link.ulChannel,
                (*region).wave_link.ulTableIndex
            );
            TRACE!(
                "     - wave_sample: {size: %lu, unity_note: %u, fine_tune: %d, attenuation: %ld, options: %#lx, loops: %lu}\n",
                (*region).wave_sample.cbSize,
                (*region).wave_sample.usUnityNote as i32,
                (*region).wave_sample.sFineTune as i32,
                (*region).wave_sample.lAttenuation,
                (*region).wave_sample.fulOptions,
                (*region).wave_sample.cSampleLoops
            );
            i = 0 as UINT;
            while i < (*region).wave_sample.cSampleLoops {
                TRACE!(
                    "     - wave_loop[%u]: {size: %lu, type: %lu, start: %lu, length: %lu}\n",
                    i,
                    (*region).wave_loop.cbSize,
                    (*region).wave_loop.ulType,
                    (*region).wave_loop.ulStart,
                    (*region).wave_loop.ulLength
                );
                i = i.wrapping_add(1);
            }
            region = ((*region).entry.next as *mut u8)
                .sub(core::mem::offset_of!(region, entry)) as *mut region;
        }
    }

    *ret_iface = iface;
    return S_OK;
}

unsafe extern "C" fn parse_soundfont_generators(
    soundfont: *mut soundfont,
    index: UINT,
    preset_generators: *mut sf_generators,
    generators: *mut sf_generators,
) -> BOOL {
    let bag: *mut sf_bag = (if !preset_generators.is_null() {
        (*soundfont).ibag
    } else {
        (*soundfont).pbag
    })
    .add(index as usize);
    let mut gen: *mut sf_gen = core::ptr::null_mut();
    let gens: *mut sf_gen = if !preset_generators.is_null() {
        (*soundfont).igen
    } else {
        (*soundfont).pgen
    };

    gen = gens.add((*bag).gen_ndx as usize);
    while gen < gens.add((*bag.add(1 as usize)).gen_ndx as usize) {
        let oper: core::ffi::c_int = (*gen).oper as core::ffi::c_int;
        if oper == (SF_GEN_START_ADDRS_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_END_ADDRS_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_STARTLOOP_ADDRS_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_ENDLOOP_ADDRS_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_START_ADDRS_COARSE_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_END_ADDRS_COARSE_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_STARTLOOP_ADDRS_COARSE_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_KEYNUM as core::ffi::c_int)
            || oper == (SF_GEN_VELOCITY as core::ffi::c_int)
            || oper == (SF_GEN_ENDLOOP_ADDRS_COARSE_OFFSET as core::ffi::c_int)
            || oper == (SF_GEN_SAMPLE_MODES as core::ffi::c_int)
            || oper == (SF_GEN_EXCLUSIVE_CLASS as core::ffi::c_int)
            || oper == (SF_GEN_OVERRIDING_ROOT_KEY as core::ffi::c_int)
        {
            if !preset_generators.is_null() {
                (*generators).amount[(*gen).oper as usize] = (*gen).amount;
            } else {
                WARN!(
                    "Ignoring invalid preset generator %s\n",
                    debugstr_sf_gen(gen)
                );
            }
        } else if oper == (SF_GEN_INSTRUMENT as core::ffi::c_int) {
            if preset_generators.is_null() {
                (*generators).amount[(*gen).oper as usize] = (*gen).amount;
            } else {
                WARN!(
                    "Ignoring invalid instrument generator %s\n",
                    debugstr_sf_gen(gen)
                );
            }
            /* should always be the last generator */
            return (FALSE) as BOOL;
        } else if oper == (SF_GEN_SAMPLE_ID as core::ffi::c_int) {
            if !preset_generators.is_null() {
                (*generators).amount[(*gen).oper as usize] = (*gen).amount;
            } else {
                WARN!(
                    "Ignoring invalid preset generator %s\n",
                    debugstr_sf_gen(gen)
                );
            }
            /* should always be the last generator */
            return (FALSE) as BOOL;
        } else {
            (*generators).amount[(*gen).oper as usize] = (*gen).amount;
            if !preset_generators.is_null() {
                (*generators).amount[(*gen).oper as usize].value =
                    (((*generators).amount[(*gen).oper as usize].value as core::ffi::c_int)
                        + (*preset_generators).amount[(*gen).oper as usize].value
                            as core::ffi::c_int) as WORD;
            }
        }
        gen = gen.add(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn instrument_add_soundfont_region(
    This: *mut instrument,
    soundfont: *mut soundfont,
    generators: *mut sf_generators,
) -> HRESULT {
    let mut start_loop: UINT = 0;
    let mut end_loop: UINT = 0;
    let mut unity_note: UINT = 0;
    let mut sample_index: UINT = (*generators).amount[SF_GEN_SAMPLE_ID as usize].value as UINT;
    let mut sample: *mut sf_sample = (*soundfont).shdr.add(sample_index as usize);
    let mut region: *mut region = core::ptr::null_mut::<region>();

    region = calloc((1 as size_t) as _, (core::mem::size_of::<region>() as size_t) as _) as *mut region;
    if region.is_null() {
        return E_OUTOFMEMORY;
    }
    list_init(core::ptr::addr_of_mut!((*region).articulations));

    (*region).header.RangeKey.usLow = (*generators).amount[SF_GEN_KEY_RANGE as usize].range.low as USHORT;
    (*region).header.RangeKey.usHigh = (*generators).amount[SF_GEN_KEY_RANGE as usize].range.high as USHORT;
    (*region).header.RangeVelocity.usLow = (*generators).amount[SF_GEN_VEL_RANGE as usize].range.low as USHORT;
    (*region).header.RangeVelocity.usHigh = (*generators).amount[SF_GEN_VEL_RANGE as usize].range.high as USHORT;

    (*region).wave_link.ulTableIndex = sample_index as ULONG;

    unity_note = (*generators).amount[SF_GEN_OVERRIDING_ROOT_KEY as usize].value as UINT;
    if unity_note == (-(1 as ::core::ffi::c_int)) as UINT {
        unity_note = (*sample).original_key as UINT;
    }
    (*region).wave_sample.usUnityNote = unity_note as USHORT;
    (*region).wave_sample.sFineTune = (*generators).amount[SF_GEN_FINE_TUNE as usize].value as SHORT;
    (*region).wave_sample.lAttenuation = (*sample).correction as LONG;

    start_loop = (*generators).amount[SF_GEN_STARTLOOP_ADDRS_OFFSET as usize].value as UINT;
    end_loop = (*generators).amount[SF_GEN_ENDLOOP_ADDRS_OFFSET as usize].value as UINT;
    if start_loop != 0 || end_loop != 0 {
        (*region).loop_present = TRUE as BOOL;
        (*region).wave_sample.cSampleLoops = 1 as ULONG;
        (*region).wave_loop.ulStart = start_loop as ULONG;
        (*region).wave_loop.ulLength = end_loop.wrapping_sub(start_loop) as ULONG;
    }

    list_add_tail(core::ptr::addr_of_mut!((*This).regions), core::ptr::addr_of_mut!((*region).entry));
    (*This).header.cRegions = (*This).header.cRegions.wrapping_add(1);
    return S_OK;
}

unsafe extern "C" fn instrument_add_soundfont_instrument(
    This: *mut instrument,
    soundfont: *mut soundfont,
    index: UINT,
    preset_generators: *mut sf_generators,
) -> HRESULT {
    let mut global_generators: sf_generators = SF_DEFAULT_GENERATORS;
    let mut instrument: *mut sf_instrument = (*soundfont).inst.offset(index as isize);
    let mut i: UINT = (*instrument).bag_ndx as UINT;
    let mut hr: HRESULT = S_OK;
    i = (*instrument).bag_ndx as UINT;
    while hr >= 0
        && i < (*instrument.offset(1 as isize)).bag_ndx as UINT
    {
        'body: {
            let mut generators: sf_generators = global_generators;
            if parse_soundfont_generators(
                soundfont,
                i,
                preset_generators,
                core::ptr::addr_of_mut!(generators),
            ) != 0
            {
                if i > (*instrument).bag_ndx as UINT {
                    WARN!("Ignoring instrument zone without a sample id\n");
                } else {
                    global_generators = generators;
                }
                break 'body;
            }
            hr = instrument_add_soundfont_region(This, soundfont, core::ptr::addr_of_mut!(generators));
        }
        i = i.wrapping_add(1);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn instrument_create_from_soundfont(
    soundfont: *mut soundfont,
    index: UINT,
    collection: *mut collection,
    desc: *mut DMUS_OBJECTDESC,
    ret_iface: *mut *mut IDirectMusicInstrument,
) -> HRESULT {
    let mut preset: *mut sf_preset = (*soundfont).phdr.offset(index as isize);
    let mut global_generators: sf_generators = core::mem::zeroed();
    let mut iface: *mut IDirectMusicInstrument = core::ptr::null_mut::<IDirectMusicInstrument>();
    let mut This: *mut instrument = core::ptr::null_mut::<instrument>();
    let mut hr: HRESULT = 0;
    let mut i: UINT = 0;

    hr = instrument_create(collection, &raw mut iface);
    if hr < 0 {
        return hr;
    }
    This = impl_from_IDirectMusicInstrument(iface);

    (*This).header.Locale.ulBank = (((*preset).bank as ULONG) & (0x7f as ULONG))
        | ((((*preset).bank as ULONG) << 1) & (0x7f00 as ULONG));
    (*This).header.Locale.ulInstrument = (*preset).preset as ULONG;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        &raw mut (*preset).name as *mut ::core::ffi::c_char as LPCSTR,
        strlen(&raw mut (*preset).name as *mut ::core::ffi::c_char)
            .wrapping_add(1 as usize) as i32,
        &raw mut (*desc).wszName as LPWSTR,
        core::mem::size_of::<[WCHAR; 64]>() as i32,
    );

    i = (*preset).bag_ndx as UINT;
    while hr >= 0
        && i < (*preset.offset(1 as isize)).bag_ndx as UINT
    {
        let mut generators: sf_generators = global_generators;
        let mut instrument: UINT = 0;
        'body: {
            if parse_soundfont_generators(
                soundfont,
                i,
                core::ptr::null_mut::<sf_generators>(),
                &raw mut generators,
            ) != 0
            {
                if i > (*preset).bag_ndx as UINT {
                    WARN!("Ignoring preset zone without an instrument\n");
                } else {
                    global_generators = generators;
                }
                break 'body;
            }

            instrument = generators.amount[SF_GEN_INSTRUMENT as usize].value as UINT;
            hr = instrument_add_soundfont_instrument(This, soundfont, instrument, &raw mut generators);
        }
        i = i.wrapping_add(1);
    }

    if hr < 0 {
        IDirectMusicInstrument_Release(iface);
        return hr;
    }

    if TRACE_ON!(__wine_dbch_dmusic) != 0 {
        let mut region: *mut region = core::ptr::null_mut::<region>();
        let mut i: UINT = 0;

        if ((*desc).dwValidData & (DMUS_OBJ_OBJECT as DWORD)) != 0 {
            TRACE!(" - guid: %s\n", debugstr_dmguid(&raw mut (*desc).guidObject));
        }
        if ((*desc).dwValidData & (DMUS_OBJ_NAME as DWORD)) != 0 {
            TRACE!(" - name: %s\n", debugstr_w(&raw mut (*desc).wszName as *mut WCHAR));
        }

        region = ((*This).regions.next as *mut u8)
            .sub(core::mem::offset_of!(region, entry)) as *mut region;
        while &raw mut (*region).entry != &raw mut (*This).regions {
            i = 0 as UINT;
            while i < (*region).wave_sample.cSampleLoops {
                TRACE!(
                    "     - wave_loop[%u]: {size: %lu, type: %lu, start: %lu, length: %lu}\n",
                    i,
                    (*region).wave_loop.cbSize,
                    (*region).wave_loop.ulType,
                    (*region).wave_loop.ulStart,
                    (*region).wave_loop.ulLength,
                );
                i = i.wrapping_add(1);
            }
            region = ((*region).entry.next as *mut u8)
                .sub(core::mem::offset_of!(region, entry)) as *mut region;
        }
    }

    *ret_iface = iface;
    return S_OK;
}

unsafe extern "C" fn write_articulation_download(
    mut articulations: *mut list,
    mut offsets: *mut ULONG,
    mut ptr: *mut *mut BYTE,
    mut index: UINT,
    mut first: *mut DWORD,
    mut end: *mut UINT,
) {
    let mut dmus_articulation2: *mut DMUS_ARTICULATION2 = core::ptr::null_mut();
    let mut articulation: *mut articulation = core::ptr::null_mut();
    let mut list: *mut CONNECTIONLIST = core::ptr::null_mut();
    let mut size: UINT = 0;
    articulation = ((*articulations).next as *mut u8)
        .offset(-(core::mem::offset_of!(articulation, entry) as isize))
        as *mut articulation;
    while core::ptr::addr_of_mut!((*articulation).entry) != articulations {
        if !dmus_articulation2.is_null() {
            (*dmus_articulation2).ulNextArtIdx = index as ULONG;
        } else {
            *first = index as DWORD;
        }
        let fresh17 = index;
        index = index.wrapping_add(1);
        *offsets.offset(fresh17 as isize) = (*ptr)
            .offset(core::mem::size_of::<DMUS_DOWNLOADINFO>() as usize as isize)
            .offset_from(offsets as *mut BYTE) as core::ffi::c_longlong as ULONG;
        dmus_articulation2 = *ptr as *mut DMUS_ARTICULATION2;
        *ptr = (*ptr).offset(core::mem::size_of::<DMUS_ARTICULATION2>() as usize as isize);
        (*dmus_articulation2).ulArtIdx = index as ULONG;
        (*dmus_articulation2).ulFirstExtCkIdx = 0;
        (*dmus_articulation2).ulNextArtIdx = 0;

        size = ((*articulation).list.cConnections as usize)
            .wrapping_mul(core::mem::size_of::<CONNECTION>() as usize) as UINT;
        let fresh18 = index;
        index = index.wrapping_add(1);
        *offsets.offset(fresh18 as isize) = (*ptr)
            .offset(core::mem::size_of::<DMUS_DOWNLOADINFO>() as usize as isize)
            .offset_from(offsets as *mut BYTE) as core::ffi::c_longlong as ULONG;
        list = *ptr as *mut CONNECTIONLIST;
        *ptr = (*ptr).offset(
            (core::mem::size_of::<CONNECTIONLIST>() as usize).wrapping_add(size as usize) as isize,
        );
        *list = (*articulation).list;
        memcpy(
            list.offset(1 as isize) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*articulation).connections) as *mut CONNECTION
                as *const core::ffi::c_void,
            size as usize,
        );
        articulation = ((*articulation).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(articulation, entry) as isize))
            as *mut articulation;
    }
    *end = index;
}
#[no_mangle]
pub unsafe extern "C" fn instrument_download_to_port(iface: *mut IDirectMusicInstrument, port: *mut IDirectMusicPortDownload, downloaded: *mut *mut IDirectMusicDownloadedInstrument) -> HRESULT {
    let This: *mut instrument = impl_from_IDirectMusicInstrument(iface);
    let mut articulation: *mut articulation = core::ptr::null_mut();
    let mut buffer: *mut download_buffer = core::ptr::null_mut();
    let mut download: *mut IDirectMusicDownload = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut offset_count: DWORD = 0;
    let mut region: *mut region = core::ptr::null_mut();
    let mut wave: *mut IDirectMusicObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    'failed: {
        'done: {
            if !(*This).download.is_null() {
                break 'done;
            }

            size = core::mem::size_of::<DMUS_DOWNLOADINFO>() as DWORD;
            size = size.wrapping_add(
                (core::mem::size_of::<ULONG>() + core::mem::size_of::<DMUS_INSTRUMENT>())
                    as DWORD,
            );
            offset_count = 1;

            articulation = ((*This).articulations.next as *mut u8)
                .offset(-(core::mem::offset_of!(articulation, entry) as isize))
                as *mut articulation;
            while core::ptr::addr_of_mut!((*articulation).entry)
                != core::ptr::addr_of_mut!((*This).articulations)
            {
                size = size.wrapping_add(
                    (core::mem::size_of::<ULONG>()
                        + core::mem::size_of::<DMUS_ARTICULATION2>()) as DWORD,
                );
                size = size.wrapping_add(
                    (core::mem::size_of::<ULONG>()
                        + core::mem::size_of::<CONNECTIONLIST>()) as DWORD,
                );
                size = size.wrapping_add(
                    (((*articulation).list.cConnections as usize)
                        * core::mem::size_of::<CONNECTION>()) as DWORD,
                );
                offset_count = offset_count.wrapping_add(2);
                articulation = ((*articulation).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(articulation, entry) as isize))
                    as *mut articulation;
            }

            region = ((*This).regions.next as *mut u8)
                .offset(-(core::mem::offset_of!(region, entry) as isize))
                as *mut region;
            while core::ptr::addr_of_mut!((*region).entry)
                != core::ptr::addr_of_mut!((*This).regions)
            {
                size = size.wrapping_add(
                    (core::mem::size_of::<ULONG>()
                        + core::mem::size_of::<DMUS_REGION>()) as DWORD,
                );
                offset_count = offset_count.wrapping_add(1);

                articulation = ((*region).articulations.next as *mut u8)
                    .offset(-(core::mem::offset_of!(articulation, entry) as isize))
                    as *mut articulation;
                while core::ptr::addr_of_mut!((*articulation).entry)
                    != core::ptr::addr_of_mut!((*region).articulations)
                {
                    size = size.wrapping_add(
                        (core::mem::size_of::<ULONG>()
                            + core::mem::size_of::<DMUS_ARTICULATION2>()) as DWORD,
                    );
                    size = size.wrapping_add(
                        (core::mem::size_of::<ULONG>()
                            + core::mem::size_of::<CONNECTIONLIST>()) as DWORD,
                    );
                    size = size.wrapping_add(
                        (((*articulation).list.cConnections as usize)
                            * core::mem::size_of::<CONNECTION>()) as DWORD,
                    );
                    offset_count = offset_count.wrapping_add(2);
                    articulation = ((*articulation).entry.next as *mut u8)
                        .offset(-(core::mem::offset_of!(articulation, entry) as isize))
                        as *mut articulation;
                }

                region = ((*region).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(region, entry) as isize))
                    as *mut region;
            }

            hr = IDirectMusicPortDownload_AllocateBuffer(
                port,
                size,
                core::ptr::addr_of_mut!(download),
            );
            if hr < 0 {
                return hr;
            }

            hr = IDirectMusicDownload_GetBuffer(
                download,
                core::ptr::addr_of_mut!(buffer) as *mut *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(size),
            );
            if hr >= 0 && {
                hr = IDirectMusicPortDownload_GetDLId(
                    port,
                    core::ptr::addr_of_mut!((*buffer).info.dwDLId),
                    1,
                );
                hr >= 0
            } {
                let mut ptr: *mut BYTE = (core::ptr::addr_of_mut!((*buffer).offsets) as *mut ULONG)
                    .add(offset_count as usize) as *mut BYTE;
                let mut dmus_instrument: *mut DMUS_INSTRUMENT = core::ptr::null_mut();
                let mut dmus_region: *mut DMUS_REGION = core::ptr::null_mut();
                let mut index: UINT = 0;

                (*buffer).info.dwDLType = DMUS_DOWNLOADINFO_INSTRUMENT2;
                (*buffer).info.dwNumOffsetTableEntries = offset_count;
                (*buffer).info.cbSize = size;

                let fresh_idx = index;
                index = index.wrapping_add(1);
                *(core::ptr::addr_of_mut!((*buffer).offsets) as *mut ULONG)
                    .add(fresh_idx as usize) = ptr.offset_from(buffer as *mut BYTE) as ULONG;
                dmus_instrument = ptr as *mut DMUS_INSTRUMENT;
                ptr = ptr.add(core::mem::size_of::<DMUS_INSTRUMENT>());

                (*dmus_instrument).ulPatch =
                    MIDILOCALE2Patch(core::ptr::addr_of_mut!((*This).header.Locale))
                        as ULONG;
                (*dmus_instrument).ulFirstRegionIdx = 0;
                (*dmus_instrument).ulCopyrightIdx = 0;
                (*dmus_instrument).ulGlobalArtIdx = 0;

                write_articulation_download(
                    core::ptr::addr_of_mut!((*This).articulations),
                    core::ptr::addr_of_mut!((*buffer).offsets) as *mut ULONG,
                    core::ptr::addr_of_mut!(ptr),
                    index,
                    core::ptr::addr_of_mut!((*dmus_instrument).ulGlobalArtIdx),
                    core::ptr::addr_of_mut!(index),
                );

                region = ((*This).regions.next as *mut u8)
                    .offset(-(core::mem::offset_of!(region, entry) as isize))
                    as *mut region;
                while core::ptr::addr_of_mut!((*region).entry)
                    != core::ptr::addr_of_mut!((*This).regions)
                {
                    if !dmus_region.is_null() {
                        (*dmus_region).ulNextRegionIdx = index as ULONG;
                    } else {
                        (*dmus_instrument).ulFirstRegionIdx = index as ULONG;
                    }

                    let fresh_idx2 = index;
                    index = index.wrapping_add(1);
                    *(core::ptr::addr_of_mut!((*buffer).offsets) as *mut ULONG)
                        .add(fresh_idx2 as usize) = ptr.offset_from(buffer as *mut BYTE) as ULONG;
                    dmus_region = ptr as *mut DMUS_REGION;
                    ptr = ptr.add(core::mem::size_of::<DMUS_REGION>());

                    (*dmus_region).RangeKey = (*region).header.RangeKey;
                    (*dmus_region).RangeVelocity = (*region).header.RangeVelocity;
                    (*dmus_region).fusOptions = (*region).header.fusOptions;
                    (*dmus_region).usKeyGroup = (*region).header.usKeyGroup;
                    (*dmus_region).ulRegionArtIdx = 0;
                    (*dmus_region).ulNextRegionIdx = 0;
                    (*dmus_region).ulFirstExtCkIdx = 0;
                    (*dmus_region).WaveLink = (*region).wave_link;
                    (*dmus_region).WSMP = (*region).wave_sample;
                    (*(*dmus_region).WLOOP.as_mut_ptr().add(0 as usize)) =
                        (*region).wave_loop;

                    hr = collection_get_wave(
                        (*This).collection,
                        (*region).wave_link.ulTableIndex as DWORD,
                        core::ptr::addr_of_mut!(wave),
                    );
                    if hr >= 0 {
                        hr = wave_download_to_port(
                            wave,
                            port,
                            core::ptr::addr_of_mut!((*dmus_region).WaveLink.ulTableIndex),
                        );
                        IDirectMusicObject_Release(wave);
                    }
                    if hr < 0 {
                        break 'failed;
                    }

                    write_articulation_download(
                        core::ptr::addr_of_mut!((*region).articulations),
                        core::ptr::addr_of_mut!((*buffer).offsets) as *mut ULONG,
                        core::ptr::addr_of_mut!(ptr),
                        index,
                        core::ptr::addr_of_mut!((*dmus_region).ulRegionArtIdx),
                        core::ptr::addr_of_mut!(index),
                    );

                    region = ((*region).entry.next as *mut u8)
                        .offset(-(core::mem::offset_of!(region, entry) as isize))
                        as *mut region;
                }

                hr = IDirectMusicPortDownload_Download(port, download);
                if hr < 0 {
                    break 'failed;
                }
            }

            (*This).download = download;
        }

        *downloaded = core::ptr::addr_of_mut!((*This).IDirectMusicDownloadedInstrument_iface);
        IDirectMusicDownloadedInstrument_AddRef(*downloaded);
        return S_OK;
    }

    WARN!("Failed to download instrument to port, hr %#lx\n", hr);
    IDirectMusicDownload_Release(download);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn instrument_unload_from_port(iface: *mut IDirectMusicDownloadedInstrument, port: *mut IDirectMusicPortDownload) -> HRESULT {
    let This: *mut instrument = impl_from_IDirectMusicDownloadedInstrument(iface);
    let mut buffer: *mut download_buffer = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    if (*This).download.is_null() {
        return DMUS_E_NOT_DOWNLOADED_TO_PORT;
    }

    hr = IDirectMusicPortDownload_Unload(port, (*This).download);
    if hr < 0 {
        WARN!("Failed to unload instrument download buffer, hr %#lx\n", hr);
    } else {
        hr = IDirectMusicDownload_GetBuffer(
            (*This).download,
            &raw mut buffer as *mut *mut core::ffi::c_void,
            &raw mut size,
        );
        if hr >= 0 {
            let mut wave_download: *mut IDirectMusicDownload = core::ptr::null_mut();
            let mut instrument: *mut DMUS_INSTRUMENT = core::ptr::null_mut();
            let ptr: *mut BYTE = buffer as *mut BYTE;
            let mut region: *mut DMUS_REGION = core::ptr::null_mut();
            let mut index: UINT;

            instrument = ptr.offset(
                *(&raw mut (*buffer).offsets as *mut ULONG)
                    .offset(0 as isize) as isize,
            ) as *mut DMUS_INSTRUMENT;
            index = (*instrument).ulFirstRegionIdx as UINT;
            while index != 0 {
                region = ptr.offset(
                    *(&raw mut (*buffer).offsets as *mut ULONG).offset(index as isize) as isize,
                ) as *mut DMUS_REGION;

                hr = IDirectMusicPortDownload_GetBuffer(
                    port,
                    (*region).WaveLink.ulTableIndex as DWORD,
                    &raw mut wave_download,
                );
                if hr < 0 {
                    WARN!(
                        "Failed to get wave download with id %#lx, hr %#lx\n",
                        (*region).WaveLink.ulTableIndex,
                        hr
                    );
                } else {
                    hr = IDirectMusicPortDownload_Unload(port, wave_download);
                    if hr < 0 {
                        WARN!("Failed to unload wave download buffer, hr %#lx\n", hr);
                    }
                    IDirectMusicDownload_Release(wave_download);
                }

                index = (*region).ulNextRegionIdx as UINT;
            }
        }
    }

    IDirectMusicDownload_Release((*This).download);
    (*This).download = core::ptr::null_mut();

    return hr;
}

// COM vtable tables — generated from instrument.c by vtbl_gen.py
/// instrument.c:185 `static const IDirectMusicInstrumentVtbl instrument_vtbl`  (slot order: rust:types_amd64.rs)
pub static instrument_vtbl: IDirectMusicInstrumentVtbl = IDirectMusicInstrumentVtbl {
    QueryInterface: Some(instrument_QueryInterface),
    AddRef: Some(instrument_AddRef),
    Release: Some(instrument_Release),
    GetPatch: Some(instrument_GetPatch),
    SetPatch: Some(instrument_SetPatch),
};

/// instrument.c:227 `static const IDirectMusicDownloadedInstrumentVtbl downloaded_instrument_vtbl`  (slot order: rust:types_amd64.rs)
pub static downloaded_instrument_vtbl: IDirectMusicDownloadedInstrumentVtbl = IDirectMusicDownloadedInstrumentVtbl {
    QueryInterface: Some(downloaded_instrument_QueryInterface),
    AddRef: Some(downloaded_instrument_AddRef),
    Release: Some(downloaded_instrument_Release),
};
