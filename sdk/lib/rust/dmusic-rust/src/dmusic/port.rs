use crate::dmusic::clock::DMUSIC_CreateReferenceClockImpl;
use crate::dmusic::dmobject::debugstr_dmguid;
use crate::dmusic::dmusic::dmusic_remove_port;
use crate::dmusic::download::download;
use crate::dmusic::download::download_create;
use crate::dmusic::instrument::instrument;
use crate::dmusic::instrument::instrument_download_to_port;
use crate::dmusic::instrument::instrument_unload_from_port;
use crate::dmusic::dmusic::master_clock;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmusic)
pub const WINE_DBCH_DMUSIC: &[u8] = b"dmusic\0";

#[repr(C)]
pub struct download_entry {
    pub entry: list,
    pub download: *mut IDirectMusicDownload,
    pub handle: HANDLE,
    pub id: DWORD,
}

#[repr(C)]
pub struct synth_port {
    pub IDirectMusicPort_iface: IDirectMusicPort,
    pub IDirectMusicPortDownload_iface: IDirectMusicPortDownload,
    pub IDirectMusicThru_iface: IDirectMusicThru,
    pub IKsControl_iface: IKsControl,
    pub ref_: LONG,
    pub parent: *mut IDirectMusic8Impl,
    pub dsound: *mut IDirectSound,
    pub dsbuffer: *mut IDirectSoundBuffer,
    pub synth: *mut IDirectMusicSynth,
    pub synth_sink: *mut IDirectMusicSynthSink,
    pub active: BOOL,
    pub params: DMUS_PORTPARAMS,
    pub nrofgroups: i32,
    pub group: [DMUSIC_PRIVATE_CHANNEL_GROUP; 1],

    pub downloads: list,
    pub next_dlid: DWORD,
}

#[repr(C)]
pub struct midi_port {
    pub IDirectMusicPort_iface: IDirectMusicPort,
    pub IDirectMusicThru_iface: IDirectMusicThru,
    pub ref_: LONG,
    pub clock: *mut IReferenceClock,
}

/// Rust-only, with no C twin: the C-shaped `midi_port` (laid out exactly as port.c's, which
/// scan_struct_vs_clang holds it to) followed by the parent the C's port lacks. Diverges from
/// the C: see midi_IDirectMusicPort_Release. midi_port_create allocates THIS, so every
/// `midi_port` (the first field, offset 0) is the head of one.
#[repr(C)]
pub struct midi_port_owned {
    pub port: midi_port,
    pub parent: *mut IDirectMusic8Impl,
}

unsafe fn midi_port_parent(port: *mut midi_port) -> *mut *mut IDirectMusic8Impl {
    &raw mut (*(port as *mut midi_port_owned)).parent
}

unsafe extern "C" fn synth_from_IDirectMusicPort(iface: *mut IDirectMusicPort) -> *mut synth_port {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(synth_port, IDirectMusicPort_iface)) as *mut synth_port;
}

unsafe extern "C" fn synth_from_IDirectMusicPortDownload(
    iface: *mut IDirectMusicPortDownload,
) -> *mut synth_port {
    return CONTAINING_RECORD!(iface, synth_port, IDirectMusicPortDownload_iface);
}

unsafe extern "C" fn synth_from_IDirectMusicThru(iface: *mut IDirectMusicThru) -> *mut synth_port {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(synth_port, IDirectMusicThru_iface))
        as *mut synth_port;
}

unsafe extern "C" fn synth_from_IKsControl(iface: *mut IKsControl) -> *mut synth_port {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(synth_port, IKsControl_iface)) as *mut synth_port;
}

unsafe extern "system" fn synth_port_QueryInterface(iface: *mut IDirectMusicPort, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectMusicPort)) != false {
        *ret_iface = core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectMusicPortDownload)) != false {
        *ret_iface = core::ptr::addr_of_mut!((*This).IDirectMusicPortDownload_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectMusicThru)) != false {
        *ret_iface = core::ptr::addr_of_mut!((*This).IDirectMusicThru_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IKsControl)) != false {
        *ret_iface = core::ptr::addr_of_mut!((*This).IKsControl_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);
        *ret_iface = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);

    return S_OK;
}

unsafe extern "system" fn synth_port_AddRef(iface: *mut IDirectMusicPort) -> ULONG {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn synth_port_Release(iface: *mut IDirectMusicPort) -> ULONG {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    let mut ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        let mut entry: *mut download_entry = core::ptr::null_mut::<download_entry>();
        let mut next: *mut download_entry = core::ptr::null_mut::<download_entry>();
        entry = ((*This).downloads.next as *mut u8)
            .offset(-(core::mem::offset_of!(download_entry, entry) as isize))
            as *mut download_entry;
        next = ((*entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(download_entry, entry) as isize))
            as *mut download_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).downloads) {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            IDirectMusicDownload_Release((*entry).download);
            free(entry as *mut core::ffi::c_void);
            entry = next;
            next = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(download_entry, entry) as isize))
                as *mut download_entry;
        }

        dmusic_remove_port((*This).parent, iface);
        IDirectMusicSynthSink_Release((*This).synth_sink);
        IDirectMusicSynth_Activate((*This).synth, (FALSE) as BOOL);
        IDirectMusicSynth_Close((*This).synth);
        IDirectMusicSynth_Release((*This).synth);
        if !(*This).dsbuffer.is_null() {
            IDirectSoundBuffer_Release((*This).dsbuffer);
        }
        if !(*This).dsound.is_null() {
            IDirectSound_Release((*This).dsound);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn synth_port_PlayBuffer(iface: *mut IDirectMusicPort, buffer: *mut IDirectMusicBuffer) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    let mut hr: HRESULT;
    let mut time: REFERENCE_TIME = core::mem::zeroed();
    let mut data: LPBYTE = core::mem::zeroed();
    let mut size: DWORD = core::mem::zeroed();

    if buffer.is_null() {
        return E_POINTER;
    }

    hr = IDirectMusicBuffer_GetStartTime(buffer, core::ptr::addr_of_mut!(time));

    if hr >= 0 {
        hr = IDirectMusicBuffer_GetRawBufferPtr(buffer, core::ptr::addr_of_mut!(data));
    }

    if hr >= 0 {
        hr = IDirectMusicBuffer_GetUsedBytes(buffer, core::ptr::addr_of_mut!(size));
    }

    if hr >= 0 {
        hr = IDirectMusicSynth_PlayBuffer((*This).synth, time, data, size);
    }

    return hr;
}
unsafe extern "system" fn synth_port_SetReadNotificationHandle(
    iface: *mut IDirectMusicPort,
    event: HANDLE,
) -> HRESULT {
    // TRACE("(%p, %p): method not implemented\n", iface, event);
    E_NOTIMPL
}
unsafe extern "system" fn synth_port_Read(
    iface: *mut IDirectMusicPort,
    buffer: *mut IDirectMusicBuffer,
) -> HRESULT {
    // TRACE("(%p, %p): method not implemented\n", iface, buffer);
    E_NOTIMPL
}

unsafe extern "system" fn synth_port_DownloadInstrument(
    iface: *mut IDirectMusicPort,
    instrument: *mut IDirectMusicInstrument,
    downloaded_instrument: *mut *mut IDirectMusicDownloadedInstrument,
    note_ranges: *mut DMUS_NOTERANGE,
    num_note_ranges: DWORD,
) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    TRACE!("(%p, %p, %p, %p, %ld)\n", iface, instrument, downloaded_instrument, note_ranges, num_note_ranges);

    if instrument.is_null() || downloaded_instrument.is_null() || (num_note_ranges != 0 && note_ranges.is_null()) {
        return E_POINTER;
    }

    return instrument_download_to_port(
        instrument,
        core::ptr::addr_of_mut!((*This).IDirectMusicPortDownload_iface),
        downloaded_instrument,
    );
}

unsafe extern "system" fn synth_port_UnloadInstrument(
    iface: *mut IDirectMusicPort,
    downloaded_instrument: *mut IDirectMusicDownloadedInstrument,
) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    TRACE!("(%p, %p)\n", iface, downloaded_instrument);

    if downloaded_instrument.is_null() {
        return E_POINTER;
    }

    return instrument_unload_from_port(
        downloaded_instrument,
        core::ptr::addr_of_mut!((*This).IDirectMusicPortDownload_iface),
    );
}

unsafe extern "system" fn synth_port_GetLatencyClock(iface: *mut IDirectMusicPort, clock: *mut *mut IReferenceClock) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    return IDirectMusicSynth8_GetLatencyClock(((*This).synth).cast(), clock);
}

unsafe extern "system" fn synth_port_GetRunningStats(iface: *mut IDirectMusicPort, stats: *mut DMUS_SYNTHSTATS) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    WINE_FIXME!("(%p/%p)->(%p): stub\n", iface, This, stats);
    return S_OK;
}
unsafe extern "system" fn synth_port_Compact(iface: *mut IDirectMusicPort) -> HRESULT {
    // TRACE("(%p): method not implemented\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn synth_port_GetCaps(iface: *mut IDirectMusicPort, port_caps: *mut DMUS_PORTCAPS) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    WINE_TRACE!("(%p, %p)\n", iface, port_caps);
    return IDirectMusicSynth_GetPortCaps((*This).synth, port_caps);
}
unsafe extern "system" fn synth_port_DeviceIoControl(
    mut iface: *mut IDirectMusicPort,
    mut io_control_code: DWORD,
    mut in_buffer: *mut ::core::ffi::c_void,
    mut in_buffer_size: DWORD,
    mut out_buffer: *mut ::core::ffi::c_void,
    mut out_buffer_size: DWORD,
    mut bytes_returned: *mut DWORD,
    mut overlapped: *mut OVERLAPPED,
) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    WINE_FIXME!("(%p/%p, %ld, %p, %ld, %p, %ld, %p, %p): stub\n", iface, This, io_control_code, in_buffer, in_buffer_size, out_buffer, out_buffer_size, bytes_returned, overlapped);
    return S_OK;
}

unsafe extern "system" fn synth_port_SetNumChannelGroups(
    mut iface: *mut IDirectMusicPort,
    mut channel_groups: DWORD,
) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    WINE_FIXME!("(%p, %ld): semi-stub\n", iface, channel_groups);
    (*This).nrofgroups = channel_groups as ::core::ffi::c_int;
    return S_OK;
}

unsafe extern "system" fn synth_port_GetNumChannelGroups(iface: *mut IDirectMusicPort, channel_groups: *mut DWORD) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    *channel_groups = (*This).nrofgroups as DWORD;

    return S_OK;
}

unsafe extern "system" fn synth_port_Activate(iface: *mut IDirectMusicPort, active: BOOL) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    let mut hr: HRESULT;

    if (*This).active == active {
        return S_FALSE;
    }

    if active != 0 {
        if (*This).dsound.is_null()
            && {
                hr = IDirectMusicPort_SetDirectSound(
                    iface,
                    (*(*This).parent).dsound,
                    core::ptr::null_mut(),
                );
                hr < 0
            }
        {
            return hr;
        }
        hr = IDirectMusicSynthSink_SetDirectSound(
            (*This).synth_sink,
            (*This).dsound,
            (*This).dsbuffer,
        );
        if hr < 0 {
            return hr;
        }

        hr = IDirectMusicSynth_Activate((*This).synth, active);
        if hr < 0 {
            return hr;
        }
        (*This).active = (TRUE as i32);
    } else {
        hr = IDirectMusicSynth_Activate((*This).synth, (FALSE) as BOOL);
        if hr < 0 {
            return hr;
        }
        (*This).active = (FALSE as i32);

        hr = IDirectMusicSynthSink_SetDirectSound(
            (*This).synth_sink,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if hr < 0 {
            return hr;
        }
        hr = IDirectMusicPort_SetDirectSound(iface, core::ptr::null_mut(), core::ptr::null_mut());
    }

    return hr;
}

unsafe extern "system" fn synth_port_SetChannelPriority(iface: *mut IDirectMusicPort, channel_group: DWORD, channel: DWORD, priority: DWORD) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    FIXME!("(%p/%p, %ld, %ld, %ld): semi-stub\n", iface, This, channel_group, channel, priority);

    if channel > 16 {
        WARN!("isn't there supposed to be 16 channels (no. %ld requested)?! (faking as it is ok)\n", channel);
        /*return E_INVALIDARG;*/
    }

    return S_OK;
}

unsafe extern "system" fn synth_port_GetChannelPriority(
    iface: *mut IDirectMusicPort,
    channel_group: DWORD,
    channel: DWORD,
    priority: *mut DWORD,
) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    // Diverges from the C on purpose: synth_port is calloc'd with ONE channel group
    // (`group[1]`, port.c's synth_port_create) of 16 channels, and the C indexes
    // `group[channel_group - 1].channel[channel]` unchecked -- out-of-bounds reads for any
    // group but 1 (group 0 wraps) or channel >= 16. Indexing panics there, which inside a COM
    // method aborts the caller's process; answer E_INVALIDARG instead.
    let Some(ch) = (*This)
        .group
        .get(channel_group.wrapping_sub(1) as usize)
        .and_then(|g| g.channel.get(channel as usize))
    else {
        return E_INVALIDARG;
    };
    *priority = ch.priority;

    return S_OK;
}
unsafe extern "system" fn synth_port_SetDirectSound(iface: *mut IDirectMusicPort, dsound: *mut IDirectSound, dsbuffer: *mut IDirectSoundBuffer) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);

    if (*This).active != 0 {
        return DMUS_E_DSOUND_ALREADY_SET;
    }

    if !(*This).dsound.is_null() {
        if (*This).dsound != (*(*This).parent).dsound {
            ERR!("Not the same dsound in the port (%p) and parent dmusic (%p), expect trouble!\n",
                    (*This).dsound, (*(*This).parent).dsound);
        }
        if IDirectSound_Release((*(*This).parent).dsound) == 0 {
            (*(*This).parent).dsound = core::ptr::null_mut();
        }
    }
    if !(*This).dsbuffer.is_null() {
        IDirectSoundBuffer_Release((*This).dsbuffer);
    }

    (*This).dsound = dsound;
    (*This).dsbuffer = dsbuffer;

    if !(*This).dsound.is_null() {
        IDirectSound_AddRef((*This).dsound);
    }
    if !(*This).dsbuffer.is_null() {
        IDirectSoundBuffer_AddRef((*This).dsbuffer);
    }

    return S_OK;
}

unsafe extern "system" fn synth_port_GetFormat(iface: *mut IDirectMusicPort, format: *mut WAVEFORMATEX, fmtsize: *mut DWORD, bufsize: *mut DWORD) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPort(iface);
    let mut hr: HRESULT;

    hr = IDirectMusicSynth_GetFormat((*This).synth, format, fmtsize);
    if hr < 0 {
        return hr;
    }

    if !bufsize.is_null() {
        hr = IDirectMusicSynthSink_GetDesiredBufferSize((*This).synth_sink, bufsize);
    }

    return hr;
}
unsafe extern "system" fn synth_port_download_QueryInterface(iface: *mut IDirectMusicPortDownload, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);

    return IDirectMusicPort_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface), riid, ret_iface);
}

unsafe extern "system" fn synth_port_download_AddRef(iface: *mut IDirectMusicPortDownload) -> ULONG {
    let mut This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    TRACE!("(%p)\n", iface);
    return IDirectMusicPort_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}
unsafe extern "system" fn synth_port_download_Release(mut iface: *mut IDirectMusicPortDownload) -> ULONG {
    let mut This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    WINE_TRACE!("(%p)\n", iface);
    return IDirectMusicPort_Release(&raw mut (*This).IDirectMusicPort_iface);
}

unsafe extern "system" fn synth_port_download_GetBuffer(iface: *mut IDirectMusicPortDownload, id: DWORD, download: *mut *mut IDirectMusicDownload) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    let mut entry: *mut download_entry = core::ptr::null_mut();

    if download.is_null() { return E_POINTER; }
    if id >= (*This).next_dlid { return DMUS_E_INVALID_DOWNLOADID; }

    entry = ((*This).downloads.next as *mut u8)
        .offset(-(core::mem::offset_of!(download_entry, entry) as isize)) as *mut download_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).downloads) {
        if (*entry).id == id {
            *download = (*entry).download;
            IDirectMusicDownload_AddRef((*entry).download);
            return S_OK;
        }
        entry = ((*entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(download_entry, entry) as isize)) as *mut download_entry;
    }

    return DMUS_E_NOT_DOWNLOADED_TO_PORT;
}

unsafe extern "system" fn synth_port_download_AllocateBuffer(
    iface: *mut IDirectMusicPortDownload,
    size: DWORD,
    download: *mut *mut IDirectMusicDownload,
) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    TRACE!("(%p/%p, %lu, %p)\n", iface, This, size, download);

    if download.is_null() {
        return E_POINTER;
    }
    if size == 0 {
        return E_INVALIDARG;
    }

    return download_create(size, download);
}

unsafe extern "system" fn synth_port_download_GetDLId(iface: *mut IDirectMusicPortDownload, first: *mut DWORD, count: DWORD) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);

    if first.is_null() { return E_POINTER; }
    if count == 0 { return E_INVALIDARG; }

    *first = (*This).next_dlid;
    (*This).next_dlid = (*This).next_dlid.wrapping_add(count);

    return S_OK;
}

unsafe extern "system" fn synth_port_download_GetAppend(iface: *mut IDirectMusicPortDownload, append: *mut DWORD) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    return S_OK;
}

unsafe extern "system" fn synth_port_download_Download(iface: *mut IDirectMusicPortDownload, download: *mut IDirectMusicDownload) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    let mut entry: *mut download_entry = core::ptr::null_mut();
    let mut info: *mut DMUS_DOWNLOADINFO = core::ptr::null_mut();
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut can_free: BOOL = 0;
    let mut size: DWORD = 0;
    let mut hr: HRESULT = 0;

    TRACE!("(%p/%p)->(%p)\n", iface, This, download);

    if download.is_null() {
        return E_POINTER;
    }

    entry = ((*This).downloads.next as *mut u8)
        .offset(-(core::mem::offset_of!(download_entry, entry) as isize)) as *mut download_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).downloads) {
        if (*entry).download == download {
            return DMUS_E_ALREADY_DOWNLOADED;
        }
        entry = ((*entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(download_entry, entry) as isize)) as *mut download_entry;
    }

    entry = malloc(core::mem::size_of::<download_entry>() as usize) as *mut download_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = IDirectMusicDownload_GetBuffer(
        download,
        core::ptr::addr_of_mut!(info) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(size),
    );
    if hr >= 0 && {
        hr = IDirectMusicSynth_Download(
            (*This).synth,
            core::ptr::addr_of_mut!(handle),
            info as LPVOID,
            core::ptr::addr_of_mut!(can_free),
        );
        hr >= 0
    } {
        (*entry).download = download;
        IDirectMusicDownload_AddRef(download);
        (*entry).id = (*info).dwDLId;
        (*entry).handle = handle;
        list_add_tail(
            core::ptr::addr_of_mut!((*This).downloads),
            core::ptr::addr_of_mut!((*entry).entry),
        );
    }

    if hr < 0 {
        free(entry as *mut core::ffi::c_void);
    }
    return hr;
}

unsafe extern "system" fn synth_port_download_Unload(iface: *mut IDirectMusicPortDownload, download: *mut IDirectMusicDownload) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicPortDownload(iface);
    let mut entry: *mut download_entry = core::ptr::null_mut();
    let mut handle: HANDLE = core::ptr::null_mut();

    if download.is_null() {
        return E_POINTER;
    }

    entry = ((*This).downloads.next as *mut u8).offset(-(core::mem::offset_of!(download_entry, entry) as isize)) as *mut download_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).downloads) {
        if (*entry).download == download {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            IDirectMusicDownload_Release((*entry).download);
            handle = (*entry).handle;
            free(entry as *mut core::ffi::c_void);
            break;
        } else {
            entry = ((*entry).entry.next as *mut u8).offset(-(core::mem::offset_of!(download_entry, entry) as isize)) as *mut download_entry;
        }
    }

    if handle.is_null() {
        return S_OK;
    }
    return IDirectMusicSynth_Unload((*This).synth, handle, None, core::ptr::null_mut());
}

unsafe extern "system" fn synth_port_thru_QueryInterface(iface: *mut IDirectMusicThru, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut synth_port = synth_from_IDirectMusicThru(iface);

    return IDirectMusicPort_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface), riid, ret_iface);
}
unsafe extern "system" fn synth_port_thru_AddRef(iface: *mut IDirectMusicThru) -> ULONG {
    let This: *mut synth_port = synth_from_IDirectMusicThru(iface);

    return IDirectMusicPort_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}

unsafe extern "system" fn synth_port_thru_Release(iface: *mut IDirectMusicThru) -> ULONG {
    let This: *mut synth_port = synth_from_IDirectMusicThru(iface);

    TRACE!("(%p)\n", iface);

    return IDirectMusicPort_Release(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}

unsafe extern "system" fn synth_port_thru_ThruChannel(
    iface: *mut IDirectMusicThru,
    source_channel_group: DWORD,
    source_channel: DWORD,
    destination_channel_group: DWORD,
    destination_channel: DWORD,
    destination_port: *mut IDirectMusicPort,
) -> HRESULT {
    let This: *mut synth_port = synth_from_IDirectMusicThru(iface);
    FIXME!(
        "(%p/%p, %ld, %ld, %ld, %ld, %p): stub\n",
        iface,
        This,
        source_channel_group,
        source_channel,
        destination_channel_group,
        destination_channel,
        destination_port
    );
    return S_OK;
}

unsafe extern "system" fn IKsControlImpl_QueryInterface(
    iface: *mut IKsControl,
    riid: *const IID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut synth_port = synth_from_IKsControl(iface);

    return IDirectMusicPort_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface), riid, ret_iface);
}

unsafe extern "system" fn IKsControlImpl_AddRef(iface: *mut IKsControl) -> ULONG {
    let This: *mut synth_port = synth_from_IKsControl(iface);

    return IDirectMusicPort_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}

unsafe extern "system" fn IKsControlImpl_Release(iface: *mut IKsControl) -> ULONG {
    let mut This: *mut synth_port = synth_from_IKsControl(iface);

    return IDirectMusicPort_Release(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}

unsafe extern "system" fn IKsControlImpl_KsProperty(iface: *mut IKsControl, prop: *mut KSPROPERTY, prop_len: ULONG, data: *mut core::ffi::c_void, data_len: ULONG, ret_len: *mut ULONG) -> HRESULT {
    if (*prop).__bindgen_anon_1.__bindgen_anon_1.Flags != KSPROPERTY_TYPE_GET {
        return S_FALSE;
    }

    if (data_len as usize) < core::mem::size_of::<DWORD>() {
        return E_NOT_SUFFICIENT_BUFFER;
    }

    *(data as *mut DWORD) = FALSE;
    *ret_len = core::mem::size_of::<DWORD>() as ULONG;

    return S_OK;
}
unsafe extern "system" fn IKsControlImpl_KsMethod(
    iface: *mut IKsControl,
    method: *mut KSMETHOD,
    method_len: ULONG,
    data: *mut core::ffi::c_void,
    data_len: ULONG,
    ret_len: *mut ULONG,
) -> HRESULT {
    // FIXME("(%p, %p, %lu, %p, %lu, %p): stub\n", iface, method, method_len, data, data_len, ret_len);
    E_NOTIMPL
}
unsafe extern "system" fn IKsControlImpl_KsEvent(
    iface: *mut IKsControl,
    event: *mut KSEVENT,
    event_len: ULONG,
    data: *mut core::ffi::c_void,
    data_len: ULONG,
    ret_len: *mut ULONG,
) -> HRESULT {
    // FIXME("(%p, %p, %lu, %p, %lu, %p): stub\n", iface, event, event_len, data, data_len, ret_len);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn synth_port_create(parent: *mut IDirectMusic8Impl, port_params: *mut DMUS_PORTPARAMS, port_caps: *mut DMUS_PORTCAPS, port: *mut *mut IDirectMusicPort) -> HRESULT {
    let mut obj: *mut synth_port = core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;
    let mut i: i32;

    *port = core::ptr::null_mut();

    obj = calloc(1, (core::mem::size_of::<synth_port>()) as _) as *mut synth_port;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }

    (*obj).IDirectMusicPort_iface.lpVtbl = core::ptr::addr_of!(synth_port_vtbl) as *const IDirectMusicPortVtbl;
    (*obj).IDirectMusicPortDownload_iface.lpVtbl = core::ptr::addr_of!(synth_port_download_vtbl) as *const IDirectMusicPortDownloadVtbl;
    (*obj).IDirectMusicThru_iface.lpVtbl = core::ptr::addr_of!(synth_port_thru_vtbl) as *const IDirectMusicThruVtbl;
    (*obj).IKsControl_iface.lpVtbl = core::ptr::addr_of!(ikscontrol_vtbl) as *const IKsControlVtbl;
    (*obj).ref_ = 1;
    (*obj).parent = parent;
    (*obj).active = (FALSE as i32);
    (*obj).params = *port_params;
    list_init(core::ptr::addr_of_mut!((*obj).downloads));

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_DirectMusicSynth),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IDirectMusicSynth),
        core::ptr::addr_of_mut!((*obj).synth) as *mut LPVOID,
    );

    if (hr >= 0) {
        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_DirectMusicSynthSink),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IDirectMusicSynthSink),
            core::ptr::addr_of_mut!((*obj).synth_sink) as *mut LPVOID,
        );
    }

    if (hr >= 0) {
        hr = IDirectMusicSynth_SetSynthSink((*obj).synth, (*obj).synth_sink);
    }

    if (hr >= 0) {
        hr = IDirectMusicSynth_SetMasterClock((*obj).synth, (*(*obj).parent).master_clock);
    }

    if (hr >= 0) {
        hr = IDirectMusicSynthSink_SetMasterClock((*obj).synth_sink, (*(*obj).parent).master_clock);
    }

    if (hr >= 0) {
        hr = IDirectMusicSynth_Open((*obj).synth, port_params);
    }

    if false {
        if ((*port_params).dwValidParams & DMUS_PORTPARAMS_CHANNELGROUPS) != 0 {
            (*obj).nrofgroups = (*port_params).dwChannelGroups as i32;
            /* Setting default priorities */
            i = 0;
            while i < (*obj).nrofgroups {
                (*obj).group[i as usize].channel[0 as usize].priority = DAUD_CHAN1_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[1 as usize].priority = DAUD_CHAN2_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[2 as usize].priority = DAUD_CHAN3_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[3 as usize].priority = DAUD_CHAN4_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[4 as usize].priority = DAUD_CHAN5_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[5 as usize].priority = DAUD_CHAN6_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[6 as usize].priority = DAUD_CHAN7_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[7 as usize].priority = DAUD_CHAN8_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[8 as usize].priority = DAUD_CHAN9_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[9 as usize].priority = DAUD_CHAN10_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[10 as usize].priority = DAUD_CHAN11_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[11 as usize].priority = DAUD_CHAN12_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[12 as usize].priority = DAUD_CHAN13_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[13 as usize].priority = DAUD_CHAN14_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[14 as usize].priority = DAUD_CHAN15_DEF_VOICE_PRIORITY;
                (*obj).group[i as usize].channel[15 as usize].priority = DAUD_CHAN16_DEF_VOICE_PRIORITY;
                i += 1;
            }
        }
    }

    if (hr >= 0) {
        *port = core::ptr::addr_of_mut!((*obj).IDirectMusicPort_iface);
        return S_OK;
    }

    if !(*obj).synth.is_null() {
        IDirectMusicSynth_Release((*obj).synth);
    }
    if !(*obj).synth_sink.is_null() {
        IDirectMusicSynthSink_Release((*obj).synth_sink);
    }
    free(obj as *mut core::ffi::c_void);

    return hr;
}

unsafe extern "C" fn impl_from_IDirectMusicPort(iface: *mut IDirectMusicPort) -> *mut midi_port {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(midi_port, IDirectMusicPort_iface)) as *mut midi_port;
}

unsafe extern "system" fn midi_IDirectMusicPort_QueryInterface(iface: *mut IDirectMusicPort, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut midi_port = impl_from_IDirectMusicPort(iface);

    TRACE!("(%p, %s, %p)\n", iface, debugstr_dmguid(riid as *const GUID), ret_iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicPort)) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicThru)) != 0 {
        *ret_iface = core::ptr::addr_of_mut!((*This).IDirectMusicThru_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("no interface for %s\n", debugstr_dmguid(riid as *const GUID));
        *ret_iface = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ret_iface as *mut IUnknown);

    return S_OK;
}

unsafe extern "system" fn midi_IDirectMusicPort_AddRef(iface: *mut IDirectMusicPort) -> ULONG {
    let mut This: *mut midi_port = impl_from_IDirectMusicPort(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        &raw mut (*This).ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref = %lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn midi_IDirectMusicPort_Release(iface: *mut IDirectMusicPort) -> ULONG {
    let This: *mut midi_port = impl_from_IDirectMusicPort(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("(%p) ref = %lu\n", iface, ref_0);

    if ref_0 == 0 {
        // Diverges from the C. CreatePort records every port in the parent's `ports` array, and
        // IDirectMusic8::Activate / SetDirectSound walk it; synth_port_Release leaves that array
        // (dmusic_remove_port), but the C midi port never did, so Activate after releasing a
        // MIDI port called through freed memory.
        if !(*midi_port_parent(This)).is_null() {
            dmusic_remove_port(*midi_port_parent(This), iface);
        }
        if !(*This).clock.is_null() {
            IReferenceClock_Release((*This).clock);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn midi_IDirectMusicPort_PlayBuffer(
    iface: *mut IDirectMusicPort,
    buffer: *mut IDirectMusicBuffer,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_SetReadNotificationHandle(
    iface: *mut IDirectMusicPort,
    event: HANDLE,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, event);
    S_OK
}
unsafe extern "system" fn midi_IDirectMusicPort_Read(
    iface: *mut IDirectMusicPort,
    buffer: *mut IDirectMusicBuffer,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_DownloadInstrument(
    iface: *mut IDirectMusicPort,
    instrument: *mut IDirectMusicInstrument,
    downloaded: *mut *mut IDirectMusicDownloadedInstrument,
    ranges: *mut DMUS_NOTERANGE,
    num_ranges: DWORD,
) -> HRESULT {
    // FIXME("(%p, %p, %p, %p, %lu) stub!\n", iface, instrument, downloaded, ranges, num_ranges);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_UnloadInstrument(
    iface: *mut IDirectMusicPort,
    downloaded: *mut IDirectMusicDownloadedInstrument,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, downloaded);
    E_NOTIMPL
}

unsafe extern "system" fn midi_IDirectMusicPort_GetLatencyClock(iface: *mut IDirectMusicPort, clock: *mut *mut IReferenceClock) -> HRESULT {
    let This: *mut midi_port = impl_from_IDirectMusicPort(iface);

    if clock.is_null() {
        return E_POINTER;
    }

    *clock = (*This).clock;
    IReferenceClock_AddRef(*clock);

    return S_OK;
}
unsafe extern "system" fn midi_IDirectMusicPort_GetRunningStats(
    iface: *mut IDirectMusicPort,
    stats: *mut DMUS_SYNTHSTATS,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, stats);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_Compact(
    iface: *mut IDirectMusicPort,
) -> HRESULT {
    // FIXME("(%p) stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_GetCaps(
    iface: *mut IDirectMusicPort,
    caps: *mut DMUS_PORTCAPS,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, caps);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_DeviceIoControl(
    iface: *mut IDirectMusicPort,
    io_control_code: DWORD,
    r#in: *mut core::ffi::c_void,
    size_in: DWORD,
    out: *mut core::ffi::c_void,
    size_out: DWORD,
    ret_len: *mut DWORD,
    overlapped: *mut OVERLAPPED,
) -> HRESULT {
    // FIXME("(%p, %lu, %p, %lu, %p, %lu, %p, %p) stub!\n", iface, io_control_code, in, size_in, out , size_out, ret_len, overlapped);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_SetNumChannelGroups(
    iface: *mut IDirectMusicPort,
    cgroups: DWORD,
) -> HRESULT {
    // FIXME("(%p, %lu) stub!\n", iface, cgroups);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_GetNumChannelGroups(
    iface: *mut IDirectMusicPort,
    cgroups: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, cgroups);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_Activate(
    iface: *mut IDirectMusicPort,
    active: BOOL,
) -> HRESULT {
    // FIXME("(%p, %u) stub!\n", iface, active);
    S_OK
}
unsafe extern "system" fn midi_IDirectMusicPort_SetChannelPriority(
    iface: *mut IDirectMusicPort,
    channel_group: DWORD,
    channel: DWORD,
    priority: DWORD,
) -> HRESULT {
    // FIXME("(%p, %lu, %lu, %lu) stub!\n", iface, channel_group, channel, priority);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_GetChannelPriority(
    iface: *mut IDirectMusicPort,
    channel_group: DWORD,
    channel: DWORD,
    priority: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p, %lu, %lu, %p) stub!\n", iface, channel_group, channel, priority);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_SetDirectSound(
    iface: *mut IDirectMusicPort,
    dsound: *mut IDirectSound,
    dsbuffer: *mut IDirectSoundBuffer,
) -> HRESULT {
    // FIXME("(%p, %p, %p) stub!\n", iface, dsound, dsbuffer);
    E_NOTIMPL
}
unsafe extern "system" fn midi_IDirectMusicPort_GetFormat(
    iface: *mut IDirectMusicPort,
    format: *mut WAVEFORMATEX,
    format_size: *mut DWORD,
    buffer_size: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p, %p, %p, %p) stub!\n", iface, format, format_size, buffer_size);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IDirectMusicThru(iface: *mut IDirectMusicThru) -> *mut midi_port {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(midi_port, IDirectMusicThru_iface)) as *mut midi_port;
}

unsafe extern "system" fn midi_IDirectMusicThru_QueryInterface(iface: *mut IDirectMusicThru, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut midi_port = impl_from_IDirectMusicThru(iface);

    return IDirectMusicPort_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface), riid, ret_iface);
}

unsafe extern "system" fn midi_IDirectMusicThru_AddRef(iface: *mut IDirectMusicThru) -> ULONG {
    let mut This: *mut midi_port = impl_from_IDirectMusicThru(iface);

    return IDirectMusicPort_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}

unsafe extern "system" fn midi_IDirectMusicThru_Release(iface: *mut IDirectMusicThru) -> ULONG {
    let mut This: *mut midi_port = impl_from_IDirectMusicThru(iface);

    return IDirectMusicPort_Release(core::ptr::addr_of_mut!((*This).IDirectMusicPort_iface));
}
unsafe extern "system" fn midi_IDirectMusicThru_ThruChannel(
    iface: *mut IDirectMusicThru,
    src_group: DWORD,
    src_channel: DWORD,
    dest_group: DWORD,
    dest_channel: DWORD,
    dest_port: *mut IDirectMusicPort,
) -> HRESULT {
    // FIXME("(%p, %lu, %lu, %lu, %lu, %p) stub!\n", iface, src_group, src_channel, dest_group, dest_channel, dest_port);
    S_OK
}

/// Detaches a MIDI port from its dying IDirectMusic8, which then frees the `ports` array the
/// port would otherwise remove itself from (see midi_IDirectMusicPort_Release). Other ports are
/// left alone: the synth port keeps the C's unguarded parent.
pub unsafe fn midi_port_orphan(port: *mut IDirectMusicPort) {
    if !port.is_null() && core::ptr::eq((*port).lpVtbl, &raw const midi_port_vtbl) {
        *midi_port_parent(impl_from_IDirectMusicPort(port)) = core::ptr::null_mut();
    }
}

unsafe extern "C" fn midi_port_create( // nolint: sizeof-vs-c (allocates midi_port_owned: the C-shaped midi_port followed by the Rust-only parent back-pointer)
    parent: *mut IDirectMusic8Impl,
    params: *mut DMUS_PORTPARAMS,
    caps: *mut DMUS_PORTCAPS,
    port: *mut *mut IDirectMusicPort,
) -> HRESULT {
    let mut obj: *mut midi_port = core::ptr::null_mut();
    let mut hr: HRESULT;

    obj = calloc((1 as usize) as _, (core::mem::size_of::<midi_port_owned>()) as _) as *mut midi_port;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }

    (*obj).IDirectMusicPort_iface.lpVtbl = &raw const midi_port_vtbl as *const IDirectMusicPortVtbl;
    (*obj).IDirectMusicThru_iface.lpVtbl = &raw const midi_thru_vtbl as *const IDirectMusicThruVtbl;
    (*obj).ref_ = 1 as LONG;
    *midi_port_parent(obj) = parent;

    hr = DMUSIC_CreateReferenceClockImpl(
        &raw const IID_IReferenceClock,
        &raw mut (*obj).clock as *mut LPVOID,
        core::ptr::null_mut::<IUnknown>(),
    );
    if hr != S_OK {
        free(obj as *mut core::ffi::c_void);
        return hr;
    }

    *port = &raw mut (*obj).IDirectMusicPort_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn midi_out_port_create(parent: *mut IDirectMusic8Impl, params: *mut DMUS_PORTPARAMS, caps: *mut DMUS_PORTCAPS, port: *mut *mut IDirectMusicPort) -> HRESULT {
    // TRACE("(%p, %p, %p, %p)\n", parent, params, caps, port);
    midi_port_create(parent, params, caps, port)
}

#[no_mangle]
pub unsafe extern "C" fn midi_in_port_create(parent: *mut IDirectMusic8Impl, params: *mut DMUS_PORTPARAMS, caps: *mut DMUS_PORTCAPS, port: *mut *mut IDirectMusicPort) -> HRESULT {
    // TRACE("(%p, %p, %p, %p)\n", parent, params, caps, port);
    midi_port_create(parent, params, caps, port)
}

// COM vtable tables — generated from port.c by vtbl_gen.py
/// port.c:385 `static const IDirectMusicPortVtbl synth_port_vtbl`  (slot order: rust:types_amd64.rs)
pub static synth_port_vtbl: IDirectMusicPortVtbl = IDirectMusicPortVtbl {
    QueryInterface: Some(synth_port_QueryInterface),
    AddRef: Some(synth_port_AddRef),
    Release: Some(synth_port_Release),
    PlayBuffer: Some(synth_port_PlayBuffer),
    SetReadNotificationHandle: Some(synth_port_SetReadNotificationHandle),
    Read: Some(synth_port_Read),
    DownloadInstrument: Some(synth_port_DownloadInstrument),
    UnloadInstrument: Some(synth_port_UnloadInstrument),
    GetLatencyClock: Some(synth_port_GetLatencyClock),
    GetRunningStats: Some(synth_port_GetRunningStats),
    Compact: Some(synth_port_Compact),
    GetCaps: Some(synth_port_GetCaps),
    DeviceIoControl: Some(synth_port_DeviceIoControl),
    SetNumChannelGroups: Some(synth_port_SetNumChannelGroups),
    GetNumChannelGroups: Some(synth_port_GetNumChannelGroups),
    Activate: Some(synth_port_Activate),
    SetChannelPriority: Some(synth_port_SetChannelPriority),
    GetChannelPriority: Some(synth_port_GetChannelPriority),
    SetDirectSound: Some(synth_port_SetDirectSound),
    GetFormat: Some(synth_port_GetFormat),
};

/// port.c:556 `static const IDirectMusicPortDownloadVtbl synth_port_download_vtbl`  (slot order: rust:types_amd64.rs)
pub static synth_port_download_vtbl: IDirectMusicPortDownloadVtbl = IDirectMusicPortDownloadVtbl {
    QueryInterface: Some(synth_port_download_QueryInterface),
    AddRef: Some(synth_port_download_AddRef),
    Release: Some(synth_port_download_Release),
    GetBuffer: Some(synth_port_download_GetBuffer),
    AllocateBuffer: Some(synth_port_download_AllocateBuffer),
    GetDLId: Some(synth_port_download_GetDLId),
    GetAppend: Some(synth_port_download_GetAppend),
    Download: Some(synth_port_download_Download),
    Unload: Some(synth_port_download_Unload),
};

/// port.c:608 `static const IDirectMusicThruVtbl synth_port_thru_vtbl`  (slot order: rust:types_amd64.rs)
pub static synth_port_thru_vtbl: IDirectMusicThruVtbl = IDirectMusicThruVtbl {
    QueryInterface: Some(synth_port_thru_QueryInterface),
    AddRef: Some(synth_port_thru_AddRef),
    Release: Some(synth_port_thru_Release),
    ThruChannel: Some(synth_port_thru_ThruChannel),
};

/// port.c:677 `static const IKsControlVtbl ikscontrol_vtbl`  (slot order: rust:types_amd64.rs)
pub static ikscontrol_vtbl: IKsControlVtbl = IKsControlVtbl {
    QueryInterface: Some(IKsControlImpl_QueryInterface),
    AddRef: Some(IKsControlImpl_AddRef),
    Release: Some(IKsControlImpl_Release),
    KsProperty: Some(IKsControlImpl_KsProperty),
    KsMethod: Some(IKsControlImpl_KsMethod),
    KsEvent: Some(IKsControlImpl_KsEvent),
};

/// port.c:974 `static const IDirectMusicPortVtbl midi_port_vtbl`  (slot order: rust:types_amd64.rs)
pub static midi_port_vtbl: IDirectMusicPortVtbl = IDirectMusicPortVtbl {
    QueryInterface: Some(midi_IDirectMusicPort_QueryInterface),
    AddRef: Some(midi_IDirectMusicPort_AddRef),
    Release: Some(midi_IDirectMusicPort_Release),
    PlayBuffer: Some(midi_IDirectMusicPort_PlayBuffer),
    SetReadNotificationHandle: Some(midi_IDirectMusicPort_SetReadNotificationHandle),
    Read: Some(midi_IDirectMusicPort_Read),
    DownloadInstrument: Some(midi_IDirectMusicPort_DownloadInstrument),
    UnloadInstrument: Some(midi_IDirectMusicPort_UnloadInstrument),
    GetLatencyClock: Some(midi_IDirectMusicPort_GetLatencyClock),
    GetRunningStats: Some(midi_IDirectMusicPort_GetRunningStats),
    Compact: Some(midi_IDirectMusicPort_Compact),
    GetCaps: Some(midi_IDirectMusicPort_GetCaps),
    DeviceIoControl: Some(midi_IDirectMusicPort_DeviceIoControl),
    SetNumChannelGroups: Some(midi_IDirectMusicPort_SetNumChannelGroups),
    GetNumChannelGroups: Some(midi_IDirectMusicPort_GetNumChannelGroups),
    Activate: Some(midi_IDirectMusicPort_Activate),
    SetChannelPriority: Some(midi_IDirectMusicPort_SetChannelPriority),
    GetChannelPriority: Some(midi_IDirectMusicPort_GetChannelPriority),
    SetDirectSound: Some(midi_IDirectMusicPort_SetDirectSound),
    GetFormat: Some(midi_IDirectMusicPort_GetFormat),
};

/// port.c:1033 `static const IDirectMusicThruVtbl midi_thru_vtbl`  (slot order: rust:types_amd64.rs)
pub static midi_thru_vtbl: IDirectMusicThruVtbl = IDirectMusicThruVtbl {
    QueryInterface: Some(midi_IDirectMusicThru_QueryInterface),
    AddRef: Some(midi_IDirectMusicThru_AddRef),
    Release: Some(midi_IDirectMusicThru_Release),
    ThruChannel: Some(midi_IDirectMusicThru_ThruChannel),
};
