use crate::windowscodecs::bmpdecode::BmpDecoder_FindIconMask;
use crate::windowscodecs::bmpdecode::BmpDecoder_GetWICDecoder;
use crate::windowscodecs::bmpdecode::IcoDibDecoder_CreateInstance;
use crate::windowscodecs::converter::pixelformat;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----


#[repr(C, packed)]
pub struct ICONDIRENTRY {
    pub bWidth: BYTE,
    pub bHeight: BYTE,
    pub bColorCount: BYTE,
    pub bReserved: BYTE,
    pub wPlanes: WORD,
    pub wBitCount: WORD,
    pub dwDIBSize: DWORD,
    pub dwDIBOffset: DWORD,
}

#[repr(C, packed)]
pub struct ICONHEADER {
    pub idReserved: WORD,
    pub idType: WORD,
    pub idCount: WORD,
}

#[repr(C)]
pub struct IcoDecoder {
    pub IWICBitmapDecoder_iface: IWICBitmapDecoder,
    pub ref_: LONG,
    pub initialized: BOOL,
    pub stream: *mut IStream,
    pub header: ICONHEADER,
    pub lock: CRITICAL_SECTION, // must be held when accessing stream
}

#[repr(C)]
pub struct IcoFrameDecode {
    pub IWICBitmapFrameDecode_iface: IWICBitmapFrameDecode,
    pub ref_: LONG,
    pub width: UINT,
    pub height: UINT,
    pub dpiX: f64,
    pub dpiY: f64,
    pub bits: *mut BYTE,
}

unsafe extern "C" fn impl_from_IWICBitmapDecoder(iface: *mut IWICBitmapDecoder) -> *mut IcoDecoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IcoDecoder, IWICBitmapDecoder_iface)) as *mut IcoDecoder;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameDecode(
    iface: *mut IWICBitmapFrameDecode,
) -> *mut IcoFrameDecode {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IcoFrameDecode, IWICBitmapFrameDecode_iface),
    ) as *mut IcoFrameDecode;
}

unsafe extern "system" fn IcoFrameDecode_QueryInterface(iface: *mut IWICBitmapFrameDecode, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IcoFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0 ||
        IsEqualIID!(&raw const IID_IWICBitmapSource, iid) != 0 ||
        IsEqualIID!(&raw const IID_IWICBitmapFrameDecode, iid) != 0
    {
        *ppv = &raw mut (*This).IWICBitmapFrameDecode_iface as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn IcoFrameDecode_AddRef(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut IcoFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn IcoFrameDecode_Release(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut IcoFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        free((*This).bits as *mut ::core::ffi::c_void);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn IcoFrameDecode_GetSize(
    iface: *mut IWICBitmapFrameDecode,
    puiWidth: *mut UINT,
    puiHeight: *mut UINT,
) -> HRESULT {
    let This: *mut IcoFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    *puiWidth = (*This).width;
    *puiHeight = (*This).height;

    TRACE!(
        "(%p) -> (%i,%i)\n",
        iface,
        *puiWidth,
        *puiHeight
    );

    return S_OK;
}

unsafe extern "system" fn IcoFrameDecode_GetPixelFormat(iface: *mut IWICBitmapFrameDecode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT {
    let _ = iface;
    memcpy(pPixelFormat as *mut core::ffi::c_void, core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA) as *const core::ffi::c_void, core::mem::size_of::<GUID>() as usize);
    return S_OK;
}

unsafe extern "system" fn IcoFrameDecode_GetResolution(iface: *mut IWICBitmapFrameDecode, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT {
    let mut This: *mut IcoFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    *pDpiX = (*This).dpiX;
    *pDpiY = (*This).dpiY;

    return S_OK;
}
unsafe extern "system" fn IcoFrameDecode_CopyPalette(
    iface: *mut IWICBitmapFrameDecode,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIPalette);
    WINCODEC_ERR_PALETTEUNAVAILABLE
}

unsafe extern "system" fn IcoFrameDecode_CopyPixels(
    iface: *mut IWICBitmapFrameDecode,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
) -> HRESULT {
    let This: *mut IcoFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);
    return copy_pixels(
        32 as UINT,
        (*This).bits,
        (*This).width,
        (*This).height,
        (*This).width.wrapping_mul(4 as UINT) as INT,
        prc,
        cbStride,
        cbBufferSize,
        pbBuffer,
    );
}
unsafe extern "system" fn IcoFrameDecode_GetMetadataQueryReader(
    iface: *mut IWICBitmapFrameDecode,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIMetadataQueryReader);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn IcoFrameDecode_GetColorContexts(
    iface: *mut IWICBitmapFrameDecode,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}

unsafe extern "system" fn IcoFrameDecode_GetThumbnail(iface: *mut IWICBitmapFrameDecode, ppIThumbnail: *mut *mut IWICBitmapSource) -> HRESULT {
    return IWICBitmapFrameDecode_QueryInterface(iface, core::ptr::addr_of!(IID_IWICBitmapSource), ppIThumbnail as *mut *mut core::ffi::c_void);
}

unsafe extern "C" fn pixel_set_trans(pixel: *mut DWORD, transparent: BOOL) {
    if transparent != 0 {
        *pixel = 0;
    } else {
        *pixel |= 0xff000000;
    }
}

unsafe extern "C" fn ReadIcoDib(stream: *mut IStream, result: *mut IcoFrameDecode) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut bmp_decoder: *mut BmpDecoder = core::ptr::null_mut();
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut framedecode: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut pixelformat: WICPixelFormatGUID = core::mem::zeroed();
    let mut source: *mut IWICBitmapSource = core::ptr::null_mut();
    let mut has_alpha: BOOL = FALSE as BOOL;
    let mut rc: WICRect = core::mem::zeroed();

    hr = IcoDibDecoder_CreateInstance(core::ptr::addr_of_mut!(bmp_decoder));
    if hr >= 0 {
        BmpDecoder_GetWICDecoder(bmp_decoder, core::ptr::addr_of_mut!(decoder));
        hr = IWICBitmapDecoder_Initialize(decoder, stream, WICDecodeMetadataCacheOnLoad);

        if hr >= 0 {
            hr = IWICBitmapDecoder_GetFrame(
                decoder,
                0 as UINT,
                core::ptr::addr_of_mut!(framedecode),
            );
        }

        if hr >= 0 {
            hr = IWICBitmapFrameDecode_GetSize(
                framedecode,
                core::ptr::addr_of_mut!((*result).width),
                core::ptr::addr_of_mut!((*result).height),
            );

            if hr >= 0 {
                (*result).bits = malloc(
                    (*result)
                        .width
                        .wrapping_mul((*result).height)
                        .wrapping_mul(4 as UINT) as usize,
                ) as *mut BYTE;
                if (*result).bits.is_null() {
                    hr = E_OUTOFMEMORY;
                }
            }

            if hr >= 0 {
                hr = IWICBitmapFrameDecode_GetPixelFormat(framedecode, core::ptr::addr_of_mut!(pixelformat));
            }

            if IsEqualGUID!(
                core::ptr::addr_of!(pixelformat),
                core::ptr::addr_of!(GUID_WICPixelFormat32bppBGR),
            ) != false
                || IsEqualGUID!(
                    core::ptr::addr_of!(pixelformat),
                    core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA),
                ) != false
            {
                source = framedecode as *mut IWICBitmapSource;
                IWICBitmapSource_AddRef(source);
                has_alpha = TRUE as BOOL;
            } else {
                hr = WICConvertBitmapSource(
                    core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA),
                    framedecode as *mut IWICBitmapSource,
                    core::ptr::addr_of_mut!(source),
                );
                has_alpha = FALSE as BOOL;
            }

            if hr >= 0 {
                rc.X = 0 as INT;
                rc.Y = 0 as INT;
                rc.Width = (*result).width as INT;
                rc.Height = (*result).height as INT;
                hr = IWICBitmapSource_CopyPixels(
                    source,
                    core::ptr::addr_of_mut!(rc),
                    (*result).width.wrapping_mul(4 as UINT),
                    (*result)
                        .width
                        .wrapping_mul((*result).height)
                        .wrapping_mul(4 as UINT),
                    (*result).bits,
                );

                IWICBitmapSource_Release(source);
            }

            if hr >= 0 {
                hr = IWICBitmapFrameDecode_GetResolution(
                    framedecode,
                    core::ptr::addr_of_mut!((*result).dpiX),
                    core::ptr::addr_of_mut!((*result).dpiY),
                );
            }

            IWICBitmapFrameDecode_Release(framedecode);
        }

        if hr >= 0 && has_alpha != 0 {
            /* If the alpha channel is fully transparent, we should ignore it. */
            let mut nonzero_alpha: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut i: UINT = 0;

            i = 0 as UINT;
            while i < (*result).height.wrapping_mul((*result).width) {
                if *(*result)
                    .bits
                    .offset(
                        i.wrapping_mul(4 as UINT)
                            .wrapping_add(3 as UINT) as isize,
                    ) as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int
                {
                    nonzero_alpha = 1 as ::core::ffi::c_int;
                    break;
                }
                i = i.wrapping_add(1);
            }

            if nonzero_alpha == 0 {
                i = 0 as UINT;
                while i < (*result).height.wrapping_mul((*result).width) {
                    *(*result).bits.offset(
                        i.wrapping_mul(4 as UINT)
                            .wrapping_add(3 as UINT) as isize,
                    ) = 0xff as BYTE;
                    i = i.wrapping_add(1);
                }

                has_alpha = FALSE as BOOL;
            }
        }

        if hr >= 0 && has_alpha == 0 {
            /* set alpha data based on the AND mask */
            let mut andBytesPerRow: UINT = (*result)
                .width
                .wrapping_add(31 as UINT)
                .wrapping_div(32 as UINT)
                .wrapping_mul(4 as UINT);
            let mut andBytes: UINT = andBytesPerRow.wrapping_mul((*result).height);
            let mut andStride: INT = 0;
            let mut tempdata: *mut BYTE = core::ptr::null_mut();
            let mut andRow: *mut BYTE = core::ptr::null_mut();
            let mut bitsRow: *mut BYTE = core::ptr::null_mut();
            let mut bitsStride: UINT = (*result).width.wrapping_mul(4 as UINT);
            let mut x: UINT = 0;
            let mut y: UINT = 0;
            let mut offset: ULONG = 0;
            let mut bytesread: ULONG = 0;
            let mut seek: LARGE_INTEGER = core::mem::zeroed();
            let mut topdown: ::core::ffi::c_int = 0;

            BmpDecoder_FindIconMask(
                bmp_decoder,
                core::ptr::addr_of_mut!(offset),
                core::ptr::addr_of_mut!(topdown),
            );

            if offset != 0 {
                seek.QuadPart = offset as i64;

                hr = IStream_Seek(
                    stream,
                    seek,
                    STREAM_SEEK_SET as DWORD,
                    core::ptr::null_mut(),
                );

                if hr >= 0 {
                    tempdata = malloc(andBytes as usize) as *mut BYTE;
                    if tempdata.is_null() {
                        hr = E_OUTOFMEMORY;
                    }
                }

                if hr >= 0 {
                    hr = IStream_Read(
                        stream,
                        tempdata as *mut ::core::ffi::c_void,
                        andBytes as ULONG,
                        core::ptr::addr_of_mut!(bytesread),
                    );
                }

                if hr >= 0 && bytesread == andBytes as ULONG {
                    if topdown != 0 {
                        andStride = andBytesPerRow as INT;
                        andRow = tempdata;
                    } else {
                        andStride = andBytesPerRow.wrapping_neg() as INT;
                        andRow = tempdata.offset(
                            (*result)
                                .height
                                .wrapping_sub(1 as UINT)
                                .wrapping_mul(andBytesPerRow) as isize,
                        );
                    }

                    bitsRow = (*result).bits;
                    y = 0 as UINT;
                    while y < (*result).height {
                        let mut andByte: *mut BYTE = andRow;
                        let mut bitsPixel: *mut DWORD = bitsRow as *mut DWORD;
                        x = 0 as UINT;
                        while x < (*result).width {
                            let fresh15 = andByte;
                            andByte = andByte.offset(1);
                            let andVal: BYTE = *fresh15;

                            let fresh16 = bitsPixel;
                            bitsPixel = bitsPixel.offset(1);
                            pixel_set_trans(
                                fresh16,
                                ((andVal as BOOL) >> 7) & 1,
                            );
                            if x.wrapping_add(1 as UINT) < (*result).width {
                                let fresh17 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh17,
                                    ((andVal as BOOL) >> 6) & 1,
                                );
                            }
                            if x.wrapping_add(2 as UINT) < (*result).width {
                                let fresh18 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh18,
                                    ((andVal as BOOL) >> 5) & 1,
                                );
                            }
                            if x.wrapping_add(3 as UINT) < (*result).width {
                                let fresh19 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh19,
                                    ((andVal as BOOL) >> 4) & 1,
                                );
                            }
                            if x.wrapping_add(4 as UINT) < (*result).width {
                                let fresh20 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh20,
                                    ((andVal as BOOL) >> 3) & 1,
                                );
                            }
                            if x.wrapping_add(5 as UINT) < (*result).width {
                                let fresh21 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh21,
                                    ((andVal as BOOL) >> 2) & 1,
                                );
                            }
                            if x.wrapping_add(6 as UINT) < (*result).width {
                                let fresh22 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh22,
                                    ((andVal as BOOL) >> 1) & 1,
                                );
                            }
                            if x.wrapping_add(7 as UINT) < (*result).width {
                                let fresh23 = bitsPixel;
                                bitsPixel = bitsPixel.offset(1);
                                pixel_set_trans(
                                    fresh23,
                                    (andVal as BOOL) & 1,
                                );
                            }
                            x = x.wrapping_add(8 as UINT);
                        }
                        andRow = andRow.offset(andStride as isize);
                        bitsRow = bitsRow.offset(bitsStride as isize);
                        y = y.wrapping_add(1);
                    }
                }

                free(tempdata as *mut ::core::ffi::c_void);
            }
        }

        IWICBitmapDecoder_Release(decoder);
    }

    return hr;
}

unsafe extern "C" fn ReadIcoPng(
    mut stream: *mut IStream,
    mut result: *mut IcoFrameDecode,
) -> HRESULT {
    let mut decoder: *mut IWICBitmapDecoder = ::core::ptr::null_mut::<IWICBitmapDecoder>();
    let mut sourceFrame: *mut IWICBitmapFrameDecode =
        ::core::ptr::null_mut::<IWICBitmapFrameDecode>();
    let mut sourceBitmap: *mut IWICBitmapSource = ::core::ptr::null_mut::<IWICBitmapSource>();
    let mut rect: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let mut hr: HRESULT = 0;
    'end: {
        hr = PngDecoder_CreateInstance(
            &raw const IID_IWICBitmapDecoder,
            &raw mut decoder as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'end;
        }
        hr = IWICBitmapDecoder_Initialize(decoder, stream, WICDecodeMetadataCacheOnLoad);
        if hr < 0 {
            break 'end;
        }
        hr = IWICBitmapDecoder_GetFrame(decoder, 0 as UINT, &raw mut sourceFrame);
        if hr < 0 {
            break 'end;
        }
        hr = WICConvertBitmapSource(
            &raw const GUID_WICPixelFormat32bppBGRA,
            sourceFrame as *mut IWICBitmapSource,
            &raw mut sourceBitmap,
        );
        if hr < 0 {
            break 'end;
        }
        hr = IWICBitmapFrameDecode_GetSize(
            sourceFrame,
            &raw mut (*result).width,
            &raw mut (*result).height,
        );
        if hr < 0 {
            break 'end;
        }
        hr = IWICBitmapFrameDecode_GetResolution(
            sourceFrame,
            &raw mut (*result).dpiX,
            &raw mut (*result).dpiY,
        );
        if hr < 0 {
            break 'end;
        }
        (*result).bits = malloc(
            (4 as UINT)
                .wrapping_mul((*result).width)
                .wrapping_mul((*result).height) as usize,
        ) as *mut BYTE;
        if (*result).bits.is_null() {
            hr = E_OUTOFMEMORY;
            break 'end;
        }
        rect.X = 0 as INT;
        rect.Y = 0 as INT;
        rect.Width = (*result).width as INT;
        rect.Height = (*result).height as INT;
        hr = IWICBitmapSource_CopyPixels(
            sourceBitmap,
            &raw mut rect,
            (4 as UINT).wrapping_mul((*result).width),
            (4 as UINT)
                .wrapping_mul((*result).width)
                .wrapping_mul((*result).height),
            (*result).bits,
        );
    }
    if !decoder.is_null() {
        IWICBitmapDecoder_Release(decoder);
    }
    if !sourceFrame.is_null() {
        IWICBitmapFrameDecode_Release(sourceFrame);
    }
    if !sourceBitmap.is_null() {
        IWICBitmapSource_Release(sourceBitmap);
    }
    return hr;
}

unsafe extern "system" fn IcoDecoder_QueryInterface(iface: *mut IWICBitmapDecoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IcoDecoder = impl_from_IWICBitmapDecoder(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0
        || IsEqualIID!(&raw const IID_IWICBitmapDecoder, iid) != 0
    {
        *ppv = &raw mut (*This).IWICBitmapDecoder_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn IcoDecoder_AddRef(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut IcoDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    return ref_0;
}

unsafe extern "system" fn IcoDecoder_Release(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut IcoDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn IcoDecoder_QueryCapability(
    mut iface: *mut IWICBitmapDecoder,
    mut stream: *mut IStream,
    mut capability: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;

    TRACE!("(%p,%p,%p)\n", iface, stream, capability);

    if stream.is_null() || capability.is_null() {
        return E_INVALIDARG;
    }

    hr = IWICBitmapDecoder_Initialize(iface, stream, WICDecodeMetadataCacheOnDemand);
    if hr != S_OK {
        return hr;
    }

    *capability = WICBitmapDecoderCapabilityCanDecodeAllImages as DWORD;
    return S_OK;
}

unsafe extern "system" fn IcoDecoder_Initialize(iface: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT {
    let mut This: *mut IcoDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut bytesread: ULONG = 0;
    let mut statstg: STATSTG = core::mem::zeroed();
    let mut i: u32;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if (*This).initialized != 0 {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        seek.QuadPart = 0 as LONGLONG;
        hr = IStream_Seek(pIStream, seek, STREAM_SEEK_SET as DWORD, core::ptr::null_mut::<ULARGE_INTEGER>());
        if hr < 0 {
            break 'end;
        }

        hr = IStream_Read(
            pIStream,
            core::ptr::addr_of_mut!((*This).header) as *mut core::ffi::c_void,
            core::mem::size_of::<ICONHEADER>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 {
            break 'end;
        }

        if bytesread as usize != core::mem::size_of::<ICONHEADER>() {
            hr = WINCODEC_ERR_STREAMREAD;
            break 'end;
        }

        if (*This).header.idReserved as core::ffi::c_int != 0
            || (*This).header.idType as core::ffi::c_int != 1
        {
            hr = E_FAIL;
            break 'end;
        }

        hr = IStream_Stat(pIStream, core::ptr::addr_of_mut!(statstg), STATFLAG_NONAME as DWORD);
        if hr < 0 {
            WARN!("Stat() failed, hr %#lx.\n", hr);
            break 'end;
        }

        i = 0 as u32;
        while i < (*This).header.idCount as u32 {
            let mut direntry: ICONDIRENTRY = core::mem::zeroed();

            hr = IStream_Read(
                pIStream,
                core::ptr::addr_of_mut!(direntry) as *mut core::ffi::c_void,
                core::mem::size_of::<ICONDIRENTRY>() as ULONG,
                core::ptr::addr_of_mut!(bytesread),
            );
            if hr < 0 {
                break 'end;
            }

            if bytesread as usize != core::mem::size_of::<ICONDIRENTRY>()
                || (direntry.dwDIBSize.wrapping_add(direntry.dwDIBOffset) as ULONGLONG > statstg.cbSize.QuadPart)
            {
                hr = WINCODEC_ERR_BADIMAGE;
                break 'end;
            }
            i = i.wrapping_add(1);
        }

        (*This).initialized = (TRUE as i32);
        (*This).stream = pIStream;
        IStream_AddRef(pIStream);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn IcoDecoder_GetContainerFormat(iface: *mut IWICBitmapDecoder, pguidContainerFormat: *mut GUID) -> HRESULT {
    memcpy(pguidContainerFormat as *mut core::ffi::c_void, core::ptr::addr_of!(GUID_ContainerFormatIco) as *const core::ffi::c_void, core::mem::size_of::<GUID>());
    return S_OK;
}

unsafe extern "system" fn IcoDecoder_GetDecoderInfo(
    mut iface: *mut IWICBitmapDecoder,
    mut ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, ppIDecoderInfo);
    return get_decoder_info(core::ptr::addr_of!(CLSID_WICIcoDecoder), ppIDecoderInfo);
}
unsafe extern "system" fn IcoDecoder_CopyPalette(
    iface: *mut IWICBitmapDecoder,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIPalette);
    WINCODEC_ERR_PALETTEUNAVAILABLE
}
unsafe extern "system" fn IcoDecoder_GetMetadataQueryReader(
    iface: *mut IWICBitmapDecoder,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIMetadataQueryReader);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn IcoDecoder_GetPreview(
    iface: *mut IWICBitmapDecoder,
    ppIBitmapSource: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIBitmapSource);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn IcoDecoder_GetColorContexts(
    iface: *mut IWICBitmapDecoder,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn IcoDecoder_GetThumbnail(
    iface: *mut IWICBitmapDecoder,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIThumbnail);
    WINCODEC_ERR_CODECNOTHUMBNAIL
}

unsafe extern "system" fn IcoDecoder_GetFrameCount(iface: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT {
    let This: *mut IcoDecoder = impl_from_IWICBitmapDecoder(iface);

    if pCount.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    *pCount = if (*This).initialized != 0 {
        (*This).header.idCount as UINT
    } else {
        0
    };
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    WINE_TRACE!("(%p) <-- %d\n", iface, *pCount);

    return S_OK;
}

unsafe extern "system" fn IcoDecoder_GetFrame(
    iface: *mut IWICBitmapDecoder,
    index: UINT,
    ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode,
) -> HRESULT {
    let This: *mut IcoDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut result: *mut IcoFrameDecode = core::ptr::null_mut();
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut offset: ULARGE_INTEGER = core::mem::zeroed();
    let mut length: ULARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut bytesread: ULONG = 0;
    let mut entry: ICONDIRENTRY = core::mem::zeroed();
    let mut substream: *mut IWICStream = core::ptr::null_mut();
    let mut magic: DWORD = 0;

    TRACE!("(%p,%u,%p)\n", iface, index, ppIBitmapFrame);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'fail: {
        if (*This).initialized == 0 {
            hr = WINCODEC_ERR_FRAMEMISSING;
            break 'fail;
        }

        if (((*This).header.idCount) as u32) < index {
            hr = E_INVALIDARG;
            break 'fail;
        }

        result = malloc(core::mem::size_of::<IcoFrameDecode>() as usize) as *mut IcoFrameDecode;
        if result.is_null() {
            hr = E_OUTOFMEMORY;
            break 'fail;
        }

        (*result).IWICBitmapFrameDecode_iface.lpVtbl = core::ptr::addr_of!(IcoFrameDecode_Vtbl);
        (*result).ref_ = 1;
        (*result).bits = core::ptr::null_mut();

        /* read the icon entry */
        seek.QuadPart = (core::mem::size_of::<ICONHEADER>()
            + core::mem::size_of::<ICONDIRENTRY>() * index as usize) as LONGLONG;
        hr = IStream_Seek(
            (*This).stream,
            seek,
            STREAM_SEEK_SET,
            0 as *mut ULARGE_INTEGER,
        );
        if hr < 0 {
            break 'fail;
        }

        hr = IStream_Read(
            (*This).stream,
            core::ptr::addr_of_mut!(entry) as *mut core::ffi::c_void,
            core::mem::size_of::<ICONDIRENTRY>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread != (core::mem::size_of::<ICONDIRENTRY>()) as _ {
            break 'fail;
        }

        /* create a stream object for this icon */
        hr = StreamImpl_Create(core::ptr::addr_of_mut!(substream));
        if hr < 0 {
            break 'fail;
        }

        offset.QuadPart = entry.dwDIBOffset as ULONGLONG;
        length.QuadPart = entry.dwDIBSize as ULONGLONG;
        hr = IWICStream_InitializeFromIStreamRegion(substream, (*This).stream, offset, length);
        if hr < 0 {
            break 'fail;
        }

        /* read the bitmapinfo size or magic number */
        hr = IWICStream_Read(
            substream,
            core::ptr::addr_of_mut!(magic) as *mut core::ffi::c_void,
            core::mem::size_of::<DWORD>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread as usize != core::mem::size_of::<DWORD>() {
            break 'fail;
        }

        /* forward to the appropriate decoding function based on the magic number */
        if magic == core::mem::size_of::<BITMAPCOREHEADER>() as DWORD
            || magic == 64 /* sizeof(BITMAPCOREHEADER2) */
            || magic == core::mem::size_of::<BITMAPINFOHEADER>() as DWORD
            || magic == core::mem::size_of::<BITMAPV4HEADER>() as DWORD
            || magic == core::mem::size_of::<BITMAPV5HEADER>() as DWORD
        {
            hr = ReadIcoDib(substream as *mut IStream, result);
        } else if magic == 0x474e5089 {
            hr = ReadIcoPng(substream as *mut IStream, result);
        } else {
            FIXME!("Unrecognized ICO frame magic: %lx\n", magic);
            hr = E_FAIL;
        }
        if hr < 0 {
            break 'fail;
        }

        *ppIBitmapFrame = core::ptr::addr_of_mut!((*result).IWICBitmapFrameDecode_iface);

        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

        IWICStream_Release(substream);

        return S_OK;
    }

    // fail:
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    free(result as *mut core::ffi::c_void);
    if !substream.is_null() {
        IWICStream_Release(substream);
    }
    if hr >= 0 {
        hr = E_FAIL;
    }

    TRACE!("<-- %lx\n", hr);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn IcoDecoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut IcoDecoder = core::ptr::null_mut();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("(%s,%p)\n", debugstr_guid(iid as *const GUID), ppv);
    *ppv = core::ptr::null_mut();
    This = malloc(core::mem::size_of::<IcoDecoder>()) as *mut IcoDecoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IWICBitmapDecoder_iface.lpVtbl = core::ptr::addr_of!(IcoDecoder_Vtbl);
    (*This).ref_ = 1;
    (*This).stream = core::ptr::null_mut();
    (*This).initialized = (FALSE as i32);
    if true {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    } else {
        InitializeCriticalSectionEx(
            core::ptr::addr_of_mut!((*This).lock),
            0,
            RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
        );
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        b"__FILE__: IcoDecoder.lock\0" as *const u8
            as *const core::ffi::c_char as DWORD_PTR;

    ret = IWICBitmapDecoder_QueryInterface(
        core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface),
        iid,
        ppv,
    );
    IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));

    return ret;
}

// COM vtable tables — generated from icoformat.c by vtbl_gen.py
/// icoformat.c:204 `static const IWICBitmapFrameDecodeVtbl IcoFrameDecode_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IcoFrameDecode_Vtbl: IWICBitmapFrameDecodeVtbl = IWICBitmapFrameDecodeVtbl {
    QueryInterface: Some(IcoFrameDecode_QueryInterface),
    AddRef: Some(IcoFrameDecode_AddRef),
    Release: Some(IcoFrameDecode_Release),
    GetSize: Some(IcoFrameDecode_GetSize),
    GetPixelFormat: Some(IcoFrameDecode_GetPixelFormat),
    GetResolution: Some(IcoFrameDecode_GetResolution),
    CopyPalette: Some(IcoFrameDecode_CopyPalette),
    CopyPixels: Some(IcoFrameDecode_CopyPixels),
    GetMetadataQueryReader: Some(IcoFrameDecode_GetMetadataQueryReader),
    GetColorContexts: Some(IcoFrameDecode_GetColorContexts),
    GetThumbnail: Some(IcoFrameDecode_GetThumbnail),
};

/// icoformat.c:740 `static const IWICBitmapDecoderVtbl IcoDecoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IcoDecoder_Vtbl: IWICBitmapDecoderVtbl = IWICBitmapDecoderVtbl {
    QueryInterface: Some(IcoDecoder_QueryInterface),
    AddRef: Some(IcoDecoder_AddRef),
    Release: Some(IcoDecoder_Release),
    QueryCapability: Some(IcoDecoder_QueryCapability),
    Initialize: Some(IcoDecoder_Initialize),
    GetContainerFormat: Some(IcoDecoder_GetContainerFormat),
    GetDecoderInfo: Some(IcoDecoder_GetDecoderInfo),
    CopyPalette: Some(IcoDecoder_CopyPalette),
    GetMetadataQueryReader: Some(IcoDecoder_GetMetadataQueryReader),
    GetPreview: Some(IcoDecoder_GetPreview),
    GetColorContexts: Some(IcoDecoder_GetColorContexts),
    GetThumbnail: Some(IcoDecoder_GetThumbnail),
    GetFrameCount: Some(IcoDecoder_GetFrameCount),
    GetFrame: Some(IcoDecoder_GetFrame),
};

// The C declares these inside #include "pshpack1.h": on-disk file headers, read and
// written with sizeof. Unpacked `repr(C)` padded them, so every header read or written
// was misaligned (gifformat's twins broke every Rust-encoded GIF). Sizes are the C's,
// measured with clang under pack(1).
const _: () = assert!(core::mem::size_of::<ICONDIRENTRY>() == 16);
const _: () = assert!(core::mem::size_of::<ICONHEADER>() == 6);
