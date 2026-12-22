use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut bitfields_formats: [bitfields_format; 7] =
    [
        bitfields_format {
            bitcount: 16 as WORD,
            redmask: 0x7c00 as DWORD,
            greenmask: 0x3e0 as DWORD,
            bluemask: 0x1f as DWORD,
            alphamask: 0 as DWORD,
            pixelformat: &raw const GUID_WICPixelFormat16bppBGR555,
            read_data_func: Some(
                BmpFrameDecode_ReadUncompressed as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
            ),
        },
        bitfields_format {
            bitcount: 16 as WORD,
            redmask: 0xf800 as DWORD,
            greenmask: 0x7e0 as DWORD,
            bluemask: 0x1f as DWORD,
            alphamask: 0 as DWORD,
            pixelformat: &raw const GUID_WICPixelFormat16bppBGR565,
            read_data_func: Some(
                BmpFrameDecode_ReadUncompressed as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
            ),
        },
        bitfields_format {
            bitcount: 32 as WORD,
            redmask: 0xff0000 as DWORD,
            greenmask: 0xff00 as DWORD,
            bluemask: 0xff as DWORD,
            alphamask: 0 as DWORD,
            pixelformat: &raw const GUID_WICPixelFormat32bppBGR,
            read_data_func: Some(
                BmpFrameDecode_ReadUncompressed as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
            ),
        },
        bitfields_format {
            bitcount: 32 as WORD,
            redmask: 0xff0000 as DWORD,
            greenmask: 0xff00 as DWORD,
            bluemask: 0xff as DWORD,
            alphamask: 0xff000000 as DWORD,
            pixelformat: &raw const GUID_WICPixelFormat32bppBGRA,
            read_data_func: Some(
                BmpFrameDecode_ReadUncompressed as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
            ),
        },
        bitfields_format {
            bitcount: 32 as WORD,
            redmask: 0xff000000 as DWORD,
            greenmask: 0xff0000 as DWORD,
            bluemask: 0xff00 as DWORD,
            alphamask: 0xff as DWORD,
            pixelformat: &raw const GUID_WICPixelFormat32bppBGR,
            read_data_func: Some(
                BmpFrameDecode_ReadABGRasBGR as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
            ),
        },
        bitfields_format {
            bitcount: 32 as WORD,
            redmask: 0xff as DWORD,
            greenmask: 0xff00 as DWORD,
            bluemask: 0xff0000 as DWORD,
            alphamask: 0 as DWORD,
            pixelformat: &raw const GUID_WICPixelFormat32bppBGR,
            read_data_func: Some(
                BmpFrameDecode_ReadRGB8 as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
            ),
        },
        bitfields_format {
            bitcount: 0 as WORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
            pixelformat: ::core::ptr::null::<WICPixelFormatGUID>(),
            read_data_func: None,
        },
    ];

// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug-channel macro, expanded by the crate's macros.
// COBJMACROS: flag-only define, no Rust equivalent.

#[repr(C)]
pub struct BITMAPCOREHEADER2 {
    pub bc2Size: DWORD,
    pub bc2Width: DWORD,
    pub bc2Height: DWORD,
    pub bc2Planes: WORD,
    pub bc2BitCount: WORD,
    pub bc2Compression: DWORD,
    pub bc2SizeImage: DWORD,
    pub bc2XRes: DWORD,
    pub bc2YRes: DWORD,
    pub bc2ClrUsed: DWORD,
    pub bc2ClrImportant: DWORD,
    pub bc2ResUnit: WORD,
    pub bc2Reserved: WORD,
    pub bc2Orientation: WORD,
    pub bc2Halftoning: WORD,
    pub bc2HalftoneSize1: DWORD,
    pub bc2HalftoneSize2: DWORD,
    pub bc2ColorSpace: DWORD,
    pub bc2AppData: DWORD,
}

pub type ReadDataFunc = Option<unsafe extern "C" fn(This: *mut BmpDecoder) -> HRESULT>;

#[repr(C)]
pub struct bitfields_format {
    pub bitcount: WORD, // 0 for end of list
    pub redmask: DWORD,
    pub greenmask: DWORD,
    pub bluemask: DWORD,
    pub alphamask: DWORD,
    pub pixelformat: *const WICPixelFormatGUID,
    pub read_data_func: ReadDataFunc,
}

unsafe extern "C" fn impl_from_IWICBitmapDecoder(iface: *mut IWICBitmapDecoder) -> *mut BmpDecoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BmpDecoder, IWICBitmapDecoder_iface)) as *mut BmpDecoder;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameDecode(
    mut iface: *mut IWICBitmapFrameDecode,
) -> *mut BmpDecoder {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(BmpDecoder, IWICBitmapFrameDecode_iface) as ULONG_PTR,
    ) as *mut BmpDecoder;
}

unsafe extern "system" fn BmpFrameDecode_QueryInterface(iface: *mut IWICBitmapFrameDecode, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameDecode), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BmpFrameDecode_AddRef(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let mut This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);

    return IWICBitmapDecoder_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}

unsafe extern "system" fn BmpFrameDecode_Release(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let mut This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);

    return IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}

unsafe extern "system" fn BmpFrameDecode_GetSize(
    iface: *mut IWICBitmapFrameDecode,
    puiWidth: *mut UINT,
    puiHeight: *mut UINT,
) -> HRESULT {
    let This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);

    if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPCOREHEADER>() as usize {
        let bch: *mut BITMAPCOREHEADER = core::ptr::addr_of_mut!((*This).bih) as *mut BITMAPCOREHEADER;
        *puiWidth = (*bch).bcWidth as UINT;
        *puiHeight = (*bch).bcHeight as UINT;
    } else {
        *puiWidth = (*This).bih.bV5Width as UINT;
        *puiHeight = abs((*This).bih.bV5Height as i32) as UINT;
    }
    return S_OK;
}

unsafe extern "system" fn BmpFrameDecode_GetPixelFormat(
    iface: *mut IWICBitmapFrameDecode,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);
    WINE_TRACE!("(%p,%p)\n", iface, pPixelFormat);
    memcpy(
        pPixelFormat as *mut ::core::ffi::c_void,
        (*This).pixelformat as *const ::core::ffi::c_void,
        ::core::mem::size_of::<GUID>() as size_t,
    );
    return S_OK;
}

unsafe extern "C" fn BmpHeader_GetResolution(mut bih: *mut BITMAPV5HEADER, mut pDpiX: *mut f64, mut pDpiY: *mut f64) -> HRESULT {
    let mut resx: LONG = 0;
    let mut resy: LONG = 0;

    match (*bih).bV5Size {
        // sizeof(BITMAPCOREHEADER2), sizeof(core::mem::size_of::<BITMAPINFOHEADER>()), sizeof(core::mem::size_of::<BITMAPV4HEADER>()), sizeof(core::mem::size_of::<BITMAPV5HEADER>())
        64 | 40 | 108 | 124 => {
            resx = (*bih).bV5XPelsPerMeter;
            resy = (*bih).bV5YPelsPerMeter;
        }
        // default and sizeof(core::mem::size_of::<BITMAPCOREHEADER>()) (12)
        _ => {}
    }

    if resx == 0 || resy == 0 {
        *pDpiX = 96.0;
        *pDpiY = 96.0;
    } else {
        *pDpiX = resx as f64 * 0.0254;
        *pDpiY = resy as f64 * 0.0254;
    }

    return S_OK;
}

unsafe extern "system" fn BmpFrameDecode_GetResolution(
    iface: *mut IWICBitmapFrameDecode,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    let This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);

    return BmpHeader_GetResolution(core::ptr::addr_of_mut!((*This).bih), pDpiX, pDpiY);
}

unsafe extern "system" fn BmpFrameDecode_CopyPalette(
    iface: *mut IWICBitmapFrameDecode,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);
    let mut count: core::ffi::c_int = 0;
    let mut wiccolors: *mut WICColor = core::ptr::null_mut::<WICColor>();
    let mut bgrcolors: *mut RGBTRIPLE = core::ptr::null_mut::<RGBTRIPLE>();
    WINE_TRACE!("(%p,%p)\n", iface, pIPalette);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPCOREHEADER>() as usize {
            let bch: *mut BITMAPCOREHEADER =
                core::ptr::addr_of_mut!((*This).bih) as *mut BITMAPCOREHEADER;
            if (*bch).bcBitCount as core::ffi::c_int <= 8 {
                let mut tablesize: ULONG = 0;
                let mut bytesread: ULONG = 0;
                let mut offset: LARGE_INTEGER = core::mem::zeroed::<LARGE_INTEGER>();
                let mut i: core::ffi::c_int = 0;

                count = 1 << (*bch).bcBitCount as core::ffi::c_int;
                wiccolors = malloc(
                    (core::mem::size_of::<WICColor>() as usize).wrapping_mul(count as usize),
                ) as *mut WICColor;
                tablesize = (core::mem::size_of::<RGBTRIPLE>() as usize)
                    .wrapping_mul(count as usize) as ULONG;
                bgrcolors = malloc(tablesize as usize) as *mut RGBTRIPLE;
                if wiccolors.is_null() || bgrcolors.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'end;
                }

                offset.QuadPart = (*This).palette_offset as LONGLONG;
                hr = IStream_Seek(
                    (*This).stream,
                    offset,
                    STREAM_SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    break 'end;
                }

                hr = IStream_Read(
                    (*This).stream,
                    bgrcolors as *mut core::ffi::c_void,
                    tablesize,
                    core::ptr::addr_of_mut!(bytesread),
                );
                if hr < 0 {
                    break 'end;
                }
                if bytesread != tablesize {
                    hr = E_FAIL;
                    break 'end;
                }

                i = 0;
                while i < count {
                    *wiccolors.offset(i as isize) = (0xff000000 as core::ffi::c_uint
                        | (((*bgrcolors.offset(i as isize)).rgbtRed as core::ffi::c_int)
                            << 16)
                            as core::ffi::c_uint
                        | (((*bgrcolors.offset(i as isize)).rgbtGreen as core::ffi::c_int)
                            << 8)
                            as core::ffi::c_uint
                        | (*bgrcolors.offset(i as isize)).rgbtBlue as core::ffi::c_uint)
                        as WICColor;
                    i += 1;
                }
            } else {
                hr = WINCODEC_ERR_PALETTEUNAVAILABLE;
                break 'end;
            }
        } else {
            if (*This).bih.bV5BitCount as core::ffi::c_int <= 8 {
                let mut tablesize: ULONG = 0;
                let mut bytesread: ULONG = 0;
                let mut offset: LARGE_INTEGER = core::mem::zeroed::<LARGE_INTEGER>();
                let mut i: core::ffi::c_int = 0;

                if (*This).bih.bV5ClrUsed == 0 as DWORD {
                    count = 1 << (*This).bih.bV5BitCount as core::ffi::c_int;
                } else {
                    let a: DWORD = (*This).bih.bV5ClrUsed;
                    let b: DWORD = (1
                        << (*This).bih.bV5BitCount as core::ffi::c_int)
                        as DWORD;
                    count = (if a < b { a } else { b }) as core::ffi::c_int;
                }

                tablesize = (core::mem::size_of::<WICColor>() as usize)
                    .wrapping_mul(count as usize) as ULONG;
                wiccolors = malloc(tablesize as usize) as *mut WICColor;
                if wiccolors.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'end;
                }

                offset.QuadPart = (*This).palette_offset as LONGLONG;
                hr = IStream_Seek(
                    (*This).stream,
                    offset,
                    STREAM_SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    break 'end;
                }

                hr = IStream_Read(
                    (*This).stream,
                    wiccolors as *mut core::ffi::c_void,
                    tablesize,
                    core::ptr::addr_of_mut!(bytesread),
                );
                if hr < 0 {
                    break 'end;
                }
                if bytesread != tablesize {
                    hr = E_FAIL;
                    break 'end;
                }

                i = 0;
                while i < count {
                    *wiccolors.offset(i as isize) |= 0xff000000 as WICColor;
                    i += 1;
                }
            } else {
                hr = WINCODEC_ERR_PALETTEUNAVAILABLE;
                break 'end;
            }
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if hr >= 0 {
        hr = IWICPalette_InitializeCustom(pIPalette, wiccolors, count as UINT);
    }

    free(wiccolors as *mut core::ffi::c_void);
    free(bgrcolors as *mut core::ffi::c_void);
    return hr;
}
unsafe extern "system" fn BmpFrameDecode_CopyPixels(
    iface: *mut IWICBitmapFrameDecode,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
) -> HRESULT {
    let This: *mut BmpDecoder = impl_from_IWICBitmapFrameDecode(iface);
    let mut hr: HRESULT = S_OK as HRESULT;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if (*This).imagedata.is_null() {
        hr = (*This).read_data_func.unwrap_unchecked()(This);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if hr < (0 as HRESULT) {
        return hr;
    }

    hr = BmpFrameDecode_GetSize(iface, core::ptr::addr_of_mut!(width), core::ptr::addr_of_mut!(height));
    if hr < (0 as HRESULT) {
        return hr;
    }

    return copy_pixels(
        (*This).bitsperpixel as UINT,
        (*This).imagedatastart,
        width,
        height,
        (*This).stride,
        prc,
        cbStride,
        cbBufferSize,
        pbBuffer,
    );
}
unsafe extern "system" fn BmpFrameDecode_GetMetadataQueryReader(
    iface: *mut IWICBitmapFrameDecode,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIMetadataQueryReader);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpFrameDecode_GetColorContexts(
    iface: *mut IWICBitmapFrameDecode,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpFrameDecode_GetThumbnail(
    iface: *mut IWICBitmapFrameDecode,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIThumbnail);
    WINCODEC_ERR_CODECNOTHUMBNAIL
}

unsafe extern "C" fn BmpFrameDecode_ReadUncompressed(This: *mut BmpDecoder) -> HRESULT {
    let mut bytesperrow: UINT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut datasize: UINT = 0;
    let mut bottomup: ::core::ffi::c_int = 0;
    let mut hr: HRESULT = 0;
    let mut offbits: LARGE_INTEGER = core::mem::zeroed();
    let mut bytesread: ULONG = 0;

    if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPCOREHEADER>() {
        let bch: *mut BITMAPCOREHEADER = core::ptr::addr_of_mut!((*This).bih) as *mut BITMAPCOREHEADER;
        width = (*bch).bcWidth as UINT;
        height = (*bch).bcHeight as UINT;
        bottomup = 1;
    } else {
        width = (*This).bih.bV5Width as UINT;
        height = abs((*This).bih.bV5Height as ::core::ffi::c_int) as UINT;
        bottomup = ((*This).bih.bV5Height > 0) as ::core::ffi::c_int;
    }

    /* row sizes in BMP files must be divisible by 4 bytes */
    bytesperrow = width
        .wrapping_mul((*This).bitsperpixel as UINT)
        .wrapping_add(31)
        .wrapping_div(32)
        .wrapping_mul(4);
    datasize = bytesperrow.wrapping_mul(height);

    (*This).imagedata = malloc(datasize as usize) as *mut BYTE;
    if (*This).imagedata.is_null() {
        return E_OUTOFMEMORY;
    }

    offbits.QuadPart = (*This).image_offset as LONGLONG;
    hr = IStream_Seek(
        (*This).stream,
        offbits,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    'fail: {
        if hr < 0 {
            break 'fail;
        }

        hr = IStream_Read(
            (*This).stream,
            (*This).imagedata as *mut ::core::ffi::c_void,
            datasize as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread != datasize as ULONG {
            break 'fail;
        }

        if bottomup != 0 {
            (*This).imagedatastart = (*This)
                .imagedata
                .offset(height.wrapping_sub(1).wrapping_mul(bytesperrow) as isize);
            (*This).stride = bytesperrow.wrapping_neg() as INT;
        } else {
            (*This).imagedatastart = (*This).imagedata;
            (*This).stride = bytesperrow as INT;
        }
        return S_OK;
    }

    free((*This).imagedata as *mut ::core::ffi::c_void);
    (*This).imagedata = core::ptr::null_mut::<BYTE>();
    if hr >= 0 {
        hr = E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn BmpFrameDecode_ReadABGRasBGR(This: *mut BmpDecoder) -> HRESULT {
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut pixel: *mut BYTE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IWICBitmapFrameDecode_GetSize(
        core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface),
        core::ptr::addr_of_mut!(width),
        core::ptr::addr_of_mut!(height),
    );

    if hr >= 0 as HRESULT {
        hr = BmpFrameDecode_ReadUncompressed(This);
    }

    if hr >= 0 as HRESULT {
        y = 0 as UINT;
        while y < height {
            pixel = (*This)
                .imagedatastart
                .offset(((*This).stride * (y as INT)) as isize);

            x = 0 as UINT;
            while x < width {
                *pixel.offset(0 as isize) =
                    *pixel.offset(1 as isize);
                *pixel.offset(1 as isize) =
                    *pixel.offset(2 as isize);
                *pixel.offset(2 as isize) =
                    *pixel.offset(3 as isize);
                *pixel.offset(3 as isize) = 0 as BYTE;
                pixel = pixel.offset(4 as isize);
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
    }

    return hr;
}

unsafe extern "C" fn BmpFrameDecode_ReadRGB8(mut This: *mut BmpDecoder) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;

    hr = IWICBitmapFrameDecode_GetSize(
        core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface),
        core::ptr::addr_of_mut!(width),
        core::ptr::addr_of_mut!(height),
    );

    if hr >= 0 as HRESULT {
        hr = BmpFrameDecode_ReadUncompressed(This);
    }

    if hr >= 0 as HRESULT {
        reverse_bgr8(
            ((*This).bitsperpixel / 8 as ::core::ffi::c_int) as UINT,
            (*This).imagedatastart as LPBYTE,
            width,
            height,
            (*This).stride,
        );
    }

    return hr;
}

unsafe extern "C" fn ReadByte(stream: *mut IStream, buffer: *mut BYTE, buffer_size: ULONG, cursor: *mut ULONG, bytesread: *mut ULONG, result: *mut BYTE) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if *bytesread == 0 || *cursor == *bytesread {
        hr = IStream_Read(stream, buffer as *mut ::core::ffi::c_void, buffer_size, bytesread);
        *cursor = 0;
    }

    if hr >= 0 {
        if *cursor < *bytesread {
            let fresh = *cursor;
            *cursor = (*cursor).wrapping_add(1);
            *result = *buffer.offset(fresh as isize);
        } else {
            hr = E_FAIL;
        }
    }

    return hr;
}

unsafe extern "C" fn BmpFrameDecode_ReadRLE8(This: *mut BmpDecoder) -> HRESULT {
    let mut bytesperrow: UINT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut rledata: [BYTE; 4096] = [0; 4096];
    let mut datasize: UINT = 0;
    let mut palettesize: UINT = 0;
    let mut palette: [DWORD; 256] = [0; 256];
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut bgrdata: *mut DWORD;
    let mut hr: HRESULT = 0;
    let mut offbits: LARGE_INTEGER = core::mem::zeroed();
    let mut cursor: ULONG = 0;
    let mut bytesread: ULONG = 0;

    width = (*This).bih.bV5Width as UINT;
    height = abs((*This).bih.bV5Height as core::ffi::c_int) as UINT;
    bytesperrow = width.wrapping_mul(4);
    datasize = bytesperrow.wrapping_mul(height);
    if (*This).bih.bV5ClrUsed != 0 && (*This).bih.bV5ClrUsed < 256 {
        palettesize = (4 as DWORD).wrapping_mul((*This).bih.bV5ClrUsed) as UINT;
    } else {
        palettesize = 4 * 256;
    }

    (*This).imagedata = malloc(datasize as usize) as *mut BYTE;
    'fail: {
        if (*This).imagedata.is_null() {
            hr = E_OUTOFMEMORY;
            break 'fail;
        }

        /* read palette */
        offbits.QuadPart = (*This).palette_offset as i64;
        hr = IStream_Seek(
            (*This).stream,
            offbits,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'fail;
        }

        hr = IStream_Read(
            (*This).stream,
            core::ptr::addr_of_mut!(palette) as *mut DWORD as *mut core::ffi::c_void,
            palettesize as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread != palettesize {
            break 'fail;
        }

        /* read RLE data */
        offbits.QuadPart = (*This).image_offset as i64;
        hr = IStream_Seek(
            (*This).stream,
            offbits,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'fail;
        }

        /* decode RLE */
        bgrdata = (*This).imagedata as *mut DWORD;
        x = 0;
        y = 0;
        cursor = 0;
        bytesread = 0;
        'end: {
            while y < height {
                let mut length: BYTE = 0;
                hr = ReadByte(
                    (*This).stream,
                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                    4096,
                    core::ptr::addr_of_mut!(cursor),
                    core::ptr::addr_of_mut!(bytesread),
                    core::ptr::addr_of_mut!(length),
                );

                if hr < 0 {
                    break 'fail;
                } else if length == 0 {
                    /* escape code */
                    let mut escape: BYTE = 0;
                    hr = ReadByte(
                        (*This).stream,
                        core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                        4096,
                        core::ptr::addr_of_mut!(cursor),
                        core::ptr::addr_of_mut!(bytesread),
                        core::ptr::addr_of_mut!(escape),
                    );
                    if hr < 0 {
                        break 'fail;
                    }
                    match escape {
                        0 => {
                            /* end of line */
                            x = 0;
                            y = y.wrapping_add(1);
                        }
                        1 => {
                            /* end of bitmap */
                            break 'end;
                        }
                        2 => {
                            /* delta */
                            let mut dx: BYTE = 0;
                            let mut dy: BYTE = 0;
                            hr = ReadByte(
                                (*This).stream,
                                core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                4096,
                                core::ptr::addr_of_mut!(cursor),
                                core::ptr::addr_of_mut!(bytesread),
                                core::ptr::addr_of_mut!(dx),
                            );
                            if hr >= 0 {
                                hr = ReadByte(
                                    (*This).stream,
                                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                    4096,
                                    core::ptr::addr_of_mut!(cursor),
                                    core::ptr::addr_of_mut!(bytesread),
                                    core::ptr::addr_of_mut!(dy),
                                );
                            }
                            if hr < 0 {
                                break 'fail;
                            }
                            x = x.wrapping_add(dx as UINT);
                            y = y.wrapping_add(dy as UINT);
                        }
                        _ => {
                            /* absolute mode */
                            length = escape;
                            loop {
                                let t = length;
                                length = length.wrapping_sub(1);
                                if !(t != 0 && x < width) {
                                    break;
                                }
                                let mut index: BYTE = 0;
                                hr = ReadByte(
                                    (*This).stream,
                                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                    4096,
                                    core::ptr::addr_of_mut!(cursor),
                                    core::ptr::addr_of_mut!(bytesread),
                                    core::ptr::addr_of_mut!(index),
                                );
                                if hr < 0 {
                                    break 'fail;
                                }
                                let fresh26 = x;
                                x = x.wrapping_add(1);
                                *bgrdata.offset(
                                    (y.wrapping_mul(width).wrapping_add(fresh26)) as isize,
                                ) = palette[index as usize];
                            }
                            if (escape & 1) != 0 {
                                hr = ReadByte(
                                    (*This).stream,
                                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                    4096,
                                    core::ptr::addr_of_mut!(cursor),
                                    core::ptr::addr_of_mut!(bytesread),
                                    core::ptr::addr_of_mut!(length),
                                ); /* skip pad byte */
                            }
                            if hr < 0 {
                                break 'fail;
                            }
                        }
                    }
                } else {
                    let mut index_0: BYTE = 0;
                    let mut color: DWORD;
                    hr = ReadByte(
                        (*This).stream,
                        core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                        4096,
                        core::ptr::addr_of_mut!(cursor),
                        core::ptr::addr_of_mut!(bytesread),
                        core::ptr::addr_of_mut!(index_0),
                    );
                    if hr < 0 {
                        break 'fail;
                    }
                    color = palette[index_0 as usize];
                    loop {
                        let t = length;
                        length = length.wrapping_sub(1);
                        if !(t != 0 && x < width) {
                            break;
                        }
                        let fresh28 = x;
                        x = x.wrapping_add(1);
                        *bgrdata.offset(y.wrapping_mul(width).wrapping_add(fresh28) as isize) =
                            color;
                    }
                }
            }
            // fall through to end:
            (*This).imagedatastart = (*This)
                .imagedata
                .offset((height.wrapping_sub(1)).wrapping_mul(bytesperrow) as isize);
            (*This).stride = bytesperrow.wrapping_neg() as INT;

            return S_OK;
        }

        // reached only via `goto end` (break 'end)
        (*This).imagedatastart = (*This)
            .imagedata
            .offset((height.wrapping_sub(1)).wrapping_mul(bytesperrow) as isize);
        (*This).stride = bytesperrow.wrapping_neg() as INT;

        return S_OK;
    }

    // fail:
    free((*This).imagedata as *mut core::ffi::c_void);
    (*This).imagedata = core::ptr::null_mut();
    if hr >= 0 {
        hr = E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn BmpFrameDecode_ReadRLE4(mut This: *mut BmpDecoder) -> HRESULT {
    let mut bytesperrow: UINT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut rledata: [BYTE; 4096] = [0; 4096];
    let mut datasize: UINT = 0;
    let mut palettesize: UINT = 0;
    let mut palette: [DWORD; 16] = [0; 16];
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut bgrdata: *mut DWORD = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut offbits: LARGE_INTEGER = core::mem::zeroed();
    let mut cursor: ULONG = 0 as ULONG;
    let mut bytesread: ULONG = 0 as ULONG;

    'fail: {
        'end: {
            width = (*This).bih.bV5Width as UINT;
            height = abs((*This).bih.bV5Height as core::ffi::c_int) as UINT;
            bytesperrow = width.wrapping_mul(4 as UINT);
            datasize = bytesperrow.wrapping_mul(height);
            if (*This).bih.bV5ClrUsed != 0 && (*This).bih.bV5ClrUsed < 16 {
                palettesize = (4 as DWORD).wrapping_mul((*This).bih.bV5ClrUsed) as UINT;
            } else {
                palettesize = (4 * 16) as UINT;
            }

            (*This).imagedata = malloc(datasize as size_t) as *mut BYTE;
            if (*This).imagedata.is_null() {
                hr = E_OUTOFMEMORY;
                break 'fail;
            }

            /* read palette */
            offbits.QuadPart = (*This).palette_offset as LONGLONG;
            hr = IStream_Seek(
                (*This).stream,
                offbits,
                STREAM_SEEK_SET as DWORD,
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break 'fail;
            }

            hr = IStream_Read(
                (*This).stream,
                core::ptr::addr_of_mut!(palette) as *mut core::ffi::c_void,
                palettesize as ULONG,
                core::ptr::addr_of_mut!(bytesread),
            );
            if hr < 0 || bytesread != palettesize as ULONG {
                break 'fail;
            }

            /* read RLE data */
            offbits.QuadPart = (*This).image_offset as LONGLONG;
            hr = IStream_Seek(
                (*This).stream,
                offbits,
                STREAM_SEEK_SET as DWORD,
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break 'fail;
            }

            /* decode RLE */
            bgrdata = (*This).imagedata as *mut DWORD;
            x = 0 as UINT;
            y = 0 as UINT;
            cursor = 0 as ULONG;
            bytesread = 0 as ULONG;
            while y < height {
                let mut length: BYTE = 0;
                hr = ReadByte(
                    (*This).stream,
                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                    4096 as ULONG,
                    core::ptr::addr_of_mut!(cursor),
                    core::ptr::addr_of_mut!(bytesread),
                    core::ptr::addr_of_mut!(length),
                );

                if hr < 0 {
                    break 'fail;
                } else if length == 0 {
                    /* escape code */
                    let mut escape: BYTE = 0;
                    hr = ReadByte(
                        (*This).stream,
                        core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                        4096 as ULONG,
                        core::ptr::addr_of_mut!(cursor),
                        core::ptr::addr_of_mut!(bytesread),
                        core::ptr::addr_of_mut!(escape),
                    );
                    if hr < 0 {
                        break 'fail;
                    }
                    match escape {
                        0 => {
                            /* end of line */
                            x = 0 as UINT;
                            y = y.wrapping_add(1);
                        }
                        1 => {
                            /* end of bitmap */
                            break 'end;
                        }
                        2 => {
                            /* delta */
                            let mut dx: BYTE = 0;
                            let mut dy: BYTE = 0;
                            hr = ReadByte(
                                (*This).stream,
                                core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                4096 as ULONG,
                                core::ptr::addr_of_mut!(cursor),
                                core::ptr::addr_of_mut!(bytesread),
                                core::ptr::addr_of_mut!(dx),
                            );
                            if hr >= 0 {
                                hr = ReadByte(
                                    (*This).stream,
                                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                    4096 as ULONG,
                                    core::ptr::addr_of_mut!(cursor),
                                    core::ptr::addr_of_mut!(bytesread),
                                    core::ptr::addr_of_mut!(dy),
                                );
                            }
                            if hr < 0 {
                                break 'fail;
                            }
                            x = x.wrapping_add(dx as UINT);
                            y = y.wrapping_add(dy as UINT);
                        }
                        _ => {
                            /* absolute mode */
                            let mut realsize: BYTE = 0 as BYTE;
                            length = escape;
                            loop {
                                let fresh16 = length;
                                length = length.wrapping_sub(1);
                                if !(fresh16 != 0 && x < width) {
                                    break;
                                }
                                let mut colors: BYTE = 0;
                                hr = ReadByte(
                                    (*This).stream,
                                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                    4096 as ULONG,
                                    core::ptr::addr_of_mut!(cursor),
                                    core::ptr::addr_of_mut!(bytesread),
                                    core::ptr::addr_of_mut!(colors),
                                );
                                realsize = realsize.wrapping_add(1);
                                if hr < 0 {
                                    break 'fail;
                                }
                                let fresh17 = x;
                                x = x.wrapping_add(1);
                                *bgrdata.offset(
                                    y.wrapping_mul(width).wrapping_add(fresh17) as isize,
                                ) = palette[((colors as core::ffi::c_int) >> 4) as usize];
                                let fresh18 = length;
                                length = length.wrapping_sub(1);
                                if !(fresh18 != 0 && x < width) {
                                    break;
                                }
                                let fresh19 = x;
                                x = x.wrapping_add(1);
                                *bgrdata.offset(
                                    y.wrapping_mul(width).wrapping_add(fresh19) as isize,
                                ) = palette[((colors as core::ffi::c_int) & 0xf) as usize];
                            }
                            if (realsize as core::ffi::c_int & 1) != 0 {
                                hr = ReadByte(
                                    (*This).stream,
                                    core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                                    4096 as ULONG,
                                    core::ptr::addr_of_mut!(cursor),
                                    core::ptr::addr_of_mut!(bytesread),
                                    core::ptr::addr_of_mut!(length),
                                ); /* skip pad byte */
                            }
                            if hr < 0 {
                                break 'fail;
                            }
                        }
                    }
                } else {
                    let mut colors: BYTE = 0;
                    let mut color1: DWORD = 0;
                    let mut color2: DWORD = 0;
                    hr = ReadByte(
                        (*This).stream,
                        core::ptr::addr_of_mut!(rledata) as *mut BYTE,
                        4096 as ULONG,
                        core::ptr::addr_of_mut!(cursor),
                        core::ptr::addr_of_mut!(bytesread),
                        core::ptr::addr_of_mut!(colors),
                    );
                    if hr < 0 {
                        break 'fail;
                    }
                    color1 = palette[((colors as core::ffi::c_int) >> 4) as usize];
                    color2 = palette[((colors as core::ffi::c_int) & 0xf) as usize];
                    loop {
                        let fresh20 = length;
                        length = length.wrapping_sub(1);
                        if !(fresh20 != 0 && x < width) {
                            break;
                        }
                        let fresh21 = x;
                        x = x.wrapping_add(1);
                        *bgrdata.offset(y.wrapping_mul(width).wrapping_add(fresh21) as isize) = color1;
                        let fresh22 = length;
                        length = length.wrapping_sub(1);
                        if !(fresh22 != 0 && x < width) {
                            break;
                        }
                        let fresh23 = x;
                        x = x.wrapping_add(1);
                        *bgrdata.offset(y.wrapping_mul(width).wrapping_add(fresh23) as isize) = color2;
                    }
                }
            }
        }

        (*This).imagedatastart = (*This)
            .imagedata
            .offset(height.wrapping_sub(1 as UINT).wrapping_mul(bytesperrow) as isize);
        (*This).stride = bytesperrow.wrapping_neg() as INT;

        return S_OK;
    }

    free((*This).imagedata as *mut core::ffi::c_void);
    (*This).imagedata = core::ptr::null_mut();
    if hr >= 0 {
        hr = E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn BmpFrameDecode_ReadUnsupported(This: *mut BmpDecoder) -> HRESULT {
    E_FAIL
}

unsafe extern "C" fn BmpDecoder_ReadHeaders(This: *mut BmpDecoder, stream: *mut IStream) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut bytestoread: ULONG = 0;
    let mut bytesread: ULONG = 0;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();

    if (*This).initialized != 0 {
        return WINCODEC_ERR_WRONGSTATE;
    }

    seek.QuadPart = 0;
    hr = IStream_Seek(
        stream,
        seek,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    if (*This).packed == 0 {
        let mut bfh: BITMAPFILEHEADER = core::mem::zeroed();
        hr = IStream_Read(
            stream,
            &raw mut bfh as *mut ::core::ffi::c_void,
            core::mem::size_of::<BITMAPFILEHEADER>() as ULONG,
            &raw mut bytesread,
        );
        if hr < 0 {
            return hr;
        }
        if bytesread as usize != core::mem::size_of::<BITMAPFILEHEADER>() as usize
            || bfh.bfType as ::core::ffi::c_int != 0x4d42 as ::core::ffi::c_int
        {
            return E_FAIL;
        }
        (*This).image_offset = bfh.bfOffBits as ULONG;
    }

    hr = IStream_Read(
        stream,
        &raw mut (*This).bih.bV5Size as *mut ::core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        &raw mut bytesread,
    );
    if hr < 0 {
        return hr;
    }
    if bytesread as usize != core::mem::size_of::<DWORD>() as usize
        || ((*This).bih.bV5Size as usize != core::mem::size_of::<BITMAPCOREHEADER>() as usize
            && (*This).bih.bV5Size as usize != core::mem::size_of::<BITMAPCOREHEADER2>() as usize
            && (*This).bih.bV5Size as usize != core::mem::size_of::<BITMAPINFOHEADER>() as usize
            && (*This).bih.bV5Size as usize != core::mem::size_of::<BITMAPV4HEADER>() as usize
            && (*This).bih.bV5Size as usize != core::mem::size_of::<BITMAPV5HEADER>() as usize)
    {
        return E_FAIL;
    }

    bytestoread = ((*This).bih.bV5Size as usize)
        .wrapping_sub(core::mem::size_of::<DWORD>() as usize) as ULONG;
    hr = IStream_Read(
        stream,
        &raw mut (*This).bih.bV5Width as *mut ::core::ffi::c_void,
        bytestoread,
        &raw mut bytesread,
    );
    if hr < 0 {
        return hr;
    }
    if bytestoread != bytesread {
        return E_FAIL;
    }

    if (*This).packed != 0 {
        (*This).palette_offset = (*This).bih.bV5Size as ULONG;
    } else {
        (*This).palette_offset = (core::mem::size_of::<BITMAPFILEHEADER>() as usize)
            .wrapping_add((*This).bih.bV5Size as usize) as ULONG;
    }

    if (*This).icoframe != 0 {
        if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPCOREHEADER>() as usize {
            let bch: *mut BITMAPCOREHEADER = &raw mut (*This).bih as *mut BITMAPCOREHEADER;
            (*bch).bcHeight =
                ((*bch).bcHeight as ::core::ffi::c_int / 2) as WORD;
        } else {
            (*This).bih.bV5Height /= 2;
        }
    }

    /* if this is a BITMAPINFOHEADER with BI_BITFIELDS compression, we need to
        read the extra fields */
    if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPINFOHEADER>() as usize
        && (*This).bih.bV5Compression == BI_BITFIELDS as DWORD
    {
        hr = IStream_Read(
            stream,
            &raw mut (*This).bih.bV5RedMask as *mut ::core::ffi::c_void,
            12 as ULONG,
            &raw mut bytesread,
        );
        if hr < 0 {
            return hr;
        }
        if bytesread != 12 as ULONG {
            return E_FAIL;
        }
        (*This).bih.bV5AlphaMask = 0 as DWORD;
        (*This).palette_offset = (*This).palette_offset.wrapping_add(12 as ULONG);
    }

    /* decide what kind of bitmap this is and how/if we can read it */
    if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPCOREHEADER>() as usize {
        let bch: *mut BITMAPCOREHEADER = &raw mut (*This).bih as *mut BITMAPCOREHEADER;

        (*This).bitsperpixel = (*bch).bcBitCount as ::core::ffi::c_int;
        (*This).read_data_func = Some(
            BmpFrameDecode_ReadUncompressed as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
        ) as ReadDataFunc;
        match (*bch).bcBitCount as ::core::ffi::c_int {
            1 => {
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat1bppIndexed as *const WICPixelFormatGUID;
            }
            2 => {
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat2bppIndexed as *const WICPixelFormatGUID;
            }
            4 => {
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat4bppIndexed as *const WICPixelFormatGUID;
            }
            8 => {
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat8bppIndexed as *const WICPixelFormatGUID;
            }
            24 => {
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat24bppBGR as *const WICPixelFormatGUID;
            }
            _ => {
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormatUndefined as *const WICPixelFormatGUID;
                WARN!(
                    "unsupported bit depth %i for BITMAPCOREHEADER\n",
                    (*bch).bcBitCount as ::core::ffi::c_int
                );
            }
        }
    } else {
        /* struct is compatible with BITMAPINFOHEADER */
        match (*This).bih.bV5Compression {
            BI_RGB => {
                (*This).bitsperpixel = (*This).bih.bV5BitCount as ::core::ffi::c_int;
                (*This).read_data_func = Some(
                    BmpFrameDecode_ReadUncompressed
                        as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
                ) as ReadDataFunc;
                match (*This).bih.bV5BitCount as ::core::ffi::c_int {
                    1 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat1bppIndexed as *const WICPixelFormatGUID;
                    }
                    2 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat2bppIndexed as *const WICPixelFormatGUID;
                    }
                    4 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat4bppIndexed as *const WICPixelFormatGUID;
                    }
                    8 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat8bppIndexed as *const WICPixelFormatGUID;
                    }
                    16 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat16bppBGR555 as *const WICPixelFormatGUID;
                    }
                    24 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat24bppBGR as *const WICPixelFormatGUID;
                    }
                    32 => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormat32bppBGR as *const WICPixelFormatGUID;
                    }
                    _ => {
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormatUndefined as *const WICPixelFormatGUID;
                    }
                }
            }
            BI_RLE8 => {
                (*This).bitsperpixel = 32;
                (*This).read_data_func = Some(
                    BmpFrameDecode_ReadRLE8 as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
                ) as ReadDataFunc;
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat32bppBGR as *const WICPixelFormatGUID;
            }
            BI_RLE4 => {
                (*This).bitsperpixel = 32;
                (*This).read_data_func = Some(
                    BmpFrameDecode_ReadRLE4 as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
                ) as ReadDataFunc;
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormat32bppBGR as *const WICPixelFormatGUID;
            }
            BI_BITFIELDS => {
                let mut format: *const bitfields_format = core::ptr::null::<bitfields_format>();
                if (*This).bih.bV5Size as usize
                    == core::mem::size_of::<BITMAPCOREHEADER2>() as usize
                {
                    /* BCH2 doesn't support bitfields; this is Huffman 1D compression */
                    (*This).bitsperpixel = 0;
                    (*This).read_data_func = Some(
                        BmpFrameDecode_ReadUnsupported
                            as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
                    ) as ReadDataFunc;
                    (*This).pixelformat =
                        &raw const GUID_WICPixelFormatUndefined as *const WICPixelFormatGUID;
                } else {
                    (*This).bitsperpixel = (*This).bih.bV5BitCount as ::core::ffi::c_int;
                    format = &raw const bitfields_formats as *const bitfields_format;
                    while (*format).bitcount != 0 {
                        if (*format).bitcount as ::core::ffi::c_int
                            == (*This).bih.bV5BitCount as ::core::ffi::c_int
                            && (*format).redmask == (*This).bih.bV5RedMask
                            && (*format).greenmask == (*This).bih.bV5GreenMask
                            && (*format).bluemask == (*This).bih.bV5BlueMask
                            && (*format).alphamask == (*This).bih.bV5AlphaMask
                        {
                            (*This).read_data_func = (*format).read_data_func;
                            (*This).pixelformat = (*format).pixelformat;
                            break;
                        } else {
                            format = format.offset(1);
                        }
                    }
                    if (*format).bitcount == 0 {
                        (*This).read_data_func = Some(
                            BmpFrameDecode_ReadUncompressed
                                as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
                        ) as ReadDataFunc;
                        (*This).pixelformat =
                            &raw const GUID_WICPixelFormatUndefined as *const WICPixelFormatGUID;
                    }
                }
            }
            _ => {
                (*This).bitsperpixel = 0;
                (*This).read_data_func = Some(
                    BmpFrameDecode_ReadUnsupported
                        as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT,
                ) as ReadDataFunc;
                (*This).pixelformat =
                    &raw const GUID_WICPixelFormatUndefined as *const WICPixelFormatGUID;
            }
        }
    }

    if (*This).packed != 0 {
        /* In a packed DIB, the image follows the palette. */
        let mut palette_count: ULONG = 0;
        let mut palette_size: ULONG = 0;
        if (*This).bih.bV5ClrUsed != 0 {
            palette_count = (*This).bih.bV5ClrUsed as ULONG;
        } else if (*This).bih.bV5BitCount as ::core::ffi::c_int <= 8 {
            palette_count = ((1 as ::core::ffi::c_int)
                << ((*This).bih.bV5BitCount as ::core::ffi::c_int)) as ULONG;
        } else {
            palette_count = 0 as ULONG;
        }
        if (*This).bih.bV5Size as usize == core::mem::size_of::<BITMAPCOREHEADER>() as usize {
            palette_size = (core::mem::size_of::<RGBTRIPLE>() as usize)
                .wrapping_mul(palette_count as usize) as ULONG;
        } else {
            palette_size = (core::mem::size_of::<RGBQUAD>() as usize)
                .wrapping_mul(palette_count as usize) as ULONG;
        }
        (*This).image_offset = (*This).palette_offset.wrapping_add(palette_size);
    }

    (*This).initialized = TRUE as BOOL;

    return S_OK;
}

unsafe extern "system" fn BmpDecoder_QueryInterface(iface: *mut IWICBitmapDecoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BmpDecoder = impl_from_IWICBitmapDecoder(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapDecoder), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn BmpDecoder_AddRef(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut BmpDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn BmpDecoder_Release(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut BmpDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free((*This).imagedata as *mut core::ffi::c_void);
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn BmpDecoder_QueryCapability(
    iface: *mut IWICBitmapDecoder,
    stream: *mut IStream,
    capability: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut BmpDecoder = impl_from_IWICBitmapDecoder(iface);

    TRACE!("(%p,%p,%p)\n", iface, stream, capability);

    if stream.is_null() || capability.is_null() {
        return E_INVALIDARG;
    }

    hr = IWICBitmapDecoder_Initialize(iface, stream, WICDecodeMetadataCacheOnDemand);
    if hr != S_OK {
        return hr;
    }

    *capability = (if (*This).read_data_func
        == Some(BmpFrameDecode_ReadUnsupported as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT)
    {
        0
    } else {
        WICBitmapDecoderCapabilityCanDecodeAllImages as _
    }) as DWORD;
    return S_OK;
}

unsafe extern "system" fn BmpDecoder_Initialize(iface: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut BmpDecoder = impl_from_IWICBitmapDecoder(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    hr = BmpDecoder_ReadHeaders(This, pIStream);

    if hr >= 0 {
        (*This).stream = pIStream;
        IStream_AddRef(pIStream);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn BmpDecoder_GetContainerFormat(iface: *mut IWICBitmapDecoder, pguidContainerFormat: *mut GUID) -> HRESULT {
    let _ = iface;
    memcpy(pguidContainerFormat as *mut core::ffi::c_void, core::ptr::addr_of!(GUID_ContainerFormatBmp) as *const core::ffi::c_void, core::mem::size_of::<GUID>());
    return S_OK;
}

unsafe extern "system" fn BmpDecoder_GetDecoderInfo(
    iface: *mut IWICBitmapDecoder,
    ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, ppIDecoderInfo);
    return get_decoder_info(core::ptr::addr_of!(CLSID_WICBmpDecoder), ppIDecoderInfo);
}
unsafe extern "system" fn BmpDecoder_CopyPalette(
    iface: *mut IWICBitmapDecoder,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIPalette);
    WINCODEC_ERR_PALETTEUNAVAILABLE
}
unsafe extern "system" fn BmpDecoder_GetMetadataQueryReader(
    iface: *mut IWICBitmapDecoder,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIMetadataQueryReader);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpDecoder_GetPreview(
    iface: *mut IWICBitmapDecoder,
    ppIBitmapSource: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIBitmapSource);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpDecoder_GetColorContexts(
    iface: *mut IWICBitmapDecoder,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpDecoder_GetThumbnail(
    iface: *mut IWICBitmapDecoder,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIThumbnail);
    WINCODEC_ERR_CODECNOTHUMBNAIL
}

unsafe extern "system" fn BmpDecoder_GetFrameCount(iface: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT {
    if pCount.is_null() {
        return E_INVALIDARG;
    }

    *pCount = 1;
    return S_OK;
}

unsafe extern "system" fn BmpDecoder_GetFrame(
    iface: *mut IWICBitmapDecoder,
    index: UINT,
    ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode,
) -> HRESULT {
    let This: *mut BmpDecoder = impl_from_IWICBitmapDecoder(iface);

    if index != 0 {
        return E_INVALIDARG;
    }

    if (*This).stream.is_null() {
        return WINCODEC_ERR_FRAMEMISSING;
    }

    *ppIBitmapFrame = core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface);
    IWICBitmapDecoder_AddRef(iface);

    return S_OK;
}

unsafe extern "C" fn BmpDecoder_Create(
    packed: ::core::ffi::c_int,
    icoframe: ::core::ffi::c_int,
    ppDecoder: *mut *mut BmpDecoder,
) -> HRESULT {
    let mut This: *mut BmpDecoder = core::ptr::null_mut::<BmpDecoder>();

    This = malloc(core::mem::size_of::<BmpDecoder>()) as *mut BmpDecoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapDecoder_iface.lpVtbl = core::ptr::addr_of!(BmpDecoder_Vtbl);
    (*This).IWICBitmapFrameDecode_iface.lpVtbl = core::ptr::addr_of!(BmpDecoder_FrameVtbl);
    (*This).ref_ = 1 as LONG;
    (*This).initialized = FALSE as BOOL;
    (*This).stream = core::ptr::null_mut::<IStream>();
    (*This).imagedata = core::ptr::null_mut::<BYTE>();
    InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*This).lock),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr()) as DWORD_PTR;
    (*This).packed = packed;
    (*This).icoframe = icoframe;

    *ppDecoder = This;

    return S_OK;
}

unsafe extern "C" fn BmpDecoder_Construct(
    packed: ::core::ffi::c_int,
    icoframe: ::core::ffi::c_int,
    iid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BmpDecoder = ::core::ptr::null_mut::<BmpDecoder>();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("(%s,%p)\n", debugstr_guid(iid as *const _GUID), ppv);
    *ppv = core::ptr::null_mut();

    ret = BmpDecoder_Create(packed, icoframe, core::ptr::addr_of_mut!(This));
    if ret < 0 {
        return ret;
    }

    ret = IWICBitmapDecoder_QueryInterface(
        core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface),
        iid,
        ppv,
    );
    IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn BmpDecoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return BmpDecoder_Construct((FALSE as i32), (FALSE as i32), iid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn DibDecoder_CreateInstance(iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return BmpDecoder_Construct((TRUE as i32), (FALSE as i32), iid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn IcoDibDecoder_CreateInstance(ppDecoder: *mut *mut BmpDecoder) -> HRESULT {
    return BmpDecoder_Create((TRUE as i32), (TRUE as i32), ppDecoder);
}
#[no_mangle]
pub unsafe extern "C" fn BmpDecoder_GetWICDecoder(This: *mut BmpDecoder, ppDecoder: *mut *mut IWICBitmapDecoder) {
    *ppDecoder = core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface);
}
#[no_mangle]
pub unsafe extern "C" fn BmpDecoder_FindIconMask(This: *mut BmpDecoder, mask_offset: *mut ULONG, topdown: *mut ::core::ffi::c_int) {
    assert!(!(*This).stream.is_null());

    if (*This).read_data_func == Some(BmpFrameDecode_ReadUncompressed as unsafe extern "C" fn(*mut BmpDecoder) -> HRESULT) {
        /* RGB or BITFIELDS data */
        let mut width: UINT = 0;
        let mut height: UINT = 0;
        let mut bytesperrow: ULONG = 0;
        let mut datasize: ULONG = 0;
        IWICBitmapFrameDecode_GetSize(
            core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface),
            core::ptr::addr_of_mut!(width),
            core::ptr::addr_of_mut!(height),
        );
        bytesperrow = width
            .wrapping_mul((*This).bitsperpixel as UINT)
            .wrapping_add(31 as UINT)
            .wrapping_div(32 as UINT)
            .wrapping_mul(4 as UINT) as ULONG;
        datasize = bytesperrow.wrapping_mul(height as ULONG);
        *mask_offset = (*This).image_offset.wrapping_add(datasize);
    } else {
        *mask_offset = 0 as ULONG;
    }

    *topdown = ((*This).stride > 0) as i32;
}

// COM vtable tables — generated from bmpdecode.c by vtbl_gen.py
/// bmpdecode.c:783 `static const IWICBitmapFrameDecodeVtbl BmpDecoder_FrameVtbl`  (slot order: rust:types_amd64.rs)
pub static BmpDecoder_FrameVtbl: IWICBitmapFrameDecodeVtbl = IWICBitmapFrameDecodeVtbl {
    QueryInterface: Some(BmpFrameDecode_QueryInterface),
    AddRef: Some(BmpFrameDecode_AddRef),
    Release: Some(BmpFrameDecode_Release),
    GetSize: Some(BmpFrameDecode_GetSize),
    GetPixelFormat: Some(BmpFrameDecode_GetPixelFormat),
    GetResolution: Some(BmpFrameDecode_GetResolution),
    CopyPalette: Some(BmpFrameDecode_CopyPalette),
    CopyPixels: Some(BmpFrameDecode_CopyPixels),
    GetMetadataQueryReader: Some(BmpFrameDecode_GetMetadataQueryReader),
    GetColorContexts: Some(BmpFrameDecode_GetColorContexts),
    GetThumbnail: Some(BmpFrameDecode_GetThumbnail),
};

/// bmpdecode.c:1168 `static const IWICBitmapDecoderVtbl BmpDecoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BmpDecoder_Vtbl: IWICBitmapDecoderVtbl = IWICBitmapDecoderVtbl {
    QueryInterface: Some(BmpDecoder_QueryInterface),
    AddRef: Some(BmpDecoder_AddRef),
    Release: Some(BmpDecoder_Release),
    QueryCapability: Some(BmpDecoder_QueryCapability),
    Initialize: Some(BmpDecoder_Initialize),
    GetContainerFormat: Some(BmpDecoder_GetContainerFormat),
    GetDecoderInfo: Some(BmpDecoder_GetDecoderInfo),
    CopyPalette: Some(BmpDecoder_CopyPalette),
    GetMetadataQueryReader: Some(BmpDecoder_GetMetadataQueryReader),
    GetPreview: Some(BmpDecoder_GetPreview),
    GetColorContexts: Some(BmpDecoder_GetColorContexts),
    GetThumbnail: Some(BmpDecoder_GetThumbnail),
    GetFrameCount: Some(BmpDecoder_GetFrameCount),
    GetFrame: Some(BmpDecoder_GetFrame),
};
