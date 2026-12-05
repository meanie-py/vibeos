use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut jpeg_decoder_vtable: decoder_funcs = unsafe {
    decoder_funcs {
        initialize: Some(
            jpeg_decoder_initialize
                as unsafe extern "C" fn(*mut decoder, *mut IStream, *mut decoder_stat) -> HRESULT,
        ),
        get_frame_info: Some(
            jpeg_decoder_get_frame_info
                as unsafe extern "C" fn(*mut decoder, UINT, *mut decoder_frame) -> HRESULT,
        ),
        copy_pixels: Some(
            jpeg_decoder_copy_pixels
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
            jpeg_decoder_get_metadata_blocks
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    *mut UINT,
                    *mut *mut decoder_block,
                ) -> HRESULT,
        ),
        get_color_context: Some(
            jpeg_decoder_get_color_context
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    UINT,
                    *mut *mut BYTE,
                    *mut DWORD,
                ) -> HRESULT,
        ),
        destroy: Some(jpeg_decoder_destroy as unsafe extern "C" fn(*mut decoder) -> ()),
    }
};

static mut compress_formats: [jpeg_compress_format; 4] = unsafe {
    [
        jpeg_compress_format {
            guid: &raw const GUID_WICPixelFormat24bppBGR,
            bpp: 24 as ::core::ffi::c_int,
            num_components: 3 as ::core::ffi::c_int,
            color_space: JCS_RGB,
            swap_rgb: 1 as ::core::ffi::c_int,
        },
        jpeg_compress_format {
            guid: &raw const GUID_WICPixelFormat32bppCMYK,
            bpp: 32 as ::core::ffi::c_int,
            num_components: 4 as ::core::ffi::c_int,
            color_space: JCS_CMYK,
            swap_rgb: 0,
        },
        jpeg_compress_format {
            guid: &raw const GUID_WICPixelFormat8bppGray,
            bpp: 8 as ::core::ffi::c_int,
            num_components: 1 as ::core::ffi::c_int,
            color_space: JCS_GRAYSCALE,
            swap_rgb: 0,
        },
        jpeg_compress_format {
            guid: ::core::ptr::null::<WICPixelFormatGUID>(),
            bpp: 0,
            num_components: 0,
            color_space: JCS_UNKNOWN,
            swap_rgb: 0,
        },
    ]
};

static mut jpeg_encoder_vtable: encoder_funcs = unsafe {
    encoder_funcs {
        initialize: Some(
            jpeg_encoder_initialize as unsafe extern "C" fn(*mut encoder, *mut IStream) -> HRESULT,
        ),
        get_supported_format: Some(
            jpeg_encoder_get_supported_format
                as unsafe extern "C" fn(*mut encoder, *mut GUID, *mut DWORD, *mut BOOL) -> HRESULT,
        ),
        create_frame: Some(
            jpeg_encoder_create_frame
                as unsafe extern "C" fn(*mut encoder, *const encoder_frame) -> HRESULT,
        ),
        write_lines: Some(
            jpeg_encoder_write_lines
                as unsafe extern "C" fn(*mut encoder, *mut BYTE, DWORD, DWORD) -> HRESULT,
        ),
        commit_frame: Some(
            jpeg_encoder_commit_frame as unsafe extern "C" fn(*mut encoder) -> HRESULT,
        ),
        commit_file: Some(
            jpeg_encoder_commit_file as unsafe extern "C" fn(*mut encoder) -> HRESULT,
        ),
        destroy: Some(jpeg_encoder_destroy as unsafe extern "C" fn(*mut encoder) -> ()),
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs) and WINE_DECLARE_DEBUG_CHANNEL(jpeg) are
// debug-channel macros; their expansion is handled by the crate's DPRINT macros.

#[repr(C)]
pub struct jpeg_decoder {
    pub decoder: decoder,
    pub frame: decoder_frame,
    pub cinfo_initialized: BOOL,
    pub stream: *mut IStream,
    pub cinfo: jpeg_decompress_struct,
    pub jerr: jpeg_error_mgr,
    pub source_mgr: jpeg_source_mgr,
    pub source_buffer: [BYTE; 1024],
    pub stride: UINT,
    pub image_data: *mut BYTE,
}

#[repr(C)]
pub struct jpeg_compress_format {
    pub guid: *const WICPixelFormatGUID,
    pub bpp: i32,
    pub num_components: i32,
    pub color_space: J_COLOR_SPACE,
    pub swap_rgb: i32,
}

#[repr(C)]
pub struct jpeg_encoder {
    pub encoder: encoder,
    pub stream: *mut IStream,
    pub cinfo_initialized: BOOL,
    pub cinfo: jpeg_compress_struct,
    pub jerr: jpeg_error_mgr,
    pub dest_mgr: jpeg_destination_mgr,
    pub encoder_frame: encoder_frame,
    pub format: *const jpeg_compress_format,
    pub dest_buffer: [BYTE; 1024],
}

unsafe extern "C" fn error_exit_fn(cinfo: j_common_ptr) {
    let mut message: [::core::ffi::c_char; (JMSG_LENGTH_MAX as _)] = [0; (JMSG_LENGTH_MAX as _)];
    if ((ERR_ON!(__wine_dbch_jpeg)) != 0) {
        (*(*cinfo).err)
            .format_message
            .unwrap_unchecked()(
            cinfo,
            message.as_mut_ptr(),
        );
        WINE_ERR_!(__wine_dbch_jpeg,"%s\n", message.as_mut_ptr());
    }
    // libjpeg.c:48 `longjmp(*(jmp_buf*)cinfo->client_data, 1);` -- the shim's frame owns the jmp_buf.
    wincodecs_longjmp((*cinfo).client_data);
}

unsafe extern "C" fn emit_message_fn(cinfo: j_common_ptr, msg_level: ::core::ffi::c_int) {
    let mut message: [::core::ffi::c_char; (JMSG_LENGTH_MAX as _)] = [0; (JMSG_LENGTH_MAX as _)];
    if msg_level < 0
        && (__wine_dbch_jpeg.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_ERR as ::core::ffi::c_int
            != 0
            && __wine_dbg_get_channel_flags(core::ptr::addr_of_mut!(__wine_dbch_jpeg)) as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_ERR as ::core::ffi::c_int
                != 0)
    {
        (*(*cinfo).err)
            .format_message
            .unwrap_unchecked()(
            cinfo,
            core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
        );
        if __wine_dbch_jpeg.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_ERR as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch_jpeg);
            let __dbcl: __wine_debug_class = __WINE_DBCL_ERR;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/windowscodecs/libjpeg.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"emit_message_fn\0" as *const u8 as *const ::core::ffi::c_char,
                58 as ::core::ffi::c_int,
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
            );
        }
    } else if msg_level == 0
        && (__wine_dbch_jpeg.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
            && __wine_dbg_get_channel_flags(core::ptr::addr_of_mut!(__wine_dbch_jpeg)) as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
                != 0)
    {
        (*(*cinfo).err)
            .format_message
            .unwrap_unchecked()(
            cinfo,
            core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
        );
        if __wine_dbch_jpeg.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch_jpeg);
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/windowscodecs/libjpeg.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"emit_message_fn\0" as *const u8 as *const ::core::ffi::c_char,
                63 as ::core::ffi::c_int,
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
            );
        }
    } else if msg_level > 0
        && (__wine_dbch_jpeg.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
            && __wine_dbg_get_channel_flags(core::ptr::addr_of_mut!(__wine_dbch_jpeg)) as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0)
    {
        (*(*cinfo).err)
            .format_message
            .unwrap_unchecked()(
            cinfo,
            core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
        );
        if __wine_dbch_jpeg.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch_jpeg);
            let __dbcl_1: __wine_debug_class = (__WINE_DBCL_TRACE as i32);
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/windowscodecs/libjpeg.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"emit_message_fn\0" as *const u8 as *const ::core::ffi::c_char,
                68 as ::core::ffi::c_int,
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
            );
        }
    }
}

unsafe extern "C" fn impl_from_decoder(iface: *mut decoder) -> *mut jpeg_decoder {
    return CONTAINING_RECORD!(iface, jpeg_decoder, decoder);
}

unsafe extern "C" fn decoder_from_decompress(decompress: j_decompress_ptr) -> *mut jpeg_decoder {
    return CONTAINING_RECORD!(decompress, jpeg_decoder, cinfo) as *mut jpeg_decoder;
}

unsafe extern "C" fn jpeg_decoder_destroy(iface: *mut decoder) {
    let This: *mut jpeg_decoder = impl_from_decoder(iface);

    if (*This).cinfo_initialized != 0 {
        jpeg_destroy_decompress(core::ptr::addr_of_mut!((*This).cinfo));
    }
    free((*This).image_data as *mut core::ffi::c_void);
    free(This as *mut core::ffi::c_void);
}

unsafe extern "C" fn source_mgr_init_source(cinfo: j_decompress_ptr) {}

unsafe extern "C" fn source_mgr_fill_input_buffer(cinfo: j_decompress_ptr) -> boolean {
    let This: *mut jpeg_decoder = decoder_from_decompress(cinfo);
    let mut hr: HRESULT;
    let mut bytesread: ULONG = core::mem::zeroed();

    hr = stream_read(
        (*This).stream,
        core::ptr::addr_of_mut!((*This).source_buffer) as *mut BYTE as *mut core::ffi::c_void,
        1024,
        core::ptr::addr_of_mut!(bytesread),
    );

    if (hr < 0) || bytesread == 0 {
        return (FALSE) as boolean;
    } else {
        (*This).source_mgr.next_input_byte = core::ptr::addr_of_mut!((*This).source_buffer) as *mut BYTE;
        (*This).source_mgr.bytes_in_buffer = bytesread as size_t;
        return (TRUE) as boolean;
    }
}

unsafe extern "C" fn source_mgr_skip_input_data(cinfo: j_decompress_ptr, num_bytes: ::core::ffi::c_long) {
    let mut This: *mut jpeg_decoder = decoder_from_decompress(cinfo);

    if num_bytes as size_t > (*This).source_mgr.bytes_in_buffer {
        stream_seek(
            (*This).stream,
            (num_bytes as size_t).wrapping_sub((*This).source_mgr.bytes_in_buffer) as LONGLONG,
            STREAM_SEEK_CUR as ::core::ffi::c_int as DWORD,
            ::core::ptr::null_mut::<ULONGLONG>(),
        );
        (*This).source_mgr.bytes_in_buffer = 0;
    } else if num_bytes > 0 {
        (*This).source_mgr.next_input_byte = (*This)
            .source_mgr
            .next_input_byte
            .offset(num_bytes as isize);
        (*This).source_mgr.bytes_in_buffer = (*This)
            .source_mgr
            .bytes_in_buffer
            .wrapping_sub(num_bytes as size_t);
    }
}

unsafe extern "C" fn source_mgr_term_source(cinfo: j_decompress_ptr) {}

#[repr(C)]
struct jpeg_decoder_initialize_ctx {
    This: *mut jpeg_decoder,
    stream: *mut IStream,
    st: *mut decoder_stat,
}

unsafe extern "C" fn jpeg_decoder_initialize_guarded(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const jpeg_decoder_initialize_ctx);
    let This: *mut jpeg_decoder = c.This;
    let stream: *mut IStream = c.stream;
    let st: *mut decoder_stat = c.st;
    let mut ret: core::ffi::c_int = 0;
    let mut data_size: UINT = 0;
    let mut i: UINT = 0;
    // libjpeg.c stores `This->cinfo.client_data = jmpbuf;` before its setjmp (decoder_initialize, encoder_initialize)
    // or after it (create_frame, write_lines, commit_frame). It is done here, first in the guarded body, with the
    // jmp_buf the shim's frame owns.
    (*This).cinfo.client_data = jmpbuf;

    jpeg_CreateDecompress(
        &raw mut (*This).cinfo,
        (JPEG_LIB_VERSION as i32),
        core::mem::size_of::<jpeg_decompress_struct>() as size_t,
    );

    (*This).cinfo_initialized = (TRUE as i32);

    (*This).stream = stream;

    stream_seek(
        (*This).stream,
        0,
        STREAM_SEEK_SET,
        core::ptr::null_mut(),
    );

    (*This).source_mgr.bytes_in_buffer = 0;
    (*This).source_mgr.init_source = Some(source_mgr_init_source as _);
    (*This).source_mgr.fill_input_buffer = Some(source_mgr_fill_input_buffer as _);
    (*This).source_mgr.skip_input_data = Some(source_mgr_skip_input_data as _);
    (*This).source_mgr.resync_to_restart = Some(jpeg_resync_to_restart as _);
    (*This).source_mgr.term_source = Some(source_mgr_term_source as _);

    (*This).cinfo.src = &raw mut (*This).source_mgr as *mut jpeg_source_mgr;

    ret = jpeg_read_header(&raw mut (*This).cinfo, (TRUE) as boolean);

    if ret != (JPEG_HEADER_OK as _) {
        WARN!("Jpeg image in stream has bad format, read header returned %d.\n", ret);
        return E_FAIL;
    }

    let cs: i32 = (*This).cinfo.jpeg_color_space as i32;
    if (cs) as u32 == JCS_GRAYSCALE {
        (*This).cinfo.out_color_space = JCS_GRAYSCALE;
        (*This).frame.bpp = 8;
        (*This).frame.pixel_format = GUID_WICPixelFormat8bppGray;
    } else if (cs) as u32 == JCS_RGB || cs == 3 /* JCS_YCbCr */ {
        (*This).cinfo.out_color_space = JCS_RGB;
        (*This).frame.bpp = 24;
        (*This).frame.pixel_format = GUID_WICPixelFormat24bppBGR;
    } else if (cs) as u32 == JCS_CMYK || (cs) as u32 == JCS_YCCK {
        (*This).cinfo.out_color_space = JCS_CMYK;
        (*This).frame.bpp = 32;
        (*This).frame.pixel_format = GUID_WICPixelFormat32bppCMYK;
    } else {
        ERR!("Unknown JPEG color space %i\n", (*This).cinfo.jpeg_color_space as core::ffi::c_uint);
        return E_FAIL;
    }

    if jpeg_start_decompress(&raw mut (*This).cinfo) == 0 {
        ERR!("jpeg_start_decompress failed\n");
        return E_FAIL;
    }

    (*This).frame.width = (*This).cinfo.output_width as UINT;
    (*This).frame.height = (*This).cinfo.output_height as UINT;

    let du: i32 = (*This).cinfo.density_unit as i32;
    if du == 2 {
        /* pixels per centimeter */
        (*This).frame.dpix = (*This).cinfo.X_density as DOUBLE * 2.54;
        (*This).frame.dpiy = (*This).cinfo.Y_density as DOUBLE * 2.54;
    } else if du == 1 {
        /* pixels per inch */
        (*This).frame.dpix = (*This).cinfo.X_density as DOUBLE;
        (*This).frame.dpiy = (*This).cinfo.Y_density as DOUBLE;
    } else if du == 0 {
        /* unknown */
        (*This).frame.dpix = 96.0;
        (*This).frame.dpiy = 96.0;
    } else {
        /* default */
        (*This).frame.dpix = 96.0;
        (*This).frame.dpiy = 96.0;
    }

    (*This).frame.num_color_contexts = 0;
    (*This).frame.num_colors = 0;

    (*This).stride = ((*This).frame.bpp
        .wrapping_mul((*This).cinfo.output_width as UINT)
        .wrapping_add(7 as UINT))
        .wrapping_div(8 as UINT);
    data_size = (*This).stride.wrapping_mul((*This).cinfo.output_height as UINT);

    if data_size.wrapping_div((*This).stride) < (*This).cinfo.output_height as UINT {
        /* overflow in multiplication */
        return E_OUTOFMEMORY;
    }

    (*This).image_data = malloc(data_size as size_t) as *mut BYTE;
    if (*This).image_data.is_null() {
        return E_OUTOFMEMORY;
    }

    while ((*This).cinfo.output_scanline as UINT) < (*This).cinfo.output_height as UINT {
        let first_scanline: UINT = (*This).cinfo.output_scanline as UINT;
        let mut max_rows: UINT = 0;
        let mut out_rows: [JSAMPROW; 4] =
            [core::ptr::null_mut(); 4];
        let mut ret_0: JDIMENSION = 0;

        max_rows = min!(
            ((*This).cinfo.output_height as UINT).wrapping_sub(first_scanline),
            4 as UINT,
        );
        i = 0 as UINT;
        while i < max_rows {
            out_rows[i as usize] = (*This)
                .image_data
                .offset((*This).stride.wrapping_mul(first_scanline.wrapping_add(i)) as isize)
                as JSAMPROW;
            i = i.wrapping_add(1);
        }

        ret_0 = jpeg_read_scanlines(
            &raw mut (*This).cinfo,
            out_rows.as_mut_ptr() as JSAMPARRAY,
            max_rows as JDIMENSION,
        );
        if ret_0 == 0 as JDIMENSION {
            ERR!("read_scanlines failed\n");
            return E_FAIL;
        }
    }

    if (*This).frame.bpp == 24 as UINT {
        /* libjpeg gives us RGB data and we want BGR, so byteswap the data */
        reverse_bgr8(
            3 as UINT,
            (*This).image_data,
            (*This).cinfo.output_width as UINT,
            (*This).cinfo.output_height as UINT,
            (*This).stride as INT,
        );
    }

    if ((*This).cinfo.out_color_space as i32) as u32 == JCS_CMYK
        && (*This).cinfo.saw_Adobe_marker as i32 != 0
    {
        /* Adobe JPEG's have inverted CMYK data. */
        i = 0 as UINT;
        while i < data_size {
            let p: *mut BYTE = (*This).image_data.offset(i as isize);
            *p = ((*p as i32) ^ 0xff) as BYTE;
            i = i.wrapping_add(1);
        }
    }

    (*st).frame_count = 1 as UINT;
    (*st).flags = ((0x1u32 /* WICBitmapDecoderCapabilityCanDecodeAllImages */
        | 0x2u32 /* WICBitmapDecoderCapabilityCanDecodeSomeImages */
        | 0x8u32 /* WICBitmapDecoderCapabilityCanEnumerateMetadata */)
        | (DECODER_FLAGS_UNSUPPORTED_COLOR_CONTEXT as u32)) as DWORD;
    return S_OK;
}

// libjpeg.c:148-299. Guarded region: libjpeg.c:167 `if (setjmp(jmpbuf)) return E_FAIL;` through the function end.
unsafe extern "C" fn jpeg_decoder_initialize(iface: *mut decoder, stream: *mut IStream, st: *mut decoder_stat) -> HRESULT {
    let mut This: *mut jpeg_decoder = impl_from_decoder(iface);

    if (*This).cinfo_initialized != 0 {
        return WINCODEC_ERR_WRONGSTATE;
    }

    jpeg_std_error(&raw mut (*This).jerr);

    (*This).jerr.error_exit = Some(error_exit_fn as _);
    (*This).jerr.emit_message = Some(emit_message_fn as _);

    (*This).cinfo.err = &raw mut (*This).jerr;

    let mut ctx = jpeg_decoder_initialize_ctx { This, stream, st };
    let mut hr: HRESULT = 0;
    if wincodecs_jmp_guard(jpeg_decoder_initialize_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        return E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn jpeg_decoder_get_frame_info(iface: *mut decoder, frame: UINT, info: *mut decoder_frame) -> HRESULT {
    let This: *mut jpeg_decoder = impl_from_decoder(iface);
    *info = (*This).frame;
    return S_OK;
}

unsafe extern "C" fn jpeg_decoder_copy_pixels(iface: *mut decoder, frame: UINT, prc: *const WICRect, stride: UINT, buffersize: UINT, buffer: *mut BYTE) -> HRESULT {
    let mut This: *mut jpeg_decoder = impl_from_decoder(iface);
    return copy_pixels(
        (*This).frame.bpp,
        (*This).image_data,
        (*This).frame.width,
        (*This).frame.height,
        (*This).stride as INT,
        prc,
        stride,
        buffersize,
        buffer,
    );
}

unsafe extern "C" fn jpeg_decoder_get_metadata_blocks(
    mut iface: *mut decoder,
    mut frame: UINT,
    mut count: *mut UINT,
    mut blocks: *mut *mut decoder_block,
) -> HRESULT {
    WINE_FIXME!("stub\n");
    *count = 0;
    *blocks = ::core::ptr::null_mut::<decoder_block>();
    return S_OK;
}

unsafe extern "C" fn jpeg_decoder_get_color_context(
    This: *mut decoder,
    frame: UINT,
    num: UINT,
    data: *mut *mut BYTE,
    datasize: *mut DWORD,
) -> HRESULT {
    // FIXME("stub\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn jpeg_decoder_create(info: *mut decoder_info, result: *mut *mut decoder) -> HRESULT {
    let mut This: *mut jpeg_decoder;
    This = malloc(core::mem::size_of::<jpeg_decoder>()) as *mut jpeg_decoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).decoder.vtable = core::ptr::addr_of!(jpeg_decoder_vtable);
    (*This).cinfo_initialized = (FALSE as i32);
    (*This).stream = core::ptr::null_mut();
    (*This).image_data = core::ptr::null_mut();
    *result = core::ptr::addr_of_mut!((*This).decoder);

    (*info).container_format = GUID_ContainerFormatJpeg;
    (*info).block_format = GUID_ContainerFormatJpeg;
    (*info).clsid = CLSID_WICJpegDecoder;

    return S_OK;
}

unsafe extern "C" fn impl_from_encoder(iface: *mut encoder) -> *mut jpeg_encoder {
    return CONTAINING_RECORD!(iface, jpeg_encoder, encoder);
}

unsafe extern "C" fn encoder_from_compress(compress: j_compress_ptr) -> *mut jpeg_encoder {
    return CONTAINING_RECORD!(compress, jpeg_encoder, cinfo);
}

unsafe extern "C" fn dest_mgr_init_destination(cinfo: j_compress_ptr) {
    let mut This: *mut jpeg_encoder = encoder_from_compress(cinfo);

    (*This).dest_mgr.next_output_byte = core::ptr::addr_of_mut!((*This).dest_buffer) as *mut BYTE as *mut JOCTET;
    (*This).dest_mgr.free_in_buffer = core::mem::size_of::<[BYTE; 1024]>() as usize as size_t;
}

unsafe extern "C" fn dest_mgr_empty_output_buffer(cinfo: j_compress_ptr) -> boolean {
    let This: *mut jpeg_encoder = encoder_from_compress(cinfo);
    let mut hr: HRESULT = 0;
    let mut byteswritten: ULONG = 0;

    hr = stream_write(
        (*This).stream,
        core::ptr::addr_of_mut!((*This).dest_buffer) as *const core::ffi::c_void,
        core::mem::size_of::<[BYTE; 1024]>() as ULONG,
        core::ptr::addr_of_mut!(byteswritten),
    );

    if hr != S_OK || byteswritten == 0 {
        ERR!("Failed writing data, hr=%lx\n", hr);
        return (FALSE) as boolean;
    }

    (*This).dest_mgr.next_output_byte = core::ptr::addr_of_mut!((*This).dest_buffer) as *mut JOCTET;
    (*This).dest_mgr.free_in_buffer = core::mem::size_of::<[BYTE; 1024]>() as usize as size_t;
    return (TRUE) as boolean;
}

unsafe extern "C" fn dest_mgr_term_destination(mut cinfo: j_compress_ptr) {
    let mut This: *mut jpeg_encoder = encoder_from_compress(cinfo);
    let mut byteswritten: ULONG = 0;
    let mut hr: HRESULT = 0;

    if (*This).dest_mgr.free_in_buffer as usize != core::mem::size_of::<[BYTE; 1024]>() {
        hr = stream_write(
            (*This).stream,
            core::ptr::addr_of_mut!((*This).dest_buffer) as *mut BYTE as *const core::ffi::c_void,
            (core::mem::size_of::<[BYTE; 1024]>()).wrapping_sub((*This).dest_mgr.free_in_buffer as usize) as ULONG,
            core::ptr::addr_of_mut!(byteswritten),
        );

        if hr != S_OK || byteswritten == 0 {
            ERR!("Failed writing data, hr=%lx\n", hr);
        }
    }
}

#[repr(C)]
struct jpeg_encoder_initialize_ctx {
    This: *mut jpeg_encoder,
    stream: *mut IStream,
}

unsafe extern "C" fn jpeg_encoder_initialize_guarded(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const jpeg_encoder_initialize_ctx);
    let This: *mut jpeg_encoder = c.This;
    let stream: *mut IStream = c.stream;
    // libjpeg.c stores `This->cinfo.client_data = jmpbuf;` before its setjmp (decoder_initialize, encoder_initialize)
    // or after it (create_frame, write_lines, commit_frame). It is done here, first in the guarded body, with the
    // jmp_buf the shim's frame owns.
    (*This).cinfo.client_data = jmpbuf;

    jpeg_CreateCompress(
        core::ptr::addr_of_mut!((*This).cinfo),
        (JPEG_LIB_VERSION as i32),
        core::mem::size_of::<jpeg_compress_struct>() as size_t,
    );

    (*This).stream = stream;

    (*This).dest_mgr.next_output_byte = (*This).dest_buffer.as_mut_ptr() as *mut JOCTET;
    (*This).dest_mgr.free_in_buffer = core::mem::size_of::<[BYTE; 1024]>() as usize as size_t;

    (*This).dest_mgr.init_destination =
        Some(dest_mgr_init_destination as unsafe extern "C" fn(j_compress_ptr) -> ())
            as Option<unsafe extern "C" fn(j_compress_ptr) -> ()>;
    (*This).dest_mgr.empty_output_buffer =
        Some(dest_mgr_empty_output_buffer as unsafe extern "C" fn(j_compress_ptr) -> boolean)
            as Option<unsafe extern "C" fn(j_compress_ptr) -> boolean>;
    (*This).dest_mgr.term_destination =
        Some(dest_mgr_term_destination as unsafe extern "C" fn(j_compress_ptr) -> ())
            as Option<unsafe extern "C" fn(j_compress_ptr) -> ()>;

    (*This).cinfo.dest =
        core::ptr::addr_of_mut!((*This).dest_mgr) as *mut jpeg_destination_mgr;

    (*This).cinfo_initialized = (TRUE as i32);

    return S_OK;
}

// libjpeg.c:445-478. Guarded region: libjpeg.c:459 `if (setjmp(jmpbuf)) return E_FAIL;` through the function end.
unsafe extern "C" fn jpeg_encoder_initialize(mut iface: *mut encoder, mut stream: *mut IStream) -> HRESULT {
    let mut This: *mut jpeg_encoder = impl_from_encoder(iface);

    jpeg_std_error(core::ptr::addr_of_mut!((*This).jerr));

    // libjpeg.c:160 `This->jerr.error_exit = error_exit_fn;` -- the slot is `void (*)(j_common_ptr)`.
    (*This).jerr.error_exit = Some(error_exit_fn as unsafe extern "C" fn(j_common_ptr));
    (*This).jerr.emit_message =
        Some(emit_message_fn as unsafe extern "C" fn(j_common_ptr, ::core::ffi::c_int) -> ())
            as Option<unsafe extern "C" fn(j_common_ptr, ::core::ffi::c_int) -> ()>;

    (*This).cinfo.err = core::ptr::addr_of_mut!((*This).jerr);

    let mut ctx = jpeg_encoder_initialize_ctx { This, stream };
    let mut hr: HRESULT = 0;
    if wincodecs_jmp_guard(jpeg_encoder_initialize_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        return E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn jpeg_encoder_get_supported_format(
    mut iface: *mut encoder,
    mut pixel_format: *mut GUID,
    mut bpp: *mut DWORD,
    mut indexed: *mut BOOL,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    while !compress_formats[i as usize].guid.is_null() {
        if memcmp(
            compress_formats[i as usize].guid as *const ::core::ffi::c_void,
            pixel_format as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GUID>(),
        ) == 0
        {
            break;
        }
        i += 1;
    }
    if compress_formats[i as usize].guid.is_null() {
        i = 0;
    }
    *pixel_format = *compress_formats[i as usize].guid;
    *bpp = compress_formats[i as usize].bpp as DWORD;
    *indexed = (FALSE as i32);
    return S_OK;
}

#[repr(C)]
struct jpeg_encoder_create_frame_ctx {
    This: *mut jpeg_encoder,
    frame: *const encoder_frame,
}

unsafe extern "C" fn jpeg_encoder_create_frame_guarded(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const jpeg_encoder_create_frame_ctx);
    let This: *mut jpeg_encoder = c.This;
    let frame: *const encoder_frame = c.frame;
    let mut i: core::ffi::c_int;
    // libjpeg.c stores `This->cinfo.client_data = jmpbuf;` before its setjmp (decoder_initialize, encoder_initialize)
    // or after it (create_frame, write_lines, commit_frame). It is done here, first in the guarded body, with the
    // jmp_buf the shim's frame owns.
    (*This).cinfo.client_data = jmpbuf;


    i = 0;
    while !compress_formats[i as usize].guid.is_null() {
        if memcmp(
            compress_formats[i as usize].guid as *const core::ffi::c_void,
            &raw const (*frame).pixel_format as *const core::ffi::c_void,
            core::mem::size_of::<GUID>(),
        ) == 0
        {
            break;
        }
        i += 1;
    }
    (*This).format = &raw const compress_formats[i as usize] as *const jpeg_compress_format;

    (*This).cinfo.image_width = (*frame).width as JDIMENSION;
    (*This).cinfo.image_height = (*frame).height as JDIMENSION;
    (*This).cinfo.input_components = (*(*This).format).num_components;
    (*This).cinfo.in_color_space = (*(*This).format).color_space;

    jpeg_set_defaults(&raw mut (*This).cinfo);

    if (*frame).dpix != 0.0f64 && (*frame).dpiy != 0.0f64 {
        (*This).cinfo.density_unit = 1 as UINT8; /* dots per inch */
        (*This).cinfo.X_density = (*frame).dpix as UINT16;
        (*This).cinfo.Y_density = (*frame).dpiy as UINT16;
    }

    jpeg_start_compress(&raw mut (*This).cinfo, TRUE as boolean);

    return S_OK;
}

// libjpeg.c:500-537. Guarded region: libjpeg.c:506 `if (setjmp(jmpbuf)) return E_FAIL;` through the function end.
unsafe extern "C" fn jpeg_encoder_create_frame(iface: *mut encoder, frame: *const encoder_frame) -> HRESULT {
    let This: *mut jpeg_encoder = impl_from_encoder(iface);

    (*This).encoder_frame = *frame;

    let mut ctx = jpeg_encoder_create_frame_ctx { This, frame };
    let mut hr: HRESULT = 0;
    if wincodecs_jmp_guard(jpeg_encoder_create_frame_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        return E_FAIL;
    }
    return hr;
}

#[repr(C)]
struct jpeg_encoder_write_lines_ctx {
    This: *mut jpeg_encoder,
    data: *mut BYTE,
    line_count: DWORD,
    stride: DWORD,
    swapped_data: *mut *mut BYTE,
}

unsafe extern "C" fn jpeg_encoder_write_lines_guarded(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const jpeg_encoder_write_lines_ctx);
    let This: *mut jpeg_encoder = c.This;
    let data: *mut BYTE = c.data;
    let line_count: DWORD = c.line_count;
    let stride: DWORD = c.stride;
    let mut line: UINT;
    let mut row_size: core::ffi::c_int;
    let mut current_row: *mut BYTE = core::ptr::null_mut();
    // libjpeg.c stores `This->cinfo.client_data = jmpbuf;` before its setjmp (decoder_initialize, encoder_initialize)
    // or after it (create_frame, write_lines, commit_frame). It is done here, first in the guarded body, with the
    // jmp_buf the shim's frame owns.
    (*This).cinfo.client_data = jmpbuf;


    row_size = ((((*(*This).format).bpp / 8) as UINT)
        .wrapping_mul((*This).encoder_frame.width)) as core::ffi::c_int;

    if (*(*This).format).swap_rgb != 0 {
        (*c.swapped_data) = malloc(row_size as usize) as *mut BYTE;
        if (*c.swapped_data).is_null() {
            return E_OUTOFMEMORY;
        }
    }

    line = 0;
    while line < line_count {
        if (*(*This).format).swap_rgb != 0 {
            let mut x: UINT;

            memcpy(
                (*c.swapped_data) as *mut core::ffi::c_void,
                data.add(stride.wrapping_mul(line) as usize) as *const core::ffi::c_void,
                row_size as usize,
            );

            x = 0;
            while x < (*This).encoder_frame.width {
                let mut b: BYTE;

                b = *(*c.swapped_data).add(x.wrapping_mul(3) as usize);
                *(*c.swapped_data).add(x.wrapping_mul(3) as usize) =
                    *(*c.swapped_data).add(
                        x.wrapping_mul(3)
                            .wrapping_add(2) as usize,
                    );
                *(*c.swapped_data).add(
                    x.wrapping_mul(3)
                        .wrapping_add(2) as usize,
                ) = b;
                x = x.wrapping_add(1);
            }

            current_row = (*c.swapped_data);
        } else {
            current_row = data.add(stride.wrapping_mul(line) as usize);
        }

        if jpeg_write_scanlines(
            core::ptr::addr_of_mut!((*This).cinfo),
            core::ptr::addr_of_mut!(current_row),
            1,
        ) == 0
        {
            ERR!("failed writing scanlines\n");
            free((*c.swapped_data) as *mut core::ffi::c_void);
            return E_FAIL;
        }

        line = line.wrapping_add(1);
    }

    free((*c.swapped_data) as *mut core::ffi::c_void);

    return S_OK;
}

// libjpeg.c:539-598. Guarded region: libjpeg.c:548 `if (setjmp(jmpbuf)) { free(swapped_data); return E_FAIL; }` through the function end.
// swapped_data is passed by pointer: the error path frees whatever the body last malloc'd.
unsafe extern "C" fn jpeg_encoder_write_lines(
    iface: *mut encoder,
    data: *mut BYTE,
    line_count: DWORD,
    stride: DWORD,
) -> HRESULT {
    let This: *mut jpeg_encoder = impl_from_encoder(iface);
    let mut swapped_data: *mut BYTE = core::ptr::null_mut();

    let mut ctx = jpeg_encoder_write_lines_ctx {
        This,
        data,
        line_count,
        stride,
        swapped_data: &raw mut swapped_data,
    };
    let mut hr: HRESULT = 0;
    if wincodecs_jmp_guard(jpeg_encoder_write_lines_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        free(swapped_data as *mut core::ffi::c_void);
        return E_FAIL;
    }
    return hr;
}

#[repr(C)]
struct jpeg_encoder_commit_frame_ctx {
    This: *mut jpeg_encoder,
}

unsafe extern "C" fn jpeg_encoder_commit_frame_guarded(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT {
    let c = &*(ctx as *const jpeg_encoder_commit_frame_ctx);
    let This: *mut jpeg_encoder = c.This;
    // libjpeg.c stores `This->cinfo.client_data = jmpbuf;` before its setjmp (decoder_initialize, encoder_initialize)
    // or after it (create_frame, write_lines, commit_frame). It is done here, first in the guarded body, with the
    // jmp_buf the shim's frame owns.
    (*This).cinfo.client_data = jmpbuf;


    jpeg_finish_compress(core::ptr::addr_of_mut!((*This).cinfo));

    return S_OK;
}

// libjpeg.c:600-613. Guarded region: libjpeg.c:605 `if (setjmp(jmpbuf)) return E_FAIL;` through the function end.
unsafe extern "C" fn jpeg_encoder_commit_frame(iface: *mut encoder) -> HRESULT {
    let This: *mut jpeg_encoder = impl_from_encoder(iface);

    let mut ctx = jpeg_encoder_commit_frame_ctx { This };
    let mut hr: HRESULT = 0;
    if wincodecs_jmp_guard(jpeg_encoder_commit_frame_guarded, &raw mut ctx as *mut c_void, &raw mut hr) != 0 {
        return E_FAIL;
    }
    return hr;
}

unsafe extern "C" fn jpeg_encoder_commit_file(iface: *mut encoder) -> HRESULT {
    S_OK
}

unsafe extern "C" fn jpeg_encoder_destroy(iface: *mut encoder) {
    let This: *mut jpeg_encoder = impl_from_encoder(iface);
    if (*This).cinfo_initialized != 0 {
        jpeg_destroy_compress(core::ptr::addr_of_mut!((*This).cinfo));
    }
    free(This as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn jpeg_encoder_create(info: *mut encoder_info, result: *mut *mut encoder) -> HRESULT {
    let mut This: *mut jpeg_encoder = core::ptr::null_mut::<jpeg_encoder>();

    This = malloc(core::mem::size_of::<jpeg_encoder>() as size_t) as *mut jpeg_encoder;
    if This.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    (*This).encoder.vtable = core::ptr::addr_of!(jpeg_encoder_vtable);
    (*This).stream = core::ptr::null_mut::<IStream>();
    (*This).cinfo_initialized = FALSE as BOOL;
    *result = core::ptr::addr_of_mut!((*This).encoder);

    (*info).flags = ENCODER_FLAGS_SUPPORTS_METADATA as DWORD;
    (*info).container_format = GUID_ContainerFormatJpeg;
    (*info).clsid = CLSID_WICJpegEncoder;
    (*info).encoder_options[0 as usize] = ENCODER_OPTION_IMAGE_QUALITY as DWORD;
    (*info).encoder_options[1 as usize] = ENCODER_OPTION_BITMAP_TRANSFORM as DWORD;
    (*info).encoder_options[2 as usize] = ENCODER_OPTION_LUMINANCE as DWORD;
    (*info).encoder_options[3 as usize] = ENCODER_OPTION_CHROMINANCE as DWORD;
    (*info).encoder_options[4 as usize] = ENCODER_OPTION_YCRCB_SUBSAMPLING as DWORD;
    (*info).encoder_options[5 as usize] = ENCODER_OPTION_SUPPRESS_APP0 as DWORD;
    (*info).encoder_options[6 as usize] = ENCODER_OPTION_END as DWORD;

    return S_OK as HRESULT;
}
