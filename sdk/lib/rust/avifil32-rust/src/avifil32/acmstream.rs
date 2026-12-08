use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct IAVIStreamImpl {
    pub IAVIStream_iface: IAVIStream,
    pub ref_: LONG,
    pub pStream: PAVISTREAM,
    pub sInfo: AVISTREAMINFOW,
    pub has: HACMSTREAM,
    pub lpInFormat: LPWAVEFORMATEX,
    pub cbInFormat: LONG,
    pub lpOutFormat: LPWAVEFORMATEX,
    pub cbOutFormat: LONG,
    pub acmStreamHdr: ACMSTREAMHEADER,
}
unsafe extern "C" fn AVIFILE_OpenCompressor(This: *mut IAVIStreamImpl) -> HRESULT {
    let mut hr: HRESULT;

    assert!(!This.is_null());
    assert!(!(*This).pStream.is_null());

    if !(*This).has.is_null() {
        return (AVIERR_OK) as HRESULT;
    }

    if (*This).lpInFormat.is_null() {
        hr = AVIStreamFormatSize(
            (*This).pStream,
            (*This).sInfo.dwStart,
            &raw mut (*This).cbInFormat,
        );
        if hr < 0 {
            return hr;
        }
        (*This).lpInFormat = malloc((*This).cbInFormat as size_t) as LPWAVEFORMATEX;
        if (*This).lpInFormat.is_null() {
            return AVIERR_MEMORY;
        }

        hr = IAVIStream_ReadFormat(
            (*This).pStream,
            (*This).sInfo.dwStart,
            (*This).lpInFormat as LPVOID,
            &raw mut (*This).cbInFormat,
        );
        if hr < 0 {
            return hr;
        }

        if (*This).lpOutFormat.is_null() {
            (*This).cbOutFormat = core::mem::size_of::<WAVEFORMATEX>() as LONG;
            (*This).lpOutFormat =
                malloc((*This).cbOutFormat as size_t) as LPWAVEFORMATEX;
            if (*This).lpOutFormat.is_null() {
                return AVIERR_MEMORY;
            }

            (*(*This).lpOutFormat).wFormatTag = WAVE_FORMAT_PCM as WORD;
            if acmFormatSuggest(
                core::ptr::null_mut::<HACMDRIVER__>(),
                (*This).lpInFormat as PWAVEFORMATEX,
                (*This).lpOutFormat as PWAVEFORMATEX,
                (*This).cbOutFormat as DWORD,
                ACM_FORMATSUGGESTF_WFORMATTAG as DWORD,
            ) as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_NOCOMPRESSOR;
            }
        }
    } else if (*This).lpOutFormat.is_null() {
        return AVIERR_ERROR;
    }

    if acmStreamOpen(
        &raw mut (*This).has,
        core::ptr::null_mut::<HACMDRIVER__>(),
        (*This).lpInFormat as PWAVEFORMATEX,
        (*This).lpOutFormat as PWAVEFORMATEX,
        core::ptr::null_mut::<_WAVEFILTER>(),
        0 as DWORD_PTR,
        0 as DWORD_PTR,
        ACM_STREAMOPENF_NONREALTIME as DWORD,
    ) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_NOCOMPRESSOR;
    }

    (*This).sInfo.dwSampleSize = (*(*This).lpOutFormat).nBlockAlign as DWORD;
    (*This).sInfo.dwScale = (*(*This).lpOutFormat).nBlockAlign as DWORD;
    (*This).sInfo.dwRate = (*(*This).lpOutFormat).nAvgBytesPerSec;
    (*This).sInfo.dwQuality = ICQUALITY_DEFAULT as DWORD;
    SetRectEmpty(&raw mut (*This).sInfo.rcFrame);

    {
        let mut __bytes: DWORD = 0;
        acmStreamSize(
            (*This).has,
            (*This).sInfo.dwStart.wrapping_mul((*(*This).lpInFormat).nBlockAlign as DWORD),
            &raw mut __bytes,
            ACM_STREAMSIZEF_SOURCE as DWORD,
        );
        (*This).sInfo.dwStart = __bytes.wrapping_div((*(*This).lpOutFormat).nBlockAlign as DWORD);
    }
    {
        let mut __bytes: DWORD = 0;
        acmStreamSize(
            (*This).has,
            (*This).sInfo.dwLength.wrapping_mul((*(*This).lpInFormat).nBlockAlign as DWORD),
            &raw mut __bytes,
            ACM_STREAMSIZEF_SOURCE as DWORD,
        );
        (*This).sInfo.dwLength = __bytes.wrapping_div((*(*This).lpOutFormat).nBlockAlign as DWORD);
    }
    {
        let mut __bytes: DWORD = 0;
        acmStreamSize(
            (*This).has,
            (*This)
                .sInfo
                .dwSuggestedBufferSize
                .wrapping_mul((*(*This).lpInFormat).nBlockAlign as DWORD),
            &raw mut __bytes,
            ACM_STREAMSIZEF_SOURCE as DWORD,
        );
        (*This).sInfo.dwSuggestedBufferSize =
            __bytes.wrapping_div((*(*This).lpOutFormat).nBlockAlign as DWORD);
    }

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn impl_from_IAVIStream(iface: *mut IAVIStream) -> *mut IAVIStreamImpl {
    let offset = core::mem::offset_of!(IAVIStreamImpl, IAVIStream_iface) as usize;
    (iface as usize).wrapping_sub(offset) as *mut IAVIStreamImpl
}

unsafe extern "system" fn ACMStream_fnQueryInterface(iface: *mut IAVIStream, refiid: REFIID, obj: *mut LPVOID) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), refiid) != false ||
        IsEqualGUID!(core::ptr::addr_of!(IID_IAVIStream), refiid) != false {
        *obj = core::ptr::addr_of_mut!((*This).IAVIStream_iface) as LPVOID;
        IAVIStream_AddRef(iface);

        return S_OK;
    }

    OLE_E_ENUM_NOMORE
}
unsafe extern "system" fn ACMStream_fnAddRef(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;
    if !(*This).pStream.is_null() {
        IAVIStream_AddRef((*This).pStream);
    }
    ref_
}
unsafe extern "system" fn ACMStream_fnRelease(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        if !(*This).has.is_null() {
            if ((*This).acmStreamHdr.fdwStatus & ACMSTREAMHEADER_STATUSF_PREPARED) != 0 {
                acmStreamUnprepareHeader((*This).has, core::ptr::addr_of_mut!((*This).acmStreamHdr), 0);
            }
            acmStreamClose((*This).has, 0);
            (*This).has = core::ptr::null_mut();
        }
        free((*This).acmStreamHdr.pbSrc as *mut core::ffi::c_void);
        (*This).acmStreamHdr.pbSrc = core::ptr::null_mut();
        free((*This).acmStreamHdr.pbDst as *mut core::ffi::c_void);
        (*This).acmStreamHdr.pbDst = core::ptr::null_mut();
        if !(*This).lpInFormat.is_null() {
            free((*This).lpInFormat as *mut core::ffi::c_void);
            (*This).lpInFormat = core::ptr::null_mut();
            (*This).cbInFormat = 0;
        }
        if !(*This).lpOutFormat.is_null() {
            free((*This).lpOutFormat as *mut core::ffi::c_void);
            (*This).lpOutFormat = core::ptr::null_mut();
            (*This).cbOutFormat = 0;
        }
        if !(*This).pStream.is_null() {
            IAVIStream_Release((*This).pStream);
            (*This).pStream = core::ptr::null_mut();
        }
        free(This as *mut core::ffi::c_void);

        return 0;
    }

    if !(*This).pStream.is_null() {
        IAVIStream_Release((*This).pStream);
    }

    ref_0
}

unsafe extern "system" fn ACMStream_fnCreate(iface: *mut IAVIStream, mut lParam1: LPARAM, mut lParam2: LPARAM) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if (lParam1 as LPVOID) != core::ptr::null_mut() && (*(lParam1 as LPAVICOMPRESSOPTIONS)).fccType == streamtypeAUDIO {
        let tmp: LPARAM = lParam1;

        lParam1 = lParam2;
        lParam2 = tmp;
    }

    if (lParam1 as LPVOID) == core::ptr::null_mut() {
        return AVIERR_BADPARAM;
    }

    IAVIStream_Info(lParam1 as PAVISTREAM, &raw mut (*This).sInfo, core::mem::size_of::<AVISTREAMINFOW>() as LONG);
    if (*This).sInfo.fccType != streamtypeAUDIO {
        return AVIERR_ERROR;
    }

    (*This).sInfo.fccHandler = 0;

    if (lParam2 as LPVOID) != core::ptr::null_mut() {
        if (*(lParam2 as LPAVICOMPRESSOPTIONS)).fccType == streamtypeAUDIO {
            lParam2 = (*(lParam2 as LPAVICOMPRESSOPTIONS)).lpFormat as LPARAM;
        }

        if (*(lParam2 as LPWAVEFORMATEX)).wFormatTag != (WAVE_FORMAT_PCM as WORD) {
            (*This).cbOutFormat = (core::mem::size_of::<WAVEFORMATEX>() + (*(lParam2 as LPWAVEFORMATEX)).cbSize as usize) as LONG;
        } else {
            (*This).cbOutFormat = (core::mem::size_of::<WAVEFORMATEX>()) as LONG;
        }

        (*This).lpOutFormat = malloc((*This).cbOutFormat as usize) as LPWAVEFORMATEX;
        if (*This).lpOutFormat.is_null() {
            return AVIERR_MEMORY;
        }

        memcpy((*This).lpOutFormat as *mut core::ffi::c_void, lParam2 as LPVOID as *const core::ffi::c_void, (*This).cbOutFormat as usize);
    } else {
        (*This).lpOutFormat = core::ptr::null_mut();
        (*This).cbOutFormat = 0;
    }

    (*This).pStream = lParam1 as PAVISTREAM;
    IAVIStream_AddRef((*This).pStream as *mut IAVIStream);

    (AVIERR_OK as LONG)
}

unsafe extern "system" fn ACMStream_fnInfo(iface: *mut IAVIStream, psi: LPAVISTREAMINFOW, size: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if psi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    if (*This).has.is_null() {
        let hr: HRESULT = AVIFILE_OpenCompressor(This);

        if hr < 0 {
            return hr;
        }
    }

    memcpy(
        psi as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).sInfo) as *const core::ffi::c_void,
        min(size, core::mem::size_of::<AVISTREAMINFOW>() as LONG) as usize,
    );

    if size < core::mem::size_of::<AVISTREAMINFOW>() as LONG {
        return AVIERR_BUFFERTOOSMALL;
    }
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn ACMStream_fnFindSample(iface: *mut IAVIStream, mut pos: LONG, mut flags: LONG) -> LONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if (flags & (FIND_FROM_START as LONG)) != 0 {
        pos = (*This).sInfo.dwStart as LONG;
        flags &= !(FIND_FROM_START | FIND_PREV);
        flags |= FIND_NEXT as LONG;
    }

    CONVERT_THIS_to_STREAM_i32(This, &raw mut pos);

    pos = IAVIStream_FindSample((*This).pStream, pos, flags);

    if pos != -(1 as LONG) {
        if (flags & (FIND_RET as LONG)) == (0 as LONG) {
            CONVERT_STREAM_to_THIS_i32(This, &raw mut pos);
        }
    }

    pos
}

unsafe extern "system" fn ACMStream_fnReadFormat(
    iface: *mut IAVIStream,
    pos: LONG,
    format: LPVOID,
    formatsize: *mut LONG,
) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if formatsize.is_null() {
        return AVIERR_BADPARAM;
    }

    if (*This).has.is_null() {
        let hr: HRESULT = AVIFILE_OpenCompressor(This);

        if hr < 0 {
            return hr;
        }
    }

    if format.is_null() || *formatsize <= 0 {
        *formatsize = (*This).cbOutFormat;

        return (AVIERR_OK as LONG);
    }

    memcpy(
        format as *mut core::ffi::c_void,
        (*This).lpOutFormat as *const core::ffi::c_void,
        min(*formatsize, (*This).cbOutFormat) as usize,
    );
    if *formatsize < (*This).cbOutFormat {
        *formatsize = (*This).cbOutFormat;
        return AVIERR_BUFFERTOOSMALL;
    }

    *formatsize = (*This).cbOutFormat;
    return AVIERR_OK;
}

unsafe extern "system" fn ACMStream_fnSetFormat(iface: *mut IAVIStream, mut pos: LONG, format: LPVOID, formatsize: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut hr: HRESULT;

    if format.is_null() || formatsize <= 0 {
        return AVIERR_BADPARAM;
    }

    if !(*This).lpInFormat.is_null() {
        if (*This).cbInFormat != formatsize
            || memcmp(
                format as *const core::ffi::c_void,
                (*This).lpInFormat as *const core::ffi::c_void,
                formatsize as usize,
            ) != 0
        {
            return AVIERR_UNSUPPORTED;
        }
        return (AVIERR_OK as LONG);
    }

    if ((*This).sInfo.dwCaps & AVIFILECAPS_CANWRITE) == (0 as DWORD) {
        return AVIERR_READONLY;
    }

    (*This).lpInFormat = malloc(formatsize as usize) as LPWAVEFORMATEX;
    if (*This).lpInFormat.is_null() {
        return AVIERR_MEMORY;
    }
    (*This).cbInFormat = formatsize;
    memcpy(
        (*This).lpInFormat as *mut core::ffi::c_void,
        format as *const core::ffi::c_void,
        formatsize as usize,
    );

    hr = AVIFILE_OpenCompressor(This);
    if hr < 0 {
        return hr;
    }

    let mut __bytes: DWORD = 0;
    acmStreamSize(
        (*This).has,
        (pos * (*(*This).lpOutFormat).nBlockAlign as LONG) as DWORD,
        &raw mut __bytes,
        ACM_STREAMSIZEF_DESTINATION as DWORD,
    );
    pos = (__bytes / ((*(*This).lpInFormat).nBlockAlign as DWORD)) as LONG;

    IAVIStream_SetFormat(
        (*This).pStream,
        pos,
        (*This).lpOutFormat as LPVOID,
        (*This).cbOutFormat,
    )
}

unsafe extern "system" fn ACMStream_fnRead(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG, buffer: LPVOID, buffersize: LONG, bytesread: LPLONG, samplesread: LPLONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;
    if !bytesread.is_null() {
        *bytesread = 0;
    }
    if !samplesread.is_null() {
        *samplesread = 0;
    }
    if (*This).has.is_null() {
        hr = AVIFILE_OpenCompressor(This);
        if hr < 0 {
            return hr;
        }
    }
    if (*This).cbInFormat == (*This).cbOutFormat
        && memcmp(
            (*This).lpInFormat as *const core::ffi::c_void,
            (*This).lpOutFormat as *const core::ffi::c_void,
            (*This).cbInFormat as usize,
        ) == 0
    {
        return IAVIStream_Read((*This).pStream, start, samples, buffer, buffersize, bytesread, samplesread);
    }
    if samples == -1 {
        samples = buffersize / (*(*This).lpOutFormat).nBlockAlign as LONG;
    }
    if samples * (*(*This).lpOutFormat).nBlockAlign as LONG > buffersize {
        samples = buffersize / (*(*This).lpOutFormat).nBlockAlign as LONG;
    }
    if buffer.is_null() || buffersize <= 0 || samples == 0 {
        if bytesread.is_null() && samplesread.is_null() {
            return AVIERR_BADPARAM;
        }
        if !bytesread.is_null() {
            *bytesread = samples * (*(*This).lpOutFormat).nBlockAlign as LONG;
        }
        if !samplesread.is_null() {
            *samplesread = samples;
        }
        return (AVIERR_OK as LONG);
    }
    let mut __bytes: DWORD = 0;
    acmStreamSize(
        (*This).has,
        (start * (*(*This).lpOutFormat).nBlockAlign as LONG) as DWORD,
        core::ptr::addr_of_mut!(__bytes),
        ACM_STREAMSIZEF_DESTINATION as DWORD,
    );
    start = (__bytes / (*(*This).lpInFormat).nBlockAlign as DWORD) as LONG;
    size = (samples * (*(*This).lpInFormat).nBlockAlign as LONG) as DWORD;
    if !(*This).acmStreamHdr.pbDst.is_null() {
        free((*This).acmStreamHdr.pbDst as *mut core::ffi::c_void);
        (*This).acmStreamHdr.pbDst = core::ptr::null_mut();
        (*This).acmStreamHdr.dwDstUser = 0;
    }
    if (*This).acmStreamHdr.pbSrc.is_null() || (*This).acmStreamHdr.dwSrcUser < size as DWORD_PTR {
        (*This).acmStreamHdr.pbSrc = realloc(
            (*This).acmStreamHdr.pbSrc as *mut core::ffi::c_void,
            size as usize,
        ) as LPBYTE;
        if (*This).acmStreamHdr.pbSrc.is_null() {
            return AVIERR_MEMORY;
        }
        (*This).acmStreamHdr.dwSrcUser = size as DWORD_PTR;
    }
    (*This).acmStreamHdr.cbStruct = core::mem::size_of::<ACMSTREAMHEADER>() as DWORD;
    (*This).acmStreamHdr.cbSrcLengthUsed = 0;
    (*This).acmStreamHdr.cbDstLengthUsed = 0;
    (*This).acmStreamHdr.cbSrcLength = size;
    hr = IAVIStream_Read(
        (*This).pStream,
        start,
        -1,
        (*This).acmStreamHdr.pbSrc as LPVOID,
        (*This).acmStreamHdr.cbSrcLength as LONG,
        core::ptr::addr_of_mut!((*This).acmStreamHdr.cbSrcLength) as LPLONG,
        core::ptr::null_mut(),
    );
    if hr < 0 || (*This).acmStreamHdr.cbSrcLength == 0 {
        return hr;
    }
    (*This).acmStreamHdr.pbDst = buffer as LPBYTE;
    (*This).acmStreamHdr.cbDstLength = buffersize as DWORD;
    if (*This).acmStreamHdr.fdwStatus & ACMSTREAMHEADER_STATUSF_PREPARED == 0 {
        if acmStreamPrepareHeader(
            (*This).has,
            core::ptr::addr_of_mut!((*This).acmStreamHdr),
            0,
        ) != (S_OK as DWORD)
        {
            (*This).acmStreamHdr.pbDst = core::ptr::null_mut();
            (*This).acmStreamHdr.cbDstLength = 0;
            return AVIERR_COMPRESSOR;
        }
    }
    if acmStreamConvert(
        (*This).has,
        core::ptr::addr_of_mut!((*This).acmStreamHdr),
        0,
    ) != (S_OK as DWORD)
    {
        hr = AVIERR_COMPRESSOR;
    }
    (*This).acmStreamHdr.pbDst = core::ptr::null_mut();
    (*This).acmStreamHdr.cbDstLength = 0;
    if !bytesread.is_null() {
        *bytesread = (*This).acmStreamHdr.cbDstLengthUsed as LONG;
    }
    if !samplesread.is_null() {
        *samplesread = ((*This).acmStreamHdr.cbDstLengthUsed / (*(*This).lpOutFormat).nBlockAlign as DWORD) as LONG;
    }
    hr
}

unsafe extern "system" fn ACMStream_fnWrite(iface: *mut IAVIStream, mut start: LONG, samples: LONG, buffer: LPVOID, buffersize: LONG, flags: DWORD, sampwritten: LPLONG, byteswritten: LPLONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut hr: HRESULT = 0;
    let mut size: ULONG = 0;

    if !sampwritten.is_null() {
        *sampwritten = 0;
    }
    if !byteswritten.is_null() {
        *byteswritten = 0;
    }

    if buffer.is_null() && (buffersize > 0 || samples > 0) {
        return AVIERR_BADPARAM;
    }

    if ((*This).sInfo.dwCaps & AVIFILECAPS_CANWRITE) == 0 {
        return AVIERR_READONLY;
    }

    if (*This).has.is_null() {
        return AVIERR_NOCOMPRESSOR;
    }

    size = buffersize as ULONG;
    CONVERT_THIS_to_STREAM_u32(This, &raw mut size);
    CONVERT_THIS_to_STREAM_u32(This, &raw mut start);

    if size == 0 {
        return IAVIStream_Write((*This).pStream, -1, samples, buffer, size as LONG,
            flags, sampwritten, byteswritten);
    }

    if !(*This).acmStreamHdr.pbSrc.is_null() {
        free((*This).acmStreamHdr.pbSrc as *mut core::ffi::c_void);
        (*This).acmStreamHdr.pbSrc = core::ptr::null_mut();
        (*This).acmStreamHdr.dwSrcUser = 0;
    }

    if (*This).acmStreamHdr.pbDst.is_null() || (*This).acmStreamHdr.dwDstUser < size as DWORD_PTR {
        (*This).acmStreamHdr.pbDst = realloc(
            (*This).acmStreamHdr.pbDst as *mut core::ffi::c_void,
            size as usize,
        ) as LPBYTE;
        if (*This).acmStreamHdr.pbDst.is_null() {
            return AVIERR_MEMORY;
        }
        (*This).acmStreamHdr.dwDstUser = size as DWORD_PTR;
    }
    (*This).acmStreamHdr.cbStruct = core::mem::size_of::<ACMSTREAMHEADER>() as DWORD;
    (*This).acmStreamHdr.cbSrcLengthUsed = 0;
    (*This).acmStreamHdr.cbDstLengthUsed = 0;
    (*This).acmStreamHdr.cbDstLength = (*This).acmStreamHdr.dwDstUser as DWORD;

    (*This).acmStreamHdr.pbSrc = buffer as LPBYTE;
    (*This).acmStreamHdr.cbSrcLength = buffersize as DWORD;
    if ((*This).acmStreamHdr.fdwStatus & ACMSTREAMHEADER_STATUSF_PREPARED) == 0 {
        if acmStreamPrepareHeader((*This).has, &raw mut (*This).acmStreamHdr, 0) != (S_OK as DWORD) {
            (*This).acmStreamHdr.pbSrc = core::ptr::null_mut();
            (*This).acmStreamHdr.cbSrcLength = 0;
            return AVIERR_COMPRESSOR;
        }
    }

    if acmStreamConvert((*This).has, &raw mut (*This).acmStreamHdr, 0) != (S_OK as DWORD) {
        hr = AVIERR_COMPRESSOR;
    } else {
        hr = (AVIERR_OK) as HRESULT;
    }

    (*This).acmStreamHdr.pbSrc = core::ptr::null_mut();
    (*This).acmStreamHdr.cbSrcLength = 0;

    if hr < 0 {
        return hr;
    }

    IAVIStream_Write((*This).pStream, -1,
        (*This).acmStreamHdr.cbDstLengthUsed.wrapping_div((*(*This).lpOutFormat).nBlockAlign as DWORD) as LONG,
        (*This).acmStreamHdr.pbDst as LPVOID,
        (*This).acmStreamHdr.cbDstLengthUsed as LONG,
        flags, sampwritten, byteswritten)
}
unsafe extern "system" fn ACMStream_fnDelete(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    if start < 0 || samples < 0 {
        return AVIERR_BADPARAM;
    }
    if ((start + samples) as DWORD) < (*This).sInfo.dwStart {
        return (AVIERR_OK as LONG);
    }
    if start as DWORD > (*This).sInfo.dwLength {
        return AVIERR_OK;
    }
    if ((*This).sInfo.dwCaps & AVIFILECAPS_CANWRITE) == 0 {
        return AVIERR_READONLY;
    }
    if (*This).has.is_null() {
        return AVIERR_NOCOMPRESSOR;
    }
    let mut __bytes: DWORD = 0;
    acmStreamSize(
        (*This).has,
        (start * (*(*This).lpOutFormat).nBlockAlign as LONG) as DWORD,
        &raw mut __bytes,
        ACM_STREAMSIZEF_DESTINATION as DWORD,
    );
    start = __bytes.wrapping_div((*(*This).lpInFormat).nBlockAlign as DWORD) as LONG;
    let mut __bytes_0: DWORD = 0;
    acmStreamSize(
        (*This).has,
        (samples * (*(*This).lpOutFormat).nBlockAlign as LONG) as DWORD,
        &raw mut __bytes_0,
        ACM_STREAMSIZEF_DESTINATION as DWORD,
    );
    samples = __bytes_0.wrapping_div((*(*This).lpInFormat).nBlockAlign as DWORD) as LONG;
    IAVIStream_Delete((*This).pStream, start, samples)
}

unsafe extern "system" fn ACMStream_fnReadData(iface: *mut IAVIStream, fcc: DWORD, lp: LPVOID, lpread: LPLONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    assert!(!(*This).pStream.is_null());

    return IAVIStream_ReadData((*This).pStream, fcc, lp, lpread);
}

unsafe extern "system" fn ACMStream_fnWriteData(iface: *mut IAVIStream, fcc: DWORD, lp: LPVOID, size: LONG) -> HRESULT {
    let mut This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    assert!((*This).pStream != core::ptr::null_mut());

    return IAVIStream_WriteData((*This).pStream, fcc, lp, size);
}
unsafe extern "system" fn ACMStream_fnSetInfo(
    iface: *mut IAVIStream,
    info: LPAVISTREAMINFOW,
    infolen: LONG,
) -> HRESULT {
    // FIXME("(%p,%p,%ld): stub\n", iface, info, infolen);
    E_FAIL
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_CreateACMStream(riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut pstream: *mut IAVIStreamImpl;
    let mut hr: HRESULT;

    assert!(!riid.is_null() && !ppv.is_null());

    *ppv = core::ptr::null_mut();

    pstream = calloc(1, (::core::mem::size_of::<IAVIStreamImpl>() as size_t) as _) as *mut IAVIStreamImpl;
    if pstream.is_null() {
        return AVIERR_MEMORY;
    }

    (*pstream).IAVIStream_iface.lpVtbl = &raw const iacmst as *const IAVIStreamVtbl;

    hr = IAVIStream_QueryInterface(core::ptr::addr_of_mut!((*pstream).IAVIStream_iface), riid, ppv);
    if hr < 0 {
        free(pstream as *mut core::ffi::c_void);
    }

    return hr;
}

// COM vtable tables — generated from acmstream.c by vtbl_gen.py
/// acmstream.c:681 `static const IAVIStreamVtbl iacmst`  (slot order: rust:types_amd64.rs)
pub static iacmst: IAVIStreamVtbl = IAVIStreamVtbl {
    QueryInterface: Some(ACMStream_fnQueryInterface),
    AddRef: Some(ACMStream_fnAddRef),
    Release: Some(ACMStream_fnRelease),
    Create: Some(ACMStream_fnCreate),
    Info: Some(ACMStream_fnInfo),
    FindSample: Some(ACMStream_fnFindSample),
    ReadFormat: Some(ACMStream_fnReadFormat),
    SetFormat: Some(ACMStream_fnSetFormat),
    Read: Some(ACMStream_fnRead),
    Write: Some(ACMStream_fnWrite),
    Delete: Some(ACMStream_fnDelete),
    ReadData: Some(ACMStream_fnReadData),
    WriteData: Some(ACMStream_fnWriteData),
    SetInfo: Some(ACMStream_fnSetInfo),
};

// acmstream.c CONVERT_STREAM_to_THIS / CONVERT_THIS_to_STREAM: `This` is implicit in the C macro, so it is
// an argument here. Two widths because the C sites pass an int (pos) or a DWORD (size/start).
#[inline]
pub unsafe fn CONVERT_STREAM_to_THIS_i32(This: *mut IAVIStreamImpl, a: *mut LONG) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpInFormat).nBlockAlign as LONG) as DWORD, &raw mut bytes, ACM_STREAMSIZEF_SOURCE);
    *a = (bytes / (*(*This).lpOutFormat).nBlockAlign as DWORD) as LONG;
}
#[inline]
pub unsafe fn CONVERT_THIS_to_STREAM_i32(This: *mut IAVIStreamImpl, a: *mut LONG) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpOutFormat).nBlockAlign as LONG) as DWORD, &raw mut bytes, ACM_STREAMSIZEF_DESTINATION);
    *a = (bytes / (*(*This).lpInFormat).nBlockAlign as DWORD) as LONG;
}
#[inline]
pub unsafe fn CONVERT_STREAM_to_THIS_u32(This: *mut IAVIStreamImpl, a: *mut DWORD) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpInFormat).nBlockAlign as DWORD), &raw mut bytes, ACM_STREAMSIZEF_SOURCE);
    *a = bytes / (*(*This).lpOutFormat).nBlockAlign as DWORD;
}
#[inline]
pub unsafe fn CONVERT_THIS_to_STREAM_u32(This: *mut IAVIStreamImpl, a: *mut DWORD) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpOutFormat).nBlockAlign as DWORD), &raw mut bytes, ACM_STREAMSIZEF_DESTINATION);
    *a = bytes / (*(*This).lpInFormat).nBlockAlign as DWORD;
}
