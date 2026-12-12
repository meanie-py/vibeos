use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    static mut __wine_dbch___default: __wine_debug_channel;
    fn ros_dbg_log( cls: ::core::ffi::c_int, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wmvcore); // debug channel declaration, no Rust equivalent emitted

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMWriter {
    pub IWMWriter_iface: IWMWriter,
    pub IWMWriterAdvanced3_iface: IWMWriterAdvanced3,
    pub ref_: LONG,
}
pub type PWMWriter = *mut WMWriter;

unsafe extern "C" fn impl_from_IWMWriter(iface: *mut IWMWriter) -> *mut WMWriter {
    return CONTAINING_RECORD!(iface, WMWriter, IWMWriter_iface);
}
unsafe extern "system" fn WMWriter_QueryInterface(iface: *mut IWMWriter, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = &raw mut (*This).IWMWriter_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWMWriter, riid) != false {
        WINE_TRACE!("(%p)->(IID_IWMWriter %p)\n", This, ppv);
        *ppv = &raw mut (*This).IWMWriter_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWMWriterAdvanced, riid) != false {
        WINE_TRACE!("(%p)->(IID_IWMWriterAdvanced %p)\n", This, ppv);
        *ppv = &raw mut (*This).IWMWriterAdvanced3_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWMWriterAdvanced2, riid) != false {
        WINE_TRACE!("(%p)->(IID_IWMWriterAdvanced2 %p)\n", This, ppv);
        *ppv = &raw mut (*This).IWMWriterAdvanced3_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWMWriterAdvanced3, riid) != false {
        WINE_TRACE!("(%p)->(IID_IWMWriterAdvanced3 %p)\n", This, ppv);
        *ppv = &raw mut (*This).IWMWriterAdvanced3_iface as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("Unsupported iface %s\n", debugstr_guid(riid as *const _GUID));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn WMWriter_AddRef(iface: *mut IWMWriter) -> ULONG {
    let This: *mut WMWriter = impl_from_IWMWriter(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if (*core::ptr::addr_of!(__wine_dbch___default)).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (3 as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: ::core::ffi::c_int = 3 as ::core::ffi::c_int; // __WINE_DBCL_TRACE
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/wmvcore/writer.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"WMWriter_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            72 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn WMWriter_Release(iface: *mut IWMWriter) -> ULONG {
    let This: *mut WMWriter = impl_from_IWMWriter(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn WMWriter_SetProfileByID(
    mut iface: *mut IWMWriter,
    guidProfile: *const GUID,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_guid(guidProfile as *const _GUID));
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_SetProfile(iface: *mut IWMWriter, profile: *mut IWMProfile) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, profile);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_SetOutputFilename(mut iface: *mut IWMWriter, mut filename: *const WCHAR) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(filename));
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_GetInputCount(iface: *mut IWMWriter, pcInputs: *mut DWORD) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_GetInputProps(iface: *mut IWMWriter, dwInputNum: DWORD, input: *mut *mut IWMInputMediaProps) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    FIXME!("(%p)->(%d %p)\n", This, dwInputNum, input);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_SetInputProps(iface: *mut IWMWriter, dwInputNum: DWORD, input: *mut IWMInputMediaProps) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_GetInputFormatCount(iface: *mut IWMWriter, dwInputNumber: DWORD, pcFormat: *mut DWORD) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, dwInputNumber, pcFormat);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMWriter_GetInputFormat(
    mut iface: *mut IWMWriter,
    mut dwInputNumber: DWORD,
    mut dwFormatNumber: DWORD,
    mut props: *mut *mut IWMInputMediaProps,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    WINE_FIXME!("(%p)->(%d %d %p)\n", This, dwInputNumber, dwFormatNumber, props);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_BeginWriting(mut iface: *mut IWMWriter) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_EndWriting(iface: *mut IWMWriter) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_AllocateSample(iface: *mut IWMWriter, size: DWORD, sample: *mut *mut INSSBuffer) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    FIXME!("(%p)->(%d %p)\n", This, size, sample);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_WriteSample(iface: *mut IWMWriter, dwInputNum: DWORD, cnsSampleTime: QWORD, flags: DWORD, sample: *mut INSSBuffer) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriter_Flush(iface: *mut IWMWriter) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriter(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMWriterAdvanced3(mut iface: *mut IWMWriterAdvanced3) -> *mut WMWriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(WMWriter, IWMWriterAdvanced3_iface))
        as *mut WMWriter;
}

unsafe extern "system" fn WMWriterAdvanced_QueryInterface(iface: *mut IWMWriterAdvanced3, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    return IWMWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IWMWriter_iface), riid, ppv);
}

unsafe extern "system" fn WMWriterAdvanced_AddRef(iface: *mut IWMWriterAdvanced3) -> ULONG {
    let This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    return IWMWriter_AddRef(core::ptr::addr_of_mut!((*This).IWMWriter_iface));
}

unsafe extern "system" fn WMWriterAdvanced_Release(iface: *mut IWMWriterAdvanced3) -> ULONG {
    let This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    return IWMWriter_Release(core::ptr::addr_of_mut!((*This).IWMWriter_iface));
}

unsafe extern "system" fn WMWriterAdvanced_GetSinkCount(
    mut iface: *mut IWMWriterAdvanced3,
    mut sinks: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, sinks);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_GetSink(iface: *mut IWMWriterAdvanced3, sink_num: DWORD, sink: *mut *mut IWMWriterSink) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    let _ = (This, sink_num, sink);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMWriterAdvanced_AddSink(
    iface: *mut IWMWriterAdvanced3,
    sink: *mut IWMWriterSink,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, sink);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_RemoveSink(iface: *mut IWMWriterAdvanced3, sink: *mut IWMWriterSink) -> HRESULT {
    let This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMWriterAdvanced_WriteStreamSample(
    mut iface: *mut IWMWriterAdvanced3,
    mut stream_num: WORD,
    mut sample_time: QWORD,
    mut sample_send_time: DWORD,
    mut sample_duration: QWORD,
    mut flags: DWORD,
    mut sample: *mut INSSBuffer,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%u %s %u %s %x %p)\n", This, stream_num as ::core::ffi::c_int, wine_dbgstr_longlong(sample_time as ULONGLONG), sample_send_time, wine_dbgstr_longlong(sample_duration as ULONGLONG), flags, sample);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_SetLiveSource(iface: *mut IWMWriterAdvanced3, is_live_source: BOOL) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    FIXME!("(%p)->(%x)\n", This, is_live_source);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_IsRealTime(
    mut iface: *mut IWMWriterAdvanced3,
    mut real_time: *mut BOOL,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, real_time);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_GetWriterTime(
    iface: *mut IWMWriterAdvanced3,
    current_time: *mut QWORD,
) -> HRESULT {
    let This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    FIXME!("(%p)->(%p)\n", This, current_time);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_GetStatistics(
    mut iface: *mut IWMWriterAdvanced3,
    mut stream_num: WORD,
    mut stats: *mut WM_WRITER_STATISTICS,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%u %p)\n", This, stream_num as ::core::ffi::c_int, stats);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced_SetSyncTolerance(iface: *mut IWMWriterAdvanced3, window: DWORD) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%u)\n", This, window);
    return E_NOTIMPL;
}
unsafe extern "system" fn WMWriterAdvanced_GetSyncTolerance(
    mut iface: *mut IWMWriterAdvanced3,
    mut window: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, window);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced2_GetInputSetting(iface: *mut IWMWriterAdvanced3, input_num: DWORD, name: *const WCHAR, time: *mut WMT_ATTR_DATATYPE, value: *mut BYTE, length: *mut WORD) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    FIXME!("(%p)->(%u %s %p %p %p)\n", This, input_num, debugstr_w(name), time, value, length);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced2_SetInputSetting(
    iface: *mut IWMWriterAdvanced3,
    input_num: DWORD,
    name: *const WCHAR,
    type_0: WMT_ATTR_DATATYPE,
    value: *const BYTE,
    length: WORD,
) -> HRESULT {
    let This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    WINE_FIXME!("(%p)->(%u %s %d %p %u)\n", This, input_num, debugstr_w(name), type_0 as u32, value, length as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced3_GetStatisticsEx(iface: *mut IWMWriterAdvanced3, stream_num: WORD, stats: *mut WM_WRITER_STATISTICS_EX) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    FIXME!("(%p)->(%u %p)\n", This, stream_num as i32, stats);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMWriterAdvanced3_SetNonBlocking(iface: *mut IWMWriterAdvanced3) -> HRESULT {
    let mut This: *mut WMWriter = impl_from_IWMWriterAdvanced3(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateWriter(
    mut reserved: *mut IUnknown,
    mut writer: *mut *mut IWMWriter,
) -> HRESULT {
    let mut ret: *mut WMWriter = core::ptr::null_mut::<WMWriter>();
    WINE_TRACE!("(%p %p)\n", reserved, writer);
    ret = heap_alloc((core::mem::size_of::<WMWriter>() as SIZE_T) as _) as *mut WMWriter;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IWMWriter_iface.lpVtbl = core::ptr::addr_of!(WMWriterVtbl);
    (*ret).IWMWriterAdvanced3_iface.lpVtbl = core::ptr::addr_of!(WMWriterAdvanced3Vtbl);
    (*ret).ref_ = 1;
    *writer = core::ptr::addr_of_mut!((*ret).IWMWriter_iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateWriterPriv(writer: *mut *mut IWMWriter) -> HRESULT {
    WMCreateWriter(core::ptr::null_mut(), writer)
}

// COM vtable tables — generated from writer.c by vtbl_gen.py
/// writer.c:183 `static const IWMWriterVtbl WMWriterVtbl`  (slot order: rust:types_amd64.rs)
pub static WMWriterVtbl: IWMWriterVtbl = IWMWriterVtbl {
    QueryInterface: Some(WMWriter_QueryInterface),
    AddRef: Some(WMWriter_AddRef),
    Release: Some(WMWriter_Release),
    SetProfileByID: Some(WMWriter_SetProfileByID),
    SetProfile: Some(WMWriter_SetProfile),
    SetOutputFilename: Some(WMWriter_SetOutputFilename),
    GetInputCount: Some(WMWriter_GetInputCount),
    GetInputProps: Some(WMWriter_GetInputProps),
    SetInputProps: Some(WMWriter_SetInputProps),
    GetInputFormatCount: Some(WMWriter_GetInputFormatCount),
    GetInputFormat: Some(WMWriter_GetInputFormat),
    BeginWriting: Some(WMWriter_BeginWriting),
    EndWriting: Some(WMWriter_EndWriting),
    AllocateSample: Some(WMWriter_AllocateSample),
    WriteSample: Some(WMWriter_WriteSample),
    Flush: Some(WMWriter_Flush),
};

/// writer.c:335 `static const IWMWriterAdvanced3Vtbl WMWriterAdvanced3Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMWriterAdvanced3Vtbl: IWMWriterAdvanced3Vtbl = IWMWriterAdvanced3Vtbl {
    QueryInterface: Some(WMWriterAdvanced_QueryInterface),
    AddRef: Some(WMWriterAdvanced_AddRef),
    Release: Some(WMWriterAdvanced_Release),
    GetSinkCount: Some(WMWriterAdvanced_GetSinkCount),
    GetSink: Some(WMWriterAdvanced_GetSink),
    AddSink: Some(WMWriterAdvanced_AddSink),
    RemoveSink: Some(WMWriterAdvanced_RemoveSink),
    WriteStreamSample: Some(WMWriterAdvanced_WriteStreamSample),
    SetLiveSource: Some(WMWriterAdvanced_SetLiveSource),
    IsRealTime: Some(WMWriterAdvanced_IsRealTime),
    GetWriterTime: Some(WMWriterAdvanced_GetWriterTime),
    GetStatistics: Some(WMWriterAdvanced_GetStatistics),
    SetSyncTolerance: Some(WMWriterAdvanced_SetSyncTolerance),
    GetSyncTolerance: Some(WMWriterAdvanced_GetSyncTolerance),
    GetInputSetting: Some(WMWriterAdvanced2_GetInputSetting),
    SetInputSetting: Some(WMWriterAdvanced2_SetInputSetting),
    GetStatisticsEx: Some(WMWriterAdvanced3_GetStatisticsEx),
    SetNonBlocking: Some(WMWriterAdvanced3_SetNonBlocking),
};
