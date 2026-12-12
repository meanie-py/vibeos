// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B9DE06099730: [u16; 24] = [
    0x0045u16, 0x006E, 0x0061, 0x0062, 0x006C, 0x0065, 0x0056, 0x0035, 0x0048, 0x0065,
    0x0061, 0x0064, 0x0065, 0x0072, 0x0033, 0x0032, 0x0062, 0x0070, 0x0070, 0x0042,
    0x0047, 0x0052, 0x0041, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut formats: [bmp_pixelformat; 11] = unsafe {
    [
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat24bppBGR,
            bpp: 24 as UINT,
            colors: 0 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormatBlackWhite,
            bpp: 1 as UINT,
            colors: 2 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat1bppIndexed,
            bpp: 1 as UINT,
            colors: 2 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat2bppIndexed,
            bpp: 2 as UINT,
            colors: 4 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat4bppIndexed,
            bpp: 4 as UINT,
            colors: 16 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat8bppIndexed,
            bpp: 8 as UINT,
            colors: 256 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat16bppBGR555,
            bpp: 16 as UINT,
            colors: 0 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat16bppBGR565,
            bpp: 16 as UINT,
            colors: 0 as UINT,
            compression: BI_BITFIELDS as DWORD,
            redmask: 0xf800 as DWORD,
            greenmask: 0x7e0 as DWORD,
            bluemask: 0x1f as DWORD,
            alphamask: 0 as DWORD,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat32bppBGR,
            bpp: 32 as UINT,
            colors: 0 as UINT,
            compression: BI_RGB as DWORD,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
        bmp_pixelformat {
            guid: &raw const GUID_WICPixelFormat32bppBGRA,
            bpp: 32 as UINT,
            colors: 0 as UINT,
            compression: BI_BITFIELDS as DWORD,
            redmask: 0xff0000 as DWORD,
            greenmask: 0xff00 as DWORD,
            bluemask: 0xff as DWORD,
            alphamask: 0xff000000 as DWORD,
        },
        bmp_pixelformat {
            guid: ::core::ptr::null::<WICPixelFormatGUID>(),
            bpp: 0,
            colors: 0,
            compression: 0,
            redmask: 0,
            greenmask: 0,
            bluemask: 0,
            alphamask: 0,
        },
    ]
};

// #define COBJMACROS: no Rust equivalent, nothing emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug-channel registration, nothing emitted.

#[repr(C)]
pub struct bmp_pixelformat {
    pub guid: *const WICPixelFormatGUID,
    pub bpp: UINT,
    pub colors: UINT, /* palette size */
    pub compression: DWORD,
    pub redmask: DWORD,
    pub greenmask: DWORD,
    pub bluemask: DWORD,
    pub alphamask: DWORD,
}
pub type Pbmp_pixelformat = *mut bmp_pixelformat;

// formats: defined exactly by c2rust's file-scope data -- not emitted here.

#[repr(C)]
pub struct BmpFrameEncode {
    pub IWICBitmapFrameEncode_iface: IWICBitmapFrameEncode,
    pub ref_: LONG,
    pub stream: *mut IStream,
    pub initialized: BOOL,
    pub width: UINT,
    pub height: UINT,
    pub bits: *mut BYTE,
    pub format: *const bmp_pixelformat,
    pub xres: f64,
    pub yres: f64,
    pub lineswritten: UINT,
    pub stride: UINT,
    pub palette: [WICColor; 256],
    pub colors: UINT,
    pub committed: BOOL,
}
pub type PBmpFrameEncode = *mut BmpFrameEncode;

// static const IWICBitmapFrameEncodeVtbl BmpFrameEncode_Vtbl: generated by vtbl_gen.py, skipped.

#[repr(C)]
pub struct BmpEncoder {
    pub IWICBitmapEncoder_iface: IWICBitmapEncoder,
    pub ref_: LONG,
    pub stream: *mut IStream,
    pub frame: *mut BmpFrameEncode,
}
pub type PBmpEncoder = *mut BmpEncoder;

// static const IWICBitmapEncoderVtbl BmpEncoder_Vtbl: generated by vtbl_gen.py, skipped.
unsafe extern "C" fn impl_from_IWICBitmapFrameEncode(
    iface: *mut IWICBitmapFrameEncode,
) -> *mut BmpFrameEncode {
    return (iface as usize)
        .wrapping_sub(core::mem::offset_of!(BmpFrameEncode, IWICBitmapFrameEncode_iface))
        as *mut BmpFrameEncode;
}

unsafe extern "system" fn BmpFrameEncode_QueryInterface(iface: *mut IWICBitmapFrameEncode, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameEncode), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFrameEncode_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn BmpFrameEncode_AddRef(iface: *mut IWICBitmapFrameEncode) -> ULONG {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn BmpFrameEncode_Release(iface: *mut IWICBitmapFrameEncode) -> ULONG {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free((*This).bits as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn BmpFrameEncode_Initialize(
    iface: *mut IWICBitmapFrameEncode,
    pIEncoderOptions: *mut IPropertyBag2,
) -> HRESULT {
    let mut This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if (*This).initialized != 0 {
        return WINCODEC_ERR_WRONGSTATE;
    }

    if !pIEncoderOptions.is_null() {
        WARN!("ignoring encoder options.\n");
    }

    (*This).initialized = (TRUE as i32);

    return S_OK;
}

unsafe extern "system" fn BmpFrameEncode_SetSize(iface: *mut IWICBitmapFrameEncode, uiWidth: UINT, uiHeight: UINT) -> HRESULT {
    let mut This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if (*This).initialized == 0 || !(*This).bits.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    (*This).width = uiWidth;
    (*This).height = uiHeight;

    return S_OK;
}

unsafe extern "system" fn BmpFrameEncode_SetResolution(iface: *mut IWICBitmapFrameEncode, dpiX: f64, dpiY: f64) -> HRESULT {
    let mut This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    TRACE!("(%p,%0.2f,%0.2f)\n", iface, dpiX, dpiY);

    if (*This).initialized == 0 || !(*This).bits.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    (*This).xres = dpiX;
    (*This).yres = dpiY;

    return S_OK;
}

unsafe extern "system" fn BmpFrameEncode_SetPixelFormat(
    iface: *mut IWICBitmapFrameEncode,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut i: i32;

    if (*This).initialized == 0 || !(*This).bits.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    if IsEqualGUID!(pPixelFormat, core::ptr::addr_of!(GUID_WICPixelFormatBlackWhite)) != false {
        *pPixelFormat = GUID_WICPixelFormat1bppIndexed;
    } else if IsEqualGUID!(pPixelFormat, core::ptr::addr_of!(GUID_WICPixelFormat2bppIndexed)) != false {
        *pPixelFormat = GUID_WICPixelFormat4bppIndexed;
    }

    i = 0;
    while !formats[i as usize].guid.is_null() {
        if IsEqualGUID!(formats[i as usize].guid, pPixelFormat) != false {
            break;
        }
        i += 1;
    }

    if formats[i as usize].guid.is_null() {
        i = 0;
    }

    (*This).format = core::ptr::addr_of!(formats[i as usize]) as *const bmp_pixelformat;
    memcpy(
        pPixelFormat as *mut core::ffi::c_void,
        (*(*This).format).guid as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );

    return S_OK;
}
unsafe extern "system" fn BmpFrameEncode_SetColorContexts(
    iface: *mut IWICBitmapFrameEncode,
    cCount: UINT,
    ppIColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("(%p,%u,%p): stub\n", iface, cCount, ppIColorContext);
    E_NOTIMPL
}

unsafe extern "system" fn BmpFrameEncode_SetPalette(
    iface: *mut IWICBitmapFrameEncode,
    palette: *mut IWICPalette,
) -> HRESULT {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    TRACE!("(%p,%p)\n", iface, palette);

    if palette.is_null() {
        return E_INVALIDARG;
    }

    if (*This).initialized == 0 {
        return WINCODEC_ERR_NOTINITIALIZED;
    }

    hr = IWICPalette_GetColors(
        palette,
        256,
        core::ptr::addr_of_mut!((*This).palette) as *mut WICColor,
        core::ptr::addr_of_mut!((*This).colors),
    );
    if hr == S_OK {
        let mut i: UINT;
        i = 0;
        while i < (*This).colors {
            (*This).palette[i as usize] |= 0xff000000;
            i = i.wrapping_add(1);
        }
    }
    return hr;
}
unsafe extern "system" fn BmpFrameEncode_SetThumbnail(
    iface: *mut IWICBitmapFrameEncode,
    pIThumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pIThumbnail);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}

unsafe extern "C" fn BmpFrameEncode_AllocateBits(This: *mut BmpFrameEncode) -> HRESULT {
    if (*This).bits.is_null() {
        if (*This).initialized == 0
            || (*This).width == 0
            || (*This).height == 0
            || (*This).format.is_null()
        {
            return WINCODEC_ERR_WRONGSTATE;
        }

        (*This).stride = (((*This).width.wrapping_mul((*(*This).format).bpp))
            .wrapping_add(31))
            .wrapping_div(32)
            .wrapping_mul(4);
        (*This).bits = calloc(((*This).stride as size_t) as _, ((*This).height as size_t) as _) as *mut BYTE;
        if (*This).bits.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    return S_OK;
}

unsafe extern "system" fn BmpFrameEncode_WritePixels(
    mut iface: *mut IWICBitmapFrameEncode,
    mut lineCount: UINT,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbPixels: *mut BYTE,
) -> HRESULT {
    let mut This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut dstbuffersize: UINT = 0;
    let mut bytesperrow: UINT = 0;
    let mut row: UINT = 0;
    let mut dst: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut src: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%u,%u,%u,%p)\n", iface, lineCount, cbStride, cbBufferSize, pbPixels);

    if (*This).initialized == 0
        || (*This).width == 0
        || (*This).height == 0
        || (*This).format.is_null()
    {
        return WINCODEC_ERR_WRONGSTATE;
    }

    hr = BmpFrameEncode_AllocateBits(This);
    if hr < 0 {
        return hr;
    }

    bytesperrow = (*(*This).format)
        .bpp
        .wrapping_mul((*This).width)
        .wrapping_add(7)
        .wrapping_div(8);

    if (*This).stride < bytesperrow {
        return E_INVALIDARG;
    }

    dstbuffersize = (*This)
        .stride
        .wrapping_mul((*This).height.wrapping_sub((*This).lineswritten));
    if (*This)
        .stride
        .wrapping_mul(lineCount.wrapping_sub(1))
        .wrapping_add(bytesperrow)
        > dstbuffersize
    {
        return E_INVALIDARG;
    }

    src = pbPixels;
    dst = (*This).bits.offset(
        (*This).stride.wrapping_mul(
            (*This)
                .height
                .wrapping_sub((*This).lineswritten)
                .wrapping_sub(1),
        ) as isize,
    );
    row = 0;
    while row < lineCount {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            bytesperrow as usize,
        );
        src = src.offset(cbStride as isize);
        dst = dst.offset(-((*This).stride as isize));
        row = row.wrapping_add(1);
    }

    (*This).lineswritten = (*This).lineswritten.wrapping_add(lineCount);

    return S_OK;
}

unsafe extern "system" fn BmpFrameEncode_WriteSource(iface: *mut IWICBitmapFrameEncode, pIBitmapSource: *mut IWICBitmapSource, prc: *mut WICRect) -> HRESULT {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;
    TRACE!("(%p,%p,%s)\n", iface, pIBitmapSource, debug_wic_rect(prc));

    if (*This).initialized == 0 {
        return WINCODEC_ERR_WRONGSTATE;
    }

    hr = configure_write_source(iface, pIBitmapSource, prc,
        if !(*This).format.is_null() { (*(*This).format).guid } else { core::ptr::null::<WICPixelFormatGUID>() },
        (*This).width as INT, (*This).height as INT,
        (*This).xres, (*This).yres);

    if hr >= 0 {
        hr = write_source(iface, pIBitmapSource, prc,
            (*(*This).format).guid, (*(*This).format).bpp,
            ((*This).colors == 0 && (*(*This).format).colors != 0) as i32,
            (*This).width as INT, (*This).height as INT);
    }

    return hr;
}

unsafe extern "system" fn BmpFrameEncode_Commit(iface: *mut IWICBitmapFrameEncode) -> HRESULT {
    let This: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut bfh: BITMAPFILEHEADER = core::mem::zeroed();
    let mut bih: BITMAPV5HEADER = core::mem::zeroed();
    let mut info_size: UINT;
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut byteswritten: ULONG = core::mem::zeroed();
    let mut hr: HRESULT;

    if (*This).bits.is_null() || (*This).committed != 0 || (*This).height != (*This).lineswritten {
        return WINCODEC_ERR_WRONGSTATE;
    }

    bfh.bfType = 0x4d42 as WORD; /* "BM" */
    bfh.bfReserved1 = 0 as WORD;
    bfh.bfReserved2 = 0 as WORD;

    info_size = core::mem::size_of::<BITMAPINFOHEADER>() as UINT;
    bih.bV5Size = info_size as DWORD;
    bih.bV5Width = (*This).width as LONG;
    bih.bV5Height = (*This).height as LONG;
    bih.bV5Planes = 1 as WORD;
    bih.bV5BitCount = (*(*This).format).bpp as WORD;
    bih.bV5Compression = (*(*This).format).compression;
    bih.bV5SizeImage = (*This).stride.wrapping_mul((*This).height) as DWORD;
    bih.bV5XPelsPerMeter = (((*This).xres + 0.0127f64) / 0.0254f64) as LONG;
    bih.bV5YPelsPerMeter = (((*This).yres + 0.0127f64) / 0.0254f64) as LONG;
    bih.bV5ClrUsed = (if (*(*This).format).bpp <= 8 {
        (*This).colors
    } else {
        0
    }) as DWORD;
    bih.bV5ClrImportant = bih.bV5ClrUsed;

    if (*(*This).format).compression == BI_BITFIELDS {
        if (*(*This).format).alphamask != 0 {
            info_size = core::mem::size_of::<BITMAPV4HEADER>() as UINT;
            bih.bV5Size = info_size as DWORD;
        } else {
            info_size = (core::mem::size_of::<BITMAPINFOHEADER>() as UINT)
                .wrapping_add(12 as UINT);
        }
        bih.bV5RedMask = (*(*This).format).redmask;
        bih.bV5GreenMask = (*(*This).format).greenmask;
        bih.bV5BlueMask = (*(*This).format).bluemask;
        bih.bV5AlphaMask = (*(*This).format).alphamask;
        bih.bV5CSType = LCS_DEVICE_RGB as DWORD;
    }

    bfh.bfSize = (core::mem::size_of::<BITMAPFILEHEADER>() as UINT)
        .wrapping_add(info_size)
        .wrapping_add(bih.bV5SizeImage) as DWORD;
    bfh.bfOffBits = (core::mem::size_of::<BITMAPFILEHEADER>() as UINT).wrapping_add(info_size) as DWORD;
    bfh.bfOffBits = bfh.bfOffBits.wrapping_add(
        bih.bV5ClrUsed.wrapping_mul(core::mem::size_of::<WICColor>() as DWORD),
    );

    pos.QuadPart = 0 as LONGLONG;
    hr = IStream_Seek(
        (*This).stream,
        pos,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    if hr < 0 {
        return hr;
    }

    hr = IStream_Write(
        (*This).stream,
        core::ptr::addr_of_mut!(bfh) as *const core::ffi::c_void,
        core::mem::size_of::<BITMAPFILEHEADER>() as ULONG,
        core::ptr::addr_of_mut!(byteswritten),
    );
    if hr < 0 {
        return hr;
    }
    if byteswritten != core::mem::size_of::<BITMAPFILEHEADER>() as ULONG {
        return E_FAIL;
    }

    hr = IStream_Write(
        (*This).stream,
        core::ptr::addr_of_mut!(bih) as *const core::ffi::c_void,
        info_size as ULONG,
        core::ptr::addr_of_mut!(byteswritten),
    );
    if hr < 0 {
        return hr;
    }
    if byteswritten != info_size as ULONG {
        return E_FAIL;
    }

    /* write the palette */
    if (*(*This).format).colors != 0 {
        hr = IStream_Write(
            (*This).stream,
            core::ptr::addr_of_mut!((*This).palette) as *mut WICColor as *const core::ffi::c_void,
            ((*This).colors as usize).wrapping_mul(core::mem::size_of::<WICColor>() as usize) as ULONG,
            core::ptr::addr_of_mut!(byteswritten),
        );
        if hr < 0 {
            return hr;
        }
        if byteswritten as usize
            != ((*This).colors as usize).wrapping_mul(core::mem::size_of::<WICColor>() as usize)
        {
            return E_FAIL;
        }
    }

    hr = IStream_Write(
        (*This).stream,
        (*This).bits as *const core::ffi::c_void,
        bih.bV5SizeImage as ULONG,
        core::ptr::addr_of_mut!(byteswritten),
    );
    if hr < 0 {
        return hr;
    }
    if byteswritten != bih.bV5SizeImage {
        return E_FAIL;
    }

    (*This).committed = TRUE as BOOL;

    return S_OK;
}

unsafe extern "system" fn BmpFrameEncode_GetMetadataQueryWriter(
    iface: *mut IWICBitmapFrameEncode,
    query_writer: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    let encoder: *mut BmpFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if (*encoder).initialized == 0 {
        return WINCODEC_ERR_NOTINITIALIZED;
    }

    return WINCODEC_ERR_UNSUPPORTEDOPERATION;
}

unsafe extern "C" fn impl_from_IWICBitmapEncoder(iface: *mut IWICBitmapEncoder) -> *mut BmpEncoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BmpEncoder, IWICBitmapEncoder_iface))
        as *mut BmpEncoder;
}

unsafe extern "system" fn BmpEncoder_QueryInterface(iface: *mut IWICBitmapEncoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0
        || IsEqualIID!(&raw const IID_IWICBitmapEncoder, iid) != 0
    {
        *ppv = &raw mut (*This).IWICBitmapEncoder_iface as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn BmpEncoder_AddRef(iface: *mut IWICBitmapEncoder) -> ULONG {
    let mut This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn BmpEncoder_Release(iface: *mut IWICBitmapEncoder) -> ULONG {
    let This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        if !(*This).frame.is_null() {
            IWICBitmapFrameEncode_Release(core::ptr::addr_of_mut!((*(*This).frame).IWICBitmapFrameEncode_iface));
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn BmpEncoder_Initialize(iface: *mut IWICBitmapEncoder, pIStream: *mut IStream, cacheOption: WICBitmapEncoderCacheOption) -> HRESULT {
    let This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);

    IStream_AddRef(pIStream);
    (*This).stream = pIStream;

    return S_OK;
}

unsafe extern "system" fn BmpEncoder_GetContainerFormat(iface: *mut IWICBitmapEncoder, pguidContainerFormat: *mut GUID) -> HRESULT {
    let _ = iface;
    if pguidContainerFormat.is_null() {
        return E_INVALIDARG;
    }

    memcpy(pguidContainerFormat as *mut core::ffi::c_void, core::ptr::addr_of!(GUID_ContainerFormatBmp) as *const core::ffi::c_void, core::mem::size_of::<GUID>());
    return S_OK;
}

unsafe extern "system" fn BmpEncoder_GetEncoderInfo(iface: *mut IWICBitmapEncoder, info: *mut *mut IWICBitmapEncoderInfo) -> HRESULT {
    let mut comp_info: *mut IWICComponentInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if info.is_null() { return E_INVALIDARG; }

    hr = CreateComponentInfo(core::ptr::addr_of!(CLSID_WICBmpEncoder), core::ptr::addr_of_mut!(comp_info));
    if hr == S_OK
    {
        hr = IWICComponentInfo_QueryInterface(comp_info, core::ptr::addr_of!(IID_IWICBitmapEncoderInfo), info as *mut *mut core::ffi::c_void);
        IWICComponentInfo_Release(comp_info);
    }
    return hr;
}
unsafe extern "system" fn BmpEncoder_SetColorContexts(
    iface: *mut IWICBitmapEncoder,
    cCount: UINT,
    ppIColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("(%p,%u,%p): stub\n", iface, cCount, ppIColorContext);
    E_NOTIMPL
}

unsafe extern "system" fn BmpEncoder_SetPalette(iface: *mut IWICBitmapEncoder, palette: *mut IWICPalette) -> HRESULT {
    let This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);
    return if !(*This).stream.is_null() { WINCODEC_ERR_UNSUPPORTEDOPERATION } else { WINCODEC_ERR_NOTINITIALIZED };
}
unsafe extern "system" fn BmpEncoder_SetThumbnail(
    iface: *mut IWICBitmapEncoder,
    pIThumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIThumbnail);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpEncoder_SetPreview(
    iface: *mut IWICBitmapEncoder,
    pIPreview: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIPreview);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn BmpEncoder_CreateNewFrame(
    mut iface: *mut IWICBitmapEncoder,
    mut ppIFrameEncode: *mut *mut IWICBitmapFrameEncode,
    mut ppIEncoderOptions: *mut *mut IPropertyBag2,
) -> HRESULT {
    let mut This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut encode: *mut BmpFrameEncode = core::ptr::null_mut::<BmpFrameEncode>();
    let mut hr: HRESULT = 0;
    static mut opts: [PROPBAG2; 1] = [PROPBAG2 {
        dwType: PROPBAG2_TYPE_DATA as DWORD,
        vt: VT_BOOL as VARTYPE,
        cfType: 0 as CLIPFORMAT,
        dwHint: 0 as DWORD,
        pstrName: RUSTCONV_WSTR_B9DE06099730.as_ptr() as LPOLESTR,
        clsid: GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
    }];
    WINE_TRACE!("(%p,%p,%p)\n", iface, ppIFrameEncode, ppIEncoderOptions);

    if !(*This).frame.is_null() {
        return WINCODEC_ERR_UNSUPPORTEDOPERATION;
    }

    if (*This).stream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }

    if !ppIEncoderOptions.is_null() {
        hr = CreatePropertyBag2(
            core::ptr::addr_of!(opts) as *const PROPBAG2,
            ARRAY_SIZE!(opts) as UINT,
            ppIEncoderOptions,
        );
        if hr < 0 {
            return hr;
        }
    }

    encode = malloc(core::mem::size_of::<BmpFrameEncode>() as size_t) as *mut BmpFrameEncode;
    if encode.is_null() {
        IPropertyBag2_Release(*ppIEncoderOptions);
        *ppIEncoderOptions = core::ptr::null_mut::<IPropertyBag2>();
        return E_OUTOFMEMORY;
    }
    (*encode).IWICBitmapFrameEncode_iface.lpVtbl = core::ptr::addr_of!(BmpFrameEncode_Vtbl);
    (*encode).ref_ = 2;
    IStream_AddRef((*This).stream);
    (*encode).stream = (*This).stream;
    (*encode).initialized = (FALSE as i32);
    (*encode).width = 0;
    (*encode).height = 0;
    (*encode).bits = core::ptr::null_mut::<BYTE>();
    (*encode).format = core::ptr::null::<bmp_pixelformat>();
    (*encode).xres = 0.0f64;
    (*encode).yres = 0.0f64;
    (*encode).lineswritten = 0;
    (*encode).colors = 0;
    (*encode).committed = (FALSE as i32);

    *ppIFrameEncode = core::ptr::addr_of_mut!((*encode).IWICBitmapFrameEncode_iface);
    (*This).frame = encode;

    return S_OK;
}

unsafe extern "system" fn BmpEncoder_Commit(mut iface: *mut IWICBitmapEncoder) -> HRESULT {
    let mut This: *mut BmpEncoder = impl_from_IWICBitmapEncoder(iface);
    WINE_TRACE!("(%p)\n", iface);
    if (*This).frame.is_null() || (*(*This).frame).committed == 0 {
        return WINCODEC_ERR_WRONGSTATE;
    }
    return S_OK;
}
unsafe extern "system" fn BmpEncoder_GetMetadataQueryWriter(
    iface: *mut IWICBitmapEncoder,
    ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, ppIMetadataQueryWriter);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn BmpEncoder_CreateInstance(iid: *const IID, mut ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut BmpEncoder = ::core::ptr::null_mut::<BmpEncoder>();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("(%s,%p)\n", debugstr_guid(iid as *const _GUID), ppv);
    *ppv = ::core::ptr::null_mut();
    This = malloc(::core::mem::size_of::<BmpEncoder>() as usize) as *mut BmpEncoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IWICBitmapEncoder_iface.lpVtbl = &raw const BmpEncoder_Vtbl;
    (*This).ref_ = 1 as LONG;
    (*This).stream = ::core::ptr::null_mut::<IStream>();
    (*This).frame = ::core::ptr::null_mut::<BmpFrameEncode>();
    ret = IWICBitmapEncoder_QueryInterface(&raw mut (*This).IWICBitmapEncoder_iface, iid, ppv);
    IWICBitmapEncoder_Release(&raw mut (*This).IWICBitmapEncoder_iface);
    return ret;
}

// COM vtable tables — generated from bmpencode.c by vtbl_gen.py
/// bmpencode.c:409 `static const IWICBitmapFrameEncodeVtbl BmpFrameEncode_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BmpFrameEncode_Vtbl: IWICBitmapFrameEncodeVtbl = IWICBitmapFrameEncodeVtbl {
    QueryInterface: Some(BmpFrameEncode_QueryInterface),
    AddRef: Some(BmpFrameEncode_AddRef),
    Release: Some(BmpFrameEncode_Release),
    Initialize: Some(BmpFrameEncode_Initialize),
    SetSize: Some(BmpFrameEncode_SetSize),
    SetResolution: Some(BmpFrameEncode_SetResolution),
    SetPixelFormat: Some(BmpFrameEncode_SetPixelFormat),
    SetColorContexts: Some(BmpFrameEncode_SetColorContexts),
    SetPalette: Some(BmpFrameEncode_SetPalette),
    SetThumbnail: Some(BmpFrameEncode_SetThumbnail),
    WritePixels: Some(BmpFrameEncode_WritePixels),
    WriteSource: Some(BmpFrameEncode_WriteSource),
    Commit: Some(BmpFrameEncode_Commit),
    GetMetadataQueryWriter: Some(BmpFrameEncode_GetMetadataQueryWriter),
};

/// bmpencode.c:626 `static const IWICBitmapEncoderVtbl BmpEncoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BmpEncoder_Vtbl: IWICBitmapEncoderVtbl = IWICBitmapEncoderVtbl {
    QueryInterface: Some(BmpEncoder_QueryInterface),
    AddRef: Some(BmpEncoder_AddRef),
    Release: Some(BmpEncoder_Release),
    Initialize: Some(BmpEncoder_Initialize),
    GetContainerFormat: Some(BmpEncoder_GetContainerFormat),
    GetEncoderInfo: Some(BmpEncoder_GetEncoderInfo),
    SetColorContexts: Some(BmpEncoder_SetColorContexts),
    SetPalette: Some(BmpEncoder_SetPalette),
    SetThumbnail: Some(BmpEncoder_SetThumbnail),
    SetPreview: Some(BmpEncoder_SetPreview),
    CreateNewFrame: Some(BmpEncoder_CreateNewFrame),
    Commit: Some(BmpEncoder_Commit),
    GetMetadataQueryWriter: Some(BmpEncoder_GetMetadataQueryWriter),
};
