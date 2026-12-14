use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static PNG_LIBPNG_VER_STRING: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"1.6.58\0") };

static mut png_decoder_vtable: decoder_funcs = unsafe {
    decoder_funcs {
        initialize: Some(
            png_decoder_initialize
                as unsafe extern "C" fn(*mut decoder, *mut IStream, *mut decoder_stat) -> HRESULT,
        ),
        get_frame_info: Some(
            png_decoder_get_frame_info
                as unsafe extern "C" fn(*mut decoder, UINT, *mut decoder_frame) -> HRESULT,
        ),
        copy_pixels: Some(
            png_decoder_copy_pixels
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    *const WICRect,
                    UINT,
                    UINT,
                    *mut BYTE,
                ) -> HRESULT,
        ),
        get_metadata_blocks: Some(
            png_decoder_get_metadata_blocks
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    *mut UINT,
                    *mut *mut decoder_block,
                ) -> HRESULT,
        ),
        get_color_context: Some(
            png_decoder_get_color_context
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    UINT,
                    *mut *mut BYTE,
                    *mut DWORD,
                ) -> HRESULT,
        ),
        destroy: Some(png_decoder_destroy as unsafe extern "C" fn(*mut decoder) -> ()),
    }
};

static mut formats: [png_pixelformat; 15] = unsafe {
    [
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat32bppBGRA,
            bpp: 32 as UINT,
            bit_depth: 8 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_RGB_ALPHA as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 1 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat24bppBGR,
            bpp: 24 as UINT,
            bit_depth: 8 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_RGB as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 1 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormatBlackWhite,
            bpp: 1 as UINT,
            bit_depth: 1 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_GRAY as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat2bppGray,
            bpp: 2 as UINT,
            bit_depth: 2 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_GRAY as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat4bppGray,
            bpp: 4 as UINT,
            bit_depth: 4 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_GRAY as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat8bppGray,
            bpp: 8 as UINT,
            bit_depth: 8 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_GRAY as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat16bppGray,
            bpp: 16 as UINT,
            bit_depth: 16 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_GRAY as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat32bppBGR,
            bpp: 32 as UINT,
            bit_depth: 8 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_RGB as i32),
            remove_filler: 1 as BOOL,
            swap_rgb: 1 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat48bppRGB,
            bpp: 48 as UINT,
            bit_depth: 16 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_RGB as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat64bppRGBA,
            bpp: 64 as UINT,
            bit_depth: 16 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_RGB_ALPHA as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat1bppIndexed,
            bpp: 1 as UINT,
            bit_depth: 1 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_PALETTE as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat2bppIndexed,
            bpp: 2 as UINT,
            bit_depth: 2 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_PALETTE as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat4bppIndexed,
            bpp: 4 as UINT,
            bit_depth: 4 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_PALETTE as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: &raw const GUID_WICPixelFormat8bppIndexed,
            bpp: 8 as UINT,
            bit_depth: 8 as ::core::ffi::c_int,
            color_type: (PNG_COLOR_TYPE_PALETTE as i32),
            remove_filler: 0 as BOOL,
            swap_rgb: 0 as BOOL,
        },
        png_pixelformat {
            guid: ::core::ptr::null::<WICPixelFormatGUID>(),
            bpp: 0,
            bit_depth: 0,
            color_type: 0,
            remove_filler: 0,
            swap_rgb: 0,
        },
    ]
};

static mut png_encoder_vtable: encoder_funcs = unsafe {
    encoder_funcs {
        initialize: Some(
            png_encoder_initialize as unsafe extern "C" fn(*mut encoder, *mut IStream) -> HRESULT,
        ),
        get_supported_format: Some(
            png_encoder_get_supported_format
                as unsafe extern "C" fn(*mut encoder, *mut GUID, *mut DWORD, *mut BOOL) -> HRESULT,
        ),
        create_frame: Some(
            png_encoder_create_frame
                as unsafe extern "C" fn(*mut encoder, *const encoder_frame) -> HRESULT,
        ),
        write_lines: Some(
            png_encoder_write_lines
                as unsafe extern "C" fn(*mut encoder, *mut BYTE, DWORD, DWORD) -> HRESULT,
        ),
        commit_frame: Some(
            png_encoder_commit_frame as unsafe extern "C" fn(*mut encoder) -> HRESULT,
        ),
        commit_file: Some(png_encoder_commit_file as unsafe extern "C" fn(*mut encoder) -> HRESULT),
        destroy: Some(png_encoder_destroy as unsafe extern "C" fn(*mut encoder) -> ()),
    }
};


#[repr(C)]
pub struct png_decoder {
    pub decoder: decoder,
    pub stream: *mut IStream,
    pub decoder_frame: decoder_frame,
    pub stride: UINT,
    pub image_bits: *mut BYTE,
    pub color_profile: *mut BYTE,
    pub color_profile_len: DWORD,
}

#[repr(C)]
pub struct png_pixelformat {
    pub guid: *const WICPixelFormatGUID,
    pub bpp: UINT,
    pub bit_depth: i32,
    pub color_type: i32,
    pub remove_filler: BOOL,
    pub swap_rgb: BOOL,
}

#[repr(C)]
pub struct png_encoder {
    pub encoder: encoder,
    pub stream: *mut IStream,
    pub png_ptr: png_structp,
    pub info_ptr: png_infop,
    pub encoder_frame: encoder_frame,
    pub format: *const png_pixelformat,
    pub data: *mut BYTE,
    pub stride: UINT,
    pub passes: UINT,
    pub lines_written: UINT,
}
unsafe extern "C" fn impl_from_decoder(iface: *mut decoder) -> *mut png_decoder {
    return (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(png_decoder, decoder) as ULONG_PTR)
        as *mut png_decoder;
}

unsafe extern "C" fn user_read_data(mut png_ptr: png_structp, mut data: png_bytep, mut length: png_size_t) {
    // The prelude's png_get_io_ptr/png_error externs take `*mut c_void`, while libpng.h declares
    // png_const_structrp. ABI-identical; the const->mut cast only satisfies the generated prototype.
    let mut stream: *mut IStream = png_get_io_ptr(png_ptr as *mut c_void) as *mut IStream;
    let mut hr: HRESULT = 0;
    let mut bytesread: ULONG = 0;
    hr = stream_read(
        stream,
        data as *mut ::core::ffi::c_void,
        length as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if (hr < 0) || bytesread as png_size_t != length {
        png_error(
            png_ptr as *mut c_void,
            b"failed reading data\0".as_ptr() as png_const_charp,
        );
    }
}

#[repr(C)]
struct png_decoder_initialize_ctx {
    This: *mut png_decoder,
    stream: *mut IStream,
    st: *mut decoder_stat,
    png_ptr: png_structp,
    info_ptr: png_infop,
    hr: *mut HRESULT,
    row_pointers: *mut *mut png_bytep,
}

unsafe extern "C" fn png_decoder_initialize_guarded(ctx: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const png_decoder_initialize_ctx);
    let This: *mut png_decoder = c.This;
    let stream: *mut IStream = c.stream;
    let st: *mut decoder_stat = c.st;
    let png_ptr: png_structp = c.png_ptr;
    let info_ptr: png_infop = c.info_ptr;
    let mut color_type: i32 = 0;
    let mut bit_depth: i32 = 0;
    let mut trans: png_bytep = core::ptr::null_mut();
    let mut num_trans: i32 = 0;
    let mut transparency: png_uint_32 = 0;
    let mut trans_values: png_color_16p = core::ptr::null_mut();
    let mut ret: png_uint_32 = 0;
    let mut xres: png_uint_32 = 0;
    let mut yres: png_uint_32 = 0;
    let mut unit_type: i32 = 0;
    let mut png_palette: png_colorp = core::ptr::null_mut();
    let mut num_palette: i32 = 0;
    let mut i: i32 = 0;
    let mut image_size: UINT = 0;
    let mut cp_name: png_charp = core::ptr::null_mut();
    let mut cp_profile: png_bytep = core::ptr::null_mut();
    let mut cp_len: png_uint_32 = 0;
    let mut cp_compression: i32 = 0;
        png_set_crc_action(png_ptr, (PNG_CRC_QUIET_USE as i32), (PNG_CRC_QUIET_USE as i32));
        png_set_chunk_malloc_max(png_ptr, 0);

        /* seek to the start of the stream */
        (*c.hr) = stream_seek(
            stream,
            0,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
        if (*c.hr) < 0 {
            return (*c.hr);
        }

        /* set up custom i/o handling */
        png_set_read_fn((png_ptr).cast(), (stream).cast(), Some(user_read_data));

        /* read the header */
        png_read_info((png_ptr).cast(), (info_ptr).cast());

        /* choose a pixel format */
        color_type = png_get_color_type((png_ptr).cast(), (info_ptr).cast()) as i32;
        bit_depth = png_get_bit_depth(png_ptr, info_ptr) as i32;

        /* PNGs with bit-depth greater than 8 are network byte order. Windows does not expect this. */
        if bit_depth > 8 {
            png_set_swap(png_ptr);
        }

        /* check for color-keyed alpha */
        transparency = png_get_tRNS(
            png_ptr,
            info_ptr,
            core::ptr::addr_of_mut!(trans),
            core::ptr::addr_of_mut!(num_trans),
            core::ptr::addr_of_mut!(trans_values),
        );
        if transparency == 0 {
            num_trans = 0 as i32;
        }

        if transparency != 0
            && (color_type == (PNG_COLOR_TYPE_RGB as i32)
                || (color_type == (PNG_COLOR_TYPE_GRAY as i32) && bit_depth == 16))
        {
            /* expand to RGBA */
            if color_type == (PNG_COLOR_TYPE_GRAY as i32) {
                png_set_gray_to_rgb((png_ptr).cast());
            }
            png_set_tRNS_to_alpha(png_ptr);
            color_type = PNG_COLOR_TYPE_RGB_ALPHA as i32;
        }

        /* switch (color_type) with fall-through, lowered to a state variable */
        let mut sw: u8 = if color_type == (PNG_COLOR_TYPE_GRAY_ALPHA as i32) {
            0
        } else if color_type == (PNG_COLOR_TYPE_RGB_ALPHA as i32) {
            1
        } else if color_type == (PNG_COLOR_TYPE_GRAY as i32) {
            2
        } else if color_type == (PNG_COLOR_TYPE_PALETTE as i32) {
            3
        } else if color_type == (PNG_COLOR_TYPE_RGB as i32) {
            4
        } else {
            5
        };
        'sw: {
            if sw == 0 {
                /* WIC does not support grayscale alpha formats so use RGBA */
                png_set_gray_to_rgb((png_ptr).cast());
                sw = 1;
            }
            if sw == 1 {
                (*This).decoder_frame.bpp = (bit_depth * 4) as UINT;
                if bit_depth == 8 {
                    png_set_bgr(png_ptr);
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat32bppBGRA as CLSID;
                } else if bit_depth == 16 {
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat64bppRGBA as CLSID;
                } else {
                    ERR!("invalid RGBA bit depth: %i\n", bit_depth);
                    (*c.hr) = E_FAIL;
                    return (*c.hr);
                }
                break 'sw;
            }
            if sw == 2 {
                (*This).decoder_frame.bpp = bit_depth as UINT;
                if transparency == 0 {
                    if bit_depth == 1 {
                        (*This).decoder_frame.pixel_format = GUID_WICPixelFormatBlackWhite as CLSID;
                    } else if bit_depth == 2 {
                        (*This).decoder_frame.pixel_format = GUID_WICPixelFormat2bppGray as CLSID;
                    } else if bit_depth == 4 {
                        (*This).decoder_frame.pixel_format = GUID_WICPixelFormat4bppGray as CLSID;
                    } else if bit_depth == 8 {
                        (*This).decoder_frame.pixel_format = GUID_WICPixelFormat8bppGray as CLSID;
                    } else if bit_depth == 16 {
                        (*This).decoder_frame.pixel_format = GUID_WICPixelFormat16bppGray as CLSID;
                    } else {
                        ERR!("invalid grayscale bit depth: %i\n", bit_depth);
                        (*c.hr) = E_FAIL;
                        return (*c.hr);
                    }
                    break 'sw;
                }
                /* else fall through */
                sw = 3;
            }
            if sw == 3 {
                (*This).decoder_frame.bpp = bit_depth as UINT;
                if bit_depth == 1 {
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat1bppIndexed as CLSID;
                } else if bit_depth == 2 {
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat2bppIndexed as CLSID;
                } else if bit_depth == 4 {
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat4bppIndexed as CLSID;
                } else if bit_depth == 8 {
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat8bppIndexed as CLSID;
                } else {
                    ERR!("invalid indexed color bit depth: %i\n", bit_depth);
                    (*c.hr) = E_FAIL;
                    return (*c.hr);
                }
                break 'sw;
            }
            if sw == 4 {
                (*This).decoder_frame.bpp = (bit_depth * 3) as UINT;
                if bit_depth == 8 {
                    png_set_bgr(png_ptr);
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat24bppBGR as CLSID;
                } else if bit_depth == 16 {
                    (*This).decoder_frame.pixel_format = GUID_WICPixelFormat48bppRGB as CLSID;
                } else {
                    ERR!("invalid RGB color bit depth: %i\n", bit_depth);
                    (*c.hr) = E_FAIL;
                    return (*c.hr);
                }
                break 'sw;
            }
            /* default */
            ERR!("invalid color type %i\n", color_type);
            (*c.hr) = E_FAIL;
            return (*c.hr);
        }

        (*This).decoder_frame.width = png_get_image_width(png_ptr, info_ptr) as UINT;
        (*This).decoder_frame.height = png_get_image_height(png_ptr, info_ptr) as UINT;

        ret = png_get_pHYs(
            png_ptr,
            info_ptr,
            core::ptr::addr_of_mut!(xres),
            core::ptr::addr_of_mut!(yres),
            core::ptr::addr_of_mut!(unit_type),
        );

        if ret != 0 && unit_type == (PNG_RESOLUTION_METER as i32) {
            (*This).decoder_frame.dpix = ((xres as f64) * 0.0254) as DOUBLE;
            (*This).decoder_frame.dpiy = ((yres as f64) * 0.0254) as DOUBLE;
        } else {
            WARN!("no pHYs block present\n");
            (*This).decoder_frame.dpiy = 96.0 as DOUBLE;
            (*This).decoder_frame.dpix = (*This).decoder_frame.dpiy;
        }

        ret = png_get_iCCP(
            png_ptr,
            info_ptr,
            core::ptr::addr_of_mut!(cp_name),
            core::ptr::addr_of_mut!(cp_compression),
            core::ptr::addr_of_mut!(cp_profile),
            core::ptr::addr_of_mut!(cp_len),
        );
        if ret != 0 {
            (*This).decoder_frame.num_color_contexts = 1 as DWORD;
            (*This).color_profile_len = cp_len as DWORD;
            (*This).color_profile = malloc(cp_len as size_t) as *mut BYTE;
            if (*This).color_profile.is_null() {
                (*c.hr) = E_OUTOFMEMORY;
                return (*c.hr);
            }
            memcpy(
                (*This).color_profile as *mut core::ffi::c_void,
                cp_profile as *const core::ffi::c_void,
                cp_len as size_t,
            );
        } else {
            (*This).decoder_frame.num_color_contexts = 0 as DWORD;
        }

        if color_type == (PNG_COLOR_TYPE_PALETTE as i32) {
            ret = png_get_PLTE(
                png_ptr,
                info_ptr,
                core::ptr::addr_of_mut!(png_palette),
                core::ptr::addr_of_mut!(num_palette),
            );
            if ret == 0 {
                ERR!("paletted image with no PLTE chunk\n");
                (*c.hr) = E_FAIL;
                return (*c.hr);
            }

            if num_palette > 256 {
                ERR!("palette has %i colors?!\n", num_palette);
                (*c.hr) = E_FAIL;
                return (*c.hr);
            }

            (*This).decoder_frame.num_colors = num_palette as DWORD;
            i = 0 as i32;
            while i < num_palette {
                let alpha: BYTE = (if i < num_trans {
                    *trans.offset(i as isize) as i32
                } else {
                    0xff as i32
                }) as BYTE;
                (*This).decoder_frame.palette[i as usize] = (((alpha as i32) << 24)
                    | ((*png_palette.offset(i as isize)).red as i32) << 16
                    | ((*png_palette.offset(i as isize)).green as i32) << 8
                    | ((*png_palette.offset(i as isize)).blue as i32))
                    as WICColor;
                i += 1;
            }
        } else if color_type == (PNG_COLOR_TYPE_GRAY as i32)
            && transparency != 0
            && bit_depth <= 8
        {
            num_palette = (1 << bit_depth) as i32;

            (*This).decoder_frame.num_colors = num_palette as DWORD;
            i = 0 as i32;
            while i < num_palette {
                let alpha: BYTE = (if i
                    == ((*trans_values.offset(0 as isize)).gray as i32)
                {
                    0 as i32
                } else {
                    0xff as i32
                }) as BYTE;
                let val: BYTE = (i * 255 / (num_palette - 1))
                    as BYTE;
                (*This).decoder_frame.palette[i as usize] = (((alpha as i32) << 24)
                    | ((val as i32) << 16)
                    | ((val as i32) << 8)
                    | (val as i32))
                    as WICColor;
                i += 1;
            }
        } else {
            (*This).decoder_frame.num_colors = 0 as DWORD;
        }

        (*This).stride = (*This)
            .decoder_frame
            .width
            .wrapping_mul((*This).decoder_frame.bpp)
            .wrapping_add(7 as UINT)
            .wrapping_div(8 as UINT);
        image_size = (*This).stride.wrapping_mul((*This).decoder_frame.height);

        (*This).image_bits = malloc(image_size as size_t) as *mut BYTE;
        if (*This).image_bits.is_null() {
            (*c.hr) = E_OUTOFMEMORY;
            return (*c.hr);
        }

        (*c.row_pointers) = malloc(
            (core::mem::size_of::<png_bytep>() as size_t)
                .wrapping_mul((*This).decoder_frame.height as size_t),
        ) as *mut png_bytep;
        if (*c.row_pointers).is_null() {
            (*c.hr) = E_OUTOFMEMORY;
            return (*c.hr);
        }

        i = 0 as i32;
        while (i as UINT) < (*This).decoder_frame.height {
            *(*c.row_pointers).offset(i as isize) =
                (*This).image_bits.offset((i as UINT).wrapping_mul((*This).stride) as isize)
                    as png_bytep;
            i += 1;
        }

        png_read_image((png_ptr).cast(), (*c.row_pointers));

        free((*c.row_pointers) as *mut core::ffi::c_void);
        (*c.row_pointers) = core::ptr::null_mut();

        /* png_read_end intentionally not called to not seek to the end of the file */

        (*st).flags = (WICBitmapDecoderCapabilityCanDecodeAllImages as i32
            | WICBitmapDecoderCapabilityCanDecodeSomeImages as i32
            | WICBitmapDecoderCapabilityCanEnumerateMetadata as i32) as DWORD;
        (*st).frame_count = 1 as UINT;

        (*This).stream = stream;

        (*c.hr) = S_OK;
    (*c.hr)
}

// libpng.c:65-342. Guarded region: libpng.c:102 `if (setjmp(png_jmpbuf(png_ptr)))` through libpng.c:331
// (`hr = S_OK;`, the last statement before `end:`). `goto end` inside the guard becomes `return hr` from
// the callback, and normal completion falls out of it, so the outer function runs the `end:` cleanup
// (libpng.c:332-342) in both cases. The longjmp error path sets WINCODEC_ERR_UNKNOWNIMAGEFORMAT and
// goes to `end:` (libpng.c:103-106). row_pointers and hr are reached through pointers because the cleanup reads them.
unsafe extern "C" fn png_decoder_initialize(
    iface: *mut decoder,
    stream: *mut IStream,
    st: *mut decoder_stat,
) -> HRESULT {
    let This: *mut png_decoder = impl_from_decoder(iface);
    let mut png_ptr: png_structp = core::ptr::null_mut();
    let mut info_ptr: png_infop = core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;
    let mut row_pointers: *mut png_bytep = core::ptr::null_mut();

    png_ptr = png_create_read_struct(
        (PNG_LIBPNG_VER_STRING).as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if png_ptr.is_null() {
        return E_FAIL;
    }

    info_ptr = png_create_info_struct((png_ptr).cast());
    if info_ptr.is_null() {
        png_destroy_read_struct(
            core::ptr::addr_of_mut!(png_ptr),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        return E_FAIL;
    }

    let mut ctx = png_decoder_initialize_ctx {
        This,
        stream,
        st,
        png_ptr,
        info_ptr,
        hr: &raw mut hr,
        row_pointers: &raw mut row_pointers,
    };
    if wincodecs_png_guard(png_ptr, png_decoder_initialize_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        hr = WINCODEC_ERR_UNKNOWNIMAGEFORMAT;
    }
    /* end: */
    png_destroy_read_struct(
        core::ptr::addr_of_mut!(png_ptr),
        core::ptr::addr_of_mut!(info_ptr),
        core::ptr::null_mut(),
    );
    free(row_pointers as *mut core::ffi::c_void);
    if hr < 0 {
        free((*This).image_bits as *mut core::ffi::c_void);
        (*This).image_bits = core::ptr::null_mut();
        free((*This).color_profile as *mut core::ffi::c_void);
        (*This).color_profile = core::ptr::null_mut();
    }
    return hr;
}

unsafe extern "C" fn png_decoder_get_frame_info(iface: *mut decoder, frame: UINT, info: *mut decoder_frame) -> HRESULT {
    let mut This: *mut png_decoder = impl_from_decoder(iface);
    *info = (*This).decoder_frame;
    return S_OK;
}

unsafe extern "C" fn png_decoder_copy_pixels(
    iface: *mut decoder,
    frame: UINT,
    prc: *const WICRect,
    stride: UINT,
    buffersize: UINT,
    buffer: *mut BYTE,
) -> HRESULT {
    let mut This: *mut png_decoder = impl_from_decoder(iface);

    return copy_pixels(
        (*This).decoder_frame.bpp,
        (*This).image_bits,
        (*This).decoder_frame.width,
        (*This).decoder_frame.height,
        (*This).stride as INT,
        prc,
        stride,
        buffersize,
        buffer,
    );
}

unsafe extern "C" fn png_decoder_get_metadata_blocks(
    mut iface: *mut decoder,
    mut frame: UINT,
    mut count: *mut UINT,
    mut blocks: *mut *mut decoder_block,
) -> HRESULT {
    let mut This: *mut png_decoder = impl_from_decoder(iface);
    let mut hr: HRESULT = 0;
    let mut result: *mut decoder_block = ::core::ptr::null_mut::<decoder_block>();
    let mut seek: ULONGLONG = 0;
    let mut chunk_type: [BYTE; 4 as usize] = [0; 4 as usize];
    let mut chunk_size: ULONG = 0;
    let mut chunk_start: ULONGLONG = 0;
    let mut metadata_blocks_size: ULONG = 0 as ULONG;
    seek = 8 as ULONGLONG;
    *count = 0 as UINT;
    // C tests `memcmp(chunk_type, "IEND", 4)` for truth. These compared against 4 (the
    // length), so the walk never stopped at IEND, read past the stream, and GetFrame failed
    // E_FAIL on every PNG with metadata (metadata winetest crashed on the NULL frame).
    'end: {
        loop {
            hr = stream_seek(
                (*This).stream,
                seek as LONGLONG,
                STREAM_SEEK_SET as DWORD,
                &raw mut chunk_start,
            );
            if hr < 0 as HRESULT {
                break 'end;
            }
            hr = read_png_chunk(
                (*This).stream,
                &raw mut chunk_type as *mut BYTE,
                ::core::ptr::null_mut::<*mut BYTE>(),
                &raw mut chunk_size,
            );
            if hr < 0 as HRESULT {
                break 'end;
            }
            if chunk_type[0 as usize] as ::core::ffi::c_int >= 'a' as i32
                && chunk_type[0 as usize] as ::core::ffi::c_int <= 'z' as i32
                && memcmp(
                    &raw mut chunk_type as *mut BYTE as *const ::core::ffi::c_void,
                    b"tRNS\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                    4 as size_t,
                ) != 0 as ::core::ffi::c_int
                && memcmp(
                    &raw mut chunk_type as *mut BYTE as *const ::core::ffi::c_void,
                    b"pHYs\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                    4 as size_t,
                ) != 0 as ::core::ffi::c_int
            {
                if *count as ULONG == metadata_blocks_size {
                    let mut new_metadata_blocks: *mut decoder_block =
                        ::core::ptr::null_mut::<decoder_block>();
                    let mut new_metadata_blocks_size: ULONG = 0;
                    new_metadata_blocks_size = (4 as ULONG)
                        .wrapping_add(metadata_blocks_size.wrapping_mul(2 as ULONG));
                    new_metadata_blocks = malloc(
                        (new_metadata_blocks_size as size_t)
                            .wrapping_mul(::core::mem::size_of::<decoder_block>() as size_t),
                    ) as *mut decoder_block;
                    if new_metadata_blocks.is_null() {
                        hr = E_OUTOFMEMORY as HRESULT;
                        break 'end;
                    } else {
                        memcpy(
                            new_metadata_blocks as *mut ::core::ffi::c_void,
                            result as *const ::core::ffi::c_void,
                            (*count as size_t)
                                .wrapping_mul(::core::mem::size_of::<decoder_block>() as size_t),
                        );
                        free(result as *mut ::core::ffi::c_void);
                        result = new_metadata_blocks;
                        metadata_blocks_size = new_metadata_blocks_size;
                    }
                }
                (*result.offset(*count as isize)).offset = chunk_start;
                (*result.offset(*count as isize)).length =
                    chunk_size.wrapping_add(12 as ULONG) as ULONGLONG;
                (*result.offset(*count as isize)).options =
                    WICMetadataCreationAllowUnknown as ::core::ffi::c_int as DWORD;
                *count = (*count).wrapping_add(1);
            }
            seek = chunk_start
                .wrapping_add(chunk_size as ULONGLONG)
                .wrapping_add(12 as ULONGLONG);
            if !(memcmp(
                &raw mut chunk_type as *mut BYTE as *const ::core::ffi::c_void,
                b"IEND\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) != 0 as ::core::ffi::c_int)
            {
                break;
            }
        }
    }
    if hr >= 0 as HRESULT {
        *blocks = result;
    } else {
        *count = 0 as UINT;
        *blocks = ::core::ptr::null_mut::<decoder_block>();
        free(result as *mut ::core::ffi::c_void);
    }
    return hr;
}

unsafe extern "C" fn png_decoder_get_color_context(iface: *mut decoder, frame: UINT, num: UINT, data: *mut *mut BYTE, datasize: *mut DWORD) -> HRESULT {
    let This: *mut png_decoder = impl_from_decoder(iface);

    *data = malloc((*This).color_profile_len as usize) as *mut BYTE;
    *datasize = (*This).color_profile_len;

    if (*data).is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy(*data as *mut core::ffi::c_void, (*This).color_profile as *const core::ffi::c_void, (*This).color_profile_len as usize);

    return S_OK;
}

unsafe extern "C" fn png_decoder_destroy(iface: *mut decoder) {
    let This: *mut png_decoder = impl_from_decoder(iface);

    free((*This).image_bits as *mut ::core::ffi::c_void);
    free((*This).color_profile as *mut ::core::ffi::c_void);
    free(This as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn png_decoder_create(info: *mut decoder_info, result: *mut *mut decoder) -> HRESULT {
    let mut This: *mut png_decoder = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<png_decoder>() as usize) as *mut png_decoder;

    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).decoder.vtable = core::ptr::addr_of!(png_decoder_vtable);
    (*This).image_bits = core::ptr::null_mut();
    (*This).color_profile = core::ptr::null_mut();
    *result = core::ptr::addr_of_mut!((*This).decoder);

    (*info).container_format = GUID_ContainerFormatPng;
    (*info).block_format = GUID_ContainerFormatPng;
    (*info).clsid = CLSID_WICPngDecoder;

    return S_OK;
}

unsafe extern "C" fn impl_from_encoder(iface: *mut encoder) -> *mut png_encoder {
    return (iface as *mut u8).sub(core::mem::offset_of!(png_encoder, encoder)) as *mut png_encoder;
}

unsafe extern "C" fn user_write_data(png_ptr: png_structp, data: png_bytep, length: png_size_t) {
    let This: *mut png_encoder = png_get_io_ptr(png_ptr as *mut c_void) as *mut png_encoder;
    let mut hr: HRESULT;
    let mut byteswritten: ULONG = 0;

    hr = stream_write(
        (*This).stream,
        data as *const ::core::ffi::c_void,
        length as ULONG,
        core::ptr::addr_of_mut!(byteswritten),
    );
    if (hr < 0) || (byteswritten as png_size_t) != length {
        png_error(
            png_ptr as *mut c_void,
            b"failed writing data\0" as *const u8 as png_const_charp,
        );
    }
}

unsafe extern "C" fn user_flush(png_ptr: png_structp) {}

#[repr(C)]
struct png_encoder_initialize_ctx {
    This: *mut png_encoder,
}

unsafe extern "C" fn png_encoder_initialize_guarded(ctx: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const png_encoder_initialize_ctx);
    let This: *mut png_encoder = c.This;

    /* set up custom i/o handling */
    png_set_write_fn(
        (*This).png_ptr,
        This as png_voidp,
        Some(user_write_data),
        Some(user_flush),
    );

    return S_OK;
}

// libpng.c:554-588. Guarded region: libpng.c:576 `if (setjmp(png_jmpbuf(This->png_ptr))) {...}` through the `return S_OK` at 587. The error path is libpng.c:577-581 (run by the outer function on longjmp).
unsafe extern "C" fn png_encoder_initialize(encoder: *mut encoder, stream: *mut IStream) -> HRESULT {
    let This: *mut png_encoder = impl_from_encoder(encoder);

    /* initialize libpng */
    // libpng.c:561 passes NULL for all three; error_fn/warn_fn are png_error_ptr (Option) in the prototype.
    (*This).png_ptr = png_create_write_struct(
        PNG_LIBPNG_VER_STRING.as_ptr(),
        core::ptr::null_mut(),
        None,
        None,
    );
    if (*This).png_ptr.is_null() {
        return E_FAIL;
    }

    (*This).info_ptr = png_create_info_struct(((*This).png_ptr).cast());
    if (*This).info_ptr.is_null() {
        png_destroy_write_struct(&raw mut (*This).png_ptr, core::ptr::null_mut());
        (*This).png_ptr = core::ptr::null_mut();
        return E_FAIL;
    }

    (*This).stream = stream;

    /* set up setjmp/longjmp error handling */
    let mut ctx = png_encoder_initialize_ctx {
        This: This,
    };
    let mut hr: HRESULT = 0;
    if wincodecs_png_guard((*This).png_ptr, png_encoder_initialize_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        png_destroy_write_struct(&raw mut (*This).png_ptr, &raw mut (*This).info_ptr);
        (*This).png_ptr = core::ptr::null_mut();
        (*This).stream = core::ptr::null_mut();
        return E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn png_encoder_get_supported_format(
    iface: *mut encoder,
    pixel_format: *mut GUID,
    bpp: *mut DWORD,
    indexed: *mut BOOL,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    while !formats[i as usize].guid.is_null() {
        if memcmp(
            formats[i as usize].guid as *const ::core::ffi::c_void,
            pixel_format as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GUID>() as size_t,
        ) == 0
        {
            break;
        }
        i += 1;
    }
    if formats[i as usize].guid.is_null() {
        i = 0;
    }
    *pixel_format = *formats[i as usize].guid as GUID;
    *bpp = formats[i as usize].bpp as DWORD;
    *indexed = (formats[i as usize].color_type == (PNG_COLOR_TYPE_PALETTE as i32)) as ::core::ffi::c_int as BOOL;

    return S_OK;
}

#[repr(C)]
struct png_encoder_create_frame_ctx {
    This: *mut png_encoder,
    encoder_frame: *const encoder_frame,
}

unsafe extern "C" fn png_encoder_create_frame_guarded(ctx: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const png_encoder_create_frame_ctx);
    let mut This: *mut png_encoder = c.This;
    let encoder_frame: *const encoder_frame = c.encoder_frame;
    let mut i: ::core::ffi::c_int = 0;

    (*This).encoder_frame = *encoder_frame;
    (*This).lines_written = 0;

    if (*encoder_frame).interlace != 0 {
        /* libpng requires us to write all data multiple times in this case. */
        (*This).stride = (*(*This).format)
            .bpp
            .wrapping_mul((*encoder_frame).width)
            .wrapping_add(7)
            .wrapping_div(8);
        (*This).data = malloc(
            (*encoder_frame).height.wrapping_mul((*This).stride) as size_t,
        ) as *mut BYTE;
        if (*This).data.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    /* Tell PNG we need to byte swap if writing a >8-bpp image */
    if (*(*This).format).bit_depth > 8 {
        png_set_swap((*This).png_ptr as png_structrp);
    }

    png_set_IHDR(
        (*This).png_ptr as png_const_structrp,
        (*This).info_ptr as png_inforp,
        (*encoder_frame).width as png_uint_32,
        (*encoder_frame).height as png_uint_32,
        (*(*This).format).bit_depth,
        (*(*This).format).color_type,
        if (*encoder_frame).interlace != 0 {
            (PNG_INTERLACE_ADAM7 as i32)
        } else {
            (PNG_INTERLACE_NONE as i32)
        },
        (PNG_COMPRESSION_TYPE_DEFAULT as i32),
        (PNG_FILTER_TYPE_DEFAULT as i32),
    );

    if (*encoder_frame).dpix as f64 != 0.0f64 && (*encoder_frame).dpiy as f64 != 0.0f64 {
        png_set_pHYs(
            (*This).png_ptr as png_const_structrp,
            (*This).info_ptr as png_inforp,
            (((*encoder_frame).dpix as f64 + 0.0127f64) / 0.0254f64) as png_uint_32,
            (((*encoder_frame).dpiy as f64 + 0.0127f64) / 0.0254f64) as png_uint_32,
            (PNG_RESOLUTION_METER as i32),
        );
    }

    if (*(*This).format).color_type == (PNG_COLOR_TYPE_PALETTE as i32) && (*encoder_frame).num_colors != 0 {
        let mut png_palette: [png_color; 256] = core::mem::zeroed();
        let mut trans: [png_byte; 256] = core::mem::zeroed();
        let mut i: UINT = 0;
        let mut num_trans: UINT = 0;
        let mut colors: UINT = 0;

        /* Newer libpng versions don't accept larger palettes than the declared
         * bit depth, so we need to generate the palette of the correct length.
         */
        colors = min!(
            (*encoder_frame).num_colors,
            (1 << (*(*This).format).bit_depth) as UINT,
        );

        i = 0;
        while i < colors {
            png_palette[i as usize].red = (((*encoder_frame).palette[i as usize] >> 16)
                & 0xff) as png_byte;
            png_palette[i as usize].green = (((*encoder_frame).palette[i as usize] >> 8)
                & 0xff) as png_byte;
            png_palette[i as usize].blue =
                (((*encoder_frame).palette[i as usize] & 0xff) as png_byte);
            trans[i as usize] = ((((*encoder_frame).palette[i as usize] >> 24)
                & 0xff) as png_byte);
            if trans[i as usize] as ::core::ffi::c_int != 0xff {
                num_trans = i.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        png_set_PLTE(
            (*This).png_ptr as png_structrp,
            (*This).info_ptr as png_inforp,
            core::ptr::addr_of_mut!(png_palette) as *mut png_color as png_const_colorp,
            colors as ::core::ffi::c_int,
        );

        if num_trans != 0 {
            png_set_tRNS(
                (*This).png_ptr as png_structrp,
                (*This).info_ptr as png_inforp,
                core::ptr::addr_of_mut!(trans) as *mut png_byte as png_const_bytep,
                num_trans as ::core::ffi::c_int,
                ::core::ptr::null::<png_color_16>(),
            );
        }
    }

    png_write_info((*This).png_ptr as png_structrp, (*This).info_ptr as png_const_inforp);

    if (*(*This).format).remove_filler != 0 {
        png_set_filler(
            (*This).png_ptr as png_structrp,
            0,
            (PNG_FILLER_AFTER as i32),
        );
    }

    if (*(*This).format).swap_rgb != 0 {
        png_set_bgr((*This).png_ptr as png_structrp);
    }

    if (*encoder_frame).interlace != 0 {
        (*This).passes = png_set_interlace_handling((*This).png_ptr as png_structrp) as UINT;
    }

    if (*encoder_frame).filter != WICPngFilterUnspecified as DWORD {
        static png_filter_map: [::core::ffi::c_int; 7] = [
            /* WICPngFilterUnspecified */ (PNG_NO_FILTERS as i32),
            /* WICPngFilterNone */        (PNG_FILTER_NONE as i32),
            /* WICPngFilterSub */         (PNG_FILTER_SUB as i32),
            /* WICPngFilterUp */          (PNG_FILTER_UP as i32),
            /* WICPngFilterAverage */     (PNG_FILTER_AVG as i32),
            /* WICPngFilterPaeth */       (PNG_FILTER_PAETH as i32),
            /* WICPngFilterAdaptive */    (PNG_ALL_FILTERS as i32),
        ];

        png_set_filter(
            (*This).png_ptr as png_structrp,
            0,
            png_filter_map[(*encoder_frame).filter as usize],
        );
    }

    return S_OK;
}

// libpng.c:610-716. Guarded region: libpng.c:631 `if (setjmp(png_jmpbuf(This->png_ptr))) return E_FAIL;` through the `return S_OK` at 715. The format search above it stays outside the guard.
unsafe extern "C" fn png_encoder_create_frame(encoder: *mut encoder, encoder_frame: *const encoder_frame) -> HRESULT {
    let mut This: *mut png_encoder = impl_from_encoder(encoder);
    let mut i: ::core::ffi::c_int = 0;

    i = 0;
    while !formats[i as usize].guid.is_null() {
        if memcmp(
            formats[i as usize].guid as *const ::core::ffi::c_void,
            &raw const (*encoder_frame).pixel_format as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GUID>() as size_t,
        ) == 0
        {
            (*This).format = (core::ptr::addr_of!(formats) as *const png_pixelformat).offset(i as isize);
            break;
        }
        i += 1;
    }

    if formats[i as usize].guid.is_null() {
        ERR!("invalid pixel format %s\n", wine_dbgstr_guid(&raw const (*encoder_frame).pixel_format));
        return E_FAIL;
    }

    /* set up setjmp/longjmp error handling */
    let mut ctx = png_encoder_create_frame_ctx {
        This: This,
        encoder_frame: encoder_frame,
    };
    let mut hr: HRESULT = 0;
    if wincodecs_png_guard((*This).png_ptr, png_encoder_create_frame_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        return E_FAIL;
    }
    return hr;
}

#[repr(C)]
struct png_encoder_write_lines_ctx {
    This: *mut png_encoder,
    data: *mut BYTE,
    line_count: DWORD,
    stride: DWORD,
    row_pointers: *mut *mut *mut png_byte,
}

unsafe extern "C" fn png_encoder_write_lines_guarded(ctx: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const png_encoder_write_lines_ctx);
    let This: *mut png_encoder = c.This;
    let data: *mut BYTE = c.data;
    let line_count: DWORD = c.line_count;
    let stride: DWORD = c.stride;
    let mut i: UINT;

    (*c.row_pointers) = malloc(
        (line_count as size_t).wrapping_mul(core::mem::size_of::<*mut png_byte>() as size_t),
    ) as *mut *mut png_byte;
    if (*c.row_pointers).is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while (i as DWORD) < line_count {
        *(*c.row_pointers).offset(i as isize) = data.offset(stride.wrapping_mul(i as DWORD) as isize) as *mut png_byte;
        i = i.wrapping_add(1);
    }

    png_write_rows((*This).png_ptr as png_structrp, (*c.row_pointers) as png_bytepp, line_count as png_uint_32);
    (*This).lines_written = ((*This).lines_written as DWORD).wrapping_add(line_count) as UINT;

    free((*c.row_pointers) as *mut core::ffi::c_void);

    return S_OK;
}

// libpng.c:718-757. Guarded region: libpng.c:738 `if (setjmp(png_jmpbuf(This->png_ptr))) { free(row_pointers); return E_FAIL; }` through the `return S_OK` at 756. row_pointers is passed by pointer because the error path frees whatever the body malloc'd.
unsafe extern "C" fn png_encoder_write_lines(encoder: *mut encoder, data: *mut BYTE, line_count: DWORD, stride: DWORD) -> HRESULT {
    let This: *mut png_encoder = impl_from_encoder(encoder);
    let mut row_pointers: *mut *mut png_byte = core::ptr::null_mut();
    let mut i: UINT;

    if (*This).encoder_frame.interlace != 0 {
        /* Just store the data so we can write it in multiple passes in Commit. */
        i = 0;
        while (i as DWORD) < line_count {
            memcpy(
                (*This).data.offset(((*This).stride.wrapping_mul((*This).lines_written.wrapping_add(i))) as isize) as *mut core::ffi::c_void,
                data.offset(stride.wrapping_mul(i as DWORD) as isize) as *const core::ffi::c_void,
                (*This).stride as size_t,
            );
            i = i.wrapping_add(1);
        }

        (*This).lines_written = ((*This).lines_written as DWORD).wrapping_add(line_count) as UINT;

        return S_OK;
    }

    /* set up setjmp/longjmp error handling */
    let mut ctx = png_encoder_write_lines_ctx {
        This: This,
        data: data,
        line_count: line_count,
        stride: stride,
        row_pointers: &raw mut row_pointers,
    };
    let mut hr: HRESULT = 0;
    if wincodecs_png_guard((*This).png_ptr, png_encoder_write_lines_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        free(row_pointers as *mut core::ffi::c_void);
        return E_FAIL;
    }
    return hr;
}

#[repr(C)]
struct png_encoder_commit_frame_ctx {
    This: *mut png_encoder,
    row_pointers: *mut *mut *mut png_byte,
}

unsafe extern "C" fn png_encoder_commit_frame_guarded(ctx: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const png_encoder_commit_frame_ctx);
    let mut This: *mut png_encoder = c.This;

    if (*This).encoder_frame.interlace != 0 {
        let mut i: ::core::ffi::c_int = 0;

        (*c.row_pointers) = malloc(
            ((*This).encoder_frame.height as size_t)
                .wrapping_mul(core::mem::size_of::<*mut png_byte>() as size_t),
        ) as *mut *mut png_byte;
        if (*c.row_pointers).is_null() {
            return E_OUTOFMEMORY;
        }

        i = 0;
        while (i as UINT) < (*This).encoder_frame.height {
            *(*c.row_pointers).offset(i as isize) =
                (*This).data.offset(((*This).stride.wrapping_mul(i as UINT)) as isize) as *mut png_byte;
            i += 1;
        }

        i = 0;
        while (i as UINT) < (*This).passes {
            png_write_rows(
                (*This).png_ptr as png_structrp,
                (*c.row_pointers) as png_bytepp,
                (*This).encoder_frame.height as png_uint_32,
            );
            i += 1;
        }
    }

    png_write_end((*This).png_ptr as png_structrp, (*This).info_ptr as png_inforp);

    free((*c.row_pointers) as *mut ::core::ffi::c_void);

    return S_OK;
}

// libpng.c:759-791. Guarded region: libpng.c:765 `if (setjmp(png_jmpbuf(This->png_ptr))) { free(row_pointers); return E_FAIL; }` through the `return S_OK` at 790. row_pointers is passed by pointer for the error path's free.
unsafe extern "C" fn png_encoder_commit_frame(mut encoder: *mut encoder) -> HRESULT {
    let mut This: *mut png_encoder = impl_from_encoder(encoder);
    let mut row_pointers: *mut *mut png_byte = core::ptr::null_mut::<*mut png_byte>();

    /* set up setjmp/longjmp error handling */
    let mut ctx = png_encoder_commit_frame_ctx {
        This: This,
        row_pointers: &raw mut row_pointers,
    };
    let mut hr: HRESULT = 0;
    if wincodecs_png_guard((*This).png_ptr, png_encoder_commit_frame_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        free(row_pointers as *mut ::core::ffi::c_void);
        return E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn png_encoder_commit_file(encoder: *mut encoder) -> HRESULT {
    S_OK
}

unsafe extern "C" fn png_encoder_destroy(encoder: *mut encoder) {
    let This: *mut png_encoder = impl_from_encoder(encoder);
    if !(*This).png_ptr.is_null() {
        png_destroy_write_struct(&raw mut (*This).png_ptr, &raw mut (*This).info_ptr);
    }
    free((*This).data as *mut core::ffi::c_void);
    free(This as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn png_encoder_create(mut info: *mut encoder_info, mut result: *mut *mut encoder) -> HRESULT {
    let mut This: *mut png_encoder = ::core::ptr::null_mut::<png_encoder>();
    This = malloc(::core::mem::size_of::<png_encoder>() as size_t) as *mut png_encoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).encoder.vtable = &raw const png_encoder_vtable;
    (*This).png_ptr = ::core::ptr::null_mut::<png_struct>();
    (*This).info_ptr = ::core::ptr::null_mut::<png_info>();
    (*This).data = ::core::ptr::null_mut::<BYTE>();
    *result = &raw mut (*This).encoder;
    (*info).flags = ENCODER_FLAGS_SUPPORTS_METADATA as DWORD;
    (*info).container_format = GUID_ContainerFormatPng;
    (*info).clsid = CLSID_WICPngEncoder as CLSID;
    (*info).encoder_options[0 as usize] =
        ENCODER_OPTION_INTERLACE as ::core::ffi::c_int as DWORD;
    (*info).encoder_options[1 as usize] =
        ENCODER_OPTION_FILTER as ::core::ffi::c_int as DWORD;
    (*info).encoder_options[2 as usize] =
        ENCODER_OPTION_END as ::core::ffi::c_int as DWORD;
    return S_OK;
}
