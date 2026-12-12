use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
    fn wine_dbgstr_longlong(v: ULONGLONG) -> *const core::ffi::c_char;
    static __wine_dbch___default: *mut __wine_debug_channel;
}
extern "system" {
    fn debugstr_w(s: *const WCHAR) -> *const ::core::ffi::c_char;
}

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wmvcore)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMReader {
    pub IWMReader_iface: IWMReader,
    pub IWMReaderAdvanced6_iface: IWMReaderAdvanced6,
    pub IWMReaderAccelerator_iface: IWMReaderAccelerator,
    pub IWMReaderNetworkConfig2_iface: IWMReaderNetworkConfig2,
    pub IWMReaderStreamClock_iface: IWMReaderStreamClock,
    pub IWMReaderTypeNegotiation_iface: IWMReaderTypeNegotiation,
    pub IWMReaderTimecode_iface: IWMReaderTimecode,
    pub IWMReaderPlaylistBurn_iface: IWMReaderPlaylistBurn,
    pub IWMHeaderInfo3_iface: IWMHeaderInfo3,
    pub IWMLanguageList_iface: IWMLanguageList,
    pub IReferenceClock_iface: IReferenceClock,
    pub IWMProfile3_iface: IWMProfile3,
    pub IWMPacketSize2_iface: IWMPacketSize2,
    pub ref_: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMSyncReader {
    pub IWMSyncReader_iface: IWMSyncReader,
    pub ref_: LONG,
}

static CONNECTION_BANDWIDTH_FILE: &[u8] =
    b"dll/win32/wmvcore/reader.c\0";
static CONNECTION_BANDWIDTH_FUNC: &[u8] = b"networkconfig_GetConnectionBandwidth\0";
static CONNECTION_BANDWIDTH_FMT: &[u8] = b"%p, %p\n\0";

#[allow(non_snake_case)]

const __WINE_DBCL_FIXME: __wine_debug_class = 2;

unsafe extern "C" fn impl_from_IWMReader(iface: *mut IWMReader) -> *mut WMReader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(WMReader, IWMReader_iface)) as *mut WMReader;
}
unsafe extern "system" fn WMReader_QueryInterface(
    iface: *mut IWMReader,
    riid: *const GUID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReader_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReader)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReader %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReader_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAdvanced)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAdvanced %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAdvanced6_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAdvanced2)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAdvanced2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAdvanced6_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAdvanced3)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAdvanced3 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAdvanced6_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAdvanced4)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAdvanced4 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAdvanced6_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAdvanced5)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAdvanced5 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAdvanced6_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAdvanced6)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAdvanced6 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAdvanced6_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderAccelerator)) != false {
        WINE_TRACE!("(%p)->(IID_IWMReaderAccelerator %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderAccelerator_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderNetworkConfig)) != false {
        WINE_TRACE!("(%p)->(IWMReaderNetworkConfig %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderNetworkConfig2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderNetworkConfig2)) != false {
        WINE_TRACE!("(%p)->(IWMReaderNetworkConfig2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderNetworkConfig2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderStreamClock)) != false {
        WINE_TRACE!("(%p)->(IWMReaderStreamClock %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderStreamClock_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderTypeNegotiation)) != false {
        WINE_TRACE!("(%p)->(IWMReaderTypeNegotiation %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderTypeNegotiation_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderTimecode)) != false {
        WINE_TRACE!("(%p)->(IWMReaderTimecode %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderTimecode_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMReaderPlaylistBurn)) != false {
        WINE_TRACE!("(%p)->(IWMReaderPlaylistBurn %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMReaderPlaylistBurn_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMHeaderInfo)) != false {
        WINE_TRACE!("(%p)->(IWMHeaderInfo %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMHeaderInfo3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMHeaderInfo2)) != false {
        WINE_TRACE!("(%p)->(IWMHeaderInfo2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMHeaderInfo3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMHeaderInfo3)) != false {
        WINE_TRACE!("(%p)->(IWMHeaderInfo3 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMHeaderInfo3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMLanguageList)) != false {
        WINE_TRACE!("(%p)->(IWMLanguageList %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMLanguageList_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IReferenceClock)) != false {
        WINE_TRACE!("(%p)->(IWMLanguageList %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IReferenceClock_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMProfile)) != false {
        WINE_TRACE!("(%p)->(IWMProfile %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMProfile3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMProfile2)) != false {
        WINE_TRACE!("(%p)->(IWMProfile2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMProfile3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMProfile3)) != false {
        WINE_TRACE!("(%p)->(IWMProfile3 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMProfile3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMPacketSize)) != false {
        WINE_TRACE!("(%p)->(IWMPacketSize %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMPacketSize2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMPacketSize2)) != false {
        WINE_TRACE!("(%p)->(IWMPacketSize2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWMPacketSize2_iface) as *mut ::core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn WMReader_AddRef(iface: *mut IWMReader) -> ULONG {
    let This: *mut WMReader = impl_from_IWMReader(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);

    return ref_0 as ULONG;
}

unsafe extern "system" fn WMReader_Release(iface: *mut IWMReader) -> ULONG {
    let This: *mut WMReader = impl_from_IWMReader(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn WMReader_Open(iface: *mut IWMReader, url: *const WCHAR, callback: *mut IWMReaderCallback, context: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);
    TRACE!("(%p)->(%s %p %p)\n", This, debugstr_w(url), callback, context);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_Close(mut iface: *mut IWMReader) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);
    WINE_FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_GetOutputCount(iface: *mut IWMReader, outputs: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReader(iface);
    FIXME!("(%p)->(%p)\n", This, outputs);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReader_GetOutputProps(
    iface: *mut IWMReader,
    output_num: DWORD,
    output: *mut *mut IWMOutputMediaProps,
) -> HRESULT {
    let _ = (output_num, output);
    let This: *mut WMReader = impl_from_IWMReader(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_SetOutputProps(
    iface: *mut IWMReader,
    output_num: DWORD,
    output: *mut IWMOutputMediaProps,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);
    WINE_FIXME!("(%p)->(%u %p)\n", This, output_num, output);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_GetOutputFormatCount(iface: *mut IWMReader, output_num: DWORD, formats: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_GetOutputFormat(
    iface: *mut IWMReader,
    output_num: DWORD,
    format_num: DWORD,
    props: *mut *mut IWMOutputMediaProps,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReader(iface);
    WINE_FIXME!("(%p)->(%u %u %p)\n", This, output_num, format_num, props);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReader_Start(
    mut iface: *mut IWMReader,
    mut start: QWORD,
    mut duration: QWORD,
    mut rate: ::core::ffi::c_float,
    mut context: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);
    WINE_FIXME!("(%p)->(%s %s %f %p)\n", This, wine_dbgstr_longlong(start as ULONGLONG), wine_dbgstr_longlong(duration as ULONGLONG), rate as ::core::ffi::c_double, context);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_Stop(iface: *mut IWMReader) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReader(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_Pause(iface: *mut IWMReader) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReader(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReader_Resume(mut iface: *mut IWMReader) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReader(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderAdvanced6(mut iface: *mut IWMReaderAdvanced6) -> *mut WMReader {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(WMReader, IWMReaderAdvanced6_iface),
    ) as *mut WMReader;
}

unsafe extern "system" fn WMReaderAdvanced_QueryInterface(iface: *mut IWMReaderAdvanced6, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn WMReaderAdvanced_AddRef(iface: *mut IWMReaderAdvanced6) -> ULONG {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn WMReaderAdvanced_Release(iface: *mut IWMReaderAdvanced6) -> ULONG {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn WMReaderAdvanced_SetUserProvidedClock(iface: *mut IWMReaderAdvanced6, user_clock: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, user_clock);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetUserProvidedClock(iface: *mut IWMReaderAdvanced6, user_clock: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%p)\n", This, user_clock);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_DeliverTime(iface: *mut IWMReaderAdvanced6, time: QWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%s)\n", This, wine_dbgstr_longlong(time as ULONGLONG));
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_SetManualStreamSelection(iface: *mut IWMReaderAdvanced6, selection: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%x)\n", This, selection);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetManualStreamSelection(
    iface: *mut IWMReaderAdvanced6,
    selection: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, selection);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced_SetStreamsSelected(
    mut iface: *mut IWMReaderAdvanced6,
    mut stream_count: WORD,
    mut stream_numbers: *mut WORD,
    mut selections: *mut WMT_STREAM_SELECTION,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %p %p)\n", This, stream_count as i32, stream_numbers, selections);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetStreamSelected(iface: *mut IWMReaderAdvanced6, stream_num: WORD, selection: *mut WMT_STREAM_SELECTION) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_SetReceiveSelectionCallbacks(iface: *mut IWMReaderAdvanced6, get_callbacks: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, get_callbacks);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetReceiveSelectionCallbacks(iface: *mut IWMReaderAdvanced6, get_callbacks: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        TRACE!("(%p)->(%p)\n", This, get_callbacks);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_SetReceiveStreamSamples(iface: *mut IWMReaderAdvanced6, stream_num: WORD, receive_stream_samples: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%d %x)\n", This, stream_num as i32, receive_stream_samples);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetReceiveStreamSamples(iface: *mut IWMReaderAdvanced6, stream_num: WORD, receive_stream_samples: *mut BOOL) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%d %p)\n", This, stream_num as i32, receive_stream_samples);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_SetAllocateForOutput(iface: *mut IWMReaderAdvanced6, output_num: DWORD, allocate: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%d %x)\n", This, output_num, allocate);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetAllocateForOutput(iface: *mut IWMReaderAdvanced6, output_num: DWORD, allocate: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_SetAllocateForStream(iface: *mut IWMReaderAdvanced6, output_num: WORD, allocate: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %x)\n", This, output_num as core::ffi::c_int, allocate);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetAllocateForStream(
    iface: *mut IWMReaderAdvanced6,
    output_num: WORD,
    allocate: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, output_num as ::core::ffi::c_int, allocate);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced_GetStatistics(iface: *mut IWMReaderAdvanced6, statistics: *mut WM_READER_STATISTICS) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    let _ = statistics;
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced_SetClientInfo(iface: *mut IWMReaderAdvanced6, client_info: *mut WM_READER_CLIENTINFO) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    let _ = client_info;
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetMaxOutputSampleSize(iface: *mut IWMReaderAdvanced6, output: DWORD, max: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_GetMaxStreamSampleSize(iface: *mut IWMReaderAdvanced6, stream: WORD, max: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced_NotifyLateDelivery(iface: *mut IWMReaderAdvanced6, lateness: QWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%s)\n", This, wine_dbgstr_longlong(lateness as ULONGLONG));
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_SetPlayMode(iface: *mut IWMReaderAdvanced6, mode: WMT_PLAY_MODE) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%d)\n", This, mode as u32);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetPlayMode(iface: *mut IWMReaderAdvanced6, mode: *mut WMT_PLAY_MODE) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%p)\n", This, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetBufferProgress(iface: *mut IWMReaderAdvanced6, percent: *mut DWORD, buffering: *mut QWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%p %p)\n", This, percent, buffering);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetDownloadProgress(iface: *mut IWMReaderAdvanced6, percent: *mut DWORD, bytes_downloaded: *mut QWORD, download: *mut QWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetSaveAsProgress(iface: *mut IWMReaderAdvanced6, percent: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, percent);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_SaveFileAs(iface: *mut IWMReaderAdvanced6, filename: LPCWSTR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(filename));
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetProtocolName(iface: *mut IWMReaderAdvanced6, protocol: *mut WCHAR, protocol_len: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%p %p)\n", This, protocol, protocol_len);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced2_StartAtMarker(
    iface: *mut IWMReaderAdvanced6,
    marker_index: WORD,
    duration: QWORD,
    rate: f32,
    context: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %s %f %p)\n", This, marker_index as core::ffi::c_int, wine_dbgstr_longlong(duration as ULONGLONG), rate as core::ffi::c_double, context);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetOutputSetting(iface: *mut IWMReaderAdvanced6, output_num: DWORD, name: *const WCHAR, type_0: *mut WMT_ATTR_DATATYPE, value: *mut BYTE, length: *mut WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%d %s %p %p %p)\n", This, output_num, debugstr_w(name), type_0, value, length);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced2_SetOutputSetting(
    mut iface: *mut IWMReaderAdvanced6,
    mut output_num: DWORD,
    mut name: *const WCHAR,
    mut type_0: WMT_ATTR_DATATYPE,
    mut value: *const BYTE,
    mut length: WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %s %d %p %d)\n", This, output_num, debugstr_w(name), type_0 as ::core::ffi::c_uint, value, length as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_Preroll(iface: *mut IWMReaderAdvanced6, start: QWORD, duration: QWORD, rate: f32) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_SetLogClientID(iface: *mut IWMReaderAdvanced6, log_client_id: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    let _ = log_client_id;
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_GetLogClientID(iface: *mut IWMReaderAdvanced6, log_client_id: *mut BOOL) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    let _ = (This, log_client_id);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_StopBuffering(iface: *mut IWMReaderAdvanced6) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced2_OpenStream(
    iface: *mut IWMReaderAdvanced6,
    stream: *mut IStream,
    callback: *mut IWMReaderCallback,
    context: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%p %p %p)\n", This, stream, callback, context);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced3_StopNetStreaming(iface: *mut IWMReaderAdvanced6) -> HRESULT {
    #[allow(unused_variables, unused_mut)]
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced3_StartAtPosition(iface: *mut IWMReaderAdvanced6, stream_num: WORD, offset_start: *mut core::ffi::c_void, duration: *mut core::ffi::c_void, format: WMT_OFFSET_FORMAT, rate: f32, context: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_GetLanguageCount(iface: *mut IWMReaderAdvanced6, output_num: DWORD, language_count: *mut WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, output_num, language_count);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_GetLanguage(
    iface: *mut IWMReaderAdvanced6,
    output_num: DWORD,
    language: WORD,
    language_string: *mut WCHAR,
    language_string_len: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_GetMaxSpeedFactor(iface: *mut IWMReaderAdvanced6, factor: *mut f64) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%p)\n", This, factor);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_IsUsingFastCache(iface: *mut IWMReaderAdvanced6, using_fast_cache: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    TRACE!("(%p)->(%p)\n", This, using_fast_cache);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_AddLogParam(iface: *mut IWMReaderAdvanced6, namespace: *const WCHAR, name: *const WCHAR, value: *const WCHAR) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced4_SendLogParams(iface: *mut IWMReaderAdvanced6) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_CanSaveFileAs(
    mut iface: *mut IWMReaderAdvanced6,
    mut can_save: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, can_save);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced4_CancelSaveFileAs(iface: *mut IWMReaderAdvanced6) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMReaderAdvanced4_GetURL(iface: *mut IWMReaderAdvanced6, url: *mut WCHAR, url_len: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    FIXME!("(%p)->(%p %p)\n", This, url, url_len);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced5_SetPlayerHook(
    iface: *mut IWMReaderAdvanced6,
    output_num: DWORD,
    hook: *mut IWMPlayerHook,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, output_num, hook);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMReaderAdvanced6_SetProtextStreamSamples(
    iface: *mut IWMReaderAdvanced6,
    cert: *mut BYTE,
    cert_size: DWORD,
    cert_type: DWORD,
    flags: DWORD,
    initialization_vector: *mut BYTE,
    initialization_vector_size: *mut DWORD,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderAdvanced6(iface);
    WINE_FIXME!("(%p)->(%p %d %d %x %p %p)\n", This, cert, cert_size, cert_type, flags, initialization_vector, initialization_vector_size);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderAccelerator(iface: *mut IWMReaderAccelerator) -> *mut WMReader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(WMReader, IWMReaderAccelerator_iface)) as *mut WMReader;
}

unsafe extern "system" fn reader_accl_QueryInterface(iface: *mut IWMReaderAccelerator, riid: *const GUID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAccelerator(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, object);
}

unsafe extern "system" fn reader_accl_AddRef(iface: *mut IWMReaderAccelerator) -> ULONG {
    let This: *mut WMReader = impl_from_IWMReaderAccelerator(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn reader_accl_Release(iface: *mut IWMReaderAccelerator) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderAccelerator(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn reader_accl_GetCodecInterface(mut iface: *mut IWMReaderAccelerator, mut output: DWORD, riid: *const IID, mut codec: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAccelerator(iface);
    WINE_FIXME!("%p, %d, %s, %p\n", This, output, debugstr_guid(riid as *const _GUID), codec);
    return E_NOTIMPL;
}

unsafe extern "system" fn reader_accl_Notify(
    iface: *mut IWMReaderAccelerator,
    output: DWORD,
    subtype: *mut WM_MEDIA_TYPE,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderAccelerator(iface);
    WINE_FIXME!("%p, %d, %p\n", This, output, subtype);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderNetworkConfig2(
    iface: *mut IWMReaderNetworkConfig2,
) -> *mut WMReader {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(WMReader, IWMReaderNetworkConfig2_iface),
    ) as *mut WMReader;
}

unsafe extern "system" fn networkconfig_QueryInterface(iface: *mut IWMReaderNetworkConfig2, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn networkconfig_AddRef(iface: *mut IWMReaderNetworkConfig2) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn networkconfig_Release(iface: *mut IWMReaderNetworkConfig2) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn networkconfig_GetBufferingTime(iface: *mut IWMReaderNetworkConfig2, buffering_time: *mut QWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetBufferingTime(iface: *mut IWMReaderNetworkConfig2, buffering_time: QWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    let _ = This;
    let _ = buffering_time;
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetUDPPortRanges(iface: *mut IWMReaderNetworkConfig2, array: *mut WM_PORT_NUMBER_RANGE, ranges: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    TRACE!("%p, %p, %p\n", This, array, ranges);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetUDPPortRanges(iface: *mut IWMReaderNetworkConfig2, array: *mut WM_PORT_NUMBER_RANGE, ranges: DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %p, %u\n", This, array, ranges);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_GetProxySettings(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut protocol: *const WCHAR,
    mut proxy: *mut WMT_PROXY_SETTINGS,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %s, %p\n", This, debugstr_w(protocol), proxy);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetProxySettings(iface: *mut IWMReaderNetworkConfig2, protocol: LPCWSTR, proxy: WMT_PROXY_SETTINGS) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetProxyHostName(iface: *mut IWMReaderNetworkConfig2, protocol: *const WCHAR, hostname: *mut WCHAR, size: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    TRACE!("%p, %s, %p, %p\n", This, debugstr_w(protocol), hostname, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetProxyHostName(iface: *mut IWMReaderNetworkConfig2, protocol: *const WCHAR, hostname: *const WCHAR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    TRACE!("%p, %s, %s\n", This, debugstr_w(protocol), debugstr_w(hostname));
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetProxyPort(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut protocol: *const WCHAR,
    mut port: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    TRACE!("%p, %s, %p\n", This, debugstr_w(protocol), port);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetProxyPort(iface: *mut IWMReaderNetworkConfig2, protocol: *const WCHAR, port: DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    TRACE!("%p, %s, %u\n", This, debugstr_w(protocol), port);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_GetProxyExceptionList(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut protocol: *const WCHAR,
    mut exceptions: *mut WCHAR,
    mut count: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %s, %p, %p\n", This, debugstr_w(protocol), exceptions, count);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_SetProxyExceptionList(iface: *mut IWMReaderNetworkConfig2, protocol: *const WCHAR, exceptions: *const WCHAR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %s, %s\n", This, debugstr_w(protocol), debugstr_w(exceptions));
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetProxyBypassForLocal(
    iface: *mut IWMReaderNetworkConfig2,
    protocol: *const WCHAR,
    bypass: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %s, %p\n", This, debugstr_w(protocol), bypass);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetProxyBypassForLocal(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut protocol: *const WCHAR,
    mut bypass: BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %s, %d\n", This, debugstr_w(protocol), bypass);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_GetForceRerunAutoProxyDetection(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut detection: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %p\n", This, detection);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetForceRerunAutoProxyDetection(iface: *mut IWMReaderNetworkConfig2, detection: BOOL) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %d\n", This, detection);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableMulticast(iface: *mut IWMReaderNetworkConfig2, multicast: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %p\n", This, multicast);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableMulticast(iface: *mut IWMReaderNetworkConfig2, multicast: BOOL) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableHTTP(iface: *mut IWMReaderNetworkConfig2, enable: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %p\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableHTTP(
    iface: *mut IWMReaderNetworkConfig2,
    enable: BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %d\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableUDP(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut enable: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %p\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableUDP(
    iface: *mut IWMReaderNetworkConfig2,
    enable: BOOL,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %d\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableTCP(
    iface: *mut IWMReaderNetworkConfig2,
    enable: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %p\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableTCP(iface: *mut IWMReaderNetworkConfig2, enable: BOOL) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %d\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_ResetProtocolRollover(mut iface: *mut IWMReaderNetworkConfig2) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetConnectionBandwidth(
    iface: *mut IWMReaderNetworkConfig2,
    bandwidth: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            CONNECTION_BANDWIDTH_FILE.as_ptr() as *const core::ffi::c_char,
            CONNECTION_BANDWIDTH_FUNC.as_ptr() as *const core::ffi::c_char,
            946 as core::ffi::c_int,
            CONNECTION_BANDWIDTH_FMT.as_ptr() as *const core::ffi::c_char,
            This,
            bandwidth,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetConnectionBandwidth(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut bandwidth: DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %u\n", This, bandwidth);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetNumProtocolsSupported(iface: *mut IWMReaderNetworkConfig2, protocols: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetSupportedProtocolName(
    iface: *mut IWMReaderNetworkConfig2,
    protocol_num: DWORD,
    protocol: *mut WCHAR,
    size: *mut DWORD,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %u, %p %p\n", This, protocol_num, protocol, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_AddLoggingUrl(
    iface: *mut IWMReaderNetworkConfig2,
    url: *const WCHAR,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %s\n", This, debugstr_w(url));
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetLoggingUrl(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut index: DWORD,
    mut url: *mut WCHAR,
    mut size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %u, %p, %p\n", This, index, url, size);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_GetLoggingUrlCount(mut iface: *mut IWMReaderNetworkConfig2, mut count: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %p\n", This, count);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_ResetLoggingUrlList(iface: *mut IWMReaderNetworkConfig2) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableContentCaching(
    iface: *mut IWMReaderNetworkConfig2,
    enable: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %p\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableContentCaching(iface: *mut IWMReaderNetworkConfig2, enable: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %d\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableFastCache(iface: *mut IWMReaderNetworkConfig2, enable: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %p\n", This, enable);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_SetEnableFastCache(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut enable: BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %d\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetAcceleratedStreamingDuration(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut duration: *mut QWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetAcceleratedStreamingDuration(
    iface: *mut IWMReaderNetworkConfig2,
    duration: QWORD,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %s\n", This, wine_dbgstr_longlong(duration as ULONGLONG));
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetAutoReconnectLimit(iface: *mut IWMReaderNetworkConfig2, limit: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    TRACE!("%p, %p\n", This, limit);
    return E_NOTIMPL;
}
unsafe extern "system" fn networkconfig_SetAutoReconnectLimit(
    mut iface: *mut IWMReaderNetworkConfig2,
    mut limit: DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    WINE_FIXME!("%p, %u\n", This, limit);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableResends(iface: *mut IWMReaderNetworkConfig2, enable: *mut BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableResends(iface: *mut IWMReaderNetworkConfig2, enable: BOOL) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetEnableThinning(
    iface: *mut IWMReaderNetworkConfig2,
    enable: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    FIXME!("%p, %p\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_SetEnableThinning(iface: *mut IWMReaderNetworkConfig2, enable: BOOL) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn networkconfig_GetMaxNetPacketSize(iface: *mut IWMReaderNetworkConfig2, packet_size: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderNetworkConfig2(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderStreamClock(
    mut iface: *mut IWMReaderStreamClock,
) -> *mut WMReader {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(WMReader, IWMReaderStreamClock_iface),
    ) as *mut WMReader;
}

unsafe extern "system" fn readclock_QueryInterface(iface: *mut IWMReaderStreamClock, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderStreamClock(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn readclock_AddRef(iface: *mut IWMReaderStreamClock) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderStreamClock(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn readclock_Release(iface: *mut IWMReaderStreamClock) -> ULONG {
    let This: *mut WMReader = impl_from_IWMReaderStreamClock(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}
unsafe extern "system" fn readclock_GetTime(
    iface: *mut IWMReaderStreamClock,
    now: *mut QWORD,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderStreamClock(iface);
    WINE_FIXME!("%p, %p\n", This, now);
    return E_NOTIMPL;
}

unsafe extern "system" fn readclock_SetTimer(
    iface: *mut IWMReaderStreamClock,
    when: QWORD,
    param: *mut core::ffi::c_void,
    id: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderStreamClock(iface);
    WINE_FIXME!("%p, %s, %p, %p\n", This, wine_dbgstr_longlong(when as ULONGLONG), param, id);
    return E_NOTIMPL;
}

unsafe extern "system" fn readclock_KillTimer(iface: *mut IWMReaderStreamClock, id: DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMReaderStreamClock(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderTypeNegotiation(
    mut iface: *mut IWMReaderTypeNegotiation,
) -> *mut WMReader {
    return (iface as *mut u8).sub(core::mem::offset_of!(WMReader, IWMReaderTypeNegotiation_iface))
        as *mut WMReader;
}

unsafe extern "system" fn negotiation_QueryInterface(iface: *mut IWMReaderTypeNegotiation, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderTypeNegotiation(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn negotiation_AddRef(iface: *mut IWMReaderTypeNegotiation) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderTypeNegotiation(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn negotiation_Release(iface: *mut IWMReaderTypeNegotiation) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderTypeNegotiation(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn negotiation_TryOutputProps(
    mut iface: *mut IWMReaderTypeNegotiation,
    mut output: DWORD,
    mut props: *mut IWMOutputMediaProps,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderTypeNegotiation(iface);
    WINE_FIXME!("%p, %d, %p\n", This, output, props);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderTimecode(iface: *mut IWMReaderTimecode) -> *mut WMReader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(WMReader, IWMReaderTimecode_iface)) as *mut WMReader;
}

unsafe extern "system" fn timecode_QueryInterface(iface: *mut IWMReaderTimecode, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderTimecode(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn timecode_AddRef(iface: *mut IWMReaderTimecode) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderTimecode(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn timecode_Release(iface: *mut IWMReaderTimecode) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderTimecode(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn timecode_GetTimecodeRangeCount(
    iface: *mut IWMReaderTimecode,
    num: WORD,
    count: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderTimecode(iface);
    WINE_FIXME!("%p, %d, %p\n", This, num as core::ffi::c_int, count);
    return E_NOTIMPL;
}
unsafe extern "system" fn timecode_GetTimecodeRangeBounds(
    iface: *mut IWMReaderTimecode,
    stream: WORD,
    range: WORD,
    start_timecode: *mut DWORD,
    end_timecode: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderTimecode(iface);
    WINE_FIXME!("%p, %d, %d, %p, %p\n", This, stream as ::core::ffi::c_int, range as ::core::ffi::c_int, start_timecode, end_timecode);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMReaderPlaylistBurn(iface: *mut IWMReaderPlaylistBurn) -> *mut WMReader {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(WMReader, IWMReaderPlaylistBurn_iface) as usize,
    ) as *mut WMReader;
}

unsafe extern "system" fn playlist_QueryInterface(iface: *mut IWMReaderPlaylistBurn, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn playlist_AddRef(iface: *mut IWMReaderPlaylistBurn) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn playlist_Release(iface: *mut IWMReaderPlaylistBurn) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn playlist_InitPlaylistBurn(iface: *mut IWMReaderPlaylistBurn, count: DWORD, filenames: *mut LPCWSTR_WMSDK_TYPE_SAFE, callback: *mut IWMStatusCallback, context: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn playlist_GetInitResults(iface: *mut IWMReaderPlaylistBurn, count: DWORD, stat: *mut HRESULT) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut core::ffi::c_void = __wine_dbch___default as *mut core::ffi::c_void;
        let __dbcl: i32 = __WINE_DBCL_FIXME as i32;
        ros_dbg_log(
            __dbcl,
            (__dbch).cast(),
            b"dll/win32/wmvcore/reader.c\0".as_ptr() as *const i8,
            b"playlist_GetInitResults\0".as_ptr() as *const i8,
            1321i32,
            b"%p, %d, %p\n\0".as_ptr() as *const i8,
            This,
            count,
            stat,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn playlist_Cancel(iface: *mut IWMReaderPlaylistBurn) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn playlist_EndPlaylistBurn(iface: *mut IWMReaderPlaylistBurn, result: HRESULT) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMReaderPlaylistBurn(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMHeaderInfo3(iface: *mut IWMHeaderInfo3) -> *mut WMReader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(WMReader, IWMHeaderInfo3_iface)) as *mut WMReader;
}

unsafe extern "system" fn headerinfo_QueryInterface(iface: *mut IWMHeaderInfo3, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn headerinfo_AddRef(iface: *mut IWMHeaderInfo3) -> ULONG {
    let This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn headerinfo_Release(iface: *mut IWMHeaderInfo3) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn headerinfo_GetAttributeCount(iface: *mut IWMHeaderInfo3, stream_num: WORD, attributes: *mut WORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_GetAttributeByIndex(
    iface: *mut IWMHeaderInfo3,
    index: WORD,
    stream_num: *mut WORD,
    name: *mut WCHAR,
    name_len: *mut WORD,
    type_0: *mut WMT_ATTR_DATATYPE,
    value: *mut BYTE,
    length: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d, %p, %p, %p, %p, %p, %p\n", This, index as ::core::ffi::c_int, stream_num, name, name_len, type_0, value, length);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_GetAttributeByName(
    iface: *mut IWMHeaderInfo3,
    stream_num: *mut WORD,
    name: LPCWSTR,
    type_: *mut WMT_ATTR_DATATYPE,
    value: *mut BYTE,
    length: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %p, %s, %p, %p, %p\n", This, stream_num, debugstr_w(name as *const WCHAR), type_, value, length);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_SetAttribute(iface: *mut IWMHeaderInfo3, stream_num: WORD, name: LPCWSTR, type_0: WMT_ATTR_DATATYPE, value: *const BYTE, length: WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d, %s, %d, %p, %d\n", This, stream_num as i32, debugstr_w(name as *const WCHAR), type_0 as u32, value, length as i32);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_GetMarkerCount(
    mut iface: *mut IWMHeaderInfo3,
    mut markers: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %p\n", This, markers);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_GetMarker(
    iface: *mut IWMHeaderInfo3,
    index: WORD,
    marker_name: *mut WCHAR,
    marker_len: *mut WORD,
    marker_time: *mut QWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d, %p, %p, %p\n", This, index as i32, marker_name, marker_len, marker_time);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_AddMarker(
    iface: *mut IWMHeaderInfo3,
    marker_name: LPCWSTR_WMSDK_TYPE_SAFE,
    marker_time: QWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %p, %s\n", This, marker_name, wine_dbgstr_longlong(marker_time as ULONGLONG));
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_RemoveMarker(iface: *mut IWMHeaderInfo3, index: WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d\n", This, index as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_GetScriptCount(iface: *mut IWMHeaderInfo3, scripts: *mut WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %p\n", This, scripts);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_GetScript(iface: *mut IWMHeaderInfo3, index: WORD, type_0: *mut WCHAR, type_len: *mut WORD, command: *mut WCHAR, command_len: *mut WORD, script_time: *mut QWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_AddScript(
    iface: *mut IWMHeaderInfo3,
    type_: LPCWSTR_WMSDK_TYPE_SAFE,
    command: LPCWSTR_WMSDK_TYPE_SAFE,
    script_time: QWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    FIXME!(
        "%p, %s, %s, %s\n",
        This,
        debugstr_w(type_ as *const WCHAR),
        debugstr_w(command as *const WCHAR),
        wine_dbgstr_longlong(script_time as ULONGLONG)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_RemoveScript(iface: *mut IWMHeaderInfo3, index: WORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_GetCodecInfoCount(iface: *mut IWMHeaderInfo3, codec_infos: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    FIXME!("%p, %p\n", This, codec_infos);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_GetCodecInfo(
    mut iface: *mut IWMHeaderInfo3,
    mut index: DWORD,
    mut name_len: *mut WORD,
    mut name: *mut WCHAR,
    mut description_len: *mut WORD,
    mut description: *mut WCHAR,
    mut codec_type: *mut WMT_CODEC_INFO_TYPE,
    mut codec_info_cnt: *mut WORD,
    mut codec_info: *mut BYTE,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_GetAttributeCountEx(
    mut iface: *mut IWMHeaderInfo3,
    mut stream_num: WORD,
    mut attributes: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d, %p\n", This, stream_num as ::core::ffi::c_int, attributes);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_GetAttributeIndices(
    iface: *mut IWMHeaderInfo3,
    stream_num: WORD,
    name: LPCWSTR,
    lang_index: *mut WORD,
    indices: *mut WORD,
    count: *mut WORD,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d, %s, %p, %p, %p\n", This, stream_num as i32, debugstr_w(name as *const WCHAR), lang_index, indices, count);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_GetAttributeByIndexEx(
    mut iface: *mut IWMHeaderInfo3,
    mut stream_num: WORD,
    mut index: WORD,
    mut name: LPWSTR,
    mut name_len: *mut WORD,
    mut type_0: *mut WMT_ATTR_DATATYPE,
    mut lang_index: *mut WORD,
    mut value: *mut BYTE,
    mut data_len: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %d, %d, %s, %p, %p, %p, %p, %p\n", This, stream_num as ::core::ffi::c_int, index as ::core::ffi::c_int, debugstr_w(name as *const WCHAR), name_len, type_0, lang_index, value, data_len);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_ModifyAttribute(iface: *mut IWMHeaderInfo3, stream_num: WORD, index: WORD, type_: WMT_ATTR_DATATYPE, lang_index: WORD, value: *const BYTE, length: DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn headerinfo_AddAttribute(iface: *mut IWMHeaderInfo3, stream_num: WORD, name: LPCWSTR, index: *mut WORD, type_: WMT_ATTR_DATATYPE, lang_index: WORD, value: *const BYTE, length: DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    FIXME!("%p, %d, %s, %p, %d, %d, %p, %d\n", This, stream_num as i32, debugstr_w(name), index, type_ as u32, lang_index as i32, value, length);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_DeleteAttribute(iface: *mut IWMHeaderInfo3, stream_num: WORD, index: WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    FIXME!("%p, %d, %d\n", This, stream_num, index);
    return E_NOTIMPL;
}

unsafe extern "system" fn headerinfo_AddCodecInfo(iface: *mut IWMHeaderInfo3, name: LPCWSTR_WMSDK_TYPE_SAFE, description: LPCWSTR_WMSDK_TYPE_SAFE, codec_type: WMT_CODEC_INFO_TYPE, codec_info_cnt: WORD, codec_info: *mut BYTE) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMHeaderInfo3(iface);
    WINE_FIXME!("%p, %p, %p, %d, %d, %p\n", This, name, description, codec_type as ::core::ffi::c_uint, codec_info_cnt as ::core::ffi::c_int, codec_info);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMLanguageList(iface: *mut IWMLanguageList) -> *mut WMReader {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(WMReader, IWMLanguageList_iface)) as *mut WMReader;
}

unsafe extern "system" fn langlist_QueryInterface(iface: *mut IWMLanguageList, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMLanguageList(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn langlist_AddRef(iface: *mut IWMLanguageList) -> ULONG {
    let This: *mut WMReader = impl_from_IWMLanguageList(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn langlist_Release(iface: *mut IWMLanguageList) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMLanguageList(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}
unsafe extern "system" fn langlist_GetLanguageCount(
    mut iface: *mut IWMLanguageList,
    mut count: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMLanguageList(iface);
    WINE_FIXME!("%p, %p\n", This, count);
    return E_NOTIMPL;
}

unsafe extern "system" fn langlist_GetLanguageDetails(
    iface: *mut IWMLanguageList,
    index: WORD,
    language: *mut WCHAR,
    length: *mut WORD,
) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMLanguageList(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        FIXME!("%p, %d, %p, %p\n", This, index as i32, language, length);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn langlist_AddLanguageByRFC1766String(
    iface: *mut IWMLanguageList,
    language: LPCWSTR_WMSDK_TYPE_SAFE,
    index: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMLanguageList(iface);
    WINE_FIXME!("%p, %p, %p\n", This, language, index);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IReferenceClock(iface: *mut IReferenceClock) -> *mut WMReader {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(WMReader, IReferenceClock_iface))) as *mut WMReader;
}

unsafe extern "system" fn refclock_QueryInterface(iface: *mut IReferenceClock, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut WMReader = impl_from_IReferenceClock(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn refclock_AddRef(iface: *mut IReferenceClock) -> ULONG {
    let mut This: *mut WMReader = impl_from_IReferenceClock(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn refclock_Release(iface: *mut IReferenceClock) -> ULONG {
    let This: *mut WMReader = impl_from_IReferenceClock(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn refclock_GetTime(
    iface: *mut IReferenceClock,
    time: *mut REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IReferenceClock(iface);
    WINE_FIXME!("%p, %p\n", This, time);
    return E_NOTIMPL;
}

unsafe extern "system" fn refclock_AdviseTime(iface: *mut IReferenceClock, basetime: REFERENCE_TIME, streamtime: REFERENCE_TIME, event: HEVENT, cookie: *mut DWORD_PTR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IReferenceClock(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn refclock_AdvisePeriodic(iface: *mut IReferenceClock, starttime: REFERENCE_TIME, period: REFERENCE_TIME, semaphore: HSEMAPHORE, cookie: *mut DWORD_PTR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IReferenceClock(iface);
    WINE_FIXME!("%p, %s, %s, %lu, %p\n", This, wine_dbgstr_longlong(starttime as ULONGLONG), wine_dbgstr_longlong(period as ULONGLONG), semaphore, cookie);
    return E_NOTIMPL;
}

unsafe extern "system" fn refclock_Unadvise(iface: *mut IReferenceClock, cookie: DWORD_PTR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IReferenceClock(iface);
    FIXME!("%p, %lu\n", This, cookie);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMProfile3(mut iface: *mut IWMProfile3) -> *mut WMReader {
    return (iface as *mut u8).sub(core::mem::offset_of!(WMReader, IWMProfile3_iface)) as *mut WMReader;
}

unsafe extern "system" fn profile3_QueryInterface(iface: *mut IWMProfile3, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn profile3_AddRef(iface: *mut IWMProfile3) -> ULONG {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn profile3_Release(iface: *mut IWMProfile3) -> ULONG {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn profile3_GetVersion(iface: *mut IWMProfile3, version: *mut WMT_VERSION) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetName(iface: *mut IWMProfile3, name: *mut WCHAR, length: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %p, %p\n", This, name, length);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_SetName(iface: *mut IWMProfile3, name: *const WCHAR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %s\n", This, debugstr_w(name));
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetDescription(
    mut iface: *mut IWMProfile3,
    mut description: *mut WCHAR,
    mut length: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %p, %p\n", This, description, length);
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_SetDescription(iface: *mut IWMProfile3, description: *const WCHAR) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    FIXME!("%p, %s\n", This, debugstr_w(description));
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetStreamCount(iface: *mut IWMProfile3, count: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    let _ = This;
    let _ = count;
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetStream(iface: *mut IWMProfile3, index: DWORD, config: *mut *mut IWMStreamConfig) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %d, %p\n", This, index, config);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetStreamByNumber(
    mut iface: *mut IWMProfile3,
    mut stream: WORD,
    mut config: *mut *mut IWMStreamConfig,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %d, %p\n", This, stream as ::core::ffi::c_int, config);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_RemoveStream(iface: *mut IWMProfile3, config: *mut IWMStreamConfig) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    FIXME!("%p, %p\n", This, config);
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_RemoveStreamByNumber(iface: *mut IWMProfile3, stream: WORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %d\n", This, stream as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_AddStream(iface: *mut IWMProfile3, config: *mut IWMStreamConfig) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_ReconfigStream(iface: *mut IWMProfile3, config: *mut IWMStreamConfig) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %p\n", This, config);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_CreateNewStream(iface: *mut IWMProfile3, type_: *const GUID, config: *mut *mut IWMStreamConfig) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %s, %p\n", This, debugstr_guid(type_ as *const GUID), config);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetMutualExclusionCount(iface: *mut IWMProfile3, count: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetMutualExclusion(iface: *mut IWMProfile3, index: DWORD, mutual: *mut *mut IWMMutualExclusion) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    FIXME!("%p, %d, %p\n", This, index, mutual);
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_RemoveMutualExclusion(iface: *mut IWMProfile3, mutual: *mut IWMMutualExclusion) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_AddMutualExclusion(
    iface: *mut IWMProfile3,
    mutual: *mut IWMMutualExclusion,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %p\n", This, mutual);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_CreateNewMutualExclusion(
    iface: *mut IWMProfile3,
    mutual: *mut *mut IWMMutualExclusion,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %p\n", This, mutual);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetProfileID(iface: *mut IWMProfile3, guid: *mut GUID) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    let _ = guid;
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_GetStorageFormat(iface: *mut IWMProfile3, storage: *mut WMT_STORAGE_FORMAT) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_SetStorageFormat(
    mut iface: *mut IWMProfile3,
    mut storage: WMT_STORAGE_FORMAT,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %d\n", This, storage as u32);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetBandwidthSharingCount(iface: *mut IWMProfile3, count: *mut DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetBandwidthSharing(iface: *mut IWMProfile3, index: DWORD, bandwidth: *mut *mut IWMBandwidthSharing) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    FIXME!("%p, %d, %p\n", This, index, bandwidth);
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_RemoveBandwidthSharing(iface: *mut IWMProfile3, bandwidth: *mut IWMBandwidthSharing) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_AddBandwidthSharing(
    mut iface: *mut IWMProfile3,
    mut bandwidth: *mut IWMBandwidthSharing,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    if (*(*addr_of!(__wine_dbch___default))).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME; // 0
        ros_dbg_log(
            (__dbcl as u32) as i32,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/win32/wmvcore/reader.c\0".as_ptr()
                as *const core::ffi::c_char,
            b"profile3_AddBandwidthSharing\0".as_ptr() as *const core::ffi::c_char,
            1886 as core::ffi::c_int,
            b"%p, %p\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            bandwidth,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_CreateNewBandwidthSharing(iface: *mut IWMProfile3, bandwidth: *mut *mut IWMBandwidthSharing) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    FIXME!("%p, %p\n", This, bandwidth);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetStreamPrioritization(iface: *mut IWMProfile3, stream: *mut *mut IWMStreamPrioritization) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    WINE_FIXME!("%p, %p\n", This, stream);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_SetStreamPrioritization(iface: *mut IWMProfile3, stream: *mut IWMStreamPrioritization) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn profile3_RemoveStreamPrioritization(iface: *mut IWMProfile3) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_CreateNewStreamPrioritization(iface: *mut IWMProfile3, stream: *mut *mut IWMStreamPrioritization) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMProfile3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn profile3_GetExpectedPacketCount(iface: *mut IWMProfile3, duration: QWORD, packets: *mut QWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMProfile3(iface);
    TRACE!("%p, %s, %p\n", This, wine_dbgstr_longlong(duration as ULONGLONG), packets);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMPacketSize2(iface: *mut IWMPacketSize2) -> *mut WMReader {
    return (iface as *mut u8).sub(core::mem::offset_of!(WMReader, IWMPacketSize2_iface)) as *mut WMReader;
}

unsafe extern "system" fn packetsize_QueryInterface(iface: *mut IWMPacketSize2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    return IWMReader_QueryInterface(core::ptr::addr_of_mut!((*This).IWMReader_iface), riid, ppv);
}

unsafe extern "system" fn packetsize_AddRef(iface: *mut IWMPacketSize2) -> ULONG {
    let This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    return IWMReader_AddRef(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}

unsafe extern "system" fn packetsize_Release(iface: *mut IWMPacketSize2) -> ULONG {
    let This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    return IWMReader_Release(core::ptr::addr_of_mut!((*This).IWMReader_iface));
}
unsafe extern "system" fn packetsize_GetMaxPacketSize(
    mut iface: *mut IWMPacketSize2,
    mut size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    WINE_FIXME!("%p, %p\n", This, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn packetsize_SetMaxPacketSize(iface: *mut IWMPacketSize2, size: DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    FIXME!("%p, %d\n", This, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn packetsize_GetMinPacketSize(iface: *mut IWMPacketSize2, size: *mut DWORD) -> HRESULT {
    let This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn packetsize_SetMinPacketSize(iface: *mut IWMPacketSize2, size: DWORD) -> HRESULT {
    let mut This: *mut WMReader = impl_from_IWMPacketSize2(iface);
    FIXME!("%p, %d\n", This, size);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateReader(
    reserved: *mut IUnknown,
    rights: DWORD,
    ret_reader: *mut *mut IWMReader,
) -> HRESULT {
    let mut reader: *mut WMReader = core::ptr::null_mut();

    reader = heap_alloc((core::mem::size_of::<WMReader>() as SIZE_T) as _) as *mut WMReader;
    if reader.is_null() {
        return E_OUTOFMEMORY;
    }

    (*reader).IWMReader_iface.lpVtbl = core::ptr::addr_of!(WMReaderVtbl);
    (*reader).IWMReaderAdvanced6_iface.lpVtbl = core::ptr::addr_of!(WMReaderAdvanced6Vtbl);
    (*reader).IWMReaderAccelerator_iface.lpVtbl = core::ptr::addr_of!(WMReaderAcceleratorVtbl);
    (*reader).IWMReaderNetworkConfig2_iface.lpVtbl = core::ptr::addr_of!(WMReaderNetworkConfig2Vtbl);
    (*reader).IWMReaderStreamClock_iface.lpVtbl = core::ptr::addr_of!(WMReaderStreamClockVtbl);
    (*reader).IWMReaderTypeNegotiation_iface.lpVtbl = core::ptr::addr_of!(WMReaderTypeNegotiationVtbl);
    (*reader).IWMReaderTimecode_iface.lpVtbl = core::ptr::addr_of!(WMReaderTimecodeVtbl);
    (*reader).IWMReaderPlaylistBurn_iface.lpVtbl = core::ptr::addr_of!(WMReaderPlaylistBurnVtbl);
    (*reader).IWMHeaderInfo3_iface.lpVtbl = core::ptr::addr_of!(WMHeaderInfo3Vtbl);
    (*reader).IWMLanguageList_iface.lpVtbl = core::ptr::addr_of!(WMLanguageListVtbl);
    (*reader).IReferenceClock_iface.lpVtbl = core::ptr::addr_of!(ReferenceClockVtbl);
    (*reader).IWMProfile3_iface.lpVtbl = core::ptr::addr_of!(WMProfile3Vtbl);
    (*reader).IWMPacketSize2_iface.lpVtbl = core::ptr::addr_of!(WMPacketSize2Vtbl);
    (*reader).ref_ = 1;

    *ret_reader = core::ptr::addr_of_mut!((*reader).IWMReader_iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateReaderPriv(ret_reader: *mut *mut IWMReader) -> HRESULT {
    return WMCreateReader(core::ptr::null_mut::<IUnknown>(), 0, ret_reader);
}

unsafe extern "C" fn impl_from_IWMSyncReader(mut iface: *mut IWMSyncReader) -> *mut WMSyncReader {
    return (iface as *mut u8).sub(core::mem::offset_of!(WMSyncReader, IWMSyncReader_iface)) as *mut WMSyncReader;
}

unsafe extern "system" fn WMSyncReader_QueryInterface(iface: *mut IWMSyncReader, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IWMSyncReader_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWMSyncReader)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IWMSyncReader_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn WMSyncReader_AddRef(iface: *mut IWMSyncReader) -> ULONG {
    let This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%d\n", This, ref_);

    return ref_ as ULONG;
}
unsafe extern "system" fn WMSyncReader_Release(mut iface: *mut IWMSyncReader) -> ULONG {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn WMSyncReader_Close(iface: *mut IWMSyncReader) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p): stub!\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetMaxOutputSampleSize(iface: *mut IWMSyncReader, output: DWORD, max: *mut DWORD) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%d %p): stub!\n", This, output, max);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_GetMaxStreamSampleSize(
    mut iface: *mut IWMSyncReader,
    mut stream: WORD,
    mut max: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%d %p): stub!\n", This, stream as ::core::ffi::c_int, max);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_GetNextSample(
    iface: *mut IWMSyncReader,
    stream: WORD,
    sample: *mut *mut INSSBuffer,
    sample_time: *mut QWORD,
    sample_duration: *mut QWORD,
    flags: *mut DWORD,
    output_num: *mut DWORD,
    stream_num: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!(
        "(%p)->(%d %p %p %p %p %p %p): stub!\n",
        This,
        stream as i32,
        sample,
        sample_time,
        sample_duration,
        flags,
        output_num,
        stream_num
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetOutputCount(iface: *mut IWMSyncReader, outputs: *mut DWORD) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%p): stub!\n", This, outputs);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetOutputFormat(iface: *mut IWMSyncReader, output_num: DWORD, format_num: DWORD, props: *mut *mut IWMOutputMediaProps) -> HRESULT {
    let This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%u %u %p): stub!\n", This, output_num, format_num, props);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetOutputFormatCount(iface: *mut IWMSyncReader, output_num: DWORD, formats: *mut DWORD) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%u %p): stub!\n", This, output_num, formats);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_GetOutputNumberForStream(iface: *mut IWMSyncReader, stream_num: WORD, output_num: *mut DWORD) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%u %p): stub!\n", This, stream_num as i32, output_num);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetOutputProps(iface: *mut IWMSyncReader, output_num: DWORD, output: *mut *mut IWMOutputMediaProps) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%u %p): stub!\n", This, output_num, output);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_GetOutputSetting(
    mut iface: *mut IWMSyncReader,
    mut output_num: DWORD,
    mut name: *const WCHAR,
    mut type_0: *mut WMT_ATTR_DATATYPE,
    mut value: *mut BYTE,
    mut length: *mut WORD,
) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%u %s %p %p %p): stub!\n", This, output_num, debugstr_w(name), type_0, value, length);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetReadStreamSamples(iface: *mut IWMSyncReader, stream_num: WORD, compressed: *mut BOOL) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%d %p): stub!\n", This, stream_num as i32, compressed);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_GetStreamNumberForOutput(iface: *mut IWMSyncReader, output: DWORD, stream_num: *mut WORD) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%u %p): stub!\n", This, output, stream_num);
    return S_OK;
}

unsafe extern "system" fn WMSyncReader_GetStreamSelected(iface: *mut IWMSyncReader, stream_num: WORD, selection: *mut WMT_STREAM_SELECTION) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%d %p): stub!\n", This, stream_num as i32, selection);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_Open(iface: *mut IWMSyncReader, filename: *const WCHAR) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%s): stub!\n", This, debugstr_w(filename));
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_OpenStream(
    mut iface: *mut IWMSyncReader,
    mut stream: *mut IStream,
) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%p): stub!\n", This, stream);
    return S_OK;
}

unsafe extern "system" fn WMSyncReader_SetOutputProps(iface: *mut IWMSyncReader, output_num: DWORD, output: *mut IWMOutputMediaProps) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    FIXME!("(%p)->(%u %p): stub!\n", This, output_num, output);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_SetOutputSetting(
    mut iface: *mut IWMSyncReader,
    mut output_num: DWORD,
    mut name: *const WCHAR,
    mut type_0: WMT_ATTR_DATATYPE,
    mut value: *const BYTE,
    mut length: WORD,
) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%d %s %d %p %d): stub!\n", This, output_num, debugstr_w(name), type_0 as ::core::ffi::c_uint, value, length as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_SetRange(iface: *mut IWMSyncReader, start: QWORD, duration: LONGLONG) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%s %s): stub!\n", This, wine_dbgstr_longlong(start as ULONGLONG), wine_dbgstr_longlong(duration as ULONGLONG));
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_SetRangeByFrame(iface: *mut IWMSyncReader, stream_num: WORD, frame_num: QWORD, frames: LONGLONG) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%d %s %s): stub!\n", This, stream_num as ::core::ffi::c_int, wine_dbgstr_longlong(frame_num as ULONGLONG), wine_dbgstr_longlong(frames as ULONGLONG));
    return E_NOTIMPL;
}

unsafe extern "system" fn WMSyncReader_SetReadStreamSamples(iface: *mut IWMSyncReader, stream_num: WORD, compressed: BOOL) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMSyncReader_SetStreamsSelected(
    iface: *mut IWMSyncReader,
    stream_count: WORD,
    stream_numbers: *mut WORD,
    selections: *mut WMT_STREAM_SELECTION,
) -> HRESULT {
    let mut This: *mut WMSyncReader = impl_from_IWMSyncReader(iface);
    WINE_FIXME!("(%p)->(%d %p %p): stub!\n", This, stream_count as ::core::ffi::c_int, stream_numbers, selections);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateSyncReader(pcert: *mut IUnknown, rights: DWORD, syncreader: *mut *mut IWMSyncReader) -> HRESULT {
    let mut sync: *mut WMSyncReader;

    sync = (heap_alloc(core::mem::size_of::<WMSyncReader>())).cast();

    if sync.is_null() {
        return E_OUTOFMEMORY;
    }

    (*sync).IWMSyncReader_iface.lpVtbl = core::ptr::addr_of!(WMSyncReaderVtbl);
    (*sync).ref_ = 1;

    *syncreader = core::ptr::addr_of_mut!((*sync).IWMSyncReader_iface) as *mut IWMSyncReader;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateSyncReaderPriv(syncreader: *mut *mut IWMSyncReader) -> HRESULT {
    return WMCreateSyncReader(core::ptr::null_mut::<IUnknown>(), 0, syncreader);
}

// COM vtable tables — generated from reader.c by vtbl_gen.py
/// reader.c:238 `static const IWMReaderVtbl WMReaderVtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderVtbl: IWMReaderVtbl = IWMReaderVtbl {
    QueryInterface: Some(WMReader_QueryInterface),
    AddRef: Some(WMReader_AddRef),
    Release: Some(WMReader_Release),
    Open: Some(WMReader_Open),
    Close: Some(WMReader_Close),
    GetOutputCount: Some(WMReader_GetOutputCount),
    GetOutputProps: Some(WMReader_GetOutputProps),
    SetOutputProps: Some(WMReader_SetOutputProps),
    GetOutputFormatCount: Some(WMReader_GetOutputFormatCount),
    GetOutputFormat: Some(WMReader_GetOutputFormat),
    Start: Some(WMReader_Start),
    Stop: Some(WMReader_Stop),
    Pause: Some(WMReader_Pause),
    Resume: Some(WMReader_Resume),
};

/// reader.c:628 `static const IWMReaderAdvanced6Vtbl WMReaderAdvanced6Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderAdvanced6Vtbl: IWMReaderAdvanced6Vtbl = IWMReaderAdvanced6Vtbl {
    QueryInterface: Some(WMReaderAdvanced_QueryInterface),
    AddRef: Some(WMReaderAdvanced_AddRef),
    Release: Some(WMReaderAdvanced_Release),
    SetUserProvidedClock: Some(WMReaderAdvanced_SetUserProvidedClock),
    GetUserProvidedClock: Some(WMReaderAdvanced_GetUserProvidedClock),
    DeliverTime: Some(WMReaderAdvanced_DeliverTime),
    SetManualStreamSelection: Some(WMReaderAdvanced_SetManualStreamSelection),
    GetManualStreamSelection: Some(WMReaderAdvanced_GetManualStreamSelection),
    SetStreamsSelected: Some(WMReaderAdvanced_SetStreamsSelected),
    GetStreamSelected: Some(WMReaderAdvanced_GetStreamSelected),
    SetReceiveSelectionCallbacks: Some(WMReaderAdvanced_SetReceiveSelectionCallbacks),
    GetReceiveSelectionCallbacks: Some(WMReaderAdvanced_GetReceiveSelectionCallbacks),
    SetReceiveStreamSamples: Some(WMReaderAdvanced_SetReceiveStreamSamples),
    GetReceiveStreamSamples: Some(WMReaderAdvanced_GetReceiveStreamSamples),
    SetAllocateForOutput: Some(WMReaderAdvanced_SetAllocateForOutput),
    GetAllocateForOutput: Some(WMReaderAdvanced_GetAllocateForOutput),
    SetAllocateForStream: Some(WMReaderAdvanced_SetAllocateForStream),
    GetAllocateForStream: Some(WMReaderAdvanced_GetAllocateForStream),
    GetStatistics: Some(WMReaderAdvanced_GetStatistics),
    SetClientInfo: Some(WMReaderAdvanced_SetClientInfo),
    GetMaxOutputSampleSize: Some(WMReaderAdvanced_GetMaxOutputSampleSize),
    GetMaxStreamSampleSize: Some(WMReaderAdvanced_GetMaxStreamSampleSize),
    NotifyLateDelivery: Some(WMReaderAdvanced_NotifyLateDelivery),
    SetPlayMode: Some(WMReaderAdvanced2_SetPlayMode),
    GetPlayMode: Some(WMReaderAdvanced2_GetPlayMode),
    GetBufferProgress: Some(WMReaderAdvanced2_GetBufferProgress),
    GetDownloadProgress: Some(WMReaderAdvanced2_GetDownloadProgress),
    GetSaveAsProgress: Some(WMReaderAdvanced2_GetSaveAsProgress),
    SaveFileAs: Some(WMReaderAdvanced2_SaveFileAs),
    GetProtocolName: Some(WMReaderAdvanced2_GetProtocolName),
    StartAtMarker: Some(WMReaderAdvanced2_StartAtMarker),
    GetOutputSetting: Some(WMReaderAdvanced2_GetOutputSetting),
    SetOutputSetting: Some(WMReaderAdvanced2_SetOutputSetting),
    Preroll: Some(WMReaderAdvanced2_Preroll),
    SetLogClientID: Some(WMReaderAdvanced2_SetLogClientID),
    GetLogClientID: Some(WMReaderAdvanced2_GetLogClientID),
    StopBuffering: Some(WMReaderAdvanced2_StopBuffering),
    OpenStream: Some(WMReaderAdvanced2_OpenStream),
    StopNetStreaming: Some(WMReaderAdvanced3_StopNetStreaming),
    StartAtPosition: Some(WMReaderAdvanced3_StartAtPosition),
    GetLanguageCount: Some(WMReaderAdvanced4_GetLanguageCount),
    GetLanguage: Some(WMReaderAdvanced4_GetLanguage),
    GetMaxSpeedFactor: Some(WMReaderAdvanced4_GetMaxSpeedFactor),
    IsUsingFastCache: Some(WMReaderAdvanced4_IsUsingFastCache),
    AddLogParam: Some(WMReaderAdvanced4_AddLogParam),
    SendLogParams: Some(WMReaderAdvanced4_SendLogParams),
    CanSaveFileAs: Some(WMReaderAdvanced4_CanSaveFileAs),
    CancelSaveFileAs: Some(WMReaderAdvanced4_CancelSaveFileAs),
    GetURL: Some(WMReaderAdvanced4_GetURL),
    SetPlayerHook: Some(WMReaderAdvanced5_SetPlayerHook),
    SetProtectStreamSamples: Some(WMReaderAdvanced6_SetProtextStreamSamples),
};

/// reader.c:723 `static const IWMReaderAcceleratorVtbl WMReaderAcceleratorVtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderAcceleratorVtbl: IWMReaderAcceleratorVtbl = IWMReaderAcceleratorVtbl {
    QueryInterface: Some(reader_accl_QueryInterface),
    AddRef: Some(reader_accl_AddRef),
    Release: Some(reader_accl_Release),
    GetCodecInterface: Some(reader_accl_GetCodecInterface),
    Notify: Some(reader_accl_Notify),
};

/// reader.c:1094 `static const IWMReaderNetworkConfig2Vtbl WMReaderNetworkConfig2Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderNetworkConfig2Vtbl: IWMReaderNetworkConfig2Vtbl = IWMReaderNetworkConfig2Vtbl {
    QueryInterface: Some(networkconfig_QueryInterface),
    AddRef: Some(networkconfig_AddRef),
    Release: Some(networkconfig_Release),
    GetBufferingTime: Some(networkconfig_GetBufferingTime),
    SetBufferingTime: Some(networkconfig_SetBufferingTime),
    GetUDPPortRanges: Some(networkconfig_GetUDPPortRanges),
    SetUDPPortRanges: Some(networkconfig_SetUDPPortRanges),
    GetProxySettings: Some(networkconfig_GetProxySettings),
    SetProxySettings: Some(networkconfig_SetProxySettings),
    GetProxyHostName: Some(networkconfig_GetProxyHostName),
    SetProxyHostName: Some(networkconfig_SetProxyHostName),
    GetProxyPort: Some(networkconfig_GetProxyPort),
    SetProxyPort: Some(networkconfig_SetProxyPort),
    GetProxyExceptionList: Some(networkconfig_GetProxyExceptionList),
    SetProxyExceptionList: Some(networkconfig_SetProxyExceptionList),
    GetProxyBypassForLocal: Some(networkconfig_GetProxyBypassForLocal),
    SetProxyBypassForLocal: Some(networkconfig_SetProxyBypassForLocal),
    GetForceRerunAutoProxyDetection: Some(networkconfig_GetForceRerunAutoProxyDetection),
    SetForceRerunAutoProxyDetection: Some(networkconfig_SetForceRerunAutoProxyDetection),
    GetEnableMulticast: Some(networkconfig_GetEnableMulticast),
    SetEnableMulticast: Some(networkconfig_SetEnableMulticast),
    GetEnableHTTP: Some(networkconfig_GetEnableHTTP),
    SetEnableHTTP: Some(networkconfig_SetEnableHTTP),
    GetEnableUDP: Some(networkconfig_GetEnableUDP),
    SetEnableUDP: Some(networkconfig_SetEnableUDP),
    GetEnableTCP: Some(networkconfig_GetEnableTCP),
    SetEnableTCP: Some(networkconfig_SetEnableTCP),
    ResetProtocolRollover: Some(networkconfig_ResetProtocolRollover),
    GetConnectionBandwidth: Some(networkconfig_GetConnectionBandwidth),
    SetConnectionBandwidth: Some(networkconfig_SetConnectionBandwidth),
    GetNumProtocolsSupported: Some(networkconfig_GetNumProtocolsSupported),
    GetSupportedProtocolName: Some(networkconfig_GetSupportedProtocolName),
    AddLoggingUrl: Some(networkconfig_AddLoggingUrl),
    GetLoggingUrl: Some(networkconfig_GetLoggingUrl),
    GetLoggingUrlCount: Some(networkconfig_GetLoggingUrlCount),
    ResetLoggingUrlList: Some(networkconfig_ResetLoggingUrlList),
    GetEnableContentCaching: Some(networkconfig_GetEnableContentCaching),
    SetEnableContentCaching: Some(networkconfig_SetEnableContentCaching),
    GetEnableFastCache: Some(networkconfig_GetEnableFastCache),
    SetEnableFastCache: Some(networkconfig_SetEnableFastCache),
    GetAcceleratedStreamingDuration: Some(networkconfig_GetAcceleratedStreamingDuration),
    SetAcceleratedStreamingDuration: Some(networkconfig_SetAcceleratedStreamingDuration),
    GetAutoReconnectLimit: Some(networkconfig_GetAutoReconnectLimit),
    SetAutoReconnectLimit: Some(networkconfig_SetAutoReconnectLimit),
    GetEnableResends: Some(networkconfig_GetEnableResends),
    SetEnableResends: Some(networkconfig_SetEnableResends),
    GetEnableThinning: Some(networkconfig_GetEnableThinning),
    SetEnableThinning: Some(networkconfig_SetEnableThinning),
    GetMaxNetPacketSize: Some(networkconfig_GetMaxNetPacketSize),
};

/// reader.c:1191 `static const IWMReaderStreamClockVtbl WMReaderStreamClockVtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderStreamClockVtbl: IWMReaderStreamClockVtbl = IWMReaderStreamClockVtbl {
    QueryInterface: Some(readclock_QueryInterface),
    AddRef: Some(readclock_AddRef),
    Release: Some(readclock_Release),
    GetTime: Some(readclock_GetTime),
    SetTimer: Some(readclock_SetTimer),
    KillTimer: Some(readclock_KillTimer),
};

/// reader.c:1231 `static const IWMReaderTypeNegotiationVtbl WMReaderTypeNegotiationVtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderTypeNegotiationVtbl: IWMReaderTypeNegotiationVtbl = IWMReaderTypeNegotiationVtbl {
    QueryInterface: Some(negotiation_QueryInterface),
    AddRef: Some(negotiation_AddRef),
    Release: Some(negotiation_Release),
    TryOutputProps: Some(negotiation_TryOutputProps),
};

/// reader.c:1277 `static const IWMReaderTimecodeVtbl WMReaderTimecodeVtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderTimecodeVtbl: IWMReaderTimecodeVtbl = IWMReaderTimecodeVtbl {
    QueryInterface: Some(timecode_QueryInterface),
    AddRef: Some(timecode_AddRef),
    Release: Some(timecode_Release),
    GetTimecodeRangeCount: Some(timecode_GetTimecodeRangeCount),
    GetTimecodeRangeBounds: Some(timecode_GetTimecodeRangeBounds),
};

/// reader.c:1339 `static const IWMReaderPlaylistBurnVtbl WMReaderPlaylistBurnVtbl`  (slot order: rust:types_amd64.rs)
pub static WMReaderPlaylistBurnVtbl: IWMReaderPlaylistBurnVtbl = IWMReaderPlaylistBurnVtbl {
    QueryInterface: Some(playlist_QueryInterface),
    AddRef: Some(playlist_AddRef),
    Release: Some(playlist_Release),
    InitPlaylistBurn: Some(playlist_InitPlaylistBurn),
    GetInitResults: Some(playlist_GetInitResults),
    Cancel: Some(playlist_Cancel),
    EndPlaylistBurn: Some(playlist_EndPlaylistBurn),
};

/// reader.c:1541 `static const IWMHeaderInfo3Vtbl WMHeaderInfo3Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMHeaderInfo3Vtbl: IWMHeaderInfo3Vtbl = IWMHeaderInfo3Vtbl {
    QueryInterface: Some(headerinfo_QueryInterface),
    AddRef: Some(headerinfo_AddRef),
    Release: Some(headerinfo_Release),
    GetAttributeCount: Some(headerinfo_GetAttributeCount),
    GetAttributeByIndex: Some(headerinfo_GetAttributeByIndex),
    GetAttributeByName: Some(headerinfo_GetAttributeByName),
    SetAttribute: Some(headerinfo_SetAttribute),
    GetMarkerCount: Some(headerinfo_GetMarkerCount),
    GetMarker: Some(headerinfo_GetMarker),
    AddMarker: Some(headerinfo_AddMarker),
    RemoveMarker: Some(headerinfo_RemoveMarker),
    GetScriptCount: Some(headerinfo_GetScriptCount),
    GetScript: Some(headerinfo_GetScript),
    AddScript: Some(headerinfo_AddScript),
    RemoveScript: Some(headerinfo_RemoveScript),
    GetCodecInfoCount: Some(headerinfo_GetCodecInfoCount),
    GetCodecInfo: Some(headerinfo_GetCodecInfo),
    GetAttributeCountEx: Some(headerinfo_GetAttributeCountEx),
    GetAttributeIndices: Some(headerinfo_GetAttributeIndices),
    GetAttributeByIndexEx: Some(headerinfo_GetAttributeByIndexEx),
    ModifyAttribute: Some(headerinfo_ModifyAttribute),
    AddAttribute: Some(headerinfo_AddAttribute),
    DeleteAttribute: Some(headerinfo_DeleteAttribute),
    AddCodecInfo: Some(headerinfo_AddCodecInfo),
};

/// reader.c:1616 `static const IWMLanguageListVtbl WMLanguageListVtbl`  (slot order: rust:types_amd64.rs)
pub static WMLanguageListVtbl: IWMLanguageListVtbl = IWMLanguageListVtbl {
    QueryInterface: Some(langlist_QueryInterface),
    AddRef: Some(langlist_AddRef),
    Release: Some(langlist_Release),
    GetLanguageCount: Some(langlist_GetLanguageCount),
    GetLanguageDetails: Some(langlist_GetLanguageDetails),
    AddLanguageByRFC1766String: Some(langlist_AddLanguageByRFC1766String),
};

/// reader.c:1681 `static const IReferenceClockVtbl ReferenceClockVtbl`  (slot order: rust:types_amd64.rs)
pub static ReferenceClockVtbl: IReferenceClockVtbl = IReferenceClockVtbl {
    QueryInterface: Some(refclock_QueryInterface),
    AddRef: Some(refclock_AddRef),
    Release: Some(refclock_Release),
    GetTime: Some(refclock_GetTime),
    AdviseTime: Some(refclock_AdviseTime),
    AdvisePeriodic: Some(refclock_AdvisePeriodic),
    Unadvise: Some(refclock_Unadvise),
};

/// reader.c:1932 `static const IWMProfile3Vtbl WMProfile3Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMProfile3Vtbl: IWMProfile3Vtbl = IWMProfile3Vtbl {
    QueryInterface: Some(profile3_QueryInterface),
    AddRef: Some(profile3_AddRef),
    Release: Some(profile3_Release),
    GetVersion: Some(profile3_GetVersion),
    GetName: Some(profile3_GetName),
    SetName: Some(profile3_SetName),
    GetDescription: Some(profile3_GetDescription),
    SetDescription: Some(profile3_SetDescription),
    GetStreamCount: Some(profile3_GetStreamCount),
    GetStream: Some(profile3_GetStream),
    GetStreamByNumber: Some(profile3_GetStreamByNumber),
    RemoveStream: Some(profile3_RemoveStream),
    RemoveStreamByNumber: Some(profile3_RemoveStreamByNumber),
    AddStream: Some(profile3_AddStream),
    ReconfigStream: Some(profile3_ReconfigStream),
    CreateNewStream: Some(profile3_CreateNewStream),
    GetMutualExclusionCount: Some(profile3_GetMutualExclusionCount),
    GetMutualExclusion: Some(profile3_GetMutualExclusion),
    RemoveMutualExclusion: Some(profile3_RemoveMutualExclusion),
    AddMutualExclusion: Some(profile3_AddMutualExclusion),
    CreateNewMutualExclusion: Some(profile3_CreateNewMutualExclusion),
    GetProfileID: Some(profile3_GetProfileID),
    GetStorageFormat: Some(profile3_GetStorageFormat),
    SetStorageFormat: Some(profile3_SetStorageFormat),
    GetBandwidthSharingCount: Some(profile3_GetBandwidthSharingCount),
    GetBandwidthSharing: Some(profile3_GetBandwidthSharing),
    RemoveBandwidthSharing: Some(profile3_RemoveBandwidthSharing),
    AddBandwidthSharing: Some(profile3_AddBandwidthSharing),
    CreateNewBandwidthSharing: Some(profile3_CreateNewBandwidthSharing),
    GetStreamPrioritization: Some(profile3_GetStreamPrioritization),
    SetStreamPrioritization: Some(profile3_SetStreamPrioritization),
    RemoveStreamPrioritization: Some(profile3_RemoveStreamPrioritization),
    CreateNewStreamPrioritization: Some(profile3_CreateNewStreamPrioritization),
    GetExpectedPacketCount: Some(profile3_GetExpectedPacketCount),
};

/// reader.c:2021 `static const IWMPacketSize2Vtbl WMPacketSize2Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMPacketSize2Vtbl: IWMPacketSize2Vtbl = IWMPacketSize2Vtbl {
    QueryInterface: Some(packetsize_QueryInterface),
    AddRef: Some(packetsize_AddRef),
    Release: Some(packetsize_Release),
    GetMaxPacketSize: Some(packetsize_GetMaxPacketSize),
    SetMaxPacketSize: Some(packetsize_SetMaxPacketSize),
    GetMinPacketSize: Some(packetsize_GetMinPacketSize),
    SetMinPacketSize: Some(packetsize_SetMinPacketSize),
};

/// reader.c:2273 `static const IWMSyncReaderVtbl WMSyncReaderVtbl`  (slot order: rust:types_amd64.rs)
pub static WMSyncReaderVtbl: IWMSyncReaderVtbl = IWMSyncReaderVtbl {
    QueryInterface: Some(WMSyncReader_QueryInterface),
    AddRef: Some(WMSyncReader_AddRef),
    Release: Some(WMSyncReader_Release),
    Open: Some(WMSyncReader_Open),
    Close: Some(WMSyncReader_Close),
    SetRange: Some(WMSyncReader_SetRange),
    SetRangeByFrame: Some(WMSyncReader_SetRangeByFrame),
    GetNextSample: Some(WMSyncReader_GetNextSample),
    SetStreamsSelected: Some(WMSyncReader_SetStreamsSelected),
    GetStreamSelected: Some(WMSyncReader_GetStreamSelected),
    SetReadStreamSamples: Some(WMSyncReader_SetReadStreamSamples),
    GetReadStreamSamples: Some(WMSyncReader_GetReadStreamSamples),
    GetOutputSetting: Some(WMSyncReader_GetOutputSetting),
    SetOutputSetting: Some(WMSyncReader_SetOutputSetting),
    GetOutputCount: Some(WMSyncReader_GetOutputCount),
    GetOutputProps: Some(WMSyncReader_GetOutputProps),
    SetOutputProps: Some(WMSyncReader_SetOutputProps),
    GetOutputFormatCount: Some(WMSyncReader_GetOutputFormatCount),
    GetOutputFormat: Some(WMSyncReader_GetOutputFormat),
    GetOutputNumberForStream: Some(WMSyncReader_GetOutputNumberForStream),
    GetStreamNumberForOutput: Some(WMSyncReader_GetStreamNumberForOutput),
    GetMaxOutputSampleSize: Some(WMSyncReader_GetMaxOutputSampleSize),
    GetMaxStreamSampleSize: Some(WMSyncReader_GetMaxStreamSampleSize),
    OpenStream: Some(WMSyncReader_OpenStream),
};
