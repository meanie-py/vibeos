// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0E18F5A828ED: [u16; 9] = [0x0058u16, 0x0046, 0x006F, 0x0072, 0x006D, 0x0020, 0x0049, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_13A789B18D31: [u16; 4] = [0x004Fu16, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_1B2EE0077E5A: [u16; 3] = [0x0049u16, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_DF913CA6BD0F: [u16; 10] = [0x0058u16, 0x0046, 0x006F, 0x0072, 0x006D, 0x0020, 0x004F, 0x0075, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut sink_ops: strmbase_sink_ops = unsafe {
    strmbase_sink_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(
                avi_decompressor_sink_query_accept
                    as unsafe extern "C" fn(*mut strmbase_pin, *const AM_MEDIA_TYPE) -> HRESULT,
            ),
            pin_get_media_type: None,
            pin_query_interface: Some(
                avi_decompressor_sink_query_interface
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        pfnReceive: Some(
            avi_decompressor_sink_Receive,
        ),
        sink_connect: Some(
            avi_decompressor_sink_connect
                as unsafe extern "C" fn(
                    *mut strmbase_sink,
                    *mut IPin,
                    *const AM_MEDIA_TYPE,
                ) -> HRESULT,
        ),
        sink_disconnect: Some(
            avi_decompressor_sink_disconnect as unsafe extern "C" fn(*mut strmbase_sink) -> (),
        ),
        sink_eos: None,
        sink_begin_flush: None,
        sink_end_flush: Some(
            avi_decompressor_sink_end_flush as unsafe extern "C" fn(*mut strmbase_sink) -> HRESULT,
        ),
        sink_new_segment: None,
    }
};

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(
                avi_decompressor_source_query_accept
                    as unsafe extern "C" fn(*mut strmbase_pin, *const AM_MEDIA_TYPE) -> HRESULT,
            ),
            pin_get_media_type: Some(
                avi_decompressor_source_get_media_type
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        ::core::ffi::c_uint,
                        *mut AM_MEDIA_TYPE,
                    ) -> HRESULT,
            ),
            pin_query_interface: Some(
                avi_decompressor_source_query_interface
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        pfnAttemptConnection: Some(
            BaseOutputPinImpl_AttemptConnection,
        ),
        pfnDecideBufferSize: Some(
            avi_decompressor_source_DecideBufferSize,
        ),
        pfnDecideAllocator: Some(
            BaseOutputPinImpl_DecideAllocator,
        ),
        source_disconnect: Some(
            avi_decompressor_source_disconnect as unsafe extern "C" fn(*mut strmbase_source) -> (),
        ),
    }
};

static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            avi_decompressor_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            avi_decompressor_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: None,
        filter_init_stream: Some(
            avi_decompressor_init_stream as unsafe extern "C" fn(*mut strmbase_filter) -> HRESULT,
        ),
        filter_start_stream: None,
        filter_stop_stream: None,
        filter_cleanup_stream: Some(
            avi_decompressor_cleanup_stream
                as unsafe extern "C" fn(*mut strmbase_filter) -> HRESULT,
        ),
        filter_wait_state: None,
    }
};

pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "quartz";

#[repr(C)]
pub struct avi_decompressor {
    pub filter: strmbase_filter,

    pub source: strmbase_source,
    pub source_IQualityControl_iface: IQualityControl,
    pub passthrough: strmbase_passthrough,

    pub sink: strmbase_sink,

    pub hvid: HIC,
    pub input_format: *mut BITMAPINFOHEADER,
    pub output_format: *mut BITMAPINFOHEADER,

    pub late_cs: CRITICAL_SECTION,
    pub late: REFERENCE_TIME,
}

unsafe extern "C" fn get_bitmap_header(mt: *const AM_MEDIA_TYPE) -> *const BITMAPINFOHEADER {
    if IsEqualGUID!(
        core::ptr::addr_of!((*mt).formattype) as *const GUID,
        core::ptr::addr_of!(FORMAT_VideoInfo) as *const GUID,
    ) != false
    {
        return core::ptr::addr_of!((*((*mt).pbFormat as *mut VIDEOINFOHEADER)).bmiHeader) as *const BITMAPINFOHEADER;
    } else {
        return core::ptr::addr_of!((*((*mt).pbFormat as *mut VIDEOINFOHEADER2)).bmiHeader) as *const BITMAPINFOHEADER;
    }
}

unsafe extern "C" fn get_bitmap_info_size(header: *const BITMAPINFOHEADER) -> size_t {
    if (*header).biCompression == BI_BITFIELDS as DWORD {
        return ((*header).biSize as size_t).wrapping_add(
            (3 as size_t).wrapping_mul(core::mem::size_of::<DWORD>() as size_t),
        );
    } else {
        return ((*header).biSize as size_t).wrapping_add(
            ((*header).biClrUsed as size_t)
                .wrapping_mul(core::mem::size_of::<RGBQUAD>() as size_t),
        );
    }
}

unsafe extern "C" fn copy_bitmap_header(mt: *const AM_MEDIA_TYPE) -> *mut BITMAPINFOHEADER {
    let src: *const BITMAPINFOHEADER = get_bitmap_header(mt);
    let size: usize = get_bitmap_info_size(src);
    let mut header: *mut BITMAPINFOHEADER;

    header = malloc(size) as *mut BITMAPINFOHEADER;
    if !header.is_null() {
        memcpy(header as *mut core::ffi::c_void, src as *const core::ffi::c_void, size);
    }
    return header;
}

unsafe extern "C" fn impl_from_strmbase_filter(iface: *mut strmbase_filter) -> *mut avi_decompressor {
    return CONTAINING_RECORD!(iface, avi_decompressor, filter);
}

unsafe extern "C" fn avi_decompressor_sink_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter((*iface).filter as *mut strmbase_filter);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMemInputPin)) != false {
        *out = core::ptr::addr_of_mut!((*filter).sink.IMemInputPin_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn avi_decompressor_sink_query_accept(
    iface: *mut strmbase_pin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn avi_decompressor_sink_end_flush(iface: *mut strmbase_sink) -> HRESULT {
    let filter: *mut avi_decompressor =
        impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));
    (*filter).late = -1 as REFERENCE_TIME;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));
    if !(*filter).source.pin.peer.is_null() {
        return IPin_EndFlush((*filter).source.pin.peer);
    }
    return S_OK;
}

unsafe extern "C" fn AVIDec_DropSample(
    mut This: *mut avi_decompressor,
    mut tStart: REFERENCE_TIME,
) -> ::core::ffi::c_int {
    if (*This).late < 0 {
        return 0;
    }
    if tStart < (*This).late {
        WINE_TRACE!("Dropping sample\n");
        return 1;
    }
    (*This).late = -1;
    return 0;
}

unsafe extern "C" fn is_nontrivial_rect(header: *const BITMAPINFOHEADER, rect: *const RECT) -> bool {
    return (*rect).left != 0
        || (*rect).top != 0
        || ((*rect).right != 0 && (*rect).right != (*header).biWidth)
        || ((*rect).bottom != 0 && (*rect).bottom != abs((*header).biHeight));
}

unsafe extern "C" fn needs_decompressex(mt: *const AM_MEDIA_TYPE) -> bool {
    let header: *const BITMAPINFOHEADER;
    let src: *const RECT;
    let dst: *const RECT;

    if IsEqualGUID!(
        core::ptr::addr_of!((*mt).formattype) as *const GUID,
        core::ptr::addr_of!(FORMAT_VideoInfo2) as *const GUID,
    ) != false
    {
        let format: *const VIDEOINFOHEADER2 = (*mt).pbFormat as *const VIDEOINFOHEADER2;

        header = core::ptr::addr_of!((*format).bmiHeader);
        src = core::ptr::addr_of!((*format).rcSource);
        dst = core::ptr::addr_of!((*format).rcTarget);
    } else {
        let format: *const VIDEOINFOHEADER = (*mt).pbFormat as *const VIDEOINFOHEADER;

        header = core::ptr::addr_of!((*format).bmiHeader);
        src = core::ptr::addr_of!((*format).rcSource);
        dst = core::ptr::addr_of!((*format).rcTarget);
    }

    return is_nontrivial_rect(header, src) || is_nontrivial_rect(header, dst);
}

unsafe extern "C" fn fill_decompressex(
    mut filter: *mut avi_decompressor,
    mut params: *mut ICDECOMPRESSEX,
    mut mt: *const AM_MEDIA_TYPE,
) {
    let mut header: *mut BITMAPINFOHEADER = core::ptr::null_mut::<BITMAPINFOHEADER>();
    let mut src: *const RECT = core::ptr::null::<RECT>();
    let mut dst: *const RECT = core::ptr::null::<RECT>();
    if IsEqualGUID!(
        &raw const (*mt).formattype,
        &raw const FORMAT_VideoInfo2,
    ) != false
    {
        let mut format: *mut VIDEOINFOHEADER2 = (*mt).pbFormat as *mut VIDEOINFOHEADER2;
        header = &raw mut (*format).bmiHeader;
        src = &raw mut (*format).rcSource;
        dst = &raw mut (*format).rcTarget;
    } else {
        let mut format_0: *mut VIDEOINFOHEADER = (*mt).pbFormat as *mut VIDEOINFOHEADER;
        header = &raw mut (*format_0).bmiHeader;
        src = &raw mut (*format_0).rcSource;
        dst = &raw mut (*format_0).rcTarget;
    }
    memset(
        params as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<ICDECOMPRESSEX>() as usize,
    );
    (*params).lpbiSrc = (*filter).input_format as LPBITMAPINFOHEADER;
    (*params).lpbiDst = header as LPBITMAPINFOHEADER;
    (*params).xDst = (*dst).left as INT;
    (*params).yDst = (*dst).top as INT;
    (*params).dxDst = ((*dst).right - (*dst).left) as INT;
    (*params).dyDst = ((*dst).bottom - (*dst).top) as INT;
    (*params).xSrc = (*src).left as INT;
    (*params).ySrc = (*src).top as INT;
    (*params).dxSrc = ((*src).right - (*src).left) as INT;
    (*params).dySrc = ((*src).bottom - (*src).top) as INT;
}

unsafe extern "C" fn begin_decompress(filter: *mut avi_decompressor) -> LRESULT {
    let mut res: LRESULT;

    if needs_decompressex(core::ptr::addr_of_mut!((*filter).source.pin.mt)) != false {
        let mut params: ICDECOMPRESSEX = core::mem::zeroed();

        fill_decompressex(filter, core::ptr::addr_of_mut!(params), core::ptr::addr_of_mut!((*filter).source.pin.mt));
        res = ICSendMessage(
            (*filter).hvid,
            ICM_DECOMPRESSEX_BEGIN as UINT,
            core::ptr::addr_of_mut!(params) as DWORD_PTR,
            core::mem::size_of::<ICDECOMPRESSEX>() as DWORD_PTR,
        );
    } else {
        res = ICDecompressBegin!((*filter).hvid, (*filter).input_format, (*filter).output_format);
    }
    if res != 0 {
        ERR!("ICDecompressEnd() failed, error %Id.\n", res);
    }
    return res;
}

unsafe extern "C" fn end_decompress(filter: *mut avi_decompressor) -> LRESULT {
    let mut res: LRESULT = 0;

    if needs_decompressex(core::ptr::addr_of_mut!((*filter).source.pin.mt)) {
        res = ICDecompressExEnd!((*filter).hvid);
    } else {
        res = ICDecompressEnd!((*filter).hvid);
    }
    if res != 0 {
        ERR!("ICDecompressEnd() failed, error %Id.\n", res);
    }
    return res;
}

unsafe extern "system" fn avi_decompressor_sink_Receive(iface: *mut strmbase_sink, pSample: *mut IMediaSample) -> HRESULT {
    let mut This: *mut avi_decompressor = impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    let mut hr: HRESULT = 0;
    let mut pOutSample: *mut IMediaSample = core::ptr::null_mut();
    let mut cbDstStream: LONG = 0;
    let mut cbSrcStream: LONG = 0;
    let mut pbDstStream: LPBYTE = core::ptr::null_mut();
    let mut pbSrcStream: LPBYTE = core::ptr::null_mut();
    let mut tStart: LONGLONG = 0;
    let mut tStop: LONGLONG = 0;
    let mut mt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut flags: DWORD = 0;
    let mut res: LRESULT = 0;

    if (*This).source.pMemInputPin.is_null() {
        WARN!("Source is not connected, returning VFW_E_NOT_CONNECTED.\n");
        return VFW_E_NOT_CONNECTED;
    }

    if (*This).filter.state as ::core::ffi::c_uint == State_Stopped as ::core::ffi::c_uint {
        return VFW_E_WRONG_STATE;
    }

    if (*This).sink.flushing != 0 {
        return S_FALSE;
    }

    hr = IMediaSample_GetPointer(pSample, &raw mut pbSrcStream);
    if hr < 0 {
        ERR!("Failed to get input buffer pointer, hr %#lx.\n", hr);
        return hr;
    }

    cbSrcStream = IMediaSample_GetActualDataLength(pSample);

    /* Update input size to match sample size */
    (*(*This).input_format).biSizeImage = cbSrcStream as DWORD;

    hr = IMemAllocator_GetBuffer(
        (*This).source.pAllocator,
        &raw mut pOutSample,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
    );
    if hr < 0 {
        ERR!("Failed to get sample, hr %#lx.\n", hr);
        return hr;
    }

    /* Handle dynamic format change. */
    hr = IMediaSample_GetMediaType(pOutSample, &raw mut mt);
    if hr == S_OK {
        if memcmp(
            (*This).output_format as *const ::core::ffi::c_void,
            get_bitmap_header(mt) as *const ::core::ffi::c_void,
            get_bitmap_info_size((*This).output_format),
        ) == 0
        {
            DeleteMediaType(mt);
        } else {
            res = end_decompress(This);
            if res != 0 {
                DeleteMediaType(mt);
                IMediaSample_Release(pOutSample);
                return E_FAIL;
            }

            free((*This).output_format as *mut ::core::ffi::c_void);
            (*This).output_format = copy_bitmap_header(mt);
            if (*This).output_format.is_null() {
                DeleteMediaType(mt);
                IMediaSample_Release(pOutSample);
                return E_OUTOFMEMORY;
            }

            FreeMediaType(&raw mut (*This).source.pin.mt);
            (*This).source.pin.mt = *mt;
            CoTaskMemFree(mt as LPVOID);

            res = begin_decompress(This);
            if res != 0 {
                IMediaSample_Release(pOutSample);
                return E_FAIL;
            }
        }
    } else if hr != S_FALSE {
        ERR!("Failed to get media type, hr %#lx.\n", hr);
    }

    hr = IMediaSample_GetPointer(pOutSample, &raw mut pbDstStream);
    if hr < 0 {
        ERR!("Failed to get output buffer pointer, hr %#lx.\n", hr);
        IMediaSample_Release(pOutSample);
        return hr;
    }

    cbDstStream = IMediaSample_GetSize(pOutSample);
    if (cbDstStream as DWORD) < (*(*This).output_format).biSizeImage {
        ERR!(
            "Sample size is too small (%ld < %lu).\n",
            cbDstStream,
            (*(*This).output_format).biSizeImage
        );
        IMediaSample_Release(pOutSample);
        return E_FAIL;
    }

    if IMediaSample_IsPreroll(pSample) == S_OK {
        flags |= ICDECOMPRESS_PREROLL as DWORD;
    }
    if IMediaSample_IsSyncPoint(pSample) != S_OK {
        flags |= ICDECOMPRESS_NOTKEYFRAME as DWORD;
    }

    hr = IMediaSample_GetTime(pSample, &raw mut tStart, &raw mut tStop);
    EnterCriticalSection(&raw mut (*This).late_cs);
    if hr == S_OK && AVIDec_DropSample(This, tStart as REFERENCE_TIME) != 0 {
        flags |= ICDECOMPRESS_HURRYUP as DWORD;
    }
    LeaveCriticalSection(&raw mut (*This).late_cs);

    if needs_decompressex(&raw mut (*This).source.pin.mt) {
        let mut params: ICDECOMPRESSEX = ICDECOMPRESSEX {
            dwFlags: 0,
            lpbiSrc: core::ptr::null_mut::<tagBITMAPINFOHEADER>(),
            lpSrc: core::ptr::null_mut::<::core::ffi::c_void>(),
            lpbiDst: core::ptr::null_mut::<tagBITMAPINFOHEADER>(),
            lpDst: core::ptr::null_mut::<::core::ffi::c_void>(),
            xDst: 0,
            yDst: 0,
            dxDst: 0,
            dyDst: 0,
            xSrc: 0,
            ySrc: 0,
            dxSrc: 0,
            dySrc: 0,
        };

        fill_decompressex(This, &raw mut params, &raw mut (*This).source.pin.mt);
        params.lpSrc = pbSrcStream as LPVOID;
        params.lpDst = pbDstStream as LPVOID;
        params.dwFlags = flags;
        res = ICSendMessage(
            (*This).hvid,
            ICM_DECOMPRESSEX as UINT,
            &raw mut params as DWORD_PTR,
            core::mem::size_of::<ICDECOMPRESSEX>() as DWORD_PTR,
        );
    } else {
        res = ICDecompress(
            (*This).hvid,
            flags,
            (*This).input_format as LPBITMAPINFOHEADER,
            pbSrcStream as LPVOID,
            (*This).output_format as LPBITMAPINFOHEADER,
            pbDstStream as LPVOID,
        ) as LRESULT;
    }
    if res != ICERR_OK as LRESULT {
        ERR!("Failed to decompress, error %Id.\n", res);
    }

    /* Drop sample if it's intended to be dropped */
    if (flags & (ICDECOMPRESS_HURRYUP as DWORD)) != 0 {
        IMediaSample_Release(pOutSample);
        return S_OK;
    }

    IMediaSample_SetActualDataLength(pOutSample, (*(*This).output_format).biSizeImage as LONG);

    IMediaSample_SetPreroll(
        pOutSample,
        (IMediaSample_IsPreroll(pSample) == S_OK) as ::core::ffi::c_int,
    );
    IMediaSample_SetDiscontinuity(
        pOutSample,
        (IMediaSample_IsDiscontinuity(pSample) == S_OK) as ::core::ffi::c_int,
    );
    IMediaSample_SetSyncPoint(
        pOutSample,
        (IMediaSample_IsSyncPoint(pSample) == S_OK) as ::core::ffi::c_int,
    );

    if hr == S_OK {
        IMediaSample_SetTime(pOutSample, &raw mut tStart, &raw mut tStop);
    } else if hr == VFW_S_NO_STOP_TIME {
        IMediaSample_SetTime(pOutSample, &raw mut tStart, core::ptr::null_mut());
    } else {
        IMediaSample_SetTime(pOutSample, core::ptr::null_mut(), core::ptr::null_mut());
    }

    hr = IMemInputPin_Receive((*This).source.pMemInputPin, pOutSample);
    if hr != S_OK && hr != VFW_E_NOT_CONNECTED {
        ERR!("Failed to send sample, hr %#lx.\n", hr);
    }

    IMediaSample_Release(pOutSample);
    return hr;
}

unsafe extern "C" fn avi_decompressor_sink_connect(iface: *mut strmbase_sink, peer: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let This: *mut avi_decompressor = impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    let mut hr: HRESULT = VFW_E_TYPE_NOT_ACCEPTED;

    /* Check root (GUID w/o FOURCC) */
    'failed: {
        if IsEqualIID!(&raw const (*pmt).majortype, &raw const MEDIATYPE_Video) != 0
            && (memcmp(
                (&raw const (*pmt).subtype as *const ::core::ffi::c_char).offset(4 as isize) as *const ::core::ffi::c_void,
                (&raw const MEDIATYPE_Video as *const ::core::ffi::c_char).offset(4 as isize) as *const ::core::ffi::c_void,
                (::core::mem::size_of::<GUID>() - 4 as usize) as usize,
            ) == 0)
        {
            let format1: *mut VIDEOINFOHEADER = (*pmt).pbFormat as *mut VIDEOINFOHEADER;
            let format2: *mut VIDEOINFOHEADER2 = (*pmt).pbFormat as *mut VIDEOINFOHEADER2;
            let mut bmi: *mut BITMAPINFOHEADER = core::ptr::null_mut::<BITMAPINFOHEADER>();

            if IsEqualIID!(&raw const (*pmt).formattype, &raw const FORMAT_VideoInfo) != 0 {
                bmi = &raw mut (*format1).bmiHeader;
            } else if IsEqualIID!(&raw const (*pmt).formattype, &raw const FORMAT_VideoInfo2) != 0 {
                bmi = &raw mut (*format2).bmiHeader;
            } else {
                break 'failed;
            }

            (*This).hvid = ICLocate(
                (*pmt).majortype.Data1 as DWORD,
                (*pmt).subtype.Data1 as DWORD,
                bmi as LPBITMAPINFOHEADER,
                core::ptr::null_mut::<tagBITMAPINFOHEADER>(),
                ICMODE_DECOMPRESS as WORD,
            );
            if !(*This).hvid.is_null() {
                let mut result: LRESULT = 0;

                (*This).input_format = copy_bitmap_header(pmt);
                if (*This).input_format.is_null() {
                    return E_OUTOFMEMORY;
                }

                result = ICDecompressQuery!((*This).hvid, (*This).input_format, core::ptr::null_mut::<BITMAPINFOHEADER>());
                if result != 0 {
                    WARN!("No decompressor found, error %Id.\n", result);
                    return VFW_E_TYPE_NOT_ACCEPTED;
                }

                return S_OK;
            }
        }
    }

    TRACE!("Connection refused\n");
    return hr;
}

unsafe extern "C" fn avi_decompressor_sink_disconnect(iface: *mut strmbase_sink) {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);

    if !(*filter).hvid.is_null() {
        ICClose((*filter).hvid);
    }
    free((*filter).input_format as *mut ::core::ffi::c_void);
    (*filter).hvid = core::ptr::null_mut();
    (*filter).input_format = core::ptr::null_mut();
}

unsafe extern "C" fn avi_decompressor_source_query_interface(iface: *mut strmbase_pin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter((*iface).filter as *mut strmbase_filter);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IQualityControl)) != false {
        *out = core::ptr::addr_of_mut!((*filter).source_IQualityControl_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaSeeking)) != false {
        *out = core::ptr::addr_of_mut!((*filter).passthrough.IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn avi_decompressor_source_query_accept(iface: *mut strmbase_pin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter((*iface).filter as *mut strmbase_filter);
    let mut sink_format: *mut VIDEOINFOHEADER = core::ptr::null_mut();
    let mut format: *mut VIDEOINFOHEADER = core::ptr::null_mut();

    if (*filter).sink.pin.peer.is_null() || IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo)) == false {
        return S_FALSE;
    }

    sink_format = (*filter).sink.pin.mt.pbFormat as *mut VIDEOINFOHEADER;
    format = (*mt).pbFormat as *mut VIDEOINFOHEADER;

    if needs_decompressex(mt) {
        let mut params: ICDECOMPRESSEX = core::mem::zeroed();

        fill_decompressex(filter, core::ptr::addr_of_mut!(params), mt);
        if ICSendMessage(
            (*filter).hvid,
            ICM_DECOMPRESSEX_QUERY as UINT,
            core::ptr::addr_of_mut!(params) as DWORD_PTR,
            core::mem::size_of::<ICDECOMPRESSEX>() as DWORD_PTR,
        ) != 0
        {
            return S_FALSE;
        }
    } else {
        if ICDecompressQuery!(
            (*filter).hvid,
            core::ptr::addr_of_mut!((*sink_format).bmiHeader),
            core::ptr::addr_of_mut!((*format).bmiHeader),
        ) != 0
        {
            return S_FALSE;
        }
    }

    return S_OK;
}

unsafe extern "C" fn avi_decompressor_source_get_media_type(
    iface: *mut strmbase_pin,
    index: ::core::ffi::c_uint,
    mt: *mut AM_MEDIA_TYPE,
) -> HRESULT {
    let formats: [(*const GUID, DWORD, WORD); 8] = [
        (
            core::ptr::addr_of!(MEDIASUBTYPE_CLJR) as *const GUID,
            mmioFOURCC!('C' as i32, 'L' as i32, 'J' as i32, 'R' as i32) as DWORD,
            8,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_UYVY) as *const GUID,
            mmioFOURCC!('U' as i32, 'Y' as i32, 'V' as i32, 'Y' as i32) as DWORD,
            16,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_YUY2) as *const GUID,
            mmioFOURCC!('Y' as i32, 'U' as i32, 'Y' as i32, '2' as i32) as DWORD,
            16,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_RGB32) as *const GUID,
            BI_RGB,
            32,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_RGB24) as *const GUID,
            BI_RGB,
            24,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_RGB565) as *const GUID,
            BI_BITFIELDS,
            16,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_RGB555) as *const GUID,
            BI_RGB,
            16,
        ),
        (
            core::ptr::addr_of!(MEDIASUBTYPE_RGB8) as *const GUID,
            BI_RGB,
            8,
        ),
    ];

    let filter: *mut avi_decompressor =
        impl_from_strmbase_filter((*iface).filter as *mut strmbase_filter);
    let mut sink_format: *const VIDEOINFOHEADER = core::ptr::null();
    let mut format: *mut VIDEOINFO = core::ptr::null_mut();

    if (*filter).sink.pin.peer.is_null() {
        return VFW_S_NO_MORE_ITEMS;
    }

    sink_format = (*filter).sink.pin.mt.pbFormat as *const VIDEOINFOHEADER;

    memset(
        mt as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<AM_MEDIA_TYPE>() as usize,
    );

    if (index as usize) < ARRAY_SIZE!(formats) as usize {
        /* In theory we could allocate less than this, but gcc generates
         * -Warray-bounds warnings if we access the structure through a
         * VIDEOINFO pointer, even if we only access valid fields. */
        format = CoTaskMemAlloc((core::mem::size_of::<VIDEOINFO>()) as SIZE_T) as *mut VIDEOINFO;
        if format.is_null() {
            return E_OUTOFMEMORY;
        }
        memset(
            format as *mut ::core::ffi::c_void,
            0,
            core::mem::size_of::<VIDEOINFO>() as usize,
        );

        (*format).rcSource = (*sink_format).rcSource;
        (*format).rcTarget = (*sink_format).rcTarget;
        (*format).dwBitRate = (*sink_format).dwBitRate;
        (*format).dwBitErrorRate = (*sink_format).dwBitErrorRate;
        (*format).AvgTimePerFrame = (*sink_format).AvgTimePerFrame;

        (*format).bmiHeader.biSize =
            core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        (*format).bmiHeader.biWidth = (*sink_format).bmiHeader.biWidth;
        (*format).bmiHeader.biHeight = (*sink_format).bmiHeader.biHeight;
        (*format).bmiHeader.biPlanes = (*sink_format).bmiHeader.biPlanes;
        (*format).bmiHeader.biBitCount = formats[index as usize].2;
        (*format).bmiHeader.biCompression = formats[index as usize].1;
        (*format).bmiHeader.biSizeImage = ((*format).bmiHeader.biHeight as ::core::ffi::c_int
            * ((((*format).bmiHeader.biWidth as ::core::ffi::c_int
                * formats[index as usize].2 as ::core::ffi::c_int
                + 31)
                / 8)
                & !(3))) as DWORD;

        if IsEqualGUID!(
            formats[index as usize].0,
            core::ptr::addr_of!(MEDIASUBTYPE_RGB565),
        ) != false
        {
            (*format).__bindgen_anon_1.dwBitMasks[iRED as usize] = 0xf800;
            (*format).__bindgen_anon_1.dwBitMasks[iGREEN as usize] = 0x07e0;
            (*format).__bindgen_anon_1.dwBitMasks[iBLUE as usize] = 0x001f;
            // offsetof(VIDEOINFO, dwBitMasks[3]): the union's offset plus three masks.
            (*mt).cbFormat = (core::mem::offset_of!(VIDEOINFO, __bindgen_anon_1)
                + 3 * core::mem::size_of::<DWORD>()) as ULONG;
        } else {
            (*mt).cbFormat = core::mem::size_of::<VIDEOINFOHEADER>() as ULONG;
        }

        (*mt).majortype = MEDIATYPE_Video;
        (*mt).subtype = *formats[index as usize].0;
        (*mt).bFixedSizeSamples = (TRUE as i32);
        (*mt).lSampleSize = (*format).bmiHeader.biSizeImage;
        (*mt).formattype = FORMAT_VideoInfo;
        (*mt).pbFormat = format as *mut BYTE;

        return S_OK;
    }

    if (index as usize) == ARRAY_SIZE!(formats) as usize {
        // size_t size = (LONG)ICSendMessage(..): the LONG sign-extends, as in C.
        let size: usize = ICDecompressGetFormatSize!(
            (*filter).hvid,
            core::ptr::addr_of!((*sink_format).bmiHeader),
        ) as usize;

        if size == 0 {
            return VFW_S_NO_MORE_ITEMS;
        }

        (*mt).cbFormat = (core::mem::offset_of!(VIDEOINFOHEADER, bmiHeader) + size) as ULONG;
        format = CoTaskMemAlloc(((*mt).cbFormat) as SIZE_T) as *mut VIDEOINFO;
        if format.is_null() {
            return E_OUTOFMEMORY;
        }
        memset(
            format as *mut ::core::ffi::c_void,
            0,
            (*mt).cbFormat as usize,
        );

        (*format).rcSource = (*sink_format).rcSource;
        (*format).rcTarget = (*sink_format).rcTarget;
        (*format).dwBitRate = (*sink_format).dwBitRate;
        (*format).dwBitErrorRate = (*sink_format).dwBitErrorRate;
        (*format).AvgTimePerFrame = (*sink_format).AvgTimePerFrame;

        if ICDecompressGetFormat!(
            (*filter).hvid,
            core::ptr::addr_of!((*sink_format).bmiHeader),
            core::ptr::addr_of_mut!((*format).bmiHeader),
        ) != 0
        {
            CoTaskMemFree(format as *mut ::core::ffi::c_void);
            return VFW_S_NO_MORE_ITEMS;
        }

        (*mt).majortype = MEDIATYPE_Video;
        (*mt).subtype = MEDIATYPE_Video;
        (*mt).subtype.Data1 = (*format).bmiHeader.biCompression;
        (*mt).bFixedSizeSamples = (TRUE as i32);
        (*mt).lSampleSize = (*format).bmiHeader.biSizeImage;
        (*mt).formattype = FORMAT_VideoInfo;
        (*mt).pbFormat = format as *mut BYTE;

        return S_OK;
    }

    return VFW_S_NO_MORE_ITEMS;
}

unsafe extern "system" fn avi_decompressor_source_DecideBufferSize(
    iface: *mut strmbase_source,
    pAlloc: *mut IMemAllocator,
    ppropInputRequest: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let filter: *mut avi_decompressor =
        impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    let mut actual: ALLOCATOR_PROPERTIES = core::mem::zeroed();

    (*filter).output_format = copy_bitmap_header(core::ptr::addr_of_mut!((*iface).pin.mt));
    if (*filter).output_format.is_null() {
        return E_OUTOFMEMORY;
    }

    if (*ppropInputRequest).cbAlign == 0 {
        (*ppropInputRequest).cbAlign = 1;
    }

    if ((*ppropInputRequest).cbBuffer as DWORD) < (*(*filter).output_format).biSizeImage {
        (*ppropInputRequest).cbBuffer = (*(*filter).output_format).biSizeImage as LONG;
    }

    if (*ppropInputRequest).cBuffers == 0 {
        (*ppropInputRequest).cBuffers = 1;
    }

    return IMemAllocator_SetProperties(pAlloc, ppropInputRequest, core::ptr::addr_of_mut!(actual));
}

unsafe extern "C" fn avi_decompressor_source_disconnect(iface: *mut strmbase_source) {
    let mut filter: *mut avi_decompressor =
        impl_from_strmbase_filter((*iface).pin.filter as *mut strmbase_filter);
    free((*filter).output_format as *mut ::core::ffi::c_void);
    (*filter).output_format = ::core::ptr::null_mut::<BITMAPINFOHEADER>();
}

unsafe extern "C" fn impl_from_source_IQualityControl(iface: *mut IQualityControl) -> *mut avi_decompressor {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(avi_decompressor, source_IQualityControl_iface),
    ) as *mut avi_decompressor;
}

unsafe extern "system" fn avi_decompressor_source_qc_QueryInterface(
    iface: *mut IQualityControl,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_source_IQualityControl(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn avi_decompressor_source_qc_AddRef(iface: *mut IQualityControl) -> ULONG {
    let mut filter: *mut avi_decompressor = impl_from_source_IQualityControl(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn avi_decompressor_source_qc_Release(iface: *mut IQualityControl) -> ULONG {
    let filter: *mut avi_decompressor = impl_from_source_IQualityControl(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn avi_decompressor_source_qc_Notify(
    iface: *mut IQualityControl,
    sender: *mut IBaseFilter,
    q: Quality,
) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_source_IQualityControl(iface);

    WINE_TRACE!("filter %p, sender %p, type %#x, proportion %ld, late %s, timestamp %s.\n", filter, sender, q.Type as ::core::ffi::c_uint, q.Proportion, debugstr_time(q.Late), debugstr_time(q.TimeStamp));

    /* can't take the stream CS here, Submarine Titans calls this function from a foreign thread while inside sink_Receive */
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));
    if q.Late > 0 {
        (*filter).late = q.Late + q.TimeStamp;
    } else {
        (*filter).late = -1;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));
    return S_OK;
}
unsafe extern "system" fn avi_decompressor_source_qc_SetSink(iface: *mut IQualityControl, sink: *mut IQualityControl) -> HRESULT {
    let mut filter: *mut avi_decompressor = impl_from_source_IQualityControl(iface);

    return S_OK;
}

unsafe extern "C" fn avi_decompressor_get_pin(iface: *mut strmbase_filter, index: u32) -> *mut strmbase_pin {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter(iface);

    if index == 0 {
        return &raw mut (*filter).sink.pin;
    } else if index == 1 {
        return &raw mut (*filter).source.pin;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn avi_decompressor_destroy(iface: *mut strmbase_filter) {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter(iface);

    if !(*filter).sink.pin.peer.is_null() {
        IPin_Disconnect((*filter).sink.pin.peer);
    }
    IPin_Disconnect(core::ptr::addr_of_mut!((*filter).sink.pin.IPin_iface));

    if !(*filter).source.pin.peer.is_null() {
        IPin_Disconnect((*filter).source.pin.peer);
    }
    IPin_Disconnect(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));

    (*(*filter).late_cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));

    strmbase_sink_cleanup(core::ptr::addr_of_mut!((*filter).sink));
    strmbase_source_cleanup(core::ptr::addr_of_mut!((*filter).source));
    strmbase_passthrough_cleanup(core::ptr::addr_of_mut!((*filter).passthrough));

    strmbase_filter_cleanup(core::ptr::addr_of_mut!((*filter).filter));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn avi_decompressor_init_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter(iface);
    let mut res: LRESULT;
    let mut hr: HRESULT;

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));
    (*filter).late = -(1) as REFERENCE_TIME;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).late_cs));

    res = begin_decompress(filter);
    if res != 0 {
        return E_FAIL;
    }

    hr = IMemAllocator_Commit((*filter).source.pAllocator);
    if hr < (0) as HRESULT {
        ERR!("Failed to commit allocator, hr %#lx.\n", hr);
    }

    return S_OK;
}

unsafe extern "C" fn avi_decompressor_cleanup_stream(iface: *mut strmbase_filter) -> HRESULT {
    let filter: *mut avi_decompressor = impl_from_strmbase_filter(iface);
    let mut res: LRESULT;

    if (*filter).source.pin.peer.is_null() {
        return S_OK;
    }

    IMemAllocator_Decommit((*filter).source.pAllocator);

    if !(*filter).hvid.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!((*filter).filter.stream_cs));
        res = end_decompress(filter);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).filter.stream_cs));
        if res != 0 {
            return E_FAIL;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn avi_dec_create(mut outer: *mut IUnknown, mut out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut avi_decompressor = core::ptr::null_mut::<avi_decompressor>();
    object = calloc(1, (core::mem::size_of::<avi_decompressor>()) as _) as *mut avi_decompressor;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_filter_init(
        core::ptr::addr_of_mut!((*object).filter),
        outer,
        core::ptr::addr_of!(CLSID_AVIDec),
        core::ptr::addr_of!(filter_ops),
    );

    strmbase_sink_init(
        core::ptr::addr_of_mut!((*object).sink),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_1B2EE0077E5A.as_ptr(),
        core::ptr::addr_of!(sink_ops),
        core::ptr::null_mut::<IMemAllocator>(),
    );
    wcscpy(
        core::ptr::addr_of_mut!((*object).sink.pin.name) as *mut wchar_t,
        RUSTCONV_WSTR_0E18F5A828ED.as_ptr(),
    );

    strmbase_source_init(
        core::ptr::addr_of_mut!((*object).source),
        core::ptr::addr_of_mut!((*object).filter),
        RUSTCONV_WSTR_13A789B18D31.as_ptr(),
        core::ptr::addr_of!(source_ops),
    );
    wcscpy(
        core::ptr::addr_of_mut!((*object).source.pin.name) as *mut wchar_t,
        RUSTCONV_WSTR_DF913CA6BD0F.as_ptr(),
    );

    (*object).source_IQualityControl_iface.lpVtbl = core::ptr::addr_of!(source_qc_vtbl);
    strmbase_passthrough_init(
        core::ptr::addr_of_mut!((*object).passthrough),
        core::ptr::addr_of_mut!((*object).source.pin.IPin_iface) as *mut IUnknown,
    );
    ISeekingPassThru_Init(
        core::ptr::addr_of_mut!((*object).passthrough.ISeekingPassThru_iface),
        (FALSE) as BOOL,
        core::ptr::addr_of_mut!((*object).sink.pin.IPin_iface),
    );

    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*object).late_cs),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    // C string concatenation: COMMENT_TOKEN_ECHO____ ": object.late_cs"
    (*(*object).late_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR);

    WINE_TRACE!("Created AVI decompressor %p.\n", object);

    *out = core::ptr::addr_of_mut!((*object).filter.IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from avidec.c by vtbl_gen.py
/// avidec.c:700 `static const IQualityControlVtbl source_qc_vtbl`  (slot order: rust:types_amd64.rs)
pub static source_qc_vtbl: IQualityControlVtbl = IQualityControlVtbl {
    QueryInterface: Some(avi_decompressor_source_qc_QueryInterface),
    AddRef: Some(avi_decompressor_source_qc_AddRef),
    Release: Some(avi_decompressor_source_qc_Release),
    Notify: Some(avi_decompressor_source_qc_Notify),
    SetSink: Some(avi_decompressor_source_qc_SetSink),
};
