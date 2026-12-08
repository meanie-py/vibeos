use crate::avifil32::api::AVIStreamRead;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct IGetFrameImpl {
    pub IGetFrame_iface: IGetFrame,
    pub ref_: LONG,

    pub bFixedStream: BOOL,
    pub pStream: PAVISTREAM,

    pub lpInBuffer: LPVOID,
    pub cbInBuffer: LONG,
    pub lpInFormat: LPBITMAPINFOHEADER,
    pub cbInFormat: LONG,

    pub lCurrentFrame: LONG,
    pub lpOutFormat: LPBITMAPINFOHEADER,
    pub lpOutBuffer: LPVOID,

    pub hic: HIC,
    pub bResize: BOOL,
    pub x: DWORD,
    pub y: DWORD,
    pub dx: DWORD,
    pub dy: DWORD,

    pub bFormatChanges: BOOL,
    pub dwFormatChangeCount: DWORD,
    pub dwEditCount: DWORD,
}
unsafe extern "C" fn impl_from_IGetFrame(iface: *mut IGetFrame) -> *mut IGetFrameImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IGetFrameImpl, IGetFrame_iface)) as *mut IGetFrameImpl
}
unsafe extern "C" fn AVIFILE_CloseCompressor(This: *mut IGetFrameImpl) {
    if (*This).lpInFormat != (*This).lpOutFormat {
        free((*This).lpOutFormat as *mut core::ffi::c_void);
        (*This).lpOutFormat = core::ptr::null_mut();
    }
    free((*This).lpInFormat as *mut core::ffi::c_void);
    (*This).lpInFormat = core::ptr::null_mut();
    if !(*This).hic.is_null() {
        if (*This).bResize != 0 {
            ICDecompressExEnd((*This).hic);
        } else {
            ICDecompressEnd((*This).hic);
        }
        ICClose((*This).hic);
        (*This).hic = core::ptr::null_mut();
    }
}

unsafe extern "system" fn IGetFrame_fnQueryInterface(iface: *mut IGetFrame, refiid: REFIID, obj: *mut LPVOID) -> HRESULT {
    let This = impl_from_IGetFrame(iface);
    if IsEqualGUID!(&IID_IUnknown, refiid) || IsEqualGUID!(&IID_IGetFrame, refiid) {
        *obj = iface as LPVOID;
        IGetFrame_AddRef(iface);
        return S_OK;
    }
    OLE_E_ENUM_NOMORE
}

unsafe extern "system" fn IGetFrame_fnAddRef(iface: *mut IGetFrame) -> ULONG {
    let This: *mut IGetFrameImpl = impl_from_IGetFrame(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    ref_0
}
unsafe extern "system" fn IGetFrame_fnRelease(iface: *mut IGetFrame) -> ULONG {
    let This: *mut IGetFrameImpl = impl_from_IGetFrame(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;

    if ref_0 == 0 {
        AVIFILE_CloseCompressor(This);
        if !(*This).pStream.is_null() {
            IAVIStream_Release((*This).pStream as *mut IAVIStream);
            (*This).pStream = core::ptr::null_mut();
        }

        free(iface as *mut core::ffi::c_void);
    }

    ref_0
}

unsafe extern "system" fn IGetFrame_fnGetFrame(iface: *mut IGetFrame, lPos: LONG) -> LPVOID {
    let This: *mut IGetFrameImpl = impl_from_IGetFrame(iface);

    let mut readBytes: LONG;
    let mut readSamples: LONG;

    if lPos < 0 {
        return core::ptr::null_mut();
    }

    if (*This).pStream.is_null() {
        return core::ptr::null_mut();
    }
    if (*This).lpInFormat.is_null() {
        return core::ptr::null_mut();
    }

    if (*This).bFixedStream == 0 {
        let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();

        IAVIStream_Info((*This).pStream, &mut sInfo, core::mem::size_of::<AVISTREAMINFOW>() as LONG);

        if sInfo.dwEditCount != (*This).dwEditCount {
            (*This).dwEditCount = sInfo.dwEditCount;
            (*This).lCurrentFrame = -1;
        }

        if sInfo.dwFormatChangeCount != (*This).dwFormatChangeCount {
            if !(*This).lpOutFormat.is_null() {
                let mut bi: BITMAPINFOHEADER = *(*This).lpOutFormat;

                AVIFILE_CloseCompressor(This);

                if (IGetFrame_SetFormat(iface, &mut bi, core::ptr::null_mut(), 0, 0, -1, -1)) < 0 {
                    if (IGetFrame_SetFormat(iface, core::ptr::null_mut(), core::ptr::null_mut(), 0, 0, -1, -1)) < 0 {
                        return core::ptr::null_mut();
                    }
                }
            } else if (IGetFrame_SetFormat(iface, core::ptr::null_mut(), core::ptr::null_mut(), 0, 0, -1, -1)) < 0 {
                return core::ptr::null_mut();
            }
        }
    }

    if lPos != (*This).lCurrentFrame {
        let mut lNext: LONG = IAVIStream_FindSample((*This).pStream, lPos, (FIND_KEY as LONG) | FIND_PREV);

        if lNext == -1 {
            return core::ptr::null_mut();
        }
        if lNext <= (*This).lCurrentFrame && (*This).lCurrentFrame < lPos {
            lNext = (*This).lCurrentFrame + 1;
        }

        while lNext <= lPos {
            if (*This).bFormatChanges != 0 {
                IAVIStream_ReadFormat((*This).pStream, lNext, (*This).lpInFormat as LPVOID, &mut (*This).cbInFormat);
                if !(*This).lpOutFormat.is_null() {
                    if (*(*This).lpOutFormat).biBitCount <= 8 {
                        ICDecompressGetPalette((*This).hic, (*This).lpInFormat, (*This).lpOutFormat);
                    }
                }
            }

            while (AVIStreamRead((*This).pStream, lNext, 1, (*This).lpInBuffer, (*This).cbInBuffer, &mut readBytes, &mut readSamples)) < 0 {
                readBytes = 0;
                if (AVIStreamSampleSize((*This).pStream, lNext, &mut readBytes)) < 0 {
                    return core::ptr::null_mut();
                }
                if readBytes <= 0 {
                    ERR!(b": IAVIStream::Read doesn't return needed bytes!\n\0".as_ptr() as PCHAR);
                    return core::ptr::null_mut();
                }

                if (*This).cbInBuffer >= readBytes {
                    break;
                }
                (*This).cbInBuffer = (*This).cbInFormat + readBytes;
                (*This).lpInFormat = realloc((*This).lpInFormat as LPVOID, (*This).cbInBuffer as usize) as LPBITMAPINFOHEADER;
                if (*This).lpInFormat.is_null() {
                    return core::ptr::null_mut();
                }
                (*This).lpInBuffer = ((*This).lpInFormat as LPBYTE).offset((*This).cbInFormat as isize) as LPVOID;
            }

            if readSamples != 1 {
                ERR!(b": no frames read\n\0".as_ptr() as PCHAR);
                return core::ptr::null_mut();
            }
            if readBytes != 0 {
                (*(*This).lpInFormat).biSizeImage = readBytes as DWORD;

                if (*This).hic.is_null() {
                    (*This).lCurrentFrame = lPos;
                    return (*This).lpInFormat as LPVOID;
                }

                if (*This).bResize != 0 {
                    ICDecompressEx((*This).hic, 0, (*This).lpInFormat, (*This).lpInBuffer, 0, 0,
                        (*(*This).lpInFormat).biWidth, (*(*This).lpInFormat).biHeight,
                        (*This).lpOutFormat, (*This).lpOutBuffer, (*This).x, (*This).y,
                        (*This).dx, (*This).dy);
                } else {
                    ICDecompress((*This).hic, 0, (*This).lpInFormat, (*This).lpInBuffer,
                        (*This).lpOutFormat, (*This).lpOutBuffer);
                }
            }
            lNext += 1;
        }
    }

    (*This).lCurrentFrame = lPos;

    if (*This).hic.is_null() {
        (*This).lpInFormat as LPVOID
    } else {
        (*This).lpOutFormat as LPVOID
    }
}

unsafe extern "system" fn IGetFrame_fnBegin(iface: *mut IGetFrame, lStart: LONG, lEnd: LONG, lRate: LONG) -> HRESULT {
    let This: *mut IGetFrameImpl = impl_from_IGetFrame(iface);

    (*This).bFixedStream = (TRUE as i32);

    return if !IGetFrame_GetFrame(iface, lStart).is_null() {
        (AVIERR_OK as LONG)
    } else {
        AVIERR_ERROR
    };
}

unsafe extern "system" fn IGetFrame_fnEnd(iface: *mut IGetFrame) -> HRESULT {
    let This: *mut IGetFrameImpl = impl_from_IGetFrame(iface);

    (*This).bFixedStream = FALSE;

    return (AVIERR_OK) as HRESULT;
}

unsafe extern "system" fn IGetFrame_fnSetFormat(
    iface: *mut IGetFrame,
    mut lpbiWanted: LPBITMAPINFOHEADER,
    lpBits: LPVOID,
    x: INT,
    y: INT,
    mut dx: INT,
    mut dy: INT,
) -> HRESULT {
    let This: *mut IGetFrameImpl = impl_from_IGetFrame(iface);

    let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();
    let mut lpbi: LPBITMAPINFOHEADER = lpbiWanted;
    let mut bBestDisplay: BOOL = FALSE as BOOL;

    if (*This).pStream.is_null() {
        return AVIERR_ERROR as HRESULT;
    }

    if lpbiWanted == AVIGETFRAMEF_BESTDISPLAYFMT as LPBITMAPINFOHEADER {
        lpbi = core::ptr::null_mut();
        bBestDisplay = TRUE as BOOL;
    }

    IAVIStream_Info(
        (*This).pStream as *mut IAVIStream,
        &raw mut sInfo,
        core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    );
    if sInfo.fccType != streamtypeVIDEO {
        return AVIERR_UNSUPPORTED as HRESULT;
    }

    (*This).bFormatChanges = ((sInfo.dwFlags & AVISTREAMINFO_FORMATCHANGES as DWORD)
        != 0 as DWORD) as BOOL;
    (*This).dwFormatChangeCount = sInfo.dwFormatChangeCount;
    (*This).dwEditCount = sInfo.dwEditCount;
    (*This).lCurrentFrame = -(1 as LONG);

    if (*This).lpInFormat.is_null() {
        let mut hr: HRESULT = 0;

        (*This).cbInBuffer = sInfo.dwSuggestedBufferSize as LONG;
        if (*This).cbInBuffer == 0 as LONG {
            (*This).cbInBuffer = 1024 as LONG;
        }

        IAVIStream_ReadFormat(
            (*This).pStream as *mut IAVIStream,
            sInfo.dwStart as LONG,
            core::ptr::null_mut(),
            &raw mut (*This).cbInFormat,
        );

        (*This).lpInFormat = malloc(
            ((*This).cbInFormat + (*This).cbInBuffer) as size_t,
        ) as LPBITMAPINFOHEADER;
        if (*This).lpInFormat.is_null() {
            AVIFILE_CloseCompressor(This);
            return AVIERR_MEMORY as HRESULT;
        }

        hr = IAVIStream_ReadFormat(
            (*This).pStream as *mut IAVIStream,
            sInfo.dwStart as LONG,
            (*This).lpInFormat as LPVOID,
            &raw mut (*This).cbInFormat,
        );
        if hr < 0 as HRESULT {
            AVIFILE_CloseCompressor(This);
            return hr;
        }

        (*This).lpInBuffer =
            ((*This).lpInFormat as LPBYTE).offset((*This).cbInFormat as isize) as LPVOID;
    }

    if (*(*This).lpInFormat).biClrUsed == 0 as DWORD
        && ((*(*This).lpInFormat).biBitCount as c_int) <= 8 as c_int
    {
        (*(*This).lpInFormat).biClrUsed =
            (1 as DWORD) << (*(*This).lpInFormat).biBitCount;
    }
    if (*(*This).lpInFormat).biSizeImage == 0 as DWORD
        && (*(*This).lpInFormat).biCompression == BI_RGB as DWORD
    {
        (*(*This).lpInFormat).biSizeImage =
            (DIBWIDTHBYTES(*(*This).lpInFormat) * (*(*This).lpInFormat).biHeight) as DWORD;
    }

    if (*(*This).lpInFormat).biCompression == BI_RGB as DWORD && lpBits.is_null() {
        if lpbi.is_null()
            || ((*lpbi).biCompression == BI_RGB as DWORD
                && (*lpbi).biWidth == (*(*This).lpInFormat).biWidth
                && (*lpbi).biHeight == (*(*This).lpInFormat).biHeight
                && (*lpbi).biBitCount == (*(*This).lpInFormat).biBitCount)
        {
            (*This).lpOutFormat = (*This).lpInFormat;
            (*This).lpOutBuffer = DIBPTR((*This).lpInFormat) as LPVOID;
            return AVIERR_OK as HRESULT;
        }
    }

    if (*This).lpOutFormat.is_null() {
        (*This).lpOutFormat = malloc(
            (core::mem::size_of::<BITMAPINFOHEADER>() as size_t)
                + (256 as size_t)
                    * (core::mem::size_of::<RGBQUAD>() as size_t),
        ) as LPBITMAPINFOHEADER;
        if (*This).lpOutFormat.is_null() {
            AVIFILE_CloseCompressor(This);
            return AVIERR_MEMORY as HRESULT;
        }
    }

    if (*This).hic.is_null() {
        let mut fccHandler: FOURCC = 0;

        if (*(*This).lpInFormat).biCompression == BI_RGB as DWORD {
            fccHandler = comptypeDIB as FOURCC;
        } else if (*(*This).lpInFormat).biCompression == BI_RLE8 as DWORD {
            fccHandler = mmioFOURCC('R' as _, 'L' as _, 'E' as _, ' ' as _) as FOURCC;
        } else {
            fccHandler = sInfo.fccHandler as FOURCC;
        }

        if !lpbi.is_null() {
            if (*lpbi).biWidth == 0 as LONG {
                (*lpbi).biWidth = (*(*This).lpInFormat).biWidth;
            }
            if (*lpbi).biHeight == 0 as LONG {
                (*lpbi).biHeight = (*(*This).lpInFormat).biHeight;
            }
        }

        (*This).hic = ICLocate(
            ICTYPE_VIDEO as DWORD,
            fccHandler as DWORD,
            (*This).lpInFormat,
            lpbi,
            ICMODE_DECOMPRESS as WORD,
        );
        if (*This).hic.is_null() {
            AVIFILE_CloseCompressor(This);
            return AVIERR_NOCOMPRESSOR as HRESULT;
        }
    }

    if !lpbi.is_null() {
        if (*lpbi).biClrUsed == 0 as DWORD
            && ((*lpbi).biBitCount as c_int) <= 8 as c_int
        {
            (*lpbi).biClrUsed =
                (1 as u32) << ((*lpbi).biBitCount as c_int);
        }

        memcpy(
            (*This).lpOutFormat as *mut c_void,
            lpbi as *const c_void,
            ((*lpbi).biSize as size_t)
                + ((*lpbi).biClrUsed as size_t)
                    * (core::mem::size_of::<RGBQUAD>() as size_t),
        );
        if ((*lpbi).biBitCount as c_int) <= 8 as c_int {
            ICDecompressGetPalette((*This).hic, (*This).lpInFormat, (*This).lpOutFormat);
        }
    } else {
        if bBestDisplay != 0 {
            ICGetDisplayFormat(
                (*This).hic,
                (*This).lpInFormat,
                (*This).lpOutFormat,
                0 as c_int,
                dx,
                dy,
            );
        } else if ICDecompressGetFormat(
            (*This).hic,
            (*This).lpInFormat,
            (*This).lpOutFormat,
        ) < 0 as LRESULT
        {
            AVIFILE_CloseCompressor(This);
            return AVIERR_NOCOMPRESSOR as HRESULT;
        }
    }

    if (*(*This).lpOutFormat).biClrUsed == 0 as DWORD
        && ((*(*This).lpOutFormat).biBitCount as c_int) <= 8 as c_int
    {
        (*(*This).lpOutFormat).biClrUsed =
            (1 as u32) << (*(*This).lpOutFormat).biBitCount;
    }
    if (*(*This).lpOutFormat).biSizeImage == 0 as DWORD
        && (*(*This).lpOutFormat).biCompression == BI_RGB as DWORD
    {
        (*(*This).lpOutFormat).biSizeImage =
            (DIBWIDTHBYTES(*(*This).lpOutFormat) * (*(*This).lpOutFormat).biHeight) as DWORD;
    }

    if lpBits.is_null() {
        let mut size: DWORD = (*(*This).lpOutFormat).biClrUsed
            * (core::mem::size_of::<RGBQUAD>() as DWORD);

        size = size.wrapping_add(
            (*(*This).lpOutFormat)
                .biSize
                .wrapping_add((*(*This).lpOutFormat).biSizeImage),
        );
        (*This).lpOutFormat = realloc(
            (*This).lpOutFormat as *mut c_void,
            size as size_t,
        ) as LPBITMAPINFOHEADER;
        if (*This).lpOutFormat.is_null() {
            AVIFILE_CloseCompressor(This);
            return AVIERR_MEMORY as HRESULT;
        }
        (*This).lpOutBuffer = DIBPTR((*This).lpOutFormat) as LPVOID;
    } else {
        (*This).lpOutBuffer = lpBits;
    }

    if dx == -(1 as INT) {
        dx = (*(*This).lpOutFormat).biWidth as INT;
    }
    if dy == -(1 as INT) {
        dy = (*(*This).lpOutFormat).biHeight as INT;
    }

    if x != 0 as INT || y != 0 as INT {
        if dy as LONG == (*(*This).lpOutFormat).biHeight
            && dx as LONG == (*(*This).lpOutFormat).biWidth
        {
            (*This).bResize = FALSE as BOOL;
        } else {
            (*This).bResize = TRUE as BOOL;
        }
    }

    if (*This).bResize != 0 {
        (*This).x = x as DWORD;
        (*This).y = y as DWORD;
        (*This).dx = dx as DWORD;
        (*This).dy = dy as DWORD;

        if ICDecompressExBegin(
            (*This).hic,
            0 as DWORD,
            (*This).lpInFormat,
            (*This).lpInBuffer,
            0 as c_int,
            0 as c_int,
            (*(*This).lpInFormat).biWidth as c_int,
            (*(*This).lpInFormat).biHeight as c_int,
            (*This).lpOutFormat,
            (*This).lpOutBuffer,
            x,
            y,
            dx,
            dy,
        ) == ICERR_OK as LRESULT
        {
            return AVIERR_OK as HRESULT;
        }
    } else if ICDecompressBegin((*This).hic, (*This).lpInFormat, (*This).lpOutFormat)
        == ICERR_OK as LRESULT
    {
        return AVIERR_OK as HRESULT;
    }

    AVIFILE_CloseCompressor(This);

    return AVIERR_COMPRESSOR as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_CreateGetFrame(pStream: PAVISTREAM) -> PGETFRAME {
    let mut pg: *mut IGetFrameImpl = core::ptr::null_mut::<IGetFrameImpl>();
    if pStream.is_null() {
        return core::ptr::null_mut::<IGetFrame>();
    }
    pg = calloc((1 as size_t) as _, (core::mem::size_of::<IGetFrameImpl>() as size_t) as _) as *mut IGetFrameImpl;
    if !pg.is_null() {
        (*pg).IGetFrame_iface.lpVtbl = &raw const igetframeVtbl as *const IGetFrameVtbl;
        (*pg).ref_ = 1 as LONG;
        (*pg).lCurrentFrame = -(1 as LONG);
        (*pg).pStream = pStream;
        IAVIStream_AddRef(pStream);
    }
    return &raw mut (*pg).IGetFrame_iface;
}

// COM vtable tables — generated from getframe.c by vtbl_gen.py
/// getframe.c:478 `static const IGetFrameVtbl igetframeVtbl`  (slot order: rust:types_amd64.rs)
pub static igetframeVtbl: IGetFrameVtbl = IGetFrameVtbl {
    QueryInterface: Some(IGetFrame_fnQueryInterface),
    AddRef: Some(IGetFrame_fnAddRef),
    Release: Some(IGetFrame_fnRelease),
    GetFrame: Some(IGetFrame_fnGetFrame),
    Begin: Some(IGetFrame_fnBegin),
    End: Some(IGetFrame_fnEnd),
    SetFormat: Some(IGetFrame_fnSetFormat),
};
