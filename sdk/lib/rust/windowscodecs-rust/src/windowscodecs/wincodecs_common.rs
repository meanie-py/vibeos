use crate::windowscodecs::info::WICConvertBitmapSource;
use crate::windowscodecs::clsfactory::create_instance;
use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn configure_write_source(
    mut iface: *mut IWICBitmapFrameEncode,
    mut source: *mut IWICBitmapSource,
    mut prc: *const WICRect,
    mut format: *const WICPixelFormatGUID,
    mut width: INT,
    mut height: INT,
    mut xres: ::core::ffi::c_double,
    mut yres: ::core::ffi::c_double,
) -> HRESULT {
    let mut src_width: UINT = 0;
    let mut src_height: UINT = 0;
    let mut hr: HRESULT = S_OK;

    if width == 0 && height == 0 {
        if !prc.is_null() {
            if (*prc).Width <= 0 || (*prc).Height <= 0 {
                return E_INVALIDARG;
            }
            width = (*prc).Width;
            height = (*prc).Height;
        } else {
            hr = IWICBitmapSource_GetSize(source, core::ptr::addr_of_mut!(src_width), core::ptr::addr_of_mut!(src_height));
            if hr < 0 {
                return hr;
            }
            if src_width == 0 || src_height == 0 {
                return E_INVALIDARG;
            }
            width = src_width as INT;
            height = src_height as INT;
        }
        hr = IWICBitmapFrameEncode_SetSize(iface, width as UINT, height as UINT);
        if hr < 0 {
            return hr;
        }
    }
    if width == 0 || height == 0 {
        return E_INVALIDARG;
    }

    if format.is_null() {
        let mut src_format: WICPixelFormatGUID = _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        };

        hr = IWICBitmapSource_GetPixelFormat(source, core::ptr::addr_of_mut!(src_format));
        if hr < 0 {
            return hr;
        }

        hr = IWICBitmapFrameEncode_SetPixelFormat(iface, core::ptr::addr_of_mut!(src_format));
        if hr < 0 {
            return hr;
        }
    }

    if xres == 0.0f64 || yres == 0.0f64 {
        hr = IWICBitmapSource_GetResolution(source, core::ptr::addr_of_mut!(xres), core::ptr::addr_of_mut!(yres));
        if hr < 0 {
            return hr;
        }
        hr = IWICBitmapFrameEncode_SetResolution(iface, xres, yres);
        if hr < 0 {
            return hr;
        }
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn write_source(
    mut iface: *mut IWICBitmapFrameEncode,
    mut source: *mut IWICBitmapSource,
    mut prc: *const WICRect,
    mut format: *const WICPixelFormatGUID,
    mut bpp: UINT,
    mut need_palette: BOOL,
    mut width: INT,
    mut height: INT,
) -> HRESULT {
    let mut converted_source: *mut IWICBitmapSource = ::core::ptr::null_mut::<IWICBitmapSource>();
    let mut hr: HRESULT = S_OK;
    let mut rc: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let mut stride: UINT = 0;
    let mut pixeldata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();

    if prc.is_null() {
        let mut src_width: UINT = 0;
        let mut src_height: UINT = 0;
        hr = IWICBitmapSource_GetSize(source, core::ptr::addr_of_mut!(src_width), core::ptr::addr_of_mut!(src_height));
        if hr < 0 {
            return hr;
        }
        rc.X = 0 as INT;
        rc.Y = 0 as INT;
        rc.Width = src_width as INT;
        rc.Height = src_height as INT;
        prc = core::ptr::addr_of!(rc);
    }

    if (*prc).Width != width || (*prc).Height <= 0 {
        return E_INVALIDARG;
    }

    hr = WICConvertBitmapSource(
        format as REFWICPixelFormatGUID,
        source,
        core::ptr::addr_of_mut!(converted_source),
    );
    if hr < 0 {
        ERR!(
            "Failed to convert source, target format %s, %#lx\n",
            debugstr_guid(format as *const _GUID),
            hr
        );
        return E_NOTIMPL;
    }

    if need_palette != 0 {
        let mut factory: *mut IWICImagingFactory = ::core::ptr::null_mut::<IWICImagingFactory>();
        let mut palette: *mut IWICPalette = ::core::ptr::null_mut::<IWICPalette>();

        hr = create_instance(
            core::ptr::addr_of!(CLSID_WICImagingFactory),
            core::ptr::addr_of!(IID_IWICImagingFactory),
            core::ptr::addr_of_mut!(factory) as *mut *mut ::core::ffi::c_void,
        );

        if hr >= 0 {
            hr = IWICImagingFactory_CreatePalette(factory, core::ptr::addr_of_mut!(palette));
            IWICImagingFactory_Release(factory);
        }

        if hr >= 0 {
            hr = IWICBitmapSource_CopyPalette(converted_source, palette);

            if hr >= 0 {
                hr = IWICBitmapFrameEncode_SetPalette(iface, palette);
            }

            IWICPalette_Release(palette);
        }

        if hr < 0 {
            IWICBitmapSource_Release(converted_source);
            return hr;
        }
    }

    stride = bpp
        .wrapping_mul(width as UINT)
        .wrapping_add(7)
        .wrapping_div(8);

    pixeldata = malloc(stride.wrapping_mul((*prc).Height as UINT) as size_t) as *mut BYTE;
    if pixeldata.is_null() {
        IWICBitmapSource_Release(converted_source);
        return E_OUTOFMEMORY;
    }

    hr = IWICBitmapSource_CopyPixels(
        converted_source,
        prc,
        stride,
        stride.wrapping_mul((*prc).Height as UINT),
        pixeldata,
    );

    if hr >= 0 {
        hr = IWICBitmapFrameEncode_WritePixels(
            iface,
            (*prc).Height as UINT,
            stride,
            stride.wrapping_mul((*prc).Height as UINT),
            pixeldata,
        );
    }

    free(pixeldata as *mut ::core::ffi::c_void);
    IWICBitmapSource_Release(converted_source);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn stream_getsize(stream: *mut IStream, size: *mut ULONGLONG) -> HRESULT {
    let mut statstg: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    hr = IStream_Stat(
        stream,
        core::ptr::addr_of_mut!(statstg),
        STATFLAG_NONAME as DWORD,
    );

    if hr >= 0 as HRESULT {
        *size = statstg.cbSize.QuadPart;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "C" fn stream_read(
    stream: *mut IStream,
    buffer: *mut core::ffi::c_void,
    read: ULONG,
    bytes_read: *mut ULONG,
) -> HRESULT {
    IStream_Read(stream, buffer, read, bytes_read)
}
#[no_mangle]
pub unsafe extern "C" fn stream_seek(
    stream: *mut IStream,
    ofs: LONGLONG,
    origin: DWORD,
    new_position: *mut ULONGLONG,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut ofs_large: LARGE_INTEGER = core::mem::zeroed();
    let mut pos_large: ULARGE_INTEGER = core::mem::zeroed();

    ofs_large.QuadPart = ofs;
    hr = IStream_Seek(stream, ofs_large, origin, core::ptr::addr_of_mut!(pos_large));
    if !new_position.is_null() {
        *new_position = pos_large.QuadPart;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "C" fn stream_write(
    stream: *mut IStream,
    buffer: *const core::ffi::c_void,
    write: ULONG,
    bytes_written: *mut ULONG,
) -> HRESULT {
    IStream_Write(stream, buffer, write, bytes_written)
}

// ---- wincodecs_common.h: functions the header DEFINES (its one includer is
// wincodecs_common.c). rustconv translated only the .c's own definitions, so these were
// dropped by the flip; ported by hand. The decoder_*/encoder_* are CDECL thunks onto the
// backend's vtable; a NULL slot faults here exactly as the C's indirect call does.

#[no_mangle]
pub unsafe extern "C" fn decoder_initialize(
    decoder: *mut decoder,
    stream: *mut IStream,
    st: *mut decoder_stat,
) -> HRESULT {
    ((*(*decoder).vtable).initialize.unwrap_unchecked())(decoder, stream, st)
}

#[no_mangle]
pub unsafe extern "C" fn decoder_get_frame_info(
    decoder: *mut decoder,
    frame: UINT,
    info: *mut decoder_frame,
) -> HRESULT {
    ((*(*decoder).vtable).get_frame_info.unwrap_unchecked())(decoder, frame, info)
}

#[no_mangle]
pub unsafe extern "C" fn decoder_copy_pixels(
    decoder: *mut decoder,
    frame: UINT,
    prc: *const WICRect,
    stride: UINT,
    buffersize: UINT,
    buffer: *mut BYTE,
) -> HRESULT {
    ((*(*decoder).vtable).copy_pixels.unwrap_unchecked())(decoder, frame, prc, stride, buffersize, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn decoder_get_metadata_blocks(
    decoder: *mut decoder,
    frame: UINT,
    count: *mut UINT,
    blocks: *mut *mut decoder_block,
) -> HRESULT {
    ((*(*decoder).vtable).get_metadata_blocks.unwrap_unchecked())(decoder, frame, count, blocks)
}

#[no_mangle]
pub unsafe extern "C" fn decoder_get_color_context(
    decoder: *mut decoder,
    frame: UINT,
    num: UINT,
    data: *mut *mut BYTE,
    datasize: *mut DWORD,
) -> HRESULT {
    ((*(*decoder).vtable).get_color_context.unwrap_unchecked())(decoder, frame, num, data, datasize)
}

#[no_mangle]
pub unsafe extern "C" fn decoder_destroy(decoder: *mut decoder) {
    ((*(*decoder).vtable).destroy.unwrap_unchecked())(decoder)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_initialize(encoder: *mut encoder, stream: *mut IStream) -> HRESULT {
    ((*(*encoder).vtable).initialize.unwrap_unchecked())(encoder, stream)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_get_supported_format(
    encoder: *mut encoder,
    pixel_format: *mut GUID,
    bpp: *mut DWORD,
    indexed: *mut BOOL,
) -> HRESULT {
    ((*(*encoder).vtable).get_supported_format.unwrap_unchecked())(encoder, pixel_format, bpp, indexed)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_create_frame(encoder: *mut encoder, frame: *const encoder_frame) -> HRESULT {
    ((*(*encoder).vtable).create_frame.unwrap_unchecked())(encoder, frame)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_write_lines(
    encoder: *mut encoder,
    data: *mut BYTE,
    line_count: DWORD,
    stride: DWORD,
) -> HRESULT {
    ((*(*encoder).vtable).write_lines.unwrap_unchecked())(encoder, data, line_count, stride)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_commit_frame(encoder: *mut encoder) -> HRESULT {
    ((*(*encoder).vtable).commit_frame.unwrap_unchecked())(encoder)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_commit_file(encoder: *mut encoder) -> HRESULT {
    ((*(*encoder).vtable).commit_file.unwrap_unchecked())(encoder)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_destroy(encoder: *mut encoder) {
    ((*(*encoder).vtable).destroy.unwrap_unchecked())(encoder)
}

/// The C mixes INT and UINT freely; every mixed comparison and product below is done in
/// UINT, as C's usual arithmetic conversions do (a negative X/Width wraps huge and fails the
/// bounds check rather than passing it).
#[no_mangle]
pub unsafe extern "C" fn copy_pixels(
    bpp: UINT,
    srcbuffer: *const BYTE,
    srcwidth: UINT,
    srcheight: UINT,
    srcstride: INT,
    mut rc: *const WICRect,
    dststride: UINT,
    dstbuffersize: UINT,
    dstbuffer: *mut BYTE,
) -> HRESULT {
    let rect = WICRect { X: 0, Y: 0, Width: srcwidth as INT, Height: srcheight as INT };
    if rc.is_null() {
        rc = &rect;
    } else if (*rc).X < 0
        || (*rc).Y < 0
        || ((*rc).X.wrapping_add((*rc).Width) as UINT) > srcwidth
        || ((*rc).Y.wrapping_add((*rc).Height) as UINT) > srcheight
    {
        return E_INVALIDARG;
    }

    let bytesperrow: UINT = bpp.wrapping_mul((*rc).Width as UINT).wrapping_add(7) / 8;

    if dststride < bytesperrow {
        return E_INVALIDARG;
    }

    if dststride
        .wrapping_mul((*rc).Height.wrapping_sub(1) as UINT)
        .wrapping_add(bytesperrow)
        > dstbuffersize
    {
        return E_INVALIDARG;
    }

    // the whole bitmap in a matching layout: one copy
    if (*rc).X == 0
        && (*rc).Y == 0
        && (*rc).Width as UINT == srcwidth
        && (*rc).Height as UINT == srcheight
        && srcstride as UINT == dststride
        && srcstride as UINT == bytesperrow
    {
        // memcpy(dstbuffer, srcbuffer, ..): ptr::copy_nonoverlapping is SOURCE first.
        core::ptr::copy_nonoverlapping(
            srcbuffer,
            dstbuffer,
            (srcstride as UINT).wrapping_mul(srcheight) as usize,
        );
        return S_OK;
    }

    let row_offset: UINT = ((*rc).X as UINT).wrapping_mul(bpp);

    if row_offset % 8 == 0 {
        // everything lines up on a byte boundary
        let mut src: *const BYTE = srcbuffer
            .wrapping_add((row_offset / 8) as usize)
            .wrapping_offset(srcstride.wrapping_mul((*rc).Y) as isize);
        let mut dst: *mut BYTE = dstbuffer;
        let mut row: INT = 0;
        while row < (*rc).Height {
            core::ptr::copy_nonoverlapping(src, dst, bytesperrow as usize);
            src = src.wrapping_offset(srcstride as isize);
            dst = dst.wrapping_add(dststride as usize);
            row += 1;
        }
        S_OK
    } else {
        WINE_FIXME!("cannot reliably copy bitmap data if bpp < 8\n");
        E_FAIL
    }
}

#[no_mangle]
pub unsafe extern "C" fn read_png_chunk(
    stream: *mut IStream,
    type_: *mut BYTE,
    data: *mut *mut BYTE,
    data_size: *mut ULONG,
) -> HRESULT {
    let mut header = [0u8; 8];
    let mut bytesread: ULONG = 0;

    let mut hr = stream_read(stream, header.as_mut_ptr() as *mut c_void, 8, &mut bytesread);
    if hr < 0 || bytesread < 8 {
        if hr >= 0 {
            hr = E_FAIL;
        }
        return hr;
    }

    // read_ulong_be(&header[0])
    *data_size = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);

    // memcpy(type, &header[4], 4)
    core::ptr::copy_nonoverlapping(header.as_ptr().add(4), type_, 4);

    if !data.is_null() {
        *data = malloc(*data_size as usize) as *mut BYTE;
        if (*data).is_null() {
            return E_OUTOFMEMORY;
        }

        hr = stream_read(stream, *data as *mut c_void, *data_size, &mut bytesread);

        if hr < 0 || bytesread < *data_size {
            if hr >= 0 {
                hr = E_FAIL;
            }
            free(*data as *mut c_void);
            *data = core::ptr::null_mut();
            return hr;
        }

        // Windows ignores CRC of the chunk
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "C" fn reverse_bgr8(bytesperpixel: UINT, bits: LPBYTE, width: UINT, height: UINT, stride: INT) {
    for y in 0..height {
        let mut pixel: *mut BYTE = bits.wrapping_offset(stride.wrapping_mul(y as INT) as isize);
        for _x in 0..width {
            let temp = *pixel.add(2);
            *pixel.add(2) = *pixel;
            *pixel = temp;
            pixel = pixel.wrapping_add(bytesperpixel as usize);
        }
    }
}
