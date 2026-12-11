// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_12B02B885586: [u16; 7] = [0x004Fu16, 0x0075, 0x0074, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_13A789B18D31: [u16; 4] = [0x004Fu16, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_1B2EE0077E5A: [u16; 3] = [0x0049u16, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_672398BDC9EA: [u16; 6] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_F1D9AEC0CA59: [u16; 11] = [
    0x0046u16, 0x0063, 0x0063, 0x0048, 0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            avi_compressor_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            avi_compressor_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(avi_compressor_query_interface),
        filter_init_stream: Some(avi_compressor_init_stream),
        filter_start_stream: None,
        filter_stop_stream: None,
        filter_cleanup_stream: Some(avi_compressor_cleanup_stream),
        filter_wait_state: None,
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
            AVICompressorIn_Receive,
        ),
        sink_connect: Some(sink_connect),
        sink_disconnect: Some(sink_disconnect as unsafe extern "C" fn(*mut strmbase_sink) -> ()),
        sink_eos: None,
        sink_begin_flush: None,
        sink_end_flush: None,
        sink_new_segment: None,
    }
};

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: None,
            pin_get_media_type: Some(source_get_media_type),
            pin_query_interface: None,
        },
        pfnAttemptConnection: Some(BaseOutputPinImpl_AttemptConnection),
        pfnDecideBufferSize: Some(
            AVICompressorOut_DecideBufferSize,
        ),
        pfnDecideAllocator: Some(
            AVICompressorOut_DecideAllocator,
        ),
        source_disconnect: None,
    }
};

#[repr(C)]
pub struct AVICompressor {
    pub filter: strmbase_filter,
    pub IPersistPropertyBag_iface: IPersistPropertyBag,

    pub sink: strmbase_sink,
    pub source: strmbase_source,

    pub fcc_handler: DWORD,
    pub hic: HIC,

    pub videoinfo: *mut VIDEOINFOHEADER,
    pub videoinfo_size: usize,
    pub driver_flags: DWORD,
    pub max_frame_size: DWORD,

    pub frame_cnt: DWORD,
}

unsafe extern "C" fn impl_from_strmbase_filter(filter: *mut strmbase_filter) -> *mut AVICompressor {
    return (filter as *mut u8).wrapping_sub(core::mem::offset_of!(AVICompressor, filter)) as *mut AVICompressor;
}

unsafe extern "C" fn impl_from_strmbase_pin(pin: *mut strmbase_pin) -> *mut AVICompressor {
    return impl_from_strmbase_filter((*pin).filter as *mut strmbase_filter);
}

unsafe extern "C" fn ensure_driver(This: *mut AVICompressor) -> HRESULT {
    if !(*This).hic.is_null() {
        return S_OK;
    }
    (*This).hic = ICOpen(
        FCC!('v' as u32, 'i' as u32, 'd' as u32, 'c' as u32),
        (*This).fcc_handler,
        ICMODE_COMPRESS,
    );
    if (*This).hic.is_null() {
        WINE_FIXME!("ICOpen failed\n");
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "C" fn fill_format_info(This: *mut AVICompressor, src_videoinfo: *mut VIDEOINFOHEADER) -> HRESULT {
    let mut size: DWORD;
    let mut icinfo: ICINFO = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = ensure_driver(This);
    if hres != S_OK {
        return hres;
    }

    size = ICGetInfo((*This).hic, &raw mut icinfo, core::mem::size_of::<ICINFO>() as DWORD) as DWORD;
    if size as usize != core::mem::size_of::<ICINFO>() {
        return E_FAIL;
    }

    size = ICCompressGetFormatSize!((*This).hic, &raw mut (*src_videoinfo).bmiHeader) as DWORD;
    if size == 0 {
        FIXME!("ICCompressGetFormatSize failed\n");
        return E_FAIL;
    }

    size = size.wrapping_add(core::mem::offset_of!(VIDEOINFOHEADER, bmiHeader) as DWORD);
    (*This).videoinfo = calloc(1 as size_t, size as size_t) as *mut VIDEOINFOHEADER;
    if (*This).videoinfo.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).videoinfo_size = size as size_t;
    (*This).driver_flags = icinfo.dwFlags;
    ICCompressGetFormat!((*This).hic, &raw mut (*src_videoinfo).bmiHeader, &raw mut (*(*This).videoinfo).bmiHeader);

    (*(*This).videoinfo).dwBitRate = (10000000 / (*src_videoinfo).AvgTimePerFrame
        * (*(*This).videoinfo).bmiHeader.biSizeImage as REFERENCE_TIME
        * 8) as DWORD;
    (*(*This).videoinfo).AvgTimePerFrame = (*src_videoinfo).AvgTimePerFrame;
    (*This).max_frame_size = (*(*This).videoinfo).bmiHeader.biSizeImage;
    return S_OK;
}

unsafe extern "C" fn avi_compressor_get_pin(iface: *mut strmbase_filter, index: ::core::ffi::c_uint) -> *mut strmbase_pin {
    let mut filter: *mut AVICompressor = impl_from_strmbase_filter(iface);

    if index == 0 {
        return &raw mut (*filter).sink.pin;
    } else if index == 1 {
        return &raw mut (*filter).source.pin;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn avi_compressor_destroy(iface: *mut strmbase_filter) {
    let filter: *mut AVICompressor = impl_from_strmbase_filter(iface);

    if !(*filter).hic.is_null() {
        ICClose((*filter).hic);
    }
    free((*filter).videoinfo as *mut core::ffi::c_void);
    strmbase_sink_cleanup(core::ptr::addr_of_mut!((*filter).sink));
    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).source));
    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn avi_compressor_query_interface(iface: *mut strmbase_filter, iid: REFIID, out: *mut *mut c_void) -> HRESULT {
    let filter: *mut AVICompressor = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPersistPropertyBag)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IPersistPropertyBag_iface) as *mut c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn avi_compressor_init_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut AVICompressor = impl_from_strmbase_filter(iface);
    let mut hr: HRESULT;

    if !(*filter).source.pAllocator.is_null() && {
        hr = IMemAllocator_Commit((*filter).source.pAllocator);
        hr < 0
    } {
        ERR!("Failed to commit allocator, hr %#lx.\n", hr);
        return hr;
    }

    (*filter).frame_cnt = 0;

    return S_OK;
}

unsafe extern "C" fn avi_compressor_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut AVICompressor = impl_from_strmbase_filter(iface);

    ICCompressEnd!((*filter).hic);
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistPropertyBag(iface: *mut IPersistPropertyBag) -> *mut AVICompressor {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AVICompressor, IPersistPropertyBag_iface)) as *mut AVICompressor;
}

unsafe extern "system" fn AVICompressorPropertyBag_QueryInterface(iface: *mut IPersistPropertyBag, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    return IBaseFilter_QueryInterface(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), riid, ppv);
}

unsafe extern "system" fn AVICompressorPropertyBag_AddRef(iface: *mut IPersistPropertyBag) -> ULONG {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AVICompressorPropertyBag_Release(iface: *mut IPersistPropertyBag) -> ULONG {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
}

unsafe extern "system" fn AVICompressorPropertyBag_GetClassID(iface: *mut IPersistPropertyBag, pClassID: *mut CLSID) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    return IBaseFilter_GetClassID(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface), pClassID);
}

unsafe extern "system" fn AVICompressorPropertyBag_InitNew(iface: *mut IPersistPropertyBag) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn AVICompressorPropertyBag_Load(iface: *mut IPersistPropertyBag, pPropBag: *mut IPropertyBag, pErrorLog: *mut IErrorLog) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    let mut str: BSTR = core::ptr::null_mut();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    V_VT!(&raw mut v) = VT_BSTR as VARTYPE;
    hres = IPropertyBag_Read(pPropBag, RUSTCONV_WSTR_F1D9AEC0CA59.as_ptr(), &raw mut v, core::ptr::null_mut());
    if hres < 0 {
        ERR!("Failed to read FccHandler value, hr %#lx.\n", hres);
        return hres;
    }

    if V_VT!(&raw mut v) != VT_BSTR as VARTYPE {
        VariantClear(&raw mut v);
        return E_FAIL;
    }

    str = V_BSTR!(&raw mut v);
    if SysStringLen(str) != 4 as UINT {
        SysFreeString(str);
        return E_FAIL;
    }

    (*This).fcc_handler = FCC!(
        *str.offset(0 as isize),
        *str.offset(1 as isize),
        *str.offset(2 as isize),
        *str.offset(3 as isize),
    );
    SysFreeString(str);
    return S_OK;
}

unsafe extern "system" fn AVICompressorPropertyBag_Save(iface: *mut IPersistPropertyBag, pPropBag: *mut IPropertyBag, fClearDirty: BOOL, fSaveAllProperties: BOOL) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_IPersistPropertyBag(iface);
    TRACE!("(%p)->(%p %x %x)\n", This, pPropBag, fClearDirty, fSaveAllProperties);
    return E_NOTIMPL;
}

unsafe extern "C" fn sink_query_accept(base: *mut strmbase_pin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_strmbase_pin(base);
    let mut videoinfo: *mut VIDEOINFOHEADER = core::ptr::null_mut();
    let mut hres: HRESULT;
    let mut res: DWORD;

    if IsEqualIID!(core::ptr::addr_of!((*pmt).majortype), core::ptr::addr_of!(MEDIATYPE_Video)) == 0 {
        return S_FALSE;
    }

    if IsEqualIID!(core::ptr::addr_of!((*pmt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo)) == 0 {
        return S_FALSE;
    }

    hres = ensure_driver(This);
    if hres != S_OK {
        return hres;
    }

    videoinfo = (*pmt).pbFormat as *mut VIDEOINFOHEADER;
    res = (ICCompressQuery!(
        (*This).hic,
        core::ptr::addr_of_mut!((*videoinfo).bmiHeader),
        core::ptr::null_mut::<BITMAPINFOHEADER>(),
    )) as u32;
    return if res == ICERR_OK { S_OK } else { S_FALSE };
}

unsafe extern "C" fn sink_query_interface(iface: *mut strmbase_pin, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut AVICompressor = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*filter).sink.IMemInputPin_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn AVICompressorIn_Receive(base: *mut strmbase_sink, pSample: *mut IMediaSample) -> HRESULT {
    let mut This: *mut AVICompressor = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*base).pin));
    let mut meminput: *mut IMemInputPin = (*This).source.pMemInputPin;
    let mut src_videoinfo: *mut VIDEOINFOHEADER = core::ptr::null_mut::<VIDEOINFOHEADER>();
    let mut start: REFERENCE_TIME = 0;
    let mut stop: REFERENCE_TIME = 0;
    let mut out_sample: *mut IMediaSample = core::ptr::null_mut::<IMediaSample>();
    let mut mt: *mut AM_MEDIA_TYPE = core::ptr::null_mut::<AM_MEDIA_TYPE>();
    let mut sample2: *mut IMediaSample2 = core::ptr::null_mut::<IMediaSample2>();
    let mut comp_flags: DWORD = 0;
    let mut is_preroll: BOOL = 0;
    let mut sync_point: BOOL = 0;
    let mut ptr: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut buf: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut res: LRESULT = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", base, pSample);

    if meminput.is_null() {
        WARN!("Source is not connected, returning VFW_E_NOT_CONNECTED.\n");
        return VFW_E_NOT_CONNECTED;
    }

    if (*This).hic.is_null() {
        FIXME!("Driver not loaded\n");
        return E_UNEXPECTED;
    }

    hres = IMediaSample_QueryInterface(pSample, core::ptr::addr_of!(IID_IMediaSample2), core::ptr::addr_of_mut!(sample2) as *mut *mut core::ffi::c_void);
    if hres >= 0 {
        FIXME!("Use IMediaSample2\n");
        IMediaSample2_Release(sample2);
    }

    is_preroll = (IMediaSample_IsPreroll(pSample) == S_OK) as core::ffi::c_int as BOOL;
    sync_point = (IMediaSample_IsSyncPoint(pSample) == S_OK) as core::ffi::c_int as BOOL;

    hres = IMediaSample_GetTime(pSample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop));
    if hres < 0 {
        WARN!("Failed to get sample time, hr %#lx.\n", hres);
        return hres;
    }

    hres = IMediaSample_GetMediaType(pSample, core::ptr::addr_of_mut!(mt));
    if hres < 0 {
        return hres;
    }

    hres = IMediaSample_GetPointer(pSample, core::ptr::addr_of_mut!(ptr));
    if hres < 0 {
        ERR!("Failed to get input buffer pointer, hr %#lx.\n", hres);
        return hres;
    }

    hres = IMemAllocator_GetBuffer((*This).source.pAllocator, core::ptr::addr_of_mut!(out_sample), core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop), 0);
    if hres < 0 {
        ERR!("Failed to get sample, hr %#lx.\n", hres);
        return hres;
    }

    hres = IMediaSample_SetTime(out_sample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop));
    if hres < 0 {
        ERR!("Failed to set time, hr %#lx.\n", hres);
    }

    hres = IMediaSample_GetPointer(out_sample, core::ptr::addr_of_mut!(buf));
    if hres < 0 {
        return hres;
    }

    if ((*This).driver_flags & VIDCF_TEMPORAL) != 0 && ((*This).driver_flags & VIDCF_FASTTEMPORALC) == 0 {
        FIXME!("Unsupported temporal compression\n");
    }

    src_videoinfo = (*This).sink.pin.mt.pbFormat as *mut VIDEOINFOHEADER;
    (*(*This).videoinfo).bmiHeader.biSizeImage = (*This).max_frame_size;
    res = ICCompress(
        (*This).hic,
        (if sync_point != 0 { ICCOMPRESS_KEYFRAME } else { 0 }) as DWORD,
        core::ptr::addr_of_mut!((*(*This).videoinfo).bmiHeader),
        buf as LPVOID,
        core::ptr::addr_of_mut!((*src_videoinfo).bmiHeader),
        ptr as LPVOID,
        0 as usize as *mut DWORD,
        core::ptr::addr_of_mut!(comp_flags),
        (*This).frame_cnt as LONG,
        0,
        0,
        core::ptr::null_mut::<tagBITMAPINFOHEADER>(),
        NULL,
    ) as LRESULT;
    if res != (ICERR_OK as LRESULT) {
        ERR!("Failed to compress frame, error %Id.\n", res);
        IMediaSample_Release(out_sample);
        return E_FAIL;
    }

    IMediaSample_SetActualDataLength(out_sample, (*(*This).videoinfo).bmiHeader.biSizeImage as LONG);
    IMediaSample_SetPreroll(out_sample, is_preroll);
    IMediaSample_SetSyncPoint(out_sample, ((comp_flags & AVIIF_KEYFRAME) != 0) as core::ffi::c_int);
    IMediaSample_SetDiscontinuity(out_sample, (IMediaSample_IsDiscontinuity(pSample) == S_OK) as core::ffi::c_int);

    if IMediaSample_GetMediaTime(pSample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop)) == S_OK {
        IMediaSample_SetMediaTime(out_sample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(stop));
    } else {
        IMediaSample_SetMediaTime(out_sample, core::ptr::null_mut::<LONGLONG>(), core::ptr::null_mut::<LONGLONG>());
    }

    hres = IMemInputPin_Receive(meminput, out_sample);
    if hres < 0 {
        WARN!("Failed to deliver sample, hr %#lx.\n", hres);
    }

    IMediaSample_Release(out_sample);
    (*This).frame_cnt = (*This).frame_cnt.wrapping_add(1);
    return hres;
}

unsafe extern "C" fn sink_connect(
    iface: *mut strmbase_sink,
    peer: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let filter: *mut AVICompressor = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    return fill_format_info(filter, (*mt).pbFormat as *mut VIDEOINFOHEADER);
}

unsafe extern "C" fn sink_disconnect(iface: *mut strmbase_sink) {
    let filter: *mut AVICompressor = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*iface).pin));
    free((*filter).videoinfo as *mut core::ffi::c_void);
    (*filter).videoinfo = core::ptr::null_mut();
}

unsafe extern "C" fn source_get_media_type(
    base: *mut strmbase_pin,
    iPosition: ::core::ffi::c_uint,
    amt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let This: *mut AVICompressor = impl_from_strmbase_filter((*base).filter as *mut strmbase_filter);

    if iPosition != 0 || (*This).videoinfo.is_null() {
        return S_FALSE;
    }

    (*amt).majortype = MEDIATYPE_Video;
    (*amt).subtype = MEDIASUBTYPE_PCM;
    (*amt).bFixedSizeSamples = FALSE as BOOL;
    (*amt).bTemporalCompression = ((((*This).driver_flags & VIDCF_TEMPORAL as DWORD)
        != 0 as DWORD) as ::core::ffi::c_int) as BOOL;
    (*amt).lSampleSize = (*This).sink.pin.mt.lSampleSize;
    (*amt).formattype = FORMAT_VideoInfo;
    (*amt).pUnk = ::core::ptr::null_mut::<IUnknown>();
    (*amt).cbFormat = (*This).videoinfo_size as ULONG;
    (*amt).pbFormat = (*This).videoinfo as *mut BYTE;
    return S_OK;
}
unsafe extern "system" fn AVICompressorOut_DecideBufferSize(
    base: *mut strmbase_source,
    alloc: *mut IMemAllocator,
    ppropInputRequest: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let This: *mut AVICompressor = impl_from_strmbase_pin(core::ptr::addr_of_mut!((*base).pin));
    let mut actual: ALLOCATOR_PROPERTIES = ALLOCATOR_PROPERTIES {
        cBuffers: 0,
        cbBuffer: 0,
        cbAlign: 0,
        cbPrefix: 0,
    };
    WINE_TRACE!("(%p)\n", This);
    if (*ppropInputRequest).cBuffers == 0 {
        (*ppropInputRequest).cBuffers = 1;
    }
    if ((*ppropInputRequest).cbBuffer as DWORD) < (*This).max_frame_size {
        (*ppropInputRequest).cbBuffer = (*This).max_frame_size as LONG;
    }
    if (*ppropInputRequest).cbAlign == 0 {
        (*ppropInputRequest).cbAlign = 1;
    }
    return IMemAllocator_SetProperties(alloc, ppropInputRequest, core::ptr::addr_of_mut!(actual));
}
unsafe extern "system" fn AVICompressorOut_DecideAllocator(
    base: *mut strmbase_source,
    pPin: *mut IMemInputPin,
    pAlloc: *mut *mut IMemAllocator,
) -> HRESULT {
    // TRACE("(%p)->(%p %p)\n", base, pPin, pAlloc);
    BaseOutputPinImpl_DecideAllocator(base, pPin, pAlloc)
}
#[no_mangle]
pub unsafe extern "C" fn avi_compressor_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut AVICompressor = core::ptr::null_mut::<AVICompressor>();

    object = calloc(1, core::mem::size_of::<AVICompressor>() as size_t) as *mut AVICompressor;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        &raw mut (*object).filter,
        outer,
        &raw const CLSID_AVICo,
        &raw const filter_ops,
    );
    (*object).IPersistPropertyBag_iface.lpVtbl = &raw const PersistPropertyBagVtbl;

    strmbase_sink_init(
        &raw mut (*object).sink,
        &raw mut (*object).filter,
        RUSTCONV_WSTR_1B2EE0077E5A.as_ptr(),
        &raw const sink_ops,
        core::ptr::null_mut::<IMemAllocator>(),
    );
    wcscpy(&raw mut (*object).sink.pin.name as *mut wchar_t, RUSTCONV_WSTR_672398BDC9EA.as_ptr());

    strmbase_source_init(
        &raw mut (*object).source,
        &raw mut (*object).filter,
        RUSTCONV_WSTR_13A789B18D31.as_ptr(),
        &raw const source_ops,
    );
    wcscpy(&raw mut (*object).source.pin.name as *mut wchar_t, RUSTCONV_WSTR_12B02B885586.as_ptr());

    *out = &raw mut (*object).filter.IUnknown_inner;
    return S_OK;
}

// COM vtable tables — generated from avico.c by vtbl_gen.py
/// avico.c:250 `static const IPersistPropertyBagVtbl PersistPropertyBagVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistPropertyBagVtbl: IPersistPropertyBagVtbl = IPersistPropertyBagVtbl {
    QueryInterface: Some(AVICompressorPropertyBag_QueryInterface),
    AddRef: Some(AVICompressorPropertyBag_AddRef),
    Release: Some(AVICompressorPropertyBag_Release),
    GetClassID: Some(AVICompressorPropertyBag_GetClassID),
    InitNew: Some(AVICompressorPropertyBag_InitNew),
    Load: Some(AVICompressorPropertyBag_Load),
    Save: Some(AVICompressorPropertyBag_Save),
};
