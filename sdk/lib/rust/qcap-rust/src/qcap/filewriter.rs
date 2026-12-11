// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_F48FD6E21C72: [u16; 3] = [0x0069u16, 0x006E, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut sink_ops: strmbase_sink_ops = unsafe {
    strmbase_sink_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(file_writer_sink_query_accept),
            pin_get_media_type: None,
            pin_query_interface: Some(file_writer_sink_query_interface),
        },
        pfnReceive: Some(
            file_writer_sink_receive,
        ),
        sink_connect: None,
        sink_disconnect: None,
        sink_eos: Some(file_writer_sink_eos),
        sink_begin_flush: None,
        sink_end_flush: None,
        sink_new_segment: None,
    }
};

static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            file_writer_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            file_writer_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(file_writer_query_interface),
        filter_init_stream: Some(file_writer_init_stream),
        filter_start_stream: Some(file_writer_start_stream),
        filter_stop_stream: None,
        filter_cleanup_stream: Some(file_writer_cleanup_stream),
        filter_wait_state: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug-channel registration macro, handled by the crate's DPRINT/ERR/WARN macros.

#[repr(C)]
pub struct file_writer {
    pub filter: strmbase_filter,
    pub IAMFilterMiscFlags_iface: IAMFilterMiscFlags,
    pub IFileSinkFilter_iface: IFileSinkFilter,
    pub sink: strmbase_sink,
    pub filename: *mut WCHAR,
    pub file: HANDLE,
    pub eos: BOOL,
}

pub type Pfile_writer = *mut file_writer;

unsafe extern "C" fn impl_from_strmbase_pin(iface: *mut strmbase_pin) -> *mut file_writer {
    return (iface as *mut u8).sub(core::mem::offset_of!(file_writer, sink.pin)) as *mut file_writer;
}

unsafe extern "C" fn file_writer_sink_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*filter).sink.IMemInputPin_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn file_writer_sink_query_accept(iface: *mut strmbase_pin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_pin(iface);

    if !(*filter).filename.is_null() && IsEqualGUID!(core::ptr::addr_of!((*mt).majortype), core::ptr::addr_of!(MEDIATYPE_Stream)) == false {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "system" fn file_writer_sink_receive(iface: *mut strmbase_sink, sample: *mut IMediaSample) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    let mut start: REFERENCE_TIME = 0;
    let mut stop: REFERENCE_TIME = 0;
    let mut offset: LARGE_INTEGER = core::mem::zeroed();
    let mut size: DWORD = 0;
    let mut ret_size: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut data: *mut BYTE = core::ptr::null_mut();

    hr = IMediaSample_GetTime(sample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop));
    if hr != S_OK {
        ERR!("Failed to get sample time, hr %#lx.\n", hr);
    }
    size = (stop - start) as DWORD;

    hr = IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data));
    if hr != S_OK {
        ERR!("Failed to get sample pointer, hr %#lx.\n", hr);
    }

    offset.QuadPart = start as LONGLONG;
    if SetFilePointerEx(
        (*filter).file,
        offset,
        core::ptr::null_mut::<LARGE_INTEGER>(),
        FILE_BEGIN as DWORD,
    ) == 0
        || WriteFile(
            (*filter).file,
            data as LPCVOID,
            size,
            core::ptr::addr_of_mut!(ret_size),
            core::ptr::null_mut::<OVERLAPPED>(),
        ) == 0
    {
        ERR!("Failed to write file, error %lu.\n", GetLastError());
        return HRESULT_FROM_WIN32!(hr as u32) as HRESULT;
    }

    if ret_size != size {
        ERR!("Short write, %lu/%lu.\n", ret_size, size);
    }

    return S_OK;
}

unsafe extern "C" fn deliver_ec_complete(filter: *mut file_writer) {
    let mut event_sink: *mut IMediaEventSink = core::ptr::null_mut::<IMediaEventSink>();
    if (IFilterGraph_QueryInterface(
        (*filter).filter.graph,
        core::ptr::addr_of!(IID_IMediaEventSink),
        core::ptr::addr_of_mut!(event_sink) as *mut *mut core::ffi::c_void,
    )) >= 0
    {
        IMediaEventSink_Notify(
            event_sink,
            (EC_COMPLETE) as LONG,
            S_OK as LONG_PTR,
            core::ptr::addr_of_mut!((*filter).filter.IBaseFilter_iface) as LONG_PTR,
        );
        IMediaEventSink_Release(event_sink);
    }
}

unsafe extern "C" fn file_writer_sink_eos(iface: *mut strmbase_sink) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));
    if (*filter).filter.state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        deliver_ec_complete(filter);
    } else {
        (*filter).eos = TRUE as BOOL;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.filter_cs));
    return S_OK;
}

unsafe extern "C" fn impl_from_strmbase_filter(iface: *mut strmbase_filter) -> *mut file_writer {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(file_writer, filter)) as *mut file_writer;
}

unsafe extern "C" fn file_writer_query_interface(iface: *mut strmbase_filter, iid: REFIID, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMFilterMiscFlags)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMFilterMiscFlags_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IFileSinkFilter)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IFileSinkFilter_iface) as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn file_writer_get_pin(
    iface: *mut strmbase_filter,
    index: core::ffi::c_uint,
) -> *mut strmbase_pin {
    let filter: *mut file_writer = impl_from_strmbase_filter(iface);

    if index == 0 {
        return core::ptr::addr_of_mut!((*filter).sink.pin);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn file_writer_destroy(iface: *mut strmbase_filter) {
    let filter: *mut file_writer = impl_from_strmbase_filter(iface);

    free((*filter).filename as *mut core::ffi::c_void);
    strmbase_sink_cleanup(core::ptr::addr_of_mut!((*filter).sink));
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn file_writer_init_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_filter(iface);
    let mut file: HANDLE;

    file = CreateFileW(
        (*filter).filename as LPCWSTR,
        GENERIC_WRITE as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        CREATE_ALWAYS as DWORD,
        0 as DWORD,
        NULL,
    );
    if file == INVALID_HANDLE_VALUE {
        ERR!(
            "Failed to create %s, error %lu.\n",
            debugstr_w((*filter).filename),
            GetLastError()
        );
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    (*filter).file = file;
    return S_OK;
}

unsafe extern "C" fn file_writer_start_stream(iface: *mut strmbase_filter, start: REFERENCE_TIME) -> HRESULT {
    let mut filter: *mut file_writer = impl_from_strmbase_filter(iface);

    if (*filter).eos != 0 {
        deliver_ec_complete(filter);
    }
    (*filter).eos = (FALSE as i32);
    return S_OK;
}

unsafe extern "C" fn file_writer_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut file_writer = impl_from_strmbase_filter(iface);

    CloseHandle((*filter).file);
    return S_OK;
}

unsafe extern "C" fn impl_from_IFileSinkFilter(iface: *mut IFileSinkFilter) -> *mut file_writer {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(file_writer, IFileSinkFilter_iface)) as *mut file_writer;
}

unsafe extern "system" fn filesinkfilter_QueryInterface(
    iface: *mut IFileSinkFilter,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let filter: *mut file_writer = impl_from_IFileSinkFilter(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, iid, out);
}

unsafe extern "system" fn filesinkfilter_AddRef(iface: *mut IFileSinkFilter) -> ULONG {
    let filter: *mut file_writer = impl_from_IFileSinkFilter(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}
unsafe extern "system" fn filesinkfilter_Release(iface: *mut IFileSinkFilter) -> ULONG {
    let filter: *mut file_writer = impl_from_IFileSinkFilter(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}
unsafe extern "system" fn filesinkfilter_SetFileName(iface: *mut IFileSinkFilter, filename: LPCOLESTR, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut file_writer = impl_from_IFileSinkFilter(iface);
    let mut new_filename: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    strmbase_dump_media_type(mt);

    if !mt.is_null() {
        FIXME!("Ignoring media type %p.\n", mt);
    }

    new_filename = wcsdup(filename as *const WCHAR) as *mut WCHAR;
    if new_filename.is_null() {
        return E_OUTOFMEMORY;
    }

    free((*filter).filename as *mut core::ffi::c_void);
    (*filter).filename = new_filename;
    return S_OK;
}

unsafe extern "system" fn filesinkfilter_GetCurFile(
    iface: *mut IFileSinkFilter,
    filename: *mut LPOLESTR,
    mt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let mut filter: *mut file_writer = impl_from_IFileSinkFilter(iface);
    WINE_FIXME!("filter %p, filename %p, mt %p, stub!\n", filter, filename, mt);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IAMFilterMiscFlags(iface: *mut IAMFilterMiscFlags) -> *mut file_writer {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(file_writer, IAMFilterMiscFlags_iface)) as *mut file_writer;
}

unsafe extern "system" fn misc_flags_QueryInterface(iface: *mut IAMFilterMiscFlags, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut file_writer = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_QueryInterface((*filter).filter.outer_unk, iid, out);
}
unsafe extern "system" fn misc_flags_AddRef(iface: *mut IAMFilterMiscFlags) -> ULONG {
    let filter: *mut file_writer = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_AddRef((*filter).filter.outer_unk);
}

unsafe extern "system" fn misc_flags_Release(iface: *mut IAMFilterMiscFlags) -> ULONG {
    let filter: *mut file_writer = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_Release((*filter).filter.outer_unk);
}

unsafe extern "system" fn misc_flags_GetMiscFlags(mut iface: *mut IAMFilterMiscFlags) -> ULONG {
    let mut filter: *mut file_writer = impl_from_IAMFilterMiscFlags(iface);
    WINE_TRACE!("filter %p.\n", filter);
    return AM_FILTER_MISC_FLAGS_IS_RENDERER;
}
#[no_mangle]
pub unsafe extern "C" fn file_writer_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut file_writer = ::core::ptr::null_mut::<file_writer>();
    object = calloc(1, ::core::mem::size_of::<file_writer>() as size_t) as *mut file_writer;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    strmbase_filter_init(
        &raw mut (*object).filter,
        outer,
        &raw const CLSID_FileWriter,
        &raw mut filter_ops,
    );
    (*object).IFileSinkFilter_iface.lpVtbl = &raw const filesinkfilter_vtbl;
    (*object).IAMFilterMiscFlags_iface.lpVtbl = &raw const misc_flags_vtbl;
    strmbase_sink_init(
        &raw mut (*object).sink,
        &raw mut (*object).filter,
        RUSTCONV_WSTR_F48FD6E21C72.as_ptr(),
        &raw const sink_ops,
        ::core::ptr::null_mut::<IMemAllocator>(),
    );
    *out = &raw mut (*object).filter.IUnknown_inner;
    return S_OK;
}

// COM vtable tables — generated from filewriter.c by vtbl_gen.py
/// filewriter.c:267 `static const IFileSinkFilterVtbl filesinkfilter_vtbl`  (slot order: rust:types_amd64.rs)
pub static filesinkfilter_vtbl: IFileSinkFilterVtbl = IFileSinkFilterVtbl {
    QueryInterface: Some(filesinkfilter_QueryInterface),
    AddRef: Some(filesinkfilter_AddRef),
    Release: Some(filesinkfilter_Release),
    SetFileName: Some(filesinkfilter_SetFileName),
    GetCurFile: Some(filesinkfilter_GetCurFile),
};

/// filewriter.c:308 `static const IAMFilterMiscFlagsVtbl misc_flags_vtbl`  (slot order: rust:types_amd64.rs)
pub static misc_flags_vtbl: IAMFilterMiscFlagsVtbl = IAMFilterMiscFlagsVtbl {
    QueryInterface: Some(misc_flags_QueryInterface),
    AddRef: Some(misc_flags_AddRef),
    Release: Some(misc_flags_Release),
    GetMiscFlags: Some(misc_flags_GetMiscFlags),
};
