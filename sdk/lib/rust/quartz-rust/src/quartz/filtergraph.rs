use crate::quartz::filesource::get_media_type;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_004CA9D808C3: [u16; 5] = [0x0025u16, 0x0030, 0x0034, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_198CBA6FAE0A: [u16; 21] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0071, 0x007A, 0x005F, 0x0067, 0x0072,
    0x0061, 0x0070, 0x0068, 0x005F, 0x0077, 0x006F, 0x0072, 0x006B, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_44F07AD45051: [u16; 7] = [0x0052u16, 0x0065, 0x0061, 0x0064, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_85C71A063E92: [u16; 8] = [0x0025u16, 0x0073, 0x0020, 0x0025, 0x0030, 0x0034, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_B5B0A80B585D: [u16; 13] = [
    0x0046u16, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut message_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const message_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut message_thread: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut message_thread_ret: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut message_thread_id: DWORD = 0;

static mut message_thread_refcount: ::core::ffi::c_uint = 0;

pub const MAX_ITF_CACHE_ENTRIES: usize = 3;



pub static mut message_cs_debug: RTL_CRITICAL_SECTION_DEBUG = unsafe { core::mem::zeroed() };

#[repr(C)]
pub struct filter_create_params {
    pub hr: HRESULT,
    pub moniker: *mut IMoniker,
    pub filter: *mut IBaseFilter,
}

#[repr(C)]
pub struct media_event {
    pub entry: list,
    pub code: LONG,
    pub param1: LONG_PTR,
    pub param2: LONG_PTR,
}

#[repr(C)]
pub struct _ITF_CACHE_ENTRY {
    pub riid: *const IID,
    pub filter: *mut IBaseFilter,
    pub iface: *mut IUnknown,
}
pub type ITF_CACHE_ENTRY = _ITF_CACHE_ENTRY;

#[repr(C)]
pub struct filter {
    pub entry: list,
    pub filter: *mut IBaseFilter,
    pub seeking: *mut IMediaSeeking,
    pub name: *mut WCHAR,
    pub sorting: BOOL,
}

#[repr(C)]
pub struct emulated_fullscreen_state {
    pub auto_show: LONG,
    pub cursor_hidden: LONG,
    pub source_left: LONG,
    pub source_top: LONG,
    pub source_width: LONG,
    pub source_height: LONG,
    pub dest_left: LONG,
    pub dest_top: LONG,
    pub dest_width: LONG,
    pub dest_height: LONG,
    pub using_default_source: BOOL,
    pub using_default_dest: BOOL,
    pub restore_left: LONG,
    pub restore_top: LONG,
    pub restore_width: LONG,
    pub restore_height: LONG,
    pub style: LONG,
    pub style_ex: LONG,
    pub owner: OAHWND,
    pub drain: OAHWND,
}

// NOTE: C bitfields are emitted as individual u32 fields (no Rust bitfields).
#[repr(C)]
pub struct filter_graph {
    pub IUnknown_inner: IUnknown,
    pub IFilterGraph2_iface: IFilterGraph2,
    pub IMediaControl_iface: IMediaControl,
    pub IMediaSeeking_iface: IMediaSeeking,
    pub IBasicAudio_iface: IBasicAudio,
    pub IBasicVideo2_iface: IBasicVideo2,
    pub IVideoWindow_iface: IVideoWindow,
    pub IMediaEventEx_iface: IMediaEventEx,
    pub IMediaFilter_iface: IMediaFilter,
    pub IMediaEventSink_iface: IMediaEventSink,
    pub IGraphConfig_iface: IGraphConfig,
    pub IMediaPosition_iface: IMediaPosition,
    pub IObjectWithSite_iface: IObjectWithSite,
    pub IGraphVersion_iface: IGraphVersion,
    pub IVideoFrameStep_iface: IVideoFrameStep,

    pub outer_unk: *mut IUnknown,
    pub ref_: LONG,
    pub punkFilterMapper2: *mut IUnknown,

    pub filters: list,
    pub name_index: u32,

    pub state: FILTER_STATE,
    pub async_run_work: *mut TP_WORK,

    pub refClock: *mut IReferenceClock,
    pub refClockProvider: *mut IBaseFilter,

    pub event_cs: CRITICAL_SECTION,
    pub media_events: list,
    pub media_event_handle: HANDLE,
    pub media_event_window: HWND,
    pub media_event_message: UINT,
    pub media_event_lparam: LPARAM,
    pub hEventCompletion: HANDLE,
    pub CompletionStatus: i32,
    pub nRenderers: i32,
    pub EcCompleteCount: i32,
    pub HandleEcComplete: i32,
    pub HandleEcRepaint: i32,
    pub HandleEcClockChanged: i32,
    /// `unsigned int media_events_disabled : 1;` -- its own unit (a non-bitfield follows).
    pub _bitfield_1: u32,

    pub cs: CRITICAL_SECTION,
    pub ItfCacheEntries: [ITF_CACHE_ENTRY; MAX_ITF_CACHE_ENTRIES],
    pub nItfCacheEntries: i32,
    pub defaultclock: BOOL,
    pub timeformatseek: GUID,
    pub pSite: *mut IUnknown,
    pub version: LONG,

    pub stream_start: i64,
    pub stream_elapsed: i64,
    pub stream_stop: i64,
    pub current_pos: i64,

    pub hwnd_drain: OAHWND,
    pub fs_state: emulated_fullscreen_state,

    /// `needs_async_run : 1; threaded : 1; in_emulated_fs_mode : 1;` share one unsigned int,
    /// bits 0, 1, 2 in declaration order, as the C lays them out.
    pub _bitfield_2: u32,
}

macro_rules! c_bit {
    ($get:ident, $set:ident, $unit:ident, $bit:expr) => {
        #[inline]
        pub fn $get(&self) -> u32 {
            (self.$unit >> $bit) & 1
        }
        #[inline]
        pub fn $set(&mut self, v: u32) {
            self.$unit = (self.$unit & !(1 << $bit)) | ((v & 1) << $bit);
        }
    };
}

impl filter_graph {
    c_bit!(media_events_disabled, set_media_events_disabled, _bitfield_1, 0);
    c_bit!(needs_async_run, set_needs_async_run, _bitfield_2, 0);
    c_bit!(threaded, set_threaded, _bitfield_2, 1);
    c_bit!(in_emulated_fs_mode, set_in_emulated_fs_mode, _bitfield_2, 2);
}

#[repr(C)]
pub struct enum_filters {
    pub IEnumFilters_iface: IEnumFilters,
    pub ref_: LONG,
    pub graph: *mut filter_graph,
    pub version: LONG,
    pub cursor: *mut list,
}

pub type fnFoundSeek = Option<unsafe extern "system" fn(
    This: *mut filter_graph,
    arg1: *mut IMediaSeeking,
    arg2: DWORD_PTR,
) -> HRESULT>;

unsafe extern "C" fn impl_from_IEnumFilters(mut iface: *mut IEnumFilters) -> *mut enum_filters {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(enum_filters, IEnumFilters_iface)) as *mut enum_filters;
}

unsafe extern "system" fn EnumFilters_QueryInterface(iface: *mut IEnumFilters, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let enum_filters = impl_from_IEnumFilters(iface);

    if IsEqualGUID!(iid, &raw const IID_IUnknown) != false || IsEqualGUID!(iid, &raw const IID_IEnumFilters) != false
    {
        *out = iface as *mut core::ffi::c_void;
        IEnumFilters_AddRef(*out as *mut IEnumFilters);
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", qzdebugstr_guid(iid as *const GUID));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn EnumFilters_AddRef(iface: *mut IEnumFilters) -> ULONG {
    let enum_filters: *mut enum_filters = impl_from_IEnumFilters(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*enum_filters).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}

unsafe extern "system" fn EnumFilters_Release(iface: *mut IEnumFilters) -> ULONG {
    let enum_filters: *mut enum_filters = impl_from_IEnumFilters(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enum_filters).ref_)) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", enum_filters, ref_0);
    if ref_0 == 0 {
        IUnknown_Release((*(*enum_filters).graph).outer_unk);
        free((enum_filters).cast());
    }
    return ref_0;
}
unsafe extern "system" fn EnumFilters_Next(
    mut iface: *mut IEnumFilters,
    mut count: ULONG,
    mut filters: *mut *mut IBaseFilter,
    mut fetched: *mut ULONG,
) -> HRESULT {
    let mut enum_filters: *mut enum_filters = impl_from_IEnumFilters(iface);
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    WINE_TRACE!("enum_filters %p, count %lu, filters %p, fetched %p.\n", enum_filters, count, filters, fetched);
    if (*enum_filters).version != (*(*enum_filters).graph).version {
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    if filters.is_null() {
        return E_POINTER;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        let mut filter: *mut filter = ((*enum_filters).cursor as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(filter, entry) as ::core::ffi::c_ulonglong as isize),
        ) as *mut filter;
        if (*enum_filters).cursor.is_null() {
            break;
        }
        *filters.offset(i as isize) = (*filter).filter;
        IBaseFilter_AddRef(*filters.offset(i as isize));
        (*enum_filters).cursor = list_next(
            core::ptr::addr_of_mut!((*(*enum_filters).graph).filters),
            (*enum_filters).cursor,
        );
        i = i.wrapping_add(1);
    }
    if !fetched.is_null() {
        *fetched = i as ULONG;
    }
    return if i == count { S_OK } else { S_FALSE };
}

unsafe extern "system" fn EnumFilters_Skip(iface: *mut IEnumFilters, mut count: ULONG) -> HRESULT {
    let enum_filters: *mut enum_filters = impl_from_IEnumFilters(iface);
    TRACE!(
        "enum_filters {:p}, count {}.\n",
        enum_filters,
        count
    );
    if (*enum_filters).version != (*(*enum_filters).graph).version {
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    if (*enum_filters).cursor.is_null() {
        return E_INVALIDARG;
    }
    loop {
        let fresh21 = count;
        count = count.wrapping_sub(1);
        if !(fresh21 != 0) {
            break;
        }
        (*enum_filters).cursor = list_next(
            &raw mut (*(*enum_filters).graph).filters,
            (*enum_filters).cursor,
        );
        if (*enum_filters).cursor.is_null() {
            return if count != 0 { S_FALSE } else { S_OK };
        }
    }
    return S_OK;
}
unsafe extern "system" fn EnumFilters_Reset(iface: *mut IEnumFilters) -> HRESULT {
    let enum_filters: *mut enum_filters = impl_from_IEnumFilters(iface);

    (*enum_filters).cursor = list_head(&raw mut (*(*enum_filters).graph).filters);
    (*enum_filters).version = (*(*enum_filters).graph).version;
    return S_OK;
}

unsafe extern "system" fn EnumFilters_Clone(iface: *mut IEnumFilters, out: *mut *mut IEnumFilters) -> HRESULT {
    let mut enum_filters: *mut enum_filters = impl_from_IEnumFilters(iface);

    return create_enum_filters((*enum_filters).graph, (*enum_filters).cursor, out);
}

unsafe extern "C" fn create_enum_filters(graph: *mut filter_graph, cursor: *mut list, out: *mut *mut IEnumFilters) -> HRESULT {
    let mut enum_filters: *mut enum_filters = core::ptr::null_mut();
    enum_filters = malloc(core::mem::size_of::<enum_filters>() as usize) as *mut enum_filters;
    if enum_filters.is_null() {
        return E_OUTOFMEMORY;
    }
    (*enum_filters).IEnumFilters_iface.lpVtbl = core::ptr::addr_of!(EnumFilters_vtbl);
    (*enum_filters).ref_ = 1;
    (*enum_filters).cursor = cursor;
    (*enum_filters).graph = graph;
    IUnknown_AddRef((*graph).outer_unk);
    (*enum_filters).version = (*graph).version;

    *out = core::ptr::addr_of_mut!((*enum_filters).IEnumFilters_iface);
    return S_OK;
}

unsafe extern "C" fn queue_media_event(
    mut graph: *mut filter_graph,
    mut code: LONG,
    mut param1: LONG_PTR,
    mut param2: LONG_PTR,
) -> BOOL {
    let mut event: *mut media_event = core::ptr::null_mut();
    event = malloc(core::mem::size_of::<media_event>() as size_t) as *mut media_event;
    if event.is_null() {
        return (FALSE) as BOOL;
    }
    (*event).code = code;
    (*event).param1 = param1;
    (*event).param2 = param2;
    list_add_tail(core::ptr::addr_of_mut!((*graph).media_events), core::ptr::addr_of_mut!((*event).entry));

    SetEvent((*graph).media_event_handle);
    if !(*graph).media_event_window.is_null() {
        PostMessageW(
            (*graph).media_event_window,
            (*graph).media_event_message,
            0 as WPARAM,
            (*graph).media_event_lparam,
        );
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn flush_media_events(graph: *mut filter_graph) {
    let mut cursor: *mut list = ::core::ptr::null_mut::<list>();
    loop {
        cursor = list_head(core::ptr::addr_of_mut!((*graph).media_events));
        if cursor.is_null() {
            break;
        }
        let event: *mut media_event = (cursor as *mut u8)
            .sub(core::mem::offset_of!(media_event, entry)) as *mut media_event;
        list_remove(core::ptr::addr_of_mut!((*event).entry));
        free(event as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut filter_graph {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(filter_graph, IUnknown_inner)) as *mut filter_graph;
}

unsafe extern "system" fn FilterGraphInner_QueryInterface(iface: *mut IUnknown, riid: *const IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut filter_graph = impl_from_IUnknown(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IFilterGraph), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IFilterGraph2), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IGraphBuilder), riid) != false
    {
        *ppvObj = core::ptr::addr_of_mut!((*This).IFilterGraph2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMediaControl), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IMediaControl_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMediaSeeking), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IBasicAudio), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IBasicAudio_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IBasicVideo), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IBasicVideo2), riid) != false
    {
        *ppvObj = core::ptr::addr_of_mut!((*This).IBasicVideo2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IVideoWindow), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IVideoWindow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMediaEvent), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IMediaEventEx), riid) != false
    {
        *ppvObj = core::ptr::addr_of_mut!((*This).IMediaEventEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMediaFilter), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IPersist), riid) != false
    {
        *ppvObj = core::ptr::addr_of_mut!((*This).IMediaFilter_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMediaEventSink), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IMediaEventSink_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IGraphConfig), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IGraphConfig_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMediaPosition), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IMediaPosition_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IObjectWithSite), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IObjectWithSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IFilterMapper), riid) != false {
        return IUnknown_QueryInterface((*This).punkFilterMapper2, riid, ppvObj);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IFilterMapper2), riid) != false {
        return IUnknown_QueryInterface((*This).punkFilterMapper2, riid, ppvObj);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IFilterMapper3), riid) != false {
        return IUnknown_QueryInterface((*This).punkFilterMapper2, riid, ppvObj);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IGraphVersion), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IGraphVersion_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IVideoFrameStep), riid) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IVideoFrameStep_iface) as *mut core::ffi::c_void;
    } else {
        *ppvObj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn FilterGraphInner_AddRef(iface: *mut IUnknown) -> ULONG {
    let graph: *mut filter_graph = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*graph).ref_)) as ULONG;

    return refcount;
}
unsafe extern "system" fn FilterGraphInner_Release(iface: *mut IUnknown) -> ULONG {
    let mut This: *mut filter_graph = impl_from_IUnknown(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    let mut cursor: *mut list = core::ptr::null_mut::<list>();

    if refcount == 0 {
        let mut i: c_int = 0;

        (*This).ref_ = 1 as LONG; /* guard against reentrancy (aggregation). */

        IMediaControl_Stop(core::ptr::addr_of_mut!((*This).IMediaControl_iface));

        loop {
            cursor = list_head(core::ptr::addr_of_mut!((*This).filters));
            if cursor.is_null() {
                break;
            }
            let mut filter: *mut filter = (cursor as *mut u8)
                .sub(core::mem::offset_of!(filter, entry)) as *mut filter;

            IFilterGraph2_RemoveFilter(core::ptr::addr_of_mut!((*This).IFilterGraph2_iface), (*filter).filter);
        }

        if !(*This).refClock.is_null() {
            IReferenceClock_Release((*This).refClock);
        }

        i = 0 as c_int;
        while i < (*This).nItfCacheEntries {
            if !(*This).ItfCacheEntries[i as usize].iface.is_null() {
                IUnknown_Release((*This).ItfCacheEntries[i as usize].iface);
            }
            i += 1;
        }

        IUnknown_Release((*This).punkFilterMapper2);

        if !(*This).pSite.is_null() {
            IUnknown_Release((*This).pSite);
        }

        flush_media_events(This);
        CloseHandle((*This).media_event_handle);
        CloseHandle((*This).hEventCompletion);

        EnterCriticalSection(core::ptr::addr_of_mut!(message_cs));
        if (*This).threaded() as c_int != 0 && {
            message_thread_refcount = message_thread_refcount.wrapping_sub(1);
            message_thread_refcount == 0
        } {
            PostThreadMessageW(
                message_thread_id,
                (WM_USER + 1) as UINT,
                0 as WPARAM,
                0 as LPARAM,
            );
            WaitForSingleObject(message_thread, INFINITE as DWORD);
            CloseHandle(message_thread);
            CloseHandle(message_thread_ret);
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(message_cs));

        (*(*This).event_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).event_cs));
        (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).cs));
        free(This as *mut c_void);
    }
    return refcount;
}

unsafe extern "C" fn impl_from_IFilterGraph2(iface: *mut IFilterGraph2) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IFilterGraph2_iface);
}

unsafe extern "system" fn FilterGraph2_QueryInterface(iface: *mut IFilterGraph2, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn FilterGraph2_AddRef(iface: *mut IFilterGraph2) -> ULONG {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn FilterGraph2_Release(iface: *mut IFilterGraph2) -> ULONG {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "C" fn find_filter_by_name(graph: *mut filter_graph, name: *const WCHAR) -> *mut IBaseFilter {
    let mut filter: *mut filter = core::ptr::null_mut();
    filter = ((*graph).filters.next as *mut u8)
        .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        if wcscmp((*filter).name, name) == 0 {
            return (*filter).filter;
        }
        filter = ((*filter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn has_output_pins(filter: *mut IBaseFilter) -> BOOL {
    let mut enumpins: *mut IEnumPins = core::ptr::null_mut();
    let mut dir: PIN_DIRECTION = PINDIR_INPUT;
    let mut pin: *mut IPin = core::ptr::null_mut();

    if IBaseFilter_EnumPins(filter, &raw mut enumpins) < 0 {
        return (FALSE) as BOOL;
    }

    while IEnumPins_Next(enumpins, 1, &raw mut pin, core::ptr::null_mut()) == S_OK {
        IPin_QueryDirection(pin, &raw mut dir);
        IPin_Release(pin);
        if dir == PINDIR_OUTPUT {
            IEnumPins_Release(enumpins);
            return (TRUE) as BOOL;
        }
    }

    IEnumPins_Release(enumpins);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn update_seeking(filter: *mut filter) {
    let mut seeking: *mut IMediaSeeking = core::ptr::null_mut();

    if (*filter).seeking.is_null() {
        if (IBaseFilter_QueryInterface(
            (*filter).filter,
            core::ptr::addr_of!(IID_IMediaSeeking),
            core::ptr::addr_of_mut!(seeking) as *mut *mut core::ffi::c_void,
        )) >= 0
        {
            if IMediaSeeking_IsFormatSupported(seeking, core::ptr::addr_of!(TIME_FORMAT_MEDIA_TIME))
                == S_OK
            {
                (*filter).seeking = seeking;
            } else {
                IMediaSeeking_Release(seeking);
            }
        }
    }
}

unsafe extern "C" fn is_renderer(filter: *mut filter) -> BOOL {
    let mut media_position: *mut IMediaPosition = core::ptr::null_mut();
    let mut flags: *mut IAMFilterMiscFlags = core::ptr::null_mut();
    let mut ret: BOOL = (FALSE as i32);

    if IBaseFilter_QueryInterface(
        (*filter).filter,
        core::ptr::addr_of!(IID_IAMFilterMiscFlags),
        core::ptr::addr_of_mut!(flags) as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        if (IAMFilterMiscFlags_GetMiscFlags(flags) & AM_FILTER_MISC_FLAGS_IS_RENDERER) != 0 {
            ret = (TRUE as i32);
        }
        IAMFilterMiscFlags_Release(flags);
    } else if IBaseFilter_QueryInterface(
        (*filter).filter,
        core::ptr::addr_of!(IID_IMediaPosition),
        core::ptr::addr_of_mut!(media_position) as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        if has_output_pins((*filter).filter) == 0 {
            ret = (TRUE as i32);
        }
        IMediaPosition_Release(media_position);
    } else {
        update_seeking(filter);
        if !(*filter).seeking.is_null() && has_output_pins((*filter).filter) == 0 {
            ret = (TRUE as i32);
        }
    }
    return ret;
}

unsafe extern "system" fn FilterGraph2_AddFilter(
    iface: *mut IFilterGraph2,
    filter: *mut IBaseFilter,
    name: *const WCHAR,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut duplicate_name: BOOL = (FALSE as i32);
    let mut entry: *mut filter;
    let mut i: u32;
    let mut hr: HRESULT;

    if filter.is_null() {
        return E_POINTER;
    }

    entry = malloc(core::mem::size_of::<filter>() as usize) as *mut filter;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    (*entry).name = CoTaskMemAlloc(
        ((if !name.is_null() {
            wcslen(name) as usize + 6
        } else {
            5
        }) * core::mem::size_of::<WCHAR>()) as SIZE_T,
    ) as *mut WCHAR;
    if (*entry).name.is_null() {
        free(entry as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    if !name.is_null() && !find_filter_by_name(graph, name).is_null() {
        duplicate_name = (TRUE as i32);
    }

    if name.is_null() || duplicate_name != 0 {
        i = 0;
        while i < 10000 {
            if !name.is_null() {
                swprintf(
                    (*entry).name,
                    (if !name.is_null() {
                        wcslen(name) as usize + 6
                    } else {
                        5
                    }),
                    RUSTCONV_WSTR_85C71A063E92.as_ptr(),
                    name,
                    (*graph).name_index,
                );
            } else {
                swprintf(
                    (*entry).name,
                    (if !name.is_null() {
                        wcslen(name) as usize + 6
                    } else {
                        5
                    }),
                    RUSTCONV_WSTR_004CA9D808C3.as_ptr(),
                    (*graph).name_index,
                );
            }

            (*graph).name_index = ((*graph).name_index + 1) % 10000;

            if !find_filter_by_name(graph, (*entry).name).is_null() {
                // C: continue scanning
            } else {
                break;
            }
            i += 1;
        }

        if i == 10000 {
            CoTaskMemFree((*entry).name as LPVOID);
            free(entry as *mut core::ffi::c_void);
            return VFW_E_DUPLICATE_NAME;
        }
    } else {
        wcscpy((*entry).name, name);
    }

    hr = IBaseFilter_JoinFilterGraph(
        filter,
        core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface) as *mut IFilterGraph,
        (*entry).name,
    );
    if hr < 0 {
        CoTaskMemFree((*entry).name as LPVOID);
        free(entry as *mut core::ffi::c_void);
        return hr;
    }

    IBaseFilter_SetSyncSource(filter, (*graph).refClock);

    (*entry).filter = filter;
    IBaseFilter_AddRef((*entry).filter);

    list_add_head(
        core::ptr::addr_of_mut!((*graph).filters),
        core::ptr::addr_of_mut!((*entry).entry),
    );
    (*entry).sorting = (FALSE as i32);
    (*entry).seeking = core::ptr::null_mut::<IMediaSeeking>();
    (*graph).version += 1;

    return if duplicate_name != 0 {
        VFW_S_DUPLICATE_NAME
    } else {
        hr
    };
}

unsafe extern "system" fn FilterGraph2_RemoveFilter(iface: *mut IFilterGraph2, pFilter: *mut IBaseFilter) -> HRESULT {
    let This: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut entry: *mut filter = core::ptr::null_mut::<filter>();
    let mut i: core::ffi::c_int;
    let mut hr: HRESULT = E_FAIL;

    entry = ((*This).filters.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(filter, entry) as isize),
    ) as *mut filter;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).filters) {
        if (*entry).filter == pFilter {
            let mut penumpins: *mut IEnumPins = core::ptr::null_mut::<IEnumPins>();

            if (*This).defaultclock != 0 && (*This).refClockProvider == pFilter {
                IMediaFilter_SetSyncSource(
                    core::ptr::addr_of_mut!((*This).IMediaFilter_iface),
                    core::ptr::null_mut::<IReferenceClock>(),
                );
                (*This).defaultclock = (TRUE as i32);
            }

            hr = IBaseFilter_EnumPins(pFilter, core::ptr::addr_of_mut!(penumpins));
            if hr >= 0 {
                let mut ppin: *mut IPin = core::ptr::null_mut::<IPin>();
                while IEnumPins_Next(
                    penumpins,
                    1,
                    core::ptr::addr_of_mut!(ppin),
                    core::ptr::null_mut::<ULONG>(),
                ) == S_OK
                {
                    let mut peer: *mut IPin = core::ptr::null_mut::<IPin>();
                    let mut hr_0: HRESULT = 0;

                    IPin_ConnectedTo(ppin, core::ptr::addr_of_mut!(peer));
                    if !peer.is_null() {
                        hr_0 = IPin_Disconnect(peer);
                        if hr_0 < 0 {
                            WARN!("Failed to disconnect peer %p, hr %#lx.\n", peer, hr_0);
                            IPin_Release(peer);
                            IPin_Release(ppin);
                            IEnumPins_Release(penumpins);
                            return hr_0;
                        }
                        IPin_Release(peer);

                        hr_0 = IPin_Disconnect(ppin);
                        if hr_0 < 0 {
                            WARN!("Failed to disconnect pin %p, hr %#lx.\n", ppin, hr_0);
                            IPin_Release(ppin);
                            IEnumPins_Release(penumpins);
                            return hr_0;
                        }
                    }
                    IPin_Release(ppin);
                }
                IEnumPins_Release(penumpins);
            }

            hr = IBaseFilter_JoinFilterGraph(
                pFilter,
                core::ptr::null_mut::<IFilterGraph>(),
                core::ptr::null::<WCHAR>(),
            );
            if hr >= 0 {
                IBaseFilter_SetSyncSource(pFilter, core::ptr::null_mut::<IReferenceClock>());
                IBaseFilter_Release(pFilter);
                if !(*entry).seeking.is_null() {
                    IMediaSeeking_Release((*entry).seeking);
                }
                list_remove(core::ptr::addr_of_mut!((*entry).entry));
                CoTaskMemFree((*entry).name as LPVOID);
                free(entry as *mut core::ffi::c_void);
                (*This).version += 1;
                /* Invalidate interfaces in the cache */
                i = 0;
                while i < (*This).nItfCacheEntries {
                    if pFilter == (*This).ItfCacheEntries[i as usize].filter {
                        IUnknown_Release((*This).ItfCacheEntries[i as usize].iface);
                        (*This).ItfCacheEntries[i as usize].iface =
                            core::ptr::null_mut::<IUnknown>();
                        (*This).ItfCacheEntries[i as usize].filter =
                            core::ptr::null_mut::<IBaseFilter>();
                    }
                    i += 1;
                }
                return S_OK;
            }
            break;
        } else {
            entry = ((*entry).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(filter, entry) as isize),
            ) as *mut filter;
        }
    }

    return hr; /* FIXME: check this error code */
}
unsafe extern "system" fn FilterGraph2_EnumFilters(iface: *mut IFilterGraph2, out: *mut *mut IEnumFilters) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    WINE_TRACE!("graph %p, out %p.\n", graph, out);
    return create_enum_filters(graph, list_head(core::ptr::addr_of_mut!((*graph).filters)), out);
}

unsafe extern "system" fn FilterGraph2_FindFilterByName(iface: *mut IFilterGraph2, name: *const WCHAR, filter: *mut *mut IBaseFilter) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    TRACE!("graph %p, name %s, filter %p.\n", graph, debugstr_w(name), filter);
    if filter.is_null() {
        return E_POINTER;
    }
    *filter = find_filter_by_name(graph, name);
    if !(*filter).is_null() {
        IBaseFilter_AddRef(*filter);
        return S_OK;
    }
    return VFW_E_NOT_FOUND;
}

unsafe extern "C" fn check_cyclic_connection(source: *mut IPin, sink: *mut IPin) -> HRESULT {
    let mut upstream_source: *mut IPin = core::ptr::null_mut();
    let mut upstream_sink: *mut IPin = core::ptr::null_mut();
    let mut source_info: PIN_INFO = core::mem::zeroed();
    let mut sink_info: PIN_INFO = core::mem::zeroed();
    let mut enumpins: *mut IEnumPins = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IPin_QueryPinInfo(sink, core::ptr::addr_of_mut!(sink_info));
    if hr < 0 {
        ERR!("Failed to query pin, hr %#lx.\n", hr);
        return hr;
    }
    IBaseFilter_Release(sink_info.pFilter);

    hr = IPin_QueryPinInfo(source, core::ptr::addr_of_mut!(source_info));
    if hr < 0 {
        ERR!("Failed to query pin, hr %#lx.\n", hr);
        return hr;
    }

    if sink_info.pFilter == source_info.pFilter {
        WARN!("Cyclic connection detected; returning VFW_E_CIRCULAR_GRAPH.\n");
        IBaseFilter_Release(source_info.pFilter);
        return VFW_E_CIRCULAR_GRAPH;
    }

    hr = IBaseFilter_EnumPins(source_info.pFilter, core::ptr::addr_of_mut!(enumpins));
    if hr < 0 {
        ERR!("Failed to enumerate pins, hr %#lx.\n", hr);
        IBaseFilter_Release(source_info.pFilter);
        return hr;
    }

    loop {
        hr = IEnumPins_Next(
            enumpins,
            1,
            core::ptr::addr_of_mut!(upstream_sink),
            core::ptr::null_mut(),
        );
        if !(hr == S_OK) {
            break;
        }

        let mut dir: PIN_DIRECTION = PINDIR_OUTPUT;

        IPin_QueryDirection(upstream_sink, core::ptr::addr_of_mut!(dir));
        if dir as ::core::ffi::c_uint == PINDIR_INPUT as ::core::ffi::c_uint
            && IPin_ConnectedTo(upstream_sink, core::ptr::addr_of_mut!(upstream_source))
                == S_OK
        {
            hr = check_cyclic_connection(upstream_source, sink);
            IPin_Release(upstream_source);
            if hr < 0 {
                IPin_Release(upstream_sink);
                IEnumPins_Release(enumpins);
                IBaseFilter_Release(source_info.pFilter);
                return hr;
            }
        }
        IPin_Release(upstream_sink);
    }
    IEnumPins_Release(enumpins);

    IBaseFilter_Release(source_info.pFilter);
    return S_OK;
}

unsafe extern "C" fn find_sorted_filter(
    graph: *mut filter_graph,
    iface: *mut IBaseFilter,
) -> *mut filter {
    let mut filter: *mut filter = core::ptr::null_mut();
    filter = ((*graph).filters.next as *mut u8)
        .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        if (*filter).filter == iface {
            return filter;
        }
        filter = ((*filter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn sort_filter_recurse(graph: *mut filter_graph, filter: *mut filter, sorted: *mut list) {
    let mut peer_filter: *mut filter = core::ptr::null_mut();
    let mut enumpins: *mut IEnumPins = core::ptr::null_mut();
    let mut dir: PIN_DIRECTION = core::mem::zeroed();
    let mut pin: *mut IPin = core::ptr::null_mut();
    let mut peer: *mut IPin = core::ptr::null_mut();
    let mut info: PIN_INFO = core::mem::zeroed();

    WINE_TRACE!("Sorting filter %p.\n", (*filter).filter);

    /* Cyclic connections should be caught by check_cyclic_connection(). */
    assert!((*filter).sorting == 0);

    (*filter).sorting = TRUE as BOOL;

    IBaseFilter_EnumPins((*filter).filter, core::ptr::addr_of_mut!(enumpins));
    while IEnumPins_Next(
        enumpins,
        1,
        core::ptr::addr_of_mut!(pin),
        core::ptr::null_mut(),
    ) == S_OK
    {
        IPin_QueryDirection(pin, core::ptr::addr_of_mut!(dir));

        if dir == PINDIR_INPUT
            && IPin_ConnectedTo(pin, core::ptr::addr_of_mut!(peer)) == S_OK
        {
            IPin_QueryPinInfo(peer, core::ptr::addr_of_mut!(info));
            /* Note that the filter may have already been sorted. */
            peer_filter = find_sorted_filter(graph, info.pFilter);
            if !peer_filter.is_null() {
                sort_filter_recurse(graph, peer_filter, sorted);
            }
            IBaseFilter_Release(info.pFilter);
            IPin_Release(peer);
        }
        IPin_Release(pin);
    }
    IEnumPins_Release(enumpins);

    (*filter).sorting = FALSE as BOOL;

    list_remove(core::ptr::addr_of_mut!((*filter).entry));
    list_add_head(sorted, core::ptr::addr_of_mut!((*filter).entry));
}

unsafe extern "C" fn sort_filters(mut graph: *mut filter_graph) {
    let mut sorted: list = list {
        next: ::core::ptr::null_mut::<list>(),
        prev: ::core::ptr::null_mut::<list>(),
    };
    sorted = list {
        next: &raw mut sorted,
        prev: &raw mut sorted,
    };
    let mut cursor: *mut list = ::core::ptr::null_mut::<list>();
    loop {
        cursor = list_head(&raw mut (*graph).filters);
        if cursor.is_null() {
            break;
        }
        let mut filter: *mut filter = LIST_ENTRY!(cursor, filter, entry);
        sort_filter_recurse(graph, filter, &raw mut sorted);
    }
    list_move_tail(&raw mut (*graph).filters, &raw mut sorted);
}

unsafe extern "system" fn FilterGraph2_ConnectDirect(iface: *mut IFilterGraph2, ppinIn: *mut IPin, ppinOut: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let This: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut dir: PIN_DIRECTION = core::mem::zeroed();
    let mut hr: HRESULT;

    TRACE!("(%p/%p)->(%p, %p, %p)\n", This, iface, ppinIn, ppinOut, pmt);
    strmbase_dump_media_type(pmt);

    /* FIXME: check pins are in graph */

    if ((TRACE_ON!(__wine_dbch_quartz)) != 0)
    {
        let mut PinInfo: PIN_INFO = core::mem::zeroed();

        hr = IPin_QueryPinInfo(ppinIn, &mut PinInfo);
        if hr < 0
        {
            return hr;
        }

        TRACE!("Filter owning ppinIn(%p) => %p\n", ppinIn, PinInfo.pFilter);
        IBaseFilter_Release(PinInfo.pFilter);

        hr = IPin_QueryPinInfo(ppinOut, &mut PinInfo);
        if hr < 0
        {
            return hr;
        }

        TRACE!("Filter owning ppinOut(%p) => %p\n", ppinOut, PinInfo.pFilter);
        IBaseFilter_Release(PinInfo.pFilter);
    }

    hr = IPin_QueryDirection(ppinIn, &mut dir);
    if hr >= 0
    {
        if dir as u32 == PINDIR_INPUT as u32
        {
            hr = check_cyclic_connection(ppinOut, ppinIn);
            if hr >= 0
            {
                hr = IPin_Connect(ppinOut, ppinIn, pmt);
            }
        }
        else
        {
            hr = check_cyclic_connection(ppinIn, ppinOut);
            if hr >= 0
            {
                hr = IPin_Connect(ppinIn, ppinOut, pmt);
            }
        }
    }

    return hr;
}

unsafe extern "system" fn FilterGraph2_Reconnect(iface: *mut IFilterGraph2, pin: *mut IPin) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    WINE_TRACE!("graph %p, pin %p.\n", graph, pin);
    return IFilterGraph2_ReconnectEx(iface, pin, core::ptr::null_mut());
}

unsafe extern "system" fn FilterGraph2_Disconnect(iface: *mut IFilterGraph2, ppin: *mut IPin) -> HRESULT {
    let This: *mut filter_graph = impl_from_IFilterGraph2(iface);

    if ppin.is_null() {
        return E_POINTER;
    }

    return IPin_Disconnect(ppin);
}

unsafe extern "system" fn FilterGraph2_SetDefaultSyncSource(iface: *mut IFilterGraph2) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut pClock: *mut IReferenceClock = core::ptr::null_mut();
    let mut filter: *mut filter = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    filter = ((*This).filters.next as *mut u8)
        .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*This).filters) {
        if IBaseFilter_QueryInterface(
            (*filter).filter,
            core::ptr::addr_of!(IID_IReferenceClock),
            core::ptr::addr_of_mut!(pClock) as *mut *mut core::ffi::c_void,
        ) == S_OK
        {
            break;
        }
        filter = ((*filter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    }

    if pClock.is_null() {
        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_SystemClock),
            core::ptr::null_mut::<IUnknown>(),
            CLSCTX_INPROC_SERVER as DWORD,
            core::ptr::addr_of!(IID_IReferenceClock),
            core::ptr::addr_of_mut!(pClock) as *mut LPVOID,
        );
        (*This).refClockProvider = core::ptr::null_mut();
    } else {
        filter = (list_tail(core::ptr::addr_of_mut!((*This).filters)) as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        (*This).refClockProvider = (*filter).filter;
    }

    if (hr) >= 0 {
        hr = IMediaFilter_SetSyncSource(core::ptr::addr_of_mut!((*This).IMediaFilter_iface), pClock);
        (*This).defaultclock = (TRUE as i32);
        IReferenceClock_Release(pClock);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn message_thread_run(ctx: *mut core::ffi::c_void) -> DWORD {
    let mut msg: MSG = core::mem::zeroed();

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_198CBA6FAE0A.as_ptr());

    /* Make sure we have a message queue. */
    PeekMessageW(core::ptr::addr_of_mut!(msg), core::ptr::null_mut(), 0 as UINT, 0 as UINT, PM_NOREMOVE as UINT);
    SetEvent(message_thread_ret);

    CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED as DWORD);

    loop {
        GetMessageW(core::ptr::addr_of_mut!(msg), core::ptr::null_mut(), 0 as UINT, 0 as UINT);

        if msg.hwnd.is_null() && msg.message == WM_USER as UINT {
            let params: *mut filter_create_params = msg.wParam as *mut filter_create_params;

            (*params).hr = IMoniker_BindToObject((*params).moniker, core::ptr::null_mut(), core::ptr::null_mut(),
                    core::ptr::addr_of!(IID_IBaseFilter), core::ptr::addr_of_mut!((*params).filter) as *mut *mut core::ffi::c_void);
            SetEvent(message_thread_ret);
        } else if msg.hwnd.is_null() && msg.message == (WM_USER + 1) as UINT {
            break;
        } else {
            TranslateMessage(core::ptr::addr_of_mut!(msg));
            DispatchMessageW(core::ptr::addr_of_mut!(msg));
        }
    }

    CoUninitialize();
    return 0;
}

unsafe extern "C" fn create_filter(
    graph: *mut filter_graph,
    moniker: *mut IMoniker,
    filter: *mut *mut IBaseFilter,
) -> HRESULT {
    if (*graph).threaded() != 0 {
        let mut params: filter_create_params = filter_create_params {
            hr: 0,
            moniker: core::ptr::null_mut::<IMoniker>(),
            filter: core::ptr::null_mut::<IBaseFilter>(),
        };
        params.moniker = moniker;

        EnterCriticalSection(&raw mut message_cs);
        PostThreadMessageW(
            message_thread_id,
            WM_USER as UINT,
            &raw mut params as WPARAM,
            0 as LPARAM,
        );
        WaitForSingleObject(message_thread_ret, INFINITE);
        LeaveCriticalSection(&raw mut message_cs);

        *filter = params.filter;
        return params.hr;
    } else {
        return IMoniker_BindToObject(
            moniker,
            core::ptr::null_mut::<IBindCtx>(),
            core::ptr::null_mut::<IMoniker>(),
            &raw const IID_IBaseFilter,
            filter as *mut *mut core::ffi::c_void,
        );
    };
}

unsafe extern "C" fn autoplug_through_sink(graph: *mut filter_graph, source: *mut IPin, filter: *mut IBaseFilter, middle_sink: *mut IPin, sink: *mut IPin, render_to_existing: BOOL, recursion_depth: ::core::ffi::c_uint) -> HRESULT {
    let mut any: BOOL = (FALSE as i32);
    let mut all: BOOL = (TRUE as i32);
    let mut middle_source: *mut IPin = core::ptr::null_mut();
    let mut peer: *mut IPin = core::ptr::null_mut();
    let mut source_enum: *mut IEnumPins = core::ptr::null_mut();
    let mut dir: PIN_DIRECTION = core::mem::zeroed();
    let mut info: PIN_INFO = core::mem::zeroed();
    let mut hr: HRESULT;

    TRACE!("Trying to autoplug %p to %p through %p.\n", source, sink, middle_sink);

    IPin_QueryDirection(middle_sink, core::ptr::addr_of_mut!(dir));
    if dir as ::core::ffi::c_uint != PINDIR_INPUT as ::core::ffi::c_uint {
        return E_FAIL;
    }

    if IPin_ConnectedTo(middle_sink, core::ptr::addr_of_mut!(peer)) == S_OK {
        IPin_Release(peer);
        return E_FAIL;
    }

    hr = IFilterGraph2_ConnectDirect(core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface), source, middle_sink, core::ptr::null());
    if hr < 0 {
        return E_FAIL;
    }

    hr = IBaseFilter_EnumPins(filter, core::ptr::addr_of_mut!(source_enum));
    'err: {
        if hr < 0 {
            break 'err;
        }

        while IEnumPins_Next(source_enum, 1 as ULONG, core::ptr::addr_of_mut!(middle_source), core::ptr::null_mut::<ULONG>()) == S_OK {
            IPin_QueryPinInfo(middle_source, core::ptr::addr_of_mut!(info));
            IBaseFilter_Release(info.pFilter);
            if info.dir as ::core::ffi::c_uint != PINDIR_OUTPUT as ::core::ffi::c_uint {
                IPin_Release(middle_source);
                continue;
            }
            if info.achName[0 as usize] as ::core::ffi::c_int == '~' as i32 {
                WARN!("Skipping non-rendered pin %s.\n", debugstr_w(core::ptr::addr_of_mut!(info.achName) as *mut WCHAR));
                IPin_Release(middle_source);
                continue;
            }
            if IPin_ConnectedTo(middle_source, core::ptr::addr_of_mut!(peer)) == S_OK {
                IPin_Release(peer);
                IPin_Release(middle_source);
                continue;
            }

            hr = autoplug(graph, middle_source, sink, render_to_existing, recursion_depth.wrapping_add(1 as ::core::ffi::c_uint));
            IPin_Release(middle_source);
            if hr >= 0 && !sink.is_null() {
                IEnumPins_Release(source_enum);
                return hr;
            }
            if hr >= 0 {
                any = (TRUE as i32);
            }
            if hr != S_OK {
                all = (FALSE as i32);
            }
        }
        IEnumPins_Release(source_enum);

        if sink.is_null() {
            if all != 0 {
                return S_OK;
            }
            if any != 0 {
                return VFW_S_PARTIAL_RENDER;
            }
        }
    }
    // err:
    IFilterGraph2_Disconnect(core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface), source);
    IFilterGraph2_Disconnect(core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface), middle_sink);
    return E_FAIL;
}

unsafe extern "C" fn autoplug_through_filter(
    graph: *mut filter_graph,
    source: *mut IPin,
    filter: *mut IBaseFilter,
    sink: *mut IPin,
    render_to_existing: BOOL,
    recursion_depth: u32,
) -> HRESULT {
    let mut sink_enum: *mut IEnumPins = core::ptr::null_mut::<IEnumPins>();
    let mut filter_sink: *mut IPin = core::ptr::null_mut::<IPin>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("Trying to autoplug %p to %p through %p.\n", source, sink, filter);
    hr = IBaseFilter_EnumPins(filter, core::ptr::addr_of_mut!(sink_enum));
    if hr < 0 {
        return hr;
    }
    while IEnumPins_Next(
        sink_enum,
        1 as ULONG,
        core::ptr::addr_of_mut!(filter_sink),
        core::ptr::null_mut::<ULONG>(),
    ) == S_OK
    {
        hr = autoplug_through_sink(
            graph,
            source,
            filter,
            filter_sink,
            sink,
            render_to_existing,
            recursion_depth,
        );
        IPin_Release(filter_sink);
        if hr >= 0 {
            IEnumPins_Release(sink_enum);
            return hr;
        }
    }
    IEnumPins_Release(sink_enum);
    return VFW_E_CANNOT_CONNECT;
}

unsafe extern "C" fn get_autoplug_types(
    source: *mut IPin,
    ret_count: *mut ::core::ffi::c_uint,
    ret_types: *mut *mut GUID,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    let mut mt_count: ::core::ffi::c_uint = 0;
    let mut mt_capacity: ::core::ffi::c_uint = 16;
    let mut mts: *mut *mut AM_MEDIA_TYPE = ::core::ptr::null_mut::<*mut AM_MEDIA_TYPE>();
    let mut enummt: *mut IEnumMediaTypes = ::core::ptr::null_mut::<IEnumMediaTypes>();
    let mut types: *mut GUID = ::core::ptr::null_mut::<GUID>();
    let mut hr: HRESULT = 0;

    hr = IPin_EnumMediaTypes(source, core::ptr::addr_of_mut!(enummt));
    if hr < 0 {
        ERR!("Failed to enumerate media types, hr %#lx.\n", hr);
        return hr;
    }

    'out: {
        loop {
            let mut count: ULONG = 0;

            mts = realloc(
                mts as *mut ::core::ffi::c_void,
                (mt_capacity as usize).wrapping_mul(core::mem::size_of::<*mut AM_MEDIA_TYPE>()),
            ) as *mut *mut AM_MEDIA_TYPE;

            if mts.is_null() {
                hr = E_OUTOFMEMORY;
                break 'out;
            }

            hr = IEnumMediaTypes_Next(
                enummt,
                mt_capacity.wrapping_sub(mt_count),
                mts.add(mt_count as usize),
                core::ptr::addr_of_mut!(count),
            );
            if hr < 0 {
                ERR!("Failed to get media types, hr %#lx.\n", hr);
                break 'out;
            }

            mt_count = mt_count.wrapping_add(count as ::core::ffi::c_uint);
            if hr == S_FALSE {
                break;
            }

            mt_capacity = mt_capacity.wrapping_mul(2);
        }

        types = malloc(
            (mt_count.wrapping_mul(2) as usize)
                .wrapping_mul(core::mem::size_of::<GUID>()),
        ) as *mut GUID;
        if types.is_null() {
            hr = E_OUTOFMEMORY;
            break 'out;
        }

        i = 0;
        while i < mt_count {
            *types.add(i.wrapping_mul(2) as usize) =
                (**mts.add(i as usize)).majortype;
            *types.add(
                i.wrapping_mul(2)
                    .wrapping_add(1) as usize,
            ) = (**mts.add(i as usize)).subtype;
            DeleteMediaType(*mts.add(i as usize));
            i = i.wrapping_add(1);
        }

        *ret_count = mt_count;
        *ret_types = types;

        hr = S_OK;
    }

    free(mts as *mut ::core::ffi::c_void);
    IEnumMediaTypes_Release(enummt);
    return hr;
}

unsafe extern "C" fn autoplug(
    graph: *mut filter_graph,
    source: *mut IPin,
    sink: *mut IPin,
    render_to_existing: BOOL,
    recursion_depth: ::core::ffi::c_uint,
) -> HRESULT {
    let mut callback: *mut IAMGraphBuilderCallback = core::ptr::null_mut();
    let mut graph_filter: *mut filter;
    let mut enummoniker: *mut IEnumMoniker = core::ptr::null_mut();
    let mut type_count: ::core::ffi::c_uint = 0;
    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut filter: *mut IBaseFilter = core::ptr::null_mut();
    let mut types: *mut GUID = core::ptr::null_mut();
    let mut moniker: *mut IMoniker = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if recursion_depth >= 5 {
        WARN!(b"Recursion depth has reached 5; aborting.\n\0".as_ptr() as *const i8);
        return VFW_E_CANNOT_CONNECT;
    }

    if !sink.is_null() {
        /* Try to connect directly to this sink. */
        hr = IFilterGraph2_ConnectDirect(
            core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface),
            source,
            sink,
            core::ptr::null_mut(),
        );

        /* If direct connection succeeded, we should propagate that return value.
         * If it returned VFW_E_NOT_CONNECTED or VFW_E_NO_AUDIO_HARDWARE, then don't
         * even bother trying intermediate filters, since they won't succeed. */
        if hr >= 0 || hr == VFW_E_NOT_CONNECTED || hr == VFW_E_NO_AUDIO_HARDWARE {
            return hr;
        }
    }

    /* Always prefer filters in the graph. */
    graph_filter = ((*graph).filters.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(filter, entry) as isize),
    ) as *mut filter;
    while core::ptr::addr_of_mut!((*graph_filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        hr = autoplug_through_filter(
            graph,
            source,
            (*graph_filter).filter,
            sink,
            render_to_existing,
            recursion_depth,
        );
        if hr >= 0 {
            return hr;
        }
        graph_filter = ((*graph_filter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(filter, entry) as isize),
        ) as *mut filter;
    }

    IUnknown_QueryInterface(
        (*graph).punkFilterMapper2,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapper) as *mut *mut ::core::ffi::c_void,
    );

    hr = get_autoplug_types(source, core::ptr::addr_of_mut!(type_count), core::ptr::addr_of_mut!(types));
    if hr < 0 {
        IFilterMapper2_Release(mapper);
        return hr;
    }

    if !(*graph).pSite.is_null() {
        IUnknown_QueryInterface(
            (*graph).pSite,
            core::ptr::addr_of!(IID_IAMGraphBuilderCallback),
            core::ptr::addr_of_mut!(callback) as *mut *mut ::core::ffi::c_void,
        );
    }

    'out: {
        hr = IFilterMapper2_EnumMatchingFilters(
            mapper,
            core::ptr::addr_of_mut!(enummoniker),
            0,
            (FALSE) as BOOL,
            MERIT_UNLIKELY,
            (TRUE) as BOOL,
            type_count,
            types,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            render_to_existing,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'out;
        }

        while IEnumMoniker_Next(
            enummoniker,
            1,
            core::ptr::addr_of_mut!(moniker),
            core::ptr::null_mut(),
        ) == S_OK
        {
            let mut bag: *mut IPropertyBag = core::ptr::null_mut();
            let mut var: VARIANT = core::mem::zeroed();

            VariantInit(core::ptr::addr_of_mut!(var));
            IMoniker_BindToStorage(
                moniker,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of!(IID_IPropertyBag),
                core::ptr::addr_of_mut!(bag) as *mut *mut ::core::ffi::c_void,
            );
            hr = IPropertyBag_Read(
                bag,
                RUSTCONV_WSTR_B5B0A80B585D.as_ptr(),
                core::ptr::addr_of_mut!(var),
                core::ptr::null_mut(),
            );
            IPropertyBag_Release(bag);
            if hr < 0 {
                IMoniker_Release(moniker);
                continue;
            }

            if !callback.is_null() && {
                hr = IAMGraphBuilderCallback_SelectedFilter(callback, moniker);
                hr < 0
            } {
                IMoniker_Release(moniker);
                continue;
            }

            hr = create_filter(graph, moniker, core::ptr::addr_of_mut!(filter));
            IMoniker_Release(moniker);
            if hr < 0 {
                ERR!(
                    b"Failed to create filter for %s, hr %#lx.\n\0".as_ptr() as *const i8,
                    debugstr_w(V_BSTR!(core::ptr::addr_of_mut!(var))),
                    hr
                );
                VariantClear(core::ptr::addr_of_mut!(var));
                continue;
            }

            if !callback.is_null() && {
                hr = IAMGraphBuilderCallback_CreatedFilter(callback, filter);
                hr < 0
            } {
                IBaseFilter_Release(filter);
                continue;
            }

            hr = IFilterGraph2_AddFilter(
                core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface),
                filter,
                V_BSTR!(core::ptr::addr_of_mut!(var)),
            );
            VariantClear(core::ptr::addr_of_mut!(var));
            if hr < 0 {
                ERR!(
                    b"Failed to add filter, hr %#lx.\n\0".as_ptr() as *const i8,
                    hr
                );
                IBaseFilter_Release(filter);
                continue;
            }

            hr = autoplug_through_filter(graph, source, filter, sink, render_to_existing, recursion_depth);
            if hr >= 0 {
                IBaseFilter_Release(filter);
                break 'out;
            }

            IFilterGraph2_RemoveFilter(core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface), filter);
            IBaseFilter_Release(filter);
        }
        IEnumMoniker_Release(enummoniker);

        hr = VFW_E_CANNOT_CONNECT;
    }

    // out:
    free(types as *mut ::core::ffi::c_void);
    if !callback.is_null() {
        IAMGraphBuilderCallback_Release(callback);
    }
    IFilterMapper2_Release(mapper);
    return hr;
}

unsafe extern "system" fn FilterGraph2_Connect(iface: *mut IFilterGraph2, mut source: *mut IPin, mut sink: *mut IPin) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut dir: PIN_DIRECTION = 0;
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, source %p, sink %p.\n", graph, source, sink);

    if source.is_null() || sink.is_null() {
        return E_POINTER;
    }

    hr = IPin_QueryDirection(source, core::ptr::addr_of_mut!(dir));
    if hr < 0 {
        return hr;
    }

    if dir == PINDIR_INPUT {
        let mut temp: *mut IPin = core::ptr::null_mut();

        TRACE!("Directions seem backwards, swapping pins\n");

        temp = sink;
        sink = source;
        source = temp;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    hr = autoplug(graph, source, sink, (TRUE) as BOOL, 0);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    TRACE!("Returning %#lx.\n", hr);

    return hr;
}

unsafe extern "system" fn FilterGraph2_Render(iface: *mut IFilterGraph2, source: *mut IPin) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, source %p.\n", graph, source);

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
    hr = autoplug(
        graph,
        source,
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        0,
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
    if hr == VFW_E_CANNOT_CONNECT {
        hr = VFW_E_CANNOT_RENDER;
    }

    TRACE!("Returning %#lx.\n", hr);
    return hr;
}

unsafe extern "system" fn FilterGraph2_RenderFile(iface: *mut IFilterGraph2, lpcwstrFile: LPCWSTR, lpcwstrPlayList: LPCWSTR) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut preader: *mut IBaseFilter = core::ptr::null_mut();
    let mut ppinreader: *mut IPin = core::ptr::null_mut();
    let mut penumpins: *mut IEnumPins = core::ptr::null_mut();
    let mut filter: *mut filter = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut partial: BOOL = (FALSE as i32);
    let mut any: BOOL = (FALSE as i32);

    TRACE!("(%p/%p)->(%s, %s)\n", This, iface, debugstr_w(lpcwstrFile as *const WCHAR), debugstr_w(lpcwstrPlayList as *const WCHAR));

    if !lpcwstrPlayList.is_null() {
        return E_INVALIDARG;
    }

    hr = IFilterGraph2_AddSourceFilter(iface, lpcwstrFile, RUSTCONV_WSTR_44F07AD45051.as_ptr(), &mut preader);
    if hr < 0 {
        return hr;
    }

    hr = IBaseFilter_EnumPins(preader, &mut penumpins);
    if hr >= 0 {
        while IEnumPins_Next(penumpins, 1, &mut ppinreader, core::ptr::null_mut()) == S_OK {
            let mut dir: PIN_DIRECTION = 0;

            IPin_QueryDirection(ppinreader, &mut dir);
            if dir == PINDIR_OUTPUT {
                hr = IFilterGraph2_Render(iface, ppinreader);

                TRACE!("Filters in chain:\n");

                filter = ((*This).filters.next as *mut u8).offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
                while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*This).filters) {
                    TRACE!("- %s.\n", debugstr_w((*filter).name));
                    filter = ((*filter).entry.next as *mut u8).offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
                }

                if hr >= 0 {
                    any = (TRUE as i32);
                }
                if hr != S_OK {
                    partial = (TRUE as i32);
                }
            }
            IPin_Release(ppinreader);
        }
        IEnumPins_Release(penumpins);

        if any == 0 {
            hr = IFilterGraph2_RemoveFilter(iface, preader);
            if hr < 0 {
                ERR!("Failed to remove source filter, hr %#lx.\n", hr);
            }
            hr = VFW_E_CANNOT_RENDER;
        } else if partial != 0 {
            hr = VFW_S_PARTIAL_RENDER;
        } else {
            hr = S_OK;
        }
    }
    IBaseFilter_Release(preader);

    TRACE!("Returning %#lx.\n", hr);
    return hr;
}

unsafe extern "system" fn FilterGraph2_AddSourceFilter(
    iface: *mut IFilterGraph2,
    filename: *const WCHAR,
    filter_name: *const WCHAR,
    ret_filter: *mut *mut IBaseFilter,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut filesource: *mut IFileSourceFilter = core::ptr::null_mut();
    let mut filter: *mut IBaseFilter = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut clsid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    TRACE!(
        "graph %p, filename %s, filter_name %s, ret_filter %p.\n",
        graph,
        debugstr_w(filename),
        debugstr_w(filter_name),
        ret_filter,
    );

    if *filename == 0 {
        return VFW_E_NOT_FOUND;
    }

    if get_media_type(
        filename,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(clsid),
    ) == 0
    {
        clsid = CLSID_AsyncReader;
    }

    TRACE!(
        "Using source filter %s.\n",
        debugstr_guid(core::ptr::addr_of_mut!(clsid)),
    );

    hr = CoCreateInstance(
        core::ptr::addr_of_mut!(clsid),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IBaseFilter),
        core::ptr::addr_of_mut!(filter) as *mut LPVOID,
    );
    if hr < 0 {
        WARN!("Failed to create filter, hr %#lx.\n", hr);
        return hr;
    }

    hr = IBaseFilter_QueryInterface(
        filter,
        core::ptr::addr_of!(IID_IFileSourceFilter),
        core::ptr::addr_of_mut!(filesource) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get IFileSourceFilter, hr %#lx.\n", hr);
        IBaseFilter_Release(filter);
        return hr;
    }

    hr = IFileSourceFilter_Load(filesource, filename as LPCOLESTR, core::ptr::null());
    IFileSourceFilter_Release(filesource);
    if hr < 0 {
        WARN!("Failed to load file, hr %#lx.\n", hr);
        IBaseFilter_Release(filter);
        return hr;
    }

    hr = IFilterGraph2_AddFilter(iface, filter, filter_name as LPCWSTR);
    if hr < 0 {
        IBaseFilter_Release(filter);
        return hr;
    }

    if !ret_filter.is_null() {
        *ret_filter = filter;
    }
    return S_OK;
}
unsafe extern "system" fn FilterGraph2_SetLogFile(iface: *mut IFilterGraph2, file: DWORD_PTR) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    WINE_TRACE!("graph %p, file %#Ix.\n", graph, file);
    return S_OK;
}

unsafe extern "system" fn FilterGraph2_Abort(iface: *mut IFilterGraph2) -> HRESULT {
    #[allow(unused_variables)]
    let This: *mut filter_graph = impl_from_IFilterGraph2(iface);

    return S_OK;
}

unsafe extern "system" fn FilterGraph2_ShouldOperationContinue(iface: *mut IFilterGraph2) -> HRESULT {
    let This: *mut filter_graph = impl_from_IFilterGraph2(iface);

    return S_OK;
}

unsafe extern "system" fn FilterGraph2_AddSourceFilterForMoniker(iface: *mut IFilterGraph2, pMoniker: *mut IMoniker, pCtx: *mut IBindCtx, lpcwstrFilterName: LPCWSTR, ppFilter: *mut *mut IBaseFilter) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut hr: HRESULT;
    let mut pfilter: *mut IBaseFilter = core::ptr::null_mut();

    hr = IMoniker_BindToObject(pMoniker, pCtx, core::ptr::null_mut(), core::ptr::addr_of!(IID_IBaseFilter), core::ptr::addr_of_mut!(pfilter) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        WARN!("Failed to bind moniker, hr %#lx.\n", hr);
        return hr;
    }

    hr = IFilterGraph2_AddFilter(iface, pfilter, lpcwstrFilterName);
    if hr < 0 {
        WARN!("Failed to add filter, hr %#lx.\n", hr);
        IBaseFilter_Release(pfilter);
        return hr;
    }

    if !ppFilter.is_null() {
        *ppFilter = pfilter;
    } else {
        IBaseFilter_Release(pfilter);
    }

    return S_OK;
}

unsafe extern "system" fn FilterGraph2_ReconnectEx(iface: *mut IFilterGraph2, pin: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut dir: PIN_DIRECTION = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut peer: *mut IPin = core::ptr::null_mut();

    // TRACE("graph %p, pin %p, mt %p.\n", graph, pin, mt);

    if { hr = IPin_ConnectedTo(pin, &mut peer); hr } < 0 {
        return hr;
    }

    IPin_QueryDirection(pin, &mut dir);
    IFilterGraph2_Disconnect(iface, peer);
    IFilterGraph2_Disconnect(iface, pin);

    if dir == PINDIR_INPUT {
        hr = IFilterGraph2_ConnectDirect(iface, peer, pin, mt);
    } else {
        hr = IFilterGraph2_ConnectDirect(iface, pin, peer, mt);
    }

    IPin_Release(peer);
    return hr;
}

unsafe extern "system" fn FilterGraph2_RenderEx(
    iface: *mut IFilterGraph2,
    source: *mut IPin,
    flags: DWORD,
    context: *mut DWORD,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IFilterGraph2(iface);
    let mut hr: HRESULT;

    TRACE!(
        "graph %p, source %p, flags %#lx, context %p.\n",
        graph,
        source,
        flags,
        context
    );

    if (flags & !(AM_RENDEREX_RENDERTOEXISTINGRENDERERS)) != 0 {
        FIXME!("Unknown flags %#lx.\n", flags);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
    hr = autoplug(
        graph,
        source,
        core::ptr::null_mut(),
        ((flags & AM_RENDEREX_RENDERTOEXISTINGRENDERERS) != 0) as i32,
        0,
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
    if hr == VFW_E_CANNOT_CONNECT {
        hr = VFW_E_CANNOT_RENDER;
    }

    TRACE!("Returning %#lx.\n", hr);
    return hr;
}

unsafe extern "C" fn impl_from_IMediaControl(iface: *mut IMediaControl) -> *mut filter_graph {
    return (iface as *mut u8).sub(core::mem::offset_of!(filter_graph, IMediaControl_iface)) as *mut filter_graph;
}

unsafe extern "system" fn MediaControl_QueryInterface(iface: *mut IMediaControl, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaControl(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn MediaControl_AddRef(iface: *mut IMediaControl) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn MediaControl_Release(iface: *mut IMediaControl) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);
    return IUnknown_Release((*graph).outer_unk);
}
unsafe extern "system" fn MediaControl_GetTypeInfoCount(iface: *mut IMediaControl, count: *mut UINT) -> HRESULT {
    *count = 1;
    return S_OK;
}

unsafe extern "system" fn MediaControl_GetTypeInfo(
    iface: *mut IMediaControl,
    index: UINT,
    lcid: LCID,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return strmbase_get_typeinfo(IMediaControl_tid, typeinfo);
}
unsafe extern "system" fn MediaControl_GetIDsOfNames(
    mut iface: *mut IMediaControl,
    iid: REFIID,
    mut names: *mut LPOLESTR,
    mut count: UINT,
    mut lcid: LCID,
    mut ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("iface %p, iid %s, names %p, count %u, lcid %#lx, ids %p.\n", iface, debugstr_guid(iid as *const _GUID), names, count, lcid, ids);
    hr = strmbase_get_typeinfo(IMediaControl_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn MediaControl_Invoke(
    iface: *mut IMediaControl,
    id: DISPID,
    iid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excepinfo: *mut EXCEPINFO,
    error_arg: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, id %ld, iid %s, lcid %#lx, flags %#x, params %p, result %p, excepinfo %p, error_arg %p.\n", iface, id, debugstr_guid(iid as *const _GUID), lcid, flags as i32, params, result, excepinfo, error_arg);
    hr = strmbase_get_typeinfo(IMediaControl_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            id as MEMBERID,
            flags,
            params,
            result,
            excepinfo,
            error_arg,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "C" fn update_render_count(graph: *mut filter_graph) {
    let mut filter: *mut filter;
    (*graph).nRenderers = 0;
    filter = ((*graph).filters.next as *mut u8)
        .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        if is_renderer(filter) != 0 {
            (*graph).nRenderers += 1;
        }
        filter = ((*filter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    }
}

unsafe extern "C" fn graph_start(graph: *mut filter_graph, mut stream_start: REFERENCE_TIME) -> HRESULT {
    let mut event: *mut media_event = core::ptr::null_mut::<media_event>();
    let mut next: *mut media_event = core::ptr::null_mut::<media_event>();
    let mut stream_stop: REFERENCE_TIME = 0;
    let mut filter: *mut filter = core::ptr::null_mut::<filter>();
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));
    (*graph).EcCompleteCount = 0;
    update_render_count(graph);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));

    event = ((*graph).media_events.next as *mut u8)
        .sub(core::mem::offset_of!(media_event, entry)) as *mut media_event;
    next = ((*event).entry.next as *mut u8)
        .sub(core::mem::offset_of!(media_event, entry)) as *mut media_event;
    while core::ptr::addr_of_mut!((*event).entry) != core::ptr::addr_of_mut!((*graph).media_events) {
        if (*event).code == (EC_COMPLETE as LONG) {
            list_remove(core::ptr::addr_of_mut!((*event).entry));
            free(event as *mut core::ffi::c_void);
        }
        event = next;
        next = ((*event).entry.next as *mut u8)
            .sub(core::mem::offset_of!(media_event, entry)) as *mut media_event;
    }

    if list_empty(core::ptr::addr_of_mut!((*graph).media_events)) != 0 {
        ResetEvent((*graph).media_event_handle);
    }
    ResetEvent((*graph).hEventCompletion);

    if (*graph).defaultclock != 0 && (*graph).refClock.is_null() {
        IFilterGraph2_SetDefaultSyncSource(core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface));
    }

    if stream_start == 0 && !(*graph).refClock.is_null() {
        IReferenceClock_GetTime((*graph).refClock, core::ptr::addr_of_mut!((*graph).stream_start));
        stream_start = (*graph).stream_start - (*graph).stream_elapsed;
        /* Delay presentation time by 200 ms, to give filters time to
         * initialize. */
        stream_start += (200 * 10000) as REFERENCE_TIME;
    }

    if IMediaSeeking_GetStopPosition(
        core::ptr::addr_of_mut!((*graph).IMediaSeeking_iface),
        core::ptr::addr_of_mut!(stream_stop),
    ) >= 0
    {
        (*graph).stream_stop = stream_stop;
    }

    filter = ((*graph).filters.next as *mut u8)
        .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        let filter_hr: HRESULT = IBaseFilter_Run((*filter).filter, stream_start);
        if hr == S_OK {
            hr = filter_hr;
        }
        filter = ((*filter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
    }

    if hr < 0 {
        WARN!("Failed to start stream, hr %#lx.\n", hr);
    }

    return hr;
}
unsafe extern "system" fn async_run_cb(
    mut instance: *mut TP_CALLBACK_INSTANCE,
    mut context: *mut ::core::ffi::c_void,
    mut work: *mut TP_WORK,
) {
    let mut graph: *mut filter_graph = context as *mut filter_graph;
    let mut filter: *mut filter = ::core::ptr::null_mut::<filter>();
    let mut state: FILTER_STATE = State_Stopped;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("Performing asynchronous state change.\n");
    loop {
        let mut async_filter: *mut IBaseFilter = ::core::ptr::null_mut::<IBaseFilter>();

        hr = S_OK;

        EnterCriticalSection(&raw mut (*graph).cs);

        if (*graph).needs_async_run() == 0 {
            break;
        }

        filter = ((*graph).filters.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(filter, entry) as isize),
        ) as *mut filter;
        while &raw mut (*filter).entry != &raw mut (*graph).filters {
            hr = IBaseFilter_GetState(
                (*filter).filter,
                0,
                &raw mut state,
            );

            if hr == VFW_S_STATE_INTERMEDIATE {
                async_filter = (*filter).filter;
            }

            if hr >= 0
                && state as ::core::ffi::c_uint
                    != State_Paused as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WINE_ERR!("Filter %p reported incorrect state %u.\n", (*filter).filter, state as ::core::ffi::c_uint);
                ERR!("Filter %p reported incorrect state %u.\n", (*filter).filter, state);
            }

            if hr != S_OK {
                break;
            }

            filter = ((*filter).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(filter, entry) as isize),
            ) as *mut filter;
        }

        if hr != VFW_S_STATE_INTERMEDIATE {
            break;
        }

        LeaveCriticalSection(&raw mut (*graph).cs);

        IBaseFilter_GetState(async_filter, 10, &raw mut state);
    }

    if hr == S_OK && (*graph).needs_async_run() as ::core::ffi::c_int != 0 {
        sort_filters(graph);
        graph_start(graph, 0);
        (*graph).set_needs_async_run(0 as ::core::ffi::c_uint);
    }

    LeaveCriticalSection(&raw mut (*graph).cs);
}
unsafe extern "system" fn MediaControl_Run(iface: *mut IMediaControl) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);
    let mut need_async_run: BOOL = (TRUE as i32);
    let mut filter: *mut filter = core::ptr::null_mut::<filter>();
    let mut state: FILTER_STATE = State_Stopped;
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    if (*graph).state == State_Running {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
        return S_OK;
    }

    sort_filters(graph);

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));
    update_render_count(graph);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));

    if (*graph).state == State_Stopped {
        if (*graph).defaultclock != 0 && (*graph).refClock.is_null() {
            IFilterGraph2_SetDefaultSyncSource(core::ptr::addr_of_mut!((*graph).IFilterGraph2_iface));
        }

        filter = ((*graph).filters.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        while core::ptr::addr_of_mut!((*filter).entry)
            != core::ptr::addr_of_mut!((*graph).filters)
        {
            let filter_hr: HRESULT = IBaseFilter_Pause((*filter).filter);
            if hr == S_OK {
                hr = filter_hr;
            }

            /* If a filter returns VFW_S_CANT_CUE, we shouldn't wait for a
             * paused state. */
            let mut filter_hr: HRESULT = filter_hr;
            filter_hr = IBaseFilter_GetState(
                (*filter).filter,
                0,
                core::ptr::addr_of_mut!(state),
            );
            if filter_hr != S_OK && filter_hr != VFW_S_STATE_INTERMEDIATE {
                need_async_run = (FALSE as i32);
            }

            filter = ((*filter).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        }

        if hr < 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
            WARN!("Failed to pause, hr %#lx.\n", hr);
            return hr;
        }
    }

    (*graph).state = State_Running;

    if hr >= 0 {
        if hr != S_OK && need_async_run != 0 {
            if (*graph).async_run_work.is_null() {
                (*graph).async_run_work = CreateThreadpoolWork(
                    Some(
                        async_run_cb,
                    ),
                    graph as PVOID,
                    core::ptr::null_mut::<_TP_CALLBACK_ENVIRON_V1>(),
                ) as *mut TP_WORK;
            }
            (*graph).set_needs_async_run(1 as core::ffi::c_uint);
            SubmitThreadpoolWork((*graph).async_run_work as PTP_WORK);
        } else {
            hr = graph_start(graph, 0);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
    return hr;
}

unsafe extern "system" fn MediaControl_Pause(iface: *mut IMediaControl) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);

    return IMediaFilter_Pause(core::ptr::addr_of_mut!((*graph).IMediaFilter_iface));
}
unsafe extern "system" fn MediaControl_Stop(iface: *mut IMediaControl) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);

    return IMediaFilter_Stop(core::ptr::addr_of_mut!((*graph).IMediaFilter_iface));
}

unsafe extern "system" fn MediaControl_GetState(iface: *mut IMediaControl, mut timeout: LONG, state: *mut OAFilterState) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);

    if timeout < 0 { timeout = (INFINITE) as i32; }

    return IMediaFilter_GetState(core::ptr::addr_of_mut!((*graph).IMediaFilter_iface), timeout as DWORD, state as *mut FILTER_STATE);
}

unsafe extern "system" fn MediaControl_RenderFile(iface: *mut IMediaControl, strFilename: BSTR) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaControl(iface);
    WINE_TRACE!("(%p/%p)->(%s (%p))\n", This, iface, debugstr_w(strFilename as *const WCHAR), strFilename);
    return IFilterGraph2_RenderFile(
        &raw mut (*This).IFilterGraph2_iface,
        strFilename as LPCWSTR,
        ::core::ptr::null::<WCHAR>(),
    );
}
unsafe extern "system" fn MediaControl_AddSourceFilter(
    mut iface: *mut IMediaControl,
    mut strFilename: BSTR,
    mut ppUnk: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaControl(iface);
    WINE_FIXME!("(%p/%p)->(%s (%p), %p): stub !!!\n", This, iface, debugstr_w(strFilename as *const u16), strFilename, ppUnk);
    return S_OK;
}
unsafe extern "system" fn MediaControl_get_FilterCollection(iface: *mut IMediaControl, ppUnk: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaControl(iface);

    FIXME!("(%p/%p)->(%p): stub !!!\n", This, iface, ppUnk);

    return S_OK;
}
unsafe extern "system" fn MediaControl_get_RegFilterCollection(iface: *mut IMediaControl, ppUnk: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaControl(iface);
    WINE_FIXME!("(%p/%p)->(%p): stub !!!\n", This, iface, ppUnk);
    return S_OK;
}

unsafe extern "system" fn wait_pause_cb(instance: *mut TP_CALLBACK_INSTANCE, context: *mut core::ffi::c_void) {
    let control: *mut IMediaControl = context as *mut IMediaControl;
    let mut state: OAFilterState = 0;
    let mut hr: HRESULT = 0;

    hr = IMediaControl_GetState(control, INFINITE as LONG, core::ptr::addr_of_mut!(state));
    if hr != S_OK {
        ERR!("Failed to get paused state, hr %#lx.\n", hr);
    }

    hr = IMediaControl_Stop(control);
    if hr < 0 {
        ERR!("Failed to stop, hr %#lx.\n", hr);
    }

    hr = IMediaControl_GetState(control, INFINITE as LONG, core::ptr::addr_of_mut!(state));
    if hr != S_OK {
        ERR!("Failed to get paused state, hr %#lx.\n", hr);
    }

    IMediaControl_Release(control);
}
unsafe extern "system" fn wait_stop_cb(instance: *mut TP_CALLBACK_INSTANCE, context: *mut core::ffi::c_void) {
    let control: *mut IMediaControl = context as *mut IMediaControl;
    let mut state: OAFilterState = 0;
    let mut hr: HRESULT;
    hr = IMediaControl_GetState(control, INFINITE as LONG, core::ptr::addr_of_mut!(state));
    if hr != S_OK {
        ERR!("Failed to get state, hr %#lx.\n", hr);
    }
    IMediaControl_Release(control);
}

unsafe extern "system" fn MediaControl_StopWhenReady(iface: *mut IMediaControl) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaControl(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p.\n", graph);

    /* Even if we are already stopped, we still pause. */
    hr = IMediaControl_Pause(iface);
    if hr < 0 {
        return hr;
    } else if hr == S_FALSE {
        IMediaControl_AddRef(iface);
        TrySubmitThreadpoolCallback(
            wait_pause_cb as PVOID,
            iface as PVOID,
            (::core::ptr::null_mut::<_TP_CALLBACK_ENVIRON_V1>()).cast(),
        );
        return S_FALSE;
    }

    hr = IMediaControl_Stop(iface);
    if hr < 0 {
        return hr;
    } else if hr == S_FALSE {
        IMediaControl_AddRef(iface);
        TrySubmitThreadpoolCallback(
            wait_stop_cb as PVOID,
            iface as PVOID,
            (::core::ptr::null_mut::<_TP_CALLBACK_ENVIRON_V1>()).cast(),
        );
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IMediaSeeking(iface: *mut IMediaSeeking) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IMediaSeeking_iface);
}

unsafe extern "system" fn MediaSeeking_QueryInterface(iface: *mut IMediaSeeking, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn MediaSeeking_AddRef(iface: *mut IMediaSeeking) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn MediaSeeking_Release(iface: *mut IMediaSeeking) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "C" fn all_renderers_seek(
    mut This: *mut filter_graph,
    mut FoundSeek: fnFoundSeek,
    mut arg: DWORD_PTR,
) -> HRESULT {
    let mut allnotimpl: BOOL = (TRUE as i32);
    let mut hr: HRESULT = 0;
    let mut hr_return: HRESULT = S_OK;
    let mut filter: *mut filter = ::core::ptr::null_mut::<filter>();
    filter = ((*This).filters.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(filter, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut filter;
    while &raw mut (*filter).entry != &raw mut (*This).filters {
        update_seeking(filter);
        if !(*filter).seeking.is_null() {
            hr = (FoundSeek.unwrap_unchecked())(This, (*filter).seeking, arg);
            if hr_return != E_NOTIMPL {
                allnotimpl = (FALSE as i32);
            }
            if hr_return == S_OK
                || hr < 0
                    && hr != E_NOTIMPL
                    && hr_return >= 0
            {
                hr_return = hr;
            }
        }
        filter = ((*filter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(filter, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut filter;
    }
    if allnotimpl != 0 {
        return E_NOTIMPL;
    }
    return hr_return;
}

unsafe extern "system" fn FoundCapabilities(This: *mut filter_graph, seek: *mut IMediaSeeking, pcaps: DWORD_PTR) -> HRESULT {
    let mut hr: HRESULT;
    let mut caps: DWORD = 0;

    hr = IMediaSeeking_GetCapabilities(seek, core::ptr::addr_of_mut!(caps));
    if hr < 0 {
        return hr;
    }

    /* Only add common capabilities everything supports */
    *(pcaps as *mut DWORD) &= caps;

    return hr;
}
unsafe extern "system" fn MediaSeeking_GetCapabilities(iface: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let hr: HRESULT;

    if pCapabilities.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    *pCapabilities = 0xffffffff;

    hr = all_renderers_seek(
        This,
        Some(FoundCapabilities),
        pCapabilities as DWORD_PTR,
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn MediaSeeking_CheckCapabilities(iface: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let mut originalcaps: DWORD = 0;
    let mut hr: HRESULT = 0;

    TRACE!("(%p/%p)->(%p)\n", This, iface, pCapabilities);

    if pCapabilities.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    originalcaps = *pCapabilities;
    hr = all_renderers_seek(
        This,
        Some(FoundCapabilities),
        pCapabilities as DWORD_PTR,
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if hr < 0 {
        return hr;
    }

    if *pCapabilities == 0 {
        return E_FAIL;
    }
    if *pCapabilities != originalcaps {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "system" fn MediaSeeking_IsFormatSupported(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    if pFormat.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(&raw const TIME_FORMAT_MEDIA_TIME, pFormat) == false {
        WARN!("Unhandled time format %s\n", debugstr_guid(pFormat));
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_QueryPreferredFormat(iface: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    if pFormat.is_null() {
        return E_POINTER;
    }

    memcpy(
        pFormat as *mut core::ffi::c_void,
        core::ptr::addr_of!(TIME_FORMAT_MEDIA_TIME) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_GetTimeFormat(iface: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    if pFormat.is_null() {
        return E_POINTER;
    }

    memcpy(
        pFormat as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).timeformatseek) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );

    return S_OK;
}
unsafe extern "system" fn MediaSeeking_IsUsingTimeFormat(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    if pFormat.is_null() {
        return E_POINTER;
    }

    if memcmp(pFormat as *const core::ffi::c_void, core::ptr::addr_of!((*This).timeformatseek) as *const core::ffi::c_void, core::mem::size_of::<GUID>()) != 0 {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_SetTimeFormat(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    if pFormat.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of!(TIME_FORMAT_MEDIA_TIME), pFormat) == false {
        return E_INVALIDARG;
    }

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_GetDuration(iface: *mut IMediaSeeking, duration: *mut LONGLONG) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let mut hr: HRESULT = E_NOTIMPL;
    let mut filter_hr: HRESULT = 0;
    let mut filter_duration: LONGLONG = 0;
    let mut filter: *mut filter = core::ptr::null_mut::<filter>();

    if duration.is_null() {
        return E_POINTER;
    }

    *duration = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    filter = ((*graph).filters.next as *mut u8)
        .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        'body: {
            update_seeking(filter);
            if (*filter).seeking.is_null() {
                break 'body;
            }

            filter_hr = IMediaSeeking_GetDuration((*filter).seeking, core::ptr::addr_of_mut!(filter_duration));
            if filter_hr >= 0 {
                hr = S_OK;
                *duration = max!(*duration, filter_duration);
            } else if filter_hr != E_NOTIMPL {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
                return filter_hr;
            }
        }
        filter = ((*filter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    return hr;
}

unsafe extern "system" fn MediaSeeking_GetStopPosition(
    iface: *mut IMediaSeeking,
    stop: *mut LONGLONG,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let mut hr: HRESULT = E_NOTIMPL;
    let mut filter_hr: HRESULT = 0;
    let mut filter: *mut filter = core::ptr::null_mut::<filter>();
    let mut filter_stop: LONGLONG = 0;

    if stop.is_null() {
        return E_POINTER;
    }

    *stop = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    filter = ((*graph).filters.next as *mut u8)
        .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        'body: {
            update_seeking(filter);
            if (*filter).seeking.is_null() {
                break 'body;
            }

            filter_hr = IMediaSeeking_GetStopPosition(
                (*filter).seeking,
                core::ptr::addr_of_mut!(filter_stop),
            );
            if filter_hr >= 0 {
                hr = S_OK;
                *stop = max!(*stop, filter_stop);
            } else if filter_hr != E_NOTIMPL {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
                return filter_hr;
            }
        }
        filter = ((*filter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    return hr;
}

unsafe extern "system" fn MediaSeeking_GetCurrentPosition(iface: *mut IMediaSeeking, current: *mut LONGLONG) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let mut ret: LONGLONG = (*graph).current_pos;

    if current.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    if (*graph).state == State_Running && (*graph).needs_async_run() == 0 && !(*graph).refClock.is_null() {
        let mut time: REFERENCE_TIME = 0;
        IReferenceClock_GetTime((*graph).refClock, core::ptr::addr_of_mut!(time));
        if time != 0 {
            ret += time - (*graph).stream_start;
            if ret > (*graph).stream_stop {
                ret = (*graph).stream_stop;
            }
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    *current = ret;

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_ConvertTimeFormat(
    iface: *mut IMediaSeeking,
    pTarget: *mut LONGLONG,
    mut pTargetFormat: *const GUID,
    Source: LONGLONG,
    mut pSourceFormat: *const GUID,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaSeeking(iface);
    TRACE!(
        "graph %p, target %p, target_format %s, source %I64d, source_format %s.\n",
        This,
        pTarget,
        debugstr_guid(pTargetFormat),
        Source,
        debugstr_guid(pSourceFormat)
    );

    if pSourceFormat.is_null() {
        pSourceFormat = core::ptr::addr_of_mut!((*This).timeformatseek) as *const GUID;
    }

    if pTargetFormat.is_null() {
        pTargetFormat = core::ptr::addr_of_mut!((*This).timeformatseek) as *const GUID;
    }

    if IsEqualGUID!(pTargetFormat, pSourceFormat) {
        *pTarget = Source;
    } else {
        FIXME!(
            "conversion %s->%s not supported\n",
            debugstr_guid(pSourceFormat),
            debugstr_guid(pTargetFormat)
        );
    }

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_SetPositions(iface: *mut IMediaSeeking, current_ptr: *mut LONGLONG, current_flags: DWORD, stop_ptr: *mut LONGLONG, stop_flags: DWORD) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let mut hr: HRESULT = E_NOTIMPL;
    let mut filter_hr: HRESULT;
    let mut filter: *mut filter;
    let mut state: FILTER_STATE;

    if !current_ptr.is_null() {
        TRACE!("Setting current position to %I64d (%s seconds).\n", *current_ptr, debugstr_time(*current_ptr));
    }
    if !stop_ptr.is_null() {
        TRACE!("Setting stop position to %I64d (%s seconds).\n", *stop_ptr, debugstr_time(*stop_ptr));
    }

    if (current_flags & 0x7) != AM_SEEKING_AbsolutePositioning as DWORD
        && (current_flags & 0x7) != AM_SEEKING_NoPositioning as DWORD
    {
        FIXME!("Unhandled current_flags %#lx.\n", current_flags & 0x7);
    }

    if (stop_flags & 0x7) != AM_SEEKING_NoPositioning as DWORD
        && (stop_flags & 0x7) != AM_SEEKING_AbsolutePositioning as DWORD
    {
        FIXME!("Unhandled stop_flags %#lx.\n", stop_flags & 0x7);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    state = (*graph).state;
    if state == State_Running && (*graph).needs_async_run() == 0 {
        IMediaControl_Pause(core::ptr::addr_of_mut!((*graph).IMediaControl_iface));
    }

    filter = ((*graph).filters.next as *mut u8).offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        let mut current: LONGLONG = if !current_ptr.is_null() { *current_ptr } else { 0 };
        let mut stop: LONGLONG = if !stop_ptr.is_null() { *stop_ptr } else { 0 };

        update_seeking(filter);
        if (*filter).seeking.is_null() {
            filter = ((*filter).entry.next as *mut u8).offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
            continue;
        }

        filter_hr = IMediaSeeking_SetPositions(
            (*filter).seeking,
            core::ptr::addr_of_mut!(current),
            current_flags | AM_SEEKING_ReturnTime as DWORD,
            core::ptr::addr_of_mut!(stop),
            stop_flags,
        );
        if filter_hr >= 0 {
            hr = S_OK;

            if !current_ptr.is_null() && (current_flags & AM_SEEKING_ReturnTime as DWORD) != 0 {
                *current_ptr = current;
            }
            if !stop_ptr.is_null() && (stop_flags & AM_SEEKING_ReturnTime as DWORD) != 0 {
                *stop_ptr = stop;
            }
            (*graph).current_pos = current;
        } else if filter_hr != E_NOTIMPL {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
            return filter_hr;
        }

        filter = ((*filter).entry.next as *mut u8).offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    }

    if (current_flags & 0x7) != AM_SEEKING_NoPositioning as DWORD && !(*graph).refClock.is_null() {
        IReferenceClock_GetTime((*graph).refClock, core::ptr::addr_of_mut!((*graph).stream_start));
        (*graph).stream_elapsed = 0;
    }

    if state == State_Running && (*graph).needs_async_run() == 0 {
        IMediaControl_Run(core::ptr::addr_of_mut!((*graph).IMediaControl_iface));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
    return hr;
}

unsafe extern "system" fn MediaSeeking_GetPositions(
    iface: *mut IMediaSeeking,
    current: *mut LONGLONG,
    stop: *mut LONGLONG,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaSeeking(iface);
    let mut hr: HRESULT = S_OK;

    if !current.is_null() {
        hr = IMediaSeeking_GetCurrentPosition(iface, current);
    }
    if (hr >= 0) && !stop.is_null() {
        hr = IMediaSeeking_GetStopPosition(iface, stop);
    }

    return hr;
}

unsafe extern "system" fn MediaSeeking_GetAvailable(
    iface: *mut IMediaSeeking,
    pEarliest: *mut LONGLONG,
    pLatest: *mut LONGLONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p/%p)->(%p, %p): stub !!!\n", This, iface, pEarliest, pLatest);
    return S_OK;
}

unsafe extern "system" fn MediaSeeking_SetRate(iface: *mut IMediaSeeking, dRate: f64) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    FIXME!("(%p/%p)->(%f): stub !!!\n", This, iface, dRate);

    return S_OK;
}

unsafe extern "system" fn MediaSeeking_GetRate(iface: *mut IMediaSeeking, pdRate: *mut f64) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaSeeking(iface);
    WINE_FIXME!("(%p/%p)->(%p): stub !!!\n", This, iface, pdRate);
    if pdRate.is_null() {
        return E_POINTER;
    }
    *pdRate = 1.0f64;
    return S_OK;
}

unsafe extern "system" fn MediaSeeking_GetPreroll(iface: *mut IMediaSeeking, pllPreroll: *mut LONGLONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaSeeking(iface);

    return S_OK;
}

unsafe extern "C" fn impl_from_IMediaPosition(iface: *mut IMediaPosition) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IMediaPosition_iface);
}

unsafe extern "system" fn MediaPosition_QueryInterface(iface: *mut IMediaPosition, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaPosition(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn MediaPosition_AddRef(iface: *mut IMediaPosition) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaPosition(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn MediaPosition_Release(iface: *mut IMediaPosition) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaPosition(iface);
    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "system" fn MediaPosition_GetTypeInfoCount(iface: *mut IMediaPosition, count: *mut UINT) -> HRESULT {
    *count = 1;
    return S_OK;
}
unsafe extern "system" fn MediaPosition_GetTypeInfo(
    mut iface: *mut IMediaPosition,
    mut index: UINT,
    mut lcid: LCID,
    mut typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("iface %p, index %u, lcid %#lx, typeinfo %p.\n", iface, index, lcid, typeinfo);
    return strmbase_get_typeinfo(IMediaPosition_tid, typeinfo);
}

unsafe extern "system" fn MediaPosition_GetIDsOfNames(
    iface: *mut IMediaPosition,
    iid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, iid %s, names %p, count %u, lcid %#lx, ids %p.\n", iface, debugstr_guid(iid as *const _GUID), names, count, lcid, ids);
    hr = strmbase_get_typeinfo(IMediaPosition_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn MediaPosition_Invoke(
    iface: *mut IMediaPosition,
    id: DISPID,
    iid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excepinfo: *mut EXCEPINFO,
    error_arg: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, id %ld, iid %s, lcid %#lx, flags %#x, params %p, result %p, excepinfo %p, error_arg %p.\n", iface, id, debugstr_guid(iid as *const GUID), lcid, flags as i32, params, result, excepinfo, error_arg);
    hr = strmbase_get_typeinfo(IMediaPosition_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            id as MEMBERID,
            flags,
            params,
            result,
            excepinfo,
            error_arg,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "C" fn ConvertFromREFTIME(seek: *mut IMediaSeeking, time_in: REFTIME, time_out: *mut LONGLONG) -> HRESULT {
    let mut time_format: GUID = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    hr = MediaSeeking_GetTimeFormat(seek, core::ptr::addr_of_mut!(time_format));
    if hr < 0 {
        return hr;
    }
    if IsEqualGUID!(core::ptr::addr_of!(TIME_FORMAT_MEDIA_TIME), core::ptr::addr_of!(time_format)) == false
    {
        return E_NOTIMPL;
    }

    *time_out = (time_in * 10000000 as REFTIME) as LONGLONG; /* convert from 1 second intervals to 100 ns intervals */
    return S_OK;
}

unsafe extern "C" fn ConvertToREFTIME(
    seek: *mut IMediaSeeking,
    time_in: LONGLONG,
    time_out: *mut REFTIME,
) -> HRESULT {
    let mut time_format: GUID = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = MediaSeeking_GetTimeFormat(seek, core::ptr::addr_of_mut!(time_format));
    if hr < 0 {
        return hr;
    }
    if !IsEqualGUID!(
        core::ptr::addr_of!(TIME_FORMAT_MEDIA_TIME),
        core::ptr::addr_of!(time_format),
    ) != false
    {
        return E_NOTIMPL;
    }

    *time_out = (time_in as REFTIME) / (10000000 as REFTIME); /* convert from 100 ns intervals to 1 second intervals */
    return S_OK;
}

unsafe extern "system" fn MediaPosition_get_Duration(
    mut iface: *mut IMediaPosition,
    mut plength: *mut REFTIME,
) -> HRESULT {
    let mut duration: LONGLONG = 0;
    let mut This: *mut filter_graph = impl_from_IMediaPosition(iface);
    let mut hr: HRESULT = IMediaSeeking_GetDuration(
        core::ptr::addr_of_mut!((*This).IMediaSeeking_iface),
        core::ptr::addr_of_mut!(duration),
    );
    if hr < 0 {
        return hr;
    }
    return ConvertToREFTIME(
        core::ptr::addr_of_mut!((*This).IMediaSeeking_iface),
        duration,
        plength,
    );
}

unsafe extern "system" fn MediaPosition_put_CurrentPosition(iface: *mut IMediaPosition, llTime: REFTIME) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaPosition(iface);
    let mut reftime: LONGLONG = 0;
    let mut hr: HRESULT = 0;

    hr = ConvertFromREFTIME(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), llTime, core::ptr::addr_of_mut!(reftime));
    if hr < 0 {
        return hr;
    }
    return IMediaSeeking_SetPositions(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), core::ptr::addr_of_mut!(reftime),
            1 as DWORD /* AM_SEEKING_AbsolutePositioning */, core::ptr::null_mut(), 0 as DWORD /* AM_SEEKING_NoPositioning */);
}

unsafe extern "system" fn MediaPosition_get_CurrentPosition(iface: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaPosition(iface);
    let mut pos: LONGLONG = 0;
    let mut hr: HRESULT = 0;

    hr = IMediaSeeking_GetCurrentPosition(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), &mut pos);
    if hr < 0 {
        return hr;
    }
    return ConvertToREFTIME(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), pos, pllTime);
}

unsafe extern "system" fn MediaPosition_get_StopTime(iface: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaPosition(iface);
    let mut pos: LONGLONG = 0;
    let mut hr: HRESULT = IMediaSeeking_GetStopPosition(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), core::ptr::addr_of_mut!(pos));
    if hr < 0 {
        return hr;
    }
    return ConvertToREFTIME(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), pos, pllTime);
}

unsafe extern "system" fn MediaPosition_put_StopTime(iface: *mut IMediaPosition, llTime: REFTIME) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaPosition(iface);
    let mut reftime: LONGLONG = 0;
    let mut hr: HRESULT;

    hr = ConvertFromREFTIME(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), llTime, core::ptr::addr_of_mut!(reftime));
    if (hr < 0) {
        return hr;
    }
    return IMediaSeeking_SetPositions(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), core::ptr::null_mut(), AM_SEEKING_NoPositioning as DWORD,
            core::ptr::addr_of_mut!(reftime), AM_SEEKING_AbsolutePositioning as DWORD);
}
unsafe extern "system" fn MediaPosition_get_PrerollTime(
    iface: *mut IMediaPosition,
    pllTime: *mut REFTIME,
) -> HRESULT {
    // FIXME("(%p)->(%p) stub!\n", iface, pllTime);
    E_NOTIMPL
}
unsafe extern "system" fn MediaPosition_put_PrerollTime(
    iface: *mut IMediaPosition,
    llTime: REFTIME,
) -> HRESULT {
    // FIXME("(%p)->(%f) stub!\n", iface, llTime);
    E_NOTIMPL
}

unsafe extern "system" fn MediaPosition_put_Rate(mut iface: *mut IMediaPosition, mut dRate: f64) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaPosition(iface);
    return IMediaSeeking_SetRate(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), dRate);
}

unsafe extern "system" fn MediaPosition_get_Rate(iface: *mut IMediaPosition, pdRate: *mut f64) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaPosition(iface);
    return IMediaSeeking_GetRate(core::ptr::addr_of_mut!((*This).IMediaSeeking_iface), pdRate);
}
unsafe extern "system" fn MediaPosition_CanSeekForward(
    iface: *mut IMediaPosition,
    pCanSeekForward: *mut LONG,
) -> HRESULT {
    // FIXME("(%p)->(%p) stub!\n", iface, pCanSeekForward);
    E_NOTIMPL
}
unsafe extern "system" fn MediaPosition_CanSeekBackward(
    iface: *mut IMediaPosition,
    pCanSeekBackward: *mut LONG,
) -> HRESULT {
    // FIXME("(%p)->(%p) stub!\n", iface, pCanSeekBackward);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IObjectWithSite(iface: *mut IObjectWithSite) -> *mut filter_graph {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(filter_graph, IObjectWithSite_iface)) as *mut filter_graph;
}
unsafe extern "system" fn ObjectWithSite_QueryInterface(iface: *mut IObjectWithSite, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IObjectWithSite(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}
unsafe extern "system" fn ObjectWithSite_AddRef(iface: *mut IObjectWithSite) -> ULONG {
    let graph: *mut filter_graph = impl_from_IObjectWithSite(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn ObjectWithSite_Release(iface: *mut IObjectWithSite) -> ULONG {
    let graph: *mut filter_graph = impl_from_IObjectWithSite(iface);
    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "system" fn ObjectWithSite_SetSite(iface: *mut IObjectWithSite, pUnkSite: *mut IUnknown) -> HRESULT {
    let This: *mut filter_graph = impl_from_IObjectWithSite(iface);
    TRACE!("(%p/%p)->()\n", iface, pUnkSite);
    if !(*This).pSite.is_null() {
        IUnknown_Release((*This).pSite);
    }
    (*This).pSite = pUnkSite;
    IUnknown_AddRef((*This).pSite);
    return S_OK;
}

unsafe extern "system" fn ObjectWithSite_GetSite(iface: *mut IObjectWithSite, riid: REFIID, ppvSite: *mut PVOID) -> HRESULT {
    let This: *mut filter_graph = impl_from_IObjectWithSite(iface);

    *ppvSite = core::ptr::null_mut();
    if (*This).pSite.is_null() {
        return E_FAIL;
    } else {
        return IUnknown_QueryInterface((*This).pSite, riid, ppvSite);
    }
}

unsafe extern "C" fn GetTargetInterface(
    mut pGraph: *mut filter_graph,
    riid: *const IID,
    mut ppvObj: *mut LPVOID,
) -> HRESULT {
    let mut filter: *mut filter = ::core::ptr::null_mut::<filter>();
    let mut hr: HRESULT = 0;
    let mut entry: ::core::ffi::c_int = 0;

    /* Check if the interface type is already registered */
    entry = 0 as ::core::ffi::c_int;
    while entry < (*pGraph).nItfCacheEntries {
        if riid == (*pGraph).ItfCacheEntries[entry as usize].riid {
            if !(*pGraph).ItfCacheEntries[entry as usize].iface.is_null() {
                /* Return the interface if available */
                *ppvObj = (*pGraph).ItfCacheEntries[entry as usize].iface as LPVOID;
                return S_OK;
            }
            break;
        }
        entry += 1;
    }

    if entry >= MAX_ITF_CACHE_ENTRIES as ::core::ffi::c_int {
        WINE_FIXME!("Not enough space to store interface in the cache\n");
        return E_OUTOFMEMORY;
    }

    /* Find a filter supporting the requested interface */
    filter = ((*pGraph).filters.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(filter, entry) as isize),
    ) as *mut filter;
    while &raw mut (*filter).entry != &raw mut (*pGraph).filters {
        hr = IBaseFilter_QueryInterface(
            (*filter).filter,
            riid,
            ppvObj as *mut *mut ::core::ffi::c_void,
        );
        if hr == S_OK {
            (*pGraph).ItfCacheEntries[entry as usize].riid = riid;
            (*pGraph).ItfCacheEntries[entry as usize].filter = (*filter).filter;
            (*pGraph).ItfCacheEntries[entry as usize].iface = *ppvObj as *mut IUnknown;
            if entry >= (*pGraph).nItfCacheEntries {
                (*pGraph).nItfCacheEntries += 1;
            }
            return S_OK;
        }
        if hr != E_NOINTERFACE {
            return hr;
        }
        filter = ((*filter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(filter, entry) as isize),
        ) as *mut filter;
    }

    return if IsEqualGUID!(riid, &raw const IID_IBasicAudio) {
        E_NOTIMPL
    } else {
        E_NOINTERFACE
    };
}

unsafe extern "C" fn impl_from_IBasicAudio(iface: *mut IBasicAudio) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IBasicAudio_iface);
}

unsafe extern "system" fn BasicAudio_QueryInterface(iface: *mut IBasicAudio, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IBasicAudio(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn BasicAudio_AddRef(iface: *mut IBasicAudio) -> ULONG {
    let graph: *mut filter_graph = impl_from_IBasicAudio(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn BasicAudio_Release(iface: *mut IBasicAudio) -> ULONG {
    let graph: *mut filter_graph = impl_from_IBasicAudio(iface);
    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "system" fn BasicAudio_GetTypeInfoCount(iface: *mut IBasicAudio, count: *mut UINT) -> HRESULT {
    *count = 1;
    return S_OK;
}
unsafe extern "system" fn BasicAudio_GetTypeInfo(
    iface: *mut IBasicAudio,
    index: UINT,
    lcid: LCID,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("iface %p, index %u, lcid %#lx, typeinfo %p.\n", iface, index, lcid, typeinfo);
    return strmbase_get_typeinfo(IBasicAudio_tid, typeinfo);
}

unsafe extern "system" fn BasicAudio_GetIDsOfNames(
    iface: *mut IBasicAudio,
    iid: REFIID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = strmbase_get_typeinfo(IBasicAudio_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn BasicAudio_Invoke(iface: *mut IBasicAudio, id: DISPID, iid: REFIID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, result: *mut VARIANT, excepinfo: *mut EXCEPINFO, error_arg: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = strmbase_get_typeinfo(IBasicAudio_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, id, flags, params, result, excepinfo, error_arg);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn BasicAudio_put_Volume(iface: *mut IBasicAudio, lVolume: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicAudio(iface);
    let mut pBasicAudio: *mut IBasicAudio = core::ptr::null_mut::<IBasicAudio>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, volume %ld.\n", This, lVolume);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicAudio),
        core::ptr::addr_of_mut!(pBasicAudio) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicAudio_put_Volume(pBasicAudio, lVolume);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicAudio_get_Volume(iface: *mut IBasicAudio, plVolume: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicAudio(iface);
    let mut pBasicAudio: *mut IBasicAudio = core::ptr::null_mut::<IBasicAudio>();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(&raw mut (*This).cs);

    hr = GetTargetInterface(This, &raw const IID_IBasicAudio, &raw mut pBasicAudio as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicAudio_get_Volume(pBasicAudio, plVolume);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "system" fn BasicAudio_put_Balance(iface: *mut IBasicAudio, lBalance: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicAudio(iface);
    let mut pBasicAudio: *mut IBasicAudio = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("graph %p, balance %ld.\n", This, lBalance);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicAudio),
        &mut pBasicAudio as *mut *mut IBasicAudio as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicAudio_put_Balance(pBasicAudio, lBalance);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicAudio_get_Balance(iface: *mut IBasicAudio, plBalance: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicAudio(iface);
    let mut pBasicAudio: *mut IBasicAudio = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicAudio),
        core::ptr::addr_of_mut!(pBasicAudio) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicAudio_get_Balance(pBasicAudio, plBalance);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "C" fn impl_from_IBasicVideo2(iface: *mut IBasicVideo2) -> *mut filter_graph {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(filter_graph, IBasicVideo2_iface)) as *mut filter_graph;
}

unsafe extern "system" fn BasicVideo_QueryInterface(iface: *mut IBasicVideo2, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IBasicVideo2(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}
unsafe extern "system" fn BasicVideo_AddRef(iface: *mut IBasicVideo2) -> ULONG {
    let graph: *mut filter_graph = impl_from_IBasicVideo2(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn BasicVideo_Release(iface: *mut IBasicVideo2) -> ULONG {
    let graph: *mut filter_graph = impl_from_IBasicVideo2(iface);
    return IUnknown_Release((*graph).outer_unk);
}
unsafe extern "system" fn BasicVideo_GetTypeInfoCount(iface: *mut IBasicVideo2, count: *mut UINT) -> HRESULT {
    *count = 1;
    return S_OK;
}

unsafe extern "system" fn BasicVideo_GetTypeInfo(
    iface: *mut IBasicVideo2,
    index: UINT,
    lcid: LCID,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("iface %p, index %u, lcid %#lx, typeinfo %p.\n", iface, index, lcid, typeinfo);
    return strmbase_get_typeinfo(IBasicVideo_tid, typeinfo);
}
unsafe extern "system" fn BasicVideo_GetIDsOfNames(
    mut iface: *mut IBasicVideo2,
    iid: *const IID,
    mut names: *mut LPOLESTR,
    mut count: UINT,
    mut lcid: LCID,
    mut ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, iid %s, names %p, count %u, lcid %#lx, ids %p.\n", iface, debugstr_guid(iid as *const _GUID), names, count, lcid, ids);
    hr = strmbase_get_typeinfo(IBasicVideo_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn BasicVideo_Invoke(
    iface: *mut IBasicVideo2,
    id: DISPID,
    iid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excepinfo: *mut EXCEPINFO,
    error_arg: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = strmbase_get_typeinfo(IBasicVideo_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            id as MEMBERID,
            flags,
            params,
            result,
            excepinfo,
            error_arg,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn BasicVideo_get_AvgTimePerFrame(iface: *mut IBasicVideo2, pAvgTimePerFrame: *mut REFTIME) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(&raw mut (*This).cs);

    hr = GetTargetInterface(This, &raw const IID_IBasicVideo, &raw mut pBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_get_AvgTimePerFrame(pBasicVideo, pAvgTimePerFrame);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "system" fn BasicVideo_get_BitRate(iface: *mut IBasicVideo2, pBitRate: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_BitRate(pBasicVideo, pBitRate);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_BitErrorRate(iface: *mut IBasicVideo2, pBitErrorRate: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_BitErrorRate(pBasicVideo, pBitErrorRate);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_VideoWidth(
    mut iface: *mut IBasicVideo2,
    mut pVideoWidth: *mut LONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, pVideoWidth);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_VideoWidth(pBasicVideo, pVideoWidth);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_VideoHeight(iface: *mut IBasicVideo2, pVideoHeight: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), &raw mut pBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_get_VideoHeight(pBasicVideo, pVideoHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_put_SourceLeft(iface: *mut IBasicVideo2, SourceLeft: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_put_SourceLeft(pBasicVideo, SourceLeft);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_SourceLeft(iface: *mut IBasicVideo2, pSourceLeft: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    // TRACE("(%p/%p)->(%p)\n", This, iface, pSourceLeft);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_SourceLeft(pBasicVideo, pSourceLeft);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_put_SourceWidth(iface: *mut IBasicVideo2, SourceWidth: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;

    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl as i32,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/directx/wine/quartz/filtergraph.c\0".as_ptr() as *const i8,
            b"BasicVideo_put_SourceWidth\0".as_ptr() as *const i8,
            3306i32,
            b"graph %p, width %ld.\n\0".as_ptr() as *const i8,
            This,
            SourceWidth,
        );
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        &mut pBasicVideo as *mut *mut IBasicVideo as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_put_SourceWidth(pBasicVideo, SourceWidth);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_SourceWidth(iface: *mut IBasicVideo2, pSourceWidth: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_SourceWidth(pBasicVideo, pSourceWidth);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_put_SourceTop(iface: *mut IBasicVideo2, SourceTop: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, top %ld.\n", This, SourceTop);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_put_SourceTop(pBasicVideo, SourceTop);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_SourceTop(iface: *mut IBasicVideo2, pSourceTop: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, pSourceTop);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_SourceTop(pBasicVideo, pSourceTop);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_put_SourceHeight(iface: *mut IBasicVideo2, SourceHeight: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, height %ld.\n", This, SourceHeight);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_put_SourceHeight(pBasicVideo, SourceHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_SourceHeight(
    iface: *mut IBasicVideo2,
    pSourceHeight: *mut LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, pSourceHeight);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_get_SourceHeight(pBasicVideo, pSourceHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_put_DestinationLeft(iface: *mut IBasicVideo2, DestinationLeft: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, left %ld.\n", This, DestinationLeft);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_put_DestinationLeft(pBasicVideo, DestinationLeft);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_DestinationLeft(iface: *mut IBasicVideo2, pDestinationLeft: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p/%p)->(%p)\n", This, iface, pDestinationLeft);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, &IID_IBasicVideo, &mut pBasicVideo as *mut *mut IBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_get_DestinationLeft(pBasicVideo, pDestinationLeft);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn BasicVideo_put_DestinationWidth(
    mut iface: *mut IBasicVideo2,
    mut DestinationWidth: LONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, width %ld.\n", This, DestinationWidth);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_put_DestinationWidth(pBasicVideo, DestinationWidth);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_DestinationWidth(iface: *mut IBasicVideo2, pDestinationWidth: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_get_DestinationWidth(pBasicVideo, pDestinationWidth);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn BasicVideo_put_DestinationTop(iface: *mut IBasicVideo2, DestinationTop: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("graph %p, top %ld.\n", This, DestinationTop);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), &mut pBasicVideo as *mut *mut IBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_put_DestinationTop(pBasicVideo, DestinationTop);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_get_DestinationTop(iface: *mut IBasicVideo2, pDestinationTop: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), &mut pBasicVideo as *mut *mut IBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_get_DestinationTop(pBasicVideo, pDestinationTop);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_put_DestinationHeight(iface: *mut IBasicVideo2, DestinationHeight: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, height %ld.\n", This, DestinationHeight);

    EnterCriticalSection(&raw mut (*This).cs);

    hr = GetTargetInterface(This, &raw const IID_IBasicVideo, &raw mut pBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_put_DestinationHeight(pBasicVideo, DestinationHeight);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "system" fn BasicVideo_get_DestinationHeight(iface: *mut IBasicVideo2, pDestinationHeight: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), &raw mut pBasicVideo as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_get_DestinationHeight(pBasicVideo, pDestinationHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_SetSourcePosition(iface: *mut IBasicVideo2, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT;
    WINE_TRACE!("graph %p, left %ld, top %ld, width %ld, height %ld.\n", This, Left, Top, Width, Height);
    EnterCriticalSection(&raw mut (*This).cs);
    hr = GetTargetInterface(
        This,
        &raw const IID_IBasicVideo,
        &raw mut pBasicVideo as *mut LPVOID,
    );
    if hr == S_OK {
        hr = IBasicVideo_SetSourcePosition(pBasicVideo, Left, Top, Width, Height);
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    return hr;
}

unsafe extern "system" fn BasicVideo_GetSourcePosition(iface: *mut IBasicVideo2, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p/%p)->(%p, %p, %p, %p)\n", This, iface, pLeft, pTop, pWidth, pHeight);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_GetSourcePosition(pBasicVideo, pLeft, pTop, pWidth, pHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_SetDefaultSourcePosition(iface: *mut IBasicVideo2) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p/%p)->()\n", This, iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_SetDefaultSourcePosition(pBasicVideo);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn BasicVideo_SetDestinationPosition(iface: *mut IBasicVideo2, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("graph %p, left %ld, top %ld, width %ld, height %ld.\n", This, Left, Top, Width, Height);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_SetDestinationPosition(pBasicVideo, Left, Top, Width, Height);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_GetDestinationPosition(
    iface: *mut IBasicVideo2,
    pLeft: *mut LONG,
    pTop: *mut LONG,
    pWidth: *mut LONG,
    pHeight: *mut LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "(%p/%p)->(%p, %p, %p, %p)\n",
        This,
        iface,
        pLeft,
        pTop,
        pWidth,
        pHeight
    );

    EnterCriticalSection(&raw mut (*This).cs);

    hr = GetTargetInterface(
        This,
        &raw const IID_IBasicVideo,
        &raw mut pBasicVideo as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_GetDestinationPosition(pBasicVideo, pLeft, pTop, pWidth, pHeight);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "system" fn BasicVideo_SetDefaultDestinationPosition(iface: *mut IBasicVideo2) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_SetDefaultDestinationPosition(pBasicVideo);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_GetVideoSize(iface: *mut IBasicVideo2, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_GetVideoSize(pBasicVideo, pWidth, pHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn BasicVideo_GetVideoPaletteEntries(
    iface: *mut IBasicVideo2,
    StartIndex: LONG,
    Entries: LONG,
    pRetrieved: *mut LONG,
    pPalette: *mut LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT;

    WINE_TRACE!("graph %p, start_index %ld, count %ld, ret_count %p, entries %p.\n", This, StartIndex, Entries, pRetrieved, pPalette);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_GetVideoPaletteEntries(pBasicVideo, StartIndex, Entries, pRetrieved, pPalette);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_GetCurrentImage(iface: *mut IBasicVideo2, pBufferSize: *mut LONG, pDIBImage: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IBasicVideo), core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID);

    if hr == S_OK {
        hr = IBasicVideo_GetCurrentImage(pBasicVideo, pBufferSize, pDIBImage);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_IsUsingDefaultSource(iface: *mut IBasicVideo2) -> HRESULT {
    let This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(pBasicVideo) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = IBasicVideo_IsUsingDefaultSource(pBasicVideo);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn BasicVideo_IsUsingDefaultDestination(iface: *mut IBasicVideo2) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->()\n", This, iface);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo),
        &mut pBasicVideo as *mut *mut IBasicVideo as *mut LPVOID,
    );
    if hr == S_OK {
        hr = IBasicVideo_IsUsingDefaultDestination(pBasicVideo);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe extern "system" fn BasicVideo2_GetPreferredAspectRatio(iface: *mut IBasicVideo2, plAspectX: *mut LONG, plAspectY: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IBasicVideo2(iface);
    let mut pBasicVideo2: *mut IBasicVideo2 = core::ptr::null_mut::<IBasicVideo2>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->()\n", This, iface);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IBasicVideo2),
        core::ptr::addr_of_mut!(pBasicVideo2) as *mut LPVOID,
    );

    if hr == S_OK {
        hr = BasicVideo2_GetPreferredAspectRatio(iface, plAspectX, plAspectY);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "C" fn impl_from_IVideoWindow(iface: *mut IVideoWindow) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IVideoWindow_iface);
}

unsafe extern "system" fn VideoWindow_QueryInterface(iface: *mut IVideoWindow, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IVideoWindow(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn VideoWindow_AddRef(iface: *mut IVideoWindow) -> ULONG {
    let mut graph: *mut filter_graph = impl_from_IVideoWindow(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn VideoWindow_Release(iface: *mut IVideoWindow) -> ULONG {
    let graph: *mut filter_graph = impl_from_IVideoWindow(iface);
    return IUnknown_Release((*graph).outer_unk);
}
#[no_mangle]
pub unsafe extern "system" fn VideoWindow_GetTypeInfoCount(iface: *mut IVideoWindow, count: *mut UINT) -> HRESULT {
    *count = 1;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn VideoWindow_GetTypeInfo(
    iface: *mut IVideoWindow,
    index: UINT,
    lcid: LCID,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("iface %p, index %u, lcid %#lx, typeinfo %p.\n", iface, index, lcid, typeinfo);
    return strmbase_get_typeinfo(IVideoWindow_tid, typeinfo);
}

#[no_mangle]
pub unsafe extern "system" fn VideoWindow_GetIDsOfNames(
    iface: *mut IVideoWindow,
    iid: REFIID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ({
        hr = strmbase_get_typeinfo(IVideoWindow_tid, &raw mut typeinfo);
        hr
    }) >= 0
    {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn VideoWindow_Invoke(
    mut iface: *mut IVideoWindow,
    mut id: DISPID,
    iid: *const IID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut result: *mut VARIANT,
    mut excepinfo: *mut EXCEPINFO,
    mut error_arg: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, id %ld, iid %s, lcid %#lx, flags %#x, params %p, result %p, excepinfo %p, error_arg %p.\n", iface, id, debugstr_guid(iid as *const _GUID), lcid, flags as i32, params, result, excepinfo, error_arg);
    hr = strmbase_get_typeinfo(IVideoWindow_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            id as MEMBERID,
            flags,
            params,
            result,
            excepinfo,
            error_arg,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn VideoWindow_put_Caption(iface: *mut IVideoWindow, strCaption: BSTR) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_Caption(pVideoWindow, strCaption);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn VideoWindow_get_Caption(
    mut iface: *mut IVideoWindow,
    mut strCaption: *mut BSTR,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = ::core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, strCaption);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_get_Caption(pVideoWindow, strCaption);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe extern "system" fn VideoWindow_put_WindowStyle(iface: *mut IVideoWindow, WindowStyle: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT;
    WINE_TRACE!("graph %p, style %#lx.\n", This, WindowStyle);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_put_WindowStyle(pVideoWindow, WindowStyle);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}
unsafe extern "system" fn VideoWindow_get_WindowStyle(iface: *mut IVideoWindow, WindowStyle: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IVideoWindow), core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID);
    }

    if hr == S_OK {
        hr = IVideoWindow_get_WindowStyle(pVideoWindow, WindowStyle);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_WindowStyleEx(iface: *mut IVideoWindow, WindowStyleEx: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, style %#lx.\n", This, WindowStyleEx);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_WindowStyleEx(pVideoWindow, WindowStyleEx);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_WindowStyleEx(iface: *mut IVideoWindow, WindowStyleEx: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("(%p/%p)->(%p)\n", This, iface, WindowStyleEx);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_WindowStyleEx(pVideoWindow, WindowStyleEx);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_AutoShow(iface: *mut IVideoWindow, AutoShow: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_AutoShow(pVideoWindow, AutoShow);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_AutoShow(iface: *mut IVideoWindow, AutoShow: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_AutoShow(pVideoWindow, AutoShow);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_WindowState(iface: *mut IVideoWindow, WindowState: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("graph %p, state %ld.\n", This, WindowState);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_WindowState(pVideoWindow, WindowState);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_WindowState(iface: *mut IVideoWindow, WindowState: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_WindowState(pVideoWindow, WindowState);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_BackgroundPalette(iface: *mut IVideoWindow, BackgroundPalette: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("graph %p, palette %ld.\n", This, BackgroundPalette);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_BackgroundPalette(pVideoWindow, BackgroundPalette);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn VideoWindow_get_BackgroundPalette(
    iface: *mut IVideoWindow,
    pBackgroundPalette: *mut LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, pBackgroundPalette);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_BackgroundPalette(pVideoWindow, pBackgroundPalette);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_Visible(
    iface: *mut IVideoWindow,
    Visible: LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            &mut pVideoWindow as *mut *mut IVideoWindow as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_Visible(pVideoWindow, Visible);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_Visible(iface: *mut IVideoWindow, pVisible: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_Visible(pVideoWindow, pVisible);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_Left(iface: *mut IVideoWindow, Left: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_Left(pVideoWindow, Left);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_Left(iface: *mut IVideoWindow, pLeft: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p/%p)->(%p)\n", This, iface, pLeft);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_Left(pVideoWindow, pLeft);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn VideoWindow_put_Width(iface: *mut IVideoWindow, Width: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT;
    WINE_TRACE!("graph %p, width %ld.\n", This, Width);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_put_Width(pVideoWindow, Width);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe extern "system" fn VideoWindow_get_Width(iface: *mut IVideoWindow, pWidth: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_Width(pVideoWindow, pWidth);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn VideoWindow_put_Top(mut iface: *mut IVideoWindow, mut Top: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, top %ld.\n", This, Top);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_put_Top(pVideoWindow, Top);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe extern "system" fn VideoWindow_get_Top(
    iface: *mut IVideoWindow,
    pTop: *mut LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, pTop);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_Top(pVideoWindow, pTop);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_put_Height(iface: *mut IVideoWindow, Height: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("graph %p, height %ld.\n", This, Height);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_Height(pVideoWindow, Height);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_Height(
    mut iface: *mut IVideoWindow,
    mut pHeight: *mut LONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = ::core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, pHeight);
    EnterCriticalSection(&raw mut (*This).cs);
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            &raw const IID_IVideoWindow,
            &raw mut pVideoWindow as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_get_Height(pVideoWindow, pHeight);
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    return hr;
}

unsafe extern "system" fn VideoWindow_put_Owner(iface: *mut IVideoWindow, Owner: OAHWND) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT;

    EnterCriticalSection(&raw mut (*This).cs);

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            &raw const IID_IVideoWindow,
            &raw mut pVideoWindow as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_Owner(pVideoWindow, Owner);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "system" fn VideoWindow_get_Owner(
    mut iface: *mut IVideoWindow,
    mut Owner: *mut OAHWND,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = ::core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, Owner);
    EnterCriticalSection(&raw mut (*This).cs);
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            &raw const IID_IVideoWindow,
            &raw mut pVideoWindow as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_get_Owner(pVideoWindow, Owner);
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    return hr;
}

unsafe extern "system" fn VideoWindow_put_MessageDrain(iface: *mut IVideoWindow, Drain: OAHWND) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_put_MessageDrain(pVideoWindow, Drain);
        (*This).hwnd_drain = Drain;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_MessageDrain(iface: *mut IVideoWindow, Drain: *mut OAHWND) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p/%p)->(%p)\n", This, iface, Drain);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_get_MessageDrain(pVideoWindow, Drain);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_get_BorderColor(iface: *mut IVideoWindow, Color: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT;
    WINE_TRACE!("(%p/%p)->(%p)\n", This, iface, Color);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_get_BorderColor(pVideoWindow, Color);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe extern "system" fn VideoWindow_put_BorderColor(
    mut iface: *mut IVideoWindow,
    mut Color: LONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, colour %#lx.\n", This, Color);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_put_BorderColor(pVideoWindow, Color);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe extern "system" fn VideoWindow_get_FullScreenMode(iface: *mut IVideoWindow, fullscreen: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut video_window: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        *fullscreen = OATRUE;
        hr = S_OK;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(video_window) as *mut LPVOID,
        );
        if hr == S_OK {
            hr = IVideoWindow_get_FullScreenMode(video_window, fullscreen);
        }
        if hr == E_NOTIMPL {
            *fullscreen = (OAFALSE as i32);
            hr = S_OK;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "C" fn leave_fullscreen_mode(mut graph: *mut filter_graph, mut window: *mut IVideoWindow) {
    let mut s: *mut emulated_fullscreen_state = core::ptr::addr_of_mut!((*graph).fs_state);
    let mut video: *mut IBasicVideo = core::ptr::null_mut::<IBasicVideo>();

    IVideoWindow_QueryInterface(
        window,
        core::ptr::addr_of!(IID_IBasicVideo),
        core::ptr::addr_of_mut!(video) as *mut *mut core::ffi::c_void,
    );

    IVideoWindow_SetWindowPosition(window, 0, 0, 0, 0);
    IVideoWindow_put_WindowStyleEx(window, (*s).style_ex);
    IVideoWindow_put_Visible(window, (OAFALSE) as LONG);
    IVideoWindow_put_WindowStyle(window, (*s).style);
    IVideoWindow_put_MessageDrain(window, (*s).drain);
    if (*s).cursor_hidden == 0 {
        IVideoWindow_HideCursor(window, (OAFALSE) as LONG);
    }
    if !video.is_null() {
        IBasicVideo_SetSourcePosition(
            video,
            (*s).source_left,
            (*s).source_top,
            (*s).source_width,
            (*s).source_height,
        );
        IBasicVideo_SetDestinationPosition(
            video,
            (*s).dest_left,
            (*s).dest_top,
            (*s).dest_width,
            (*s).dest_height,
        );
        if (*s).using_default_source != 0 {
            IBasicVideo_SetDefaultSourcePosition(video);
        }
        if (*s).using_default_dest != 0 {
            IBasicVideo_SetDefaultDestinationPosition(video);
        }
    }
    IVideoWindow_put_Owner(window, (*s).owner);
    IVideoWindow_SetWindowPosition(
        window,
        (*s).restore_left,
        (*s).restore_top,
        (*s).restore_width,
        (*s).restore_height,
    );
    IVideoWindow_put_WindowState(window, (SW_SHOWNORMAL) as LONG);
}

unsafe extern "C" fn enter_fullscreen_mode(
    mut graph: *mut filter_graph,
    mut window: *mut IVideoWindow,
) {
    let mut monitor_width: ::core::ffi::c_uint = 0;
    let mut monitor_height: ::core::ffi::c_uint = 0;
    let mut monitor_left: ::core::ffi::c_uint = 0;
    let mut monitor_top: ::core::ffi::c_uint = 0;
    let mut video_width: ::core::ffi::c_uint = 0;
    let mut video_height: ::core::ffi::c_uint = 0;
    let mut video_left: ::core::ffi::c_uint = 0;
    let mut video_top: ::core::ffi::c_uint = 0;
    let mut s: *mut emulated_fullscreen_state = &raw mut (*graph).fs_state;
    let mut info: MONITORINFO = tagMONITORINFO {
        cbSize: ::core::mem::size_of::<MONITORINFO>() as DWORD,
        rcMonitor: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rcWork: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dwFlags: 0,
    };
    let mut enum_pins: *mut IEnumPins = ::core::ptr::null_mut::<IEnumPins>();
    let mut filter: *mut IBaseFilter = ::core::ptr::null_mut::<IBaseFilter>();
    let mut video: *mut IBasicVideo = ::core::ptr::null_mut::<IBasicVideo>();
    let mut overlay: *mut IOverlay = ::core::ptr::null_mut::<IOverlay>();
    let mut width: LONG = 0;
    let mut height: LONG = 0;
    let mut pin: *mut IPin = ::core::ptr::null_mut::<IPin>();
    let mut hwnd: HWND = ::core::ptr::null_mut::<HWND__>();
    IVideoWindow_QueryInterface(
        window,
        &raw const IID_IBasicVideo,
        &raw mut video as *mut *mut ::core::ffi::c_void,
    );
    if IVideoWindow_QueryInterface(
        window,
        &raw const IID_IBaseFilter,
        &raw mut filter as *mut *mut ::core::ffi::c_void,
    ) >= 0
        && IBaseFilter_EnumPins(filter, &raw mut enum_pins) >= 0
        && IEnumPins_Next(
            enum_pins,
            1,
            &raw mut pin,
            ::core::ptr::null_mut::<ULONG>(),
        ) == S_OK
    {
        IPin_QueryInterface(
            pin,
            &raw const IID_IOverlay,
            &raw mut overlay as *mut *mut ::core::ffi::c_void,
        );
    }
    if !pin.is_null() {
        IPin_Release(pin);
    }
    if !enum_pins.is_null() {
        IEnumPins_Release(enum_pins);
    }
    if !filter.is_null() {
        IBaseFilter_Release(filter);
    }
    memset(
        s as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<emulated_fullscreen_state>() as size_t,
    );
    IVideoWindow_get_AutoShow(window, &raw mut (*s).auto_show);
    IVideoWindow_put_AutoShow(window, (OAFALSE) as LONG);
    height = 0 as LONG;
    width = height;
    if !video.is_null() {
        IBasicVideo_GetVideoSize(video, &raw mut width, &raw mut height);
    }
    if !overlay.is_null() {
        IOverlay_GetWindowHandle(overlay, &raw mut hwnd);
    }
    if !hwnd.is_null()
        && GetMonitorInfoW(
            MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST as DWORD),
            &raw mut info,
        ) != 0
    {
        monitor_width = (info.rcMonitor.right - info.rcMonitor.left) as ::core::ffi::c_uint;
        monitor_height = (info.rcMonitor.bottom - info.rcMonitor.top) as ::core::ffi::c_uint;
        monitor_left = info.rcMonitor.left as ::core::ffi::c_uint;
        monitor_top = info.rcMonitor.top as ::core::ffi::c_uint;
    } else {
        monitor_width = GetSystemMetrics((SM_CXSCREEN as i32)) as ::core::ffi::c_uint;
        monitor_height = GetSystemMetrics((SM_CYSCREEN as i32)) as ::core::ffi::c_uint;
        monitor_top = 0 as ::core::ffi::c_uint;
        monitor_left = monitor_top;
    }
    if width != 0 && height != 0 {
        if monitor_width.wrapping_mul(height as ::core::ffi::c_uint)
            >= (width as ::core::ffi::c_uint).wrapping_mul(monitor_height)
        {
            video_height = monitor_height;
            video_width = monitor_height
                .wrapping_mul(width as ::core::ffi::c_uint)
                .wrapping_div(height as ::core::ffi::c_uint);
            video_top = 0 as ::core::ffi::c_uint;
            video_left = monitor_width
                .wrapping_sub(video_width)
                .wrapping_div(2 as ::core::ffi::c_uint);
        } else {
            video_width = monitor_width;
            video_height = monitor_width
                .wrapping_mul(height as ::core::ffi::c_uint)
                .wrapping_div(width as ::core::ffi::c_uint);
            video_left = 0 as ::core::ffi::c_uint;
            video_top = monitor_height
                .wrapping_sub(video_height)
                .wrapping_div(2 as ::core::ffi::c_uint);
        }
    } else {
        video_left = 0 as ::core::ffi::c_uint;
        video_top = video_left;
        video_width = monitor_width;
        video_height = monitor_height;
    }
    IVideoWindow_GetMaxIdealImageSize(window, &raw mut width, &raw mut height);
    IVideoWindow_put_AutoShow(window, OATRUE);
    IVideoWindow_put_Visible(window, (OAFALSE) as LONG);
    IVideoWindow_IsCursorHidden(window, &raw mut (*s).cursor_hidden);
    if (*s).cursor_hidden == 0 {
        IVideoWindow_HideCursor(window, OATRUE);
    }
    if !video.is_null() {
        IBasicVideo_GetSourcePosition(
            video,
            &raw mut (*s).source_left,
            &raw mut (*s).source_top,
            &raw mut (*s).source_width,
            &raw mut (*s).source_height,
        );
        IBasicVideo_GetDestinationPosition(
            video,
            &raw mut (*s).dest_left,
            &raw mut (*s).dest_top,
            &raw mut (*s).dest_width,
            &raw mut (*s).dest_height,
        );
        (*s).using_default_source =
            (IBasicVideo_IsUsingDefaultSource(video) == S_OK) as ::core::ffi::c_int as BOOL;
        (*s).using_default_dest =
            (IBasicVideo_IsUsingDefaultDestination(video) == S_OK) as ::core::ffi::c_int as BOOL;
        IBasicVideo_SetDefaultSourcePosition(video);
        IBasicVideo_SetDestinationPosition(
            video,
            video_left as LONG,
            video_top as LONG,
            video_width as LONG,
            video_height as LONG,
        );
    }
    IVideoWindow_GetRestorePosition(
        window,
        &raw mut (*s).restore_left,
        &raw mut (*s).restore_top,
        &raw mut (*s).restore_width,
        &raw mut (*s).restore_height,
    );
    IVideoWindow_get_WindowStyle(window, &raw mut (*s).style);
    IVideoWindow_put_WindowStyle(window, (WS_POPUP) as LONG);
    IVideoWindow_get_Owner(window, &raw mut (*s).owner);
    IVideoWindow_put_Owner(window, 0);
    if !overlay.is_null() {
        IOverlay_GetWindowHandle(overlay, &raw mut hwnd);
    }
    IVideoWindow_SetWindowPosition(
        window,
        monitor_left as LONG,
        monitor_top as LONG,
        monitor_width as LONG,
        monitor_height as LONG,
    );
    IVideoWindow_get_MessageDrain(window, &raw mut (*s).drain);
    IVideoWindow_put_MessageDrain(window, (*graph).hwnd_drain);
    IVideoWindow_put_Visible(window, OATRUE);
    IVideoWindow_SetWindowForeground(window, OATRUE);
    IVideoWindow_get_WindowStyleEx(window, &raw mut (*s).style_ex);
    IVideoWindow_put_WindowStyleEx(window, (WS_EX_TOPMOST) as LONG);

    if !video.is_null() {
        IBasicVideo_Release(video);
    }
    if !overlay.is_null() {
        IOverlay_Release(overlay);
    }
}

unsafe extern "system" fn VideoWindow_put_FullScreenMode(iface: *mut IVideoWindow, fullscreen: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut video_window: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut emulated: BOOL = (FALSE as i32);
    let mut hr: HRESULT = 0;
    let mut mode: LONG = 0;
    WINE_TRACE!("graph %p, fullscreen %ld.\n", This, fullscreen);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr = GetTargetInterface(
        This,
        core::ptr::addr_of!(IID_IVideoWindow),
        core::ptr::addr_of_mut!(video_window) as *mut LPVOID,
    );
    if hr >= 0 && {
        emulated = (*This).in_emulated_fs_mode() as BOOL;
        emulated == 0
    } {
        hr = IVideoWindow_get_FullScreenMode(video_window, core::ptr::addr_of_mut!(mode));
        emulated = (hr == E_NOTIMPL) as i32 as BOOL;
    }
    if emulated != 0 {
        if (*This).in_emulated_fs_mode() as i32 != 0 && fullscreen == 0 {
            leave_fullscreen_mode(This, video_window);
            hr = S_OK;
            (*This).set_in_emulated_fs_mode(FALSE as u32);
        } else if (*This).in_emulated_fs_mode() == 0 && fullscreen != 0 {
            enter_fullscreen_mode(This, video_window);
            hr = S_OK;
            (*This).set_in_emulated_fs_mode(TRUE as u32);
        } else {
            hr = S_FALSE;
        }
    } else if hr >= 0 {
        hr = IVideoWindow_put_FullScreenMode(video_window, fullscreen);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn VideoWindow_SetWindowForeground(iface: *mut IVideoWindow, Focus: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_SetWindowForeground(pVideoWindow, Focus);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_NotifyOwnerMessage(
    mut iface: *mut IVideoWindow,
    mut hwnd: OAHWND,
    mut uMsg: LONG,
    mut wParam: LONG_PTR,
    mut lParam: LONG_PTR,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = ::core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, hwnd %#Ix, message %#lx, wparam %#Ix, lparam %#Ix.\n", This, hwnd, uMsg, wParam, lParam);
    EnterCriticalSection(&raw mut (*This).cs);
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            &raw const IID_IVideoWindow,
            &raw mut pVideoWindow as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_NotifyOwnerMessage(pVideoWindow, hwnd, uMsg, wParam, lParam);
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    return hr;
}

unsafe extern "system" fn VideoWindow_SetWindowPosition(iface: *mut IVideoWindow, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("graph %p, left %ld, top %ld, width %ld, height %ld.\n", This, Left, Top, Width, Height);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_SetWindowPosition(pVideoWindow, Left, Top, Width, Height);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_GetWindowPosition(iface: *mut IVideoWindow, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(This, core::ptr::addr_of!(IID_IVideoWindow), core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID);
    }

    if hr == S_OK {
        hr = IVideoWindow_GetWindowPosition(pVideoWindow, pLeft, pTop, pWidth, pHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_GetMinIdealImageSize(iface: *mut IVideoWindow, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_GetMinIdealImageSize(pVideoWindow, pWidth, pHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn VideoWindow_GetMaxIdealImageSize(
    iface: *mut IVideoWindow,
    pWidth: *mut LONG,
    pHeight: *mut LONG,
) -> HRESULT {
    let This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut();
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!(pVideoWindow) as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_GetMaxIdealImageSize(pVideoWindow, pWidth, pHeight);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
unsafe extern "system" fn VideoWindow_GetRestorePosition(
    mut iface: *mut IVideoWindow,
    mut pLeft: *mut LONG,
    mut pTop: *mut LONG,
    mut pWidth: *mut LONG,
    mut pHeight: *mut LONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = ::core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(&raw mut (*This).cs);

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            &raw const IID_IVideoWindow,
            &raw mut pVideoWindow as *mut LPVOID,
        );
    }

    if hr == S_OK {
        hr = IVideoWindow_GetRestorePosition(pVideoWindow, pLeft, pTop, pWidth, pHeight);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "system" fn VideoWindow_HideCursor(mut iface: *mut IVideoWindow, mut HideCursor: LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("graph %p, hide %ld.\n", This, HideCursor);
    EnterCriticalSection(&raw mut (*This).cs);
    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(
            This,
            &raw const IID_IVideoWindow,
            &raw mut pVideoWindow as *mut LPVOID,
        );
    }
    if hr == S_OK {
        hr = IVideoWindow_HideCursor(pVideoWindow, HideCursor);
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    return hr;
}

unsafe extern "system" fn VideoWindow_IsCursorHidden(iface: *mut IVideoWindow, CursorHidden: *mut LONG) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IVideoWindow(iface);
    let mut pVideoWindow: *mut IVideoWindow = core::ptr::null_mut::<IVideoWindow>();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(&raw mut (*This).cs);

    if (*This).in_emulated_fs_mode() != 0 {
        hr = VFW_E_IN_FULLSCREEN_MODE;
    } else {
        hr = GetTargetInterface(This, &raw const IID_IVideoWindow, &raw mut pVideoWindow as *mut LPVOID);
    }

    if hr == S_OK {
        hr = IVideoWindow_IsCursorHidden(pVideoWindow, CursorHidden);
    }

    LeaveCriticalSection(&raw mut (*This).cs);

    return hr;
}

unsafe extern "C" fn impl_from_IMediaEventEx(iface: *mut IMediaEventEx) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IMediaEventEx_iface);
}

unsafe extern "system" fn MediaEvent_QueryInterface(iface: *mut IMediaEventEx, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn MediaEvent_AddRef(iface: *mut IMediaEventEx) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn MediaEvent_Release(iface: *mut IMediaEventEx) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);
    return IUnknown_Release((*graph).outer_unk);
}
unsafe extern "system" fn MediaEvent_GetTypeInfoCount(iface: *mut IMediaEventEx, count: *mut UINT) -> HRESULT {
    *count = 1;
    return S_OK;
}

unsafe extern "system" fn MediaEvent_GetTypeInfo(
    iface: *mut IMediaEventEx,
    index: UINT,
    lcid: LCID,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return strmbase_get_typeinfo(IMediaEvent_tid, typeinfo);
}

unsafe extern "system" fn MediaEvent_GetIDsOfNames(
    iface: *mut IMediaEventEx,
    iid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, iid %s, names %p, count %u, lcid %#lx, ids %p.\n", iface, debugstr_guid(iid as *const _GUID), names, count, lcid, ids);

    if ({
        hr = strmbase_get_typeinfo(IMediaEvent_tid, core::ptr::addr_of_mut!(typeinfo));
        hr
    }) >= 0
    {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn MediaEvent_Invoke(
    iface: *mut IMediaEventEx,
    id: DISPID,
    iid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excepinfo: *mut EXCEPINFO,
    error_arg: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, id %ld, iid %s, lcid %#lx, flags %#x, params %p, result %p, excepinfo %p, error_arg %p.\n", iface, id, debugstr_guid(iid as *const _GUID), lcid, flags as i32, params, result, excepinfo, error_arg);
    hr = strmbase_get_typeinfo(IMediaEvent_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            id as MEMBERID,
            flags,
            params,
            result,
            excepinfo,
            error_arg,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn MediaEvent_GetEventHandle(iface: *mut IMediaEventEx, event: *mut OAEVENT) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);

    *event = (*graph).media_event_handle as OAEVENT;
    return S_OK;
}

unsafe extern "system" fn MediaEvent_GetEvent(
    mut iface: *mut IMediaEventEx,
    mut code: *mut LONG,
    mut param1: *mut LONG_PTR,
    mut param2: *mut LONG_PTR,
    mut timeout: LONG,
) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaEventEx(iface);
    let mut event: *mut media_event = core::ptr::null_mut::<media_event>();
    let mut entry: *mut list = core::ptr::null_mut::<list>();
    WINE_TRACE!("graph %p, code %p, param1 %p, param2 %p, timeout %ld.\n", graph, code, param1, param2, timeout);

    *code = 0;

    if WaitForSingleObject((*graph).media_event_handle, timeout as DWORD) != 0 {
        return E_ABORT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));

    entry = list_head(core::ptr::addr_of_mut!((*graph).media_events));
    if entry.is_null() {
        ResetEvent((*graph).media_event_handle);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));
        return E_ABORT;
    }
    event = (entry as *mut u8)
        .sub(core::mem::offset_of!(media_event, entry)) as *mut media_event;
    list_remove(core::ptr::addr_of_mut!((*event).entry));
    *code = (*event).code;
    *param1 = (*event).param1;
    *param2 = (*event).param2;
    free(event as *mut core::ffi::c_void);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).event_cs));
    return S_OK;
}

unsafe extern "system" fn MediaEvent_WaitForCompletion(
    mut iface: *mut IMediaEventEx,
    mut msTimeout: LONG,
    mut pEvCode: *mut LONG,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaEventEx(iface);
    WINE_TRACE!("graph %p, timeout %ld, code %p.\n", This, msTimeout, pEvCode);
    if (*This).state as ::core::ffi::c_uint
        != State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return VFW_E_WRONG_STATE;
    }
    if WaitForSingleObject((*This).hEventCompletion, msTimeout as DWORD) == WAIT_OBJECT_0 {
        *pEvCode = (*This).CompletionStatus as LONG;
        return S_OK;
    }
    *pEvCode = 0;
    return E_ABORT;
}

unsafe extern "system" fn MediaEvent_CancelDefaultHandling(iface: *mut IMediaEventEx, lEvCode: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaEventEx(iface);

    if lEvCode == (EC_COMPLETE as LONG) {
        (*This).HandleEcComplete = (FALSE as i32);
    } else if lEvCode == (EC_REPAINT as LONG) {
        (*This).HandleEcRepaint = (FALSE as i32);
    } else if lEvCode == (EC_CLOCK_CHANGED as LONG) {
        (*This).HandleEcClockChanged = (FALSE as i32);
    } else {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn MediaEvent_RestoreDefaultHandling(iface: *mut IMediaEventEx, lEvCode: LONG) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaEventEx(iface);

    if lEvCode == (EC_COMPLETE as LONG) {
        (*This).HandleEcComplete = (TRUE as i32);
    } else if lEvCode == (EC_REPAINT as LONG) {
        (*This).HandleEcRepaint = (TRUE as i32);
    } else if lEvCode == (EC_CLOCK_CHANGED as LONG) {
        (*This).HandleEcClockChanged = (TRUE as i32);
    } else {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn MediaEvent_FreeEventParams(iface: *mut IMediaEventEx, code: LONG, param1: LONG_PTR, param2: LONG_PTR) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaEventEx(iface);

    WARN!("graph %p, code %#lx, param1 %Id, param2 %Id, stub!\n", graph, code, param1, param2);

    return S_OK;
}

unsafe extern "system" fn MediaEvent_SetNotifyWindow(
    iface: *mut IMediaEventEx,
    window: OAHWND,
    message: LONG,
    lparam: LONG_PTR,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);

    (*graph).media_event_window = window as HWND;
    (*graph).media_event_message = message as UINT;
    (*graph).media_event_lparam = lparam as LPARAM;

    return S_OK;
}

unsafe extern "system" fn MediaEvent_SetNotifyFlags(iface: *mut IMediaEventEx, flags: LONG) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);

    if (flags & !(AM_MEDIAEVENT_NONOTIFY as LONG)) != 0 {
        WARN!("Invalid flags %#lx, returning E_INVALIDARG.\n", flags);
        return E_INVALIDARG;
    }

    (*graph).set_media_events_disabled(flags as ::core::ffi::c_uint);

    if flags != 0 {
        flush_media_events(graph);
        ResetEvent((*graph).media_event_handle);
    }

    return S_OK;
}

unsafe extern "system" fn MediaEvent_GetNotifyFlags(iface: *mut IMediaEventEx, flags: *mut LONG) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaEventEx(iface);

    if flags.is_null() {
        return E_POINTER;
    }

    *flags = (*graph).media_events_disabled() as LONG;

    return S_OK;
}

unsafe extern "C" fn impl_from_IMediaFilter(iface: *mut IMediaFilter) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IMediaFilter_iface);
}

unsafe extern "system" fn MediaFilter_QueryInterface(iface: *mut IMediaFilter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaFilter(iface);

    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn MediaFilter_AddRef(iface: *mut IMediaFilter) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaFilter(iface);

    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn MediaFilter_Release(iface: *mut IMediaFilter) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaFilter(iface);

    return IUnknown_Release((*graph).outer_unk);
}
unsafe extern "system" fn MediaFilter_GetClassID(
    iface: *mut IMediaFilter,
    pClassID: *mut CLSID,
) -> HRESULT {
    // FIXME("(%p): stub\n", pClassID);
    E_NOTIMPL
}
unsafe extern "C" fn graph_update_positions(graph: *mut filter_graph) {
    if (*graph).state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*graph).needs_async_run() == 0
        && !(*graph).refClock.is_null()
    {
        let mut time: REFERENCE_TIME = 0;
        IReferenceClock_GetTime((*graph).refClock, core::ptr::addr_of_mut!(time));
        (*graph).stream_elapsed += time - (*graph).stream_start;
        (*graph).current_pos += (*graph).stream_elapsed as LONGLONG;
    }
}

unsafe extern "system" fn MediaFilter_Stop(iface: *mut IMediaFilter) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaFilter(iface);
    let mut hr: HRESULT = S_OK;
    let mut filter_hr: HRESULT;
    let mut filter: *mut filter;
    let mut work: *mut TP_WORK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    if (*graph).state == State_Stopped {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));
        return S_OK;
    }

    sort_filters(graph);

    graph_update_positions(graph);

    if (*graph).state == State_Running {
        filter = ((*graph).filters.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
            filter_hr = IBaseFilter_Pause((*filter).filter);
            if hr == S_OK {
                hr = filter_hr;
            }
            filter = ((*filter).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        }
    }

    filter = ((*graph).filters.next as *mut u8)
        .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*graph).filters) {
        filter_hr = IBaseFilter_Stop((*filter).filter);
        if hr == S_OK {
            hr = filter_hr;
        }
        filter = ((*filter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
    }

    (*graph).state = State_Stopped;
    (*graph).set_needs_async_run(0);
    work = (*graph).async_run_work;

    /* Update the current position, probably to synchronize multiple streams. */
    IMediaSeeking_SetPositions(
        core::ptr::addr_of_mut!((*graph).IMediaSeeking_iface),
        core::ptr::addr_of_mut!((*graph).current_pos),
        AM_SEEKING_AbsolutePositioning as DWORD,
        core::ptr::null_mut::<LONGLONG>(),
        AM_SEEKING_NoPositioning as DWORD,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    if !work.is_null() {
        WaitForThreadpoolWorkCallbacks(work as PTP_WORK, (TRUE as i32));
    }

    return hr;
}
unsafe extern "system" fn MediaFilter_Pause(mut iface: *mut IMediaFilter) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaFilter(iface);
    let mut hr: HRESULT = S_OK;
    let mut filter_hr: HRESULT = 0;
    let mut filter: *mut filter = ::core::ptr::null_mut::<filter>();
    let mut work: *mut TP_WORK = ::core::ptr::null_mut::<TP_WORK>();
    WINE_TRACE!("graph %p.\n", graph);

    EnterCriticalSection(&raw mut (*graph).cs);

    if (*graph).state as ::core::ffi::c_uint
        == State_Paused as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        LeaveCriticalSection(&raw mut (*graph).cs);
        return S_OK;
    }

    sort_filters(graph);

    EnterCriticalSection(&raw mut (*graph).event_cs);
    update_render_count(graph);
    LeaveCriticalSection(&raw mut (*graph).event_cs);

    if (*graph).defaultclock != 0 && (*graph).refClock.is_null() {
        IFilterGraph2_SetDefaultSyncSource(&raw mut (*graph).IFilterGraph2_iface);
    }

    graph_update_positions(graph);

    filter = ((*graph).filters.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(filter, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut filter;
    while &raw mut (*filter).entry != &raw mut (*graph).filters {
        filter_hr = IBaseFilter_Pause((*filter).filter);
        if hr == S_OK {
            hr = filter_hr;
        }
        filter = ((*filter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(filter, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut filter;
    }

    (*graph).state = State_Paused;
    (*graph).set_needs_async_run(0 as ::core::ffi::c_uint);
    work = (*graph).async_run_work;

    LeaveCriticalSection(&raw mut (*graph).cs);

    if !work.is_null() {
        WaitForThreadpoolWorkCallbacks(work as PTP_WORK, (TRUE as i32));
    }

    return hr;
}

unsafe extern "system" fn MediaFilter_Run(iface: *mut IMediaFilter, start: REFERENCE_TIME) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IMediaFilter(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(&raw mut (*graph).cs);

    if (*graph).state == State_Running {
        LeaveCriticalSection(&raw mut (*graph).cs);
        return S_OK;
    }

    sort_filters(graph);

    hr = graph_start(graph, start);

    (*graph).state = State_Running;
    (*graph).set_needs_async_run(0);

    LeaveCriticalSection(&raw mut (*graph).cs);
    return hr;
}

unsafe extern "system" fn MediaFilter_GetState(iface: *mut IMediaFilter, timeout: DWORD, state: *mut FILTER_STATE) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaFilter(iface);
    let mut end: DWORD = GetTickCount().wrapping_add(timeout);
    let mut hr: HRESULT = 0;

    if state.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(&raw mut (*graph).cs);
    *state = (*graph).state;

    loop {
        let mut async_filter: *mut IBaseFilter = core::ptr::null_mut::<IBaseFilter>();
        let mut filter_state: FILTER_STATE = State_Stopped;
        let mut filter: *mut filter = core::ptr::null_mut::<filter>();

        hr = S_OK;

        filter = ((*graph).filters.next as *mut u8)
            .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        while &raw mut (*filter).entry != &raw mut (*graph).filters {
            let mut filter_hr: HRESULT =
                IBaseFilter_GetState((*filter).filter, 0, &raw mut filter_state);

            if filter_hr == VFW_S_STATE_INTERMEDIATE {
                async_filter = (*filter).filter;
            }

            if hr == S_OK && filter_hr == VFW_S_STATE_INTERMEDIATE {
                hr = VFW_S_STATE_INTERMEDIATE;
            } else if filter_hr != S_OK && filter_hr != VFW_S_STATE_INTERMEDIATE {
                hr = filter_hr;
            }

            if hr == S_OK && filter_state == State_Paused && (*graph).state != State_Paused {
                async_filter = (*filter).filter;
                hr = VFW_S_STATE_INTERMEDIATE;
            } else if filter_state != (*graph).state && filter_state != State_Paused {
                hr = E_FAIL;
            }

            if (*graph).needs_async_run() != 0 {
                if filter_state != State_Paused && filter_state != State_Running {
                    ERR!("Filter %p reported incorrect state %u (expected %u or %u).\n",
                            (*filter).filter, filter_state, State_Paused, State_Running);
                }
            } else {
                if filter_state != (*graph).state {
                    ERR!("Filter %p reported incorrect state %u (expected %u).\n",
                            (*filter).filter, filter_state, (*graph).state);
                }
            }

            filter = ((*filter).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(filter, entry) as isize)) as *mut filter;
        }

        LeaveCriticalSection(&raw mut (*graph).cs);

        if hr != VFW_S_STATE_INTERMEDIATE
            || (timeout != INFINITE && GetTickCount() >= end)
        {
            break;
        }

        IBaseFilter_GetState(async_filter, 10, &raw mut filter_state);

        EnterCriticalSection(&raw mut (*graph).cs);
    }

    return hr;
}

unsafe extern "system" fn MediaFilter_SetSyncSource(iface: *mut IMediaFilter, pClock: *mut IReferenceClock) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IMediaFilter(iface);
    let mut filter: *mut filter = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    {
        filter = ((*This).filters.next as *mut u8)
            .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
        while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*This).filters) {
            hr = IBaseFilter_SetSyncSource((*filter).filter, pClock);
            if hr < 0 {
                break;
            }
            filter = ((*filter).entry.next as *mut u8)
                .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
        }

        if hr < 0 {
            filter = ((*This).filters.next as *mut u8)
                .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
            while core::ptr::addr_of_mut!((*filter).entry) != core::ptr::addr_of_mut!((*This).filters) {
                IBaseFilter_SetSyncSource((*filter).filter, (*This).refClock);
                filter = ((*filter).entry.next as *mut u8)
                    .sub(core::mem::offset_of!(filter, entry)) as *mut filter;
            }
        } else {
            if !(*This).refClock.is_null() {
                IReferenceClock_Release((*This).refClock);
            }
            (*This).refClock = pClock;
            if !(*This).refClock.is_null() {
                IReferenceClock_AddRef((*This).refClock);
            }
            (*This).defaultclock = (FALSE as i32);

            if (*This).HandleEcClockChanged != 0 {
                let mut pEventSink: *mut IMediaEventSink = core::ptr::null_mut();
                let mut eshr: HRESULT;

                eshr = IMediaFilter_QueryInterface(
                    iface,
                    core::ptr::addr_of!(IID_IMediaEventSink),
                    core::ptr::addr_of_mut!(pEventSink) as *mut *mut core::ffi::c_void,
                );
                if eshr >= 0 {
                    IMediaEventSink_Notify(
                        pEventSink,
                        (EC_CLOCK_CHANGED) as LONG,
                        0,
                        0,
                    );
                    IMediaEventSink_Release(pEventSink);
                }
            }
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}

unsafe extern "system" fn MediaFilter_GetSyncSource(iface: *mut IMediaFilter, ppClock: *mut *mut IReferenceClock) -> HRESULT {
    let This: *mut filter_graph = impl_from_IMediaFilter(iface);

    if ppClock.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(&raw mut (*This).cs);
    {
        *ppClock = (*This).refClock;
        if !(*ppClock).is_null() {
            IReferenceClock_AddRef(*ppClock);
        }
    }
    LeaveCriticalSection(&raw mut (*This).cs);

    return S_OK;
}

unsafe extern "C" fn impl_from_IMediaEventSink(iface: *mut IMediaEventSink) -> *mut filter_graph {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(filter_graph, IMediaEventSink_iface))
        as *mut filter_graph;
}

unsafe extern "system" fn MediaEventSink_QueryInterface(iface: *mut IMediaEventSink, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaEventSink(iface);

    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn MediaEventSink_AddRef(iface: *mut IMediaEventSink) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaEventSink(iface);

    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn MediaEventSink_Release(iface: *mut IMediaEventSink) -> ULONG {
    let graph: *mut filter_graph = impl_from_IMediaEventSink(iface);

    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "system" fn MediaEventSink_Notify(
    iface: *mut IMediaEventSink,
    code: LONG,
    mut param1: LONG_PTR,
    mut param2: LONG_PTR,
) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IMediaEventSink(iface);
    TRACE!(
        "graph %p, code %#lx, param1 %#Ix, param2 %#Ix.\n",
        graph,
        code,
        param1,
        param2
    );
    EnterCriticalSection(&raw mut (*graph).event_cs);
    if code == (EC_COMPLETE as LONG) {
        if (*graph).HandleEcComplete == 0 || {
            (*graph).EcCompleteCount += 1;
            (*graph).EcCompleteCount == (*graph).nRenderers
        } {
            if (*graph).HandleEcComplete != 0 {
                param1 = S_OK as LONG_PTR;
                param2 = 0 as LONG_PTR;
                (*graph).current_pos = (*graph).stream_stop as LONGLONG;
            }
            if (*graph).media_events_disabled() != 0 {
                SetEvent((*graph).media_event_handle);
                (*graph).CompletionStatus = 0 as i32;
            } else {
                queue_media_event(graph, EC_COMPLETE as LONG, param1, param2);
                (*graph).CompletionStatus = EC_COMPLETE as i32;
            }
            SetEvent((*graph).hEventCompletion);
        }
    } else if (code == (EC_REPAINT as LONG)) && (*graph).HandleEcRepaint != 0 {
        FIXME!("EC_REPAINT is not handled.\n");
    } else if (*graph).media_events_disabled() == 0 {
        queue_media_event(graph, code, param1, param2);
    }
    LeaveCriticalSection(&raw mut (*graph).event_cs);
    return S_OK as HRESULT;
}

unsafe extern "C" fn impl_from_IGraphConfig(iface: *mut IGraphConfig) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IGraphConfig_iface);
}

unsafe extern "system" fn GraphConfig_QueryInterface(iface: *mut IGraphConfig, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IGraphConfig(iface);

    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}
unsafe extern "system" fn GraphConfig_AddRef(iface: *mut IGraphConfig) -> ULONG {
    let graph: *mut filter_graph = impl_from_IGraphConfig(iface);

    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn GraphConfig_Release(iface: *mut IGraphConfig) -> ULONG {
    let graph: *mut filter_graph = impl_from_IGraphConfig(iface);

    return IUnknown_Release((*graph).outer_unk);
}
unsafe extern "system" fn GraphConfig_Reconnect(
    iface: *mut IGraphConfig,
    source: *mut IPin,
    sink: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
    filter: *mut IBaseFilter,
    abort_event: HANDLE,
    flags: DWORD,
) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IGraphConfig(iface);
    WINE_FIXME!("graph %p, source %p, sink %p, mt %p, filter %p, abort_event %p, flags %#lx, stub!\n", graph, source, sink, mt, filter, abort_event, flags);
    strmbase_dump_media_type(mt);
    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_Reconfigure(iface: *mut IGraphConfig, callback: *mut IGraphConfigCallback, context: *mut core::ffi::c_void, flags: DWORD, abort_event: HANDLE) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IGraphConfig(iface);
    let mut hr: HRESULT;

    if !abort_event.is_null() {
        FIXME!("The parameter hAbortEvent is not handled!\n");
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    hr = IGraphConfigCallback_Reconfigure(callback, context, flags);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*graph).cs));

    return hr;
}

unsafe extern "system" fn GraphConfig_AddFilterToCache(iface: *mut IGraphConfig, pFilter: *mut IBaseFilter) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IGraphConfig(iface);

    FIXME!("(%p)->(%p): stub!\n", This, pFilter);

    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_EnumCacheFilter(iface: *mut IGraphConfig, pEnum: *mut *mut IEnumFilters) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IGraphConfig(iface);

    FIXME!("(%p)->(%p): stub!\n", This, pEnum);

    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_RemoveFilterFromCache(iface: *mut IGraphConfig, pFilter: *mut IBaseFilter) -> HRESULT {
    let This: *mut filter_graph = impl_from_IGraphConfig(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_GetStartTime(
    iface: *mut IGraphConfig,
    prtStart: *mut REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IGraphConfig(iface);
    WINE_FIXME!("(%p)->(%p): stub!\n", This, prtStart);
    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_PushThroughData(iface: *mut IGraphConfig, pOutputPin: *mut IPin, pConnection: *mut IPinConnection, hEventAbort: HANDLE) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IGraphConfig(iface);
    FIXME!("(%p)->(%p, %p, %p): stub!\n", This, pOutputPin, pConnection, hEventAbort);
    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_SetFilterFlags(iface: *mut IGraphConfig, filter: *mut IBaseFilter, flags: DWORD) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IGraphConfig(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_GetFilterFlags(
    iface: *mut IGraphConfig,
    pFilter: *mut IBaseFilter,
    dwFlags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut filter_graph = impl_from_IGraphConfig(iface);
    WINE_FIXME!("(%p)->(%p, %p): stub!\n", This, pFilter, dwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn GraphConfig_RemoveFilterEx(iface: *mut IGraphConfig, filter: *mut IBaseFilter, flags: DWORD) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IGraphConfig(iface);

    FIXME!("graph %p, filter %p, flags %#lx, stub!\n", graph, filter, flags);

    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IGraphVersion(iface: *mut IGraphVersion) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IGraphVersion_iface);
}

unsafe extern "system" fn GraphVersion_QueryInterface(iface: *mut IGraphVersion, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut graph: *mut filter_graph = impl_from_IGraphVersion(iface);

    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn GraphVersion_AddRef(iface: *mut IGraphVersion) -> ULONG {
    let graph: *mut filter_graph = impl_from_IGraphVersion(iface);

    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn GraphVersion_Release(iface: *mut IGraphVersion) -> ULONG {
    let graph: *mut filter_graph = impl_from_IGraphVersion(iface);

    return IUnknown_Release((*graph).outer_unk);
}

unsafe extern "system" fn GraphVersion_QueryVersion(iface: *mut IGraphVersion, version: *mut LONG) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IGraphVersion(iface);

    WINE_TRACE!("graph %p, version %p, returning %ld.\n", graph, version, (*graph).version);

    if version.is_null() {
        return E_POINTER;
    }

    *version = (*graph).version;
    return S_OK;
}

unsafe extern "C" fn impl_from_IVideoFrameStep(iface: *mut IVideoFrameStep) -> *mut filter_graph {
    return CONTAINING_RECORD!(iface, filter_graph, IVideoFrameStep_iface);
}

unsafe extern "system" fn VideoFrameStep_QueryInterface(iface: *mut IVideoFrameStep, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let graph: *mut filter_graph = impl_from_IVideoFrameStep(iface);
    return IUnknown_QueryInterface((*graph).outer_unk, iid, out);
}

unsafe extern "system" fn VideoFrameStep_AddRef(iface: *mut IVideoFrameStep) -> ULONG {
    let graph: *mut filter_graph = impl_from_IVideoFrameStep(iface);
    return IUnknown_AddRef((*graph).outer_unk);
}

unsafe extern "system" fn VideoFrameStep_Release(iface: *mut IVideoFrameStep) -> ULONG {
    let graph: *mut filter_graph = impl_from_IVideoFrameStep(iface);
    return IUnknown_Release((*graph).outer_unk);
}
unsafe extern "system" fn VideoFrameStep_Step(
    iface: *mut IVideoFrameStep,
    frame_count: DWORD,
    filter: *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, frame_count %lu, filter %p, stub!\n", iface, frame_count, filter);
    E_NOTIMPL
}
unsafe extern "system" fn VideoFrameStep_CanStep(
    iface: *mut IVideoFrameStep,
    multiple: LONG,
    filter: *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, multiple %ld, filter %p, stub!\n", iface, multiple, filter);
    E_NOTIMPL
}
unsafe extern "system" fn VideoFrameStep_CancelStep(iface: *mut IVideoFrameStep) -> HRESULT {
    // FIXME("iface %p, stub!\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn filter_graph_common_create(
    mut outer: *mut IUnknown,
    mut out: *mut *mut IUnknown,
    mut threaded: BOOL,
) -> HRESULT {
    let mut object: *mut filter_graph = ::core::ptr::null_mut::<filter_graph>();
    let mut hr: HRESULT = 0;
    *out = ::core::ptr::null_mut::<IUnknown>();
    object = calloc(
        (1 as usize) as _,
        (::core::mem::size_of::<filter_graph>() as usize) as _,
    ) as *mut filter_graph;
    if object.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    (*object).IBasicAudio_iface.lpVtbl = &raw const IBasicAudio_VTable;
    (*object).IBasicVideo2_iface.lpVtbl = &raw const IBasicVideo_VTable;
    (*object).IFilterGraph2_iface.lpVtbl = &raw const IFilterGraph2_VTable;
    (*object).IGraphConfig_iface.lpVtbl = &raw const IGraphConfig_VTable;
    (*object).IGraphVersion_iface.lpVtbl = &raw const IGraphVersion_VTable;
    (*object).IMediaControl_iface.lpVtbl = &raw const IMediaControl_VTable;
    (*object).IMediaEventEx_iface.lpVtbl = &raw const IMediaEventEx_VTable;
    (*object).IMediaEventSink_iface.lpVtbl = &raw const IMediaEventSink_VTable;
    (*object).IMediaFilter_iface.lpVtbl = &raw const IMediaFilter_VTable;
    (*object).IMediaPosition_iface.lpVtbl = &raw const IMediaPosition_VTable;
    (*object).IMediaSeeking_iface.lpVtbl = &raw const IMediaSeeking_VTable;
    (*object).IObjectWithSite_iface.lpVtbl = &raw const IObjectWithSite_VTable;
    (*object).IUnknown_inner.lpVtbl = &raw const IInner_VTable;
    (*object).IVideoFrameStep_iface.lpVtbl = &raw const VideoFrameStep_vtbl;
    (*object).IVideoWindow_iface.lpVtbl = &raw const IVideoWindow_VTable;
    (*object).ref_ = 1 as LONG;
    (*object).outer_unk = if !outer.is_null() {
        outer
    } else {
        &raw mut (*object).IUnknown_inner
    };
    hr = CoCreateInstance(
        &raw const CLSID_FilterMapper2,
        (*object).outer_unk as LPUNKNOWN,
        CLSCTX_INPROC_SERVER as DWORD,
        &raw const IID_IUnknown,
        &raw mut (*object).punkFilterMapper2 as *mut LPVOID,
    );
    if hr < 0 as HRESULT {
        ERR!("Failed to create filter mapper, hr %#lx.\n", hr);
        free(object as *mut ::core::ffi::c_void);
        return hr;
    }
    InitializeCriticalSectionEx(
        &raw mut (*object).cs,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), "\0").as_ptr() as DWORD_PTR;
    InitializeCriticalSectionEx(
        &raw mut (*object).event_cs,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).event_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), "\0").as_ptr() as DWORD_PTR;

    (*object).defaultclock = TRUE as BOOL;

    (*object).media_event_handle = CreateEventW(
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        (TRUE) as BOOL,
        (FALSE) as BOOL,
        ::core::ptr::null::<WCHAR>(),
    );
    list_init(&raw mut (*object).media_events);
    list_init(&raw mut (*object).filters);
    (*object).HandleEcClockChanged = TRUE as LONG;
    (*object).HandleEcComplete = TRUE as LONG;
    (*object).HandleEcRepaint = TRUE as LONG;
    (*object).hEventCompletion = CreateEventW(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );

    (*object).name_index = 1 as ::core::ffi::c_uint;
    (*object).timeformatseek = TIME_FORMAT_MEDIA_TIME;

    (*object).set_threaded(
        (threaded != 0) as ::core::ffi::c_int as ::core::ffi::c_uint,
    );

    EnterCriticalSection(&raw mut message_cs);
    if threaded != 0 && {
        let fresh20 = message_thread_refcount;
        message_thread_refcount = message_thread_refcount.wrapping_add(1);
        fresh20 == 0
    } {
        message_thread_ret = CreateEventW(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            ::core::ptr::null::<WCHAR>(),
        );
        message_thread = CreateThread(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            0 as DWORD,
            Some(message_thread_run),
            object as PVOID,
            0 as DWORD,
            &raw mut message_thread_id,
        );
        WaitForSingleObject(message_thread_ret, INFINITE);
    }
    LeaveCriticalSection(&raw mut message_cs);

    TRACE!(
        "Created %sthreaded filter graph %p.\n",
        if threaded != 0 {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"non-\0".as_ptr() as *const ::core::ffi::c_char
        },
        object,
    );

    *out = &raw mut (*object).IUnknown_inner;
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn filter_graph_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    return filter_graph_common_create(outer, out, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn filter_graph_no_thread_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    return filter_graph_common_create(outer, out, (FALSE) as BOOL);
}

// COM vtable tables — generated from filtergraph.c by vtbl_gen.py
/// filtergraph.c:304 `static const IEnumFiltersVtbl EnumFilters_vtbl`  (slot order: rust:types_amd64.rs)
pub static EnumFilters_vtbl: IEnumFiltersVtbl = IEnumFiltersVtbl {
    QueryInterface: Some(EnumFilters_QueryInterface),
    AddRef: Some(EnumFilters_AddRef),
    Release: Some(EnumFilters_Release),
    Next: Some(EnumFilters_Next),
    Skip: Some(EnumFilters_Skip),
    Reset: Some(EnumFilters_Reset),
    Clone: Some(EnumFilters_Clone),
};

/// filtergraph.c:1679 `static const IFilterGraph2Vtbl IFilterGraph2_VTable`  (slot order: rust:types_amd64.rs)
pub static IFilterGraph2_VTable: IFilterGraph2Vtbl = IFilterGraph2Vtbl {
    QueryInterface: Some(FilterGraph2_QueryInterface),
    AddRef: Some(FilterGraph2_AddRef),
    Release: Some(FilterGraph2_Release),
    AddFilter: Some(FilterGraph2_AddFilter),
    RemoveFilter: Some(FilterGraph2_RemoveFilter),
    EnumFilters: Some(FilterGraph2_EnumFilters),
    FindFilterByName: Some(FilterGraph2_FindFilterByName),
    ConnectDirect: Some(FilterGraph2_ConnectDirect),
    Reconnect: Some(FilterGraph2_Reconnect),
    Disconnect: Some(FilterGraph2_Disconnect),
    SetDefaultSyncSource: Some(FilterGraph2_SetDefaultSyncSource),
    Connect: Some(FilterGraph2_Connect),
    Render: Some(FilterGraph2_Render),
    RenderFile: Some(FilterGraph2_RenderFile),
    AddSourceFilter: Some(FilterGraph2_AddSourceFilter),
    SetLogFile: Some(FilterGraph2_SetLogFile),
    Abort: Some(FilterGraph2_Abort),
    ShouldOperationContinue: Some(FilterGraph2_ShouldOperationContinue),
    AddSourceFilterForMoniker: Some(FilterGraph2_AddSourceFilterForMoniker),
    ReconnectEx: Some(FilterGraph2_ReconnectEx),
    RenderEx: Some(FilterGraph2_RenderEx),
};

/// filtergraph.c:2099 `static const IMediaControlVtbl IMediaControl_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaControl_VTable: IMediaControlVtbl = IMediaControlVtbl {
    QueryInterface: Some(MediaControl_QueryInterface),
    AddRef: Some(MediaControl_AddRef),
    Release: Some(MediaControl_Release),
    GetTypeInfoCount: Some(MediaControl_GetTypeInfoCount),
    GetTypeInfo: Some(MediaControl_GetTypeInfo),
    GetIDsOfNames: Some(MediaControl_GetIDsOfNames),
    Invoke: Some(MediaControl_Invoke),
    Run: Some(MediaControl_Run),
    Pause: Some(MediaControl_Pause),
    Stop: Some(MediaControl_Stop),
    GetState: Some(MediaControl_GetState),
    RenderFile: Some(MediaControl_RenderFile),
    AddSourceFilter: Some(MediaControl_AddSourceFilter),
    get_FilterCollection: Some(MediaControl_get_FilterCollection),
    get_RegFilterCollection: Some(MediaControl_get_RegFilterCollection),
    StopWhenReady: Some(MediaControl_StopWhenReady),
};

/// filtergraph.c:2567 `static const IMediaSeekingVtbl IMediaSeeking_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaSeeking_VTable: IMediaSeekingVtbl = IMediaSeekingVtbl {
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

/// filtergraph.c:2795 `static const IMediaPositionVtbl IMediaPosition_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaPosition_VTable: IMediaPositionVtbl = IMediaPositionVtbl {
    QueryInterface: Some(MediaPosition_QueryInterface),
    AddRef: Some(MediaPosition_AddRef),
    Release: Some(MediaPosition_Release),
    GetTypeInfoCount: Some(MediaPosition_GetTypeInfoCount),
    GetTypeInfo: Some(MediaPosition_GetTypeInfo),
    GetIDsOfNames: Some(MediaPosition_GetIDsOfNames),
    Invoke: Some(MediaPosition_Invoke),
    get_Duration: Some(MediaPosition_get_Duration),
    put_CurrentPosition: Some(MediaPosition_put_CurrentPosition),
    get_CurrentPosition: Some(MediaPosition_get_CurrentPosition),
    get_StopTime: Some(MediaPosition_get_StopTime),
    put_StopTime: Some(MediaPosition_put_StopTime),
    get_PrerollTime: Some(MediaPosition_get_PrerollTime),
    put_PrerollTime: Some(MediaPosition_put_PrerollTime),
    put_Rate: Some(MediaPosition_put_Rate),
    get_Rate: Some(MediaPosition_get_Rate),
    CanSeekForward: Some(MediaPosition_CanSeekForward),
    CanSeekBackward: Some(MediaPosition_CanSeekBackward),
};

/// filtergraph.c:2867 `static const IObjectWithSiteVtbl IObjectWithSite_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static IObjectWithSite_VTable: IObjectWithSiteVtbl = IObjectWithSiteVtbl {
    QueryInterface: Some(ObjectWithSite_QueryInterface),
    AddRef: Some(ObjectWithSite_AddRef),
    Release: Some(ObjectWithSite_Release),
    SetSite: Some(ObjectWithSite_SetSite),
    GetSite: Some(ObjectWithSite_GetSite),
};

/// filtergraph.c:3073 `static const IBasicAudioVtbl IBasicAudio_VTable`  (slot order: rust:types_amd64.rs)
pub static IBasicAudio_VTable: IBasicAudioVtbl = IBasicAudioVtbl {
    QueryInterface: Some(BasicAudio_QueryInterface),
    AddRef: Some(BasicAudio_AddRef),
    Release: Some(BasicAudio_Release),
    GetTypeInfoCount: Some(BasicAudio_GetTypeInfoCount),
    GetTypeInfo: Some(BasicAudio_GetTypeInfo),
    GetIDsOfNames: Some(BasicAudio_GetIDsOfNames),
    Invoke: Some(BasicAudio_Invoke),
    put_Volume: Some(BasicAudio_put_Volume),
    get_Volume: Some(BasicAudio_get_Volume),
    put_Balance: Some(BasicAudio_put_Balance),
    get_Balance: Some(BasicAudio_get_Balance),
};

/// filtergraph.c:3829 `static const IBasicVideo2Vtbl IBasicVideo_VTable`  (slot order: rust:types_amd64.rs)
pub static IBasicVideo_VTable: IBasicVideo2Vtbl = IBasicVideo2Vtbl {
    QueryInterface: Some(BasicVideo_QueryInterface),
    AddRef: Some(BasicVideo_AddRef),
    Release: Some(BasicVideo_Release),
    GetTypeInfoCount: Some(BasicVideo_GetTypeInfoCount),
    GetTypeInfo: Some(BasicVideo_GetTypeInfo),
    GetIDsOfNames: Some(BasicVideo_GetIDsOfNames),
    Invoke: Some(BasicVideo_Invoke),
    get_AvgTimePerFrame: Some(BasicVideo_get_AvgTimePerFrame),
    get_BitRate: Some(BasicVideo_get_BitRate),
    get_BitErrorRate: Some(BasicVideo_get_BitErrorRate),
    get_VideoWidth: Some(BasicVideo_get_VideoWidth),
    get_VideoHeight: Some(BasicVideo_get_VideoHeight),
    put_SourceLeft: Some(BasicVideo_put_SourceLeft),
    get_SourceLeft: Some(BasicVideo_get_SourceLeft),
    put_SourceWidth: Some(BasicVideo_put_SourceWidth),
    get_SourceWidth: Some(BasicVideo_get_SourceWidth),
    put_SourceTop: Some(BasicVideo_put_SourceTop),
    get_SourceTop: Some(BasicVideo_get_SourceTop),
    put_SourceHeight: Some(BasicVideo_put_SourceHeight),
    get_SourceHeight: Some(BasicVideo_get_SourceHeight),
    put_DestinationLeft: Some(BasicVideo_put_DestinationLeft),
    get_DestinationLeft: Some(BasicVideo_get_DestinationLeft),
    put_DestinationWidth: Some(BasicVideo_put_DestinationWidth),
    get_DestinationWidth: Some(BasicVideo_get_DestinationWidth),
    put_DestinationTop: Some(BasicVideo_put_DestinationTop),
    get_DestinationTop: Some(BasicVideo_get_DestinationTop),
    put_DestinationHeight: Some(BasicVideo_put_DestinationHeight),
    get_DestinationHeight: Some(BasicVideo_get_DestinationHeight),
    SetSourcePosition: Some(BasicVideo_SetSourcePosition),
    GetSourcePosition: Some(BasicVideo_GetSourcePosition),
    SetDefaultSourcePosition: Some(BasicVideo_SetDefaultSourcePosition),
    SetDestinationPosition: Some(BasicVideo_SetDestinationPosition),
    GetDestinationPosition: Some(BasicVideo_GetDestinationPosition),
    SetDefaultDestinationPosition: Some(BasicVideo_SetDefaultDestinationPosition),
    GetVideoSize: Some(BasicVideo_GetVideoSize),
    GetVideoPaletteEntries: Some(BasicVideo_GetVideoPaletteEntries),
    GetCurrentImage: Some(BasicVideo_GetCurrentImage),
    IsUsingDefaultSource: Some(BasicVideo_IsUsingDefaultSource),
    IsUsingDefaultDestination: Some(BasicVideo_IsUsingDefaultDestination),
    GetPreferredAspectRatio: Some(BasicVideo2_GetPreferredAspectRatio),
};

/// filtergraph.c:5019 `static const IVideoWindowVtbl IVideoWindow_VTable`  (slot order: rust:types_amd64.rs)
pub static IVideoWindow_VTable: IVideoWindowVtbl = IVideoWindowVtbl {
    QueryInterface: Some(VideoWindow_QueryInterface),
    AddRef: Some(VideoWindow_AddRef),
    Release: Some(VideoWindow_Release),
    GetTypeInfoCount: Some(VideoWindow_GetTypeInfoCount),
    GetTypeInfo: Some(VideoWindow_GetTypeInfo),
    GetIDsOfNames: Some(VideoWindow_GetIDsOfNames),
    Invoke: Some(VideoWindow_Invoke),
    put_Caption: Some(VideoWindow_put_Caption),
    get_Caption: Some(VideoWindow_get_Caption),
    put_WindowStyle: Some(VideoWindow_put_WindowStyle),
    get_WindowStyle: Some(VideoWindow_get_WindowStyle),
    put_WindowStyleEx: Some(VideoWindow_put_WindowStyleEx),
    get_WindowStyleEx: Some(VideoWindow_get_WindowStyleEx),
    put_AutoShow: Some(VideoWindow_put_AutoShow),
    get_AutoShow: Some(VideoWindow_get_AutoShow),
    put_WindowState: Some(VideoWindow_put_WindowState),
    get_WindowState: Some(VideoWindow_get_WindowState),
    put_BackgroundPalette: Some(VideoWindow_put_BackgroundPalette),
    get_BackgroundPalette: Some(VideoWindow_get_BackgroundPalette),
    put_Visible: Some(VideoWindow_put_Visible),
    get_Visible: Some(VideoWindow_get_Visible),
    put_Left: Some(VideoWindow_put_Left),
    get_Left: Some(VideoWindow_get_Left),
    put_Width: Some(VideoWindow_put_Width),
    get_Width: Some(VideoWindow_get_Width),
    put_Top: Some(VideoWindow_put_Top),
    get_Top: Some(VideoWindow_get_Top),
    put_Height: Some(VideoWindow_put_Height),
    get_Height: Some(VideoWindow_get_Height),
    put_Owner: Some(VideoWindow_put_Owner),
    get_Owner: Some(VideoWindow_get_Owner),
    put_MessageDrain: Some(VideoWindow_put_MessageDrain),
    get_MessageDrain: Some(VideoWindow_get_MessageDrain),
    get_BorderColor: Some(VideoWindow_get_BorderColor),
    put_BorderColor: Some(VideoWindow_put_BorderColor),
    get_FullScreenMode: Some(VideoWindow_get_FullScreenMode),
    put_FullScreenMode: Some(VideoWindow_put_FullScreenMode),
    SetWindowForeground: Some(VideoWindow_SetWindowForeground),
    NotifyOwnerMessage: Some(VideoWindow_NotifyOwnerMessage),
    SetWindowPosition: Some(VideoWindow_SetWindowPosition),
    GetWindowPosition: Some(VideoWindow_GetWindowPosition),
    GetMinIdealImageSize: Some(VideoWindow_GetMinIdealImageSize),
    GetMaxIdealImageSize: Some(VideoWindow_GetMaxIdealImageSize),
    GetRestorePosition: Some(VideoWindow_GetRestorePosition),
    HideCursor: Some(VideoWindow_HideCursor),
    IsCursorHidden: Some(VideoWindow_IsCursorHidden),
};

/// filtergraph.c:5302 `static const IMediaEventExVtbl IMediaEventEx_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaEventEx_VTable: IMediaEventExVtbl = IMediaEventExVtbl {
    QueryInterface: Some(MediaEvent_QueryInterface),
    AddRef: Some(MediaEvent_AddRef),
    Release: Some(MediaEvent_Release),
    GetTypeInfoCount: Some(MediaEvent_GetTypeInfoCount),
    GetTypeInfo: Some(MediaEvent_GetTypeInfo),
    GetIDsOfNames: Some(MediaEvent_GetIDsOfNames),
    Invoke: Some(MediaEvent_Invoke),
    GetEventHandle: Some(MediaEvent_GetEventHandle),
    GetEvent: Some(MediaEvent_GetEvent),
    WaitForCompletion: Some(MediaEvent_WaitForCompletion),
    CancelDefaultHandling: Some(MediaEvent_CancelDefaultHandling),
    RestoreDefaultHandling: Some(MediaEvent_RestoreDefaultHandling),
    FreeEventParams: Some(MediaEvent_FreeEventParams),
    SetNotifyWindow: Some(MediaEvent_SetNotifyWindow),
    SetNotifyFlags: Some(MediaEvent_SetNotifyFlags),
    GetNotifyFlags: Some(MediaEvent_GetNotifyFlags),
};

/// filtergraph.c:5642 `static const IMediaFilterVtbl IMediaFilter_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaFilter_VTable: IMediaFilterVtbl = IMediaFilterVtbl {
    QueryInterface: Some(MediaFilter_QueryInterface),
    AddRef: Some(MediaFilter_AddRef),
    Release: Some(MediaFilter_Release),
    GetClassID: Some(MediaFilter_GetClassID),
    Stop: Some(MediaFilter_Stop),
    Pause: Some(MediaFilter_Pause),
    Run: Some(MediaFilter_Run),
    GetState: Some(MediaFilter_GetState),
    SetSyncSource: Some(MediaFilter_SetSyncSource),
    GetSyncSource: Some(MediaFilter_GetSyncSource),
};

/// filtergraph.c:5728 `static const IMediaEventSinkVtbl IMediaEventSink_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaEventSink_VTable: IMediaEventSinkVtbl = IMediaEventSinkVtbl {
    QueryInterface: Some(MediaEventSink_QueryInterface),
    AddRef: Some(MediaEventSink_AddRef),
    Release: Some(MediaEventSink_Release),
    Notify: Some(MediaEventSink_Notify),
};

/// filtergraph.c:5869 `static const IGraphConfigVtbl IGraphConfig_VTable`  (slot order: rust:types_amd64.rs)
pub static IGraphConfig_VTable: IGraphConfigVtbl = IGraphConfigVtbl {
    QueryInterface: Some(GraphConfig_QueryInterface),
    AddRef: Some(GraphConfig_AddRef),
    Release: Some(GraphConfig_Release),
    Reconnect: Some(GraphConfig_Reconnect),
    Reconfigure: Some(GraphConfig_Reconfigure),
    AddFilterToCache: Some(GraphConfig_AddFilterToCache),
    EnumCacheFilter: Some(GraphConfig_EnumCacheFilter),
    RemoveFilterFromCache: Some(GraphConfig_RemoveFilterFromCache),
    GetStartTime: Some(GraphConfig_GetStartTime),
    PushThroughData: Some(GraphConfig_PushThroughData),
    SetFilterFlags: Some(GraphConfig_SetFilterFlags),
    GetFilterFlags: Some(GraphConfig_GetFilterFlags),
    RemoveFilterEx: Some(GraphConfig_RemoveFilterEx),
};

/// filtergraph.c:5925 `static const IGraphVersionVtbl IGraphVersion_VTable`  (slot order: rust:types_amd64.rs)
pub static IGraphVersion_VTable: IGraphVersionVtbl = IGraphVersionVtbl {
    QueryInterface: Some(GraphVersion_QueryInterface),
    AddRef: Some(GraphVersion_AddRef),
    Release: Some(GraphVersion_Release),
    QueryVersion: Some(GraphVersion_QueryVersion),
};

/// filtergraph.c:5974 `static const IVideoFrameStepVtbl VideoFrameStep_vtbl`  (slot order: rust:types_amd64.rs)
pub static VideoFrameStep_vtbl: IVideoFrameStepVtbl = IVideoFrameStepVtbl {
    QueryInterface: Some(VideoFrameStep_QueryInterface),
    AddRef: Some(VideoFrameStep_AddRef),
    Release: Some(VideoFrameStep_Release),
    Step: Some(VideoFrameStep_Step),
    CanStep: Some(VideoFrameStep_CanStep),
    CancelStep: Some(VideoFrameStep_CancelStep),
};

/// filtergraph.c:5984 `static const IUnknownVtbl IInner_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static IInner_VTable: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(FilterGraphInner_QueryInterface),
    AddRef: Some(FilterGraphInner_AddRef),
    Release: Some(FilterGraphInner_Release),
};
