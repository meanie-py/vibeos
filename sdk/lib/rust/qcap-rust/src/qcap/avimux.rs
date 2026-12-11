// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_5FC2F33FE22E: [u16; 8] = [0x0041u16, 0x0056, 0x0049, 0x0020, 0x004F, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_AD287E3B4DF6: [u16; 11] = [
    0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0020, 0x0025, 0x0030, 0x0032, 0x0075,
    0x0000,
];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            avi_mux_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(avi_mux_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> ()),
        filter_query_interface: Some(avi_mux_query_interface),
        filter_init_stream: Some(avi_mux_init_stream),
        filter_start_stream: None,
        filter_stop_stream: None,
        filter_cleanup_stream: Some(avi_mux_cleanup_stream),
        filter_wait_state: None,
    }
};

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(source_query_accept),
            pin_get_media_type: Some(source_get_media_type),
            pin_query_interface: Some(source_query_interface),
        },
        pfnAttemptConnection: Some(
            AviMuxOut_AttemptConnection,
        ),
        pfnDecideBufferSize: None,
        pfnDecideAllocator: Some(
            AviMuxOut_DecideAllocator,
        ),
        source_disconnect: None,
    }
};

static mut sink_ops: strmbase_sink_ops = unsafe {
    strmbase_sink_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(sink_query_accept),
            pin_get_media_type: None,
            pin_query_interface: Some(sink_query_interface),
        },
        pfnReceive: Some(
            AviMuxIn_Receive,
        ),
        sink_connect: Some(avi_mux_sink_connect),
        sink_disconnect: Some(
            avi_mux_sink_disconnect as unsafe extern "C" fn(*mut strmbase_sink) -> (),
        ),
        sink_eos: None,
        sink_begin_flush: None,
        sink_end_flush: None,
        sink_new_segment: None,
    }
};


pub const MAX_PIN_NO: usize = 128;

pub const AVISUPERINDEX_ENTRIES: usize = 2000;

pub const AVISTDINDEX_ENTRIES: usize = 4000;

#[repr(C)]
pub struct AviMuxInStrf {
    pub fcc: FOURCC,
    pub cb: DWORD,
    pub data: [BYTE; 1],
}

#[repr(C)]
pub struct AviMuxIn {
    pub pin: strmbase_sink,
    pub IAMStreamControl_iface: IAMStreamControl,
    pub IPropertyBag_iface: IPropertyBag,
    pub IQualityControl_iface: IQualityControl,

    pub avg_time_per_frame: REFERENCE_TIME,
    pub stop: REFERENCE_TIME,
    pub stream_id: i32,
    pub stream_time: LONGLONG,

    /* strl chunk */
    pub strh: AVISTREAMHEADER,
    pub strf: *mut AviMuxInStrf,
    pub indx: *mut AVISUPERINDEX,
    /* ReactOS branch: offsetof(member) + ENTRIES * sizeof(element) */
    pub indx_data: [BYTE; core::mem::offset_of!(AVISUPERINDEX, aIndex)
        + AVISUPERINDEX_ENTRIES * core::mem::size_of::<_avisuperindex__avisuperindex_entry>()],

    /* movi chunk */
    pub ix_off: i32,
    pub ix: *mut AVISTDINDEX,
    /* ReactOS branch: offsetof(member) + ENTRIES * sizeof(element) */
    pub ix_data: [BYTE; core::mem::offset_of!(AVISTDINDEX, aIndex)
        + AVISTDINDEX_ENTRIES * core::mem::size_of::<AVISTDINDEX_ENTRY>()],

    pub samples_head: *mut IMediaSample,
    pub samples_allocator: *mut IMemAllocator,
}

// The bodies spell the C's `sizeof(...->ix_data)` and `sizeof(...->indx_data)` as the literal
// 32032. Both arrays happen to be that size (32 + 4000*8 and 32 + 2000*16), so pin the
// literal to the fields: a change to either ENTRIES count must fail here, not write a
// wrong-sized chunk.
const _: () = {
    let ix = core::mem::offset_of!(AVISTDINDEX, aIndex)
        + AVISTDINDEX_ENTRIES * core::mem::size_of::<AVISTDINDEX_ENTRY>();
    let indx = core::mem::offset_of!(AVISUPERINDEX, aIndex)
        + AVISUPERINDEX_ENTRIES * core::mem::size_of::<_avisuperindex__avisuperindex_entry>();
    assert!(ix == 32032 && indx == 32032);
};

#[repr(C)]
pub struct AviMux {
    pub filter: strmbase_filter,
    pub IConfigAviMux_iface: IConfigAviMux,
    pub IConfigInterleaving_iface: IConfigInterleaving,
    pub IMediaSeeking_iface: IMediaSeeking,
    pub IPersistMediaPropertyBag_iface: IPersistMediaPropertyBag,
    pub ISpecifyPropertyPages_iface: ISpecifyPropertyPages,

    pub mode: InterleavingMode,
    pub interleave: REFERENCE_TIME,
    pub preroll: REFERENCE_TIME,

    pub source: strmbase_source,
    pub IQualityControl_iface: IQualityControl,

    pub input_pin_no: i32,
    pub in_: [*mut AviMuxIn; MAX_PIN_NO - 1],

    pub start: REFERENCE_TIME,
    pub stop: REFERENCE_TIME,
    pub avih: AVIMAINHEADER,

    pub idx1_entries: i32,
    pub idx1_size: i32,
    pub idx1: *mut AVIINDEXENTRY,

    pub cur_stream: i32,
    pub cur_time: LONGLONG,

    pub buf_pos: i32,
    pub buf: [u8; 65536],

    pub movi_off: i32,
    pub out_pos: i32,
    pub size: i32,
    pub stream: *mut IStream,
}
unsafe extern "C" fn impl_from_strmbase_filter(mut filter: *mut strmbase_filter) -> *mut AviMux {
    return (filter as *mut u8).sub(core::mem::offset_of!(AviMux, filter)) as *mut AviMux;
}

unsafe extern "C" fn avi_mux_get_pin(iface: *mut strmbase_filter, index: core::ffi::c_uint) -> *mut strmbase_pin {
    let filter: *mut AviMux = impl_from_strmbase_filter(iface);

    if index == 0 {
        return core::ptr::addr_of_mut!((*filter).source.pin);
    } else if index <= (*filter).input_pin_no as core::ffi::c_uint {
        return core::ptr::addr_of_mut!(
            (*(*filter).in_[(index - 1 as core::ffi::c_uint) as usize]).pin.pin
        );
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn avi_mux_destroy(iface: *mut strmbase_filter) {
    let filter: *mut AviMux = impl_from_strmbase_filter(iface);
    let mut i: core::ffi::c_int = 0;

    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).source));

    i = 0;
    while i < (*filter).input_pin_no {
        IPin_Disconnect(core::ptr::addr_of_mut!(
            (*(*filter).in_[i as usize]).pin.pin.IPin_iface
        ));
        IMemAllocator_Release((*(*filter).in_[i as usize]).samples_allocator);
        (*(*filter).in_[i as usize]).samples_allocator = core::ptr::null_mut();
        strmbase_sink_cleanup(core::ptr::addr_of_mut!((*(*filter).in_[i as usize]).pin));
        free((*filter).in_[i as usize] as *mut core::ffi::c_void);
        i += 1;
    }

    free((*filter).idx1 as *mut core::ffi::c_void);
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn avi_mux_query_interface(iface: *mut strmbase_filter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut AviMux = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IConfigAviMux)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IConfigAviMux_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IConfigInterleaving)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IConfigInterleaving_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaSeeking)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPersistMediaPropertyBag)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IPersistMediaPropertyBag_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ISpecifyPropertyPages)) != false {
        *out = core::ptr::addr_of_mut!((*filter).ISpecifyPropertyPages_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn out_flush(This: *mut AviMux) -> HRESULT {
    let mut written: ULONG = 0;
    let mut hr: HRESULT = 0;
    if (*This).buf_pos == 0 {
        return S_OK;
    }
    hr = IStream_Write(
        (*This).stream,
        core::ptr::addr_of_mut!((*This).buf) as *mut BYTE as *const core::ffi::c_void,
        (*This).buf_pos as ULONG,
        core::ptr::addr_of_mut!(written),
    );
    if hr < 0 {
        return hr;
    }
    if written != (*This).buf_pos as ULONG {
        return E_FAIL;
    }
    (*This).buf_pos = 0;
    return S_OK;
}

unsafe extern "C" fn out_seek(This: *mut AviMux, pos: i32) -> HRESULT {
    let mut li: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = out_flush(This);
    if hr < 0 {
        return hr;
    }

    li.QuadPart = pos as i64;
    hr = IStream_Seek((*This).stream, li, STREAM_SEEK_SET, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    (*This).out_pos = pos;
    if (*This).out_pos > (*This).size {
        (*This).size = (*This).out_pos;
    }
    return hr;
}

unsafe extern "C" fn out_write(mut This: *mut AviMux, mut data: *const ::core::ffi::c_void, mut size: ::core::ffi::c_int) -> HRESULT {
    let mut chunk_size: ::core::ffi::c_int;
    let mut hr: HRESULT;

    while 1 != 0 {
        if (size as usize) > core::mem::size_of::<[BYTE; 65536]>() - ((*This).buf_pos as usize) {
            chunk_size = (core::mem::size_of::<[BYTE; 65536]>() - ((*This).buf_pos as usize)) as ::core::ffi::c_int;
        } else {
            chunk_size = size;
        }

        memcpy(
            (core::ptr::addr_of_mut!((*This).buf) as *mut BYTE).add((*This).buf_pos as usize) as *mut ::core::ffi::c_void,
            data,
            chunk_size as usize,
        );
        size -= chunk_size;
        data = (data as *const BYTE).add(chunk_size as usize) as *const ::core::ffi::c_void;
        (*This).buf_pos += chunk_size;
        (*This).out_pos += chunk_size;
        if (*This).out_pos > (*This).size {
            (*This).size = (*This).out_pos;
        }

        if size == 0 {
            break;
        }
        hr = out_flush(This);
        if hr < 0 {
            return hr;
        }
    }

    return S_OK;
}

unsafe extern "C" fn idx1_add_entry(avimux: *mut AviMux, ckid: DWORD, flags: DWORD, off: DWORD, len: DWORD) -> HRESULT {
    if (*avimux).idx1_entries == (*avimux).idx1_size {
        let mut new_idx: *mut AVIINDEXENTRY = realloc(
            (*avimux).idx1 as *mut ::core::ffi::c_void,
            core::mem::size_of::<AVIINDEXENTRY>()
                .wrapping_mul(2 as usize)
                .wrapping_mul((*avimux).idx1_size as usize),
        ) as *mut AVIINDEXENTRY;
        if new_idx.is_null() {
            return E_OUTOFMEMORY;
        }

        (*avimux).idx1_size *= 2;
        (*avimux).idx1 = new_idx;
    }

    (*(*avimux).idx1.offset((*avimux).idx1_entries as isize)).ckid = ckid;
    (*(*avimux).idx1.offset((*avimux).idx1_entries as isize)).dwFlags = flags;
    (*(*avimux).idx1.offset((*avimux).idx1_entries as isize)).dwChunkOffset = off;
    (*(*avimux).idx1.offset((*avimux).idx1_entries as isize)).dwChunkLength = len;
    (*avimux).idx1_entries += 1;
    return S_OK;
}

unsafe extern "C" fn flush_queue(
    mut avimux: *mut AviMux,
    mut avimuxin: *mut AviMuxIn,
    mut closing: BOOL,
) -> HRESULT {
    let mut sample: *mut IMediaSample = core::ptr::null_mut::<IMediaSample>();
    let mut prev: *mut *mut IMediaSample = core::ptr::null_mut::<*mut IMediaSample>();
    let mut head_prev: *mut *mut IMediaSample = core::ptr::null_mut::<*mut IMediaSample>();
    let mut data: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut rf: RIFFCHUNK = core::mem::zeroed();
    let mut size: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut hr: HRESULT = 0;

    if (*avimux).cur_stream != (*avimuxin).stream_id {
        return S_OK;
    }

    while !(*avimuxin).samples_head.is_null() {
        hr = IMediaSample_GetPointer(
            (*avimuxin).samples_head,
            &raw mut head_prev as *mut *mut BYTE,
        );
        if hr < 0 {
            return hr;
        }
        head_prev = head_prev.offset(-1);

        hr = IMediaSample_GetPointer(*head_prev, &raw mut prev as *mut *mut BYTE);
        if hr < 0 {
            return hr;
        }
        prev = prev.offset(-1);

        sample = *head_prev;
        size = IMediaSample_GetActualDataLength(sample) as DWORD;
        hr = IMediaSample_GetPointer(sample, &raw mut data);
        if hr < 0 {
            return hr;
        }
        flags = (if IMediaSample_IsDiscontinuity(sample) == S_OK {
            AM_SAMPLE_TIMEDISCONTINUITY
        } else {
            0
        }) as DWORD;
        if IMediaSample_IsSyncPoint(sample) == S_OK {
            flags |= AM_SAMPLE_SPLICEPOINT;
        }

        if (*avimuxin).stream_time
            + (if closing != 0 {
                0
            } else {
                (*avimuxin).strh.dwScale
            }) as LONGLONG
            > (*avimux).cur_time
            && flags & AM_SAMPLE_TIMEDISCONTINUITY == 0
        {
            if closing != 0 {
                break;
            }

            (*avimux).cur_stream += 1;
            if (*avimux).cur_stream >= (*avimux).input_pin_no - 1 {
                (*avimux).cur_time += (*avimux).interleave as LONGLONG;
                (*avimux).cur_stream = 0;
            }
            avimuxin = (*avimux).in_[(*avimux).cur_stream as usize];
            continue;
        }

        if (*(*avimuxin).ix).nEntriesInUse == (AVISTDINDEX_ENTRIES as u32) {
            /* TODO: use output pins Deliver/Receive method */
            hr = out_seek(avimux, (*avimuxin).ix_off);
            if hr < 0 {
                return hr;
            }
            hr = out_write(
                avimux,
                (*avimuxin).ix as *const core::ffi::c_void,
                core::mem::size_of::<[BYTE; 32032]>() as core::ffi::c_int,
            );
            if hr < 0 {
                return hr;
            }

            (*core::ptr::addr_of_mut!((*(*avimuxin).indx).aIndex[0]).add((*(*avimuxin).indx).nEntriesInUse as usize)).qwOffset =
                (*avimuxin).ix_off as DWORDLONG;
            (*core::ptr::addr_of_mut!((*(*avimuxin).indx).aIndex[0]).add((*(*avimuxin).indx).nEntriesInUse as usize)).dwSize =
                core::mem::size_of::<[BYTE; 32032]>() as DWORD;
            (*core::ptr::addr_of_mut!((*(*avimuxin).indx).aIndex[0]).add((*(*avimuxin).indx).nEntriesInUse as usize)).dwDuration =
                (AVISTDINDEX_ENTRIES as u32);
            (*(*avimuxin).indx).nEntriesInUse = (*(*avimuxin).indx).nEntriesInUse.wrapping_add(1);

            memset(
                (*(*avimuxin).ix).aIndex.as_mut_ptr() as *mut core::ffi::c_void,
                0,
                (core::mem::size_of::<[AVISTDINDEX_ENTRY; 1]>() as size_t)
                    .wrapping_mul((*(*avimuxin).ix).nEntriesInUse as size_t),
            );
            (*(*avimuxin).ix).nEntriesInUse = 0;
            (*(*avimuxin).ix).qwBaseOffset = 0;

            (*avimuxin).ix_off = (*avimux).size;
            (*avimux).size = ((*avimux).size as core::ffi::c_ulonglong).wrapping_add(
                core::mem::size_of::<[BYTE; 32032]>() as usize as core::ffi::c_ulonglong,
            ) as core::ffi::c_int;
        }

        if *head_prev == (*avimuxin).samples_head {
            (*avimuxin).samples_head = core::ptr::null_mut::<IMediaSample>();
        } else {
            *head_prev = *prev;
        }

        (*avimuxin).stream_time += (*avimuxin).strh.dwScale as LONGLONG;
        (*avimuxin).strh.dwLength = (*avimuxin).strh.dwLength.wrapping_add(1);
        if flags & AM_SAMPLE_TIMEDISCONTINUITY == 0 {
            if (*(*avimuxin).ix).qwBaseOffset == 0 {
                (*(*avimuxin).ix).qwBaseOffset = (*avimux).size as DWORDLONG;
            }
            (*core::ptr::addr_of_mut!((*(*avimuxin).ix).aIndex[0]).add((*(*avimuxin).ix).nEntriesInUse as usize)).dwOffset =
                ((*avimux).size as usize)
                    .wrapping_add(core::mem::size_of::<RIFFCHUNK>() as usize)
                    .wrapping_sub((*(*avimuxin).ix).qwBaseOffset as usize) as DWORD;

            hr = out_seek(avimux, (*avimux).size);
            if hr < 0 {
                IMediaSample_Release(sample);
                return hr;
            }
        }
        (*core::ptr::addr_of_mut!((*(*avimuxin).ix).aIndex[0]).add((*(*avimuxin).ix).nEntriesInUse as usize)).dwSize = size
            | (if flags & AM_SAMPLE_SPLICEPOINT != 0 {
                0
            } else {
                AVISTDINDEX_DELTAFRAME
            }) as DWORD;
        (*(*avimuxin).ix).nEntriesInUse = (*(*avimuxin).ix).nEntriesInUse.wrapping_add(1);

        rf.fcc = FCC!(
            '0' as i32 + (*avimuxin).stream_id / 10,
            '0' as i32 + (*avimuxin).stream_id % 10,
            'd' as i32,
            if flags & AM_SAMPLE_SPLICEPOINT != 0 {
                'b' as i32
            } else {
                'c' as i32
            },
        );
        rf.cb = size;

        hr = idx1_add_entry(
            avimux,
            rf.fcc as DWORD,
            if flags & AM_SAMPLE_SPLICEPOINT != 0 {
                AVIIF_KEYFRAME
            } else {
                0
            },
            if flags & AM_SAMPLE_TIMEDISCONTINUITY != 0 {
                (*(*avimux)
                    .idx1
                    .offset(((*avimux).idx1_entries - 1) as isize))
                .dwChunkOffset
            } else {
                (*avimux).size as DWORD
            },
            size,
        );
        if hr < 0 {
            IMediaSample_Release(sample);
            return hr;
        }

        if flags & AM_SAMPLE_TIMEDISCONTINUITY == 0 {
            hr = out_write(
                avimux,
                &raw mut rf as *const core::ffi::c_void,
                core::mem::size_of::<RIFFCHUNK>() as core::ffi::c_int,
            );
            if hr < 0 {
                IMediaSample_Release(sample);
                return hr;
            }
            hr = out_write(avimux, data as *const core::ffi::c_void, size as core::ffi::c_int);
            if hr < 0 {
                IMediaSample_Release(sample);
                return hr;
            }
            flags = 0;
            hr = out_write(
                avimux,
                &raw mut flags as *const core::ffi::c_void,
                (ALIGN!(rf.cb) - rf.cb) as core::ffi::c_int,
            );
            if hr < 0 {
                IMediaSample_Release(sample);
                return hr;
            }
        }
        IMediaSample_Release(sample);
    }
    return S_OK;
}

unsafe extern "C" fn queue_sample(
    avimux: *mut AviMux,
    avimuxin: *mut AviMuxIn,
    sample: *mut IMediaSample,
) -> HRESULT {
    let mut prev: *mut *mut IMediaSample = core::ptr::null_mut::<*mut IMediaSample>();
    let mut head_prev: *mut *mut IMediaSample = core::ptr::null_mut::<*mut IMediaSample>();
    let mut hr: HRESULT;

    hr = IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(prev) as *mut *mut BYTE);
    if hr < 0 {
        return hr;
    }
    prev = prev.offset(-1);

    if !(*avimuxin).samples_head.is_null() {
        hr = IMediaSample_GetPointer(
            (*avimuxin).samples_head,
            core::ptr::addr_of_mut!(head_prev) as *mut *mut BYTE,
        );
        if hr < 0 {
            return hr;
        }
        head_prev = head_prev.offset(-1);

        *prev = *head_prev;
        *head_prev = sample;
    } else {
        *prev = sample;
    }
    (*avimuxin).samples_head = sample;
    IMediaSample_AddRef(sample);

    return flush_queue(avimux, avimuxin, (FALSE) as BOOL);
}

unsafe extern "C" fn avi_mux_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let This: *mut AviMux = impl_from_strmbase_filter(iface);
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;

    if !(*This).stream.is_null() {
        let mut dmlh: AVIEXTHEADER = core::mem::zeroed();
        let mut rc: RIFFCHUNK = core::mem::zeroed();
        let mut rl: RIFFLIST = core::mem::zeroed();
        let mut idx1_off: ::core::ffi::c_int = 0;
        let mut empty_stream: ::core::ffi::c_int = 0;

        empty_stream = (*This).cur_stream;
        i = empty_stream + 1;
        loop {
            if i >= (*This).input_pin_no - 1 {
                i = 0;
            }
            if i == empty_stream {
                break;
            }
            (*This).cur_stream = i;
            hr = flush_queue(
                This,
                (*This).in_[(*This).cur_stream as usize],
                (TRUE) as BOOL,
            );
            if hr < 0 {
                return hr;
            }
            i += 1;
        }

        idx1_off = (*This).size;
        rc.fcc = 0x31786469 as FOURCC; // ckidAVIOLDINDEX ('idx1')
        rc.cb = ((*This).idx1_entries as usize)
            .wrapping_mul(::core::mem::size_of::<AVIINDEXENTRY>() as usize)
            as DWORD;
        hr = out_write(
            This,
            &raw mut rc as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RIFFCHUNK>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }
        hr = out_write(
            This,
            (*This).idx1 as *const ::core::ffi::c_void,
            ((*This).idx1_entries as usize)
                .wrapping_mul(::core::mem::size_of::<AVIINDEXENTRY>() as usize)
                as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }
        /* native writes 8 '\0' characters after the end of RIFF data */
        i = 0;
        hr = out_write(
            This,
            &raw mut i as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }
        hr = out_write(
            This,
            &raw mut i as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }

        i = 0;
        while i < (*This).input_pin_no {
            if !(*(*This).in_[i as usize]).pin.pin.peer.is_null() {
                hr = out_seek(This, (*(*This).in_[i as usize]).ix_off);
                if hr < 0 {
                    return hr;
                }

                // `aIndex` is a variable-length tail (AVISUPERINDEX_ENTRIES live in indx_data)
                // that bindgen declares `[_; 1]`: index it through a raw pointer, as the
                // other aIndex sites here do, or entry 1+ is a bounds-check panic.
                let avimuxin = (*This).in_[i as usize];
                let indx = (*avimuxin).indx;
                let n = (*indx).nEntriesInUse as usize;
                let entries = core::ptr::addr_of_mut!((*indx).aIndex)
                    .cast::<_avisuperindex__avisuperindex_entry>();
                let cur = entries.add(n);
                (*cur).qwOffset = (*avimuxin).ix_off as DWORDLONG;
                (*cur).dwSize = ::core::mem::size_of_val(&(*avimuxin).ix_data) as DWORD;
                (*cur).dwDuration = (*avimuxin).strh.dwLength;
                if n != 0 {
                    (*cur).dwDuration =
                        (*cur).dwDuration.wrapping_sub((*entries.add(n - 1)).dwDuration);
                }
                (*(*(*This).in_[i as usize]).indx).nEntriesInUse =
                    (*(*(*This).in_[i as usize]).indx).nEntriesInUse.wrapping_add(1);
                hr = out_write(
                    This,
                    (*(*This).in_[i as usize]).ix as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[BYTE; 32032]>() as ::core::ffi::c_int,
                );
                if hr < 0 {
                    return hr;
                }
            }
            i += 1;
        }

        hr = out_seek(This, 0);
        if hr < 0 {
            return hr;
        }

        rl.fcc = FCC!('R' as i32, 'I' as i32, 'F' as i32, 'F' as i32);
        rl.cb = ((*This).size as usize)
            .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
            .wrapping_sub(
                (2 as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize),
            ) as DWORD;
        rl.fccListType = FCC!('A' as i32, 'V' as i32, 'I' as i32, ' ' as i32);
        hr = out_write(
            This,
            &raw mut rl as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RIFFLIST>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }

        rl.fcc = FCC!('L' as i32, 'I' as i32, 'S' as i32, 'T' as i32);
        rl.cb = ((*This).movi_off as usize)
            .wrapping_sub(::core::mem::size_of::<RIFFLIST>() as usize)
            .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
            as DWORD;
        rl.fccListType = FCC!('h' as i32, 'd' as i32, 'r' as i32, 'l' as i32);
        hr = out_write(
            This,
            &raw mut rl as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RIFFLIST>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }

        /* FIXME: set This->avih.dwMaxBytesPerSec value */
        (*This).avih.dwTotalFrames = (((*This).stop - (*This).start)
            / 10
            / (*This).avih.dwMicroSecPerFrame as REFERENCE_TIME)
            as DWORD;
        hr = out_write(
            This,
            &raw mut (*This).avih as *const ::core::ffi::c_void,
            ::core::mem::size_of::<AVIMAINHEADER>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }

        i = 0;
        while i < (*This).input_pin_no {
            if !(*(*This).in_[i as usize]).pin.pin.peer.is_null() {
                rl.cb = (::core::mem::size_of::<FOURCC>() as usize)
                    .wrapping_add(::core::mem::size_of::<AVISTREAMHEADER>() as usize)
                    .wrapping_add(::core::mem::size_of::<RIFFCHUNK>() as usize)
                    .wrapping_add((*(*(*This).in_[i as usize]).strf).cb as usize)
                    .wrapping_add(::core::mem::size_of::<[BYTE; 32032]>() as usize)
                    as DWORD;
                rl.fccListType = 0x5453494C as FOURCC; // ckidSTREAMLIST ('LIST')
                hr = out_write(
                    This,
                    &raw mut rl as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<RIFFLIST>() as ::core::ffi::c_int,
                );
                if hr < 0 {
                    return hr;
                }

                hr = out_write(
                    This,
                    &raw mut (*(*This).in_[i as usize]).strh as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<AVISTREAMHEADER>() as ::core::ffi::c_int,
                );
                if hr < 0 {
                    return hr;
                }

                hr = out_write(
                    This,
                    (*(*This).in_[i as usize]).strf as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<RIFFCHUNK>() as usize)
                        .wrapping_add((*(*(*This).in_[i as usize]).strf).cb as usize)
                        as ::core::ffi::c_int,
                );
                if hr < 0 {
                    return hr;
                }

                hr = out_write(
                    This,
                    (*(*This).in_[i as usize]).indx as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[BYTE; 32032]>() as ::core::ffi::c_int,
                );
                if hr < 0 {
                    return hr;
                }
            }
            i += 1;
        }

        rl.cb = (::core::mem::size_of::<AVIEXTHEADER>() as usize)
            .wrapping_add(::core::mem::size_of::<FOURCC>() as usize)
            as DWORD;
        rl.fccListType = 0x6C6D646F as FOURCC; // ckidODML ('odml')
        hr = out_write(
            This,
            &raw mut rl as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RIFFLIST>() as ::core::ffi::c_int,
        );
        if hr < 0 {
            return hr;
        }

        memset(
            &raw mut dmlh as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<AVIEXTHEADER>() as usize,
        );
        dmlh.fcc = 0x686C6D64 as FOURCC; // ckidAVIEXTHEADER ('dmlh')
        dmlh.cb = (::core::mem::size_of::<AVIEXTHEADER>() as usize)
            .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
            as DWORD;
        dmlh.dwGrandFrames =
            (*(*This).in_[0 as usize]).strh.dwLength;
        hr = out_write(
            This,
            &raw mut dmlh as *const ::core::ffi::c_void,
            ::core::mem::size_of::<AVIEXTHEADER>() as ::core::ffi::c_int,
        );

        rl.cb = ((idx1_off - (*This).movi_off) as usize)
            .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
            as DWORD;
        rl.fccListType = 0x69766F6D as FOURCC; // 'movi'
        out_write(
            This,
            &raw mut rl as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RIFFLIST>() as ::core::ffi::c_int,
        );
        out_flush(This);

        IStream_Release((*This).stream);
        (*This).stream = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "C" fn avi_mux_init_stream(mut iface: *mut strmbase_filter) -> HRESULT {
    let mut This: *mut AviMux = impl_from_strmbase_filter(iface);
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut stream_id: ::core::ffi::c_int = 0;

    if (*This).mode != INTERLEAVE_FULL {
        return E_NOTIMPL;
    }

    i = 0;
    while i < (*This).input_pin_no {
        let mut ms: *mut IMediaSeeking = ::core::ptr::null_mut::<IMediaSeeking>();
        let mut cur: LONGLONG = 0;
        let mut stop: LONGLONG = 0;
        'body: {
            if (*(*This).in_[i as usize]).pin.pin.peer.is_null() {
                break 'body;
            }
            hr = IPin_QueryInterface(
                (*(*This).in_[i as usize]).pin.pin.peer,
                &raw const IID_IMediaSeeking,
                &raw mut ms as *mut *mut ::core::ffi::c_void,
            );
            if hr < 0 {
                break 'body;
            }
            hr = IMediaSeeking_GetPositions(ms, &raw mut cur, &raw mut stop);
            if hr < 0 {
                IMediaSeeking_Release(ms);
                break 'body;
            }
            IMediaSeeking_Release(ms);
        }
        i += 1;
    }

    if !(*This).source.pMemInputPin.is_null() {
        hr = IMemInputPin_QueryInterface(
            (*This).source.pMemInputPin,
            &raw const IID_IStream,
            &raw mut (*This).stream as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            return hr;
        }
    }

    (*This).idx1_entries = 0;
    if (*This).idx1_size == 0 {
        (*This).idx1_size = 1024;
        (*This).idx1 = malloc(
            (::core::mem::size_of::<AVIINDEXENTRY>() as usize)
                .wrapping_mul((*This).idx1_size as usize),
        ) as *mut AVIINDEXENTRY;
        if (*This).idx1.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    (*This).size = (3 as usize)
        .wrapping_mul(::core::mem::size_of::<RIFFLIST>() as usize)
        .wrapping_add(::core::mem::size_of::<AVIMAINHEADER>() as usize)
        .wrapping_add(::core::mem::size_of::<AVIEXTHEADER>() as usize)
        as ::core::ffi::c_int;
    (*This).start = -(1) as REFERENCE_TIME;
    (*This).stop = -(1) as REFERENCE_TIME;
    memset(
        &raw mut (*This).avih as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<AVIMAINHEADER>() as usize,
    );

    i = 0;
    while i < (*This).input_pin_no {
        'body: {
            if (*(*This).in_[i as usize]).pin.pin.peer.is_null() {
                break 'body;
            }

            (*This).avih.dwStreams = (*This).avih.dwStreams.wrapping_add(1);
            (*This).size = ((*This).size as ::core::ffi::c_ulonglong).wrapping_add(
                (::core::mem::size_of::<RIFFLIST>() as usize)
                    .wrapping_add(::core::mem::size_of::<AVISTREAMHEADER>() as usize)
                    .wrapping_add(::core::mem::size_of::<RIFFCHUNK>() as usize)
                    .wrapping_add((*(*(*This).in_[i as usize]).strf).cb as usize)
                    .wrapping_add(::core::mem::size_of::<[BYTE; 32032]>() as usize)
                    as ::core::ffi::c_ulonglong,
            ) as ::core::ffi::c_int;

            (*(*This).in_[i as usize]).strh.dwScale = MulDiv(
                (*(*This).in_[i as usize]).avg_time_per_frame as ::core::ffi::c_int,
                (*This).interleave as ::core::ffi::c_int,
                10000000,
            ) as DWORD;
            (*(*This).in_[i as usize]).strh.dwRate = (*This).interleave as DWORD;

            hr = IMemAllocator_Commit((*(*This).in_[i as usize]).pin.pAllocator);
            if hr < 0 {
                if !(*This).stream.is_null() {
                    IStream_Release((*This).stream);
                    (*This).stream = ::core::ptr::null_mut::<IStream>();
                }
                return hr;
            }
        }
        i += 1;
    }

    (*This).movi_off = (*This).size;
    (*This).size = ((*This).size as ::core::ffi::c_ulonglong).wrapping_add(
        ::core::mem::size_of::<RIFFLIST>() as usize as ::core::ffi::c_ulonglong,
    ) as ::core::ffi::c_int;

    idx1_add_entry(
        This,
        FCC!('7', 'F', 'x', 'x'),
        0,
        ((*This).movi_off as usize)
            .wrapping_add(::core::mem::size_of::<RIFFLIST>() as usize)
            as DWORD,
        0,
    );

    stream_id = 0;
    i = 0;
    while i < (*This).input_pin_no {
        'body: {
            if (*(*This).in_[i as usize]).pin.pin.peer.is_null() {
                break 'body;
            }

            (*(*This).in_[i as usize]).ix_off = (*This).size;
            (*This).size = ((*This).size as ::core::ffi::c_ulonglong).wrapping_add(
                ::core::mem::size_of::<[BYTE; 32032]>() as usize as ::core::ffi::c_ulonglong,
            ) as ::core::ffi::c_int;

            (*(*(*This).in_[i as usize]).ix).fcc = FCC!(
                'i' as i32,
                'x' as i32,
                '0' as i32 + stream_id / 10,
                '0' as i32 + stream_id % 10,
            ) as FOURCC;
            (*(*(*This).in_[i as usize]).ix).cb = (::core::mem::size_of::<[BYTE; 32032]>()
                as usize)
                .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
                as UINT;
            (*(*(*This).in_[i as usize]).ix).wLongsPerEntry = 2 as WORD;
            (*(*(*This).in_[i as usize]).ix).bIndexSubType = 0 as BYTE;
            (*(*(*This).in_[i as usize]).ix).bIndexType = AVI_INDEX_OF_CHUNKS as BYTE;
            (*(*(*This).in_[i as usize]).ix).dwChunkId = FCC!(
                '0' as i32 + stream_id / 10,
                '0' as i32 + stream_id % 10,
                'd' as i32,
                'b' as i32,
            ) as DWORD;
            (*(*(*This).in_[i as usize]).ix).qwBaseOffset = 0 as DWORDLONG;

            (*(*(*This).in_[i as usize]).indx).fcc = ckidAVISUPERINDEX as FOURCC;
            (*(*(*This).in_[i as usize]).indx).cb = (::core::mem::size_of::<[BYTE; 32032]>()
                as usize)
                .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
                as UINT;
            (*(*(*This).in_[i as usize]).indx).wLongsPerEntry = 4 as WORD;
            (*(*(*This).in_[i as usize]).indx).bIndexSubType = 0 as BYTE;
            (*(*(*This).in_[i as usize]).indx).bIndexType = AVI_INDEX_OF_INDEXES as BYTE;
            (*(*(*This).in_[i as usize]).indx).dwChunkId =
                (*(*(*This).in_[i as usize]).ix).dwChunkId;
            let fresh_stream_id = stream_id;
            stream_id += 1;
            (*(*This).in_[i as usize]).stream_id = fresh_stream_id;
        }
        i += 1;
    }

    (*This).buf_pos = 0;
    (*This).out_pos = 0;

    (*This).avih.fcc = ckidMAINAVIHEADER as FOURCC;
    (*This).avih.cb = (::core::mem::size_of::<AVIMAINHEADER>() as usize)
        .wrapping_sub(::core::mem::size_of::<RIFFCHUNK>() as usize)
        as DWORD;
    /* TODO: Use first video stream */
    (*This).avih.dwMicroSecPerFrame = ((*(*This).in_[0 as usize])
        .avg_time_per_frame
        / 10 as REFERENCE_TIME) as DWORD;
    (*This).avih.dwPaddingGranularity = 1 as DWORD;
    (*This).avih.dwFlags = (AVIF_TRUSTCKTYPE | AVIF_HASINDEX) as DWORD;
    (*This).avih.dwWidth = (*((*(*(*This).in_[0 as usize]).strf)
        .data
        .as_ptr() as *const BITMAPINFOHEADER))
        .biWidth as DWORD;
    (*This).avih.dwHeight = (*((*(*(*This).in_[0 as usize]).strf)
        .data
        .as_ptr() as *const BITMAPINFOHEADER))
        .biHeight as DWORD;

    return S_OK;
}

unsafe extern "C" fn impl_from_IConfigAviMux(mut iface: *mut IConfigAviMux) -> *mut AviMux {
    return (iface as *mut u8).sub(core::mem::offset_of!(AviMux, IConfigAviMux_iface)) as *mut AviMux;
}

unsafe extern "system" fn ConfigAviMux_QueryInterface(
    iface: *mut IConfigAviMux,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut AviMux = impl_from_IConfigAviMux(iface);
    return IBaseFilter_QueryInterface(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), riid, ppv);
}

unsafe extern "system" fn ConfigAviMux_AddRef(iface: *mut IConfigAviMux) -> ULONG {
    let This: *mut AviMux = impl_from_IConfigAviMux(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn ConfigAviMux_Release(iface: *mut IConfigAviMux) -> ULONG {
    let mut This: *mut AviMux = impl_from_IConfigAviMux(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}
unsafe extern "system" fn ConfigAviMux_SetMasterStream(iface: *mut IConfigAviMux, iStream: LONG) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigAviMux(iface);
    WINE_FIXME!("filter %p, index %ld, stub!\n", This, iStream);
    return E_NOTIMPL;
}

unsafe extern "system" fn ConfigAviMux_GetMasterStream(
    mut iface: *mut IConfigAviMux,
    mut pStream: *mut LONG,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigAviMux(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pStream);
    return E_NOTIMPL;
}
unsafe extern "system" fn ConfigAviMux_SetOutputCompatibilityIndex(
    mut iface: *mut IConfigAviMux,
    mut fOldIndex: BOOL,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigAviMux(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, fOldIndex);
    return E_NOTIMPL;
}

unsafe extern "system" fn ConfigAviMux_GetOutputCompatibilityIndex(
    iface: *mut IConfigAviMux,
    pfOldIndex: *mut BOOL,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigAviMux(iface);
    FIXME!("(%p)->(%p)\n", This, pfOldIndex);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IConfigInterleaving(iface: *mut IConfigInterleaving) -> *mut AviMux {
    return CONTAINING_RECORD!(iface, AviMux, IConfigInterleaving_iface);
}

unsafe extern "system" fn ConfigInterleaving_QueryInterface(
    iface: *mut IConfigInterleaving,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut AviMux = impl_from_IConfigInterleaving(iface);
    return IBaseFilter_QueryInterface(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), riid, ppv);
}

unsafe extern "system" fn ConfigInterleaving_AddRef(iface: *mut IConfigInterleaving) -> ULONG {
    let mut This: *mut AviMux = impl_from_IConfigInterleaving(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn ConfigInterleaving_Release(iface: *mut IConfigInterleaving) -> ULONG {
    let mut This: *mut AviMux = impl_from_IConfigInterleaving(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn ConfigInterleaving_put_Mode(
    iface: *mut IConfigInterleaving,
    mode: InterleavingMode,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigInterleaving(iface);

    TRACE!("(%p)->(%d)\n", This, mode as ::core::ffi::c_uint);

    if mode as ::core::ffi::c_uint > INTERLEAVE_NONE_BUFFERED as ::core::ffi::c_uint {
        return E_INVALIDARG;
    }

    if (*This).mode as ::core::ffi::c_uint != mode as ::core::ffi::c_uint {
        if !(*This).source.pin.peer.is_null() {
            let mut hr: HRESULT = IFilterGraph_Reconnect(
                (*This).filter.graph,
                core::ptr::addr_of_mut!((*This).source.pin.IPin_iface),
            );
            if hr < 0 {
                return hr;
            }
        }

        (*This).mode = mode;
    }

    return S_OK;
}

unsafe extern "system" fn ConfigInterleaving_get_Mode(
    iface: *mut IConfigInterleaving,
    pMode: *mut InterleavingMode,
) -> HRESULT {
    let This: *mut AviMux = impl_from_IConfigInterleaving(iface);
    let _ = This;
    let _ = pMode;
    return E_NOTIMPL;
}

unsafe extern "system" fn ConfigInterleaving_put_Interleaving(iface: *mut IConfigInterleaving, prtInterleave: *const REFERENCE_TIME, prtPreroll: *const REFERENCE_TIME) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigInterleaving(iface);

    if !prtInterleave.is_null() {
        (*This).interleave = *prtInterleave;
    }
    if !prtPreroll.is_null() {
        (*This).preroll = *prtPreroll;
    }
    return S_OK;
}
unsafe extern "system" fn ConfigInterleaving_get_Interleaving(
    mut iface: *mut IConfigInterleaving,
    mut prtInterleave: *mut REFERENCE_TIME,
    mut prtPreroll: *mut REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IConfigInterleaving(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, prtInterleave, prtPreroll);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IMediaSeeking(iface: *mut IMediaSeeking) -> *mut AviMux {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AviMux, IMediaSeeking_iface)) as *mut AviMux;
}

unsafe extern "system" fn MediaSeeking_QueryInterface(
    iface: *mut IMediaSeeking,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return IBaseFilter_QueryInterface(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), riid, ppv);
}

unsafe extern "system" fn MediaSeeking_AddRef(iface: *mut IMediaSeeking) -> ULONG {
    let This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return IBaseFilter_AddRef(&raw mut (*This).filter.IBaseFilter_iface);
}

unsafe extern "system" fn MediaSeeking_Release(iface: *mut IMediaSeeking) -> ULONG {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn MediaSeeking_GetCapabilities(
    iface: *mut IMediaSeeking,
    pCapabilities: *mut DWORD,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pCapabilities);
    return E_NOTIMPL;
}
unsafe extern "system" fn MediaSeeking_CheckCapabilities(
    mut iface: *mut IMediaSeeking,
    mut pCapabilities: *mut DWORD,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    TRACE!("(%p)->(%p)\n", This, pCapabilities);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_IsFormatSupported(
    iface: *mut IMediaSeeking,
    pFormat: *const GUID,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_guid(pFormat));
    return E_NOTIMPL;
}
unsafe extern "system" fn MediaSeeking_QueryPreferredFormat(
    iface: *mut IMediaSeeking,
    pFormat: *mut GUID,
) -> HRESULT {
    let This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetTimeFormat(
    iface: *mut IMediaSeeking,
    pFormat: *mut GUID,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pFormat);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_IsUsingTimeFormat(
    iface: *mut IMediaSeeking,
    pFormat: *const GUID,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_guid(pFormat));
    return E_NOTIMPL;
}
unsafe extern "system" fn MediaSeeking_SetTimeFormat(
    mut iface: *mut IMediaSeeking,
    mut pFormat: *const GUID,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_guid(pFormat as *const _GUID));
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetDuration(
    iface: *mut IMediaSeeking,
    pDuration: *mut LONGLONG,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pDuration);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetStopPosition(iface: *mut IMediaSeeking, pStop: *mut LONGLONG) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetCurrentPosition(
    iface: *mut IMediaSeeking,
    pCurrent: *mut LONGLONG,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn MediaSeeking_ConvertTimeFormat(
    iface: *mut IMediaSeeking,
    pTarget: *mut LONGLONG,
    pTargetFormat: *const GUID,
    Source: LONGLONG,
    pSourceFormat: *const GUID,
) -> HRESULT {
    let This: *mut AviMux = impl_from_IMediaSeeking(iface);
    TRACE!(
        "(%p)->(%p %s %s %s)\n",
        This,
        pTarget,
        debugstr_guid(pTargetFormat),
        wine_dbgstr_longlong(Source as u64),
        debugstr_guid(pSourceFormat)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_SetPositions(
    iface: *mut IMediaSeeking,
    pCurrent: *mut LONGLONG,
    dwCurrentFlags: DWORD,
    pStop: *mut LONGLONG,
    dwStopFlags: DWORD,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetPositions(iface: *mut IMediaSeeking, pCurrent: *mut LONGLONG, pStop: *mut LONGLONG) -> HRESULT {
    let This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetAvailable(
    iface: *mut IMediaSeeking,
    pEarliest: *mut LONGLONG,
    pLatest: *mut LONGLONG,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_SetRate(iface: *mut IMediaSeeking, dRate: f64) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    FIXME!("(%p)->(%lf)\n", This, dRate);
    return E_NOTIMPL;
}
unsafe extern "system" fn MediaSeeking_GetRate(iface: *mut IMediaSeeking, pdRate: *mut f64) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pdRate);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaSeeking_GetPreroll(iface: *mut IMediaSeeking, pllPreroll: *mut LONGLONG) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IMediaSeeking(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistMediaPropertyBag(
    mut iface: *mut IPersistMediaPropertyBag,
) -> *mut AviMux {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(AviMux, IPersistMediaPropertyBag_iface),
    ) as *mut AviMux;
}

unsafe extern "system" fn PersistMediaPropertyBag_QueryInterface(
    iface: *mut IPersistMediaPropertyBag,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return IBaseFilter_QueryInterface(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), riid, ppv);
}

unsafe extern "system" fn PersistMediaPropertyBag_AddRef(iface: *mut IPersistMediaPropertyBag) -> ULONG {
    let mut This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn PersistMediaPropertyBag_Release(iface: *mut IPersistMediaPropertyBag) -> ULONG {
    let mut This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}
unsafe extern "system" fn PersistMediaPropertyBag_GetClassID(
    iface: *mut IPersistMediaPropertyBag,
    pClassID: *mut CLSID,
) -> HRESULT {
    let This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return IBaseFilter_GetClassID(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), pClassID);
}

unsafe extern "system" fn PersistMediaPropertyBag_InitNew(iface: *mut IPersistMediaPropertyBag) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistMediaPropertyBag_Load(iface: *mut IPersistMediaPropertyBag, pPropBag: *mut IMediaPropertyBag, pErrorLog: *mut IErrorLog) -> HRESULT {
    let mut This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistMediaPropertyBag_Save(iface: *mut IPersistMediaPropertyBag, pPropBag: *mut IMediaPropertyBag, fClearDirty: BOOL, fSaveAllProperties: BOOL) -> HRESULT {
    let This: *mut AviMux = impl_from_IPersistMediaPropertyBag(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_ISpecifyPropertyPages(iface: *mut ISpecifyPropertyPages) -> *mut AviMux {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AviMux, ISpecifyPropertyPages_iface)) as *mut AviMux;
}

unsafe extern "system" fn SpecifyPropertyPages_QueryInterface(
    iface: *mut ISpecifyPropertyPages,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_ISpecifyPropertyPages(iface);
    return IBaseFilter_QueryInterface(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), riid, ppv);
}

unsafe extern "system" fn SpecifyPropertyPages_AddRef(iface: *mut ISpecifyPropertyPages) -> ULONG {
    let mut This: *mut AviMux = impl_from_ISpecifyPropertyPages(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn SpecifyPropertyPages_Release(iface: *mut ISpecifyPropertyPages) -> ULONG {
    let mut This: *mut AviMux = impl_from_ISpecifyPropertyPages(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn SpecifyPropertyPages_GetPages(
    iface: *mut ISpecifyPropertyPages,
    pPages: *mut CAUUID,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_ISpecifyPropertyPages(iface);
    TRACE!("(%p)->(%p)\n", This, pPages);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_source_pin(iface: *mut strmbase_pin) -> *mut AviMux {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(AviMux, source.pin))) as *mut AviMux;
}

unsafe extern "C" fn source_query_interface(iface: *mut strmbase_pin, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut AviMux = impl_from_source_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IQualityControl)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IQualityControl_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn source_query_accept(
    mut iface: *mut strmbase_pin,
    mut mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    if IsEqualGUID!(&raw const (*mt).majortype, &raw const GUID_NULL) == false
        && IsEqualGUID!(&raw const (*mt).majortype, &raw const MEDIATYPE_Stream) == false
    {
        return S_FALSE;
    }
    if IsEqualGUID!(&raw const (*mt).subtype, &raw const GUID_NULL) == false
        && IsEqualGUID!(&raw const (*mt).subtype, &raw const MEDIASUBTYPE_Avi) == false
    {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "system" fn AviMuxOut_AttemptConnection(
    iface: *mut strmbase_source,
    pReceivePin: *mut IPin,
    pmt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let mut filter: *mut AviMux = impl_from_source_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut dir: PIN_DIRECTION = core::mem::zeroed();
    let mut i: u32;
    let mut hr: HRESULT;

    hr = IPin_QueryDirection(pReceivePin, core::ptr::addr_of_mut!(dir));
    if hr == S_OK && dir != PINDIR_INPUT {
        return VFW_E_INVALID_DIRECTION;
    }

    hr = BaseOutputPinImpl_AttemptConnection(iface, pReceivePin, pmt);
    if hr < 0 {
        return hr;
    }

    i = 0;
    while i < (*filter).input_pin_no as u32 {
        if !(*(*filter).in_[i as usize]).pin.pin.peer.is_null() {
            hr = IFilterGraph_Reconnect(
                (*filter).filter.graph,
                core::ptr::addr_of_mut!((*(*filter).in_[i as usize]).pin.pin.IPin_iface),
            );
            if hr < 0 {
                IPin_Disconnect(core::ptr::addr_of_mut!((*iface).pin.IPin_iface));
                break;
            }
        }
        i = i.wrapping_add(1);
    }

    return hr;
}

unsafe extern "C" fn source_get_media_type(
    mut base: *mut strmbase_pin,
    mut iPosition: ::core::ffi::c_uint,
    mut amt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    WINE_TRACE!("(%p)->(%d %p)\n", base, iPosition, amt);
    if iPosition > 0 as ::core::ffi::c_uint {
        return VFW_S_NO_MORE_ITEMS;
    }
    (*amt).majortype = MEDIATYPE_Stream;
    (*amt).subtype = MEDIASUBTYPE_Avi;
    (*amt).bFixedSizeSamples = TRUE as BOOL;
    (*amt).bTemporalCompression = FALSE as BOOL;
    (*amt).lSampleSize = 1 as ULONG;
    (*amt).formattype = GUID_NULL as GUID;
    (*amt).pUnk = ::core::ptr::null_mut::<IUnknown>();
    (*amt).cbFormat = 0 as ULONG;
    (*amt).pbFormat = ::core::ptr::null_mut::<BYTE>();
    return S_OK;
}

unsafe extern "system" fn AviMuxOut_DecideAllocator(
    base: *mut strmbase_source,
    pPin: *mut IMemInputPin,
    pAlloc: *mut *mut IMemAllocator,
) -> HRESULT {
    let mut req: ALLOCATOR_PROPERTIES = ALLOCATOR_PROPERTIES {
        cBuffers: 0,
        cbBuffer: 0,
        cbAlign: 0,
        cbPrefix: 0,
    };
    let mut actual: ALLOCATOR_PROPERTIES = ALLOCATOR_PROPERTIES {
        cBuffers: 0,
        cbBuffer: 0,
        cbAlign: 0,
        cbPrefix: 0,
    };
    let mut hr: HRESULT;

    if {
        hr = CoCreateInstance(
            &raw const CLSID_MemoryAllocator,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER as DWORD,
            &raw const IID_IMemAllocator,
            pAlloc as *mut LPVOID,
        );
        hr
    } < 0
    {
        ERR!("Failed to create allocator, hr %#lx.\n", hr);
        return hr;
    }

    hr = IMemInputPin_GetAllocatorRequirements(pPin, &raw mut req);
    if hr < 0 {
        req.cbAlign = 1 as LONG;
    }
    req.cBuffers = 32 as LONG;
    req.cbBuffer = 0 as LONG;
    req.cbPrefix = 0 as LONG;

    hr = IMemAllocator_SetProperties(*pAlloc, &raw mut req, &raw mut actual);
    if hr < 0 {
        return hr;
    }

    return IMemInputPin_NotifyAllocator(pPin, *pAlloc, (TRUE) as BOOL);
}

unsafe extern "C" fn impl_from_out_IQualityControl(iface: *mut IQualityControl) -> *mut AviMux {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AviMux, IQualityControl_iface)) as *mut AviMux;
}

unsafe extern "system" fn AviMuxOut_QualityControl_QueryInterface(
    iface: *mut IQualityControl,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_out_IQualityControl(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*This).source.pin.IPin_iface), riid, ppv);
}

unsafe extern "system" fn AviMuxOut_QualityControl_AddRef(iface: *mut IQualityControl) -> ULONG {
    let mut This: *mut AviMux = impl_from_out_IQualityControl(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AviMuxOut_QualityControl_Release(iface: *mut IQualityControl) -> ULONG {
    let mut This: *mut AviMux = impl_from_out_IQualityControl(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}
unsafe extern "system" fn AviMuxOut_QualityControl_Notify(
    mut iface: *mut IQualityControl,
    mut sender: *mut IBaseFilter,
    mut q: Quality,
) -> HRESULT {
    let mut filter: *mut AviMux = impl_from_out_IQualityControl(iface);
    WINE_FIXME!("filter %p, sender %p, type %#x, proportion %ld, late %s, timestamp %s, stub!\n", filter, sender, q.Type as ::core::ffi::c_uint, q.Proportion, wine_dbgstr_longlong(q.Late as ULONGLONG), wine_dbgstr_longlong(q.TimeStamp as ULONGLONG));
    return E_NOTIMPL;
}

unsafe extern "system" fn AviMuxOut_QualityControl_SetSink(
    iface: *mut IQualityControl,
    piqc: *mut IQualityControl,
) -> HRESULT {
    let mut This: *mut AviMux = impl_from_out_IQualityControl(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_sink_from_strmbase_pin(mut iface: *mut strmbase_pin) -> *mut AviMuxIn {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AviMuxIn, pin.pin)) as *mut AviMuxIn;
}

unsafe extern "C" fn sink_query_interface(
    iface: *mut strmbase_pin,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let pin: *mut AviMuxIn = impl_sink_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMStreamControl)) != false {
        *out = core::ptr::addr_of_mut!((*pin).IAMStreamControl_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*pin).pin.IMemInputPin_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPropertyBag)) != false {
        *out = core::ptr::addr_of_mut!((*pin).IPropertyBag_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IQualityControl)) != false {
        *out = core::ptr::addr_of_mut!((*pin).IQualityControl_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn sink_query_accept(base: *mut strmbase_pin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    if IsEqualIID!(core::ptr::addr_of!((*pmt).majortype), core::ptr::addr_of!(MEDIATYPE_Audio)) != 0
        && IsEqualIID!(core::ptr::addr_of!((*pmt).formattype), core::ptr::addr_of!(FORMAT_WaveFormatEx)) != 0
    {
        return S_OK;
    }
    if IsEqualIID!(core::ptr::addr_of!((*pmt).majortype), core::ptr::addr_of!(MEDIATYPE_Interleaved)) != 0
        && IsEqualIID!(core::ptr::addr_of!((*pmt).formattype), core::ptr::addr_of!(FORMAT_DvInfo)) != 0
    {
        return S_OK;
    }
    if IsEqualIID!(core::ptr::addr_of!((*pmt).majortype), core::ptr::addr_of!(MEDIATYPE_Video)) != 0
        && (IsEqualIID!(core::ptr::addr_of!((*pmt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo)) != 0
            || IsEqualIID!(core::ptr::addr_of!((*pmt).formattype), core::ptr::addr_of!(FORMAT_DvInfo)) != 0)
    {
        return S_OK;
    }
    return S_FALSE;
}

unsafe extern "system" fn AviMuxIn_Receive(base: *mut strmbase_sink, pSample: *mut IMediaSample) -> HRESULT {
    let mut avimux: *mut AviMux = impl_from_strmbase_filter((*base).pin.filter as *mut strmbase_filter);
    let mut avimuxin: *mut AviMuxIn = (base as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(AviMuxIn, pin) as ULONG_PTR)
        as *mut AviMuxIn;
    let mut start: REFERENCE_TIME = 0;
    let mut stop: REFERENCE_TIME = 0;
    let mut sample: *mut IMediaSample = ::core::ptr::null_mut::<IMediaSample>();
    let mut frames_no: ::core::ffi::c_int = 0;
    let mut ms2: *mut IMediaSample2 = ::core::ptr::null_mut::<IMediaSample2>();
    let mut frame: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut buf: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut max_size: DWORD = 0;
    let mut size: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut hr: HRESULT = 0;

    TRACE!(
        "pin %p, pSample %p.\n",
        avimuxin,
        pSample
    );

    hr = IMediaSample_QueryInterface(
        pSample,
        &raw const IID_IMediaSample2,
        &raw mut ms2 as *mut *mut ::core::ffi::c_void,
    );
    if hr >= 0 {
        let mut props: AM_SAMPLE2_PROPERTIES = tagAM_SAMPLE2_PROPERTIES {
            cbData: 0,
            dwTypeSpecificFlags: 0,
            dwSampleFlags: 0,
            lActual: 0,
            tStart: 0,
            tStop: 0,
            dwStreamId: 0,
            pMediaType: ::core::ptr::null_mut::<AM_MEDIA_TYPE>(),
            pbBuffer: ::core::ptr::null_mut::<BYTE>(),
            cbBuffer: 0,
        };
        memset(
            &raw mut props as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<AM_SAMPLE2_PROPERTIES>() as size_t,
        );
        hr = IMediaSample2_GetProperties(
            ms2,
            ::core::mem::size_of::<AM_SAMPLE2_PROPERTIES>() as DWORD,
            &raw mut props as *mut BYTE,
        );
        IMediaSample2_Release(ms2);
        if hr < 0 {
            return hr;
        }

        flags = props.dwSampleFlags;
        frame = props.pbBuffer;
        size = props.lActual as DWORD;
    } else {
        flags = (if IMediaSample_IsSyncPoint(pSample) == S_OK {
            AM_SAMPLE_SPLICEPOINT as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as DWORD;
        hr = IMediaSample_GetPointer(pSample, &raw mut frame);
        if hr < 0 {
            return hr;
        }
        size = IMediaSample_GetActualDataLength(pSample) as DWORD;
    }

    if (*avimuxin).pin.pin.mt.bTemporalCompression == 0 {
        flags |= AM_SAMPLE_SPLICEPOINT as DWORD;
    }

    hr = IMediaSample_GetTime(pSample, &raw mut start, &raw mut stop);
    if hr < 0 {
        return hr;
    }

    if (*avimuxin).stop > stop {
        return VFW_E_START_TIME_AFTER_END;
    }

    if (*avimux).start == -(1 as REFERENCE_TIME) {
        (*avimux).start = start;
    }
    if (*avimux).stop < stop {
        (*avimux).stop = stop;
    }

    if ((*avimux).avih.dwSuggestedBufferSize as usize)
        < (size
            .wrapping_add(1 as DWORD)
            .wrapping_div(2 as DWORD)
            .wrapping_mul(2 as DWORD) as usize)
            .wrapping_add(::core::mem::size_of::<RIFFCHUNK>() as usize)
    {
        (*avimux).avih.dwSuggestedBufferSize = (size
            .wrapping_add(1 as DWORD)
            .wrapping_div(2 as DWORD)
            .wrapping_mul(2 as DWORD) as usize)
            .wrapping_add(::core::mem::size_of::<RIFFCHUNK>() as usize)
            as DWORD;
    }
    if ((*avimuxin).strh.dwSuggestedBufferSize as usize)
        < (size
            .wrapping_add(1 as DWORD)
            .wrapping_div(2 as DWORD)
            .wrapping_mul(2 as DWORD) as usize)
            .wrapping_add(::core::mem::size_of::<RIFFCHUNK>() as usize)
    {
        (*avimuxin).strh.dwSuggestedBufferSize = (size
            .wrapping_add(1 as DWORD)
            .wrapping_div(2 as DWORD)
            .wrapping_mul(2 as DWORD) as usize)
            .wrapping_add(::core::mem::size_of::<RIFFCHUNK>() as usize)
            as DWORD;
    }

    frames_no = 1 as ::core::ffi::c_int;
    if (*avimuxin).stop != -(1 as REFERENCE_TIME) && start > (*avimuxin).stop {
        frames_no = (frames_no as ::core::ffi::c_double
            + ((start - (*avimuxin).stop) as ::core::ffi::c_double
                / 10000000 as ::core::ffi::c_double
                * (*avimuxin).strh.dwRate as ::core::ffi::c_double
                / (*avimuxin).strh.dwScale as ::core::ffi::c_double
                + 0.5f64)) as ::core::ffi::c_int;
    }
    (*avimuxin).stop = stop;

    loop {
        frames_no -= 1;
        if !(frames_no != 0) {
            break;
        }
        hr = IMemAllocator_GetBuffer(
            (*avimuxin).samples_allocator,
            &raw mut sample,
            ::core::ptr::null_mut::<REFERENCE_TIME>(),
            ::core::ptr::null_mut::<REFERENCE_TIME>(),
            0 as DWORD,
        );
        if hr < 0 {
            return hr;
        }
        hr = IMediaSample_SetActualDataLength(sample, 0 as LONG);
        if hr >= 0 {
            hr = IMediaSample_SetDiscontinuity(sample, (TRUE) as BOOL);
        }
        if hr >= 0 {
            hr = IMediaSample_SetSyncPoint(sample, (FALSE) as BOOL);
        }
        if hr >= 0 {
            hr = queue_sample(avimux, avimuxin, sample);
        }
        IMediaSample_Release(sample);
        if hr < 0 {
            return hr;
        }
    }

    hr = IMemAllocator_GetBuffer(
        (*avimuxin).samples_allocator,
        &raw mut sample,
        ::core::ptr::null_mut::<REFERENCE_TIME>(),
        ::core::ptr::null_mut::<REFERENCE_TIME>(),
        0 as DWORD,
    );
    if hr < 0 {
        return hr;
    }
    max_size = IMediaSample_GetSize(sample) as DWORD;
    if size > max_size {
        size = max_size;
    }
    hr = IMediaSample_SetActualDataLength(sample, size as LONG);
    if hr >= 0 {
        hr = IMediaSample_SetDiscontinuity(sample, (FALSE) as BOOL);
    }
    if hr >= 0 {
        hr = IMediaSample_SetSyncPoint(
            sample,
            (flags & (AM_SAMPLE_SPLICEPOINT as DWORD)) as BOOL,
        );
    }
    if hr >= 0 {
        hr = IMediaSample_GetPointer(sample, &raw mut buf);
    }
    if hr >= 0 {
        memcpy(
            buf as *mut ::core::ffi::c_void,
            frame as *const ::core::ffi::c_void,
            size as size_t,
        );
        hr = queue_sample(avimux, avimuxin, sample);
    }
    IMediaSample_Release(sample);

    return hr;
}

unsafe extern "C" fn avi_mux_sink_connect(
    iface: *mut strmbase_sink,
    peer: *mut IPin,
    pmt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let mut avimuxin: *mut AviMuxIn =
        impl_sink_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut This: *mut AviMux =
        impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    let mut hr: HRESULT = 0;

    if pmt.is_null() {
        return E_POINTER as HRESULT;
    }

    if IsEqualIID!(
        core::ptr::addr_of!((*pmt).majortype),
        core::ptr::addr_of!(MEDIATYPE_Video),
    ) != 0
        && IsEqualIID!(
            core::ptr::addr_of!((*pmt).formattype),
            core::ptr::addr_of!(FORMAT_VideoInfo),
        ) != 0
    {
        let mut req: ALLOCATOR_PROPERTIES = core::mem::zeroed();
        let mut act: ALLOCATOR_PROPERTIES = core::mem::zeroed();
        let mut vih: *mut VIDEOINFOHEADER = core::ptr::null_mut();
        let mut size: core::ffi::c_int;

        vih = (*pmt).pbFormat as *mut VIDEOINFOHEADER;
        (*avimuxin).strh.fcc = ckidSTREAMHEADER as FOURCC;
        (*avimuxin).strh.cb = (core::mem::size_of::<AVISTREAMHEADER>()
            .wrapping_sub(core::mem::offset_of!(AVISTREAMHEADER, fccType)))
            as DWORD;
        (*avimuxin).strh.fccType = streamtypeVIDEO as FOURCC;
        /* FIXME: fccHandler should be set differently */
        (*avimuxin).strh.fccHandler = (if (*vih).bmiHeader.biCompression != 0 {
            (*vih).bmiHeader.biCompression
        } else {
            FCC!(
                'D' as u32 as DWORD,
                'I' as u32 as DWORD,
                'B' as u32 as DWORD,
                ' ' as u32 as DWORD,
            )
        }) as FOURCC;
        (*avimuxin).avg_time_per_frame = (*vih).AvgTimePerFrame;
        (*avimuxin).stop = -(1 as REFERENCE_TIME);

        req.cBuffers = 32 as LONG;
        req.cbBuffer = (*vih).bmiHeader.biSizeImage as LONG;
        req.cbAlign = 1 as LONG;
        req.cbPrefix = core::mem::size_of::<*mut core::ffi::c_void>() as LONG;
        hr = IMemAllocator_SetProperties(
            (*avimuxin).samples_allocator,
            core::ptr::addr_of_mut!(req),
            core::ptr::addr_of_mut!(act),
        );
        if (hr >= 0 as HRESULT) {
            hr = IMemAllocator_Commit((*avimuxin).samples_allocator);
        }
        if (hr < 0 as HRESULT) {
            return hr;
        }

        size = ((*pmt).cbFormat as usize)
            .wrapping_sub(core::mem::offset_of!(VIDEOINFOHEADER, bmiHeader))
            as core::ffi::c_int;
        (*avimuxin).strf = malloc(
            core::mem::size_of::<RIFFCHUNK>()
                + ALIGN!(
                    core::mem::offset_of!(BITMAPINFO, bmiColors)
                        + ((*vih).bmiHeader.biClrUsed as usize)
                            * core::mem::size_of::<RGBQUAD>(),
                ),
        ) as _;
        (*(*avimuxin).strf).fcc = ckidSTREAMFORMAT as FOURCC;
        (*(*avimuxin).strf).cb = (core::mem::offset_of!(BITMAPINFO, bmiColors)
            + ((*vih).bmiHeader.biClrUsed as usize) * core::mem::size_of::<RGBQUAD>())
            as DWORD;
        if (size as DWORD) > (*(*avimuxin).strf).cb {
            size = (*(*avimuxin).strf).cb as core::ffi::c_int;
        }
        memcpy(
            core::ptr::addr_of_mut!((*(*avimuxin).strf).data) as *mut core::ffi::c_void,
            core::ptr::addr_of!((*vih).bmiHeader) as *const core::ffi::c_void,
            size as usize,
        );
    } else {
        return E_NOTIMPL as HRESULT;
    }

    return create_input_pin(This);
}

unsafe extern "C" fn avi_mux_sink_disconnect(iface: *mut strmbase_sink) {
    let avimuxin: *mut AviMuxIn = impl_sink_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut prev: *mut *mut IMediaSample = core::ptr::null_mut();
    let mut cur: *mut IMediaSample;

    IMemAllocator_Decommit((*avimuxin).samples_allocator);
    while !(*avimuxin).samples_head.is_null() {
        cur = (*avimuxin).samples_head;
        if (IMediaSample_GetPointer(cur, core::ptr::addr_of_mut!(prev) as *mut *mut BYTE) < 0) {
            break;
        }
        prev = prev.offset(-1);

        cur = (*avimuxin).samples_head;
        (*avimuxin).samples_head = *prev;
        IMediaSample_Release(cur);

        if cur == (*avimuxin).samples_head {
            (*avimuxin).samples_head = core::ptr::null_mut();
        }
    }
    free((*avimuxin).strf as *mut core::ffi::c_void);
    (*avimuxin).strf = core::ptr::null_mut();
}

unsafe extern "C" fn impl_from_in_IPin(iface: *mut IPin) -> *mut AviMux {
    let pin: *mut strmbase_pin = CONTAINING_RECORD!(iface, strmbase_pin, IPin_iface);
    return impl_from_strmbase_filter((*pin).filter as *mut strmbase_filter);
}

unsafe extern "C" fn AviMuxIn_from_IAMStreamControl(
    mut iface: *mut IAMStreamControl,
) -> *mut AviMuxIn {
    return (iface as usize)
        .wrapping_sub(core::mem::offset_of!(AviMuxIn, IAMStreamControl_iface))
        as *mut AviMuxIn;
}

unsafe extern "system" fn AviMuxIn_AMStreamControl_QueryInterface(
    iface: *mut IAMStreamControl,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IAMStreamControl(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface), riid, ppv);
}
unsafe extern "system" fn AviMuxIn_AMStreamControl_AddRef(iface: *mut IAMStreamControl) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IAMStreamControl(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AviMuxIn_AMStreamControl_Release(iface: *mut IAMStreamControl) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IAMStreamControl(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}
unsafe extern "system" fn AviMuxIn_AMStreamControl_StartAt(
    iface: *mut IAMStreamControl,
    start: *const REFERENCE_TIME,
    cookie: DWORD,
) -> HRESULT {
    // FIXME("iface %p, start %p, cookie %#lx, stub!\n", iface, start, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn AviMuxIn_AMStreamControl_StopAt(
    iface: *mut IAMStreamControl,
    stop: *const REFERENCE_TIME,
    send_extra: BOOL,
    cookie: DWORD,
) -> HRESULT {
    // FIXME("iface %p, stop %p, send_extra %d, cookie %#lx, stub!\n", iface, stop, send_extra, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn AviMuxIn_AMStreamControl_GetInfo(
    iface: *mut IAMStreamControl,
    info: *mut AM_STREAM_INFO,
) -> HRESULT {
    // FIXME("iface %p, info %p, stub!\n", iface, info);
    E_NOTIMPL
}

unsafe extern "C" fn AviMuxIn_from_IMemInputPin(iface: *mut IMemInputPin) -> *mut AviMuxIn {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(AviMuxIn, pin.IMemInputPin_iface) as usize,
    ) as *mut AviMuxIn;
}

unsafe extern "system" fn AviMuxIn_MemInputPin_QueryInterface(
    iface: *mut IMemInputPin,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface), riid, ppv);
}

unsafe extern "system" fn AviMuxIn_MemInputPin_AddRef(iface: *mut IMemInputPin) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AviMuxIn_MemInputPin_Release(iface: *mut IMemInputPin) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AviMuxIn_MemInputPin_GetAllocator(
    iface: *mut IMemInputPin,
    ppAllocator: *mut *mut IMemAllocator,
) -> HRESULT {
    let mut avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);

    if ppAllocator.is_null() {
        return E_POINTER;
    }

    IMemAllocator_AddRef((*avimuxin).pin.pAllocator);
    *ppAllocator = (*avimuxin).pin.pAllocator;
    return S_OK;
}

unsafe extern "system" fn AviMuxIn_MemInputPin_NotifyAllocator(
    iface: *mut IMemInputPin,
    pAllocator: *mut IMemAllocator,
    bReadOnly: BOOL,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);
    let mut props: ALLOCATOR_PROPERTIES = _AllocatorProperties {
        cBuffers: 0,
        cbBuffer: 0,
        cbAlign: 0,
        cbPrefix: 0,
    };
    let mut hr: HRESULT = 0;

    if pAllocator.is_null() {
        return E_POINTER;
    }

    memset(
        core::ptr::addr_of_mut!(props) as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<ALLOCATOR_PROPERTIES>() as size_t,
    );
    hr = IMemAllocator_GetProperties(pAllocator, core::ptr::addr_of_mut!(props));
    if hr < 0 {
        return hr;
    }

    props.cbAlign = 1;
    props.cbPrefix = 8;
    return IMemAllocator_SetProperties(
        (*avimuxin).pin.pAllocator,
        core::ptr::addr_of_mut!(props),
        core::ptr::addr_of_mut!(props),
    );
}

unsafe extern "system" fn AviMuxIn_MemInputPin_GetAllocatorRequirements(
    iface: *mut IMemInputPin,
    pProps: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);

    if pProps.is_null() {
        return E_POINTER;
    }

    (*pProps).cbAlign = 1;
    (*pProps).cbPrefix = 8;
    return S_OK;
}

unsafe extern "system" fn AviMuxIn_MemInputPin_Receive(iface: *mut IMemInputPin, pSample: *mut IMediaSample) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);

    return (*(*avimuxin).pin.pFuncsTable).pfnReceive.unwrap_unchecked()(core::ptr::addr_of_mut!((*avimuxin).pin), pSample);
}

unsafe extern "system" fn AviMuxIn_MemInputPin_ReceiveMultiple(
    iface: *mut IMemInputPin,
    pSamples: *mut *mut IMediaSample,
    nSamples: LONG,
    nSamplesProcessed: *mut LONG,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);
    let mut hr: HRESULT = S_OK;
    WINE_TRACE!("pin %p, pSamples %p, nSamples %ld, nSamplesProcessed %p.\n", avimuxin, pSamples, nSamples, nSamplesProcessed);
    *nSamplesProcessed = 0;
    while *nSamplesProcessed < nSamples {
        hr = (*(*avimuxin).pin.pFuncsTable)
            .pfnReceive
            .unwrap_unchecked()(
            core::ptr::addr_of_mut!((*avimuxin).pin),
            *pSamples.offset(*nSamplesProcessed as isize),
        );
        if hr != S_OK {
            break;
        }
        *nSamplesProcessed += 1;
    }
    return hr;
}

unsafe extern "system" fn AviMuxIn_MemInputPin_ReceiveCanBlock(iface: *mut IMemInputPin) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IMemInputPin(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    let mut hr: HRESULT = 0;

    if (*This).source.pMemInputPin.is_null() {
        return S_FALSE;
    }

    hr = IMemInputPin_ReceiveCanBlock((*This).source.pMemInputPin);
    return if hr != S_FALSE { S_OK } else { S_FALSE };
}

unsafe extern "C" fn AviMuxIn_from_IPropertyBag(iface: *mut IPropertyBag) -> *mut AviMuxIn {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AviMuxIn, IPropertyBag_iface)) as *mut AviMuxIn;
}

unsafe extern "system" fn AviMuxIn_PropertyBag_QueryInterface(
    iface: *mut IPropertyBag,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IPropertyBag(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface), riid, ppv);
}

unsafe extern "system" fn AviMuxIn_PropertyBag_AddRef(iface: *mut IPropertyBag) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IPropertyBag(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AviMuxIn_PropertyBag_Release(iface: *mut IPropertyBag) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IPropertyBag(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}
unsafe extern "system" fn AviMuxIn_PropertyBag_Read(
    iface: *mut IPropertyBag,
    name: *const WCHAR,
    value: *mut VARIANT,
    error_log: *mut IErrorLog,
) -> HRESULT {
    // FIXME("iface %p, name %s, value %p, error_log %p, stub!\n", iface, debugstr_w(name), value, error_log);
    E_NOTIMPL
}
unsafe extern "system" fn AviMuxIn_PropertyBag_Write(
    iface: *mut IPropertyBag,
    name: *const WCHAR,
    value: *mut VARIANT,
) -> HRESULT {
    // FIXME("iface %p, name %s, value %s, stub!\n", iface, debugstr_w(name), debugstr_variant(value));
    E_NOTIMPL
}

unsafe extern "C" fn AviMuxIn_from_IQualityControl(iface: *mut IQualityControl) -> *mut AviMuxIn {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AviMuxIn, IQualityControl_iface)) as *mut AviMuxIn;
}

unsafe extern "system" fn AviMuxIn_QualityControl_QueryInterface(
    iface: *mut IQualityControl,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IQualityControl(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface), riid, ppv);
}

unsafe extern "system" fn AviMuxIn_QualityControl_AddRef(iface: *mut IQualityControl) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IQualityControl(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AviMuxIn_QualityControl_Release(iface: *mut IQualityControl) -> ULONG {
    let avimuxin: *mut AviMuxIn = AviMuxIn_from_IQualityControl(iface);
    let This: *mut AviMux = impl_from_in_IPin(core::ptr::addr_of_mut!((*avimuxin).pin.pin.IPin_iface));
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}
unsafe extern "system" fn AviMuxIn_QualityControl_Notify(
    iface: *mut IQualityControl,
    filter: *mut IBaseFilter,
    q: Quality,
) -> HRESULT {
    // FIXME("iface %p, filter %p, type %u, proportion %ld, late %s, timestamp %s, stub!\n", iface, filter, q.Type, q.Proportion, wine_dbgstr_longlong(q.Late), wine_dbgstr_longlong(q.TimeStamp));
    E_NOTIMPL
}
unsafe extern "system" fn AviMuxIn_QualityControl_SetSink(
    iface: *mut IQualityControl,
    sink: *mut IQualityControl,
) -> HRESULT {
    // FIXME("iface %p, sink %p, stub!\n", iface, sink);
    E_NOTIMPL
}

unsafe extern "C" fn create_input_pin(avimux: *mut AviMux) -> HRESULT {
    let mut object: *mut AviMuxIn;
    let mut name: [WCHAR; 19] = [0; 19];
    let mut hr: HRESULT;

    if (*avimux).input_pin_no >= (MAX_PIN_NO - 1) as i32 {
        return E_FAIL;
    }

    swprintf(
        name.as_mut_ptr(),
        (ARRAY_SIZE!(name)) as _,
        RUSTCONV_WSTR_AD287E3B4DF6.as_ptr(),
        (*avimux).input_pin_no + 1,
    );

    object = calloc(1, core::mem::size_of::<AviMuxIn>()) as *mut AviMuxIn;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_sink_init(
        core::ptr::addr_of_mut!((*object).pin),
        core::ptr::addr_of_mut!((*avimux).filter),
        name.as_mut_ptr(),
        core::ptr::addr_of!(sink_ops),
        core::ptr::null_mut(),
    );
    (*object).pin.IMemInputPin_iface.lpVtbl = core::ptr::addr_of!(AviMuxIn_MemInputPinVtbl);
    (*object).IAMStreamControl_iface.lpVtbl = core::ptr::addr_of!(AviMuxIn_AMStreamControlVtbl);
    (*object).IPropertyBag_iface.lpVtbl = core::ptr::addr_of!(AviMuxIn_PropertyBagVtbl);
    (*object).IQualityControl_iface.lpVtbl = core::ptr::addr_of!(AviMuxIn_QualityControlVtbl);

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_MemoryAllocator),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IMemAllocator),
        core::ptr::addr_of_mut!((*object).samples_allocator) as *mut LPVOID,
    );
    if hr < 0 {
        strmbase_sink_cleanup(core::ptr::addr_of_mut!((*object).pin));
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_MemoryAllocator),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IMemAllocator),
        core::ptr::addr_of_mut!((*object).pin.pAllocator) as *mut LPVOID,
    );
    if hr < 0 {
        IMemAllocator_Release((*object).samples_allocator);
        strmbase_sink_cleanup(core::ptr::addr_of_mut!((*object).pin));
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    (*object).indx = core::ptr::addr_of_mut!((*object).indx_data) as *mut AVISUPERINDEX;
    (*object).ix = core::ptr::addr_of_mut!((*object).ix_data) as *mut BYTE as *mut AVISTDINDEX;

    let idx = (*avimux).input_pin_no;
    (*avimux).input_pin_no = idx + 1;
    (*avimux).in_[idx as usize] = object;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn avi_mux_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut avimux: *mut AviMux = core::ptr::null_mut::<AviMux>();
    let mut hr: HRESULT;

    avimux = calloc(1 as size_t, core::mem::size_of::<AviMux>() as size_t) as *mut AviMux;
    if avimux.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        &raw mut (*avimux).filter,
        outer,
        &raw const CLSID_AviDest,
        &raw const filter_ops,
    );
    (*avimux).IConfigAviMux_iface.lpVtbl = &raw const ConfigAviMuxVtbl;
    (*avimux).IConfigInterleaving_iface.lpVtbl = &raw const ConfigInterleavingVtbl;
    (*avimux).IMediaSeeking_iface.lpVtbl = &raw const MediaSeekingVtbl;
    (*avimux).IPersistMediaPropertyBag_iface.lpVtbl = &raw const PersistMediaPropertyBagVtbl;
    (*avimux).ISpecifyPropertyPages_iface.lpVtbl = &raw const SpecifyPropertyPagesVtbl;

    strmbase_source_init(
        &raw mut (*avimux).source,
        &raw mut (*avimux).filter,
        RUSTCONV_WSTR_5FC2F33FE22E.as_ptr(),
        &raw const source_ops,
    );
    (*avimux).IQualityControl_iface.lpVtbl = &raw const AviMuxOut_QualityControlVtbl;
    (*avimux).cur_stream = 0;
    (*avimux).cur_time = 0;
    (*avimux).stream = core::ptr::null_mut::<IStream>();

    hr = create_input_pin(avimux);
    if hr < 0 {
        strmbase_source_cleanup(&raw mut (*avimux).source);
        strmbase_filter_cleanup(&raw mut (*avimux).filter);
        free(avimux as *mut core::ffi::c_void);
        return hr;
    }

    (*avimux).interleave = 10000000;

    TRACE!("Created AVI mux %p.\n", avimux);

    *out = &raw mut (*avimux).filter.IUnknown_inner;
    return S_OK;
}

// COM vtable tables — generated from avimux.c by vtbl_gen.py
/// avimux.c:728 `static const IConfigAviMuxVtbl ConfigAviMuxVtbl`  (slot order: rust:types_amd64.rs)
pub static ConfigAviMuxVtbl: IConfigAviMuxVtbl = IConfigAviMuxVtbl {
    QueryInterface: Some(ConfigAviMux_QueryInterface),
    AddRef: Some(ConfigAviMux_AddRef),
    Release: Some(ConfigAviMux_Release),
    SetMasterStream: Some(ConfigAviMux_SetMasterStream),
    GetMasterStream: Some(ConfigAviMux_GetMasterStream),
    SetOutputCompatibilityIndex: Some(ConfigAviMux_SetOutputCompatibilityIndex),
    GetOutputCompatibilityIndex: Some(ConfigAviMux_GetOutputCompatibilityIndex),
};

/// avimux.c:815 `static const IConfigInterleavingVtbl ConfigInterleavingVtbl`  (slot order: rust:types_amd64.rs)
pub static ConfigInterleavingVtbl: IConfigInterleavingVtbl = IConfigInterleavingVtbl {
    QueryInterface: Some(ConfigInterleaving_QueryInterface),
    AddRef: Some(ConfigInterleaving_AddRef),
    Release: Some(ConfigInterleaving_Release),
    put_Mode: Some(ConfigInterleaving_put_Mode),
    get_Mode: Some(ConfigInterleaving_get_Mode),
    put_Interleaving: Some(ConfigInterleaving_put_Interleaving),
    get_Interleaving: Some(ConfigInterleaving_get_Interleaving),
};

/// avimux.c:983 `static const IMediaSeekingVtbl MediaSeekingVtbl`  (slot order: rust:types_amd64.rs)
pub static MediaSeekingVtbl: IMediaSeekingVtbl = IMediaSeekingVtbl {
    QueryInterface: Some(MediaSeeking_QueryInterface),
    AddRef: Some(MediaSeeking_AddRef),
    Release: Some(MediaSeeking_Release),
    GetCapabilities: Some(MediaSeeking_GetCapabilities),
    CheckCapabilities: Some(MediaSeeking_CheckCapabilities),
    IsFormatSupported: Some(MediaSeeking_IsFormatSupported),
    QueryPreferredFormat: Some(MediaSeeking_QueryPreferredFormat),
    GetTimeFormat: Some(MediaSeeking_GetTimeFormat),
    IsUsingTimeFormat: Some(MediaSeeking_IsUsingTimeFormat),
    SetTimeFormat: Some(MediaSeeking_SetTimeFormat),
    GetDuration: Some(MediaSeeking_GetDuration),
    GetStopPosition: Some(MediaSeeking_GetStopPosition),
    GetCurrentPosition: Some(MediaSeeking_GetCurrentPosition),
    ConvertTimeFormat: Some(MediaSeeking_ConvertTimeFormat),
    SetPositions: Some(MediaSeeking_SetPositions),
    GetPositions: Some(MediaSeeking_GetPositions),
    GetAvailable: Some(MediaSeeking_GetAvailable),
    SetRate: Some(MediaSeeking_SetRate),
    GetRate: Some(MediaSeeking_GetRate),
    GetPreroll: Some(MediaSeeking_GetPreroll),
};

/// avimux.c:1060 `static const IPersistMediaPropertyBagVtbl PersistMediaPropertyBagVtbl`  (slot order: rust:types_amd64.rs)
pub static PersistMediaPropertyBagVtbl: IPersistMediaPropertyBagVtbl = IPersistMediaPropertyBagVtbl {
    QueryInterface: Some(PersistMediaPropertyBag_QueryInterface),
    AddRef: Some(PersistMediaPropertyBag_AddRef),
    Release: Some(PersistMediaPropertyBag_Release),
    GetClassID: Some(PersistMediaPropertyBag_GetClassID),
    InitNew: Some(PersistMediaPropertyBag_InitNew),
    Load: Some(PersistMediaPropertyBag_Load),
    Save: Some(PersistMediaPropertyBag_Save),
};

/// avimux.c:1102 `static const ISpecifyPropertyPagesVtbl SpecifyPropertyPagesVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SpecifyPropertyPagesVtbl: ISpecifyPropertyPagesVtbl = ISpecifyPropertyPagesVtbl {
    QueryInterface: Some(SpecifyPropertyPages_QueryInterface),
    AddRef: Some(SpecifyPropertyPages_AddRef),
    Release: Some(SpecifyPropertyPages_Release),
    GetPages: Some(SpecifyPropertyPages_GetPages),
};

/// avimux.c:1268 `static const IQualityControlVtbl AviMuxOut_QualityControlVtbl`  (slot order: rust:types_amd64.rs)
pub static AviMuxOut_QualityControlVtbl: IQualityControlVtbl = IQualityControlVtbl {
    QueryInterface: Some(AviMuxOut_QualityControl_QueryInterface),
    AddRef: Some(AviMuxOut_QualityControl_AddRef),
    Release: Some(AviMuxOut_QualityControl_Release),
    Notify: Some(AviMuxOut_QualityControl_Notify),
    SetSink: Some(AviMuxOut_QualityControl_SetSink),
};

/// avimux.c:1554 `static const IAMStreamControlVtbl AviMuxIn_AMStreamControlVtbl`  (slot order: rust:types_amd64.rs)
pub static AviMuxIn_AMStreamControlVtbl: IAMStreamControlVtbl = IAMStreamControlVtbl {
    QueryInterface: Some(AviMuxIn_AMStreamControl_QueryInterface),
    AddRef: Some(AviMuxIn_AMStreamControl_AddRef),
    Release: Some(AviMuxIn_AMStreamControl_Release),
    StartAt: Some(AviMuxIn_AMStreamControl_StartAt),
    StopAt: Some(AviMuxIn_AMStreamControl_StopAt),
    GetInfo: Some(AviMuxIn_AMStreamControl_GetInfo),
};

/// avimux.c:1685 `static const IMemInputPinVtbl AviMuxIn_MemInputPinVtbl`  (slot order: rust:types_amd64.rs)
pub static AviMuxIn_MemInputPinVtbl: IMemInputPinVtbl = IMemInputPinVtbl {
    QueryInterface: Some(AviMuxIn_MemInputPin_QueryInterface),
    AddRef: Some(AviMuxIn_MemInputPin_AddRef),
    Release: Some(AviMuxIn_MemInputPin_Release),
    GetAllocator: Some(AviMuxIn_MemInputPin_GetAllocator),
    NotifyAllocator: Some(AviMuxIn_MemInputPin_NotifyAllocator),
    GetAllocatorRequirements: Some(AviMuxIn_MemInputPin_GetAllocatorRequirements),
    Receive: Some(AviMuxIn_MemInputPin_Receive),
    ReceiveMultiple: Some(AviMuxIn_MemInputPin_ReceiveMultiple),
    ReceiveCanBlock: Some(AviMuxIn_MemInputPin_ReceiveCanBlock),
};

/// avimux.c:1739 `static const IPropertyBagVtbl AviMuxIn_PropertyBagVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AviMuxIn_PropertyBagVtbl: IPropertyBagVtbl = IPropertyBagVtbl {
    QueryInterface: Some(AviMuxIn_PropertyBag_QueryInterface),
    AddRef: Some(AviMuxIn_PropertyBag_AddRef),
    Release: Some(AviMuxIn_PropertyBag_Release),
    Read: Some(AviMuxIn_PropertyBag_Read),
    Write: Some(AviMuxIn_PropertyBag_Write),
};

/// avimux.c:1788 `static const IQualityControlVtbl AviMuxIn_QualityControlVtbl`  (slot order: rust:types_amd64.rs)
pub static AviMuxIn_QualityControlVtbl: IQualityControlVtbl = IQualityControlVtbl {
    QueryInterface: Some(AviMuxIn_QualityControl_QueryInterface),
    AddRef: Some(AviMuxIn_QualityControl_AddRef),
    Release: Some(AviMuxIn_QualityControl_Release),
    Notify: Some(AviMuxIn_QualityControl_Notify),
    SetSink: Some(AviMuxIn_QualityControl_SetSink),
};
