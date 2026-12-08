use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime); -- debug channel macro, no Rust declaration emitted.

// #define GET_BE_WORD / GET_BE_DWORD: function-like macros, inlined by the functions
// (RtlUshortByteSwap / RtlUlongByteSwap on little-endian targets).

#[repr(C)]
#[derive(Copy, Clone)]
pub struct midi_event__bindgen_ty_1__bindgen_ty_1 {
    pub data: [BYTE; 2],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct midi_event__bindgen_ty_1__bindgen_ty_2 {
    pub meta_type: BYTE,
    pub tempo: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union midi_event__bindgen_ty_1 {
    pub __bindgen_anon_1: midi_event__bindgen_ty_1__bindgen_ty_1,
    pub __bindgen_anon_2: midi_event__bindgen_ty_1__bindgen_ty_2,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct midi_event {
    pub delta_time: MUSIC_TIME,
    pub status: BYTE,
    pub __bindgen_anon_1: midi_event__bindgen_ty_1,
}
pub type Pmidi_event = *mut midi_event;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct midi_seqtrack_item {
    pub entry: list,
    pub item: DMUS_IO_SEQ_ITEM,
}
pub type Pmidi_seqtrack_item = *mut midi_seqtrack_item;

pub type Pmidi_parser = *mut midi_parser;

pub const MIDI_META_SEQUENCE_NUMBER: i32 = 0x00;
pub const MIDI_META_TEXT_EVENT: i32 = 0x01;
pub const MIDI_META_COPYRIGHT_NOTICE: i32 = 0x02;
pub const MIDI_META_TRACK_NAME: i32 = 0x03;
pub const MIDI_META_INSTRUMENT_NAME: i32 = 0x04;
pub const MIDI_META_LYRIC: i32 = 0x05;
pub const MIDI_META_MARKER: i32 = 0x06;
pub const MIDI_META_CUE_POINT: i32 = 0x07;
pub const MIDI_META_CHANNEL_PREFIX_ASSIGNMENT: i32 = 0x20;
pub const MIDI_META_END_OF_TRACK: i32 = 0x2f;
pub const MIDI_META_SET_TEMPO: i32 = 0x51;
pub const MIDI_META_SMPTE_OFFSET: i32 = 0x54;
pub const MIDI_META_TIME_SIGNATURE: i32 = 0x58;
pub const MIDI_META_KEY_SIGNATURE: i32 = 0x59;
pub const MIDI_META_SEQUENCER_SPECIFIC: i32 = 0x7f;

unsafe extern "C" fn stream_read_at_most(stream: *mut IStream, buffer: *mut core::ffi::c_void, size: ULONG, bytes_left: *mut ULONG) -> HRESULT {
    let mut hr: HRESULT;
    let mut read: ULONG = 0;
    if size > *bytes_left {
        hr = IStream_Read(stream, buffer, *bytes_left, core::ptr::addr_of_mut!(read));
    } else {
        hr = IStream_Read(stream, buffer, size, core::ptr::addr_of_mut!(read));
    }
    if hr != S_OK {
        return hr;
    }
    *bytes_left -= read;
    if read < size {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "C" fn read_variable_length_number(stream: *mut IStream, out: *mut DWORD, bytes_left: *mut ULONG) -> HRESULT {
    let mut byte: BYTE = 0;
    let mut hr: HRESULT = S_OK;

    *out = 0;
    loop {
        hr = stream_read_at_most(stream, core::ptr::addr_of_mut!(byte) as *mut core::ffi::c_void, 1, bytes_left);
        if hr != S_OK {
            return hr;
        }
        *out = (*out << 7) | ((byte & 0x7f) as DWORD);
        if !((byte & 0x80) != 0) {
            break;
        }
    }
    return S_OK;
}

unsafe extern "C" fn read_midi_event(stream: *mut IStream, event: *mut midi_event, last_status: *mut BYTE, bytes_left: *mut ULONG) -> HRESULT {
    let mut byte: BYTE = 0;
    let mut status_type: BYTE;
    let mut length: DWORD = 0;
    let mut data: [BYTE; 3] = [0; 3];
    let mut offset: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut delta_time: DWORD = 0;

    hr = read_variable_length_number(stream, core::ptr::addr_of_mut!(delta_time), bytes_left);
    if hr != S_OK {
        return hr;
    }
    (*event).delta_time = delta_time as MUSIC_TIME;

    hr = stream_read_at_most(stream, core::ptr::addr_of_mut!(byte) as *mut core::ffi::c_void, 1, bytes_left);
    if hr != S_OK {
        return hr;
    }

    if (byte & 0x80) != 0 {
        *last_status = byte;
        (*event).status = *last_status;
        hr = stream_read_at_most(stream, core::ptr::addr_of_mut!(byte) as *mut core::ffi::c_void, 1, bytes_left);
        if hr != S_OK {
            return hr;
        }
    } else {
        (*event).status = *last_status;
    }

    if ((*event).status) as u32 == MIDI_META {
        (*event).__bindgen_anon_1.__bindgen_anon_2.meta_type = byte;

        hr = read_variable_length_number(stream, core::ptr::addr_of_mut!(length), bytes_left);
        if hr != S_OK {
            return hr;
        }

        match ((*event).__bindgen_anon_1.__bindgen_anon_2.meta_type) as i32 {
            MIDI_META_SET_TEMPO => {
                if length != 3 {
                    ERR!("Invalid MIDI meta event length %lu for set tempo event.\n", length);
                    return E_FAIL;
                }
                hr = stream_read_at_most(stream, core::ptr::addr_of_mut!(data) as *mut BYTE as *mut core::ffi::c_void, 3, bytes_left);
                if hr < 0 {
                    return hr;
                }
                (*event).__bindgen_anon_1.__bindgen_anon_2.tempo =
                    (((data[0] as ULONG) << 16)
                        | ((data[1] as ULONG) << 8)
                        | (data[2] as ULONG)) as ULONG;
            }
            _ => {
                if *bytes_left < length {
                    return S_FALSE;
                }
                offset.QuadPart = length as LONGLONG;
                hr = IStream_Seek(stream, offset, STREAM_SEEK_CUR, core::ptr::null_mut());
                if hr < 0 {
                    return hr;
                }
                *bytes_left = (*bytes_left).wrapping_sub(length);
                (*event).__bindgen_anon_1.__bindgen_anon_2.tempo = 0;
            }
        }

        return S_OK;
    } else if ((*event).status) as u32 == MIDI_SYSEX1 || ((*event).status) as u32 == MIDI_SYSEX2 {
        if (byte & 0x80) != 0 {
            hr = read_variable_length_number(stream, core::ptr::addr_of_mut!(length), bytes_left);
            if hr != S_OK {
                return hr;
            }
            length = (length << 8) | ((byte & 0x7f) as DWORD);
        } else {
            length = byte as DWORD;
        }

        if *bytes_left < length {
            return S_FALSE;
        }
        offset.QuadPart = length as LONGLONG;
        hr = IStream_Seek(stream, offset, STREAM_SEEK_CUR, core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }
        *bytes_left = (*bytes_left).wrapping_sub(length);

        return S_OK;
    }

    status_type = (*event).status & 0xf0;
    (*event).__bindgen_anon_1.__bindgen_anon_1.data[0] = byte;
    if (status_type) as u32 != MIDI_PROGRAM_CHANGE && (status_type) as u32 != MIDI_CHANNEL_PRESSURE {
        hr = stream_read_at_most(stream, core::ptr::addr_of_mut!(byte) as *mut core::ffi::c_void, 1, bytes_left);
        if hr != S_OK {
            return hr;
        }
    }
    (*(*event).__bindgen_anon_1.__bindgen_anon_1.data.as_mut_ptr().add(1)) = byte;

    return S_OK;
}

unsafe extern "C" fn midi_parser_handle_set_tempo(parser: *mut midi_parser, event: *mut midi_event) -> HRESULT {
    let mut tempo: DMUS_TEMPO_PARAM = core::mem::zeroed();
    let mut dmusic_time: MUSIC_TIME = ((*parser).time as ULONGLONG * DMUS_PPQ as ULONGLONG / (*parser).division as ULONGLONG) as MUSIC_TIME;
    let mut hr: HRESULT;

    if (*parser).tempotrack.is_null() && ({
        hr = CoCreateInstance(core::ptr::addr_of!(CLSID_DirectMusicTempoTrack), core::ptr::null_mut(), CLSCTX_INPROC_SERVER as DWORD,
            core::ptr::addr_of!(IID_IDirectMusicTrack), core::ptr::addr_of_mut!((*parser).tempotrack) as *mut LPVOID);
        hr < 0
    }) {
        return hr;
    }

    tempo.mtTime = dmusic_time;
    tempo.dblTempo = 60 as f64 * 1000000.0 / (*event).__bindgen_anon_1.__bindgen_anon_2.tempo as f64;

    return IDirectMusicTrack_SetParam((*parser).tempotrack, core::ptr::addr_of!(GUID_TempoParam), dmusic_time, core::ptr::addr_of_mut!(tempo) as *mut core::ffi::c_void);
}

unsafe extern "C" fn midi_parser_handle_program_change(
    parser: *mut midi_parser,
    event: *mut midi_event,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut instrument: DMUS_IO_INSTRUMENT = core::mem::zeroed();
    let mut band: *mut IDirectMusicBand = core::ptr::null_mut();
    let mut band_param: DMUS_BAND_PARAM = core::mem::zeroed();
    let dmusic_time: MUSIC_TIME = ((*parser).time as ULONGLONG)
        .wrapping_mul(DMUS_PPQ as ULONGLONG)
        .wrapping_div((*parser).division as ULONGLONG) as MUSIC_TIME;
    instrument.dwPChannel = ((*event).status as DWORD) & (0xf as DWORD);
    instrument.dwFlags = DMUS_IO_INST_PATCH as DWORD;
    instrument.dwPatch =
        (*(*event).__bindgen_anon_1.__bindgen_anon_1.data.as_ptr().add(0 as usize)) as DWORD;
    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_DirectMusicBand),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IDirectMusicBand),
        core::ptr::addr_of_mut!(band) as *mut LPVOID,
    );
    if hr < (0 as HRESULT) {
        return hr;
    }
    hr = band_add_instrument(band, core::ptr::addr_of_mut!(instrument));

    if hr >= (0 as HRESULT) {
        band_param.pBand = band;
        band_param.mtTimePhysical = dmusic_time;
        hr = IDirectMusicTrack_SetParam(
            (*parser).bandtrack,
            core::ptr::addr_of!(GUID_BandParam),
            dmusic_time,
            core::ptr::addr_of_mut!(band_param) as *mut core::ffi::c_void,
        );
    } else {
        WARN!("Failed to add instrument to band\n");
    }

    IDirectMusicBand_Release(band);
    return hr;
}

unsafe extern "C" fn midi_parser_handle_note_on_off(
    mut parser: *mut midi_parser,
    mut event: *mut midi_event,
) -> HRESULT {
    let mut new_velocity: BYTE = (if (((*event).status & 0xf0)) as u32 == MIDI_NOTE_OFF {
        0
    } else {
        (*(*event).__bindgen_anon_1.__bindgen_anon_1.data.as_ptr().add(1))
    }) as BYTE;
    let mut note: BYTE = (*event).__bindgen_anon_1.__bindgen_anon_1.data[0];
    let mut channel: BYTE = ((*event).status & 0xf) as BYTE;
    let mut index: DWORD = (channel as DWORD)
        .wrapping_mul(128 as DWORD)
        .wrapping_add(note as DWORD);
    let mut dmusic_time: MUSIC_TIME = 0;
    let mut note_state: *mut midi_seqtrack_item = (*parser).note_states[index as usize];
    let mut seq_item: *mut DMUS_IO_SEQ_ITEM = core::ptr::null_mut::<DMUS_IO_SEQ_ITEM>();
    let mut item: *mut midi_seqtrack_item = core::ptr::null_mut::<midi_seqtrack_item>();

    if new_velocity != 0 {
        dmusic_time = ((*parser).time as ULONGLONG)
            .wrapping_mul(DMUS_PPQ as ULONGLONG)
            .wrapping_div((*parser).division as ULONGLONG) as MUSIC_TIME;

        item = calloc(
            1 as size_t,
            core::mem::size_of::<midi_seqtrack_item>() as size_t,
        ) as *mut midi_seqtrack_item;
        if item.is_null() {
            return E_OUTOFMEMORY;
        }

        seq_item = core::ptr::addr_of_mut!((*item).item);
        (*seq_item).mtTime = dmusic_time;
        (*seq_item).mtDuration = 1 as MUSIC_TIME;
        (*seq_item).dwPChannel = channel as DWORD;
        (*seq_item).bStatus = MIDI_NOTE_ON as BYTE;
        (*seq_item).bByte1 = note;
        (*seq_item).bByte2 = new_velocity;
        list_add_tail(
            core::ptr::addr_of_mut!((*parser).seqtrack_items),
            core::ptr::addr_of_mut!((*item).entry),
        );
        (*parser).seqtrack_items_count = (*parser).seqtrack_items_count.wrapping_add(1);

        if note_state.is_null() {
            (*parser).note_states[index as usize] = item;
        }
    } else if !note_state.is_null() {
        (*note_state).item.mtDuration = ((*parser).time as ULONGLONG)
            .wrapping_mul(DMUS_PPQ as ULONGLONG)
            .wrapping_div((*parser).division as ULONGLONG)
            .wrapping_sub((*note_state).item.mtTime as ULONGLONG) as MUSIC_TIME;
        if (*note_state).item.mtDuration == 0 as MUSIC_TIME {
            (*note_state).item.mtDuration = 1 as MUSIC_TIME;
        }

        (*parser).note_states[index as usize] = core::ptr::null_mut::<midi_seqtrack_item>();
    }

    return S_OK;
}

unsafe extern "C" fn midi_parser_handle_control(
    parser: *mut midi_parser,
    event: *mut midi_event,
) -> HRESULT {
    let mut item: *mut midi_seqtrack_item = core::ptr::null_mut::<midi_seqtrack_item>();
    let mut seq_item: *mut DMUS_IO_SEQ_ITEM = core::ptr::null_mut::<DMUS_IO_SEQ_ITEM>();
    let dmusic_time: MUSIC_TIME = ((*parser).time as ULONGLONG)
        .wrapping_mul(DMUS_PPQ as ULONGLONG)
        .wrapping_div((*parser).division as ULONGLONG) as MUSIC_TIME;

    item = calloc(
        1 as size_t,
        core::mem::size_of::<midi_seqtrack_item>() as size_t,
    ) as *mut midi_seqtrack_item;
    if item.is_null() {
        return E_OUTOFMEMORY;
    }

    seq_item = core::ptr::addr_of_mut!((*item).item);
    (*seq_item).mtTime = dmusic_time;
    (*seq_item).mtDuration = 0 as MUSIC_TIME;
    (*seq_item).dwPChannel = ((*event).status as core::ffi::c_int
        & 0xf as core::ffi::c_int) as DWORD;
    (*seq_item).bStatus = ((*event).status as core::ffi::c_int
        & 0xf0 as core::ffi::c_int) as BYTE;
    (*seq_item).bByte1 =
        (*(*event).__bindgen_anon_1.__bindgen_anon_1.data.as_ptr().add(0 as usize));
    (*seq_item).bByte2 =
        (*(*event).__bindgen_anon_1.__bindgen_anon_1.data.as_ptr().add(1 as usize));
    list_add_tail(
        core::ptr::addr_of_mut!((*parser).seqtrack_items),
        core::ptr::addr_of_mut!((*item).entry),
    );
    (*parser).seqtrack_items_count = (*parser).seqtrack_items_count.wrapping_add(1);

    return S_OK;
}

unsafe extern "C" fn midi_seqtrack_item_compare(
    a: *const core::ffi::c_void,
    b: *const core::ffi::c_void,
) -> core::ffi::c_int {
    let item_a: *const DMUS_IO_SEQ_ITEM = a as *const DMUS_IO_SEQ_ITEM;
    let item_b: *const DMUS_IO_SEQ_ITEM = b as *const DMUS_IO_SEQ_ITEM;
    return (*item_a).mtTime as core::ffi::c_int - (*item_b).mtTime as core::ffi::c_int;
}

unsafe extern "C" fn midi_parser_parse(
    parser: *mut midi_parser,
    segment: *mut IDirectMusicSegment8,
) -> HRESULT {
    let mut i: WORD = 0;
    let mut hr: HRESULT = 0;
    let mut music_length: MUSIC_TIME = 0;
    let mut seq_items: *mut DMUS_IO_SEQ_ITEM = core::ptr::null_mut();
    let mut item: *mut midi_seqtrack_item;

    i = 0;
    loop {
        let mut magic: [BYTE; 4] = [0; 4];
        let mut last_status: BYTE = 0;
        let mut length_be: DWORD = 0;
        let mut length: ULONG = 0;
        let mut read: ULONG = 0;
        let mut event: midi_event = core::mem::zeroed();

        hr = IStream_Read(
            (*parser).stream,
            core::ptr::addr_of_mut!(magic) as *mut BYTE as *mut core::ffi::c_void,
            core::mem::size_of::<[BYTE; 4]>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if hr != S_OK {
            break;
        }
        if (read as usize) < core::mem::size_of::<[BYTE; 4]>() {
            break;
        }
        if memcmp(
            core::ptr::addr_of_mut!(magic) as *mut BYTE as *const core::ffi::c_void,
            b"MTrk\0" as *const u8 as *const core::ffi::c_char as *const core::ffi::c_void,
            4 as usize,
        ) != 0
        {
            break;
        }

        hr = IStream_Read(
            (*parser).stream,
            core::ptr::addr_of_mut!(length_be) as *mut core::ffi::c_void,
            core::mem::size_of::<DWORD>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if hr != S_OK {
            break;
        }
        if (read as usize) < core::mem::size_of::<DWORD>() {
            break;
        }
        length = GET_BE_DWORD!(length_be);

        loop {
            hr = read_midi_event(
                (*parser).stream,
                core::ptr::addr_of_mut!(event),
                core::ptr::addr_of_mut!(last_status),
                core::ptr::addr_of_mut!(length),
            );
            if !(hr == S_OK) {
                break;
            }
            (*parser).time += event.delta_time;
            if event.status == 0xff && event.__bindgen_anon_1.__bindgen_anon_2.meta_type == (MIDI_META_SET_TEMPO as BYTE) {
                hr = midi_parser_handle_set_tempo(parser, core::ptr::addr_of_mut!(event));
            } else {
                let s = event.status & 0xf0;
                if (s) as u32 == MIDI_NOTE_ON || (s) as u32 == MIDI_NOTE_OFF {
                    hr = midi_parser_handle_note_on_off(parser, core::ptr::addr_of_mut!(event));
                } else if (s) as u32 == MIDI_CHANNEL_PRESSURE
                    || (s) as u32 == MIDI_PITCH_BEND_CHANGE
                    || (s) as u32 == MIDI_CONTROL_CHANGE
                {
                    hr = midi_parser_handle_control(parser, core::ptr::addr_of_mut!(event));
                } else if (s) as u32 == MIDI_PROGRAM_CHANGE {
                    hr = midi_parser_handle_program_change(parser, core::ptr::addr_of_mut!(event));
                } else {
                    FIXME!(
                        "Unhandled MIDI event type %#02x at time +%lu\n",
                        event.status as core::ffi::c_uint,
                        (*parser).time
                    );
                }
            }
            if hr < 0 {
                break;
            }
        }

        if hr < 0 {
            break;
        }

        if (*parser).time > music_length {
            music_length = (*parser).time;
        }
        (*parser).time = 0;
        memset(
            core::ptr::addr_of_mut!((*parser).note_states) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<[*mut midi_seqtrack_item; 128 * 16]>() as usize,
        );
        i = i.wrapping_add(1);
    }
    if hr < 0 {
        return hr;
    }

    seq_items = calloc(
        (*parser).seqtrack_items_count as usize,
        core::mem::size_of::<DMUS_IO_SEQ_ITEM>() as usize,
    ) as *mut DMUS_IO_SEQ_ITEM;
    if seq_items.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    item = ((*parser).seqtrack_items.next as *mut u8)
        .offset(-(core::mem::offset_of!(midi_seqtrack_item, entry) as isize))
        as *mut midi_seqtrack_item;
    while core::ptr::addr_of_mut!((*item).entry)
        != core::ptr::addr_of_mut!((*parser).seqtrack_items)
    {
        let fresh15 = i;
        i = i.wrapping_add(1);
        *seq_items.offset(fresh15 as isize) = (*item).item;
        item = ((*item).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(midi_seqtrack_item, entry) as isize))
            as *mut midi_seqtrack_item;
    }
    sequence_track_set_items(
        (*parser).seqtrack,
        seq_items,
        (*parser).seqtrack_items_count as core::ffi::c_uint,
    );
    qsort(
        seq_items as *mut core::ffi::c_void,
        (*parser).seqtrack_items_count as usize,
        core::mem::size_of::<DMUS_IO_SEQ_ITEM>() as usize,
        Some(midi_seqtrack_item_compare),
    );

    music_length = (music_length as ULONGLONG)
        .wrapping_mul(DMUS_PPQ as ULONGLONG)
        .wrapping_div((*parser).division as ULONGLONG)
        .wrapping_add(1 as ULONGLONG) as MUSIC_TIME;
    if hr >= 0 {
        hr = IDirectMusicSegment8_SetLength(segment, music_length);
    }
    if hr >= 0 {
        hr = IDirectMusicSegment8_InsertTrack(
            segment,
            (*parser).bandtrack,
            0xffff,
        );
    }
    if hr >= 0 {
        hr = IDirectMusicSegment8_InsertTrack(
            segment,
            (*parser).chordtrack,
            0xffff,
        );
    }
    if hr >= 0 && !(*parser).tempotrack.is_null() {
        hr = IDirectMusicSegment8_InsertTrack(
            segment,
            (*parser).tempotrack,
            0xffff,
        );
    }
    if hr >= 0 {
        hr = IDirectMusicSegment8_InsertTrack(
            segment,
            (*parser).seqtrack as *mut IDirectMusicTrack,
            0xffff,
        );
    }

    return hr;
}

unsafe extern "C" fn midi_parser_destroy(parser: *mut midi_parser) {
    let mut item: *mut midi_seqtrack_item = core::ptr::null_mut();
    let mut next_item: *mut midi_seqtrack_item = core::ptr::null_mut();
    IStream_Release((*parser).stream);
    if !(*parser).bandtrack.is_null() {
        IDirectMusicTrack_Release((*parser).bandtrack);
    }
    if !(*parser).chordtrack.is_null() {
        IDirectMusicTrack_Release((*parser).chordtrack);
    }
    if !(*parser).tempotrack.is_null() {
        IDirectMusicTrack_Release((*parser).tempotrack);
    }
    if !(*parser).seqtrack.is_null() {
        IDirectMusicTrack_Release(((*parser).seqtrack).cast());
    }
    item = ((*parser).seqtrack_items.next as *mut u8)
        .sub(core::mem::offset_of!(midi_seqtrack_item, entry)) as *mut midi_seqtrack_item;
    next_item = ((*item).entry.next as *mut u8)
        .sub(core::mem::offset_of!(midi_seqtrack_item, entry)) as *mut midi_seqtrack_item;
    while &raw mut (*item).entry != &raw mut (*parser).seqtrack_items {
        list_remove(&raw mut (*item).entry);
        free(item as *mut core::ffi::c_void);
        item = next_item;
        next_item = ((*item).entry.next as *mut u8)
            .sub(core::mem::offset_of!(midi_seqtrack_item, entry)) as *mut midi_seqtrack_item;
    }
    free(parser as *mut core::ffi::c_void);
}

unsafe extern "C" fn midi_parser_new(stream: *mut IStream, out_parser: *mut *mut midi_parser) -> HRESULT {
    let mut offset: LARGE_INTEGER = core::mem::zeroed();
    let mut length: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut format: WORD = 0;
    let mut number_of_tracks: WORD = 0;
    let mut division: WORD = 0;
    let mut parser: *mut midi_parser = core::ptr::null_mut();

    *out_parser = core::ptr::null_mut();

    /* Skip over the 'MThd' magic number. */
    offset.QuadPart = 4;
    hr = IStream_Seek(stream, offset, STREAM_SEEK_SET, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(length) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }
    length = GET_BE_DWORD!(length);

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(format) as *mut core::ffi::c_void,
        core::mem::size_of::<WORD>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }
    format = GET_BE_WORD!(format);

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(number_of_tracks) as *mut core::ffi::c_void,
        core::mem::size_of::<WORD>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    number_of_tracks = GET_BE_WORD!(number_of_tracks);
    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(division) as *mut core::ffi::c_void,
        core::mem::size_of::<WORD>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }
    division = GET_BE_WORD!(division);
    if division & 0x8000 != 0 {
        WARN!("SMPTE time division not implemented yet\n");
        return DMUS_E_UNSUPPORTED_STREAM;
    }
    // Diverges from the C, which accepts a division of 0 and then divides every event time
    // by it (a trap on x86; here wrapping_div would panic on every arch).
    if division == 0 {
        WARN!("Invalid MIDI time division 0\n");
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    TRACE!(
        "MIDI format %u, %u tracks, division %u\n",
        format as core::ffi::c_uint,
        number_of_tracks as core::ffi::c_uint,
        division as core::ffi::c_uint
    );

    parser = calloc(
        1 as usize,
        core::mem::size_of::<midi_parser>(),
    ) as *mut midi_parser;
    if parser.is_null() {
        return E_OUTOFMEMORY;
    }
    list_init(core::ptr::addr_of_mut!((*parser).seqtrack_items));
    IStream_AddRef(stream);
    (*parser).stream = stream;
    (*parser).division = division as DWORD;
    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_DirectMusicBandTrack),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IDirectMusicTrack),
        core::ptr::addr_of_mut!((*parser).bandtrack) as *mut LPVOID,
    );
    if hr >= 0 {
        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_DirectMusicChordTrack),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IDirectMusicTrack),
            core::ptr::addr_of_mut!((*parser).chordtrack) as *mut LPVOID,
        );
    }
    if hr >= 0 {
        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_DirectMusicSeqTrack),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IDirectMusicTrack),
            core::ptr::addr_of_mut!((*parser).seqtrack) as *mut LPVOID,
        );
    }

    if hr < 0 {
        midi_parser_destroy(parser);
    } else {
        *out_parser = parser;
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn parse_midi(stream: *mut IStream, segment: *mut IDirectMusicSegment8) -> HRESULT {
    let mut parser: *mut midi_parser = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    hr = midi_parser_new(stream, core::ptr::addr_of_mut!(parser));
    if hr < 0 {
        return hr;
    }
    hr = midi_parser_parse(parser, segment);
    midi_parser_destroy(parser);
    return hr;
}
