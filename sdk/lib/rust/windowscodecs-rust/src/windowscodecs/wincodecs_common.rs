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
