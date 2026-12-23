use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut supported_formats: [pixelformatinfo; 25] =
    [
        pixelformatinfo {
            format: format_1bppIndexed,
            guid: &raw const GUID_WICPixelFormat1bppIndexed,
            copy_function: None,
            is_indexed_format: (TRUE as i32),
        },
        pixelformatinfo {
            format: format_2bppIndexed,
            guid: &raw const GUID_WICPixelFormat2bppIndexed,
            copy_function: None,
            is_indexed_format: (TRUE as i32),
        },
        pixelformatinfo {
            format: format_4bppIndexed,
            guid: &raw const GUID_WICPixelFormat4bppIndexed,
            copy_function: None,
            is_indexed_format: (TRUE as i32),
        },
        pixelformatinfo {
            format: format_8bppIndexed,
            guid: &raw const GUID_WICPixelFormat8bppIndexed,
            copy_function: Some(
                copypixels_to_8bppIndexed
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: (TRUE as i32),
        },
        pixelformatinfo {
            format: format_BlackWhite,
            guid: &raw const GUID_WICPixelFormatBlackWhite,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_2bppGray,
            guid: &raw const GUID_WICPixelFormat2bppGray,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_4bppGray,
            guid: &raw const GUID_WICPixelFormat4bppGray,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_8bppGray,
            guid: &raw const GUID_WICPixelFormat8bppGray,
            copy_function: Some(
                copypixels_to_8bppGray
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_16bppGray,
            guid: &raw const GUID_WICPixelFormat16bppGray,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_16bppBGR555,
            guid: &raw const GUID_WICPixelFormat16bppBGR555,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_16bppBGR565,
            guid: &raw const GUID_WICPixelFormat16bppBGR565,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_16bppBGRA5551,
            guid: &raw const GUID_WICPixelFormat16bppBGRA5551,
            copy_function: Some(
                copypixels_to_16bppBGRA5551
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_24bppBGR,
            guid: &raw const GUID_WICPixelFormat24bppBGR,
            copy_function: Some(
                copypixels_to_24bppBGR
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_24bppRGB,
            guid: &raw const GUID_WICPixelFormat24bppRGB,
            copy_function: Some(
                copypixels_to_24bppRGB
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppGrayFloat,
            guid: &raw const GUID_WICPixelFormat32bppGrayFloat,
            copy_function: Some(
                copypixels_to_32bppGrayFloat
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppBGR,
            guid: &raw const GUID_WICPixelFormat32bppBGR,
            copy_function: Some(
                copypixels_to_32bppBGR
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppRGB,
            guid: &raw const GUID_WICPixelFormat32bppRGB,
            copy_function: Some(
                copypixels_to_32bppRGB
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppBGRA,
            guid: &raw const GUID_WICPixelFormat32bppBGRA,
            copy_function: Some(
                copypixels_to_32bppBGRA
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppRGBA,
            guid: &raw const GUID_WICPixelFormat32bppRGBA,
            copy_function: Some(
                copypixels_to_32bppRGBA
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppPBGRA,
            guid: &raw const GUID_WICPixelFormat32bppPBGRA,
            copy_function: Some(
                copypixels_to_32bppPBGRA
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppPRGBA,
            guid: &raw const GUID_WICPixelFormat32bppPRGBA,
            copy_function: Some(
                copypixels_to_32bppPRGBA
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_48bppRGB,
            guid: &raw const GUID_WICPixelFormat48bppRGB,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_64bppRGBA,
            guid: &raw const GUID_WICPixelFormat64bppRGBA,
            copy_function: Some(
                copypixels_to_64bppRGBA
                    as unsafe extern "C" fn(
                        *mut FormatConverter,
                        *const WICRect,
                        UINT,
                        UINT,
                        *mut BYTE,
                        pixelformat,
                    ) -> HRESULT,
            ),
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_32bppCMYK,
            guid: &raw const GUID_WICPixelFormat32bppCMYK,
            copy_function: None,
            is_indexed_format: 0,
        },
        pixelformatinfo {
            format: format_1bppIndexed,
            guid: ::core::ptr::null::<WICPixelFormatGUID>(),
            copy_function: None,
            is_indexed_format: 0,
        },
    ];


pub const format_1bppIndexed: i32 = 0;
pub const format_2bppIndexed: i32 = 1;
pub const format_4bppIndexed: i32 = 2;
pub const format_8bppIndexed: i32 = 3;
pub const format_BlackWhite: i32 = 4;
pub const format_2bppGray: i32 = 5;
pub const format_4bppGray: i32 = 6;
pub const format_8bppGray: i32 = 7;
pub const format_16bppGray: i32 = 8;
pub const format_16bppBGR555: i32 = 9;
pub const format_16bppBGR565: i32 = 10;
pub const format_16bppBGRA5551: i32 = 11;
pub const format_24bppBGR: i32 = 12;
pub const format_24bppRGB: i32 = 13;
pub const format_32bppGrayFloat: i32 = 14;
pub const format_32bppBGR: i32 = 15;
pub const format_32bppRGB: i32 = 16;
pub const format_32bppBGRA: i32 = 17;
pub const format_32bppRGBA: i32 = 18;
pub const format_32bppPBGRA: i32 = 19;
pub const format_32bppPRGBA: i32 = 20;
pub const format_48bppRGB: i32 = 21;
pub const format_64bppRGBA: i32 = 22;
pub const format_32bppCMYK: i32 = 23;

pub type pixelformat = i32;

pub type copyfunc = Option<unsafe extern "C" fn(
    This: *mut FormatConverter,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
    source_format: pixelformat,
) -> HRESULT>;

#[repr(C)]
pub struct pixelformatinfo {
    pub format: pixelformat,
    pub guid: *const WICPixelFormatGUID,
    pub copy_function: copyfunc,
    pub is_indexed_format: BOOL,
}

#[repr(C)]
pub struct FormatConverter {
    pub IWICFormatConverter_iface: IWICFormatConverter,
    pub ref_: LONG,
    pub source: *mut IWICBitmapSource,
    pub dst_format: *const pixelformatinfo,
    pub src_format: *const pixelformatinfo,
    pub dither: WICBitmapDitherType,
    pub alpha_threshold: f64,
    pub palette: *mut IWICPalette,
    pub lock: CRITICAL_SECTION, // must be held when initialized
}

unsafe extern "C" fn to_sRGB_component(mut f: f32) -> f32 {
    if f <= 0.0031308f32 {
        return 12.92f32 * f;
    }
    return 1.055f32 * powf(f, 1.0f32 / 2.4f32) - 0.055f32;
}

unsafe extern "C" fn impl_from_IWICFormatConverter(iface: *mut IWICFormatConverter) -> *mut FormatConverter {
    return CONTAINING_RECORD!(iface, FormatConverter, IWICFormatConverter_iface);
}

unsafe extern "C" fn copypixels_to_32bppBGRA(
    This: *mut FormatConverter,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
    source_format: pixelformat,
) -> HRESULT {
    match source_format as ::core::ffi::c_uint {
        0 | 4 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcbyte: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();
                let mut colors: [WICColor; 2] = [0; 2];
                let mut palette: *mut IWICPalette = core::ptr::null_mut::<IWICPalette>();
                let mut actualcolors: UINT = 0;

                res = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));
                if res < 0 {
                    return res;
                }

                if source_format as ::core::ffi::c_uint
                    == format_1bppIndexed as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    res = IWICBitmapSource_CopyPalette((*This).source, palette);
                } else {
                    res = IWICPalette_InitializePredefined(
                        palette,
                        WICBitmapPaletteTypeFixedBW,
                        (FALSE) as BOOL,
                    );
                }

                if res >= 0 {
                    res = IWICPalette_GetColors(
                        palette,
                        2,
                        core::ptr::addr_of_mut!(colors) as *mut WICColor,
                        core::ptr::addr_of_mut!(actualcolors),
                    );
                }

                IWICPalette_Release(palette);
                if res < 0 {
                    return res;
                }

                srcstride = (((*prc).Width + 7) / 8) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcbyte = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut srcval: BYTE = *srcbyte;
                            srcbyte = srcbyte.add(1);
                            *dstpixel = colors[(((srcval as INT) >> 7) & 1) as usize] as DWORD;
                            dstpixel = dstpixel.add(1);
                            if x + 1 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 6) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 2 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 5) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 3 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 4) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 4 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 3) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 5 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 2) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 6 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 1) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 7 < (*prc).Width {
                                *dstpixel = colors[((srcval as INT) & 1) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            x += 8;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        // C: `case format_2bppIndexed: case format_2bppGray:` (enum pixelformat: 1, 5). The
        // translation had `2 | 5`, sending 4bpp-indexed here and 2bpp-indexed nowhere.
        1 | 5 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcbyte: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();
                let mut colors: [WICColor; 4] = [0; 4];
                let mut palette: *mut IWICPalette = core::ptr::null_mut::<IWICPalette>();
                let mut actualcolors: UINT = 0;

                res = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));
                if res < 0 {
                    return res;
                }

                if source_format as ::core::ffi::c_uint
                    == format_2bppIndexed as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    res = IWICBitmapSource_CopyPalette((*This).source, palette);
                } else {
                    res = IWICPalette_InitializePredefined(
                        palette,
                        WICBitmapPaletteTypeFixedGray4,
                        (FALSE) as BOOL,
                    );
                }

                if res >= 0 {
                    res = IWICPalette_GetColors(
                        palette,
                        4,
                        core::ptr::addr_of_mut!(colors) as *mut WICColor,
                        core::ptr::addr_of_mut!(actualcolors),
                    );
                }

                IWICPalette_Release(palette);
                if res < 0 {
                    return res;
                }

                srcstride = (((*prc).Width + 3) / 4) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcbyte = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut srcval: BYTE = *srcbyte;
                            srcbyte = srcbyte.add(1);
                            *dstpixel = colors[((srcval as INT) >> 6) as usize] as DWORD;
                            dstpixel = dstpixel.add(1);
                            if x + 1 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 4) & 0x3) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 2 < (*prc).Width {
                                *dstpixel = colors[(((srcval as INT) >> 2) & 0x3) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            if x + 3 < (*prc).Width {
                                *dstpixel = colors[((srcval as INT) & 0x3) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            x += 4;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        // C: `case format_4bppIndexed: case format_4bppGray:` (2, 6); was `4 | 6`, and 4 is
        // BlackWhite, already taken by the 1bpp arm, so this arm only ever saw 4bppGray.
        2 | 6 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcbyte: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();
                let mut colors: [WICColor; 16] = [0; 16];
                let mut palette: *mut IWICPalette = core::ptr::null_mut::<IWICPalette>();
                let mut actualcolors: UINT = 0;

                res = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));
                if res < 0 {
                    return res;
                }

                if source_format as ::core::ffi::c_uint
                    == format_4bppIndexed as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    res = IWICBitmapSource_CopyPalette((*This).source, palette);
                } else {
                    res = IWICPalette_InitializePredefined(
                        palette,
                        WICBitmapPaletteTypeFixedGray16,
                        (FALSE) as BOOL,
                    );
                }

                if res >= 0 {
                    res = IWICPalette_GetColors(
                        palette,
                        16,
                        core::ptr::addr_of_mut!(colors) as *mut WICColor,
                        core::ptr::addr_of_mut!(actualcolors),
                    );
                }

                IWICPalette_Release(palette);
                if res < 0 {
                    return res;
                }

                srcstride = (((*prc).Width + 1) / 2) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcbyte = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut srcval: BYTE = *srcbyte;
                            srcbyte = srcbyte.add(1);
                            *dstpixel = colors[((srcval as INT) >> 4) as usize] as DWORD;
                            dstpixel = dstpixel.add(1);
                            if x + 1 < (*prc).Width {
                                *dstpixel = colors[((srcval as INT) & 0xf) as usize] as DWORD;
                                dstpixel = dstpixel.add(1);
                            }
                            x += 2;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        7 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcbyte: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = (*prc).Width as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcbyte = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            *dstpixel = (0xff000000
                                | (((*srcbyte) as DWORD) << 16)
                                | (((*srcbyte) as DWORD) << 8)
                                | ((*srcbyte) as DWORD));
                            dstpixel = dstpixel.add(1);
                            srcbyte = srcbyte.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        3 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcbyte: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();
                let mut colors: [WICColor; 256] = [0; 256];
                let mut palette: *mut IWICPalette = core::ptr::null_mut::<IWICPalette>();
                let mut actualcolors: UINT = 0;

                res = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));
                if res < 0 {
                    return res;
                }

                res = IWICBitmapSource_CopyPalette((*This).source, palette);
                if res >= 0 {
                    res = IWICPalette_GetColors(
                        palette,
                        256,
                        core::ptr::addr_of_mut!(colors) as *mut WICColor,
                        core::ptr::addr_of_mut!(actualcolors),
                    );
                }

                IWICPalette_Release(palette);

                if res < 0 {
                    return res;
                }

                srcstride = (*prc).Width as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcbyte = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            *dstpixel = colors[*srcbyte as usize] as DWORD;
                            dstpixel = dstpixel.add(1);
                            srcbyte = srcbyte.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        8 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcbyte: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = ((*prc).Width * 2) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcbyte = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            srcbyte = srcbyte.add(1);
                            *dstpixel = (0xff000000
                                | (((*srcbyte) as DWORD) << 16)
                                | (((*srcbyte) as DWORD) << 8)
                                | ((*srcbyte) as DWORD));
                            dstpixel = dstpixel.add(1);
                            srcbyte = srcbyte.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        9 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const WORD = core::ptr::null::<WORD>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = (2 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        let _ = core::mem::size_of::<WORD>();
                        srcpixel = srcrow as *const WORD;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut srcval: WORD = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            *dstpixel = 0xff000000
                                | (((srcval as DWORD) << 9) & 0xf80000)
                                | (((srcval as DWORD) << 4) & 0x070000)
                                | (((srcval as DWORD) << 6) & 0x00f800)
                                | (((srcval as DWORD) << 1) & 0x000700)
                                | (((srcval as DWORD) << 3) & 0x0000f8)
                                | (((srcval as DWORD) >> 2) & 0x000007);
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        10 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const WORD = core::ptr::null::<WORD>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = (2 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        let _ = core::mem::size_of::<WORD>();
                        srcpixel = srcrow as *const WORD;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut srcval: WORD = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            *dstpixel = 0xff000000
                                | (((srcval as DWORD) << 8) & 0xf80000)
                                | (((srcval as DWORD) << 3) & 0x070000)
                                | (((srcval as DWORD) << 5) & 0x00fc00)
                                | (((srcval as DWORD) >> 1) & 0x000300)
                                | (((srcval as DWORD) << 3) & 0x0000f8)
                                | (((srcval as DWORD) >> 2) & 0x000007);
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        11 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const WORD = core::ptr::null::<WORD>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = (2 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        let _ = core::mem::size_of::<WORD>();
                        srcpixel = srcrow as *const WORD;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut srcval: WORD = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            *dstpixel = (if ((srcval as DWORD) & 0x8000) != 0 {
                                0xff000000 as DWORD
                            } else {
                                0 as DWORD
                            })
                                | (((srcval as DWORD) << 9) & 0xf80000)
                                | (((srcval as DWORD) << 4) & 0x070000)
                                | (((srcval as DWORD) << 6) & 0x00f800)
                                | (((srcval as DWORD) << 1) & 0x000700)
                                | (((srcval as DWORD) << 3) & 0x0000f8)
                                | (((srcval as DWORD) >> 2) & 0x000007);
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        12 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut BYTE = core::ptr::null_mut::<BYTE>();

                srcstride = (3 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcpixel = srcrow;
                        dstpixel = dstrow;
                        x = 0;
                        while x < (*prc).Width {
                            *dstpixel = *srcpixel;
                            dstpixel = dstpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            *dstpixel = *srcpixel;
                            dstpixel = dstpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            *dstpixel = *srcpixel;
                            dstpixel = dstpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            *dstpixel = 255 as BYTE;
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        13 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut tmppixel: [BYTE; 3] = [0; 3];

                srcstride = (3 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcpixel = srcrow;
                        dstpixel = dstrow;
                        x = 0;
                        while x < (*prc).Width {
                            tmppixel[0] = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            tmppixel[1] = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            tmppixel[2] = *srcpixel;
                            srcpixel = srcpixel.add(1);

                            *dstpixel = tmppixel[2];
                            dstpixel = dstpixel.add(1);
                            *dstpixel = tmppixel[1];
                            dstpixel = dstpixel.add(1);
                            *dstpixel = tmppixel[0];
                            dstpixel = dstpixel.add(1);
                            *dstpixel = 255 as BYTE;
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        15 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;

                res = IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
                if res < 0 {
                    return res;
                }

                y = 0;
                while y < (*prc).Height {
                    x = 0;
                    while x < (*prc).Width {
                        *pbBuffer.offset(
                            (((cbStride as usize) * (y as usize))
                                + ((4 as usize) * (x as usize))
                                + (3 as usize)) as isize,
                        ) = 0xff as BYTE;
                        x += 1;
                    }
                    y += 1;
                }
            }
            return S_OK;
        }
        18 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;

                res = IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
                if res < 0 {
                    return res;
                }
                reverse_bgr8(
                    4 as UINT,
                    pbBuffer as LPBYTE,
                    (*prc).Width as UINT,
                    (*prc).Height as UINT,
                    cbStride as INT,
                );
            }
            return S_OK;
        }
        17 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
            }
            return S_OK;
        }
        19 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;

                res = IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
                if res < 0 {
                    return res;
                }

                y = 0;
                while y < (*prc).Height {
                    x = 0;
                    while x < (*prc).Width {
                        let mut alpha: BYTE = *pbBuffer.offset(
                            (((cbStride as usize) * (y as usize))
                                + ((4 as usize) * (x as usize))
                                + (3 as usize)) as isize,
                        );
                        if alpha != 0 && alpha != 255 {
                            *pbBuffer.offset(
                                (((cbStride as usize) * (y as usize))
                                    + ((4 as usize) * (x as usize))) as isize,
                            ) = (((*pbBuffer.offset(
                                (((cbStride as usize) * (y as usize))
                                    + ((4 as usize) * (x as usize))) as isize,
                            )) as INT)
                                * 255
                                / (alpha as INT)) as BYTE;
                            *pbBuffer.offset(
                                (((cbStride as usize) * (y as usize))
                                    + ((4 as usize) * (x as usize))
                                    + (1 as usize)) as isize,
                            ) = (((*pbBuffer.offset(
                                (((cbStride as usize) * (y as usize))
                                    + ((4 as usize) * (x as usize))
                                    + (1 as usize)) as isize,
                            )) as INT)
                                * 255
                                / (alpha as INT)) as BYTE;
                            *pbBuffer.offset(
                                (((cbStride as usize) * (y as usize))
                                    + ((4 as usize) * (x as usize))
                                    + (2 as usize)) as isize,
                            ) = (((*pbBuffer.offset(
                                (((cbStride as usize) * (y as usize))
                                    + ((4 as usize) * (x as usize))
                                    + (2 as usize)) as isize,
                            )) as INT)
                                * 255
                                / (alpha as INT)) as BYTE;
                        }
                        x += 1;
                    }
                    y += 1;
                }
            }
            return S_OK;
        }
        21 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = (6 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcpixel = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut red: BYTE = 0;
                            let mut green: BYTE = 0;
                            let mut blue: BYTE = 0;
                            srcpixel = srcpixel.add(1);
                            red = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            green = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            blue = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            *dstpixel = 0xff000000
                                | ((red as DWORD) << 16)
                                | ((green as DWORD) << 8)
                                | (blue as DWORD);
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        22 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = core::ptr::null::<BYTE>();
                let mut srcpixel: *const BYTE = core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut DWORD = core::ptr::null_mut::<DWORD>();

                srcstride = (8 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcpixel = srcrow;
                        dstpixel = dstrow as *mut DWORD;
                        x = 0;
                        while x < (*prc).Width {
                            let mut red: BYTE = 0;
                            let mut green: BYTE = 0;
                            let mut blue: BYTE = 0;
                            let mut alpha: BYTE = 0;
                            srcpixel = srcpixel.add(1);
                            red = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            green = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            blue = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            srcpixel = srcpixel.add(1);
                            alpha = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            *dstpixel = ((alpha as DWORD) << 24)
                                | ((red as DWORD) << 16)
                                | ((green as DWORD) << 8)
                                | (blue as DWORD);
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        23 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: UINT = 0;
                let mut y: UINT = 0;

                res = IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
                if res < 0 {
                    return res;
                }

                y = 0 as UINT;
                while y < (*prc).Height as UINT {
                    x = 0 as UINT;
                    while x < (*prc).Width as UINT {
                        let mut pixel: *mut BYTE = pbBuffer.offset(
                            (((cbStride as usize) * (y as usize))
                                + ((4 as usize) * (x as usize))) as isize,
                        );
                        let mut c: BYTE = *pixel.offset(0 as isize);
                        let mut m: BYTE = *pixel.offset(1 as isize);
                        let mut y: BYTE = *pixel.offset(2 as isize);
                        let mut k: BYTE = *pixel.offset(3 as isize);
                        *pixel.offset(0 as isize) = (((255 as INT) - (y as INT))
                            * ((255 as INT) - (k as INT))
                            / (255 as INT)) as BYTE;
                        *pixel.offset(1 as isize) = (((255 as INT) - (m as INT))
                            * ((255 as INT) - (k as INT))
                            / (255 as INT)) as BYTE;
                        *pixel.offset(2 as isize) = (((255 as INT) - (c as INT))
                            * ((255 as INT) - (k as INT))
                            / (255 as INT)) as BYTE;
                        *pixel.offset(3 as isize) = 255 as BYTE;
                        x = x.wrapping_add(1);
                    }
                    y = y.wrapping_add(1);
                }
            }
            return S_OK;
        }
        _ => {
            FIXME!("Unimplemented conversion path!\n");
            return WINCODEC_ERR_UNSUPPORTEDOPERATION;
        }
    }
}

unsafe extern "C" fn copypixels_to_32bppRGBA(
    mut This: *mut FormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
    mut source_format: pixelformat,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    match source_format as ::core::ffi::c_uint {
        // format_32bppRGB
        16 => {
            if !prc.is_null() {
                let mut x: INT = 0;
                let mut y: INT = 0;
                hr = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
                if hr < 0 {
                    return hr;
                }
                /* set all alpha values to 255 */
                y = 0 as INT;
                while y < (*prc).Height {
                    x = 0 as INT;
                    while x < (*prc).Width {
                        *pbBuffer.offset(
                            cbStride
                                .wrapping_mul(y as UINT)
                                .wrapping_add((4 as INT * x) as UINT)
                                .wrapping_add(3 as UINT) as isize,
                        ) = 0xff;
                        x += 1;
                    }
                    y += 1;
                }
            }
            return S_OK;
        }
        // format_32bppRGBA
        18 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
            }
            return S_OK;
        }
        // format_32bppPRGBA
        20 => {
            if !prc.is_null() {
                let mut x_0: INT = 0;
                let mut y_0: INT = 0;
                hr = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
                if hr < 0 {
                    return hr;
                }
                y_0 = 0 as INT;
                while y_0 < (*prc).Height {
                    x_0 = 0 as INT;
                    while x_0 < (*prc).Width {
                        let mut alpha: BYTE = *pbBuffer.offset(
                            cbStride
                                .wrapping_mul(y_0 as UINT)
                                .wrapping_add((4 as INT * x_0) as UINT)
                                .wrapping_add(3 as UINT) as isize,
                        );
                        if alpha != 0 && alpha != 255 {
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y_0 as UINT)
                                    .wrapping_add((4 as INT * x_0) as UINT)
                                    as isize,
                            ) = (*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y_0 as UINT)
                                    .wrapping_add((4 as INT * x_0) as UINT)
                                    as isize,
                            ) as INT
                                * 255
                                / alpha as INT) as BYTE;
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y_0 as UINT)
                                    .wrapping_add((4 as INT * x_0) as UINT)
                                    .wrapping_add(1 as UINT) as isize,
                            ) = (*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y_0 as UINT)
                                    .wrapping_add((4 as INT * x_0) as UINT)
                                    .wrapping_add(1 as UINT) as isize,
                            ) as INT
                                * 255
                                / alpha as INT) as BYTE;
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y_0 as UINT)
                                    .wrapping_add((4 as INT * x_0) as UINT)
                                    .wrapping_add(2 as UINT) as isize,
                            ) = (*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y_0 as UINT)
                                    .wrapping_add((4 as INT * x_0) as UINT)
                                    .wrapping_add(2 as UINT) as isize,
                            ) as INT
                                * 255
                                / alpha as INT) as BYTE;
                        }
                        x_0 += 1;
                    }
                    y_0 += 1;
                }
            }
            return S_OK;
        }
        _ => {
            hr = copypixels_to_32bppBGRA(
                This,
                prc,
                cbStride,
                cbBufferSize,
                pbBuffer,
                source_format,
            );
            if hr >= 0 && !prc.is_null() {
                reverse_bgr8(
                    4 as UINT,
                    pbBuffer as LPBYTE,
                    (*prc).Width as UINT,
                    (*prc).Height as UINT,
                    cbStride as INT,
                );
            }
            return hr;
        }
    };
}

unsafe extern "C" fn copypixels_to_32bppBGR(This: *mut FormatConverter, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, source_format: pixelformat) -> HRESULT {
    match source_format as ::core::ffi::c_uint {
        15 | 17 | 19 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
            }
            return S_OK;
        }
        _ => {
            return copypixels_to_32bppBGRA(This, prc, cbStride, cbBufferSize, pbBuffer, source_format);
        }
    }
}

unsafe extern "C" fn copypixels_to_32bppRGB(This: *mut FormatConverter, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, source_format: pixelformat) -> HRESULT {
    match source_format as ::core::ffi::c_uint {
        16 | 18 | 20 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
            }
            return S_OK;
        }
        _ => {
            return copypixels_to_32bppRGBA(This, prc, cbStride, cbBufferSize, pbBuffer, source_format);
        }
    }
}

unsafe extern "C" fn copypixels_to_32bppPBGRA(This: *mut FormatConverter, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, source_format: pixelformat) -> HRESULT {
    let mut hr: HRESULT;

    match source_format as ::core::ffi::c_uint {
        19 => {
            // format_32bppPBGRA
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
            }
            return S_OK as HRESULT;
        }
        _ => {
            hr = copypixels_to_32bppBGRA(This, prc, cbStride, cbBufferSize, pbBuffer, source_format);
            if (hr >= 0 as HRESULT) && !prc.is_null() {
                let mut x: INT;
                let mut y: INT;

                y = 0 as INT;
                while y < (*prc).Height {
                    x = 0 as INT;
                    while x < (*prc).Width {
                        let alpha: BYTE = *pbBuffer.offset(
                            cbStride
                                .wrapping_mul(y as UINT)
                                .wrapping_add((4 as INT * x) as UINT)
                                .wrapping_add(3 as UINT) as isize,
                        );
                        if alpha as ::core::ffi::c_int != 255 as ::core::ffi::c_int {
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 as INT * x) as UINT)
                                    as isize,
                            ) = ((*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 as INT * x) as UINT)
                                    as isize,
                            ) as ::core::ffi::c_int
                                * alpha as ::core::ffi::c_int
                                + 127 as ::core::ffi::c_int)
                                / 255 as ::core::ffi::c_int)
                                as BYTE;
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 as INT * x) as UINT)
                                    .wrapping_add(1 as UINT)
                                    as isize,
                            ) = ((*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 as INT * x) as UINT)
                                    .wrapping_add(1 as UINT)
                                    as isize,
                            ) as ::core::ffi::c_int
                                * alpha as ::core::ffi::c_int
                                + 127 as ::core::ffi::c_int)
                                / 255 as ::core::ffi::c_int)
                                as BYTE;
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 as INT * x) as UINT)
                                    .wrapping_add(2 as UINT)
                                    as isize,
                            ) = ((*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 as INT * x) as UINT)
                                    .wrapping_add(2 as UINT)
                                    as isize,
                            ) as ::core::ffi::c_int
                                * alpha as ::core::ffi::c_int
                                + 127 as ::core::ffi::c_int)
                                / 255 as ::core::ffi::c_int)
                                as BYTE;
                        }
                        x += 1;
                    }
                    y += 1;
                }
            }
            return hr;
        }
    }
}

unsafe extern "C" fn copypixels_to_32bppPRGBA(
    This: *mut FormatConverter,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
    source_format: pixelformat,
) -> HRESULT {
    let hr: HRESULT;
    match source_format as ::core::ffi::c_uint {
        20 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
            }
            return S_OK;
        }
        _ => {
            hr = copypixels_to_32bppRGBA(This, prc, cbStride, cbBufferSize, pbBuffer, source_format);
            if hr >= 0 && !prc.is_null() {
                let mut x: INT;
                let mut y: INT;
                y = 0;
                while y < (*prc).Height {
                    x = 0;
                    while x < (*prc).Width {
                        let alpha: BYTE = *pbBuffer.offset(
                            cbStride
                                .wrapping_mul(y as UINT)
                                .wrapping_add((4 * x) as UINT)
                                .wrapping_add(3 as UINT)
                                as isize,
                        );
                        if alpha as ::core::ffi::c_int != 255 {
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 * x) as UINT)
                                    as isize,
                            ) = ((*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 * x) as UINT)
                                    as isize,
                            ) as ::core::ffi::c_int
                                * alpha as ::core::ffi::c_int
                                + 127)
                                / 255) as BYTE;
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 * x) as UINT)
                                    .wrapping_add(1 as UINT)
                                    as isize,
                            ) = ((*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 * x) as UINT)
                                    .wrapping_add(1 as UINT)
                                    as isize,
                            ) as ::core::ffi::c_int
                                * alpha as ::core::ffi::c_int
                                + 127)
                                / 255) as BYTE;
                            *pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 * x) as UINT)
                                    .wrapping_add(2 as UINT)
                                    as isize,
                            ) = ((*pbBuffer.offset(
                                cbStride
                                    .wrapping_mul(y as UINT)
                                    .wrapping_add((4 * x) as UINT)
                                    .wrapping_add(2 as UINT)
                                    as isize,
                            ) as ::core::ffi::c_int
                                * alpha as ::core::ffi::c_int
                                + 127)
                                / 255) as BYTE;
                        }
                        x += 1;
                    }
                    y += 1;
                }
            }
            return hr;
        }
    };
}

unsafe extern "C" fn copypixels_to_24bppBGR(
    This: *mut FormatConverter,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
    source_format: pixelformat,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    match source_format as ::core::ffi::c_uint {
        12 | 13 => {
            if !prc.is_null() {
                hr = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
                if hr >= 0
                    && source_format as ::core::ffi::c_uint
                        == format_24bppRGB as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    reverse_bgr8(
                        3,
                        pbBuffer as LPBYTE,
                        (*prc).Width as UINT,
                        (*prc).Height as UINT,
                        cbStride as INT,
                    );
                }
                return hr;
            }
            return S_OK;
        }
        15 | 17 | 19 | 18 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = ::core::ptr::null::<BYTE>();
                let mut srcpixel: *const BYTE = ::core::ptr::null::<BYTE>();
                let mut dstrow: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
                let mut dstpixel: *mut BYTE = ::core::ptr::null_mut::<BYTE>();

                srcstride = (4 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    srcstride,
                    srcdatasize,
                    srcdata,
                );

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;

                    if source_format as ::core::ffi::c_uint
                        == format_32bppRGBA as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        y = 0 as INT;
                        while y < (*prc).Height {
                            srcpixel = srcrow;
                            dstpixel = dstrow;
                            x = 0 as INT;
                            while x < (*prc).Width {
                                *dstpixel = *srcpixel.offset(2 as isize); /* blue */
                                dstpixel = dstpixel.offset(1);
                                *dstpixel = *srcpixel.offset(1 as isize); /* green */
                                dstpixel = dstpixel.offset(1);
                                *dstpixel = *srcpixel.offset(0 as isize); /* red */
                                dstpixel = dstpixel.offset(1);
                                srcpixel = srcpixel.offset(4 as isize);
                                x += 1;
                            }
                            srcrow = srcrow.offset(srcstride as isize);
                            dstrow = dstrow.offset(cbStride as isize);
                            y += 1;
                        }
                    } else {
                        y = 0 as INT;
                        while y < (*prc).Height {
                            srcpixel = srcrow;
                            dstpixel = dstrow;
                            x = 0 as INT;
                            while x < (*prc).Width {
                                *dstpixel = *srcpixel; /* blue */
                                dstpixel = dstpixel.offset(1);
                                srcpixel = srcpixel.offset(1);
                                *dstpixel = *srcpixel; /* green */
                                dstpixel = dstpixel.offset(1);
                                srcpixel = srcpixel.offset(1);
                                *dstpixel = *srcpixel; /* red */
                                dstpixel = dstpixel.offset(1);
                                srcpixel = srcpixel.offset(1);
                                srcpixel = srcpixel.offset(1); /* alpha */
                                x += 1;
                            }
                            srcrow = srcrow.offset(srcstride as isize);
                            dstrow = dstrow.offset(cbStride as isize);
                            y += 1;
                        }
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        14 => {
            if !prc.is_null() {
                let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;

                srcstride = (4 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                hr = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    srcstride,
                    srcdatasize,
                    srcdata,
                );

                if hr >= 0 {
                    let mut x: INT = 0;
                    let mut y: INT = 0;
                    let mut src: *mut BYTE = srcdata;
                    let mut dst: *mut BYTE = pbBuffer;

                    y = 0 as INT;
                    while y < (*prc).Height {
                        let mut gray_float: *mut f32 = src as *mut f32;
                        let mut bgr: *mut BYTE = dst;

                        x = 0 as INT;
                        while x < (*prc).Width {
                            let mut gray: BYTE = floorf(
                                to_sRGB_component(*gray_float.offset(x as isize)) * 255.0f32
                                    + 0.51f32,
                            ) as BYTE;
                            *bgr = gray;
                            bgr = bgr.offset(1);
                            *bgr = gray;
                            bgr = bgr.offset(1);
                            *bgr = gray;
                            bgr = bgr.offset(1);
                            x += 1;
                        }
                        src = src.offset(srcstride as isize);
                        dst = dst.offset(cbStride as isize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return hr;
            }
            return S_OK;
        }
        23 => {
            if !prc.is_null() {
                let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;

                srcstride = (4 * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as usize) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                hr = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    srcstride,
                    srcdatasize,
                    srcdata,
                );
                if hr >= 0 {
                    let mut x: INT = 0;
                    let mut y: INT = 0;
                    let mut src: *mut BYTE = srcdata;
                    let mut dst: *mut BYTE = pbBuffer;

                    y = 0 as INT;
                    while y < (*prc).Height {
                        let mut cmyk: *mut BYTE = src;
                        let mut bgr: *mut BYTE = dst;

                        x = 0 as INT;
                        while x < (*prc).Width {
                            let mut c: BYTE = *cmyk.offset(0 as isize);
                            let mut m: BYTE = *cmyk.offset(1 as isize);
                            let mut y_2: BYTE = *cmyk.offset(2 as isize);
                            let mut k: BYTE = *cmyk.offset(3 as isize);

                            *bgr.offset(0 as isize) =
                                ((255 - y_2 as INT)
                                    * (255 - k as INT)
                                    / 255) as BYTE; /* B */
                            *bgr.offset(1 as isize) =
                                ((255 - m as INT)
                                    * (255 - k as INT)
                                    / 255) as BYTE; /* G */
                            *bgr.offset(2 as isize) =
                                ((255 - c as INT)
                                    * (255 - k as INT)
                                    / 255) as BYTE; /* R */
                            cmyk = cmyk.offset(4 as isize);
                            bgr = bgr.offset(3 as isize);
                            x += 1;
                        }
                        src = src.offset(srcstride as isize);
                        dst = dst.offset(cbStride as isize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);
                return hr;
            }
            return S_OK;
        }
        _ => {
            FIXME!("Unimplemented conversion path!\n");
            return WINCODEC_ERR_UNSUPPORTEDOPERATION;
        }
    };
}

unsafe extern "C" fn copypixels_to_24bppRGB(This: *mut FormatConverter, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, source_format: pixelformat) -> HRESULT {
    let mut hr: HRESULT;
    match source_format as ::core::ffi::c_uint {
        // format_24bppBGR | format_24bppRGB
        12 | 13 => {
            if !prc.is_null() {
                hr = IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
                if (hr >= 0) && source_format as ::core::ffi::c_uint == 12 {
                    reverse_bgr8(3 as UINT, pbBuffer as LPBYTE, (*prc).Width as UINT, (*prc).Height as UINT, cbStride as INT);
                }
                return hr;
            }
            return S_OK;
        }
        // format_32bppBGR | format_32bppBGRA | format_32bppPBGRA
        15 | 17 | 19 => {
            if !prc.is_null() {
                let mut res: HRESULT;
                let mut x: INT;
                let mut y: INT;
                let mut srcdata: *mut BYTE;
                let mut srcstride: UINT;
                let mut srcdatasize: UINT;
                let mut srcrow: *const BYTE;
                let mut srcpixel: *const BYTE;
                let mut dstrow: *mut BYTE;
                let mut dstpixel: *mut BYTE;
                let mut tmppixel: [BYTE; 3] = [0; 3];

                srcstride = (4 as INT * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as size_t) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);

                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0 as INT;
                    while y < (*prc).Height {
                        srcpixel = srcrow;
                        dstpixel = dstrow;
                        x = 0 as INT;
                        while x < (*prc).Width {
                            let fresh72 = srcpixel;
                            srcpixel = srcpixel.offset(1);
                            tmppixel[0 as usize] = *fresh72; // blue
                            let fresh73 = srcpixel;
                            srcpixel = srcpixel.offset(1);
                            tmppixel[1 as usize] = *fresh73; // green
                            let fresh74 = srcpixel;
                            srcpixel = srcpixel.offset(1);
                            tmppixel[2 as usize] = *fresh74; // red
                            srcpixel = srcpixel.offset(1); // alpha

                            let fresh75 = dstpixel;
                            dstpixel = dstpixel.offset(1);
                            *fresh75 = tmppixel[2 as usize]; // red
                            let fresh76 = dstpixel;
                            dstpixel = dstpixel.offset(1);
                            *fresh76 = tmppixel[1 as usize]; // green
                            let fresh77 = dstpixel;
                            dstpixel = dstpixel.offset(1);
                            *fresh77 = tmppixel[0 as usize]; // blue
                            x += 1;
                        }
                        srcrow = srcrow.offset(srcstride as isize);
                        dstrow = dstrow.offset(cbStride as isize);
                        y += 1;
                    }
                }

                free(srcdata as *mut ::core::ffi::c_void);

                return res;
            }
            return S_OK;
        }
        _ => {
            FIXME!("Unimplemented conversion path!\n");
            return WINCODEC_ERR_UNSUPPORTEDOPERATION;
        }
    }
}

unsafe extern "C" fn copypixels_to_32bppGrayFloat(
    mut This: *mut FormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
    mut source_format: pixelformat,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    match source_format as ::core::ffi::c_uint {
        15 | 17 | 19 | 14 => {
            if !prc.is_null() {
                hr = IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
                // break
            } else {
                return S_OK;
            }
        }
        _ => {
            hr = copypixels_to_32bppBGRA(This, prc, cbStride, cbBufferSize, pbBuffer, source_format);
        }
    }
    if hr >= 0
        && !prc.is_null()
        && source_format as ::core::ffi::c_uint
            != format_32bppGrayFloat as ::core::ffi::c_uint
    {
        let mut x: INT = 0;
        let mut y: INT = 0;
        let mut p: *mut BYTE = pbBuffer;
        y = 0 as INT;
        while y < (*prc).Height {
            let mut bgr: *mut BYTE = p;
            x = 0 as INT;
            while x < (*prc).Width {
                let mut gray: f32 = ((*bgr.offset(2 as isize) as f32) * 0.2126f32
                    + (*bgr.offset(1 as isize) as f32) * 0.7152f32
                    + (*bgr.offset(0 as isize) as f32) * 0.0722f32)
                    / 255.0f32;
                *(bgr as *mut f32) = gray;
                bgr = bgr.offset(4 as isize);
                x += 1;
            }
            p = p.offset(cbStride as isize);
            y += 1;
        }
    }
    return hr;
}

unsafe extern "C" fn copypixels_to_8bppGray(
    mut This: *mut FormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
    mut source_format: pixelformat,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut srcstride: UINT = 0;
    let mut srcdatasize: UINT = 0;

    if source_format as ::core::ffi::c_uint
        == format_8bppGray as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if !prc.is_null() {
            return IWICBitmapSource_CopyPixels(
                (*This).source,
                prc,
                cbStride,
                cbBufferSize,
                pbBuffer,
            );
        }

        return S_OK;
    }

    if source_format as ::core::ffi::c_uint
        == format_32bppGrayFloat as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        hr = S_OK;

        if !prc.is_null() {
            srcstride = (4 * (*prc).Width) as UINT;
            srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

            srcdata = malloc(srcdatasize as size_t) as *mut BYTE;
            if srcdata.is_null() {
                return E_OUTOFMEMORY;
            }

            hr = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);
            if hr >= 0 {
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut src: *mut BYTE = srcdata;
                let mut dst: *mut BYTE = pbBuffer;

                y = 0 as INT;
                while y < (*prc).Height {
                    let mut srcpixel: *mut ::core::ffi::c_float = src as *mut ::core::ffi::c_float;
                    let mut dstpixel: *mut BYTE = dst;

                    x = 0 as INT;
                    while x < (*prc).Width {
                        let fresh92 = srcpixel;
                        srcpixel = srcpixel.add(1);
                        let fresh93 = dstpixel;
                        dstpixel = dstpixel.add(1);
                        *fresh93 = floorf(
                            to_sRGB_component(*fresh92) * 255.0f32 + 0.51f32,
                        ) as BYTE;
                        x += 1;
                    }

                    src = src.offset(srcstride as isize);
                    dst = dst.offset(cbStride as isize);
                    y += 1;
                }
            }

            free(srcdata as *mut ::core::ffi::c_void);
        }

        return hr;
    }

    if prc.is_null() {
        return copypixels_to_24bppBGR(
            This,
            ::core::ptr::null::<WICRect>(),
            cbStride,
            cbBufferSize,
            pbBuffer,
            source_format,
        );
    }

    srcstride = (3 * (*prc).Width) as UINT;
    srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

    srcdata = malloc(srcdatasize as size_t) as *mut BYTE;
    if srcdata.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = copypixels_to_24bppBGR(This, prc, srcstride, srcdatasize, srcdata, source_format);
    if hr >= 0 {
        let mut x_0: INT = 0;
        let mut y_0: INT = 0;
        let mut src_0: *mut BYTE = srcdata;
        let mut dst_0: *mut BYTE = pbBuffer;

        y_0 = 0 as INT;
        while y_0 < (*prc).Height {
            let mut bgr: *mut BYTE = src_0;

            x_0 = 0 as INT;
            while x_0 < (*prc).Width {
                let mut gray: ::core::ffi::c_float = (*bgr.add(2 as usize)
                    as ::core::ffi::c_int
                    as ::core::ffi::c_float
                    * 0.2126f32
                    + *bgr.add(1 as usize) as ::core::ffi::c_int
                        as ::core::ffi::c_float
                        * 0.7152f32
                    + *bgr.add(0 as usize) as ::core::ffi::c_int
                        as ::core::ffi::c_float
                        * 0.0722f32)
                    / 255.0f32;

                gray = to_sRGB_component(gray) * 255.0f32;
                *dst_0.offset(x_0 as isize) =
                    floorf(gray + 0.51f32) as BYTE;
                bgr = bgr.add(3 as usize);
                x_0 += 1;
            }

            src_0 = src_0.offset(srcstride as isize);
            dst_0 = dst_0.offset(cbStride as isize);
            y_0 += 1;
        }
    }

    free(srcdata as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn rgb_to_palette_index(bgr: *mut BYTE, colors: *mut WICColor, count: UINT) -> UINT {
    let mut best_diff: UINT = 0;
    let mut best_index: UINT = 0;
    let mut i: UINT = 0;
    best_diff = !(0 as ::core::ffi::c_int) as UINT;
    best_index = 0 as UINT;
    i = 0 as UINT;
    while i < count {
        let mut pal_r: BYTE = 0;
        let mut pal_g: BYTE = 0;
        let mut pal_b: BYTE = 0;
        let mut diff_r: UINT = 0;
        let mut diff_g: UINT = 0;
        let mut diff_b: UINT = 0;
        let mut diff: UINT = 0;
        pal_r = (*colors.offset(i as isize) >> 16 as ::core::ffi::c_int) as BYTE;
        pal_g = (*colors.offset(i as isize) >> 8 as ::core::ffi::c_int) as BYTE;
        pal_b = *colors.offset(i as isize) as BYTE;
        diff_r = (*bgr.offset(2 as isize) as ::core::ffi::c_int
            - pal_r as ::core::ffi::c_int) as UINT;
        diff_g = (*bgr.offset(1 as isize) as ::core::ffi::c_int
            - pal_g as ::core::ffi::c_int) as UINT;
        diff_b = (*bgr.offset(0 as isize) as ::core::ffi::c_int
            - pal_b as ::core::ffi::c_int) as UINT;
        diff = diff_r
            .wrapping_mul(diff_r)
            .wrapping_add(diff_g.wrapping_mul(diff_g))
            .wrapping_add(diff_b.wrapping_mul(diff_b));
        if diff == 0 as UINT {
            return i;
        }
        if diff < best_diff {
            best_diff = diff;
            best_index = i;
        }
        i = i.wrapping_add(1);
    }
    return best_index;
}

unsafe extern "C" fn copypixels_to_8bppIndexed(
    mut This: *mut FormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
    mut source_format: pixelformat,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut colors: [WICColor; 256] = [0; 256];
    let mut srcstride: UINT = 0;
    let mut srcdatasize: UINT = 0;
    let mut count: UINT = 0;
    if source_format as ::core::ffi::c_uint
        == format_8bppIndexed as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if !prc.is_null() {
            return IWICBitmapSource_CopyPixels(
                (*This).source,
                prc,
                cbStride,
                cbBufferSize,
                pbBuffer,
            );
        }
        return S_OK;
    }
    if prc.is_null() {
        return copypixels_to_24bppBGR(
            This,
            ::core::ptr::null::<WICRect>(),
            cbStride,
            cbBufferSize,
            pbBuffer,
            source_format,
        );
    }
    if (*This).palette.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }
    hr = IWICPalette_GetColors(
        (*This).palette,
        256 as UINT,
        &raw mut colors as *mut WICColor,
        &raw mut count,
    );
    if hr != S_OK {
        return hr;
    }
    srcstride = (3 as INT * (*prc).Width) as UINT;
    srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);
    srcdata = malloc(srcdatasize as size_t) as *mut BYTE;
    if srcdata.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = copypixels_to_24bppBGR(This, prc, srcstride, srcdatasize, srcdata, source_format);
    if hr >= 0 {
        let mut x: INT = 0;
        let mut y: INT = 0;
        let mut src: *mut BYTE = srcdata;
        let mut dst: *mut BYTE = pbBuffer;
        y = 0 as INT;
        while y < (*prc).Height {
            let mut bgr: *mut BYTE = src;
            x = 0 as INT;
            while x < (*prc).Width {
                *dst.offset(x as isize) =
                    rgb_to_palette_index(bgr as *mut BYTE, &raw mut colors as *mut WICColor, count)
                        as BYTE;
                bgr = bgr.offset(3 as isize);
                x += 1;
            }
            src = src.offset(srcstride as isize);
            dst = dst.offset(cbStride as isize);
            y += 1;
        }
    }
    free(srcdata as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn copypixels_to_16bppBGRA5551(
    mut This: *mut FormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
    mut source_format: pixelformat,
) -> HRESULT {
    match source_format as ::core::ffi::c_uint {
        11 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels((*This).source, prc, cbStride, cbBufferSize, pbBuffer);
            }
            return S_OK;
        }
        17 => {
            if !prc.is_null() {
                let mut res: HRESULT = 0;
                let mut x: INT = 0;
                let mut y: INT = 0;
                let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
                let mut srcstride: UINT = 0;
                let mut srcdatasize: UINT = 0;
                let mut srcrow: *const BYTE = ::core::ptr::null::<BYTE>();
                let mut srcpixel: *const DWORD = ::core::ptr::null::<DWORD>();
                let mut dstrow: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
                let mut srcval: DWORD = 0;
                let mut dstpixel: *mut WORD = ::core::ptr::null_mut::<WORD>();
                let mut a: ::core::ffi::c_int = 0;
                let mut r: ::core::ffi::c_int = 0;
                let mut g: ::core::ffi::c_int = 0;
                let mut b: ::core::ffi::c_int = 0;

                srcstride = (4 as INT * (*prc).Width) as UINT;
                srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);

                srcdata = malloc(srcdatasize as size_t) as *mut BYTE;
                if srcdata.is_null() {
                    return E_OUTOFMEMORY;
                }

                res = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);
                if res >= 0 {
                    srcrow = srcdata;
                    dstrow = pbBuffer;
                    y = 0;
                    while y < (*prc).Height {
                        srcpixel = srcrow as *const DWORD;
                        dstpixel = dstrow as *mut WORD;
                        x = 0;
                        while x < (*prc).Width {
                            srcval = *srcpixel;
                            srcpixel = srcpixel.add(1);
                            a = ((srcval & 0xff000000) >> 24) as ::core::ffi::c_int;
                            r = ((srcval & 0x00ff0000) >> 16) as ::core::ffi::c_int;
                            g = ((srcval & 0x0000ff00) >> 8) as ::core::ffi::c_int;
                            b = (srcval & 0x000000ff) as ::core::ffi::c_int;
                            a = (a >> 7) << 15;
                            r = (r >> 3) << 10;
                            g = (g >> 3) << 5;
                            b = b >> 3;
                            *dstpixel = (a | r | g | b) as WORD;
                            dstpixel = dstpixel.add(1);
                            x += 1;
                        }
                        srcrow = srcrow.add(srcstride as usize);
                        dstrow = dstrow.add(cbStride as usize);
                        y += 1;
                    }
                }
                free(srcdata as *mut ::core::ffi::c_void);
            }
            return S_OK;
        }
        _ => {
            FIXME!("Unimplemented conversion path! %d\n", source_format);
            return WINCODEC_ERR_UNSUPPORTEDOPERATION;
        }
    }
}

unsafe extern "C" fn copypixels_to_64bppRGBA(
    mut This: *mut FormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
    mut source_format: pixelformat,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    match source_format as ::core::ffi::c_uint {
        22 => {
            if !prc.is_null() {
                return IWICBitmapSource_CopyPixels(
                    (*This).source,
                    prc,
                    cbStride,
                    cbBufferSize,
                    pbBuffer,
                );
            }
            return S_OK;
        }
        21 => {
            let mut srcstride: UINT = 0;
            let mut srcdatasize: UINT = 0;
            let mut srcpixel: *const USHORT = ::core::ptr::null::<USHORT>();
            let mut srcrow: *const BYTE = ::core::ptr::null::<BYTE>();
            let mut dstpixel: *mut USHORT = ::core::ptr::null_mut::<USHORT>();
            let mut srcdata: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
            let mut dstrow: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
            let mut x: INT = 0;
            let mut y: INT = 0;
            if prc.is_null() {
                return S_OK;
            }
            srcstride = (6 as INT * (*prc).Width) as UINT;
            srcdatasize = srcstride.wrapping_mul((*prc).Height as UINT);
            srcdata = malloc(srcdatasize as size_t) as *mut BYTE;
            if srcdata.is_null() {
                return E_OUTOFMEMORY;
            }
            hr = IWICBitmapSource_CopyPixels((*This).source, prc, srcstride, srcdatasize, srcdata);
            if hr >= 0 {
                srcrow = srcdata;
                dstrow = pbBuffer;
                y = 0;
                while y < (*prc).Height {
                    srcpixel = srcrow as *mut USHORT;
                    dstpixel = dstrow as *mut USHORT;
                    x = 0;
                    while x < (*prc).Width {
                        let fresh15 = srcpixel;
                        srcpixel = srcpixel.offset(1);
                        let fresh16 = dstpixel;
                        dstpixel = dstpixel.offset(1);
                        *fresh16 = *fresh15;
                        let fresh17 = srcpixel;
                        srcpixel = srcpixel.offset(1);
                        let fresh18 = dstpixel;
                        dstpixel = dstpixel.offset(1);
                        *fresh18 = *fresh17;
                        let fresh19 = srcpixel;
                        srcpixel = srcpixel.offset(1);
                        let fresh20 = dstpixel;
                        dstpixel = dstpixel.offset(1);
                        *fresh20 = *fresh19;
                        let fresh21 = dstpixel;
                        dstpixel = dstpixel.offset(1);
                        *fresh21 = 65535;
                        x += 1;
                    }
                    srcrow = srcrow.offset(srcstride as isize);
                    dstrow = dstrow.offset(cbStride as isize);
                    y += 1;
                }
            }
            free(srcdata as *mut ::core::ffi::c_void);
            return hr;
        }
        _ => {
            FIXME!("Unimplemented conversion path %d.\n", source_format);
            return WINCODEC_ERR_UNSUPPORTEDOPERATION;
        }
    };
}

unsafe extern "C" fn get_formatinfo(format: *const WICPixelFormatGUID) -> *const pixelformatinfo {
    let mut i: UINT = 0 as UINT;
    while !supported_formats[i as usize].guid.is_null() {
        if IsEqualGUID!(supported_formats[i as usize].guid, format) != false {
            return core::ptr::addr_of!(supported_formats[i as usize]) as *const pixelformatinfo;
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::null::<pixelformatinfo>();
}

unsafe extern "system" fn FormatConverter_QueryInterface(iface: *mut IWICFormatConverter, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if ((IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid)) != 0)
        || ((IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid)) != 0)
        || ((IsEqualIID!(core::ptr::addr_of!(IID_IWICFormatConverter), iid)) != 0)
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICFormatConverter_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn FormatConverter_AddRef(mut iface: *mut IWICFormatConverter) -> ULONG {
    let mut This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn FormatConverter_Release(iface: *mut IWICFormatConverter) -> ULONG {
    let This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        if !(*This).source.is_null() {
            IWICBitmapSource_Release((*This).source);
        }
        if !(*This).palette.is_null() {
            IWICPalette_Release((*This).palette);
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn FormatConverter_GetSize(iface: *mut IWICFormatConverter, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT {
    let This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);

    TRACE!("(%p,%p,%p)\n", iface, puiWidth, puiHeight);

    if !(*This).source.is_null() {
        return IWICBitmapSource_GetSize((*This).source, puiWidth, puiHeight);
    } else {
        return WINCODEC_ERR_NOTINITIALIZED;
    };
}

unsafe extern "system" fn FormatConverter_GetPixelFormat(
    iface: *mut IWICFormatConverter,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);

    TRACE!("(%p,%p)\n", iface, pPixelFormat);

    if !(*This).source.is_null() {
        memcpy(
            pPixelFormat as *mut core::ffi::c_void,
            (*(*This).dst_format).guid as *const core::ffi::c_void,
            core::mem::size_of::<GUID>() as usize,
        );
    } else {
        return WINCODEC_ERR_NOTINITIALIZED;
    }

    return S_OK;
}

unsafe extern "system" fn FormatConverter_GetResolution(
    iface: *mut IWICFormatConverter,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    let mut This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    TRACE!("(%p,%p,%p)\n", iface, pDpiX, pDpiY);
    if !(*This).source.is_null() {
        return IWICBitmapSource_GetResolution((*This).source, pDpiX, pDpiY);
    } else {
        return WINCODEC_ERR_NOTINITIALIZED;
    };
}

unsafe extern "system" fn FormatConverter_CopyPalette(
    mut iface: *mut IWICFormatConverter,
    mut palette: *mut IWICPalette,
) -> HRESULT {
    let mut This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    WINE_TRACE!("(%p,%p)\n", iface, palette);
    if palette.is_null() {
        return E_INVALIDARG;
    }
    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }
    if (*This).palette.is_null() {
        if (*(*This).dst_format).is_indexed_format != 0 {
            return WINCODEC_ERR_WRONGSTATE;
        }
        return IWICBitmapSource_CopyPalette((*This).source, palette);
    }
    return IWICPalette_InitializeFromPalette(palette, (*This).palette);
}

unsafe extern "system" fn FormatConverter_CopyPixels(
    mut iface: *mut IWICFormatConverter,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
) -> HRESULT {
    let mut This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    let mut rc: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);
    if !(*This).source.is_null() {
        if prc.is_null() {
            let mut width: UINT = 0;
            let mut height: UINT = 0;
            hr = IWICBitmapSource_GetSize((*This).source, &raw mut width, &raw mut height);
            if hr < 0 as HRESULT {
                return hr;
            }
            rc.X = 0 as INT;
            rc.Y = 0 as INT;
            rc.Width = width as INT;
            rc.Height = height as INT;
            prc = &raw mut rc;
        }
        return (*(*This).dst_format)
            .copy_function
            .unwrap_unchecked()(
            This as *mut FormatConverter,
            prc,
            cbStride,
            cbBufferSize,
            pbBuffer,
            (*(*This).src_format).format,
        );
    } else {
        return WINCODEC_ERR_WRONGSTATE;
    };
}

unsafe extern "system" fn FormatConverter_Initialize(
    iface: *mut IWICFormatConverter,
    source: *mut IWICBitmapSource,
    dstFormat: REFWICPixelFormatGUID,
    dither: WICBitmapDitherType,
    mut palette: *mut IWICPalette,
    alpha_threshold: f64,
    palette_type: WICBitmapPaletteType,
) -> HRESULT {
    let This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    let mut srcinfo: *const pixelformatinfo = core::ptr::null::<pixelformatinfo>();
    let mut dstinfo: *const pixelformatinfo;
    let mut srcFormat: GUID = core::mem::zeroed::<GUID>();
    let mut res: HRESULT = 0;

    WINE_TRACE!("(%p,%p,%s,%u,%p,%0.3f,%u)\n", iface, source, debugstr_guid(dstFormat as *const _GUID), dither as ::core::ffi::c_uint, palette, alpha_threshold, palette_type as ::core::ffi::c_uint);

    dstinfo = get_formatinfo(dstFormat as *const WICPixelFormatGUID);
    if dstinfo.is_null() {
        WINE_FIXME!("Unsupported destination format %s\n", debugstr_guid(dstFormat as *const _GUID));
        return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
    }

    if palette.is_null() {
        let mut bpp: UINT = 0;
        res = get_pixelformat_bpp(dstFormat as *const GUID, core::ptr::addr_of_mut!(bpp));
        if res != S_OK {
            return res;
        }

        res = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));
        if res != S_OK {
            return res;
        }

        match palette_type as ::core::ffi::c_uint {
            // WICBitmapPaletteTypeCustom
            0 => {
                IWICPalette_Release(palette);
                palette = core::ptr::null_mut::<IWICPalette>();

                /* Indexed types require a palette */
                if (*dstinfo).is_indexed_format != 0 {
                    return E_INVALIDARG;
                }
            }
            // WICBitmapPaletteTypeMedianCut
            1 => {
                if (*dstinfo).is_indexed_format != 0 {
                    res = IWICPalette_InitializeFromBitmap(
                        palette,
                        source,
                        (1 << bpp) as UINT,
                        (FALSE) as BOOL,
                    );
                }
            }
            _ => {
                if (*dstinfo).is_indexed_format != 0 {
                    res = IWICPalette_InitializePredefined(palette, palette_type, (FALSE) as BOOL);
                }
            }
        }

        if res != S_OK {
            IWICPalette_Release(palette);
            return res;
        }
    } else {
        IWICPalette_AddRef(palette);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if !(*This).source.is_null() {
            res = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        res = IWICBitmapSource_GetPixelFormat(source, core::ptr::addr_of_mut!(srcFormat));
        if res < 0 {
            break 'end;
        }

        srcinfo = get_formatinfo(core::ptr::addr_of_mut!(srcFormat));
        if srcinfo.is_null() {
            res = WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
            WINE_FIXME!("Unsupported source format %s\n", debugstr_guid(core::ptr::addr_of_mut!(srcFormat) as *const _GUID));
            break 'end;
        }

        if (*dstinfo).copy_function.is_some() {
            IWICBitmapSource_AddRef(source);
            (*This).src_format = srcinfo;
            (*This).dst_format = dstinfo;
            (*This).dither = dither;
            (*This).alpha_threshold = alpha_threshold;
            (*This).palette = palette;
            (*This).source = source;
        } else {
            WINE_FIXME!("Unsupported conversion %s -> %s\n", debugstr_guid(core::ptr::addr_of_mut!(srcFormat) as *const _GUID), debugstr_guid(dstFormat as *const _GUID));
            res = WINCODEC_ERR_UNSUPPORTEDOPERATION;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if res != S_OK && !palette.is_null() {
        IWICPalette_Release(palette);
    }

    return res;
}

unsafe extern "system" fn FormatConverter_CanConvert(
    iface: *mut IWICFormatConverter,
    srcPixelFormat: REFWICPixelFormatGUID,
    dstPixelFormat: REFWICPixelFormatGUID,
    pfCanConvert: *mut BOOL,
) -> HRESULT {
    let This: *mut FormatConverter = impl_from_IWICFormatConverter(iface);
    let mut srcinfo: *const pixelformatinfo;
    let mut dstinfo: *const pixelformatinfo;

    srcinfo = get_formatinfo(srcPixelFormat as *const WICPixelFormatGUID);
    if srcinfo.is_null() {
        return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
    }

    dstinfo = get_formatinfo(dstPixelFormat as *const WICPixelFormatGUID);
    if dstinfo.is_null() {
        return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
    }

    if (*dstinfo).copy_function.is_some()
        && (*dstinfo).copy_function.unwrap_unchecked()(
            This as *mut FormatConverter,
            ::core::ptr::null::<WICRect>(),
            0 as UINT,
            0 as UINT,
            ::core::ptr::null_mut::<BYTE>(),
            (*dstinfo).format,
        ) >= 0
    {
        *pfCanConvert = (TRUE as i32);
    } else {
        *pfCanConvert = (FALSE as i32);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn FormatConverter_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut FormatConverter = core::ptr::null_mut();
    let mut ret: HRESULT;

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<FormatConverter>()) as *mut FormatConverter;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICFormatConverter_iface.lpVtbl = core::ptr::addr_of!(FormatConverter_Vtbl);
    (*This).ref_ = 1;
    (*This).source = core::ptr::null_mut();
    (*This).palette = core::ptr::null_mut();
    {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    }
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    {
        InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*This).lock), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": FormatConverter.lock\0").as_ptr() as DWORD_PTR;

    ret = IWICFormatConverter_QueryInterface(core::ptr::addr_of_mut!((*This).IWICFormatConverter_iface), iid, ppv);
    IWICFormatConverter_Release(core::ptr::addr_of_mut!((*This).IWICFormatConverter_iface));

    return ret;
}

// COM vtable tables — generated from converter.c by vtbl_gen.py
/// converter.c:1940 `static const IWICFormatConverterVtbl FormatConverter_Vtbl`  (slot order: rust:types_amd64.rs)
pub static FormatConverter_Vtbl: IWICFormatConverterVtbl = IWICFormatConverterVtbl {
    QueryInterface: Some(FormatConverter_QueryInterface),
    AddRef: Some(FormatConverter_AddRef),
    Release: Some(FormatConverter_Release),
    GetSize: Some(FormatConverter_GetSize),
    GetPixelFormat: Some(FormatConverter_GetPixelFormat),
    GetResolution: Some(FormatConverter_GetResolution),
    CopyPalette: Some(FormatConverter_CopyPalette),
    CopyPixels: Some(FormatConverter_CopyPixels),
    Initialize: Some(FormatConverter_Initialize),
    CanConvert: Some(FormatConverter_CanConvert),
};
