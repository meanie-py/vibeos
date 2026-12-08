use crate::avifil32::api::AVIStreamGetFrame;
use crate::avifil32::api::AVIStreamGetFrameClose;
use crate::avifil32::api::AVIStreamGetFrameOpen;
use crate::avifil32::api::AVIStreamReadFormat;
use crate::avifil32::api::AVIStreamStart;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IEditStreamInternal: GUID = _GUID {
    Data1: 0x2000a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[repr(C)]
pub struct _EditStreamTable {
    pub pStream: PAVISTREAM,
    pub dwStart: DWORD,
    pub dwLength: DWORD,
}
pub type EditStreamTable = _EditStreamTable;

#[repr(C)]
pub struct _IAVIEditStreamImpl {
    pub IAVIEditStream_iface: IAVIEditStream,
    pub IAVIStream_iface: IAVIStream,
    pub ref_: LONG,
    pub sInfo: AVISTREAMINFOW,
    pub pStreams: *mut EditStreamTable,
    pub nStreams: DWORD,
    pub nTableSize: DWORD,
    pub bDecompress: BOOL,
    pub pCurStream: PAVISTREAM,
    pub pg: PGETFRAME,
    pub lpFrame: LPBITMAPINFOHEADER,
}
pub type IAVIEditStreamImpl = _IAVIEditStreamImpl;
pub type PIAVIEditStreamImpl = *mut IAVIEditStreamImpl;
unsafe extern "C" fn impl_from_IAVIEditStream(iface: *mut IAVIEditStream) -> *mut IAVIEditStreamImpl {
    CONTAINING_RECORD!(iface, IAVIEditStreamImpl, IAVIEditStream_iface)
}
unsafe extern "C" fn impl_from_IAVIStream(iface: *mut IAVIStream) -> *mut IAVIEditStreamImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(IAVIEditStreamImpl, IAVIStream_iface)) as *mut IAVIEditStreamImpl
}
unsafe extern "C" fn AVIFILE_FindStreamInTable(
    This: *mut IAVIEditStreamImpl,
    mut pos: DWORD,
    ppStream: *mut PAVISTREAM,
    streamPos: *mut DWORD,
    streamNr: *mut DWORD,
    bFindSample: BOOL,
) -> HRESULT {
    let mut n: DWORD;

    if pos < (*This).sInfo.dwStart {
        return AVIERR_BADPARAM;
    }

    pos = pos.wrapping_sub((*This).sInfo.dwStart);
    n = 0;
    while n < (*This).nStreams {
        let entry = (*This).pStreams.add(n as usize);
        if pos < (*entry).dwLength {
            *ppStream = (*entry).pStream;
            *streamPos = (*entry).dwStart.wrapping_add(pos);
            if !streamNr.is_null() {
                *streamNr = n;
            }
            return (AVIERR_OK as LONG);
        }
        pos = pos.wrapping_sub((*entry).dwLength);
        n = n.wrapping_add(1);
    }
    if pos == 0 && bFindSample != 0 {
        n = n.wrapping_sub(1);
        *ppStream = (*(*This).pStreams.add(n as usize)).pStream;
        *streamPos = EditStreamEnd(This, n);
        if !streamNr.is_null() {
            *streamNr = n;
        }
        return AVIERR_OK;
    } else {
        *ppStream = core::ptr::null_mut();
        *streamPos = 0;
        if !streamNr.is_null() {
            *streamNr = 0;
        }
        return AVIERR_BADPARAM;
    }
}
unsafe extern "C" fn AVIFILE_ReadFrame(This: *mut IAVIEditStreamImpl, pstream: PAVISTREAM, pos: LONG) -> LPVOID {
    let mut pg: PGETFRAME;
    if pstream.is_null() {
        return core::ptr::null_mut();
    }
    if (*This).pCurStream != pstream {
        pg = AVIStreamGetFrameOpen(pstream, core::ptr::null_mut());
        if pg.is_null() {
            return core::ptr::null_mut();
        }
        if !(*This).pg.is_null() {
            if IGetFrame_SetFormat(pg, (*This).lpFrame, core::ptr::null_mut(), 0, 0, -1, -1) != S_OK {
                AVIStreamGetFrameClose(pg);
                ERR!(b": IGetFrame_SetFormat failed\n\0".as_ptr() as PCHAR);
                return core::ptr::null_mut();
            }
            AVIStreamGetFrameClose((*This).pg);
        }
        (*This).pg = pg;
        (*This).pCurStream = pstream;
    }

    (*This).lpFrame = AVIStreamGetFrame((*This).pg, pos) as LPBITMAPINFOHEADER;
    if !(*This).lpFrame.is_null() {
        (*(*This).lpFrame).biSizeImage;
        (*This).sInfo.dwSuggestedBufferSize = (*(*This).lpFrame).biSizeImage;
    }

    (*This).lpFrame as LPVOID
}
unsafe extern "C" fn AVIFILE_RemoveStream(This: *mut IAVIEditStreamImpl, nr: DWORD) -> HRESULT {
    assert!(!This.is_null());
    assert!(nr < (*This).nStreams);

    IAVIStream_Release((*(*This).pStreams.offset(nr as isize)).pStream);
    (*This).nStreams = (*This).nStreams.wrapping_sub(1);
    if nr < (*This).nStreams {
        memmove(
            (*This).pStreams.offset(nr as isize) as *mut core::ffi::c_void,
            (*This).pStreams.offset((nr + 1) as isize) as *const core::ffi::c_void,
            (((*This).nStreams - nr) as usize)
                * ::core::mem::size_of_val(&*(*This).pStreams.offset(0 as isize)),
        );
    }
    (*(*This).pStreams.offset((*This).nStreams as isize)).pStream = core::ptr::null_mut();
    (*(*This).pStreams.offset((*This).nStreams as isize)).dwStart = 0;
    (*(*This).pStreams.offset((*This).nStreams as isize)).dwLength = 0;

    if 0 < nr
        && 0 < (*This).nStreams
        && (*(*This).pStreams.offset((nr - 1) as isize)).pStream
            == (*(*This).pStreams.offset(nr as isize)).pStream
    {
        if EditStreamEnd(This, nr - 1)
            == (*(*This).pStreams.offset(nr as isize)).dwStart
        {
            (*(*This).pStreams.offset((nr - 1) as isize)).dwLength +=
                (*(*This).pStreams.offset(nr as isize)).dwLength;
            return AVIFILE_RemoveStream(This, nr);
        }
    }

    AVIERR_OK as HRESULT
}
unsafe extern "C" fn AVIFILE_FormatsEqual(avi1: PAVISTREAM, avi2: PAVISTREAM) -> BOOL {
    let mut fmt1: LPVOID = core::ptr::null_mut();
    let mut fmt2: LPVOID = core::ptr::null_mut();
    let mut size1: LONG = 0;
    let mut size2: LONG = 0;
    let mut start1: LONG = 0;
    let mut start2: LONG = 0;
    let mut status: BOOL = (FALSE) as BOOL;

    assert!(!avi1.is_null() && !avi2.is_null());

    start1 = AVIStreamStart(avi1);
    start2 = AVIStreamStart(avi2);
    if (AVIStreamFormatSize(avi1, start1, &raw mut size1)) < 0 {
        return (FALSE) as BOOL;
    }
    if (AVIStreamFormatSize(avi2, start2, &raw mut size2)) < 0 {
        return (FALSE) as BOOL;
    }
    if size1 != size2 {
        return (FALSE) as BOOL;
    }

    fmt1 = malloc(size1 as usize) as LPVOID;
    if fmt1.is_null() {
        return (FALSE) as BOOL;
    }
    if (AVIStreamReadFormat(avi1, start1, fmt1, &raw mut size1)) >= 0 {
        fmt2 = malloc(size1 as usize) as LPVOID;
        if !fmt2.is_null() {
            if (AVIStreamReadFormat(avi2, start2, fmt2, &raw mut size1)) >= 0 {
                status = (memcmp(
                    fmt1 as *const core::ffi::c_void,
                    fmt2 as *const core::ffi::c_void,
                    size1 as usize,
                ) == 0) as BOOL;
            }
        }
    }

    free(fmt2 as *mut core::ffi::c_void);
    free(fmt1 as *mut core::ffi::c_void);

    status
}

unsafe extern "system" fn IAVIEditStream_fnQueryInterface(iface: *mut IAVIEditStream, refiid: REFIID, obj: *mut LPVOID) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, refiid) != false
        || IsEqualGUID!(&raw const IID_IAVIEditStream, refiid) != false
        || IsEqualGUID!(&raw const IID_IEditStreamInternal, refiid) != false
    {
        *obj = iface as LPVOID;
        IAVIEditStream_AddRef(iface);

        return S_OK;
    } else if IsEqualGUID!(&raw const IID_IAVIStream, refiid) != false {
        *obj = core::ptr::addr_of_mut!((*This).IAVIStream_iface) as LPVOID;
        IAVIEditStream_AddRef(iface);

        return S_OK;
    }

    E_NOINTERFACE
}

unsafe extern "system" fn IAVIEditStream_fnAddRef(iface: *mut IAVIEditStream) -> ULONG {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;
    ref_
}

unsafe extern "system" fn IAVIEditStream_fnRelease(iface: *mut IAVIEditStream) -> ULONG {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);
    let mut i: DWORD = 0;
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        if !(*This).pg.is_null() {
            AVIStreamGetFrameClose((*This).pg);
        }
        if !(*This).pStreams.is_null() {
            i = 0 as DWORD;
            while i < (*This).nStreams {
                if !(*(*This).pStreams.offset(i as isize)).pStream.is_null() {
                    IAVIStream_Release((*(*This).pStreams.offset(i as isize)).pStream);
                }
                i = i.wrapping_add(1);
            }
            free((*This).pStreams as *mut ::core::ffi::c_void);
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_;
}

unsafe extern "system" fn IAVIEditStream_fnCut(
    iface: *mut IAVIEditStream,
    plStart: *mut LONG,
    plLength: *mut LONG,
    ppResult: *mut PAVISTREAM,
) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);
    let mut stream: PAVISTREAM = core::ptr::null_mut();
    let mut start: DWORD = 0;
    let mut len: DWORD = 0;
    let mut streamPos: DWORD = 0;
    let mut streamNr: DWORD = 0;
    let mut hr: HRESULT = 0;

    if !ppResult.is_null() {
        *ppResult = core::ptr::null_mut();
    }
    if plStart.is_null() || plLength.is_null() || *plStart < 0 {
        return AVIERR_BADPARAM;
    }

    if !ppResult.is_null() {
        hr = IAVIEditStream_Copy(iface, plStart, plLength, ppResult);
        if hr < 0 {
            return hr;
        }
    }

    start = *plStart as DWORD;
    len = *plLength as DWORD;

    while len > 0 {
        hr = AVIFILE_FindStreamInTable(
            This,
            start,
            &mut stream,
            &mut streamPos,
            &mut streamNr,
            (FALSE) as BOOL,
        );
        if hr < 0 {
            return hr;
        }
        if (*(*This).pStreams.offset(streamNr as isize)).dwStart == streamPos {
            if len < (*(*This).pStreams.offset(streamNr as isize)).dwLength {
                start = start.wrapping_add(len);
                let p = (*This).pStreams.offset(streamNr as isize);
                (*p).dwStart = (*p).dwStart.wrapping_add(len);
                (*p).dwLength = (*p).dwLength.wrapping_sub(len);
                (*This).sInfo.dwLength = (*This).sInfo.dwLength.wrapping_sub(len);
                len = 0;

                (*This).bDecompress = (TRUE as i32);
            } else {
                len = len.wrapping_sub((*(*This).pStreams.offset(streamNr as isize)).dwLength);
                AVIFILE_RemoveStream(This, streamNr);
            }
        } else if EditStreamEnd(This, streamNr) <= streamPos.wrapping_add(len) {
            let count: DWORD = EditStreamEnd(This, streamNr).wrapping_sub(streamPos);
            (*This).sInfo.dwLength = (*This).sInfo.dwLength.wrapping_sub(count);
            len = len.wrapping_sub(count);
            (*(*This).pStreams.offset(streamNr as isize)).dwLength =
                streamPos.wrapping_sub((*(*This).pStreams.offset(streamNr as isize)).dwStart);
        } else {
            if (*This).nStreams.wrapping_add(1) >= (*This).nTableSize {
                (*This).pStreams = _recalloc(
                    (*This).pStreams as *mut core::ffi::c_void,
                    (*This).nTableSize.wrapping_add(32) as size_t,
                    core::mem::size_of::<EditStreamTable>() as size_t,
                ) as *mut EditStreamTable;
                if (*This).pStreams.is_null() {
                    return AVIERR_MEMORY;
                }
                (*This).nTableSize = (*This).nTableSize.wrapping_add(32);
            }
            memmove(
                (*This)
                    .pStreams
                    .offset((streamNr.wrapping_add(1)) as isize)
                    as *mut core::ffi::c_void,
                (*This).pStreams.offset(streamNr as isize) as *const core::ffi::c_void,
                ((*This).nStreams.wrapping_sub(streamNr) as size_t)
                    .wrapping_mul(core::mem::size_of::<EditStreamTable>() as size_t),
            );
            (*This).nStreams = (*This).nStreams.wrapping_add(1);

            IAVIStream_AddRef(
                (*(*This)
                    .pStreams
                    .offset((streamNr.wrapping_add(1)) as isize))
                .pStream,
            );
            (*(*This)
                .pStreams
                .offset((streamNr.wrapping_add(1)) as isize))
            .dwStart = streamPos.wrapping_add(len);
            (*(*This)
                .pStreams
                .offset((streamNr.wrapping_add(1)) as isize))
            .dwLength = EditStreamEnd(This, streamNr).wrapping_sub(
                (*(*This)
                    .pStreams
                    .offset((streamNr.wrapping_add(1)) as isize))
                .dwStart,
            );

            (*(*This).pStreams.offset(streamNr as isize)).dwLength =
                streamPos.wrapping_sub((*(*This).pStreams.offset(streamNr as isize)).dwStart);
            (*This).sInfo.dwLength = (*This).sInfo.dwLength.wrapping_sub(len);
            len = 0;
        }
    }

    (*This).sInfo.dwEditCount = (*This).sInfo.dwEditCount.wrapping_add(1);

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIEditStream_fnCopy(
    iface: *mut IAVIEditStream,
    plStart: *mut LONG,
    plLength: *mut LONG,
    ppResult: *mut PAVISTREAM,
) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);
    let mut pEdit: *mut IAVIEditStreamImpl;
    let mut hr: HRESULT;
    let mut start: LONG = 0;

    if ppResult.is_null() {
        return AVIERR_BADPARAM;
    }
    *ppResult = core::ptr::null_mut();
    if plStart.is_null() || plLength.is_null() || *plStart < 0 || *plLength < 0 {
        return AVIERR_BADPARAM;
    }

    if *(plLength as LPDWORD) > (*This).sInfo.dwLength {
        *(plLength as LPDWORD) = (*This).sInfo.dwLength;
    }
    if *(plStart as LPDWORD) < (*This).sInfo.dwStart {
        *(plLength as LPDWORD) = (*(plLength as LPDWORD))
            .wrapping_sub((*This).sInfo.dwStart.wrapping_sub(*(plStart as LPDWORD)));
        *(plStart as LPDWORD) = (*This).sInfo.dwStart;
        if *plLength < 0 {
            return AVIERR_BADPARAM;
        }
    }
    if (*(plStart as LPDWORD)).wrapping_add(*(plLength as LPDWORD))
        > (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength)
    {
        *(plLength as LPDWORD) = (*This)
            .sInfo
            .dwStart
            .wrapping_add((*This).sInfo.dwLength)
            .wrapping_sub(*(plStart as LPDWORD));
    }

    pEdit = AVIFILE_CreateEditStream(core::ptr::null_mut());
    if pEdit.is_null() {
        return AVIERR_MEMORY;
    }

    hr = IAVIEditStream_Paste(
        &raw mut (*pEdit).IAVIEditStream_iface,
        &raw mut start,
        plLength,
        &raw mut (*This).IAVIStream_iface,
        *plStart,
        (*plStart).wrapping_add(*plLength),
    );
    *plStart = start;
    if hr < 0 {
        IAVIEditStream_Release(&raw mut (*pEdit).IAVIEditStream_iface);
    } else {
        *ppResult = &raw mut (*This).IAVIStream_iface as PAVISTREAM;
    }

    return hr;
}

unsafe extern "system" fn IAVIEditStream_fnPaste(
    iface: *mut IAVIEditStream,
    plStart: *mut LONG,
    plLength: *mut LONG,
    pSource: PAVISTREAM,
    lStart: LONG,
    mut lLength: LONG,
) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);
    let mut srcInfo: AVISTREAMINFOW = core::mem::zeroed();
    let mut pEdit: *mut IAVIEditStreamImpl = core::ptr::null_mut();
    let mut pStream: PAVISTREAM = core::ptr::null_mut();
    let mut startPos: DWORD = 0;
    let mut endPos: DWORD = 0;
    let mut streamNr: DWORD = 0;
    let mut nStreams: DWORD = 0;
    let mut n: ULONG = 0;

    if pSource.is_null() {
        return AVIERR_BADHANDLE;
    }
    if plStart.is_null() || *plStart < 0 {
        return AVIERR_BADPARAM;
    }
    if (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) < *plStart as DWORD {
        return AVIERR_BADPARAM;
    }
    if IAVIStream_Info(
        pSource,
        &raw mut srcInfo,
        core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    ) < 0
    {
        return AVIERR_ERROR;
    }
    if (lStart as DWORD) < srcInfo.dwStart
        || (lStart as DWORD) >= srcInfo.dwStart.wrapping_add(srcInfo.dwLength)
    {
        return AVIERR_BADPARAM;
    }
    if (*This).sInfo.fccType == 0 {
        IAVIStream_Info(
            pSource,
            &raw mut (*This).sInfo,
            core::mem::size_of::<AVISTREAMINFOW>() as LONG,
        );
        (*This).sInfo.dwStart = *plStart as DWORD;
        (*This).sInfo.dwLength = 0;
    }
    if (*This).sInfo.fccType != srcInfo.fccType {
        return AVIERR_UNSUPPORTED;
    }
    if lLength == -1 {
        lLength = srcInfo.dwLength as LONG;
    }
    if (lStart as DWORD).wrapping_add(lLength as DWORD)
        > srcInfo.dwStart.wrapping_add(srcInfo.dwLength)
    {
        lLength = srcInfo
            .dwStart
            .wrapping_add(srcInfo.dwLength)
            .wrapping_sub(lStart as DWORD) as LONG;
    }
    if (lLength + *plStart) >= 0x80000000 {
        return AVIERR_MEMORY;
    }

    if srcInfo.fccType == streamtypeVIDEO {
        let mut size: LONG = 0;

        size = srcInfo.rcFrame.right - srcInfo.rcFrame.left;
        if size != (*This).sInfo.rcFrame.right - (*This).sInfo.rcFrame.left {
            return AVIERR_UNSUPPORTED;
        }
        size = srcInfo.rcFrame.bottom - srcInfo.rcFrame.top;
        if size != (*This).sInfo.rcFrame.bottom - (*This).sInfo.rcFrame.top {
            return AVIERR_UNSUPPORTED;
        }
    } else if srcInfo.fccType == streamtypeAUDIO {
        if AVIFILE_FormatsEqual(&raw mut (*This).IAVIStream_iface, pSource) == 0 {
            return AVIERR_UNSUPPORTED;
        }
    } else {
        return AVIERR_UNSUPPORTED;
    }

    if IAVIStream_QueryInterface(
        pSource,
        &raw const IID_IEditStreamInternal,
        &raw mut pEdit as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        IAVIEditStream_Release(&raw mut (*pEdit).IAVIEditStream_iface);
    }

    if (*This).sInfo.fccType == streamtypeVIDEO {
        if (*This).bDecompress == 0 {
            if (!pEdit.is_null() && (*pEdit).bDecompress != 0)
                || AVIStreamNearestKeyFrame(pSource, lStart) != lStart
                || AVIStreamNearestKeyFrame(&raw mut (*This).IAVIStream_iface, *plStart) != *plStart
                || ((*This).nStreams > 0
                    && AVIFILE_FormatsEqual(&raw mut (*This).IAVIStream_iface, pSource) == 0)
            {
                AVIFILE_ReadFrame(
                    This,
                    (*(*This).pStreams.offset(0 as isize)).pStream,
                    (*(*This).pStreams.offset(0 as isize)).dwStart as LONG,
                );

                if !pEdit.is_null() {
                    if AVIFILE_FindStreamInTable(
                        pEdit,
                        lStart as DWORD,
                        &raw mut pStream,
                        &raw mut startPos,
                        &raw mut streamNr,
                        (TRUE) as BOOL,
                    ) < 0
                    {
                        return AVIERR_INTERNAL;
                    }
                    n = lStart as ULONG;
                    while n < (lStart + lLength) as ULONG {
                        if AVIFILE_ReadFrame(
                            This,
                            (*(*pEdit).pStreams.offset(streamNr as isize)).pStream,
                            startPos as LONG,
                        )
                        .is_null()
                        {
                            return AVIERR_BADFORMAT;
                        }
                        startPos = (*(*pEdit).pStreams.offset(streamNr as isize)).dwStart;
                        n = n.wrapping_add(
                            (*(*pEdit).pStreams.offset(streamNr as isize)).dwLength as ULONG,
                        );
                        streamNr = streamNr.wrapping_add(1);
                    }
                } else if AVIFILE_ReadFrame(This, pSource, lStart).is_null() {
                    return AVIERR_BADFORMAT;
                }

                (*This).bDecompress = (TRUE as i32);
                (*This).sInfo.fccHandler = 0;
            }
        } else if AVIFILE_ReadFrame(This, pSource, lStart).is_null() {
            return AVIERR_BADFORMAT;
        }
    }

    if !pEdit.is_null() {
        let mut nLastStream: DWORD = 0;

        AVIFILE_FindStreamInTable(
            pEdit,
            (lStart + lLength) as DWORD,
            &raw mut pStream,
            &raw mut endPos,
            &raw mut nLastStream,
            (TRUE) as BOOL,
        );
        AVIFILE_FindStreamInTable(
            pEdit,
            lStart as DWORD,
            &raw mut pStream,
            &raw mut startPos,
            &raw mut streamNr,
            (FALSE) as BOOL,
        );
        if nLastStream == streamNr {
            nLastStream = nLastStream.wrapping_add(1);
        }

        nStreams = nLastStream.wrapping_sub(streamNr);
    } else {
        nStreams = 1;
    }

    if (*This)
        .nStreams
        .wrapping_add(nStreams)
        .wrapping_add(1)
        > (*This).nTableSize
    {
        n = (*This)
            .nStreams
            .wrapping_add(nStreams)
            .wrapping_add(33) as ULONG;

        (*This).pStreams = _recalloc(
            (*This).pStreams as *mut core::ffi::c_void,
            n as size_t,
            core::mem::size_of::<EditStreamTable>() as size_t,
        ) as *mut EditStreamTable;
        if (*This).pStreams.is_null() {
            return AVIERR_MEMORY;
        }
        (*This).nTableSize = n as DWORD;
    }

    if !plLength.is_null() {
        *plLength = lLength;
    }

    if (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) > *plStart as DWORD {
        AVIFILE_FindStreamInTable(
            This,
            *plStart as DWORD,
            &raw mut pStream,
            &raw mut startPos,
            &raw mut streamNr,
            (FALSE) as BOOL,
        );
        if startPos != (*(*This).pStreams.offset(streamNr as isize)).dwStart {
            memmove(
                (*This)
                    .pStreams
                    .offset(streamNr as isize)
                    .offset(nStreams as isize)
                    .offset(1 as isize) as *mut core::ffi::c_void,
                (*This).pStreams.offset(streamNr as isize) as *const core::ffi::c_void,
                ((*This)
                    .nStreams
                    .wrapping_add(nStreams)
                    .wrapping_sub(streamNr)
                    .wrapping_add(1) as size_t)
                    .wrapping_mul(core::mem::size_of::<EditStreamTable>() as size_t),
            );

            (*(*This)
                .pStreams
                .offset((streamNr + 2) as isize))
            .dwLength = EditStreamEnd(This, streamNr + 2).wrapping_sub(startPos);
            (*(*This)
                .pStreams
                .offset((streamNr + 2) as isize))
            .dwStart = startPos;
            (*(*This).pStreams.offset(streamNr as isize)).dwLength =
                startPos.wrapping_sub((*(*This).pStreams.offset(streamNr as isize)).dwStart);
            IAVIStream_AddRef((*(*This).pStreams.offset(streamNr as isize)).pStream);
            streamNr = streamNr.wrapping_add(1);
        } else {
            memmove(
                (*This)
                    .pStreams
                    .offset(streamNr as isize)
                    .offset(nStreams as isize) as *mut core::ffi::c_void,
                (*This).pStreams.offset(streamNr as isize) as *const core::ffi::c_void,
                ((*This)
                    .nStreams
                    .wrapping_add(nStreams)
                    .wrapping_sub(streamNr) as size_t)
                    .wrapping_mul(core::mem::size_of::<EditStreamTable>() as size_t),
            );
        }
    } else {
        streamNr = (*This).nStreams;
    }

    if !pEdit.is_null() {
        AVIFILE_FindStreamInTable(
            pEdit,
            (lStart + lLength) as DWORD,
            &raw mut pStream,
            &raw mut endPos,
            core::ptr::null_mut(),
            (FALSE) as BOOL,
        );
        AVIFILE_FindStreamInTable(
            pEdit,
            lStart as DWORD,
            &raw mut pStream,
            &raw mut startPos,
            &raw mut n,
            (FALSE) as BOOL,
        );

        memcpy(
            (*This).pStreams.offset(streamNr as isize) as *mut core::ffi::c_void,
            (*pEdit).pStreams.offset(n as isize) as *const core::ffi::c_void,
            (nStreams as size_t).wrapping_mul(core::mem::size_of::<EditStreamTable>() as size_t),
        );
        if (*(*This).pStreams.offset(streamNr as isize)).dwStart < startPos {
            (*(*This).pStreams.offset(streamNr as isize)).dwLength =
                EditStreamEnd(This, streamNr).wrapping_sub(startPos);
            (*(*This).pStreams.offset(streamNr as isize)).dwStart = startPos;
        }
        if endPos < EditStreamEnd(This, streamNr.wrapping_add(nStreams)) {
            (*(*This)
                .pStreams
                .offset(streamNr.wrapping_add(nStreams) as isize))
            .dwLength = endPos.wrapping_sub(
                (*(*This)
                    .pStreams
                    .offset(streamNr.wrapping_add(nStreams) as isize))
                .dwStart,
            );
        }
    } else {
        (*(*This).pStreams.offset(streamNr as isize)).pStream = pSource;
        (*(*This).pStreams.offset(streamNr as isize)).dwStart = lStart as DWORD;
        (*(*This).pStreams.offset(streamNr as isize)).dwLength = lLength as DWORD;
    }

    n = 0;
    while n < nStreams {
        IAVIStream_AddRef(
            (*(*This).pStreams.offset((streamNr + n) as isize)).pStream,
        );
        if 0 < streamNr + n
            && (*(*This)
                .pStreams
                .offset((streamNr + n - 1) as isize))
            .pStream
                != (*(*This).pStreams.offset((streamNr + n) as isize)).pStream
        {
            (*This).sInfo.dwFlags |= AVISTREAMINFO_FORMATCHANGES;
            (*This).sInfo.dwFormatChangeCount = (*This).sInfo.dwFormatChangeCount.wrapping_add(1);
        }
        n = n.wrapping_add(1);
    }
    (*This).sInfo.dwEditCount = (*This).sInfo.dwEditCount.wrapping_add(1);
    (*This).sInfo.dwLength = (*This).sInfo.dwLength.wrapping_add(lLength as DWORD);
    (*This).nStreams = (*This).nStreams.wrapping_add(nStreams);

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIEditStream_fnClone(iface: *mut IAVIEditStream, ppResult: *mut PAVISTREAM) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);
    let mut pEdit: *mut IAVIEditStreamImpl;
    let mut i: DWORD;

    if ppResult.is_null() {
        return AVIERR_BADPARAM;
    }
    *ppResult = core::ptr::null_mut();

    pEdit = AVIFILE_CreateEditStream(core::ptr::null_mut());
    if pEdit.is_null() {
        return AVIERR_MEMORY;
    }
    if (*This).nStreams > (*pEdit).nTableSize {
        (*pEdit).pStreams = _recalloc(
            (*pEdit).pStreams as *mut core::ffi::c_void,
            (*This).nStreams as usize,
            core::mem::size_of::<EditStreamTable>(),
        ) as *mut EditStreamTable;
        if (*pEdit).pStreams.is_null() {
            return AVIERR_MEMORY;
        }
        (*pEdit).nTableSize = (*This).nStreams;
    }
    (*pEdit).nStreams = (*This).nStreams;
    memcpy(
        (*pEdit).pStreams as *mut core::ffi::c_void,
        (*This).pStreams as *const core::ffi::c_void,
        ((*This).nStreams as usize).wrapping_mul(core::mem::size_of::<EditStreamTable>()),
    );
    memcpy(
        core::ptr::addr_of_mut!((*pEdit).sInfo) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).sInfo) as *const core::ffi::c_void,
        core::mem::size_of::<AVISTREAMINFOW>(),
    );
    i = 0;
    while i < (*This).nStreams {
        if !(*(*pEdit).pStreams.add(i as usize)).pStream.is_null() {
            IAVIStream_AddRef((*(*pEdit).pStreams.add(i as usize)).pStream);
        }
        i += 1;
    }

    *ppResult = core::ptr::addr_of_mut!((*This).IAVIStream_iface) as PAVISTREAM;

    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IAVIEditStream_fnSetInfo(iface: *mut IAVIEditStream, asi: LPAVISTREAMINFOW, size: LONG) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIEditStream(iface);

    if size >= 0 as LONG && size < core::mem::size_of::<AVISTREAMINFOW>() as LONG {
        return AVIERR_BADSIZE;
    }

    (*This).sInfo.wLanguage = (*asi).wLanguage;
    (*This).sInfo.wPriority = (*asi).wPriority;
    (*This).sInfo.dwStart = (*asi).dwStart;
    (*This).sInfo.dwRate = (*asi).dwRate;
    (*This).sInfo.dwScale = (*asi).dwScale;
    (*This).sInfo.dwQuality = (*asi).dwQuality;
    (*This).sInfo.rcFrame = (*asi).rcFrame;
    memcpy(
        core::ptr::addr_of_mut!((*This).sInfo.szName) as *mut core::ffi::c_void,
        core::ptr::addr_of!((*asi).szName) as *const core::ffi::c_void,
        core::mem::size_of_val(&(*asi).szName),
    );
    (*This).sInfo.dwEditCount = (*This).sInfo.dwEditCount.wrapping_add(1);

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IEditAVIStream_fnQueryInterface(iface: *mut IAVIStream, refiid: REFIID, obj: *mut LPVOID) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    return IAVIEditStream_QueryInterface(core::ptr::addr_of_mut!((*This).IAVIEditStream_iface), refiid, obj);
}

unsafe extern "system" fn IEditAVIStream_fnAddRef(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    IAVIEditStream_AddRef(core::ptr::addr_of_mut!((*This).IAVIEditStream_iface))
}
unsafe extern "system" fn IEditAVIStream_fnRelease(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    IAVIEditStream_Release(core::ptr::addr_of_mut!((*This).IAVIEditStream_iface))
}

unsafe extern "system" fn IEditAVIStream_fnCreate(iface: *mut IAVIStream, lParam1: LPARAM, lParam2: LPARAM) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);

    if lParam2 != 0 {
        return AVIERR_ERROR;
    }

    if (*This).pStreams.is_null() {
        (*This).pStreams = calloc(256, (::core::mem::size_of::<EditStreamTable>()) as _) as *mut EditStreamTable;
        if (*This).pStreams.is_null() {
            return AVIERR_MEMORY;
        }
        (*This).nTableSize = 256;
    }

    if lParam1 != 0 {
        IAVIStream_Info(lParam1 as PAVISTREAM, core::ptr::addr_of_mut!((*This).sInfo), ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
        IAVIStream_AddRef(lParam1 as PAVISTREAM);
        (*(*This).pStreams.offset(0 as isize)).pStream = lParam1 as PAVISTREAM;
        (*(*This).pStreams.offset(0 as isize)).dwStart = (*This).sInfo.dwStart;
        (*(*This).pStreams.offset(0 as isize)).dwLength = (*This).sInfo.dwLength;
        (*This).nStreams = 1;
    }
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IEditAVIStream_fnInfo(iface: *mut IAVIStream, psi: *mut AVISTREAMINFOW, size: LONG) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);

    if psi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    if (*This).bDecompress != 0 {
        (*This).sInfo.fccHandler = 0;
    }

    memcpy(
        psi as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).sInfo) as *const core::ffi::c_void,
        min((size as DWORD) as usize, core::mem::size_of::<AVISTREAMINFOW>()),
    );

    if (size as DWORD) < core::mem::size_of::<AVISTREAMINFOW>() as DWORD {
        return AVIERR_BUFFERTOOSMALL;
    }
    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IEditAVIStream_fnFindSample(iface: *mut IAVIStream, mut pos: LONG, flags: LONG) -> LONG {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    let mut stream: PAVISTREAM = core::ptr::null_mut();
    let mut streamPos: DWORD = 0;
    let mut streamNr: DWORD = 0;

    if (flags & (FIND_FROM_START as LONG)) != 0 {
        pos = (*This).sInfo.dwStart as LONG;
    }

    if pos < (*This).sInfo.dwStart as LONG
        || (*This).sInfo.dwStart as LONG + (*This).sInfo.dwLength as LONG <= pos
    {
        return -(1) as LONG;
    }

    if AVIFILE_FindStreamInTable(
        This,
        pos as DWORD,
        &mut stream,
        &mut streamPos,
        &mut streamNr,
        (TRUE) as BOOL,
    ) != S_OK
    {
        return -(1) as LONG;
    }

    if (*This).bDecompress != 0 {
        if (flags & (FIND_FORMAT as LONG)) != 0 {
            return (if (flags & (FIND_NEXT as LONG)) != 0 {
                -(1)
            } else {
                0
            }) as LONG;
        }

        return IAVIStream_FindSample(stream, streamPos as LONG, flags);
    } else {
        return pos;
    }
}

unsafe extern "system" fn IEditAVIStream_fnReadFormat(
    iface: *mut IAVIStream,
    pos: LONG,
    format: LPVOID,
    fmtsize: *mut LONG,
) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    let mut lp: LPBITMAPINFOHEADER = core::ptr::null_mut();
    let mut stream: PAVISTREAM = core::ptr::null_mut();
    let mut n: DWORD = 0;
    let mut hr: HRESULT;

    if fmtsize.is_null()
        || (pos as DWORD) < (*This).sInfo.dwStart
        || (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) <= pos as DWORD
    {
        return AVIERR_BADPARAM;
    }

    hr = AVIFILE_FindStreamInTable(
        This,
        pos as DWORD,
        &raw mut stream,
        &raw mut n,
        core::ptr::null_mut(),
        (FALSE) as BOOL,
    );
    if hr < 0 {
        return hr;
    }

    if (*This).bDecompress == 0 {
        return IAVIStream_ReadFormat(stream, n as LONG, format, fmtsize);
    }

    lp = AVIFILE_ReadFrame(This, stream, n as LONG) as LPBITMAPINFOHEADER;
    if lp.is_null() {
        return AVIERR_ERROR;
    }
    if (*lp).biBitCount as i32 <= 8 {
        n = if (*lp).biClrUsed > 0 {
            (*lp).biClrUsed
        } else {
            1 << (*lp).biBitCount
        };
        n = n.wrapping_mul(core::mem::size_of::<RGBQUAD>() as DWORD);
    } else {
        n = 0;
    }
    n = n.wrapping_add((*lp).biSize);

    memcpy(
        format as *mut core::ffi::c_void,
        lp as *const core::ffi::c_void,
        min(n as LONG, *fmtsize) as usize,
    );
    hr = if (n as LONG) > *fmtsize {
        AVIERR_BUFFERTOOSMALL
    } else {
        (AVIERR_OK as LONG)
    };
    *fmtsize = n as LONG;

    return hr;
}
unsafe extern "system" fn IEditAVIStream_fnSetFormat(
    iface: *mut IAVIStream,
    pos: LONG,
    format: LPVOID,
    formatsize: LONG,
) -> HRESULT {
    // TRACE("(%p,%ld,%p,%ld)\n",iface,pos,format,formatsize);
    AVIERR_UNSUPPORTED
}

unsafe extern "system" fn IEditAVIStream_fnRead(
    iface: *mut IAVIStream,
    mut start: LONG,
    mut samples: LONG,
    mut buffer: LPVOID,
    mut buffersize: LONG,
    bytesread: *mut LONG,
    samplesread: *mut LONG,
) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    let mut stream: PAVISTREAM = core::ptr::null_mut();
    let mut streamPos: DWORD = 0;
    let mut streamNr: DWORD = 0;
    let mut readBytes: LONG = 0;
    let mut readSamples: LONG = 0;
    let mut count: LONG = 0;
    let mut hr: HRESULT;

    if !bytesread.is_null() {
        *bytesread = 0;
    }
    if !samplesread.is_null() {
        *samplesread = 0;
    }
    if buffersize < 0 {
        return AVIERR_BADSIZE;
    }
    if (start as DWORD) < (*This).sInfo.dwStart
        || (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) < (start as DWORD)
    {
        return AVIERR_BADPARAM;
    }

    if (*This).bDecompress == 0 {
        loop {
            if samples == 0 {
                return (AVIERR_OK as LONG);
            }

            if AVIFILE_FindStreamInTable(
                This,
                start as DWORD,
                &mut stream,
                &mut streamPos,
                &mut streamNr,
                (FALSE) as BOOL,
            ) < 0
            {
                return AVIERR_ERROR;
            }

            count = samples;
            if streamPos.wrapping_add(count as DWORD) > EditStreamEnd(This, streamNr) {
                count = EditStreamEnd(This, streamNr).wrapping_sub(streamPos) as LONG;
            }

            hr = IAVIStream_Read(
                stream,
                streamPos as LONG,
                count,
                buffer,
                buffersize,
                &mut readBytes,
                &mut readSamples,
            );
            if hr < 0 {
                return hr;
            }
            if readBytes == 0
                && readSamples == 0
                && count != 0
            {
                return AVIERR_FILEREAD;
            }

            if !samplesread.is_null() {
                *samplesread += readSamples;
            }
            if !bytesread.is_null() {
                *bytesread += readBytes;
            }
            if !buffer.is_null() {
                buffer = (buffer as LPBYTE).offset(readBytes as isize) as LPVOID;
                buffersize -= readBytes;
            }
            start += count;
            samples -= count;

            if !((*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) > (start as DWORD)) {
                break;
            }
        }
    } else {
        let mut lp: LPBITMAPINFOHEADER;

        if samples == 0 {
            return AVIERR_OK;
        }

        if AVIFILE_FindStreamInTable(
            This,
            start as DWORD,
            &mut stream,
            &mut streamPos,
            &mut streamNr,
            (FALSE) as BOOL,
        ) < 0
        {
            return AVIERR_ERROR;
        }

        lp = AVIFILE_ReadFrame(This, stream, streamPos as LONG) as LPBITMAPINFOHEADER;
        if lp.is_null() {
            return AVIERR_ERROR;
        }

        if !buffer.is_null() {
            if (*lp).biBitCount as ::core::ffi::c_int <= 8 {
                count = (if (*lp).biClrUsed > 0 {
                    (*lp).biClrUsed
                } else {
                    (1 << (*lp).biBitCount as ::core::ffi::c_int) as DWORD
                }) as LONG;
                count = (count as ::core::ffi::c_ulonglong)
                    .wrapping_mul(
                        ::core::mem::size_of::<RGBQUAD>() as ::core::ffi::c_ulonglong,
                    ) as LONG;
            } else {
                count = 0;
            }
            count = (count as DWORD).wrapping_add((*lp).biSize) as LONG;

            if (buffersize as DWORD) < (*lp).biSizeImage {
                return AVIERR_BUFFERTOOSMALL;
            }
            memcpy(
                buffer as *mut ::core::ffi::c_void,
                (lp as LPBYTE).offset(count as isize) as *const ::core::ffi::c_void,
                (*lp).biSizeImage as size_t,
            );
        }

        if !bytesread.is_null() {
            *bytesread = (*lp).biSizeImage as LONG;
        }
        if !samplesread.is_null() {
            *samplesread = 1;
        }
    }

    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IEditAVIStream_fnWrite(
    iface: *mut IAVIStream,
    start: LONG,
    samples: LONG,
    buffer: LPVOID,
    buffersize: LONG,
    flags: DWORD,
    sampwritten: *mut LONG,
    byteswritten: *mut LONG,
) -> HRESULT {
    if !sampwritten.is_null() {
        *sampwritten = 0;
    }
    if !byteswritten.is_null() {
        *byteswritten = 0;
    }

    return AVIERR_UNSUPPORTED;
}

unsafe extern "system" fn IEditAVIStream_fnDelete(iface: *mut IAVIStream, start: LONG, samples: LONG) -> HRESULT {
    let mut start = start;
    let mut samples = samples;
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);

    IAVIEditStream_Cut(
        core::ptr::addr_of_mut!((*This).IAVIEditStream_iface),
        &mut start,
        &mut samples,
        core::ptr::null_mut(),
    )
}

unsafe extern "system" fn IEditAVIStream_fnReadData(iface: *mut IAVIStream, fcc: DWORD, lp: LPVOID, lpread: *mut LONG) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);
    let mut n: DWORD;
    if lp.is_null() || lpread.is_null() {
        return AVIERR_BADPARAM;
    }
    n = 0;
    while n < (*This).nStreams {
        let hr: HRESULT = IAVIStream_ReadData((*(*This).pStreams.add(n as usize)).pStream as *mut IAVIStream, fcc, lp, lpread);
        if hr >= 0 {
            return hr;
        }
        n = n.wrapping_add(1);
    }
    *lpread = 0;
    AVIERR_NODATA
}
unsafe extern "system" fn IEditAVIStream_fnWriteData(
    iface: *mut IAVIStream,
    fcc: DWORD,
    lp: LPVOID,
    size: LONG,
) -> HRESULT {
    // TRACE("(%p,0x%08lX,%p,%ld)\n",iface,fcc,lp,size);
    AVIERR_UNSUPPORTED
}

unsafe extern "system" fn IEditAVIStream_fnSetInfo(iface: *mut IAVIStream, info: *mut AVISTREAMINFOW, len: LONG) -> HRESULT {
    let This: *mut IAVIEditStreamImpl = impl_from_IAVIStream(iface);

    return IAVIEditStream_SetInfo(core::ptr::addr_of_mut!((*This).IAVIEditStream_iface), info, len);
}
unsafe extern "C" fn AVIFILE_CreateEditStream(pstream: *mut IAVIStream) -> *mut IAVIEditStreamImpl {
    let mut pedit: *mut IAVIEditStreamImpl = core::ptr::null_mut();

    pedit = calloc(1, (core::mem::size_of::<IAVIEditStreamImpl>()) as _) as *mut IAVIEditStreamImpl;
    if pedit.is_null() {
        return core::ptr::null_mut();
    }

    (*pedit).IAVIEditStream_iface.lpVtbl = &raw const ieditstream as *const IAVIEditStreamVtbl;
    (*pedit).IAVIStream_iface.lpVtbl = &raw const ieditstast as *const IAVIStreamVtbl;
    (*pedit).ref_ = 1 as LONG;

    IAVIStream_Create(&raw mut (*pedit).IAVIStream_iface, pstream as LPARAM, 0 as LPARAM);

    pedit
}

#[no_mangle]
pub unsafe extern "system" fn CreateEditableStream(editable: *mut *mut IAVIStream, src: *mut IAVIStream) -> HRESULT {
    let mut edit: *mut IAVIEditStream = core::ptr::null_mut();
    let mut editobj: *mut IAVIEditStreamImpl;
    let mut hr: HRESULT;

    if editable.is_null() {
        return AVIERR_BADPARAM;
    }
    *editable = core::ptr::null_mut();

    if !src.is_null() {
        hr = IAVIStream_QueryInterface(
            src,
            &raw const IID_IAVIEditStream,
            &raw mut edit as *mut *mut core::ffi::c_void,
        );
        if hr >= 0 && !edit.is_null() {
            hr = IAVIEditStream_Clone(edit, editable as *mut PAVISTREAM);
            IAVIEditStream_Release(edit);

            return hr;
        }
    }

    editobj = AVIFILE_CreateEditStream(src);
    if editobj.is_null() {
        return AVIERR_MEMORY;
    }
    *editable = &raw mut (*editobj).IAVIStream_iface;

    return S_OK;
}

// COM vtable tables — generated from editstream.c by vtbl_gen.py
/// editstream.c:664 `static const IAVIEditStreamVtbl ieditstream`  (slot order: rust:types_amd64.rs)
pub static ieditstream: IAVIEditStreamVtbl = IAVIEditStreamVtbl {
    QueryInterface: Some(IAVIEditStream_fnQueryInterface),
    AddRef: Some(IAVIEditStream_fnAddRef),
    Release: Some(IAVIEditStream_fnRelease),
    Cut: Some(IAVIEditStream_fnCut),
    Copy: Some(IAVIEditStream_fnCopy),
    Paste: Some(IAVIEditStream_fnPaste),
    Clone: Some(IAVIEditStream_fnClone),
    SetInfo: Some(IAVIEditStream_fnSetInfo),
};

/// editstream.c:990 `static const IAVIStreamVtbl ieditstast`  (slot order: rust:types_amd64.rs)
pub static ieditstast: IAVIStreamVtbl = IAVIStreamVtbl {
    QueryInterface: Some(IEditAVIStream_fnQueryInterface),
    AddRef: Some(IEditAVIStream_fnAddRef),
    Release: Some(IEditAVIStream_fnRelease),
    Create: Some(IEditAVIStream_fnCreate),
    Info: Some(IEditAVIStream_fnInfo),
    FindSample: Some(IEditAVIStream_fnFindSample),
    ReadFormat: Some(IEditAVIStream_fnReadFormat),
    SetFormat: Some(IEditAVIStream_fnSetFormat),
    Read: Some(IEditAVIStream_fnRead),
    Write: Some(IEditAVIStream_fnWrite),
    Delete: Some(IEditAVIStream_fnDelete),
    ReadData: Some(IEditAVIStream_fnReadData),
    WriteData: Some(IEditAVIStream_fnWriteData),
    SetInfo: Some(IEditAVIStream_fnSetInfo),
};

// editstream.c EditStreamEnd(This, streamNr): ((This)->pStreams[streamNr].dwStart + (This)->pStreams[streamNr].dwLength)
#[inline]
pub unsafe fn EditStreamEnd(This: *mut IAVIEditStreamImpl, streamNr: DWORD) -> DWORD {
    (*(*This).pStreams.add(streamNr as usize)).dwStart.wrapping_add((*(*This).pStreams.add(streamNr as usize)).dwLength)
}
