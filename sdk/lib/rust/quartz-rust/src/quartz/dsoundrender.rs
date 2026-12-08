use crate::quartz::systemclock::system_clock;
use crate::quartz::systemclock::system_clock_create;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_F51974AB3CC6: [u16; 27] = [
    0x0041u16, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0049, 0x006E, 0x0070, 0x0075,
    0x0074, 0x0020, 0x0070, 0x0069, 0x006E, 0x0020, 0x0028, 0x0072, 0x0065, 0x006E,
    0x0064, 0x0065, 0x0072, 0x0065, 0x0064, 0x0029, 0x0000,
];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut sink_ops: strmbase_sink_ops = unsafe {
    strmbase_sink_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(
                dsound_render_sink_query_accept
                    as unsafe extern "C" fn(*mut strmbase_pin, *const AM_MEDIA_TYPE) -> HRESULT,
            ),
            pin_get_media_type: None,
            pin_query_interface: Some(
                dsound_render_sink_query_interface
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        pfnReceive: Some(
            dsound_render_sink_Receive,
        ),
        sink_connect: Some(
            dsound_render_sink_connect
                as unsafe extern "C" fn(
                    *mut strmbase_sink,
                    *mut IPin,
                    *const AM_MEDIA_TYPE,
                ) -> HRESULT,
        ),
        sink_disconnect: Some(
            dsound_render_sink_disconnect as unsafe extern "C" fn(*mut strmbase_sink) -> (),
        ),
        sink_eos: Some(
            dsound_render_sink_eos as unsafe extern "C" fn(*mut strmbase_sink) -> HRESULT,
        ),
        sink_begin_flush: Some(
            dsound_render_sink_begin_flush as unsafe extern "C" fn(*mut strmbase_sink) -> HRESULT,
        ),
        sink_end_flush: Some(
            dsound_render_sink_end_flush as unsafe extern "C" fn(*mut strmbase_sink) -> HRESULT,
        ),
        sink_new_segment: None,
    }
};

static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            dsound_render_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            dsound_render_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(
            dsound_render_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        filter_init_stream: Some(
            dsound_render_init_stream as unsafe extern "C" fn(*mut strmbase_filter) -> HRESULT,
        ),
        filter_start_stream: Some(
            dsound_render_start_stream
                as unsafe extern "C" fn(*mut strmbase_filter, REFERENCE_TIME) -> HRESULT,
        ),
        filter_stop_stream: Some(
            dsound_render_stop_stream as unsafe extern "C" fn(*mut strmbase_filter) -> HRESULT,
        ),
        filter_cleanup_stream: Some(
            dsound_render_cleanup_stream as unsafe extern "C" fn(*mut strmbase_filter) -> HRESULT,
        ),
        filter_wait_state: Some(
            dsound_render_wait_state
                as unsafe extern "C" fn(*mut strmbase_filter, DWORD) -> HRESULT,
        ),
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz);

#[repr(C)]
pub struct dsound_render {
    pub filter: strmbase_filter,
    pub passthrough: strmbase_passthrough,
    pub IAMDirectSound_iface: IAMDirectSound,
    pub IBasicAudio_iface: IBasicAudio,
    pub IQualityControl_iface: IQualityControl,
    pub system_clock: *mut IUnknown,

    pub sink: strmbase_sink,

    pub render_thread: HANDLE,
    pub render_cs: CRITICAL_SECTION,
    pub render_cv: CONDITION_VARIABLE,
    pub queued_samples: *mut *mut IMediaSample,
    pub queued_sample_count: usize,
    pub queued_samples_capacity: usize,
    pub render_thread_shutdown: bool,

    /* Signaled when the filter has completed a state change. The filter waits
     * for this event in IBaseFilter::GetState(). */
    pub state_event: HANDLE,
    /* Signaled when a flush or state change occurs, i.e. anything that needs
     * to immediately unblock the streaming thread. */
    pub flush_event: HANDLE,
    pub stream_start: REFERENCE_TIME,
    pub eos: BOOL,
    pub eos_complete_pending: BOOL,

    pub dsound: *mut IDirectSound8,
    pub dsbuffer: LPDIRECTSOUNDBUFFER,
    pub buf_size: DWORD,
    pub last_playpos: DWORD,
    pub writepos: DWORD,

    pub volume: LONG,
    pub pan: LONG,
}

#[allow(non_upper_case_globals)]
pub const State_Running: u32 = 2;

unsafe extern "C" fn impl_from_strmbase_pin(mut iface: *mut strmbase_pin) -> *mut dsound_render {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dsound_render, sink.pin)) as *mut dsound_render;
}

unsafe extern "C" fn impl_from_strmbase_filter(iface: *mut strmbase_filter) -> *mut dsound_render {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dsound_render, filter)) as *mut dsound_render;
}

unsafe extern "C" fn impl_from_IBasicAudio(iface: *mut IBasicAudio) -> *mut dsound_render {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dsound_render, IBasicAudio_iface)) as *mut dsound_render;
}

unsafe extern "C" fn impl_from_IAMDirectSound(iface: *mut IAMDirectSound) -> *mut dsound_render {
    return (CONTAINING_RECORD!(iface, dsound_render, IAMDirectSound_iface)) as *mut dsound_render;
}

unsafe extern "C" fn time_from_pos(mut filter: *mut dsound_render, mut pos: DWORD) -> REFERENCE_TIME {
    let mut wfx: *mut WAVEFORMATEX = (*filter).sink.pin.mt.pbFormat as *mut WAVEFORMATEX;
    let mut ret: REFERENCE_TIME = 10000000 as REFERENCE_TIME;
    ret = ret * pos as REFERENCE_TIME / (*wfx).nAvgBytesPerSec as REFERENCE_TIME;
    return ret;
}

unsafe extern "C" fn pos_from_time(filter: *mut dsound_render, time: REFERENCE_TIME) -> DWORD {
    let wfx: *mut WAVEFORMATEX = (*filter).sink.pin.mt.pbFormat as *mut WAVEFORMATEX;
    let mut ret: REFERENCE_TIME = time;
    ret *= (*wfx).nAvgBytesPerSec as REFERENCE_TIME;
    ret /= 10000000 as REFERENCE_TIME;
    ret -= ret % (*wfx).nBlockAlign as REFERENCE_TIME;
    return ret as DWORD;
}

unsafe extern "C" fn update_positions(filter: *mut dsound_render, seqwritepos: *mut DWORD, minwritepos: *mut DWORD) {
    let wfx: *mut WAVEFORMATEX = (*filter).sink.pin.mt.pbFormat as *mut WAVEFORMATEX;
    let mut buf1: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut buf2: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut size1: DWORD = 0;
    let mut size2: DWORD = 0;
    let mut playpos: DWORD = 0;
    let mut writepos: DWORD = 0;
    let mut old_writepos: DWORD = 0;
    let mut old_playpos: DWORD = 0;
    let mut adv: DWORD = 0;
    let writepos_set: BOOL = ((*filter).writepos < (*filter).buf_size) as i32;

    /* Update position and zero */
    old_writepos = (*filter).writepos;
    old_playpos = (*filter).last_playpos;
    if old_writepos <= old_playpos {
        old_writepos = old_writepos.wrapping_add((*filter).buf_size);
    }

    IDirectSoundBuffer_GetCurrentPosition((*filter).dsbuffer, core::ptr::addr_of_mut!(playpos), core::ptr::addr_of_mut!(writepos));
    if old_playpos > playpos {
        adv = (*filter).buf_size.wrapping_add(playpos).wrapping_sub(old_playpos);
    } else {
        adv = playpos.wrapping_sub(old_playpos);
    }
    (*filter).last_playpos = playpos;
    if adv != 0 {
        WINE_TRACE!("Moving from %lu to %lu: clearing %lu bytes.\n", old_playpos, playpos, adv);

        IDirectSoundBuffer_Lock(
            (*filter).dsbuffer,
            old_playpos,
            adv,
            core::ptr::addr_of_mut!(buf1) as *mut LPVOID,
            core::ptr::addr_of_mut!(size1),
            core::ptr::addr_of_mut!(buf2) as *mut LPVOID,
            core::ptr::addr_of_mut!(size2),
            0,
        );
        memset(
            buf1 as *mut ::core::ffi::c_void,
            if (*wfx).wBitsPerSample as i32 == 8 {
                128
            } else {
                0
            },
            size1 as usize,
        );
        memset(
            buf2 as *mut ::core::ffi::c_void,
            if (*wfx).wBitsPerSample as i32 == 8 {
                128
            } else {
                0
            },
            size2 as usize,
        );
        IDirectSoundBuffer_Unlock((*filter).dsbuffer, buf1 as LPVOID, size1, buf2 as LPVOID, size2);
    }
    *minwritepos = writepos;
    if writepos_set == 0 || old_writepos < writepos {
        if writepos_set != 0 {
            (*filter).writepos = (*filter).buf_size;
            WINE_FIXME!("Underrun of data occurred!\n");
        }
        *seqwritepos = writepos;
    } else {
        *seqwritepos = (*filter).writepos;
    }
}

unsafe extern "C" fn get_write_pos(
    filter: *mut dsound_render,
    ret_writepos: *mut DWORD,
    mut write_at: REFERENCE_TIME,
    pfree: *mut DWORD,
) {
    let mut writepos: DWORD = 0;
    let mut min_writepos: DWORD = 0;
    let mut playpos: DWORD = 0;
    let mut max_lag: REFERENCE_TIME = 50 * 10000;
    let mut cur: REFERENCE_TIME = 0;
    let mut writepos_t: REFERENCE_TIME = 0;
    let mut delta_t: REFERENCE_TIME = 0;

    'end: {
        update_positions(
            filter,
            core::ptr::addr_of_mut!(writepos),
            core::ptr::addr_of_mut!(min_writepos),
        );
        playpos = (*filter).last_playpos;
        if !(*filter).filter.clock.is_null() {
            IReferenceClock_GetTime((*filter).filter.clock, core::ptr::addr_of_mut!(cur));
            cur -= (*filter).stream_start;
        } else {
            write_at = -1;
        }

        if writepos == min_writepos {
            max_lag = 0;
        }

        if write_at < 0 {
            *ret_writepos = writepos;
            break 'end;
        }

        if writepos >= playpos {
            writepos_t = cur + time_from_pos(filter, writepos.wrapping_sub(playpos));
        } else {
            writepos_t = cur
                + time_from_pos(
                    filter,
                    (*filter)
                        .buf_size
                        .wrapping_add(writepos)
                        .wrapping_sub(playpos),
                );
        }

        /* write_at: Starting time of sample */
        /* cur: current time of play position */
        /* writepos_t: current time of our pointer play position */
        delta_t = write_at - writepos_t;

        if delta_t <= max_lag {
            /* If the stream time of a sample is in the past (i.e. the sample is
             * late, in which case write_at < min_writepos), or earlier than the
             * last sample's end time, or there is a gap between the last sample's
             * end time and this sample less than a certain threshold, native
             * simply treats the two as continuous, ignoring this sample's play time
             * and rendering the whole sample even if it's late. */

            *ret_writepos = writepos;
        } else {
            let mut aheadbytes: DWORD = 0;
            WARN!(
                "Delta too big %s/%s, too far ahead.\n",
                debugstr_time(delta_t),
                debugstr_time(max_lag)
            );
            aheadbytes = pos_from_time(filter, delta_t);
            WARN!("Advancing %lu bytes.\n", aheadbytes);
            *ret_writepos = min_writepos
                .wrapping_add(aheadbytes)
                .wrapping_rem((*filter).buf_size);
        }
    }
    if playpos >= *ret_writepos {
        *pfree = playpos.wrapping_sub(*ret_writepos);
    } else {
        *pfree = (*filter)
            .buf_size
            .wrapping_add(playpos)
            .wrapping_sub(*ret_writepos);
    }
}

unsafe extern "C" fn send_sample_data(
    mut filter: *mut dsound_render,
    mut tStart: REFERENCE_TIME,
    mut data: *const BYTE,
    mut size: DWORD,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    while size != 0
        && (*filter).filter.state as ::core::ffi::c_uint
            != State_Stopped as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut writepos: DWORD = 0;
        let mut free: DWORD = 0;
        let mut size1: DWORD = 0;
        let mut size2: DWORD = 0;
        let mut buf1: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
        let mut buf2: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
        if (*filter).filter.state as ::core::ffi::c_uint
            == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            get_write_pos(filter, &raw mut writepos, tStart, &raw mut free);
            hr = if free != 0 {
                S_OK
            } else {
                S_FALSE
            };
        } else {
            hr = S_FALSE;
        }

        if hr == S_OK {
            hr = IDirectSoundBuffer_Lock(
                (*filter).dsbuffer,
                writepos,
                min!(free, size),
                &raw mut buf1 as *mut LPVOID,
                &raw mut size1,
                &raw mut buf2 as *mut LPVOID,
                &raw mut size2,
                0,
            );
            if hr != (DS_OK as HRESULT) {
                ERR!("Failed to lock sound buffer, hr %#lx.\n", hr);
                break;
            }
            if size1.wrapping_add(size2) == 0 {
                IDirectSoundBuffer_Unlock(
                    (*filter).dsbuffer,
                    buf1 as LPVOID,
                    size1,
                    buf2 as LPVOID,
                    size2,
                );
                hr = S_FALSE;
            }
        }

        if hr != S_OK {
            if WaitForSingleObject((*filter).flush_event, 10) == 0 {
                return VFW_E_WRONG_STATE;
            }
            continue;
        }
        tStart = -(1 as REFERENCE_TIME);

        if !data.is_null() {
            memcpy(
                buf1 as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                size1 as size_t,
            );
            if size2 != 0 {
                memcpy(
                    buf2 as *mut ::core::ffi::c_void,
                    data.offset(size1 as isize) as *const ::core::ffi::c_void,
                    size2 as size_t,
                );
            }
            data = data.offset(size1.wrapping_add(size2) as isize);
        } else {
            let wfx: *const WAVEFORMATEX =
                (*filter).sink.pin.mt.pbFormat as *const WAVEFORMATEX;
            let silence: ::core::ffi::c_char =
                (if (*wfx).wBitsPerSample == 8 {
                    0x80
                } else {
                    0
                }) as ::core::ffi::c_char;

            memset(
                buf1 as *mut ::core::ffi::c_void,
                silence as ::core::ffi::c_int,
                size1 as size_t,
            );
            if size2 != 0 {
                memset(
                    buf2 as *mut ::core::ffi::c_void,
                    silence as ::core::ffi::c_int,
                    size2 as size_t,
                );
            }
        }
        IDirectSoundBuffer_Unlock(
            (*filter).dsbuffer,
            buf1 as LPVOID,
            size1,
            buf2 as LPVOID,
            size2,
        );
        (*filter).writepos = writepos
            .wrapping_add(size1)
            .wrapping_add(size2)
            .wrapping_rem((*filter).buf_size);

        size = size.wrapping_sub(size1.wrapping_add(size2));
    }
    return S_OK;
}

unsafe extern "C" fn configure_buffer(filter: *mut dsound_render, pSample: *mut IMediaSample) -> HRESULT {
    let mut hr: HRESULT;
    let mut amt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();

    if IMediaSample_GetMediaType(pSample, core::ptr::addr_of_mut!(amt)) == S_OK {
        let orig: *mut AM_MEDIA_TYPE = core::ptr::addr_of_mut!((*filter).sink.pin.mt);
        let origfmt: *mut WAVEFORMATEX = (*orig).pbFormat as *mut WAVEFORMATEX;
        let newfmt: *mut WAVEFORMATEX = (*amt).pbFormat as *mut WAVEFORMATEX;

        strmbase_dump_media_type(amt);

        if (*origfmt).wFormatTag == (*newfmt).wFormatTag
            && (*origfmt).nChannels == (*newfmt).nChannels
            && (*origfmt).nBlockAlign == (*newfmt).nBlockAlign
            && (*origfmt).wBitsPerSample == (*newfmt).wBitsPerSample
            && (*origfmt).cbSize == (*newfmt).cbSize
        {
            if (*origfmt).nSamplesPerSec != (*newfmt).nSamplesPerSec {
                hr = IDirectSoundBuffer_SetFrequency((*filter).dsbuffer, (*newfmt).nSamplesPerSec);
                if hr < 0 {
                    return VFW_E_TYPE_NOT_ACCEPTED;
                }
                FreeMediaType(orig);
                CopyMediaType(orig, amt);
                IMediaSample_SetMediaType(pSample, core::ptr::null_mut());
            }
        } else {
            return VFW_E_TYPE_NOT_ACCEPTED;
        }
    }
    return S_OK;
}

unsafe extern "C" fn render_sample(filter: *mut dsound_render, pSample: *mut IMediaSample) -> HRESULT {
    let mut start: REFERENCE_TIME = -1 as REFERENCE_TIME;
    let mut stop: REFERENCE_TIME = -1 as REFERENCE_TIME;
    let mut pbSrcStream: LPBYTE = core::ptr::null_mut();
    let mut cbSrcStream: LONG = 0 as LONG;
    let mut hr: HRESULT;

    hr = IMediaSample_GetPointer(pSample, core::ptr::addr_of_mut!(pbSrcStream));
    if hr < 0 {
        ERR!("Failed to get buffer pointer, hr %#lx.\n", hr);
        return hr;
    }

    if IMediaSample_IsDiscontinuity(pSample) == S_OK
        && {
            hr = IMediaSample_GetTime(pSample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop));
            hr < 0
        }
    {
        ERR!("Failed to get sample time, hr %#lx.\n", hr);
        stop = -1 as REFERENCE_TIME;
        start = stop;
    }

    cbSrcStream = IMediaSample_GetActualDataLength(pSample);
    return send_sample_data(filter, start, pbSrcStream as *const BYTE, cbSrcStream as DWORD);
}

unsafe extern "C" fn complete_eos(filter: *mut dsound_render) {
    let graph: *mut IFilterGraph = (*filter).filter.graph;
    let mut event_sink: *mut IMediaEventSink = ::core::ptr::null_mut::<IMediaEventSink>();
    if (*filter).filter.state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
        && !graph.is_null()
        && IFilterGraph_QueryInterface(
            graph,
            core::ptr::addr_of!(IID_IMediaEventSink),
            core::ptr::addr_of_mut!(event_sink) as *mut *mut ::core::ffi::c_void,
        ) >= 0
    {
        IMediaEventSink_Notify(
            event_sink,
            (EC_COMPLETE) as LONG,
            S_OK as LONG_PTR,
            core::ptr::addr_of_mut!((*filter).filter.IBaseFilter_iface) as LONG_PTR,
        );
        IMediaEventSink_Release(event_sink);
    }
    SetEvent((*filter).state_event);
}

unsafe extern "system" fn render_thread_run(arg: *mut core::ffi::c_void) -> DWORD {
    let mut filter: *mut dsound_render = arg as *mut dsound_render;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));

    while !(*filter).render_thread_shutdown {
        let mut sample: *mut IMediaSample = core::ptr::null_mut();

        if (*filter).eos != 0
            && ((*filter).filter.state as core::ffi::c_uint == State_Stopped as core::ffi::c_uint
                || (*filter).queued_sample_count == 0)
        {
            let mut complete_pending: BOOL;

            complete_pending = (WaitForSingleObject((*filter).flush_event, 0) != 0
                && (*filter).eos_complete_pending != 0) as core::ffi::c_int as BOOL;
            (*filter).eos_complete_pending = FALSE as BOOL;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
            /* Clear the buffer. */
            send_sample_data(
                filter,
                -(1) as REFERENCE_TIME,
                core::ptr::null::<BYTE>(),
                (*filter).buf_size,
            );
            if complete_pending != 0 {
                complete_eos(filter);
            }
            return 0 as DWORD;
        }

        if (*filter).queued_sample_count == 0 {
            SleepConditionVariableCS(
                core::ptr::addr_of_mut!((*filter).render_cv),
                core::ptr::addr_of_mut!((*filter).render_cs),
                INFINITE,
            );
            continue;
        }

        sample = *(*filter).queued_samples.offset(0 as isize);
        (*filter).queued_sample_count = (*filter).queued_sample_count.wrapping_sub(1);
        if (*filter).queued_sample_count != 0 {
            memmove(
                (*filter).queued_samples as *mut core::ffi::c_void,
                (*filter).queued_samples.offset(1 as isize) as *const core::ffi::c_void,
                (*filter).queued_sample_count.wrapping_mul(core::mem::size_of::<*mut IMediaSample>() as usize),
            );
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));

        render_sample(filter, sample);
        IMediaSample_Release(sample);

        EnterCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
    return 0 as DWORD;
}

unsafe extern "system" fn dsound_render_sink_Receive(iface: *mut strmbase_sink, sample: *mut IMediaSample) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut hr: HRESULT;

    TRACE!("filter %p, sample %p.\n", filter, sample);

    if (*filter).eos != 0 || (*filter).sink.flushing != 0 {
        return S_FALSE;
    }

    if (*filter).filter.state == State_Stopped {
        return VFW_E_WRONG_STATE;
    }

    hr = configure_buffer(filter, sample);
    if hr < 0 {
        return hr;
    }

    if (*filter).filter.state == State_Paused {
        SetEvent((*filter).state_event);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));

    if !array_reserve(
        core::ptr::addr_of_mut!((*filter).queued_samples) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*filter).queued_samples_capacity),
        (*filter).queued_sample_count.wrapping_add(1),
        core::mem::size_of::<*mut IMediaSample>() as size_t,
    ) {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
        return E_OUTOFMEMORY;
    }

    let fresh20 = (*filter).queued_sample_count;
    (*filter).queued_sample_count = (*filter).queued_sample_count.wrapping_add(1);
    *(*filter).queued_samples.offset(fresh20 as isize) = sample;
    IMediaSample_AddRef(sample);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
    WakeConditionVariable(core::ptr::addr_of_mut!((*filter).render_cv));
    return S_OK;
}

unsafe extern "C" fn dsound_render_sink_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*filter).sink.IMemInputPin_iface) as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn dsound_render_sink_query_accept(iface: *mut strmbase_pin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    if ((IsEqualIID!(core::ptr::addr_of!((*pmt).majortype), core::ptr::addr_of!(MEDIATYPE_Audio))) == 0) {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "C" fn dsound_render_sink_connect(iface: *mut strmbase_sink, peer: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_pin(&raw mut (*iface).pin);
    let format: *const WAVEFORMATEX = (*mt).pbFormat as *const WAVEFORMATEX;
    let mut hr: HRESULT = S_OK;
    let mut buf_desc: DSBUFFERDESC = core::mem::zeroed();

    (*filter).buf_size = (*format).nAvgBytesPerSec;

    memset(
        &raw mut buf_desc as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<DSBUFFERDESC>() as size_t,
    );
    buf_desc.dwSize = core::mem::size_of::<DSBUFFERDESC>() as DWORD;
    buf_desc.dwFlags = DSBCAPS_CTRLVOLUME | DSBCAPS_CTRLPAN
        | DSBCAPS_CTRLFREQUENCY | DSBCAPS_GLOBALFOCUS
        | DSBCAPS_GETCURRENTPOSITION2;
    buf_desc.dwBufferBytes = (*filter).buf_size;
    buf_desc.lpwfxFormat = format as *mut WAVEFORMATEX;
    hr = IDirectSound8_CreateSoundBuffer(
        (*filter).dsound,
        &raw mut buf_desc,
        &raw mut (*filter).dsbuffer,
        core::ptr::null_mut(),
    );
    (*filter).writepos = (*filter).buf_size;
    if hr < 0 {
        ERR!("Failed to create sound buffer, hr %#lx.\n", hr);
    }

    if hr >= 0 {
        hr = IDirectSoundBuffer_SetVolume((*filter).dsbuffer, (*filter).volume);
        if hr < 0 {
            ERR!("Failed to set volume to %ld, hr %#lx.\n", (*filter).volume, hr);
        }

        hr = IDirectSoundBuffer_SetPan((*filter).dsbuffer, (*filter).pan);
        if hr < 0 {
            ERR!("Failed to set pan to %ld, hr %#lx.\n", (*filter).pan, hr);
        }
        hr = S_OK;
    }

    if hr < 0 && hr != VFW_E_ALREADY_CONNECTED {
        if !(*filter).dsbuffer.is_null() {
            IDirectSoundBuffer_Release((*filter).dsbuffer);
        }
        (*filter).dsbuffer = core::ptr::null_mut();
    }

    return hr;
}

unsafe extern "C" fn dsound_render_sink_disconnect(iface: *mut strmbase_sink) {
    let mut filter: *mut dsound_render = impl_from_strmbase_pin(&raw mut (*iface).pin);

    if !(*filter).dsbuffer.is_null() {
        IDirectSoundBuffer_Release((*filter).dsbuffer);
    }
    (*filter).dsbuffer = core::ptr::null_mut();
}

unsafe extern "C" fn dsound_render_sink_eos(iface: *mut strmbase_sink) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut complete_pending: BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
    (*filter).eos = (TRUE as i32);
    complete_pending = ((*filter).filter.state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_uint) as ::core::ffi::c_int as BOOL;
    (*filter).eos_complete_pending = complete_pending;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
    WakeConditionVariable(core::ptr::addr_of_mut!((*filter).render_cv));
    if complete_pending == 0 {
        complete_eos(filter);
    }
    return S_OK;
}

unsafe extern "C" fn dsound_render_sink_begin_flush(iface: *mut strmbase_sink) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));

    SetEvent((*filter).flush_event);
    return S_OK;
}

unsafe extern "C" fn dsound_render_sink_end_flush(iface: *mut strmbase_sink) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter.stream_cs));
    (*filter).eos_complete_pending = (FALSE as i32);
    if (*filter).eos != 0 && (*filter).filter.state != State_Stopped {
        WaitForSingleObject((*filter).render_thread, INFINITE);
        CloseHandle((*filter).render_thread);

        (*filter).render_thread = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(render_thread_run),
            filter as *mut core::ffi::c_void,
            0,
            core::ptr::null_mut(),
        );
        if (*filter).render_thread.is_null() {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.stream_cs));
            return HRESULT_FROM_WIN32!(GetLastError());
        }
        (*filter).eos = (FALSE as i32);
    }

    ResetEvent((*filter).flush_event);

    if !(*filter).dsbuffer.is_null() {
        let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
        let mut size: DWORD = 0;

        /* Force a reset */
        IDirectSoundBuffer_Lock(
            (*filter).dsbuffer as *mut IDirectSoundBuffer,
            0,
            0,
            core::ptr::addr_of_mut!(buffer),
            core::ptr::addr_of_mut!(size),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            DSBLOCK_ENTIREBUFFER,
        );
        memset(buffer, 0, size as size_t);
        IDirectSoundBuffer_Unlock(
            (*filter).dsbuffer as *mut IDirectSoundBuffer,
            buffer as LPVOID,
            size,
            core::ptr::null_mut(),
            0,
        );
        (*filter).writepos = (*filter).buf_size;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.stream_cs));
    return S_OK;
}

unsafe extern "C" fn dsound_render_destroy(iface: *mut strmbase_filter) {
    let filter: *mut dsound_render = impl_from_strmbase_filter(iface);

    if !(*filter).dsbuffer.is_null() {
        IDirectSoundBuffer_Release((*filter).dsbuffer);
    }
    (*filter).dsbuffer = core::ptr::null_mut();
    if !(*filter).dsound.is_null() {
        IDirectSound8_Release((*filter).dsound);
    }
    (*filter).dsound = core::ptr::null_mut();

    IUnknown_Release((*filter).system_clock);

    if !(*filter).sink.pin.peer.is_null() {
        IPin_Disconnect((*filter).sink.pin.peer);
    }
    IPin_Disconnect(core::ptr::addr_of_mut!((*filter).sink.pin.IPin_iface));
    strmbase_sink_cleanup(core::ptr::addr_of_mut!((*filter).sink));

    CloseHandle((*filter).state_event);
    CloseHandle((*filter).flush_event);

    (*(*filter).render_cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));

    strmbase_passthrough_cleanup(core::ptr::addr_of_mut!((*filter).passthrough));
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free((filter).cast());
}

unsafe extern "C" fn dsound_render_get_pin(iface: *mut strmbase_filter, index: u32) -> *mut strmbase_pin {
    let filter: *mut dsound_render = impl_from_strmbase_filter(iface);

    if index == 0 {
        return core::ptr::addr_of_mut!((*filter).sink.pin);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn dsound_render_query_interface(iface: *mut strmbase_filter, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMDirectSound)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMDirectSound_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IBasicAudio)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IBasicAudio_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaPosition)) != false {
        *out = core::ptr::addr_of_mut!((*filter).passthrough.IMediaPosition_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaSeeking)) != false {
        *out = core::ptr::addr_of_mut!((*filter).passthrough.IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IQualityControl)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IQualityControl_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IReferenceClock)) != false {
        return IUnknown_QueryInterface((*filter).system_clock, iid, out);
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn dsound_render_init_stream(iface: *mut strmbase_filter) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_strmbase_filter(iface);

    (*filter).eos = (FALSE as i32);
    ResetEvent((*filter).flush_event);

    if (*filter).sink.pin.peer.is_null() {
        return S_OK;
    }

    ResetEvent((*filter).state_event);

    (*filter).render_thread_shutdown = false;
    (*filter).render_thread = CreateThread(
        core::ptr::null_mut(),
        0,
        Some(render_thread_run),
        filter as PVOID,
        0,
        core::ptr::null_mut(),
    );
    if (*filter).render_thread.is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    return S_FALSE;
}

unsafe extern "C" fn dsound_render_start_stream(iface: *mut strmbase_filter, start: REFERENCE_TIME) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_filter(iface);
    let graph: *mut IFilterGraph = (*filter).filter.graph;
    let mut event_sink: *mut IMediaEventSink = core::ptr::null_mut();

    (*filter).stream_start = start;

    SetEvent((*filter).state_event);

    if !(*filter).sink.pin.peer.is_null() {
        IDirectSoundBuffer_Play((*filter).dsbuffer, 0, 0, DSBPLAY_LOOPING);
    }

    if ((*filter).eos != 0 || (*filter).sink.pin.peer.is_null())
        && !graph.is_null()
        && (IFilterGraph_QueryInterface(graph,
            core::ptr::addr_of!(IID_IMediaEventSink),
            core::ptr::addr_of_mut!(event_sink) as *mut *mut core::ffi::c_void)) >= 0
    {
        IMediaEventSink_Notify(event_sink, (EC_COMPLETE) as LONG, (S_OK) as LONG_PTR,
            core::ptr::addr_of_mut!((*filter).filter.IBaseFilter_iface) as LONG_PTR);
        IMediaEventSink_Release(event_sink);
    }

    return S_OK;
}

unsafe extern "C" fn dsound_render_stop_stream(mut iface: *mut strmbase_filter) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_strmbase_filter(iface);
    if !(*filter).sink.pin.peer.is_null() {
        IDirectSoundBuffer_Stop((*filter).dsbuffer);
        (*filter).writepos = (*filter).buf_size;
    }
    return S_OK;
}

unsafe extern "C" fn dsound_render_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_filter(iface);

    SetEvent((*filter).state_event);
    SetEvent((*filter).flush_event);

    if !(*filter).render_thread.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
        (*filter).render_thread_shutdown = true;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).render_cs));
        WakeConditionVariable(core::ptr::addr_of_mut!((*filter).render_cv));
        WaitForSingleObject((*filter).render_thread, INFINITE);
        CloseHandle((*filter).render_thread);
        (*filter).render_thread = core::ptr::null_mut();

        let mut i: core::ffi::c_uint = 0;
        while (i as usize) < (*filter).queued_sample_count {
            IMediaSample_Release(*(*filter).queued_samples.add(i as usize));
            i = i.wrapping_add(1);
        }
        (*filter).queued_sample_count = 0;
    }

    return S_OK;
}

unsafe extern "C" fn dsound_render_wait_state(iface: *mut strmbase_filter, timeout: DWORD) -> HRESULT {
    let filter: *mut dsound_render = impl_from_strmbase_filter(iface);

    if WaitForSingleObject((*filter).state_event, timeout) == WAIT_TIMEOUT {
        return VFW_S_STATE_INTERMEDIATE;
    }
    return S_OK;
}

unsafe extern "system" fn basic_audio_QueryInterface(iface: *mut IBasicAudio, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, riid, out);
}

unsafe extern "system" fn basic_audio_AddRef(iface: *mut IBasicAudio) -> ULONG {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn basic_audio_Release(iface: *mut IBasicAudio) -> ULONG {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}
unsafe extern "system" fn basic_audio_GetTypeInfoCount(iface: *mut IBasicAudio, count: *mut UINT) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);

    *count = 1;
    return S_OK;
}

unsafe extern "system" fn basic_audio_GetTypeInfo(
    iface: *mut IBasicAudio,
    index: UINT,
    lcid: LCID,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);
    TRACE!(
        "filter %p, index %u, lcid %lu, typeinfo %p.\n",
        filter,
        index,
        lcid,
        typeinfo
    );
    return strmbase_get_typeinfo(IBasicAudio_tid, typeinfo);
}
unsafe extern "system" fn basic_audio_GetIDsOfNames(
    iface: *mut IBasicAudio,
    iid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    ids: *mut DISPID,
) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = strmbase_get_typeinfo(IBasicAudio_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn basic_audio_Invoke(iface: *mut IBasicAudio, id: DISPID, iid: REFIID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, result: *mut VARIANT, excepinfo: *mut EXCEPINFO, error_arg: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("filter %p, id %ld, iid %s, lcid %lu, flags %u, params %p, result %p, excepinfo %p, error_arg %p.\n", iface, id, debugstr_guid(iid), lcid, flags as u32, params, result, excepinfo, error_arg);

    hr = strmbase_get_typeinfo(IBasicAudio_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, id as MEMBERID, flags, params, result, excepinfo, error_arg);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn basic_audio_put_Volume(iface: *mut IBasicAudio, volume: LONG) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);

    if volume > (DSBVOLUME_MAX as LONG) || volume < DSBVOLUME_MIN {
        return E_INVALIDARG;
    }

    if !(*filter).dsbuffer.is_null()
        && (IDirectSoundBuffer_SetVolume((*filter).dsbuffer, volume)) < 0
    {
        return E_FAIL;
    }

    (*filter).volume = volume;
    return S_OK;
}

unsafe extern "system" fn basic_audio_get_Volume(iface: *mut IBasicAudio, volume: *mut LONG) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IBasicAudio(iface);
    WINE_TRACE!("filter %p, volume %p.\n", filter, volume);

    if volume.is_null() {
        return E_POINTER;
    }

    *volume = (*filter).volume;
    return S_OK;
}

unsafe extern "system" fn basic_audio_put_Balance(iface: *mut IBasicAudio, balance: LONG) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);

    if balance < DSBPAN_LEFT || balance > (DSBPAN_RIGHT as LONG) {
        return E_INVALIDARG;
    }

    if !(*filter).dsbuffer.is_null()
        && IDirectSoundBuffer_SetPan((*filter).dsbuffer, balance) < 0
    {
        return E_FAIL;
    }

    (*filter).pan = balance;
    return S_OK;
}

unsafe extern "system" fn basic_audio_get_Balance(iface: *mut IBasicAudio, balance: *mut LONG) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IBasicAudio(iface);

    if balance.is_null() {
        return E_POINTER;
    }

    *balance = (*filter).pan;
    return S_OK;
}

unsafe extern "system" fn direct_sound_QueryInterface(iface: *mut IAMDirectSound, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, riid, out);
}

unsafe extern "system" fn direct_sound_AddRef(iface: *mut IAMDirectSound) -> ULONG {
    let filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn direct_sound_Release(iface: *mut IAMDirectSound) -> ULONG {
    let filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}

unsafe extern "system" fn direct_sound_GetDirectSoundInterface(iface: *mut IAMDirectSound, ds: *mut *mut IDirectSound) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    let _ = (filter, ds);

    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_GetPrimaryBufferInterface(iface: *mut IAMDirectSound, buf: *mut *mut IDirectSoundBuffer) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IAMDirectSound(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_GetSecondaryBufferInterface(iface: *mut IAMDirectSound, buf: *mut *mut IDirectSoundBuffer) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    let _ = (filter, buf);

    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_ReleaseDirectSoundInterface(iface: *mut IAMDirectSound, ds: *mut IDirectSound) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IAMDirectSound(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_ReleasePrimaryBufferInterface(iface: *mut IAMDirectSound, buf: *mut IDirectSoundBuffer) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    FIXME!("(%p/%p)->(%p): stub\n", filter, iface, buf);
    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_ReleaseSecondaryBufferInterface(iface: *mut IAMDirectSound, buf: *mut IDirectSoundBuffer) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IAMDirectSound(iface);

    FIXME!("(%p/%p)->(%p): stub\n", filter, iface, buf);

    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_SetFocusWindow(
    iface: *mut IAMDirectSound,
    hwnd: HWND,
    bgaudible: BOOL,
) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    WINE_FIXME!("(%p/%p)->(%p,%d): stub\n", filter, iface, hwnd, bgaudible);
    return E_NOTIMPL;
}

unsafe extern "system" fn direct_sound_GetFocusWindow(iface: *mut IAMDirectSound, hwnd: *mut HWND, bgaudible: *mut BOOL) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IAMDirectSound(iface);
    FIXME!("(%p/%p)->(%p,%p): stub\n", filter, iface, hwnd, bgaudible);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IQualityControl(iface: *mut IQualityControl) -> *mut dsound_render {
    return CONTAINING_RECORD!(iface, dsound_render, IQualityControl_iface);
}

unsafe extern "system" fn quality_control_QueryInterface(iface: *mut IQualityControl, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut dsound_render = impl_from_IQualityControl(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, iid, out);
}

unsafe extern "system" fn quality_control_AddRef(iface: *mut IQualityControl) -> ULONG {
    let filter: *mut dsound_render = impl_from_IQualityControl(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn quality_control_Release(iface: *mut IQualityControl) -> ULONG {
    let filter: *mut dsound_render = impl_from_IQualityControl(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}

unsafe extern "system" fn quality_control_Notify(
    iface: *mut IQualityControl,
    sender: *mut IBaseFilter,
    q: Quality,
) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IQualityControl(iface);
    WINE_FIXME!("filter %p, sender %p, type %#x, proportion %ld, late %s, timestamp %s, stub!\n", filter, sender, q.Type as core::ffi::c_uint, q.Proportion, debugstr_time(q.Late), debugstr_time(q.TimeStamp));
    return E_NOTIMPL;
}

unsafe extern "system" fn quality_control_SetSink(iface: *mut IQualityControl, sink: *mut IQualityControl) -> HRESULT {
    let filter: *mut dsound_render = impl_from_IQualityControl(iface);
    let _ = filter;
    let _ = sink;

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn dsound_render_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    static mut buffer_desc: DSBUFFERDESC = DSBUFFERDESC {
        dwSize: core::mem::size_of::<DSBUFFERDESC>() as DWORD,
        dwFlags: DSBCAPS_PRIMARYBUFFER as DWORD,
        dwBufferBytes: 0,
        dwReserved: 0,
        lpwfxFormat: core::ptr::null_mut(),
        guid3DAlgorithm: GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
    };

    let mut object: *mut dsound_render = core::ptr::null_mut();
    let mut buffer: *mut IDirectSoundBuffer = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("outer %p, out %p.\n", outer, out);

    object = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<dsound_render>() as size_t) as _,
    ) as *mut dsound_render;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        core::ptr::addr_of_mut!((*object).filter),
        outer,
        core::ptr::addr_of!(CLSID_DSoundRender),
        core::ptr::addr_of!(filter_ops),
    );

    hr = system_clock_create(
        core::ptr::addr_of_mut!((*object).filter.IUnknown_inner),
        core::ptr::addr_of_mut!((*object).system_clock),
    );
    if hr < 0 {
        strmbase_filter_cleanup(core::ptr::addr_of_mut!((*object).filter));
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = DirectSoundCreate8(
        core::ptr::null(),
        core::ptr::addr_of_mut!((*object).dsound),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        IUnknown_Release((*object).system_clock);
        strmbase_filter_cleanup(core::ptr::addr_of_mut!((*object).filter));
        free(object as *mut core::ffi::c_void);
        return if hr == DSERR_NODRIVER { VFW_E_NO_AUDIO_HARDWARE } else { hr };
    }

    hr = IDirectSound8_SetCooperativeLevel(
        (*object).dsound,
        GetDesktopWindow(),
        DSSCL_PRIORITY as DWORD,
    );
    if hr < 0 {
        IDirectSound8_Release((*object).dsound);
        IUnknown_Release((*object).system_clock);
        strmbase_filter_cleanup(core::ptr::addr_of_mut!((*object).filter));
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = IDirectSound8_CreateSoundBuffer(
        (*object).dsound,
        core::ptr::addr_of!(buffer_desc),
        core::ptr::addr_of_mut!(buffer),
        core::ptr::null_mut(),
    );
    if hr >= 0 {
        IDirectSoundBuffer_Play(
            buffer,
            0 as DWORD,
            0 as DWORD,
            DSBPLAY_LOOPING as DWORD,
        );
        IDirectSoundBuffer_Release(buffer);
    }

    strmbase_passthrough_init(
        core::ptr::addr_of_mut!((*object).passthrough),
        core::ptr::addr_of_mut!((*object).filter.IBaseFilter_iface) as *mut IUnknown,
    );
    ISeekingPassThru_Init(
        core::ptr::addr_of_mut!((*object).passthrough.ISeekingPassThru_iface),
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!((*object).sink.pin.IPin_iface),
    );

    strmbase_sink_init(
        core::ptr::addr_of_mut!((*object).sink),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_F51974AB3CC6.as_ptr(),
        core::ptr::addr_of!(sink_ops),
        core::ptr::null_mut(),
    );

    (*object).state_event = CreateEventW(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
        core::ptr::null(),
    );
    (*object).flush_event = CreateEventW(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
        core::ptr::null(),
    );

    (*object).IBasicAudio_iface.lpVtbl = core::ptr::addr_of!(basic_audio_vtbl);
    (*object).IAMDirectSound_iface.lpVtbl = core::ptr::addr_of!(direct_sound_vtbl);
    (*object).IQualityControl_iface.lpVtbl = core::ptr::addr_of!(quality_control_vtbl);

    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*object).render_cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).render_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        // C: "<path>: dsound_render.render_cs" (adjacent literal concatenation)
        concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR;
    InitializeConditionVariable(core::ptr::addr_of_mut!((*object).render_cv));

    WINE_TRACE!("Created DirectSound renderer %p.\n", object);

    *out = core::ptr::addr_of_mut!((*object).filter.IUnknown_inner);

    return S_OK;
}

// COM vtable tables — generated from dsoundrender.c by vtbl_gen.py
/// dsoundrender.c:895 `static const IBasicAudioVtbl basic_audio_vtbl`  (slot order: rust:types_amd64.rs)
pub static basic_audio_vtbl: IBasicAudioVtbl = IBasicAudioVtbl {
    QueryInterface: Some(basic_audio_QueryInterface),
    AddRef: Some(basic_audio_AddRef),
    Release: Some(basic_audio_Release),
    GetTypeInfoCount: Some(basic_audio_GetTypeInfoCount),
    GetTypeInfo: Some(basic_audio_GetTypeInfo),
    GetIDsOfNames: Some(basic_audio_GetIDsOfNames),
    Invoke: Some(basic_audio_Invoke),
    put_Volume: Some(basic_audio_put_Volume),
    get_Volume: Some(basic_audio_get_Volume),
    put_Balance: Some(basic_audio_put_Balance),
    get_Balance: Some(basic_audio_get_Balance),
};

/// dsoundrender.c:1000 `static const IAMDirectSoundVtbl direct_sound_vtbl`  (slot order: rust:types_amd64.rs)
pub static direct_sound_vtbl: IAMDirectSoundVtbl = IAMDirectSoundVtbl {
    QueryInterface: Some(direct_sound_QueryInterface),
    AddRef: Some(direct_sound_AddRef),
    Release: Some(direct_sound_Release),
    GetDirectSoundInterface: Some(direct_sound_GetDirectSoundInterface),
    GetPrimaryBufferInterface: Some(direct_sound_GetPrimaryBufferInterface),
    GetSecondaryBufferInterface: Some(direct_sound_GetSecondaryBufferInterface),
    ReleaseDirectSoundInterface: Some(direct_sound_ReleaseDirectSoundInterface),
    ReleasePrimaryBufferInterface: Some(direct_sound_ReleasePrimaryBufferInterface),
    ReleaseSecondaryBufferInterface: Some(direct_sound_ReleaseSecondaryBufferInterface),
    SetFocusWindow: Some(direct_sound_SetFocusWindow),
    GetFocusWindow: Some(direct_sound_GetFocusWindow),
};

/// dsoundrender.c:1059 `static const IQualityControlVtbl quality_control_vtbl`  (slot order: rust:types_amd64.rs)
pub static quality_control_vtbl: IQualityControlVtbl = IQualityControlVtbl {
    QueryInterface: Some(quality_control_QueryInterface),
    AddRef: Some(quality_control_AddRef),
    Release: Some(quality_control_Release),
    Notify: Some(quality_control_Notify),
    SetSink: Some(quality_control_SetSink),
};
