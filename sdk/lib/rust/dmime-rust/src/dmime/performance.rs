use crate::dmime::audiopath::create_dmaudiopath;
use crate::dmime::graph::graph;
use crate::dmime::audiopath::path_config_get_audio_path_params;
use crate::dmime::audiopath::set_audiopath_dsound_buffer;
use crate::dmime::audiopath::set_audiopath_perf_pointer;
use crate::dmime::audiopath::set_audiopath_primary_dsound_buffer;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_13C112B23626: [u16; 19] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0064, 0x006D, 0x0069, 0x006D, 0x0065,
    0x005F, 0x006D, 0x0065, 0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug-channel macro, no declaration emitted here.

pub const DMUS_PMSGT_INTERNAL_FIRST: i32 = 0x10;
pub const DMUS_PMSGT_INTERNAL_SEGMENT_END: i32 = DMUS_PMSGT_INTERNAL_FIRST;
pub const DMUS_PMSGT_INTERNAL_SEGMENT_TICK: i32 = DMUS_PMSGT_INTERNAL_FIRST + 1;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct channel {
    pub midi_group: DWORD,
    pub midi_channel: DWORD,
    pub port: *mut IDirectMusicPort,
}


#[repr(C)]
pub struct performance {
    pub IDirectMusicPerformance8_iface: IDirectMusicPerformance8,
    pub IDirectMusicGraph_iface: IDirectMusicGraph,
    pub IDirectMusicTool_iface: IDirectMusicTool,
    pub ref_: LONG,
    pub dmusic: *mut IDirectMusic,
    pub dsound: *mut IDirectSound,
    pub pToolGraph: *mut IDirectMusicGraph,
    pub fAutoDownload: BOOL,
    pub cMasterGrooveLevel: i8,
    pub fMasterTempo: f32,
    pub lMasterVolume: i32,
    /// performance channels
    pub channel_blocks: wine_rb_tree,

    pub audio_paths_enabled: BOOL,
    pub pDefaultPath: *mut IDirectMusicAudioPath,
    pub latency_offset: REFERENCE_TIME,
    pub dwBumperLength: DWORD,
    pub dwPrepareTime: DWORD,

    pub message_thread: HANDLE,
    pub safe: CRITICAL_SECTION,
    pub cond: CONDITION_VARIABLE,

    pub master_clock: *mut IReferenceClock,
    pub init_time: REFERENCE_TIME,
    pub messages: list,

    pub notifications: list,
    pub notification_timeout: REFERENCE_TIME,
    pub notification_event: HANDLE,
    pub notification_performance: BOOL,
    pub notification_segment: BOOL,

    pub primary_segment: *mut IDirectMusicSegment,
    pub control_segment: *mut IDirectMusicSegment,
}

#[repr(C)]
pub struct message {
    pub entry: list,
    pub msg: DMUS_PMSG,
}

#[repr(C)]
pub struct state_entry {
    pub entry: list,
    pub state: *mut IDirectMusicSegmentState,
}

// static const IDirectMusicPerformance8Vtbl performance_vtbl  -- skipped (generated vtbl)
// static const IDirectMusicGraphVtbl performance_graph_vtbl  -- skipped (generated vtbl)
// static const IDirectMusicToolVtbl performance_tool_vtbl    -- skipped (generated vtbl)

unsafe extern "C" fn message_from_DMUS_PMSG(msg: *mut DMUS_PMSG) -> *mut message {
    return if !msg.is_null() {
        CONTAINING_RECORD!(msg, message, msg)
    } else {
        core::ptr::null_mut()
    };
}

unsafe extern "C" fn performance_get_message(This: *mut performance, timeout: *mut DWORD) -> *mut message {
    static delivery_flags: DWORD = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_TOOL_QUEUE | DMUS_PMSGF_TOOL_ATTIME;
    let performance: *mut IDirectMusicPerformance =
        core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface) as *mut IDirectMusicPerformance;
    let mut latency: REFERENCE_TIME = 0;
    let mut offset: REFERENCE_TIME = 0;
    let mut message: *mut message = core::ptr::null_mut::<message>();
    let mut ptr: *mut list = core::ptr::null_mut::<list>();

    ptr = list_head(core::ptr::addr_of_mut!((*This).messages));
    if ptr.is_null() {
        return core::ptr::null_mut::<message>();
    }
    message = (ptr as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;

    if IDirectMusicPerformance_GetLatencyTime(performance, core::ptr::addr_of_mut!(latency))
        < 0
    {
        return core::ptr::null_mut::<message>();
    }

    let mut go_check: bool = false;
    match (*message).msg.dwFlags & delivery_flags {
        DMUS_PMSGF_TOOL_QUEUE => {
            offset = (*This).dwBumperLength.wrapping_mul(10000 as DWORD) as REFERENCE_TIME;
            go_check = true;
        }
        DMUS_PMSGF_TOOL_ATTIME => {
            go_check = true;
        }
        _ => {
            WARN!(
                "No delivery flag found for message %p\n",
                core::ptr::addr_of_mut!((*message).msg)
            );
        }
    }
    if go_check {
        if (*message).msg.rtTime >= offset && (*message).msg.rtTime - offset >= latency {
            *timeout = (((*message).msg.rtTime - offset - latency) / 10000 as REFERENCE_TIME) as DWORD;
            return core::ptr::null_mut::<message>();
        }
    }

    return message;
}

unsafe extern "C" fn performance_process_message(
    This: *mut performance,
    msg: *mut DMUS_PMSG,
) -> HRESULT {
    let performance: *mut IDirectMusicPerformance =
        core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface) as *mut IDirectMusicPerformance;
    let mut tool: *mut IDirectMusicTool;
    let mut hr: HRESULT;

    tool = (*msg).pTool;
    if tool.is_null() {
        tool = core::ptr::addr_of_mut!((*This).IDirectMusicTool_iface);
    }

    hr = IDirectMusicTool_ProcessPMsg(tool, performance, msg);

    if hr == DMUS_S_FREE {
        hr = IDirectMusicPerformance_FreePMsg(performance, msg);
    }
    if hr < 0 {
        WARN!("Failed to process message, hr %#lx\n", hr);
    }
    return hr;
}

unsafe extern "C" fn performance_queue_message(This: *mut performance, message: *mut message) -> HRESULT {
    let delivery_flags: DWORD = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_TOOL_QUEUE | DMUS_PMSGF_TOOL_ATTIME;
    let mut prev: *mut message;
    let mut hr: HRESULT = 0;

    while ((*message).msg.dwFlags & delivery_flags) == DMUS_PMSGF_TOOL_IMMEDIATE {
        hr = performance_process_message(This, core::ptr::addr_of_mut!((*message).msg));
        if hr != DMUS_S_REQUEUE {
            return hr;
        }
    }

    prev = ((*This).messages.prev as *mut u8)
        .sub(core::mem::offset_of!(message, entry)) as *mut message;
    while core::ptr::addr_of_mut!((*prev).entry) != core::ptr::addr_of_mut!((*This).messages) {
        if core::ptr::addr_of_mut!((*prev).entry) == core::ptr::addr_of_mut!((*This).messages) {
            break;
        }
        if (*prev).msg.rtTime <= (*message).msg.rtTime {
            break;
        }
        prev = ((*prev).entry.prev as *mut u8)
            .sub(core::mem::offset_of!(message, entry)) as *mut message;
    }

    list_add_after(
        core::ptr::addr_of_mut!((*prev).entry),
        core::ptr::addr_of_mut!((*message).entry),
    );

    return S_OK;
}

unsafe extern "system" fn message_thread_proc(args: *mut core::ffi::c_void) -> DWORD {
    let This: *mut performance = args as *mut performance;
    let mut hr: HRESULT;

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_13C112B23626.as_ptr());

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    while !(*This).message_thread.is_null() {
        let mut timeout: DWORD = INFINITE;
        let mut message: *mut message;

        message = performance_get_message(This, core::ptr::addr_of_mut!(timeout));
        if message.is_null() {
            SleepConditionVariableCS(
                core::ptr::addr_of_mut!((*This).cond),
                core::ptr::addr_of_mut!((*This).safe),
                timeout,
            );
            continue;
        }

        list_remove(core::ptr::addr_of_mut!((*message).entry));
        list_init(core::ptr::addr_of_mut!((*message).entry));

        hr = performance_process_message(This, core::ptr::addr_of_mut!((*message).msg));
        if hr == DMUS_S_REQUEUE {
            performance_queue_message(This, message);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    return 0;
}

unsafe extern "C" fn performance_send_pmsg(
    This: *mut performance,
    music_time: MUSIC_TIME,
    flags: DWORD,
    type_0: DWORD,
    object: *mut IUnknown,
) -> HRESULT {
    let performance: *mut IDirectMusicPerformance8 = core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface);
    let graph: *mut IDirectMusicGraph = core::ptr::addr_of_mut!((*This).IDirectMusicGraph_iface);
    let mut msg: *mut DMUS_PMSG = core::ptr::null_mut();
    let mut hr: HRESULT;

    if {
        hr = IDirectMusicPerformance8_AllocPMsg(performance, core::mem::size_of::<DMUS_PMSG>() as ULONG, core::ptr::addr_of_mut!(msg));
        hr
    } < 0
    {
        return hr;
    }

    (*msg).mtTime = music_time;
    (*msg).dwFlags = DMUS_PMSGF_MUSICTIME | flags;
    (*msg).dwType = type_0;
    (*msg).punkUser = object;
    if !(*msg).punkUser.is_null() {
        IUnknown_AddRef(object);
    }

    if (type_0 < (DMUS_PMSGT_INTERNAL_FIRST as DWORD) && {
        hr = IDirectMusicGraph_StampPMsg(graph, msg);
        hr < 0
    }) || {
        hr = IDirectMusicPerformance8_SendPMsg(performance, msg);
        hr < 0
    } {
        IDirectMusicPerformance8_FreePMsg(performance, msg);
    }

    return hr;
}

unsafe extern "C" fn performance_send_notification_pmsg(
    This: *mut performance,
    music_time: MUSIC_TIME,
    stamp: BOOL,
    type_0: GUID,
    option: DWORD,
    object: *mut IUnknown,
) -> HRESULT {
    let performance: *mut IDirectMusicPerformance8 = core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface);
    let graph: *mut IDirectMusicGraph = core::ptr::addr_of_mut!((*This).IDirectMusicGraph_iface);
    let mut msg: *mut DMUS_NOTIFICATION_PMSG = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IDirectMusicPerformance8_AllocPMsg(
        performance,
        core::mem::size_of::<DMUS_NOTIFICATION_PMSG>() as ULONG,
        core::ptr::addr_of_mut!(msg) as *mut *mut DMUS_PMSG,
    );
    if hr < 0 {
        return hr;
    }

    (*msg).mtTime = music_time;
    (*msg).dwFlags = (DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as DWORD;
    (*msg).dwType = DMUS_PMSGT_NOTIFICATION as DWORD;
    (*msg).punkUser = object;
    if !(*msg).punkUser.is_null() {
        IUnknown_AddRef(object);
    }
    (*msg).guidNotificationType = type_0;
    (*msg).dwNotificationOption = option;

    /* only stamp the message if notifications are enabled, otherwise send them directly to the output tool */
    if (stamp != 0 && {
        hr = IDirectMusicGraph_StampPMsg(graph, msg as *mut DMUS_PMSG);
        hr < 0
    }) || {
        hr = IDirectMusicPerformance8_SendPMsg(performance, msg as *mut DMUS_PMSG);
        hr < 0
    } {
        IDirectMusicPerformance8_FreePMsg(performance, msg as *mut DMUS_PMSG);
    }

    return hr;
}

unsafe extern "C" fn channel_block_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let b: *const channel_block = (entry as *mut u8).offset(-(core::mem::offset_of!(channel_block, entry) as isize)) as *const channel_block;
    return (*(key as *mut DWORD)).wrapping_sub((*b).block_num) as core::ffi::c_int;
}

unsafe extern "C" fn channel_block_free(entry: *mut rb_entry, context: *mut core::ffi::c_void) {
    let block: *mut channel_block = WINE_RB_ENTRY_VALUE!(entry, channel_block, entry);
    let mut i: UINT = 0;
    while i < ARRAY_SIZE!((*block).channels) {
        let channel: *mut channel = (&raw mut (*block).channels as *mut channel).offset(i as isize);
        if !(*channel).port.is_null() {
            IDirectMusicPort_Release((*channel).port);
        }
        i += 1;
    }
    free(block as *mut core::ffi::c_void);
}

unsafe extern "C" fn performance_get_channel(This: *mut performance, channel_num: DWORD) -> *mut channel {
    let mut block_num: DWORD = channel_num / 16;
    let mut entry: *mut wine_rb_entry;
    entry = wine_rb_get(
        core::ptr::addr_of_mut!((*This).channel_blocks),
        core::ptr::addr_of_mut!(block_num) as *const core::ffi::c_void,
    );
    if entry.is_null() {
        return core::ptr::null_mut();
    }
    let cb: *mut channel_block = WINE_RB_ENTRY_VALUE!(entry, channel_block, entry);
    return (core::ptr::addr_of_mut!((*cb).channels) as *mut channel)
        .add((channel_num % 16) as usize);
}

unsafe extern "C" fn channel_block_init(
    This: *mut performance,
    block_num: DWORD,
    port: *mut IDirectMusicPort,
    midi_group: DWORD,
) -> HRESULT {
    let mut block: *mut channel_block = ::core::ptr::null_mut::<channel_block>();
    let mut entry: *mut wine_rb_entry = ::core::ptr::null_mut::<wine_rb_entry>();
    let mut block_num = block_num;
    let mut i: UINT = 0;
    entry = wine_rb_get(
        &raw mut (*This).channel_blocks,
        &raw mut block_num as *const ::core::ffi::c_void,
    );
    if !entry.is_null() {
        block = (entry as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::offset_of!(channel_block, entry) as isize))
            as *mut channel_block;
    } else {
        block = calloc(
            1,
            ::core::mem::size_of::<channel_block>(),
        ) as *mut channel_block;
        if block.is_null() {
            return E_OUTOFMEMORY;
        }
        (*block).block_num = block_num;
        wine_rb_put(
            &raw mut (*This).channel_blocks,
            &raw mut block_num as *const ::core::ffi::c_void,
            &raw mut (*block).entry,
        );
    }
    i = 0;
    while (i as usize)
        < (::core::mem::size_of::<[channel; 16]>() / ::core::mem::size_of::<channel>())
    {
        let channel: *mut channel = (&raw mut (*block).channels as *mut channel).offset(i as isize);
        (*channel).midi_group = midi_group;
        (*channel).midi_channel = i as DWORD;
        if !(*channel).port.is_null() {
            IDirectMusicPort_Release((*channel).port);
        }
        (*channel).port = port;
        if !(*channel).port.is_null() {
            IDirectMusicPort_AddRef((*channel).port);
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectMusicPerformance8(iface: *mut IDirectMusicPerformance8) -> *mut performance {
    return (iface as *mut u8).sub(core::mem::offset_of!(performance, IDirectMusicPerformance8_iface)) as *mut performance;
}
#[no_mangle]
pub unsafe extern "C" fn performance_send_segment_start(iface: *mut IDirectMusicPerformance8, music_time: MUSIC_TIME, state: *mut IDirectMusicSegmentState) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT;

    hr = performance_send_notification_pmsg(This, music_time, (*This).notification_performance,
            GUID_NOTIFICATION_PERFORMANCE, DMUS_NOTIFICATION_MUSICSTARTED, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }
    hr = performance_send_notification_pmsg(This, music_time, (*This).notification_segment,
            GUID_NOTIFICATION_SEGMENT, DMUS_NOTIFICATION_SEGSTART, state as *mut IUnknown);
    if hr < 0 {
        return hr;
    }
    hr = performance_send_pmsg(This, music_time, DMUS_PMSGF_TOOL_IMMEDIATE,
            DMUS_PMSGT_DIRTY, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn performance_send_segment_tick(iface: *mut IDirectMusicPerformance8, music_time: MUSIC_TIME, state: *mut IDirectMusicSegmentState) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut time: REFERENCE_TIME = 0;
    let mut hr: HRESULT = 0;
    let mut music_time = music_time;

    hr = IDirectMusicPerformance8_MusicToReferenceTime(iface, music_time, core::ptr::addr_of_mut!(time));
    if hr < 0 {
        return hr;
    }
    hr = IDirectMusicPerformance8_ReferenceToMusicTime(iface, time + 2000000, core::ptr::addr_of_mut!(music_time));
    if hr < 0 {
        return hr;
    }
    hr = performance_send_pmsg(This, music_time, DMUS_PMSGF_TOOL_QUEUE as DWORD,
            DMUS_PMSGT_INTERNAL_SEGMENT_TICK as DWORD, state as *mut IUnknown);
    if hr < 0 {
        return hr;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn performance_send_segment_end(iface: *mut IDirectMusicPerformance8, music_time: MUSIC_TIME, state: *mut IDirectMusicSegmentState, abort: BOOL) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT;

    if !(abort != 0) {
        if {
            hr = performance_send_notification_pmsg(This, music_time - 1450, (*This).notification_segment,
                GUID_NOTIFICATION_SEGMENT, DMUS_NOTIFICATION_SEGALMOSTEND, state as *mut IUnknown);
            hr
        } < 0
        {
            return hr;
        }
        if {
            hr = performance_send_notification_pmsg(This, music_time, (*This).notification_segment,
                GUID_NOTIFICATION_SEGMENT, DMUS_NOTIFICATION_SEGEND, state as *mut IUnknown);
            hr
        } < 0
        {
            return hr;
        }
    }

    if {
        hr = performance_send_pmsg(This, music_time, DMUS_PMSGF_TOOL_IMMEDIATE,
            DMUS_PMSGT_DIRTY, core::ptr::null_mut());
        hr
    } < 0
    {
        return hr;
    }
    if {
        hr = performance_send_notification_pmsg(This, music_time, (*This).notification_performance,
            GUID_NOTIFICATION_PERFORMANCE, DMUS_NOTIFICATION_MUSICSTOPPED, core::ptr::null_mut());
        hr
    } < 0
    {
        return hr;
    }
    if {
        hr = performance_send_pmsg(This, music_time, if abort != 0 { DMUS_PMSGF_TOOL_IMMEDIATE } else { DMUS_PMSGF_TOOL_ATTIME },
            (DMUS_PMSGT_INTERNAL_SEGMENT_END) as DWORD, state as *mut IUnknown);
        hr
    } < 0
    {
        return hr;
    }

    return S_OK;
}

unsafe extern "C" fn performance_set_primary_segment(
    This: *mut performance,
    segment: *mut IDirectMusicSegment,
) {
    if !(*This).primary_segment.is_null() {
        IDirectMusicSegment_Release((*This).primary_segment);
    }
    (*This).primary_segment = segment;
    if !(*This).primary_segment.is_null() {
        IDirectMusicSegment_AddRef((*This).primary_segment);
    }
}

unsafe extern "C" fn performance_set_control_segment(This: *mut performance, segment: *mut IDirectMusicSegment) {
    if !(*This).control_segment.is_null() {
        IDirectMusicSegment_Release((*This).control_segment);
    }
    (*This).control_segment = segment;
    if !(*This).control_segment.is_null() {
        IDirectMusicSegment_AddRef((*This).control_segment);
    }
}

unsafe extern "system" fn performance_QueryInterface(iface: *mut IDirectMusicPerformance8, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDirectMusicPerformance)
        || IsEqualGUID!(riid, &raw const IID_IDirectMusicPerformance2)
        || IsEqualGUID!(riid, &raw const IID_IDirectMusicPerformance8)
    {
        *ret_iface = iface as *mut core::ffi::c_void;
        IUnknown_AddRef((iface).cast());
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_IDirectMusicGraph) {
        *ret_iface = &raw mut (*This).IDirectMusicGraph_iface as *mut core::ffi::c_void;
        IDirectMusicGraph_AddRef(&raw mut (*This).IDirectMusicGraph_iface);
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_IDirectMusicTool) {
        *ret_iface = &raw mut (*This).IDirectMusicTool_iface as *mut core::ffi::c_void;
        IDirectMusicTool_AddRef(&raw mut (*This).IDirectMusicTool_iface);
        return S_OK;
    }

    *ret_iface = core::ptr::null_mut();
    WARN!("(%p, %s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);
    return E_NOINTERFACE;
}
unsafe extern "system" fn performance_AddRef(mut iface: *mut IDirectMusicPerformance8) -> ULONG {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("(%p): ref=%ld\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn performance_Release(iface: *mut IDirectMusicPerformance8) -> ULONG {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 as ULONG {
        wine_rb_destroy(
            core::ptr::addr_of_mut!((*This).channel_blocks),
            Some(channel_block_free),
            core::ptr::null_mut(),
        );
        (*(*This).safe.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).safe));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "C" fn performance_init_dsound(This: *mut performance, mut hwnd: HWND) -> HRESULT {
    let mut dsound: *mut IDirectSound = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = DirectSoundCreate(
        core::ptr::null(),
        core::ptr::addr_of_mut!(dsound),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }
    if hwnd.is_null() {
        hwnd = GetForegroundWindow();
    }
    hr = IDirectSound_SetCooperativeLevel(dsound, hwnd, DSSCL_PRIORITY);
    if hr >= 0 {
        (*This).dsound = dsound;
    } else {
        IDirectSound_Release(dsound);
    }
    return hr;
}

unsafe extern "C" fn performance_init_dmusic(This: *mut performance, dsound: *mut IDirectSound) -> HRESULT {
    let mut dmusic: *mut IDirectMusic = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_DirectMusic),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IDirectMusic8),
        core::ptr::addr_of_mut!(dmusic) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirectMusic_SetDirectSound(dmusic, dsound, core::ptr::null_mut());

    if hr >= 0 {
        (*This).dmusic = dmusic;
    } else {
        IDirectSound_Release(dmusic as _);
    }

    return hr;
}

unsafe extern "C" fn performance_send_midi_pmsg(
    This: *mut performance,
    msg: *mut DMUS_PMSG,
    flags: UINT,
    status: BYTE,
    byte1: BYTE,
    byte2: BYTE,
) -> HRESULT {
    let performance: *mut IDirectMusicPerformance8 = core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface);
    let mut midi: *mut DMUS_MIDI_PMSG = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IDirectMusicPerformance8_AllocPMsg(
        performance,
        core::mem::size_of::<DMUS_MIDI_PMSG>() as ULONG,
        core::ptr::addr_of_mut!(midi) as *mut *mut DMUS_PMSG,
    );
    if hr < 0 {
        return hr;
    }

    if (flags & DMUS_PMSGF_REFTIME) != 0 {
        (*midi).rtTime = (*msg).rtTime;
    }
    if (flags & DMUS_PMSGF_MUSICTIME) != 0 {
        (*midi).mtTime = (*msg).mtTime;
    }
    (*midi).dwFlags = flags as DWORD;
    (*midi).dwPChannel = (*msg).dwPChannel;
    (*midi).dwVirtualTrackID = (*msg).dwVirtualTrackID;
    (*midi).dwVoiceID = (*msg).dwVoiceID;
    (*midi).dwGroupID = (*msg).dwGroupID;
    (*midi).dwType = DMUS_PMSGT_MIDI as DWORD;
    (*midi).bStatus = status;
    (*midi).bByte1 = byte1;
    (*midi).bByte2 = byte2;

    hr = IDirectMusicPerformance8_SendPMsg(performance, midi as *mut DMUS_PMSG);
    if hr < 0 {
        IDirectMusicPerformance8_FreePMsg(performance, midi as *mut DMUS_PMSG);
    }

    return hr;
}

unsafe extern "system" fn performance_Init(iface: *mut IDirectMusicPerformance8, dmusic: *mut *mut IDirectMusic, dsound: *mut IDirectSound, hwnd: HWND) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT = 0;

    if !(*This).dmusic.is_null() { return DMUS_E_ALREADY_INITED; }

    (*This).dsound = dsound;
    if !(*This).dsound.is_null() {
        IDirectMusic8_AddRef(((*This).dsound).cast());
    } else {
        hr = performance_init_dsound(This, hwnd);
        if hr < 0 { return hr; }
    }

    if !dmusic.is_null() && {
        (*This).dmusic = *dmusic;
        !(*This).dmusic.is_null()
    } {
        IDirectMusic_AddRef((*This).dmusic);
    } else {
        hr = performance_init_dmusic(This, (*This).dsound);
        if hr < 0 {
            IDirectMusicPerformance_CloseDown((iface).cast());
            return hr;
        }
    }

    if hr < 0 || {
        hr = IDirectMusicPerformance8_GetTime(iface, core::ptr::addr_of_mut!((*This).init_time), core::ptr::null_mut());
        hr < 0
    } {
        IDirectMusicPerformance_CloseDown((iface).cast());
        return hr;
    }

    (*This).message_thread = CreateThread(core::ptr::null_mut(), 0 as DWORD, Some(message_thread_proc), This as PVOID, 0 as DWORD, core::ptr::null_mut());
    if (*This).message_thread.is_null() {
        ERR!("Failed to start performance message thread, error %lu\n", GetLastError());
        IDirectMusicPerformance_CloseDown((iface).cast());
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    if !dmusic.is_null() && (*dmusic).is_null() {
        *dmusic = (*This).dmusic;
        IDirectMusic_AddRef(*dmusic);
    }
    return S_OK;
}

unsafe extern "system" fn performance_PlaySegment(iface: *mut IDirectMusicPerformance8, segment: *mut IDirectMusicSegment, segment_flags: DWORD, start_time: INT64, ret_state: *mut *mut IDirectMusicSegmentState) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    return IDirectMusicPerformance8_PlaySegmentEx(iface, segment as *mut IUnknown, core::ptr::null_mut(), core::ptr::null_mut(), segment_flags, start_time, ret_state, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "C" fn state_entry_destroy(entry: *mut state_entry) {
    list_remove(core::ptr::addr_of_mut!((*entry).entry));
    IDirectMusicSegmentState_Release((*entry).state);
    free(entry as *mut core::ffi::c_void);
}

unsafe extern "C" fn enum_segment_states(
    mut This: *mut performance,
    mut segment: *mut IDirectMusicSegment,
    mut list: *mut list,
) {
    let mut entry: *mut state_entry = core::ptr::null_mut::<state_entry>();
    let mut message: *mut message = core::ptr::null_mut::<message>();
    message = ((*This).messages.next as *mut u8)
        .offset(-(core::mem::offset_of!(message, entry) as isize)) as *mut message;
    while core::ptr::addr_of_mut!((*message).entry) != core::ptr::addr_of_mut!((*This).messages) {
        let mut message_state: *mut IDirectMusicSegmentState =
            core::ptr::null_mut::<IDirectMusicSegmentState>();
        if !((*message).msg.dwType != (DMUS_PMSGT_INTERNAL_SEGMENT_TICK) as u32
            && (*message).msg.dwType != (DMUS_PMSGT_INTERNAL_SEGMENT_END) as u32)
        {
            message_state = (*message).msg.punkUser as *mut IDirectMusicSegmentState;
            if !(!segment.is_null()
                && segment_state_has_segment(message_state, segment) == 0)
            {
                entry = malloc(core::mem::size_of::<state_entry>() as size_t)
                    as *mut state_entry;
                if entry.is_null() {
                    return;
                }
                (*entry).state = message_state;
                IDirectMusicSegmentState_AddRef((*entry).state);
                list_add_tail(list, core::ptr::addr_of_mut!((*entry).entry));
            }
        }
        message = ((*message).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(message, entry) as isize)) as *mut message;
    }
}

unsafe extern "C" fn message_needs_flushing(message: *mut message, state: *mut IDirectMusicSegmentState) -> BOOL {
    if state.is_null() {
        return (TRUE) as BOOL;
    }

    match (((*message).msg.dwType) as i32) as u32 {
        DMUS_PMSGT_MIDI | DMUS_PMSGT_NOTE | DMUS_PMSGT_CURVE | DMUS_PMSGT_PATCH | DMUS_PMSGT_WAVE => {
            if segment_state_has_track(state, (*message).msg.dwVirtualTrackID) == 0 {
                return (FALSE) as BOOL;
            }
        }
        DMUS_PMSGT_NOTIFICATION => {
            let mut notif: *mut DMUS_NOTIFICATION_PMSG = core::ptr::addr_of_mut!((*message).msg) as *mut DMUS_NOTIFICATION_PMSG;
            if IsEqualGUID!(core::ptr::addr_of_mut!((*notif).guidNotificationType), core::ptr::addr_of!(GUID_NOTIFICATION_SEGMENT)) == false {
                return (FALSE) as BOOL;
            }
            if (*message).msg.punkUser as *mut IDirectMusicSegmentState != state {
                return (FALSE) as BOOL;
            }
        }
        __c if __c == DMUS_PMSGT_INTERNAL_SEGMENT_TICK as u32 || __c == DMUS_PMSGT_INTERNAL_SEGMENT_END as u32 => {
            if (*message).msg.punkUser as *mut IDirectMusicSegmentState != state {
                return (FALSE) as BOOL;
            }
        }
        _ => {
            FIXME!("Unhandled message type %#lx\n", (*message).msg.dwType);
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn performance_flush_messages(This: *mut performance, state: *mut IDirectMusicSegmentState) {
    let iface: *mut IDirectMusicPerformance = core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface) as *mut IDirectMusicPerformance;
    let mut message: *mut message = core::ptr::null_mut();
    let mut next: *mut message = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    message = ((*This).messages.next as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;
    next = ((*message).entry.next as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;
    while core::ptr::addr_of_mut!((*message).entry) != core::ptr::addr_of_mut!((*This).messages) {
        if !(message_needs_flushing(message, state) == 0) {
            list_remove(core::ptr::addr_of_mut!((*message).entry));
            list_init(core::ptr::addr_of_mut!((*message).entry));

            hr = IDirectMusicPerformance8_FreePMsg((iface).cast(), core::ptr::addr_of_mut!((*message).msg));
            if hr < 0 {
                ERR!("Failed to free message %p, hr %#lx\n", message, hr);
            }
        }
        message = next;
        next = ((*message).entry.next as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;
    }

    message = ((*This).notifications.next as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;
    next = ((*message).entry.next as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;
    while core::ptr::addr_of_mut!((*message).entry) != core::ptr::addr_of_mut!((*This).notifications) {
        if !(message_needs_flushing(message, state) == 0) {
            list_remove(core::ptr::addr_of_mut!((*message).entry));
            list_init(core::ptr::addr_of_mut!((*message).entry));

            hr = IDirectMusicPerformance8_FreePMsg((iface).cast(), core::ptr::addr_of_mut!((*message).msg));
            if hr < 0 {
                ERR!("Failed to free message %p, hr %#lx\n", message, hr);
            }
        }
        message = next;
        next = ((*message).entry.next as *mut u8).sub(core::mem::offset_of!(message, entry)) as *mut message;
    }
}

unsafe extern "system" fn performance_Stop(
    iface: *mut IDirectMusicPerformance8,
    segment: *mut IDirectMusicSegment,
    state: *mut IDirectMusicSegmentState,
    mut music_time: MUSIC_TIME,
    flags: DWORD,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut states: list = list {
        next: core::ptr::null_mut::<list>(),
        prev: core::ptr::null_mut::<list>(),
    };
    states = list {
        next: &raw mut states,
        prev: &raw mut states,
    };
    let mut entry: *mut state_entry = core::ptr::null_mut::<state_entry>();
    let mut next: *mut state_entry = core::ptr::null_mut::<state_entry>();
    let mut msg: DMUS_PMSG = _DMUS_PMSG {
        dwSize: 0,
        rtTime: 0,
        mtTime: -(1 as MUSIC_TIME),
        dwFlags: 0,
        dwPChannel: 0,
        dwVirtualTrackID: 0,
        pTool: core::ptr::null_mut::<IDirectMusicTool>(),
        pGraph: core::ptr::null_mut::<IDirectMusicGraph>(),
        dwType: 0,
        dwVoiceID: 0,
        dwGroupID: 0,
        punkUser: core::ptr::null_mut::<IUnknown>(),
    };
    let mut hr: HRESULT = 0;

    if music_time != 0 {
        FIXME!("time parameter %lu not implemented\n", music_time);
    }
    if flags != DMUS_SEGF_DEFAULT as DWORD {
        FIXME!("flags parameter %#lx not implemented\n", flags);
    }

    let mut get_time_failed = false;
    if music_time == 0 {
        hr = IDirectMusicPerformance8_GetTime(iface, core::ptr::null_mut::<REFERENCE_TIME>(), &raw mut music_time);
        get_time_failed = hr < 0 as HRESULT;
    }
    if get_time_failed {
        return hr;
    }

    EnterCriticalSection(&raw mut (*This).safe);

    if state.is_null() {
        enum_segment_states(This, segment, &raw mut states);
    } else {
        entry = malloc(core::mem::size_of::<state_entry>() as size_t) as *mut state_entry;
        if !entry.is_null() {
            (*entry).state = state;
            IDirectMusicSegmentState_AddRef((*entry).state);
            list_add_tail(&raw mut states, &raw mut (*entry).entry);
        }
    }

    if segment.is_null() && state.is_null() {
        performance_flush_messages(This, core::ptr::null_mut::<IDirectMusicSegmentState>());
    } else {
        entry = ((states.next as *mut u8).sub(core::mem::offset_of!(state_entry, entry))) as *mut state_entry;
        while &raw mut (*entry).entry != &raw mut states {
            performance_flush_messages(This, (*entry).state);
            entry = (((*entry).entry.next as *mut u8).sub(core::mem::offset_of!(state_entry, entry))) as *mut state_entry;
        }
    }

    entry = ((states.next as *mut u8).sub(core::mem::offset_of!(state_entry, entry))) as *mut state_entry;
    next = (((*entry).entry.next as *mut u8).sub(core::mem::offset_of!(state_entry, entry))) as *mut state_entry;
    while &raw mut (*entry).entry != &raw mut states {
        hr = performance_send_notification_pmsg(
            This,
            music_time,
            (*This).notification_segment,
            GUID_NOTIFICATION_SEGMENT,
            DMUS_NOTIFICATION_SEGABORT as DWORD,
            (*entry).state as *mut IUnknown,
        );
        if hr < 0 as HRESULT {
            ERR!("Failed to send DMUS_NOTIFICATION_SEGABORT, hr %#lx\n", hr);
        }
        hr = segment_state_stop((*entry).state, iface);
        if hr < 0 as HRESULT {
            ERR!("Failed to stop segment state, hr %#lx\n", hr);
        }

        IDirectMusicSegmentState_Release((*entry).state);
        list_remove(&raw mut (*entry).entry);
        free(entry as *mut core::ffi::c_void);

        entry = next;
        next = (((*entry).entry.next as *mut u8).sub(core::mem::offset_of!(state_entry, entry))) as *mut state_entry;
    }

    if !state.is_null() == false && !segment.is_null() == false {
        hr = performance_send_midi_pmsg(
            This,
            &raw mut msg,
            (DMUS_PMSGF_MUSICTIME as UINT) | (DMUS_PMSGF_TOOL_IMMEDIATE as UINT),
            MIDI_SYSTEM_RESET as BYTE,
            0 as BYTE,
            0 as BYTE,
        );
        if hr < 0 as HRESULT {
            ERR!("Failed to send MIDI_SYSTEM_RESET message, hr %#lx\n", hr);
        }
    }

    LeaveCriticalSection(&raw mut (*This).safe);

    return S_OK as HRESULT;
}

unsafe extern "system" fn performance_GetSegmentState(
    iface: *mut IDirectMusicPerformance8,
    state: *mut *mut IDirectMusicSegmentState,
    time: MUSIC_TIME,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut ptr: *mut list = core::ptr::null_mut::<list>();
    let mut states: list = list {
        next: core::ptr::null_mut::<list>(),
        prev: core::ptr::null_mut::<list>(),
    };
    states = list {
        next: core::ptr::addr_of_mut!(states),
        prev: core::ptr::addr_of_mut!(states),
    };
    let mut entry: *mut state_entry = core::ptr::null_mut::<state_entry>();
    let mut next: *mut state_entry = core::ptr::null_mut::<state_entry>();
    let mut hr: HRESULT = S_OK;

    WINE_TRACE!("(%p, %p, %ld)\n", This, state, time);

    if state.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    enum_segment_states(This, (*This).primary_segment, core::ptr::addr_of_mut!(states));

    ptr = list_head(core::ptr::addr_of_mut!(states));
    if ptr.is_null() {
        hr = DMUS_E_NOT_FOUND;
    } else {
        entry = LIST_ENTRY!(ptr, state_entry, entry);

        *state = (*entry).state;
        IDirectMusicSegmentState_AddRef((*entry).state);

        entry = (states.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(state_entry, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut state_entry;
        next = ((*entry).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(state_entry, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut state_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(states) {
            state_entry_destroy(entry);
            entry = next;
            next = ((*entry).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(state_entry, entry)
                    as core::ffi::c_ulonglong as isize),
            ) as *mut state_entry;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    return hr;
}

unsafe extern "system" fn performance_SetPrepareTime(iface: *mut IDirectMusicPerformance8, dwMilliSeconds: DWORD) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    (*This).dwPrepareTime = dwMilliSeconds;
    return S_OK;
}

unsafe extern "system" fn performance_GetPrepareTime(iface: *mut IDirectMusicPerformance8, pdwMilliSeconds: *mut DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    if pdwMilliSeconds.is_null() {
        return E_POINTER;
    }
    *pdwMilliSeconds = (*This).dwPrepareTime;
    return S_OK;
}

unsafe extern "system" fn performance_SetBumperLength(iface: *mut IDirectMusicPerformance8, dwMilliSeconds: DWORD) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    (*This).dwBumperLength = dwMilliSeconds;
    return S_OK;
}

unsafe extern "system" fn performance_GetBumperLength(iface: *mut IDirectMusicPerformance8, pdwMilliSeconds: *mut DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    if pdwMilliSeconds.is_null() {
        return E_POINTER;
    }
    *pdwMilliSeconds = (*This).dwBumperLength;
    return S_OK;
}
unsafe extern "system" fn performance_SendPMsg(iface: *mut IDirectMusicPerformance8, msg: *mut DMUS_PMSG) -> HRESULT {
    let delivery_flags: DWORD = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_TOOL_QUEUE | DMUS_PMSGF_TOOL_ATTIME;
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut message: *mut message = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    'done: {
        message = message_from_DMUS_PMSG(msg);
        if message.is_null() {
            return E_POINTER;
        }
        if (*This).dmusic.is_null() {
            return DMUS_E_NO_MASTER_CLOCK;
        }
        if ((*msg).dwFlags & (DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_REFTIME)) == 0 {
            return E_INVALIDARG;
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));

        if list_empty(core::ptr::addr_of_mut!((*message).entry)) == 0 {
            hr = DMUS_E_ALREADY_SENT;
        } else {
            if ((*msg).dwFlags & delivery_flags) == 0 {
                (*msg).dwFlags |= DMUS_PMSGF_TOOL_IMMEDIATE;
            }
            if ((*msg).dwFlags & DMUS_PMSGF_MUSICTIME) == 0 {
                hr = IDirectMusicPerformance8_ReferenceToMusicTime(
                    iface,
                    (*msg).rtTime,
                    core::ptr::addr_of_mut!((*msg).mtTime),
                );
                if hr < 0 {
                    break 'done;
                }
                (*msg).dwFlags |= DMUS_PMSGF_MUSICTIME;
            }
            if ((*msg).dwFlags & DMUS_PMSGF_REFTIME) == 0 {
                hr = IDirectMusicPerformance8_MusicToReferenceTime(
                    iface,
                    if (*msg).mtTime == -(1) {
                        0
                    } else {
                        (*msg).mtTime
                    },
                    core::ptr::addr_of_mut!((*msg).rtTime),
                );
                if hr < 0 {
                    break 'done;
                }
                (*msg).dwFlags |= DMUS_PMSGF_REFTIME;
            }

            hr = performance_queue_message(This, message);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));
    if hr >= 0 {
        WakeConditionVariable(core::ptr::addr_of_mut!((*This).cond));
    }

    return hr;
}

unsafe extern "system" fn performance_MusicToReferenceTime(
    mut iface: *mut IDirectMusicPerformance8,
    mut music_time: MUSIC_TIME,
    mut time: *mut REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut tempo_time: MUSIC_TIME;
    let mut next: MUSIC_TIME = 0;
    let mut param: DMUS_TEMPO_PARAM = core::mem::zeroed();
    let mut tempo: f64;
    let mut duration: f64;
    let mut hr: HRESULT;

    if time.is_null() {
        return E_POINTER;
    }
    *time = 0;

    if (*This).master_clock.is_null() {
        return DMUS_E_NO_MASTER_CLOCK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    tempo = 120.0;
    tempo_time = 0;
    duration = tempo_time as f64;
    while music_time > 0 {
        hr = IDirectMusicPerformance_GetParam(
            (iface).cast(),
            core::ptr::addr_of!(GUID_TempoParam),
            (-(1 as ::core::ffi::c_int)) as DWORD,
            DMUS_SEG_ALLTRACKS as DWORD,
            tempo_time,
            core::ptr::addr_of_mut!(next),
            core::ptr::addr_of_mut!(param) as *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break;
        }

        if next == 0 {
            next = music_time;
        } else {
            next = min!(next, music_time);
        }

        if param.mtTime <= 0 {
            tempo = param.dblTempo;
        }
        duration += (600000000.0 * next as f64) / (tempo * DMUS_PPQ as f64);
        music_time -= next;
        tempo_time += next;
    }

    duration += (600000000.0 * music_time as f64) / (tempo * DMUS_PPQ as f64);
    *time = ((*This).init_time as f64 + duration) as REFERENCE_TIME;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    return S_OK;
}

unsafe extern "system" fn performance_ReferenceToMusicTime(iface: *mut IDirectMusicPerformance8, time: REFERENCE_TIME, music_time: *mut MUSIC_TIME) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut tempo_time: MUSIC_TIME;
    let mut next: MUSIC_TIME = 0;
    let mut tempo: f64;
    let mut duration: f64;
    let mut step: f64 = 0.0;
    let mut param: DMUS_TEMPO_PARAM = core::mem::zeroed();
    let mut hr: HRESULT;

    if music_time.is_null() {
        return E_POINTER;
    }
    *music_time = 0;

    if (*This).master_clock.is_null() {
        return DMUS_E_NO_MASTER_CLOCK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    duration = ((time - (*This).init_time) as f64);

    tempo = 120.0;
    tempo_time = 0;
    while duration > (0 as f64) {
        hr = IDirectMusicPerformance_GetParam(
            (iface).cast(),
            core::ptr::addr_of!(GUID_TempoParam),
            (-(1 as i32)) as DWORD,
            DMUS_SEG_ALLTRACKS as DWORD,
            tempo_time,
            core::ptr::addr_of_mut!(next),
            core::ptr::addr_of_mut!(param) as *mut core::ffi::c_void,
        );
        if hr < (0 as HRESULT) {
            break;
        }

        if param.mtTime <= 0 {
            tempo = param.dblTempo;
        }
        step = (600000000.0 * (next as f64)) / (tempo * (DMUS_PPQ as f64));
        if next == 0 || duration < step {
            break;
        }
        *music_time = *music_time + next;
        tempo_time += next;
        duration -= step;
    }

    *music_time = ((*music_time as f64)
        + round((duration * tempo * (DMUS_PPQ as f64)) / 600000000.0)) as MUSIC_TIME;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    return S_OK;
}

unsafe extern "system" fn performance_IsPlaying(
    iface: *mut IDirectMusicPerformance8,
    pSegment: *mut IDirectMusicSegment,
    pSegState: *mut IDirectMusicSegmentState,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    FIXME!("(%p, %p, %p): stub\n", This, pSegment, pSegState);
    return S_FALSE;
}

unsafe extern "system" fn performance_GetTime(iface: *mut IDirectMusicPerformance8, time: *mut REFERENCE_TIME, music_time: *mut MUSIC_TIME) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut now: REFERENCE_TIME = 0;
    let mut hr: HRESULT;

    if (*This).master_clock.is_null() { return DMUS_E_NO_MASTER_CLOCK; }
    hr = IReferenceClock_GetTime((*This).master_clock, core::ptr::addr_of_mut!(now));
    if hr < 0 { return hr; }

    if !time.is_null() { *time = now; }
    if !music_time.is_null() { hr = IDirectMusicPerformance8_ReferenceToMusicTime(iface, now, music_time); }

    return hr;
}

unsafe extern "system" fn performance_AllocPMsg(iface: *mut IDirectMusicPerformance8, size: ULONG, msg: *mut *mut DMUS_PMSG) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut message: *mut message = core::ptr::null_mut::<message>();

    if msg.is_null() { return E_POINTER; }
    if (size as usize) < core::mem::size_of::<DMUS_PMSG>() as usize { return E_INVALIDARG; }

    message = calloc(
        1 as size_t,
        (size as size_t)
            .wrapping_sub(core::mem::size_of::<DMUS_PMSG>() as size_t)
            .wrapping_add(core::mem::size_of::<message>() as size_t),
    ) as *mut message;
    if message.is_null() { return E_OUTOFMEMORY; }

    (*message).msg.dwSize = size as DWORD;
    list_init(core::ptr::addr_of_mut!((*message).entry));
    *msg = core::ptr::addr_of_mut!((*message).msg);

    return S_OK;
}

unsafe extern "system" fn performance_FreePMsg(iface: *mut IDirectMusicPerformance8, msg: *mut DMUS_PMSG) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut message: *mut message;
    let mut hr: HRESULT;

    message = message_from_DMUS_PMSG(msg);
    if message.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(&raw mut (*This).safe);
    // `!list_empty(..) != 0` was always true: `!` on a c_int is bitwise NOT (!0 == -1).
    hr = if list_empty(&raw mut (*message).entry) == 0 {
        DMUS_E_CANNOT_FREE
    } else {
        S_OK
    };
    LeaveCriticalSection(&raw mut (*This).safe);

    if hr >= 0 {
        if !(*msg).pTool.is_null() {
            IDirectMusicTool_Release((*msg).pTool);
        }
        if !(*msg).pGraph.is_null() {
            IDirectMusicGraph_Release((*msg).pGraph);
        }
        if !(*msg).punkUser.is_null() {
            IUnknown_Release((*msg).punkUser);
        }
        free(message as *mut core::ffi::c_void);
    }

    return hr;
}

unsafe extern "system" fn performance_GetGraph(iface: *mut IDirectMusicPerformance8, graph: *mut *mut IDirectMusicGraph) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    if graph.is_null() {
        return E_POINTER;
    }

    *graph = (*This).pToolGraph;
    if !(*This).pToolGraph.is_null() {
        IDirectMusicGraph_AddRef(*graph);
    }

    return if !(*graph).is_null() { S_OK } else { DMUS_E_NOT_FOUND };
}

unsafe extern "system" fn performance_SetGraph(iface: *mut IDirectMusicPerformance8, pGraph: *mut IDirectMusicGraph) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    if !(*This).pToolGraph.is_null() {
        IDirectMusicGraph_Release((*This).pToolGraph);
    }
    (*This).pToolGraph = pGraph;
    if !(*This).pToolGraph.is_null() {
        IDirectMusicGraph_AddRef((*This).pToolGraph);
    }
    return S_OK;
}

unsafe extern "system" fn performance_SetNotificationHandle(
    iface: *mut IDirectMusicPerformance8,
    notification_event: HANDLE,
    minimum_time: REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    (*This).notification_event = notification_event;
    if minimum_time != 0 {
        (*This).notification_timeout = minimum_time;
    } else if (*This).notification_timeout == 0 {
        (*This).notification_timeout = 20000000; /* 2 seconds */
    }

    return S_OK;
}

unsafe extern "system" fn performance_GetNotificationPMsg(
    iface: *mut IDirectMusicPerformance8,
    ret_msg: *mut *mut DMUS_NOTIFICATION_PMSG,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut entry: *mut list = core::ptr::null_mut();

    TRACE!("(%p, %p)\n", This, ret_msg);

    if ret_msg.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));
    entry = list_head(core::ptr::addr_of_mut!((*This).notifications));
    if !entry.is_null() {
        let mut message: *mut message = (entry as *mut u8)
            .sub(core::mem::offset_of!(message, entry)) as *mut message;
        list_remove(core::ptr::addr_of_mut!((*message).entry));
        list_init(core::ptr::addr_of_mut!((*message).entry));
        *ret_msg = core::ptr::addr_of_mut!((*message).msg) as *mut DMUS_NOTIFICATION_PMSG;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    return if !entry.is_null() {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn performance_AddNotificationType(iface: *mut IDirectMusicPerformance8, type_: REFGUID) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT = S_OK;

    // Diverges from the C, which compares a NULL `type_` against the notification GUIDs.
    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, &raw const GUID_NOTIFICATION_PERFORMANCE) != false {
        hr = if (*This).notification_performance != 0 { S_FALSE } else { S_OK };
        (*This).notification_performance = (TRUE as i32);
    }
    if IsEqualGUID!(type_, &raw const GUID_NOTIFICATION_SEGMENT) != false {
        hr = if (*This).notification_segment != 0 { S_FALSE } else { S_OK };
        (*This).notification_segment = (TRUE as i32);
    }

    return hr;
}
unsafe extern "system" fn performance_RemoveNotificationType(iface: *mut IDirectMusicPerformance8, type_: REFGUID) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT = S_FALSE;

    // Diverges from the C, which compares a NULL `type_` against the notification GUIDs.
    if type_.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(type_, &GUID_NOTIFICATION_PERFORMANCE) != false {
        hr = if (*This).notification_performance != 0 { S_OK } else { S_FALSE };
        (*This).notification_performance = (FALSE as i32);
    }
    if IsEqualGUID!(type_, &GUID_NOTIFICATION_SEGMENT) != false {
        hr = if (*This).notification_segment != 0 { S_OK } else { S_FALSE };
        (*This).notification_segment = (FALSE as i32);
    }

    return hr;
}

unsafe extern "C" fn performance_update_latency_time(
    This: *mut performance,
    port: *mut IDirectMusicPort,
    mut ret_time: *mut REFERENCE_TIME,
) {
    let iface: *mut IDirectMusicPerformance8 = core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface);
    let mut latency_time: REFERENCE_TIME = 0;
    let mut current_time: REFERENCE_TIME = 0;
    let mut latency_clock: *mut IReferenceClock = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if ret_time.is_null() {
        ret_time = core::ptr::addr_of_mut!(latency_time);
    }
    hr = IDirectMusicPort_GetLatencyClock(port, core::ptr::addr_of_mut!(latency_clock));
    if hr >= 0 {
        hr = IReferenceClock_GetTime(latency_clock, ret_time);
        if hr >= 0 {
            hr = IDirectMusicPerformance8_GetTime(
                iface,
                core::ptr::addr_of_mut!(current_time),
                core::ptr::null_mut(),
            );
        }
        if hr >= 0 && (*This).latency_offset < *ret_time - current_time {
            (*This).latency_offset = *ret_time - current_time;
        }
        IReferenceClock_Release(latency_clock);
    }

    if hr < 0 {
        ERR!("Failed to update performance %p latency, hr %#lx\n", This, hr);
    }
}

unsafe extern "C" fn perf_dmport_create(perf: *mut performance, params: *mut DMUS_PORTPARAMS) -> HRESULT {
    let mut port: *mut IDirectMusicPort = core::ptr::null_mut();
    let mut guid: GUID = core::mem::zeroed();
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;

    hr = IDirectMusic8_GetDefaultPort(((*perf).dmusic).cast(), core::ptr::addr_of_mut!(guid));
    if hr < 0 {
        return hr;
    }

    hr = IDirectMusic8_CreatePort(
        ((*perf).dmusic).cast(),
        core::ptr::addr_of_mut!(guid),
        params,
        core::ptr::addr_of_mut!(port),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirectMusicPort_SetDirectSound(port, (*perf).dsound, core::ptr::null_mut());
    if hr < 0 || {
        hr = IDirectMusicPort_Activate(port, (TRUE) as BOOL);
        hr < 0
    } {
        IDirectMusicPort_Release(port);
        return hr;
    }

    wine_rb_destroy(
        core::ptr::addr_of_mut!((*perf).channel_blocks),
        Some(channel_block_free as unsafe extern "C" fn(*mut rb_entry, *mut core::ffi::c_void)),
        core::ptr::null_mut(),
    );

    i = 0;
    while i < (*params).dwChannelGroups {
        hr = channel_block_init(perf, i, port, i + 1);
        if hr < 0 {
            ERR!("Failed to init channel block, hr %#lx\n", hr);
        }
        i = i.wrapping_add(1);
    }

    performance_update_latency_time(perf, port, core::ptr::null_mut());
    IDirectMusicPort_Release(port);
    return S_OK;
}

unsafe extern "system" fn performance_AddPort(iface: *mut IDirectMusicPerformance8, port: *mut IDirectMusicPort) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    if (*This).dmusic.is_null() {
        return DMUS_E_NOT_INIT;
    }
    if (*This).audio_paths_enabled != 0 {
        return DMUS_E_AUDIOPATHS_IN_USE;
    }

    if port.is_null() {
        let mut params: DMUS_PORTPARAMS = core::mem::zeroed();
        params.dwSize = core::mem::size_of::<DMUS_PORTPARAMS>() as DWORD;
        params.dwValidParams = DMUS_PORTPARAMS_CHANNELGROUPS as DWORD;
        params.dwChannelGroups = 1 as DWORD;

        return perf_dmport_create(This, core::ptr::addr_of_mut!(params));
    }

    IDirectMusicPort_AddRef(port);

    performance_update_latency_time(This, port, core::ptr::null_mut::<REFERENCE_TIME>());
    return S_OK;
}

unsafe extern "system" fn performance_RemovePort(iface: *mut IDirectMusicPerformance8, pPort: *mut IDirectMusicPort) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    if (*This).audio_paths_enabled != 0 { return DMUS_E_AUDIOPATHS_IN_USE; }

    // Diverges from the C, which releases a NULL `pPort`.
    if pPort.is_null() {
        return E_POINTER;
    }
    IDirectMusicPort_Release(pPort);
    return S_OK;
}

unsafe extern "system" fn performance_AssignPChannelBlock(iface: *mut IDirectMusicPerformance8, block_num: DWORD, port: *mut IDirectMusicPort, midi_group: DWORD) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    FIXME!("(%p, %ld, %p, %ld): semi-stub\n", This, block_num, port, midi_group);
    if port.is_null() {
        return E_POINTER;
    }
    if block_num > MAXDWORD / 16 {
        return E_INVALIDARG;
    }
    if (*This).audio_paths_enabled != 0 {
        return DMUS_E_AUDIOPATHS_IN_USE;
    }
    return channel_block_init(This, block_num, port, midi_group);
}

unsafe extern "system" fn performance_AssignPChannel(
    iface: *mut IDirectMusicPerformance8,
    channel_num: DWORD,
    port: *mut IDirectMusicPort,
    midi_group: DWORD,
    midi_channel: DWORD,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut channel: *mut channel = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if port.is_null() {
        return E_POINTER;
    }
    if (*This).audio_paths_enabled != 0 {
        return DMUS_E_AUDIOPATHS_IN_USE;
    }

    channel = performance_get_channel(This, channel_num);
    if channel.is_null() {
        hr = IDirectMusicPerformance8_AssignPChannelBlock(
            iface,
            channel_num / 16,
            port,
            0,
        );
        if hr < 0 {
            return hr;
        }
        channel = performance_get_channel(This, channel_num);
        if channel.is_null() {
            return DMUS_E_NOT_FOUND;
        }
    }

    (*channel).midi_group = midi_group;
    (*channel).midi_channel = midi_channel;
    if !(*channel).port.is_null() {
        IDirectMusicPort_Release((*channel).port);
    }
    (*channel).port = port;
    if !(*channel).port.is_null() {
        IDirectMusicPort_AddRef((*channel).port);
    }

    return S_OK;
}
unsafe extern "system" fn performance_PChannelInfo(iface: *mut IDirectMusicPerformance8, channel_num: DWORD, port: *mut *mut IDirectMusicPort, midi_group: *mut DWORD, midi_channel: *mut DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut channel: *mut channel;

    TRACE!("(%p)->(%ld, %p, %p, %p)\n", This, channel_num, port, midi_group, midi_channel);

    channel = performance_get_channel(This, channel_num);
    if channel.is_null() {
        return E_INVALIDARG;
    }
    if !port.is_null() {
        *port = (*channel).port;
        IDirectMusicPort_AddRef(*port);
    }
    if !midi_group.is_null() {
        *midi_group = (*channel).midi_group;
    }
    if !midi_channel.is_null() {
        *midi_channel = (*channel).midi_channel;
    }

    return S_OK;
}

unsafe extern "system" fn performance_DownloadInstrument(
    iface: *mut IDirectMusicPerformance8,
    instrument: *mut IDirectMusicInstrument,
    port_channel: DWORD,
    downloaded: *mut *mut IDirectMusicDownloadedInstrument,
    note_ranges: *mut DMUS_NOTERANGE,
    note_range_count: DWORD,
    mut port: *mut *mut IDirectMusicPort,
    group: *mut DWORD,
    music_channel: *mut DWORD,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut tmp_port: *mut IDirectMusicPort = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if port.is_null() {
        port = core::ptr::addr_of_mut!(tmp_port);
    }
    hr = IDirectMusicPerformance_PChannelInfo((iface).cast(), port_channel, port, group, music_channel);
    if hr < 0 {
        return hr;
    }

    hr = IDirectMusicPort_DownloadInstrument(*port, instrument, downloaded, note_ranges, note_range_count);
    if !tmp_port.is_null() {
        IDirectMusicPort_Release(tmp_port);
    }
    return hr;
}

unsafe extern "system" fn performance_Invalidate(iface: *mut IDirectMusicPerformance8, mtTime: MUSIC_TIME, dwFlags: DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let _ = (This, mtTime, dwFlags);
    return S_OK;
}

unsafe extern "system" fn performance_GetParam(iface: *mut IDirectMusicPerformance8, type_: *const GUID, group: DWORD, index: DWORD, music_time: MUSIC_TIME, next_time: *mut MUSIC_TIME, param: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT;

    if !next_time.is_null() {
        *next_time = 0;
    }

    if (*This).control_segment.is_null() {
        hr = DMUS_E_NOT_FOUND;
    } else {
        hr = IDirectMusicSegment_GetParam((*This).control_segment, type_, group, index, music_time, next_time, param);
    }

    if hr < 0 {
        if (*This).primary_segment.is_null() {
            hr = DMUS_E_NOT_FOUND;
        } else {
            hr = IDirectMusicSegment_GetParam((*This).primary_segment, type_, group, index, music_time, next_time, param);
        }
    }

    return hr;
}
unsafe extern "system" fn performance_SetParam(iface: *mut IDirectMusicPerformance8, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, mtTime: MUSIC_TIME, pParam: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    FIXME!("(%p, %s, %ld, %ld, %ld, %p): stub\n", This, debugstr_dmguid(rguidType), dwGroupBits, dwIndex, mtTime, pParam);
    return S_OK;
}

unsafe extern "system" fn performance_GetGlobalParam(iface: *mut IDirectMusicPerformance8, rguidType: *const GUID, pParam: *mut core::ffi::c_void, dwSize: DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    // Diverges from the C, which copies each value through a NULL `pParam` and copies the
    // whole field whatever `dwSize` the caller's buffer has; it copies at most `dwSize`.
    if pParam.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(rguidType, &raw const GUID_PerfAutoDownload) != false {
        memcpy(pParam, core::ptr::addr_of_mut!((*This).fAutoDownload) as *const core::ffi::c_void, core::cmp::min(core::mem::size_of::<BOOL>(), dwSize as usize));
    }
    if IsEqualGUID!(rguidType, &raw const GUID_PerfMasterGrooveLevel) != false {
        memcpy(pParam, core::ptr::addr_of_mut!((*This).cMasterGrooveLevel) as *const core::ffi::c_void, core::cmp::min(core::mem::size_of::<i8>(), dwSize as usize));
    }
    if IsEqualGUID!(rguidType, &raw const GUID_PerfMasterTempo) != false {
        memcpy(pParam, core::ptr::addr_of_mut!((*This).fMasterTempo) as *const core::ffi::c_void, core::cmp::min(core::mem::size_of::<f32>(), dwSize as usize));
    }
    if IsEqualGUID!(rguidType, &raw const GUID_PerfMasterVolume) != false {
        memcpy(pParam, core::ptr::addr_of_mut!((*This).lMasterVolume) as *const core::ffi::c_void, core::cmp::min(core::mem::size_of::<i32>(), dwSize as usize));
    }

    return S_OK;
}
unsafe extern "system" fn performance_SetGlobalParam(iface: *mut IDirectMusicPerformance8, rguidType: *const GUID, pParam: *mut core::ffi::c_void, dwSize: DWORD) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    TRACE!("(%p, %s, %p, %ld)\n", This, debugstr_dmguid(rguidType), pParam, dwSize);
    // Diverges from the C, which copies from a NULL `pParam` and copies all `dwSize` bytes
    // into a field of at most four, over the rest of the performance; it copies at most the
    // field's size.
    if pParam.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_PerfAutoDownload)) != false {
        memcpy(core::ptr::addr_of_mut!((*This).fAutoDownload) as *mut core::ffi::c_void, pParam, core::cmp::min(dwSize as usize, core::mem::size_of::<BOOL>()));
        TRACE!("=> AutoDownload set to %d\n", (*This).fAutoDownload);
    }
    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_PerfMasterGrooveLevel)) != false {
        memcpy(core::ptr::addr_of_mut!((*This).cMasterGrooveLevel) as *mut core::ffi::c_void, pParam, core::cmp::min(dwSize as usize, core::mem::size_of::<i8>()));
        TRACE!("=> MasterGrooveLevel set to %i\n", (*This).cMasterGrooveLevel as i32);
    }
    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_PerfMasterTempo)) != false {
        memcpy(core::ptr::addr_of_mut!((*This).fMasterTempo) as *mut core::ffi::c_void, pParam, core::cmp::min(dwSize as usize, core::mem::size_of::<f32>()));
        TRACE!("=> MasterTempo set to %f\n", (*This).fMasterTempo as f64);
    }
    if IsEqualGUID!(rguidType, core::ptr::addr_of!(GUID_PerfMasterVolume)) != false {
        memcpy(core::ptr::addr_of_mut!((*This).lMasterVolume) as *mut core::ffi::c_void, pParam, core::cmp::min(dwSize as usize, core::mem::size_of::<i32>()));
        TRACE!("=> MasterVolume set to %li\n", (*This).lMasterVolume);
    }
    return S_OK;
}

unsafe extern "system" fn performance_GetLatencyTime(iface: *mut IDirectMusicPerformance8, ret_time: *mut REFERENCE_TIME) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut current_time: REFERENCE_TIME = 0;
    let mut hr: HRESULT = 0;

    if {
        hr = IDirectMusicPerformance8_GetTime(iface, core::ptr::addr_of_mut!(current_time), core::ptr::null_mut());
        hr
    } >= 0 {
        *ret_time = current_time + (*This).latency_offset;
    }

    return hr;
}

unsafe extern "system" fn performance_GetQueueTime(iface: *mut IDirectMusicPerformance8, prtTime: *mut REFERENCE_TIME) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let _ = prtTime;
    return S_OK;
}

unsafe extern "system" fn performance_AdjustTime(iface: *mut IDirectMusicPerformance8, rtAmount: REFERENCE_TIME) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    return S_OK;
}

unsafe extern "system" fn performance_CloseDown(iface: *mut IDirectMusicPerformance8) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut states: list = list {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
    };
    states = list {
        next: &raw mut states,
        prev: &raw mut states,
    };
    let mut entry: *mut state_entry = core::ptr::null_mut();
    let mut next: *mut state_entry = core::ptr::null_mut();
    let mut msg: DMUS_PMSG = core::mem::zeroed();
    msg.mtTime = -1;
    let mut message_thread: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT;

    FIXME!("(%p): semi-stub\n", This);

    message_thread = (*This).message_thread;
    if !message_thread.is_null() {
        EnterCriticalSection(&raw mut (*This).safe);
        (*This).message_thread = core::ptr::null_mut();
        LeaveCriticalSection(&raw mut (*This).safe);
        WakeConditionVariable(&raw mut (*This).cond);

        WaitForSingleObject(message_thread, INFINITE);
        CloseHandle(message_thread);
    }

    (*This).notification_performance = (FALSE as i32);
    (*This).notification_segment = (FALSE as i32);

    enum_segment_states(This, core::ptr::null_mut(), &raw mut states);
    performance_flush_messages(This, core::ptr::null_mut());

    entry = (states.next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(state_entry, entry) as isize)) as *mut state_entry;
    next = ((*entry).entry.next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(state_entry, entry) as isize)) as *mut state_entry;
    while &raw mut (*entry).entry != &raw mut states {
        hr = segment_state_end_play((*entry).state, iface);
        if hr < 0 {
            ERR!("Failed to stop segment state, hr %#lx\n", hr);
        }

        IDirectMusicSegmentState_Release((*entry).state);
        list_remove(&raw mut (*entry).entry);
        free(entry as *mut core::ffi::c_void);
        entry = next;
        next = ((*entry).entry.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(state_entry, entry) as isize)) as *mut state_entry;
    }

    hr = performance_send_midi_pmsg(
        This,
        &raw mut msg,
        (DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
        (MIDI_SYSTEM_RESET) as BYTE,
        0,
        0,
    );
    if hr < 0 {
        ERR!("Failed to send MIDI_SYSTEM_RESET message, hr %#lx\n", hr);
    }

    performance_set_primary_segment(This, core::ptr::null_mut());
    performance_set_control_segment(This, core::ptr::null_mut());

    if !(*This).master_clock.is_null() {
        IReferenceClock_Release((*This).master_clock);
        (*This).master_clock = core::ptr::null_mut();
    }
    if !(*This).dsound.is_null() {
        IDirectSound_Release((*This).dsound);
        (*This).dsound = core::ptr::null_mut();
    }
    if !(*This).dmusic.is_null() {
        IDirectMusic8_SetDirectSound(((*This).dmusic).cast(), core::ptr::null_mut(), core::ptr::null_mut());
        IDirectMusic8_Release(((*This).dmusic).cast());
        (*This).dmusic = core::ptr::null_mut();
    }
    (*This).audio_paths_enabled = (FALSE as i32);

    return S_OK;
}
unsafe extern "system" fn performance_GetResolvedTime(
    mut iface: *mut IDirectMusicPerformance8,
    mut rtTime: REFERENCE_TIME,
    mut prtResolved: *mut REFERENCE_TIME,
    mut dwTimeResolveFlags: DWORD,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    WINE_FIXME!("(%p, 0x%s, %p, %ld): stub\n", This, wine_dbgstr_longlong(rtTime as ULONGLONG), prtResolved, dwTimeResolveFlags);
    return S_OK;
}

// The island's vtable spells `DMUS_CHORD_KEY *` with bindgen's opaque `DMUS_CHORD_KEY` (dmusici.h's
// typedef of `_DMUS_CHORD_KEY` loses its target through DMUS_CHORD_PARAM), while the prelude
// aliases the real struct. Same pointer either way; the signature has to match the vtable slot.
unsafe extern "system" fn performance_MIDIToMusic(iface: *mut IDirectMusicPerformance8, bMIDIValue: BYTE, pChord: *mut crate::types::DMUS_CHORD_KEY, bPlayMode: BYTE, bChordLevel: BYTE, pwMusicValue: *mut WORD) -> HRESULT {
        let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
        let _ = (bMIDIValue, pChord, bPlayMode, bChordLevel, pwMusicValue, This);


	return S_OK;
}

unsafe extern "system" fn performance_MusicToMIDI(iface: *mut IDirectMusicPerformance8, wMusicValue: WORD, pChord: *mut crate::types::DMUS_CHORD_KEY, bPlayMode: BYTE, bChordLevel: BYTE, pbMIDIValue: *mut BYTE) -> HRESULT {
        let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);


	return S_OK;
}

unsafe extern "system" fn performance_TimeToRhythm(
    iface: *mut IDirectMusicPerformance8,
    mtTime: MUSIC_TIME,
    pTimeSig: *mut DMUS_TIMESIGNATURE,
    pwMeasure: *mut WORD,
    pbBeat: *mut BYTE,
    pbGrid: *mut BYTE,
    pnOffset: *mut i16,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    WINE_FIXME!("(%p, %ld, %p, %p, %p, %p, %p): stub\n", This, mtTime, pTimeSig, pwMeasure, pbBeat, pbGrid, pnOffset);
    return S_OK;
}

unsafe extern "system" fn performance_RhythmToTime(iface: *mut IDirectMusicPerformance8, wMeasure: WORD, bBeat: BYTE, bGrid: BYTE, nOffset: i16, pTimeSig: *mut DMUS_TIMESIGNATURE, pmtTime: *mut MUSIC_TIME) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    FIXME!("(%p, %d, %d, %d, %i, %p, %p): stub\n", This, wMeasure as i32, bBeat as i32, bGrid as i32, nOffset as i32, pTimeSig, pmtTime);
    return S_OK;
}

unsafe extern "system" fn performance_InitAudio(iface: *mut IDirectMusicPerformance8, dmusic: *mut *mut IDirectMusic, dsound: *mut *mut IDirectSound, hwnd: HWND, default_path_type: DWORD, num_channels: DWORD, flags: DWORD, params: *mut DMUS_AUDIOPARAMS) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT = S_OK;

    if flags != 0 { FIXME!("flags parameter not used\n"); }
    if !params.is_null() { FIXME!("params parameter not used\n"); }

    hr = IDirectMusicPerformance8_Init(iface, if !dmusic.is_null() && !(*dmusic).is_null() { dmusic } else { core::ptr::null_mut() }, if !dsound.is_null() { *dsound } else { core::ptr::null_mut() }, hwnd);
    if hr < 0 {
        return hr;
    }

    (*This).audio_paths_enabled = (TRUE as i32);
    if default_path_type != 0 {
        hr = IDirectMusicPerformance8_CreateStandardAudioPath(iface, default_path_type, num_channels, (FALSE) as BOOL, core::ptr::addr_of_mut!((*This).pDefaultPath));
        if hr < 0 {
            IDirectMusicPerformance_CloseDown((iface).cast());
            return hr;
        }
    }

    if !dsound.is_null() && (*dsound).is_null() {
        *dsound = (*This).dsound;
        IDirectSound_AddRef(*dsound);
    }
    if !dmusic.is_null() && (*dmusic).is_null() {
        *dmusic = (*This).dmusic;
        IDirectMusic_AddRef(*dmusic);
    }

    return S_OK;
}

unsafe extern "system" fn performance_PlaySegmentEx(
    iface: *mut IDirectMusicPerformance8,
    source: *mut IUnknown,
    segment_name: *mut WCHAR,
    transition: *mut IUnknown,
    segment_flags: DWORD,
    start_time: INT64,
    segment_state: *mut *mut IDirectMusicSegmentState,
    from: *mut IUnknown,
    audio_path: *mut IUnknown,
) -> HRESULT {
    let primary: BOOL = ((segment_flags & DMUS_SEGF_SECONDARY) == 0) as BOOL;
    let control: BOOL = (segment_flags & DMUS_SEGF_CONTROL) as BOOL;
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut state: *mut IDirectMusicSegmentState = core::ptr::null_mut();
    let mut segment: *mut IDirectMusicSegment = core::ptr::null_mut();
    let mut music_time: MUSIC_TIME = 0;
    let mut hr: HRESULT = 0;

    /* NOTE: The time is in music time unless the DMUS_SEGF_REFTIME flag is set. */
    if segment_flags != 0 {
        FIXME!("flags %#lx not implemented\n", segment_flags);
    }
    if start_time != 0 {
        FIXME!("start_time %I64d not implemented\n", start_time);
    }

    // Diverges from the C, which queries a NULL `source` for its segment.
    if source.is_null() {
        return E_POINTER;
    }

    if { hr = IUnknown_QueryInterface(
        source,
        core::ptr::addr_of!(IID_IDirectMusicSegment),
        core::ptr::addr_of_mut!(segment) as *mut *mut core::ffi::c_void,
    ); hr } < 0
    {
        return hr;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    if primary != 0 {
        performance_set_primary_segment(This, segment);
    }
    if control != 0 {
        performance_set_control_segment(This, segment);
    }

    if { music_time = start_time as MUSIC_TIME; music_time } == 0 && {
        hr = IDirectMusicPerformance8_GetTime(
            iface,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(music_time),
        );
        hr < 0
    } || {
        hr = segment_state_create(
            segment,
            music_time,
            iface,
            core::ptr::addr_of_mut!(state),
        );
        hr < 0
    } {
        if primary != 0 {
            performance_set_primary_segment(This, core::ptr::null_mut());
        }
        if control != 0 {
            performance_set_control_segment(This, core::ptr::null_mut());
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

        IDirectMusicSegment_Release(segment);
        return hr;
    }

    if { hr = segment_state_play(state, iface); hr } < 0 {
        ERR!("Failed to play segment state, hr %#lx\n", hr);
        if primary != 0 {
            performance_set_primary_segment(This, core::ptr::null_mut());
        }
        if control != 0 {
            performance_set_control_segment(This, core::ptr::null_mut());
        }
    } else if !segment_state.is_null() {
        *segment_state = state;
        IDirectMusicSegmentState_AddRef(state);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).safe));

    IDirectMusicSegmentState_Release(state);
    IDirectMusicSegment_Release(segment);
    return hr;
}

unsafe extern "system" fn performance_StopEx(iface: *mut IDirectMusicPerformance8, pObjectToStop: *mut IUnknown, i64StopTime: i64, dwFlags: DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    FIXME!("(%p, %p, 0x%s, %ld): stub\n", This, pObjectToStop, wine_dbgstr_longlong(i64StopTime as ULONGLONG), dwFlags);
    return S_OK;
}

unsafe extern "system" fn performance_ClonePMsg(iface: *mut IDirectMusicPerformance8, msg: *mut DMUS_PMSG, clone: *mut *mut DMUS_PMSG) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut hr: HRESULT;

    if msg.is_null() || clone.is_null() { return E_POINTER; }
    hr = IDirectMusicPerformance8_AllocPMsg(iface, (*msg).dwSize as ULONG, clone);
    if hr < 0 { return hr; }

    memcpy(*clone as *mut core::ffi::c_void, msg as *const core::ffi::c_void, (*msg).dwSize as usize);
    if !(*msg).pTool.is_null() { IDirectMusicTool_AddRef((*msg).pTool); }
    if !(*msg).pGraph.is_null() { IDirectMusicGraph_AddRef((*msg).pGraph as *mut IDirectMusicGraph); }
    if !(*msg).punkUser.is_null() { IUnknown_AddRef((*msg).punkUser); }

    return S_OK;
}

unsafe extern "system" fn performance_CreateAudioPath(iface: *mut IDirectMusicPerformance8, pSourceConfig: *mut IUnknown, fActivate: BOOL, ret_iface: *mut *mut IDirectMusicAudioPath) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut pPath: *mut IDirectMusicAudioPath = core::ptr::null_mut();
    let mut dmo: *mut IDirectMusicObject = core::ptr::null_mut();
    let mut buffer: *mut IDirectSoundBuffer = core::ptr::null_mut();
    let mut primary_buffer: *mut IDirectSoundBuffer = core::ptr::null_mut();
    let mut objDesc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut port_params: DMUS_PORTPARAMS8 = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut format: WAVEFORMATEX = core::mem::zeroed();
    let mut desc: DSBUFFERDESC = core::mem::zeroed();

    if ret_iface.is_null() || pSourceConfig.is_null() {
        return E_POINTER;
    }
    if (*This).audio_paths_enabled == 0 {
        return DMUS_E_AUDIOPATH_INACTIVE;
    }

    hr = IUnknown_QueryInterface(pSourceConfig, core::ptr::addr_of!(IID_IDirectMusicObject), core::ptr::addr_of_mut!(dmo) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = IDirectMusicObject_GetDescriptor(dmo, core::ptr::addr_of_mut!(objDesc));
    IDirectMusicObject_Release(dmo);
    if hr < 0 {
        return hr;
    }

    if IsEqualCLSID!(core::ptr::addr_of!(objDesc.guidClass), core::ptr::addr_of!(CLSID_DirectMusicAudioPathConfig)) == 0 {
        ERR!("Unexpected object class %s for source config.\n", debugstr_dmguid(core::ptr::addr_of_mut!(objDesc.guidClass)));
        return E_INVALIDARG;
    }

    hr = path_config_get_audio_path_params(pSourceConfig, core::ptr::addr_of_mut!(format), core::ptr::addr_of_mut!(desc), core::ptr::addr_of_mut!(port_params));
    if hr < 0 {
        return hr;
    }

    hr = perf_dmport_create(This, core::ptr::addr_of_mut!(port_params));
    if hr < 0 {
        return hr;
    }

    hr = IDirectSound_CreateSoundBuffer((*This).dsound, core::ptr::addr_of_mut!(desc), core::ptr::addr_of_mut!(buffer), core::ptr::null_mut());
    if hr < 0 {
        return DSERR_BUFFERLOST;
    }

    /* Update description for creating primary buffer */
    desc.dwFlags |= DSBCAPS_PRIMARYBUFFER as DWORD;
    desc.dwFlags &= !(DSBCAPS_CTRLFX as DWORD);
    desc.dwBufferBytes = 0 as DWORD;
    desc.lpwfxFormat = core::ptr::null_mut();

    hr = IDirectSound_CreateSoundBuffer((*This).dsound, core::ptr::addr_of_mut!(desc), core::ptr::addr_of_mut!(primary_buffer), core::ptr::null_mut());
    if hr < 0 {
        IDirectSoundBuffer_Release(buffer);
        return DSERR_BUFFERLOST;
    }

    create_dmaudiopath(core::ptr::addr_of!(IID_IDirectMusicAudioPath), core::ptr::addr_of_mut!(pPath) as *mut *mut core::ffi::c_void);
    set_audiopath_perf_pointer(pPath, iface);
    set_audiopath_dsound_buffer(pPath, buffer);
    set_audiopath_primary_dsound_buffer(pPath, primary_buffer);

    *ret_iface = pPath;
    return IDirectMusicAudioPath_Activate(*ret_iface, fActivate);
}

unsafe extern "system" fn performance_CreateStandardAudioPath(
    iface: *mut IDirectMusicPerformance8,
    dwType: DWORD,
    pchannel_count: DWORD,
    fActivate: BOOL,
    ret_iface: *mut *mut IDirectMusicAudioPath,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    let mut pPath: *mut IDirectMusicAudioPath = core::ptr::null_mut();
    let mut desc: DSBUFFERDESC = core::mem::zeroed();
    let mut format: WAVEFORMATEX = core::mem::zeroed();
    let mut params: DMUS_PORTPARAMS = core::mem::zeroed();
    let mut buffer: *mut IDirectSoundBuffer = core::ptr::null_mut();
    let mut primary_buffer: *mut IDirectSoundBuffer = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    if ret_iface.is_null() {
        return E_POINTER;
    }
    if (*This).audio_paths_enabled == 0 {
        return DMUS_E_AUDIOPATH_INACTIVE;
    }

    *ret_iface = core::ptr::null_mut();

    /* Secondary buffer description */
    memset(
        &raw mut format as *mut core::ffi::c_void,
        0 as i32,
        core::mem::size_of::<WAVEFORMATEX>() as usize,
    );
    format.wFormatTag = WAVE_FORMAT_PCM as WORD;
    format.nChannels = 1 as WORD;
    format.nSamplesPerSec = 44000 as DWORD;
    format.nAvgBytesPerSec = (44000 * 2) as DWORD;
    format.nBlockAlign = 2 as WORD;
    format.wBitsPerSample = 16 as WORD;
    format.cbSize = 0 as WORD;

    memset(
        &raw mut desc as *mut core::ffi::c_void,
        0 as i32,
        core::mem::size_of::<DSBUFFERDESC>() as usize,
    );
    desc.dwSize = core::mem::size_of::<DSBUFFERDESC>() as DWORD;
    desc.dwFlags = (DSBCAPS_CTRLFX | DSBCAPS_CTRLVOLUME | DSBCAPS_GLOBALFOCUS) as DWORD;
    desc.dwBufferBytes = DSBSIZE_MIN as DWORD;
    desc.dwReserved = 0 as DWORD;
    desc.lpwfxFormat = &raw mut format as LPWAVEFORMATEX;
    desc.guid3DAlgorithm = GUID_NULL as GUID;

    match dwType {
        DMUS_APATH_DYNAMIC_3D => {
            desc.dwFlags |= (DSBCAPS_CTRL3D | DSBCAPS_CTRLFREQUENCY | DSBCAPS_MUTE3DATMAXDISTANCE) as DWORD;
        }
        DMUS_APATH_DYNAMIC_MONO => {
            desc.dwFlags |= (DSBCAPS_CTRLPAN | DSBCAPS_CTRLFREQUENCY) as DWORD;
        }
        /* normally we have to create 2 buffers (one for music other for reverb)
         * in this case. See msdn
         */
        DMUS_APATH_SHARED_STEREOPLUSREVERB | DMUS_APATH_DYNAMIC_STEREO => {
            desc.dwFlags |= (DSBCAPS_CTRLPAN | DSBCAPS_CTRLFREQUENCY) as DWORD;
            format.nChannels = 2 as WORD;
            format.nBlockAlign = (format.nBlockAlign as u32).wrapping_mul(2 as u32) as WORD;
            format.nAvgBytesPerSec = format.nAvgBytesPerSec.wrapping_mul(2 as DWORD);
        }
        _ => {
            return E_INVALIDARG;
        }
    }

    /* Create a port */
    params.dwSize = core::mem::size_of::<DMUS_PORTPARAMS>() as DWORD;
    params.dwValidParams = (DMUS_PORTPARAMS_CHANNELGROUPS | DMUS_PORTPARAMS_AUDIOCHANNELS) as DWORD;
    params.dwChannelGroups = pchannel_count
        .wrapping_add(15 as DWORD)
        .wrapping_div(16 as DWORD);
    params.dwAudioChannels = format.nChannels as DWORD;
    if ({
        hr = perf_dmport_create(This, &raw mut params);
        hr
    }) < 0
    {
        return hr;
    }

    hr = IDirectSound_CreateSoundBuffer(
        (*This).dsound,
        &raw mut desc as LPCDSBUFFERDESC,
        &raw mut buffer,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return DSERR_BUFFERLOST;
    }

    /* Update description for creating primary buffer */
    desc.dwFlags |= DSBCAPS_PRIMARYBUFFER as DWORD;
    desc.dwFlags &= !(DSBCAPS_CTRLFX as DWORD);
    desc.dwBufferBytes = 0 as DWORD;
    desc.lpwfxFormat = core::ptr::null_mut();

    hr = IDirectSound_CreateSoundBuffer(
        (*This).dsound,
        &raw mut desc as LPCDSBUFFERDESC,
        &raw mut primary_buffer,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        IDirectSoundBuffer_Release(buffer);
        return DSERR_BUFFERLOST;
    }

    create_dmaudiopath(
        &raw const IID_IDirectMusicAudioPath,
        &raw mut pPath as *mut *mut core::ffi::c_void,
    );
    set_audiopath_perf_pointer(pPath, iface);
    set_audiopath_dsound_buffer(pPath, buffer);
    set_audiopath_primary_dsound_buffer(pPath, primary_buffer);

    *ret_iface = pPath;
    return IDirectMusicAudioPath_Activate(*ret_iface, fActivate);
}

unsafe extern "system" fn performance_SetDefaultAudioPath(iface: *mut IDirectMusicPerformance8, audio_path: *mut IDirectMusicAudioPath) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);

    if (*This).audio_paths_enabled == 0 { return DMUS_E_AUDIOPATH_INACTIVE; }

    if !(*This).pDefaultPath.is_null() { IDirectMusicAudioPath_Release((*This).pDefaultPath); }
    (*This).pDefaultPath = audio_path;
    if !(*This).pDefaultPath.is_null() {
        IDirectMusicAudioPath_AddRef((*This).pDefaultPath);
        set_audiopath_perf_pointer((*This).pDefaultPath, iface);
    }

    return S_OK;
}

unsafe extern "system" fn performance_GetDefaultAudioPath(iface: *mut IDirectMusicPerformance8, ret_iface: *mut *mut IDirectMusicAudioPath) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    FIXME!("(%p, %p): semi-stub (%p)\n", This, ret_iface, (*This).pDefaultPath);
    if ret_iface.is_null() {
        return E_POINTER;
    }
    if (*This).audio_paths_enabled == 0 {
        return DMUS_E_AUDIOPATH_INACTIVE;
    }
    *ret_iface = (*This).pDefaultPath;
    if !(*ret_iface).is_null() {
        IDirectMusicAudioPath_AddRef(*ret_iface);
    }
    return S_OK;
}

unsafe extern "system" fn performance_GetParamEx(
    iface: *mut IDirectMusicPerformance8,
    rguidType: *const GUID,
    dwTrackID: DWORD,
    dwGroupBits: DWORD,
    dwIndex: DWORD,
    mtTime: MUSIC_TIME,
    pmtNext: *mut MUSIC_TIME,
    pParam: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicPerformance8(iface);
    WINE_FIXME!("(%p, %s, %ld, %ld, %ld, %ld, %p, %p): stub\n", This, debugstr_dmguid(rguidType), dwTrackID, dwGroupBits, dwIndex, mtTime, pmtNext, pParam);
    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectMusicGraph(iface: *mut IDirectMusicGraph) -> *mut performance {
    return CONTAINING_RECORD!(iface, performance, IDirectMusicGraph_iface);
}

unsafe extern "system" fn performance_graph_QueryInterface(iface: *mut IDirectMusicGraph, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicGraph(iface);
    return IDirectMusicPerformance8_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface), riid, ret_iface);
}

unsafe extern "system" fn performance_graph_AddRef(iface: *mut IDirectMusicGraph) -> ULONG {
    let This: *mut performance = impl_from_IDirectMusicGraph(iface);
    return IDirectMusicPerformance8_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface));
}

unsafe extern "system" fn performance_graph_Release(iface: *mut IDirectMusicGraph) -> ULONG {
    let mut This: *mut performance = impl_from_IDirectMusicGraph(iface);
    return IDirectMusicPerformance8_Release(core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface));
}

unsafe extern "system" fn performance_graph_StampPMsg(iface: *mut IDirectMusicGraph, msg: *mut DMUS_PMSG) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicGraph(iface);
    let mut hr: HRESULT = 0;

    if msg.is_null() {
        return E_POINTER;
    }

    /* FIXME: Implement segment and audio path graphs support */
    if (*This).pToolGraph.is_null() {
        hr = DMUS_S_LAST_TOOL;
    } else {
        hr = IDirectMusicGraph_StampPMsg((*This).pToolGraph, msg);
        if hr < 0 {
            return hr;
        }
    }

    if !(*msg).pGraph.is_null() {
        IDirectMusicTool_Release(((*msg).pGraph).cast());
        (*msg).pGraph = core::ptr::null_mut();
    }

    if hr == DMUS_S_LAST_TOOL {
        let delivery_flags: DWORD = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_TOOL_QUEUE | DMUS_PMSGF_TOOL_ATTIME;
        (*msg).dwFlags &= !delivery_flags;
        (*msg).dwFlags |= DMUS_PMSGF_TOOL_QUEUE;

        if !(*msg).pTool.is_null() {
            IDirectMusicTool_Release((*msg).pTool);
        }
        (*msg).pTool = core::ptr::addr_of_mut!((*This).IDirectMusicTool_iface);
        IDirectMusicTool_AddRef((*msg).pTool);
        return S_OK;
    }

    if hr >= 0 {
        (*msg).pGraph = core::ptr::addr_of_mut!((*This).IDirectMusicGraph_iface);
        IDirectMusicTool_AddRef(((*msg).pGraph).cast());
    }

    return hr;
}
unsafe extern "system" fn performance_graph_InsertTool(iface: *mut IDirectMusicGraph, tool: *mut IDirectMusicTool, channels: *mut DWORD, channels_count: DWORD, index: LONG) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicGraph(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn performance_graph_GetTool(
    mut iface: *mut IDirectMusicGraph,
    mut index: DWORD,
    mut tool: *mut *mut IDirectMusicTool,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicGraph(iface);
    WINE_TRACE!("(%p, %lu, %p)\n", This, index, tool);
    return E_NOTIMPL;
}

unsafe extern "system" fn performance_graph_RemoveTool(iface: *mut IDirectMusicGraph, tool: *mut IDirectMusicTool) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicGraph(iface);
    TRACE!("(%p, %p)\n", This, tool);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IDirectMusicTool(iface: *mut IDirectMusicTool) -> *mut performance {
    return CONTAINING_RECORD!(iface, performance, IDirectMusicTool_iface);
}

unsafe extern "system" fn performance_tool_QueryInterface(iface: *mut IDirectMusicTool, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicTool(iface);
    return IDirectMusicPerformance8_QueryInterface(core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface), riid, ret_iface);
}

unsafe extern "system" fn performance_tool_AddRef(iface: *mut IDirectMusicTool) -> ULONG {
    let This: *mut performance = impl_from_IDirectMusicTool(iface);
    return IDirectMusicPerformance8_AddRef(core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface));
}

unsafe extern "system" fn performance_tool_Release(iface: *mut IDirectMusicTool) -> ULONG {
    let This: *mut performance = impl_from_IDirectMusicTool(iface);
    return IDirectMusicPerformance8_Release(core::ptr::addr_of_mut!((*This).IDirectMusicPerformance8_iface));
}

unsafe extern "system" fn performance_tool_Init(iface: *mut IDirectMusicTool, graph: *mut IDirectMusicGraph) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicTool(iface);
    TRACE!("(%p, %p)\n", This, graph);
    return E_NOTIMPL;
}

unsafe extern "system" fn performance_tool_GetMsgDeliveryType(iface: *mut IDirectMusicTool, type_: *mut DWORD) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicTool(iface);
    *type_ = DMUS_PMSGF_TOOL_IMMEDIATE;
    return S_OK;
}

unsafe extern "system" fn performance_tool_GetMediaTypeArraySize(iface: *mut IDirectMusicTool, size: *mut DWORD) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicTool(iface);
    *size = 0;
    return S_OK;
}
unsafe extern "system" fn performance_tool_GetMediaTypes(
    iface: *mut IDirectMusicTool,
    types: *mut *mut DWORD,
    size: DWORD,
) -> HRESULT {
    let This: *mut performance = impl_from_IDirectMusicTool(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn performance_tool_ProcessPMsg(
    iface: *mut IDirectMusicTool,
    performance: *mut IDirectMusicPerformance,
    msg: *mut DMUS_PMSG,
) -> HRESULT {
    let mut This: *mut performance = impl_from_IDirectMusicTool(iface);
    let mut message: *mut message = message_from_DMUS_PMSG(msg);
    let mut hr: HRESULT = 0;
    TRACE!("(%p, %p, %p)\n", This, performance, msg);
    match (((*msg).dwType) as i32) as u32 {
        DMUS_PMSGT_MIDI => {
            const event_size: UINT = (core::mem::size_of::<DMUS_EVENTHEADER>()
                + core::mem::size_of::<DWORD>()) as UINT;
            let mut desc: DMUS_BUFFERDESC = core::mem::zeroed();
            desc.dwSize = core::mem::size_of::<DMUS_BUFFERDESC>() as DWORD;
            desc.cbBuffer = (2 as DWORD).wrapping_mul(event_size as DWORD);
            let mut midi: *mut DMUS_MIDI_PMSG = msg as *mut DMUS_MIDI_PMSG;
            let mut latency_time: REFERENCE_TIME = 0;
            let mut buffer: *mut IDirectMusicBuffer = core::ptr::null_mut();
            let mut port: *mut IDirectMusicPort = core::ptr::null_mut();
            let mut group: DWORD = 0;
            let mut channel: DWORD = 0;
            let mut value: UINT = 0 as UINT;

            hr = IDirectMusicPerformance_PChannelInfo(
                performance,
                (*msg).dwPChannel,
                core::ptr::addr_of_mut!(port),
                core::ptr::addr_of_mut!(group),
                core::ptr::addr_of_mut!(channel),
            );
            if hr < 0 {
                WARN!("Failed to get message port, hr %#lx\n", hr);
                return DMUS_S_FREE;
            }
            performance_update_latency_time(This, port, core::ptr::addr_of_mut!(latency_time));

            value |= channel as UINT;
            value |= (*midi).bStatus as UINT;
            value |= ((*midi).bByte1 as UINT) << 8;
            value |= ((*midi).bByte2 as UINT) << 16;

            hr = IDirectMusic_CreateMusicBuffer(
                (*This).dmusic,
                core::ptr::addr_of_mut!(desc),
                core::ptr::addr_of_mut!(buffer),
                core::ptr::null_mut(),
            );
            if hr >= 0 {
                if (*msg).rtTime == -(1 as REFERENCE_TIME) {
                    (*msg).rtTime = latency_time;
                }
                hr = IDirectMusicBuffer_PackStructured(buffer, (*msg).rtTime, group, value);
                if hr >= 0 {
                    hr = IDirectMusicPort_PlayBuffer(port, buffer);
                }
                IDirectMusicBuffer_Release(buffer);
            }

            IDirectMusicPort_Release(port);
        }

        DMUS_PMSGT_NOTE => {
            let mut note: *mut DMUS_NOTE_PMSG = msg as *mut DMUS_NOTE_PMSG;

            (*msg).mtTime += (*note).nOffset as i32;

            if ((*note).bFlags as u32 & DMUS_NOTEF_NOTEON as u32) != 0 {
                hr = performance_send_midi_pmsg(
                    This,
                    msg,
                    (DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
                    MIDI_NOTE_ON as BYTE,
                    (*note).bMidiValue,
                    (*note).bVelocity,
                );
                if hr < 0 {
                    WARN!("Failed to translate message to MIDI, hr %#lx\n", hr);
                }

                if (*note).mtDuration != 0 {
                    (*msg).mtTime -= (*note).nOffset as i32;
                    (*msg).mtTime += max!(
                        1,
                        (*note).mtDuration as i32 - 1,
                    );
                    hr = IDirectMusicPerformance8_MusicToReferenceTime(
                        (performance).cast(),
                        (*msg).mtTime,
                        core::ptr::addr_of_mut!((*msg).rtTime),
                    );
                    if hr < 0 {
                        return hr;
                    }
                    (*note).bFlags &= !(DMUS_NOTEF_NOTEON as BYTE);
                    return DMUS_S_REQUEUE;
                }
            }

            hr = performance_send_midi_pmsg(
                This,
                msg,
                (DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
                MIDI_NOTE_OFF as BYTE,
                (*note).bMidiValue,
                0 as BYTE,
            );
            if hr < 0 {
                WARN!("Failed to translate message to MIDI, hr %#lx\n", hr);
            }
        }

        DMUS_PMSGT_CURVE => {
            let mut curve: *mut DMUS_CURVE_PMSG = msg as *mut DMUS_CURVE_PMSG;

            (*msg).mtTime += (*curve).nOffset as i32;
            match ((*curve).bType as i32) as u32 {
                DMUS_CURVET_CCCURVE => {
                    hr = performance_send_midi_pmsg(
                        This,
                        msg,
                        (DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
                        MIDI_CONTROL_CHANGE as BYTE,
                        (*curve).bCCData,
                        (*curve).nStartValue as BYTE,
                    );
                    if hr < 0 {
                        WARN!("Failed to translate message to MIDI, hr %#lx\n", hr);
                    }
                }
                DMUS_CURVET_RPNCURVE
                | DMUS_CURVET_NRPNCURVE
                | DMUS_CURVET_MATCURVE
                | DMUS_CURVET_PATCURVE
                | DMUS_CURVET_PBCURVE => {
                    FIXME!("Unhandled curve type %#x\n", (*curve).bType as i32);
                }
                _ => {
                    WARN!("Invalid curve type %#x\n", (*curve).bType as i32);
                }
            }
        }

        DMUS_PMSGT_PATCH => {
            let mut patch: *mut DMUS_PATCH_PMSG = msg as *mut DMUS_PATCH_PMSG;

            hr = performance_send_midi_pmsg(
                This,
                msg,
                (DMUS_PMSGF_REFTIME | DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
                MIDI_CONTROL_CHANGE as BYTE,
                MIDI_CC_BANK_MSB as BYTE,
                (*patch).byMSB,
            );
            if hr < 0 {
                WARN!("Failed to translate message to MIDI, hr %#lx\n", hr);
            }

            hr = performance_send_midi_pmsg(
                This,
                msg,
                (DMUS_PMSGF_REFTIME | DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
                MIDI_CONTROL_CHANGE as BYTE,
                MIDI_CC_BANK_LSB as BYTE,
                (*patch).byLSB,
            );
            if hr < 0 {
                WARN!("Failed to translate message to MIDI, hr %#lx\n", hr);
            }

            hr = performance_send_midi_pmsg(
                This,
                msg,
                (DMUS_PMSGF_REFTIME | DMUS_PMSGF_MUSICTIME | DMUS_PMSGF_TOOL_IMMEDIATE) as UINT,
                MIDI_PROGRAM_CHANGE as BYTE,
                (*patch).byInstrument,
                0 as BYTE,
            );
            if hr < 0 {
                WARN!("Failed to translate message to MIDI, hr %#lx\n", hr);
            }
        }

        DMUS_PMSGT_NOTIFICATION => {
            let mut notif: *mut DMUS_NOTIFICATION_PMSG = msg as *mut DMUS_NOTIFICATION_PMSG;
            let mut previous: *mut message = core::ptr::null_mut();
            let mut enabled: BOOL = (FALSE) as BOOL;

            if IsEqualGUID!(
                core::ptr::addr_of_mut!((*notif).guidNotificationType),
                core::ptr::addr_of!(GUID_NOTIFICATION_PERFORMANCE),
            ) != false
            {
                enabled = (*This).notification_performance;
            }
            if IsEqualGUID!(
                core::ptr::addr_of_mut!((*notif).guidNotificationType),
                core::ptr::addr_of!(GUID_NOTIFICATION_SEGMENT),
            ) != false
            {
                enabled = (*This).notification_segment;
            }
            if enabled == 0 {
                return DMUS_S_FREE;
            }

            if ((*msg).dwFlags & DMUS_PMSGF_TOOL_IMMEDIATE as DWORD) != 0 {
                /* re-send the message for queueing at the expected time */
                (*msg).dwFlags &= !(DMUS_PMSGF_TOOL_IMMEDIATE as DWORD);
                (*msg).dwFlags |= DMUS_PMSGF_TOOL_ATTIME as DWORD;

                hr = IDirectMusicPerformance8_SendPMsg((performance).cast(), msg);
                if hr < 0 {
                    ERR!("Failed to send notification message, hr %#lx\n", hr);
                    return DMUS_S_FREE;
                }

                return S_OK;
            }

            list_add_tail(
                core::ptr::addr_of_mut!((*This).notifications),
                core::ptr::addr_of_mut!((*message).entry),
            );

            /* discard old notification messages */
            loop {
                previous = (list_head(core::ptr::addr_of_mut!((*This).notifications))
                    as *mut u8)
                    .offset(-(core::mem::offset_of!(message, entry) as isize))
                    as *mut message;
                if (*This).notification_timeout <= (0 as REFERENCE_TIME) {
                    break; /* negative values may be used to keep everything */
                }
                if (*message).msg.rtTime - (*previous).msg.rtTime <= (*This).notification_timeout {
                    break;
                }
                list_remove(core::ptr::addr_of_mut!((*previous).entry));
                list_init(core::ptr::addr_of_mut!((*previous).entry));
                hr = IDirectMusicPerformance_FreePMsg(
                    performance,
                    core::ptr::addr_of_mut!((*previous).msg),
                );
                if !(hr >= 0) {
                    break;
                }
            }

            SetEvent((*This).notification_event);
            return S_OK;
        }

        DMUS_PMSGT_WAVE => {
            hr = IDirectSoundBuffer_Play(
                (*msg).punkUser as *mut IDirectSoundBuffer,
                0 as DWORD,
                0 as DWORD,
                0 as DWORD,
            );
            if hr < 0 {
                WARN!("Failed to play wave buffer, hr %#lx\n", hr);
            }
        }

        __c if __c == DMUS_PMSGT_INTERNAL_SEGMENT_TICK as u32 => {
            (*msg).rtTime += 10000000 as REFERENCE_TIME;
            (*msg).dwFlags &= !(DMUS_PMSGF_MUSICTIME as DWORD);

            /* re-send the tick message until segment_state_tick returns S_FALSE */
            hr = segment_state_tick(
                (*msg).punkUser as *mut IDirectMusicSegmentState,
                performance as *mut IDirectMusicPerformance8,
            );
            if hr < 0 {
                ERR!("Failed to tick segment state %p, hr %#lx\n", (*msg).punkUser, hr);
            } else if hr == S_FALSE {
                return DMUS_S_FREE; /* done ticking */
            } else {
                hr = IDirectMusicPerformance_SendPMsg(performance, msg);
                if hr < 0 {
                    ERR!("Failed to queue tick for segment state %p, hr %#lx\n", (*msg).punkUser, hr);
                }
            }

            return S_OK;
        }

        __c if __c == DMUS_PMSGT_INTERNAL_SEGMENT_END as u32 => {
            hr = segment_state_end_play(
                (*msg).punkUser as *mut IDirectMusicSegmentState,
                performance as *mut IDirectMusicPerformance8,
            );
            if hr < 0 {
                WARN!("Failed to end segment state %p, hr %#lx\n", (*msg).punkUser, hr);
            }
        }

        _ => {
            FIXME!("Unhandled message type %#lx\n", (*msg).dwType);
        }
    }

    return DMUS_S_FREE;
}

unsafe extern "system" fn performance_tool_Flush(
    mut iface: *mut IDirectMusicTool,
    mut performance: *mut IDirectMusicPerformance,
    mut msg: *mut DMUS_PMSG,
    mut time: REFERENCE_TIME,
) -> HRESULT {
    let mut This = impl_from_IDirectMusicTool(iface);
    WINE_FIXME!("(%p, %p, %p, %I64d): stub\n", This, performance, msg, time);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmperformance(iid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut performance = ::core::ptr::null_mut::<performance>();
    let mut hr: HRESULT = 0;

    *ret_iface = core::ptr::null_mut();
    obj = calloc(1 as size_t, core::mem::size_of::<performance>() as size_t) as *mut performance;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicPerformance8_iface.lpVtbl =
        &raw const performance_vtbl as *const IDirectMusicPerformance8Vtbl;
    (*obj).IDirectMusicGraph_iface.lpVtbl =
        &raw const performance_graph_vtbl as *const IDirectMusicGraphVtbl;
    (*obj).IDirectMusicTool_iface.lpVtbl =
        &raw const performance_tool_vtbl as *const IDirectMusicToolVtbl;
    (*obj).ref_ = 1 as LONG;

    (*obj).pDefaultPath = ::core::ptr::null_mut::<IDirectMusicAudioPath>();
    InitializeCriticalSectionEx(
        &raw mut (*obj).safe,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*obj).safe.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": performance->safe\0").as_ptr() as *const u8 as *const ::core::ffi::c_char as DWORD_PTR;
    wine_rb_init(
        &raw mut (*obj).channel_blocks,
        Some(
            channel_block_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
    );

    list_init(&raw mut (*obj).messages);
    list_init(&raw mut (*obj).notifications);

    (*obj).latency_offset = 50 as REFERENCE_TIME;
    (*obj).dwBumperLength = 50 as DWORD; /* 50 ms default */
    (*obj).dwPrepareTime = 1000 as DWORD; /* 1000 ms default */

    hr = IDirectMusicPerformance8_QueryInterface(
        &raw mut (*obj).IDirectMusicPerformance8_iface,
        iid,
        ret_iface,
    );
    IDirectMusicPerformance_Release((&raw mut (*obj).IDirectMusicPerformance8_iface).cast());
    return hr;
}

unsafe extern "C" fn unsafe_impl_from_IDirectMusicPerformance8(
    iface: *mut IDirectMusicPerformance8,
) -> *mut performance {
    if (*iface).lpVtbl != &raw const performance_vtbl {
        return core::ptr::null_mut();
    }
    return (iface as *mut u8).sub(core::mem::offset_of!(performance, IDirectMusicPerformance8_iface)) as *mut performance;
}
#[no_mangle]
pub unsafe extern "C" fn performance_get_dsound(iface: *mut IDirectMusicPerformance8, dsound: *mut *mut IDirectSound) -> HRESULT {
    let This: *mut performance = unsafe_impl_from_IDirectMusicPerformance8(iface);
    if This.is_null() || {
        *dsound = (*This).dsound;
        (*dsound).is_null()
    } {
        return E_FAIL;
    }
    IDirectSound_AddRef(*dsound);
    return S_OK;
}

// COM vtable tables — generated from performance.c by vtbl_gen.py
/// performance.c:1851 `static const IDirectMusicPerformance8Vtbl performance_vtbl`  (slot order: rust:types_amd64.rs)
pub static performance_vtbl: IDirectMusicPerformance8Vtbl = IDirectMusicPerformance8Vtbl {
    QueryInterface: Some(performance_QueryInterface),
    AddRef: Some(performance_AddRef),
    Release: Some(performance_Release),
    Init: Some(performance_Init),
    PlaySegment: Some(performance_PlaySegment),
    Stop: Some(performance_Stop),
    GetSegmentState: Some(performance_GetSegmentState),
    SetPrepareTime: Some(performance_SetPrepareTime),
    GetPrepareTime: Some(performance_GetPrepareTime),
    SetBumperLength: Some(performance_SetBumperLength),
    GetBumperLength: Some(performance_GetBumperLength),
    SendPMsg: Some(performance_SendPMsg),
    MusicToReferenceTime: Some(performance_MusicToReferenceTime),
    ReferenceToMusicTime: Some(performance_ReferenceToMusicTime),
    IsPlaying: Some(performance_IsPlaying),
    GetTime: Some(performance_GetTime),
    AllocPMsg: Some(performance_AllocPMsg),
    FreePMsg: Some(performance_FreePMsg),
    GetGraph: Some(performance_GetGraph),
    SetGraph: Some(performance_SetGraph),
    SetNotificationHandle: Some(performance_SetNotificationHandle),
    GetNotificationPMsg: Some(performance_GetNotificationPMsg),
    AddNotificationType: Some(performance_AddNotificationType),
    RemoveNotificationType: Some(performance_RemoveNotificationType),
    AddPort: Some(performance_AddPort),
    RemovePort: Some(performance_RemovePort),
    AssignPChannelBlock: Some(performance_AssignPChannelBlock),
    AssignPChannel: Some(performance_AssignPChannel),
    PChannelInfo: Some(performance_PChannelInfo),
    DownloadInstrument: Some(performance_DownloadInstrument),
    Invalidate: Some(performance_Invalidate),
    GetParam: Some(performance_GetParam),
    SetParam: Some(performance_SetParam),
    GetGlobalParam: Some(performance_GetGlobalParam),
    SetGlobalParam: Some(performance_SetGlobalParam),
    GetLatencyTime: Some(performance_GetLatencyTime),
    GetQueueTime: Some(performance_GetQueueTime),
    AdjustTime: Some(performance_AdjustTime),
    CloseDown: Some(performance_CloseDown),
    GetResolvedTime: Some(performance_GetResolvedTime),
    MIDIToMusic: Some(performance_MIDIToMusic),
    MusicToMIDI: Some(performance_MusicToMIDI),
    TimeToRhythm: Some(performance_TimeToRhythm),
    RhythmToTime: Some(performance_RhythmToTime),
    InitAudio: Some(performance_InitAudio),
    PlaySegmentEx: Some(performance_PlaySegmentEx),
    StopEx: Some(performance_StopEx),
    ClonePMsg: Some(performance_ClonePMsg),
    CreateAudioPath: Some(performance_CreateAudioPath),
    CreateStandardAudioPath: Some(performance_CreateStandardAudioPath),
    SetDefaultAudioPath: Some(performance_SetDefaultAudioPath),
    GetDefaultAudioPath: Some(performance_GetDefaultAudioPath),
    GetParamEx: Some(performance_GetParamEx),
};

/// performance.c:1993 `static const IDirectMusicGraphVtbl performance_graph_vtbl`  (slot order: rust:types_amd64.rs)
pub static performance_graph_vtbl: IDirectMusicGraphVtbl = IDirectMusicGraphVtbl {
    QueryInterface: Some(performance_graph_QueryInterface),
    AddRef: Some(performance_graph_AddRef),
    Release: Some(performance_graph_Release),
    StampPMsg: Some(performance_graph_StampPMsg),
    InsertTool: Some(performance_graph_InsertTool),
    GetTool: Some(performance_graph_GetTool),
    RemoveTool: Some(performance_graph_RemoveTool),
};

/// performance.c:2265 `static const IDirectMusicToolVtbl performance_tool_vtbl`  (slot order: rust:types_amd64.rs)
pub static performance_tool_vtbl: IDirectMusicToolVtbl = IDirectMusicToolVtbl {
    QueryInterface: Some(performance_tool_QueryInterface),
    AddRef: Some(performance_tool_AddRef),
    Release: Some(performance_tool_Release),
    Init: Some(performance_tool_Init),
    GetMsgDeliveryType: Some(performance_tool_GetMsgDeliveryType),
    GetMediaTypeArraySize: Some(performance_tool_GetMediaTypeArraySize),
    GetMediaTypes: Some(performance_tool_GetMediaTypes),
    ProcessPMsg: Some(performance_tool_ProcessPMsg),
    Flush: Some(performance_tool_Flush),
};
