use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut tiff_decoder_vtable: decoder_funcs = unsafe {
    decoder_funcs {
        initialize: Some(
            tiff_decoder_initialize
                as unsafe extern "C" fn(*mut decoder, *mut IStream, *mut decoder_stat) -> HRESULT,
        ),
        get_frame_info: Some(
            tiff_decoder_get_frame_info
                as unsafe extern "C" fn(*mut decoder, UINT, *mut decoder_frame) -> HRESULT,
        ),
        copy_pixels: Some(
            tiff_decoder_copy_pixels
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
            tiff_decoder_get_metadata_blocks
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    *mut UINT,
                    *mut *mut decoder_block,
                ) -> HRESULT,
        ),
        get_color_context: Some(
            tiff_decoder_get_color_context
                as unsafe extern "C" fn(
                    *mut decoder,
                    UINT,
                    UINT,
                    *mut *mut BYTE,
                    *mut DWORD,
                ) -> HRESULT,
        ),
        destroy: Some(tiff_decoder_destroy as unsafe extern "C" fn(*mut decoder) -> ()),
    }
};

static mut formats: [tiff_encode_format; 14] = unsafe {
    [
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat24bppBGR,
            photometric: 2 as ::core::ffi::c_int,
            bps: 8 as ::core::ffi::c_int,
            samples: 3 as ::core::ffi::c_int,
            bpp: 24 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 1 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat24bppRGB,
            photometric: 2 as ::core::ffi::c_int,
            bps: 8 as ::core::ffi::c_int,
            samples: 3 as ::core::ffi::c_int,
            bpp: 24 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormatBlackWhite,
            photometric: 1 as ::core::ffi::c_int,
            bps: 1 as ::core::ffi::c_int,
            samples: 1 as ::core::ffi::c_int,
            bpp: 1 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat4bppGray,
            photometric: 1 as ::core::ffi::c_int,
            bps: 4 as ::core::ffi::c_int,
            samples: 1 as ::core::ffi::c_int,
            bpp: 4 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat8bppGray,
            photometric: 1 as ::core::ffi::c_int,
            bps: 8 as ::core::ffi::c_int,
            samples: 1 as ::core::ffi::c_int,
            bpp: 8 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat32bppBGRA,
            photometric: 2 as ::core::ffi::c_int,
            bps: 8 as ::core::ffi::c_int,
            samples: 4 as ::core::ffi::c_int,
            bpp: 32 as ::core::ffi::c_int,
            extra_sample: 1 as ::core::ffi::c_int,
            extra_sample_type: 2 as ::core::ffi::c_int,
            reverse_bgr: 1 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat32bppPBGRA,
            photometric: 2 as ::core::ffi::c_int,
            bps: 8 as ::core::ffi::c_int,
            samples: 4 as ::core::ffi::c_int,
            bpp: 32 as ::core::ffi::c_int,
            extra_sample: 1 as ::core::ffi::c_int,
            extra_sample_type: 1 as ::core::ffi::c_int,
            reverse_bgr: 1 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat48bppRGB,
            photometric: 2 as ::core::ffi::c_int,
            bps: 16 as ::core::ffi::c_int,
            samples: 3 as ::core::ffi::c_int,
            bpp: 48 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat64bppRGBA,
            photometric: 2 as ::core::ffi::c_int,
            bps: 16 as ::core::ffi::c_int,
            samples: 4 as ::core::ffi::c_int,
            bpp: 64 as ::core::ffi::c_int,
            extra_sample: 1 as ::core::ffi::c_int,
            extra_sample_type: 2 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat64bppPRGBA,
            photometric: 2 as ::core::ffi::c_int,
            bps: 16 as ::core::ffi::c_int,
            samples: 4 as ::core::ffi::c_int,
            bpp: 64 as ::core::ffi::c_int,
            extra_sample: 1 as ::core::ffi::c_int,
            extra_sample_type: 1 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 0,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat1bppIndexed,
            photometric: 3 as ::core::ffi::c_int,
            bps: 1 as ::core::ffi::c_int,
            samples: 1 as ::core::ffi::c_int,
            bpp: 1 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 1 as ::core::ffi::c_int,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat4bppIndexed,
            photometric: 3 as ::core::ffi::c_int,
            bps: 4 as ::core::ffi::c_int,
            samples: 1 as ::core::ffi::c_int,
            bpp: 4 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 1 as ::core::ffi::c_int,
        },
        tiff_encode_format {
            guid: &raw const GUID_WICPixelFormat8bppIndexed,
            photometric: 3 as ::core::ffi::c_int,
            bps: 8 as ::core::ffi::c_int,
            samples: 1 as ::core::ffi::c_int,
            bpp: 8 as ::core::ffi::c_int,
            extra_sample: 0 as ::core::ffi::c_int,
            extra_sample_type: 0 as ::core::ffi::c_int,
            reverse_bgr: 0 as ::core::ffi::c_int,
            indexed: 1 as ::core::ffi::c_int,
        },
        tiff_encode_format {
            guid: ::core::ptr::null::<WICPixelFormatGUID>(),
            photometric: 0,
            bps: 0,
            samples: 0,
            bpp: 0,
            extra_sample: 0,
            extra_sample_type: 0,
            reverse_bgr: 0,
            indexed: 0,
        },
    ]
};

static mut tiff_encoder_vtable: encoder_funcs = unsafe {
    encoder_funcs {
        initialize: Some(
            tiff_encoder_initialize as unsafe extern "C" fn(*mut encoder, *mut IStream) -> HRESULT,
        ),
        get_supported_format: Some(
            tiff_encoder_get_supported_format
                as unsafe extern "C" fn(*mut encoder, *mut GUID, *mut DWORD, *mut BOOL) -> HRESULT,
        ),
        create_frame: Some(
            tiff_encoder_create_frame
                as unsafe extern "C" fn(*mut encoder, *const encoder_frame) -> HRESULT,
        ),
        write_lines: Some(
            tiff_encoder_write_lines
                as unsafe extern "C" fn(*mut encoder, *mut BYTE, DWORD, DWORD) -> HRESULT,
        ),
        commit_frame: Some(
            tiff_encoder_commit_frame as unsafe extern "C" fn(*mut encoder) -> HRESULT,
        ),
        commit_file: Some(
            tiff_encoder_commit_file as unsafe extern "C" fn(*mut encoder) -> HRESULT,
        ),
        destroy: Some(tiff_encoder_destroy as unsafe extern "C" fn(*mut encoder) -> ()),
    }
};

#[repr(C)]
pub struct tiff_decode_info {
    pub frame: decoder_frame,
    pub bps: i32,
    pub samples: i32,
    pub source_bpp: i32,
    pub planar: i32,
    pub indexed: i32,
    pub reverse_bgr: i32,
    pub invert_grayscale: i32,
    pub tile_width: u32,
    pub tile_height: u32,
    pub tile_stride: u32,
    pub tile_size: u32,
    pub tiled: i32,
    pub tiles_across: u32,
}

#[repr(C)]
pub struct tiff_decoder {
    pub decoder: decoder,
    pub stream: *mut IStream,
    pub tiff: *mut TIFF,
    pub frame_count: DWORD,
    pub cached_frame: DWORD,
    pub cached_decode_info: tiff_decode_info,
    pub cached_tile_x: i32,
    pub cached_tile_y: i32,
    pub cached_tile: *mut BYTE,
}

// tiff_decoder_vtable: defined exactly by c2rust's file-scope data -- do not emit it

#[repr(C)]
pub struct tiff_encode_format {
    pub guid: *const WICPixelFormatGUID,
    pub photometric: i32,
    pub bps: i32,
    pub samples: i32,
    pub bpp: i32,
    pub extra_sample: i32,
    pub extra_sample_type: i32,
    pub reverse_bgr: i32,
    pub indexed: i32,
}

// formats: defined exactly by c2rust's file-scope data -- do not emit it
// (the table body is not present in the supplied C preamble; it must be supplied by the file-scope data pass)

#[repr(C)]
pub struct tiff_encoder {
    pub encoder: encoder,
    pub tiff: *mut TIFF,
    pub format: *const tiff_encode_format,
    pub encoder_frame: encoder_frame,
    pub num_frames: DWORD,
    pub lines_written: DWORD,
}

// tiff_encoder_vtable: defined exactly by c2rust's file-scope data -- do not emit it

const WICPersistOptionLittleEndian: u32 = 0x0; // WICPersistOptionLittleEndian
pub const WICPersistOptionBigEndian: u32 = 0x1; // WICPersistOptionBigEndian
const WICPersistOptionNoCacheStream: u32 = 0x4; // WICPersistOptionNoCacheStream

unsafe extern "C" fn tiff_error_handler(module: *const i8, format: *const i8, args: va_list) {}

unsafe extern "C" fn tiff_warning_handler(
    module: *const i8,
    format: *const i8,
    args: va_list,
) {}

unsafe extern "C" fn tiff_stream_read(client_data: thandle_t, data: tdata_t, size: tsize_t) -> tsize_t {
    let stream: *mut IStream = client_data as *mut IStream;
    let mut bytes_read: ULONG = 0;
    let mut hr: HRESULT = 0;

    hr = stream_read(
        stream,
        data as *mut core::ffi::c_void,
        size as ULONG,
        core::ptr::addr_of_mut!(bytes_read),
    );
    if hr < 0 {
        bytes_read = 0;
    }
    return bytes_read as tsize_t;
}

unsafe extern "C" fn tiff_stream_write(client_data: thandle_t, data: tdata_t, size: tsize_t) -> tsize_t {
    let stream: *mut IStream = client_data as *mut IStream;
    let mut bytes_written: ULONG = 0;
    let mut hr: HRESULT = 0;

    hr = stream_write(stream, data as *const core::ffi::c_void, size as ULONG, core::ptr::addr_of_mut!(bytes_written));
    if hr < 0 {
        bytes_written = 0;
    }
    return bytes_written as tsize_t;
}

unsafe extern "C" fn tiff_stream_seek(client_data: thandle_t, offset: toff_t, whence: ::core::ffi::c_int) -> toff_t {
    let stream: *mut IStream = client_data as *mut IStream;
    let mut origin: DWORD = 0;
    let mut new_position: ULONGLONG = 0;
    let mut hr: HRESULT = 0;

    match (whence) as u32 {
        SEEK_SET => {
            origin = STREAM_SEEK_SET as DWORD;
        }
        SEEK_CUR => {
            origin = STREAM_SEEK_CUR as DWORD;
        }
        SEEK_END => {
            origin = STREAM_SEEK_END as DWORD;
        }
        _ => {
            ERR!("unknown whence value %i\n", whence);
            return -(1 as ::core::ffi::c_int) as toff_t;
        }
    }

    hr = stream_seek(stream, offset as LONGLONG, origin, core::ptr::addr_of_mut!(new_position));
    if hr >= 0 as HRESULT {
        return new_position as toff_t;
    } else {
        return -(1 as ::core::ffi::c_int) as toff_t;
    }
}

unsafe extern "C" fn tiff_stream_close(client_data: thandle_t) -> i32 {
    0
}

unsafe extern "C" fn tiff_stream_size(client_data: thandle_t) -> toff_t {
    let stream: *mut IStream = client_data as *mut IStream;
    let mut size: ULONGLONG = 0;
    let mut hr: HRESULT = 0;

    hr = stream_getsize(stream, core::ptr::addr_of_mut!(size));

    if hr >= 0 {
        return size as toff_t;
    } else {
        return -(1 as ::core::ffi::c_int) as toff_t;
    }
}

unsafe extern "C" fn tiff_stream_map(
    client_data: thandle_t,
    addr: *mut tdata_t,
    size: *mut toff_t,
) -> i32 {
    0
}

unsafe extern "C" fn tiff_stream_unmap(client_data: thandle_t, addr: tdata_t, size: toff_t) {}

unsafe extern "C" fn tiff_open_stream(
    mut stream: *mut IStream,
    mut mode: *const ::core::ffi::c_char,
) -> *mut TIFF {
    stream_seek(
        stream,
        0 as LONGLONG,
        STREAM_SEEK_SET as DWORD,
        ::core::ptr::null_mut::<ULONGLONG>(),
    );
    return TIFFClientOpen(
        b"<IStream object>\0" as *const u8 as *const ::core::ffi::c_char,
        mode,
        stream as thandle_t,
        Some(tiff_stream_read as unsafe extern "C" fn(thandle_t, tdata_t, tsize_t) -> tsize_t),
        Some(tiff_stream_write as unsafe extern "C" fn(thandle_t, tdata_t, tsize_t) -> tsize_t),
        ::core::mem::transmute::<*mut ::core::ffi::c_void, TIFFSeekProc>(::core::mem::transmute::<
            Option<unsafe extern "C" fn(thandle_t, toff_t, ::core::ffi::c_int) -> toff_t>,
            *mut ::core::ffi::c_void,
        >(Some(
            tiff_stream_seek
                as unsafe extern "C" fn(thandle_t, toff_t, ::core::ffi::c_int) -> toff_t,
        ))),
        Some(tiff_stream_close as unsafe extern "C" fn(thandle_t) -> ::core::ffi::c_int),
        ::core::mem::transmute::<*mut ::core::ffi::c_void, TIFFSizeProc>(::core::mem::transmute::<
            Option<unsafe extern "C" fn(thandle_t) -> toff_t>,
            *mut ::core::ffi::c_void,
        >(Some(
            tiff_stream_size as unsafe extern "C" fn(thandle_t) -> toff_t,
        ))),
        ::core::mem::transmute::<*mut ::core::ffi::c_void, TIFFMapFileProc>(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        thandle_t,
                        *mut tdata_t,
                        *mut toff_t,
                    ) -> ::core::ffi::c_int,
                >,
                *mut ::core::ffi::c_void,
            >(Some(
                tiff_stream_map
                    as unsafe extern "C" fn(
                        thandle_t,
                        *mut tdata_t,
                        *mut toff_t,
                    ) -> ::core::ffi::c_int,
            )),
        ),
        ::core::mem::transmute::<*mut ::core::ffi::c_void, TIFFUnmapFileProc>(
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(thandle_t, tdata_t, toff_t) -> ()>,
                *mut ::core::ffi::c_void,
            >(Some(
                tiff_stream_unmap as unsafe extern "C" fn(thandle_t, tdata_t, toff_t) -> (),
            )),
        ),
    );
}

unsafe extern "C" fn impl_from_decoder(iface: *mut decoder) -> *mut tiff_decoder {
    return CONTAINING_RECORD!(iface, tiff_decoder, decoder);
}

unsafe extern "C" fn tiff_get_decode_info(
    tiff: *mut TIFF,
    decode_info: *mut tiff_decode_info,
) -> HRESULT {
    let mut photometric: uint16_t = 0;
    let mut bps: uint16_t = 0;
    let mut samples: uint16_t = 0;
    let mut planar: uint16_t = 0;
    let mut extra_sample_count: uint16_t = 0;
    let mut extra_sample: uint16_t = 0;
    let mut extra_samples: *mut uint16_t = core::ptr::null_mut();
    let mut red: *mut uint16_t = core::ptr::null_mut();
    let mut green: *mut uint16_t = core::ptr::null_mut();
    let mut blue: *mut uint16_t = core::ptr::null_mut();
    let mut resolution_unit: UINT = 0;
    let mut xres: f32 = 0.0;
    let mut yres: f32 = 0.0;
    let mut ret: i32 = 0;
    let mut i: i32 = 0;
    let mut profile: *const BYTE = core::ptr::null();
    let mut len: UINT = 0;

    (*decode_info).indexed = 0;
    (*decode_info).reverse_bgr = 0;
    (*decode_info).invert_grayscale = 0;
    (*decode_info).tiled = 0;
    (*decode_info).source_bpp = 0;

    ret = TIFFGetField(
        tiff,
        TIFFTAG_PHOTOMETRIC as uint32_t,
        core::ptr::addr_of_mut!(photometric),
    );
    if ret == 0 {
        WARN!("missing PhotometricInterpretation tag\n");
        return E_FAIL;
    }

    ret = TIFFGetField(
        tiff,
        TIFFTAG_BITSPERSAMPLE as uint32_t,
        core::ptr::addr_of_mut!(bps),
    );
    if ret == 0 {
        bps = 1;
    }
    (*decode_info).bps = bps as i32;

    ret = TIFFGetField(
        tiff,
        TIFFTAG_SAMPLESPERPIXEL as uint32_t,
        core::ptr::addr_of_mut!(samples),
    );
    if ret == 0 {
        samples = 1;
    }
    (*decode_info).samples = samples as i32;

    if samples as i32 == 1 {
        planar = 1;
    } else {
        ret = TIFFGetField(
            tiff,
            TIFFTAG_PLANARCONFIG as uint32_t,
            core::ptr::addr_of_mut!(planar),
        );
        if ret == 0 {
            planar = 1;
        }
        if planar as i32 != 1 {
            FIXME!("unhandled planar configuration %u\n", planar as i32);
            return E_FAIL;
        }
    }
    (*decode_info).planar = planar as i32;

    let mut grey: i32 = 0;
    match photometric as i32 {
        0 => {
            /* WhiteIsZero */
            (*decode_info).invert_grayscale = 1;
            /* fall through */
            grey = 1;
        }
        1 => {
            /* BlackIsZero */
            grey = 1;
        }
        2 => {
            /* RGB */
            if samples as i32 == 4 {
                ret = TIFFGetField(
                    tiff,
                    TIFFTAG_EXTRASAMPLES as uint32_t,
                    core::ptr::addr_of_mut!(extra_sample_count),
                    core::ptr::addr_of_mut!(extra_samples),
                );
                if ret == 0 {
                    extra_sample_count = 1;
                    extra_sample = 0;
                    extra_samples = core::ptr::addr_of_mut!(extra_sample);
                }
            } else if samples as i32 != 3 {
                return E_FAIL;
            }

            (*decode_info).frame.bpp =
                (max!(bps as i32, 8) * samples as i32) as UINT;
            (*decode_info).source_bpp = bps as i32 * samples as i32;
            match bps as i32 {
                1 | 4 | 8 => {
                    (*decode_info).reverse_bgr = 1;
                    if samples as i32 == 3 {
                        (*decode_info).frame.pixel_format =
                            GUID_WICPixelFormat24bppBGR as CLSID;
                    } else {
                        match *extra_samples.add(0 as usize) as i32 {
                            1 => {
                                (*decode_info).frame.pixel_format =
                                    GUID_WICPixelFormat32bppPBGRA as CLSID;
                            }
                            0 | 2 => {
                                (*decode_info).frame.pixel_format =
                                    GUID_WICPixelFormat32bppBGRA as CLSID;
                            }
                            _ => {
                                FIXME!(
                                    "unhandled extra sample type %i\n",
                                    *extra_samples.add(0 as usize) as i32
                                );
                                return E_FAIL;
                            }
                        }
                    }
                }
                16 => {
                    if samples as i32 == 3 {
                        (*decode_info).frame.pixel_format =
                            GUID_WICPixelFormat48bppRGB as CLSID;
                    } else {
                        match *extra_samples.add(0 as usize) as i32 {
                            1 => {
                                (*decode_info).frame.pixel_format =
                                    GUID_WICPixelFormat64bppPRGBA as CLSID;
                            }
                            0 | 2 => {
                                (*decode_info).frame.pixel_format =
                                    GUID_WICPixelFormat64bppRGBA as CLSID;
                            }
                            _ => {
                                FIXME!(
                                    "unhandled extra sample type %i\n",
                                    *extra_samples.add(0 as usize) as i32
                                );
                                return E_FAIL;
                            }
                        }
                    }
                }
                32 => {
                    if samples as i32 == 3 {
                        (*decode_info).frame.pixel_format =
                            GUID_WICPixelFormat96bppRGBFloat as CLSID;
                    } else {
                        match *extra_samples.add(0 as usize) as i32 {
                            1 => {
                                (*decode_info).frame.pixel_format =
                                    GUID_WICPixelFormat128bppPRGBAFloat as CLSID;
                            }
                            0 | 2 => {
                                (*decode_info).frame.pixel_format =
                                    GUID_WICPixelFormat128bppRGBAFloat as CLSID;
                            }
                            _ => {
                                FIXME!(
                                    "unhandled extra sample type %i\n",
                                    *extra_samples.add(0 as usize) as i32
                                );
                                return E_FAIL;
                            }
                        }
                    }
                }
                _ => {
                    WARN!("unhandled RGB bit count %u\n", bps as i32);
                    return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
                }
            }
        }
        3 => {
            /* RGB Palette */
            if samples as i32 != 1 {
                return E_FAIL;
            }

            (*decode_info).indexed = 1;
            (*decode_info).frame.bpp = bps as UINT;
            match bps as i32 {
                1 => {
                    (*decode_info).frame.pixel_format =
                        GUID_WICPixelFormat1bppIndexed as CLSID;
                }
                2 => {
                    (*decode_info).frame.pixel_format =
                        GUID_WICPixelFormat2bppIndexed as CLSID;
                }
                4 => {
                    (*decode_info).frame.pixel_format =
                        GUID_WICPixelFormat4bppIndexed as CLSID;
                }
                8 => {
                    (*decode_info).frame.pixel_format =
                        GUID_WICPixelFormat8bppIndexed as CLSID;
                }
                _ => {
                    FIXME!("unhandled indexed bit count %u\n", bps as i32);
                    return E_NOTIMPL;
                }
            }
        }
        5 => {
            /* Separated */
            if samples as i32 != 4 {
                return E_FAIL;
            }

            (*decode_info).frame.bpp = (bps as i32 * samples as i32) as UINT;
            match bps as i32 {
                8 => {
                    (*decode_info).frame.pixel_format =
                        GUID_WICPixelFormat32bppCMYK as CLSID;
                }
                16 => {
                    (*decode_info).frame.pixel_format =
                        GUID_WICPixelFormat64bppCMYK as CLSID;
                }
                _ => {
                    WARN!("unhandled Separated bit count %u\n", bps as i32);
                    return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
                }
            }
        }
        /* Transparency mask */
        /* YCbCr */
        /* CIELab */
        4 | 6 | 8 | _ => {
            FIXME!("unhandled PhotometricInterpretation %u\n", photometric as i32);
            return E_FAIL;
        }
    }

    if grey != 0 {
        if samples as i32 == 2 {
            ret = TIFFGetField(
                tiff,
                TIFFTAG_EXTRASAMPLES as uint32_t,
                core::ptr::addr_of_mut!(extra_sample_count),
                core::ptr::addr_of_mut!(extra_samples),
            );
            if ret == 0 {
                extra_sample_count = 1;
                extra_sample = 0;
                extra_samples = core::ptr::addr_of_mut!(extra_sample);
            }
        } else if samples as i32 != 1 {
            return E_FAIL;
        }

        (*decode_info).frame.bpp = (bps as i32 * samples as i32) as UINT;
        (*decode_info).source_bpp = (*decode_info).frame.bpp as i32;
        match bps as i32 {
            1 => {
                if samples as i32 != 1 {
                    return E_FAIL;
                }
                (*decode_info).frame.pixel_format = GUID_WICPixelFormatBlackWhite as CLSID;
            }
            4 => {
                if samples as i32 != 1 {
                    return E_FAIL;
                }
                (*decode_info).frame.pixel_format = GUID_WICPixelFormat4bppGray as CLSID;
            }
            8 => {
                if samples as i32 == 1 {
                    (*decode_info).frame.pixel_format = GUID_WICPixelFormat8bppGray as CLSID;
                } else {
                    (*decode_info).frame.bpp = 32 as UINT;

                    match *extra_samples.add(0 as usize) as i32 {
                        1 => {
                            (*decode_info).frame.pixel_format =
                                GUID_WICPixelFormat32bppPBGRA as CLSID;
                        }
                        0 | 2 => {
                            (*decode_info).frame.pixel_format =
                                GUID_WICPixelFormat32bppBGRA as CLSID;
                        }
                        _ => {
                            FIXME!(
                                "unhandled extra sample type %u\n",
                                *extra_samples.add(0 as usize) as i32
                            );
                            return E_FAIL;
                        }
                    }
                }
            }
            16 => {
                if samples as i32 != 1 {
                    return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
                }
                (*decode_info).frame.pixel_format = GUID_WICPixelFormat16bppGray as CLSID;
            }
            32 => {
                if samples as i32 != 1 {
                    return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
                }
                (*decode_info).frame.pixel_format = GUID_WICPixelFormat32bppGrayFloat as CLSID;
            }
            _ => {
                WARN!("unhandled greyscale bit count %u\n", bps as i32);
                return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
            }
        }
    }

    ret = TIFFGetField(
        tiff,
        TIFFTAG_IMAGEWIDTH as uint32_t,
        core::ptr::addr_of_mut!((*decode_info).frame.width),
    );
    if ret == 0 {
        WARN!("missing image width\n");
        return E_FAIL;
    }

    ret = TIFFGetField(
        tiff,
        TIFFTAG_IMAGELENGTH as uint32_t,
        core::ptr::addr_of_mut!((*decode_info).frame.height),
    );
    if ret == 0 {
        WARN!("missing image length\n");
        return E_FAIL;
    }

    ret = TIFFGetField(
        tiff,
        TIFFTAG_TILEWIDTH as uint32_t,
        core::ptr::addr_of_mut!((*decode_info).tile_width),
    );
    if ret != 0 {
        (*decode_info).tiled = 1;

        ret = TIFFGetField(
            tiff,
            TIFFTAG_TILELENGTH as uint32_t,
            core::ptr::addr_of_mut!((*decode_info).tile_height),
        );
        if ret == 0 {
            WARN!("missing tile height\n");
            return E_FAIL;
        }

        (*decode_info).tile_stride = (*decode_info)
            .frame
            .bpp
            .wrapping_mul((*decode_info).tile_width)
            .wrapping_add(7 as UINT)
            .wrapping_div(8 as UINT);
        (*decode_info).tile_size = (*decode_info)
            .tile_height
            .wrapping_mul((*decode_info).tile_stride);
        (*decode_info).tiles_across = (*decode_info)
            .frame
            .width
            .wrapping_add((*decode_info).tile_width)
            .wrapping_sub(1 as UINT)
            .wrapping_div((*decode_info).tile_width);
    } else {
        ret = TIFFGetField(
            tiff,
            TIFFTAG_ROWSPERSTRIP as uint32_t,
            core::ptr::addr_of_mut!((*decode_info).tile_height),
        );
        if ret != 0 {
            if (*decode_info).tile_height > (*decode_info).frame.height {
                (*decode_info).tile_height = (*decode_info).frame.height;
            }
            (*decode_info).tile_width = (*decode_info).frame.width;
            (*decode_info).tile_stride = (*decode_info)
                .frame
                .bpp
                .wrapping_mul((*decode_info).tile_width)
                .wrapping_add(7 as UINT)
                .wrapping_div(8 as UINT);
            (*decode_info).tile_size = (*decode_info)
                .tile_height
                .wrapping_mul((*decode_info).tile_stride);
        } else {
            /* Some broken TIFF files have a single strip and lack the RowsPerStrip tag */
            (*decode_info).tile_height = (*decode_info).frame.height;
            (*decode_info).tile_width = (*decode_info).frame.width;
            (*decode_info).tile_stride = (*decode_info)
                .frame
                .bpp
                .wrapping_mul((*decode_info).tile_width)
                .wrapping_add(7 as UINT)
                .wrapping_div(8 as UINT);
            (*decode_info).tile_size = (*decode_info)
                .tile_height
                .wrapping_mul((*decode_info).tile_stride);
        }
    }

    resolution_unit = 0 as UINT;
    TIFFGetField(
        tiff,
        TIFFTAG_RESOLUTIONUNIT as uint32_t,
        core::ptr::addr_of_mut!(resolution_unit),
    );

    ret = TIFFGetField(
        tiff,
        TIFFTAG_XRESOLUTION as uint32_t,
        core::ptr::addr_of_mut!(xres),
    );
    if ret == 0 {
        WARN!("missing X resolution\n");
    }
    /* Emulate the behavior of current libtiff versions (libtiff commit a39f6131)
     * yielding 0 instead of INFINITY for IFD_RATIONAL fields with denominator 0. */
    if isfinite!(xres) == 0 {
        xres = 0.0;
    }

    ret = TIFFGetField(
        tiff,
        TIFFTAG_YRESOLUTION as uint32_t,
        core::ptr::addr_of_mut!(yres),
    );
    if ret == 0 {
        WARN!("missing Y resolution\n");
    }
    if isfinite!(yres) == 0 {
        yres = 0.0;
    }

    if xres == 0.0 || yres == 0.0 {
        (*decode_info).frame.dpiy = 96.0;
        (*decode_info).frame.dpix = (*decode_info).frame.dpiy;
    } else {
        match resolution_unit {
            0 | 1 | 2 => {
                /* Not set / Relative measurements / Inch */
                (*decode_info).frame.dpix = xres as f64;
                (*decode_info).frame.dpiy = yres as f64;
            }
            3 => {
                /* Centimeter */
                (*decode_info).frame.dpix = xres as f64 * 2.54;
                (*decode_info).frame.dpiy = yres as f64 * 2.54;
            }
            _ => {
                FIXME!("unknown resolution unit %i\n", resolution_unit as i32);
                /* fall through */
                (*decode_info).frame.dpix = xres as f64;
                (*decode_info).frame.dpiy = yres as f64;
            }
        }
    }

    if (*decode_info).indexed != 0
        && TIFFGetField(
            tiff,
            TIFFTAG_COLORMAP as uint32_t,
            core::ptr::addr_of_mut!(red),
            core::ptr::addr_of_mut!(green),
            core::ptr::addr_of_mut!(blue),
        ) != 0
    {
        (*decode_info).frame.num_colors = (1 << (*decode_info).bps) as DWORD;
        i = 0;
        while (i as DWORD) < (*decode_info).frame.num_colors {
            (*decode_info).frame.palette[i as usize] = (0xff000000 as u32
                | ((((*red.offset(i as isize)) as u32) << (8 as u32))
                    & (0xff0000 as u32))
                | (((*green.offset(i as isize)) as u32) & (0xff00 as u32))
                | ((((*blue.offset(i as isize)) as u32) >> (8 as u32))
                    & (0xff as u32)))
                as WICColor;
            i += 1;
        }
    } else {
        (*decode_info).frame.num_colors = 0 as DWORD;
    }

    if TIFFGetField(
        tiff,
        TIFFTAG_ICCPROFILE as uint32_t,
        core::ptr::addr_of_mut!(len),
        core::ptr::addr_of_mut!(profile),
    ) != 0
    {
        (*decode_info).frame.num_color_contexts = 1 as DWORD;
    } else {
        (*decode_info).frame.num_color_contexts = 0 as DWORD;
    }

    return S_OK;
}

unsafe extern "C" fn tiff_decoder_initialize(iface: *mut decoder, stream: *mut IStream, st: *mut decoder_stat) -> HRESULT {
    let This: *mut tiff_decoder = impl_from_decoder(iface);
    let mut hr: HRESULT;

    (*This).tiff = tiff_open_stream(stream, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    if (*This).tiff.is_null() {
        return E_FAIL;
    }

    (*This).frame_count = TIFFNumberOfDirectories((*This).tiff) as DWORD;
    (*This).cached_frame = 0 as DWORD;
    hr = tiff_get_decode_info((*This).tiff, core::ptr::addr_of_mut!((*This).cached_decode_info));
    'fail: {
        if hr < 0 as HRESULT {
            break 'fail;
        }

        (*st).frame_count = (*This).frame_count as UINT;
        (*st).flags = (WICBitmapDecoderCapabilityCanDecodeAllImages as ::core::ffi::c_int
            | WICBitmapDecoderCapabilityCanDecodeSomeImages as ::core::ffi::c_int
            | WICBitmapDecoderCapabilityCanEnumerateMetadata as ::core::ffi::c_int) as DWORD;
        return S_OK;
    }

    // fail:
    TIFFClose((*This).tiff);
    (*This).tiff = core::ptr::null_mut();
    return hr;
}

unsafe extern "C" fn tiff_decoder_select_frame(This: *mut tiff_decoder, frame: DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut prev_tile_size: UINT;
    let mut res: ::core::ffi::c_int;

    if frame >= (*This).frame_count {
        return E_INVALIDARG;
    }

    if (*This).cached_frame == frame {
        return S_OK;
    }

    prev_tile_size = if !(*This).cached_tile.is_null() {
        (*This).cached_decode_info.tile_size
    } else {
        0 as UINT
    };

    res = TIFFSetDirectory((*This).tiff, frame as tdir_t);
    if res == 0 {
        return E_INVALIDARG;
    }

    hr = tiff_get_decode_info((*This).tiff, &raw mut (*This).cached_decode_info);

    (*This).cached_tile_x = -(1 as INT);

    if hr >= 0 {
        (*This).cached_frame = frame;
        if (*This).cached_decode_info.tile_size > prev_tile_size {
            free((*This).cached_tile as *mut ::core::ffi::c_void);
            (*This).cached_tile = ::core::ptr::null_mut::<BYTE>();
        }
    } else {
        /* Set an invalid value to ensure we'll refresh cached_decode_info before using it. */
        (*This).cached_frame = (*This).frame_count;
        free((*This).cached_tile as *mut ::core::ffi::c_void);
        (*This).cached_tile = ::core::ptr::null_mut::<BYTE>();
    }

    return hr;
}

unsafe extern "C" fn tiff_decoder_get_frame_info(iface: *mut decoder, frame: UINT, info: *mut decoder_frame) -> HRESULT {
    let This: *mut tiff_decoder = impl_from_decoder(iface);
    let mut hr: HRESULT;

    hr = tiff_decoder_select_frame(This, frame as DWORD);
    if ((hr) >= 0)
    {
        *info = (*This).cached_decode_info.frame;
    }

    return hr;
}

unsafe extern "C" fn tiff_decoder_read_tile(
    mut This: *mut tiff_decoder,
    mut tile_x: UINT,
    mut tile_y: UINT,
) -> HRESULT {
    let mut ret: tsize_t = 0;
    let mut swap_bytes: ::core::ffi::c_int = 0;
    let mut info: *mut tiff_decode_info = core::ptr::addr_of_mut!((*This).cached_decode_info);

    swap_bytes = TIFFIsByteSwapped((*This).tiff);

    if (*info).tiled != 0 {
        ret = TIFFReadEncodedTile(
            (*This).tiff,
            tile_x.wrapping_add(tile_y.wrapping_mul((*info).tiles_across)) as uint32_t,
            (*This).cached_tile as *mut ::core::ffi::c_void,
            (*info).tile_size as tmsize_t,
        ) as tsize_t;
    } else {
        ret = TIFFReadEncodedStrip(
            (*This).tiff,
            tile_y as uint32_t,
            (*This).cached_tile as *mut ::core::ffi::c_void,
            (*info).tile_size as tmsize_t,
        ) as tsize_t;
    }

    if ret == -1 {
        return E_FAIL;
    }

    /* 3bps RGB */
    if (*info).source_bpp == 3
        && (*info).samples == 3
        && (*info).frame.bpp == 24
    {
        let mut srcdata: *mut BYTE = core::ptr::null_mut();
        let mut src: *mut BYTE = core::ptr::null_mut();
        let mut dst: *mut BYTE = core::ptr::null_mut();
        let mut x: DWORD = 0;
        let mut y: DWORD = 0;
        let mut count: DWORD = 0;
        let mut width_bytes: DWORD = (*info)
            .tile_width
            .wrapping_mul(3)
            .wrapping_add(7)
            .wrapping_div(8) as DWORD;

        count = width_bytes.wrapping_mul((*info).tile_height);

        srcdata = malloc(count as size_t) as *mut BYTE;
        if srcdata.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            srcdata as *mut ::core::ffi::c_void,
            (*This).cached_tile as *const ::core::ffi::c_void,
            count as size_t,
        );

        y = 0;
        while y < (*info).tile_height {
            src = srcdata.offset(y.wrapping_mul(width_bytes) as isize);
            dst = (*This)
                .cached_tile
                .offset(y.wrapping_mul((*info).tile_width).wrapping_mul(3) as isize);

            x = 0;
            while x < (*info).tile_width {
                *dst.offset(2 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x80) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                *dst.offset(1 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x40) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                *dst.offset(0 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x20) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                if x.wrapping_add(1) < (*info).tile_width {
                    *dst.offset(5 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x10) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(4 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x08) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(3 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x04) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                if x.wrapping_add(2) < (*info).tile_width {
                    *dst.offset(8 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x02) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(7 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x01) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(6 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x80) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                if x.wrapping_add(3) < (*info).tile_width {
                    *dst.offset(11 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x40) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(10 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x20) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(9 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x10) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                if x.wrapping_add(4) < (*info).tile_width {
                    *dst.offset(14 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x08) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(13 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x04) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(12 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x02) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                if x.wrapping_add(5) < (*info).tile_width {
                    *dst.offset(17 as isize) = (if (*src.offset(1 as isize) as ::core::ffi::c_int & 0x01) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(16 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x80) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(15 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x40) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                if x.wrapping_add(6) < (*info).tile_width {
                    *dst.offset(20 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x20) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(19 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x10) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(18 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x08) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                if x.wrapping_add(7) < (*info).tile_width {
                    *dst.offset(23 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x04) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(22 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x02) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(21 as isize) = (if (*src.offset(2 as isize) as ::core::ffi::c_int & 0x01) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                }
                src = src.offset(3 as isize);
                dst = dst.offset(24 as isize);
                x = x.wrapping_add(8);
            }
            y = y.wrapping_add(1);
        }

        free(srcdata as *mut ::core::ffi::c_void);
    }
    /* 12bps RGB */
    else if (*info).source_bpp == 12
        && (*info).samples == 3
        && (*info).frame.bpp == 24
    {
        let mut srcdata: *mut BYTE = core::ptr::null_mut();
        let mut src: *mut BYTE = core::ptr::null_mut();
        let mut dst: *mut BYTE = core::ptr::null_mut();
        let mut x: DWORD = 0;
        let mut y: DWORD = 0;
        let mut count: DWORD = 0;
        let mut width_bytes: DWORD = (*info)
            .tile_width
            .wrapping_mul(12)
            .wrapping_add(7)
            .wrapping_div(8) as DWORD;

        count = width_bytes.wrapping_mul((*info).tile_height);

        srcdata = malloc(count as size_t) as *mut BYTE;
        if srcdata.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            srcdata as *mut ::core::ffi::c_void,
            (*This).cached_tile as *const ::core::ffi::c_void,
            count as size_t,
        );

        y = 0;
        while y < (*info).tile_height {
            src = srcdata.offset(y.wrapping_mul(width_bytes) as isize);
            dst = (*This)
                .cached_tile
                .offset(y.wrapping_mul((*info).tile_width).wrapping_mul(3) as isize);

            x = 0;
            while x < (*info).tile_width {
                *dst.offset(0 as isize) = (((*src.offset(1 as isize) as ::core::ffi::c_int & 0xf0) >> 4) * 17) as BYTE; /* B */
                *dst.offset(1 as isize) = ((*src.offset(0 as isize) as ::core::ffi::c_int & 0x0f) * 17) as BYTE; /* G */
                *dst.offset(2 as isize) = (((*src.offset(0 as isize) as ::core::ffi::c_int & 0xf0) >> 4) * 17) as BYTE; /* R */
                if x.wrapping_add(1) < (*info).tile_width {
                    *dst.offset(5 as isize) = ((*src.offset(1 as isize) as ::core::ffi::c_int & 0x0f) * 17) as BYTE; /* B */
                    *dst.offset(4 as isize) = (((*src.offset(2 as isize) as ::core::ffi::c_int & 0xf0) >> 4) * 17) as BYTE; /* G */
                    *dst.offset(3 as isize) = ((*src.offset(2 as isize) as ::core::ffi::c_int & 0x0f) * 17) as BYTE; /* R */
                }
                src = src.offset(3 as isize);
                dst = dst.offset(6 as isize);
                x = x.wrapping_add(2);
            }
            y = y.wrapping_add(1);
        }

        free(srcdata as *mut ::core::ffi::c_void);
    }
    /* 4bps RGBA */
    else if (*info).source_bpp == 4
        && (*info).samples == 4
        && (*info).frame.bpp == 32
    {
        let mut srcdata: *mut BYTE = core::ptr::null_mut();
        let mut src: *mut BYTE = core::ptr::null_mut();
        let mut dst: *mut BYTE = core::ptr::null_mut();
        let mut x: DWORD = 0;
        let mut y: DWORD = 0;
        let mut count: DWORD = 0;
        let mut width_bytes: DWORD = (*info)
            .tile_width
            .wrapping_mul(3)
            .wrapping_add(7)
            .wrapping_div(8) as DWORD;

        count = width_bytes.wrapping_mul((*info).tile_height);

        srcdata = malloc(count as size_t) as *mut BYTE;
        if srcdata.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            srcdata as *mut ::core::ffi::c_void,
            (*This).cached_tile as *const ::core::ffi::c_void,
            count as size_t,
        );

        y = 0;
        while y < (*info).tile_height {
            src = srcdata.offset(y.wrapping_mul(width_bytes) as isize);
            dst = (*This)
                .cached_tile
                .offset(y.wrapping_mul((*info).tile_width).wrapping_mul(4) as isize);

            /* 1 source byte expands to 2 BGRA samples */

            x = 0;
            while x < (*info).tile_width {
                *dst.offset(0 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x20) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                *dst.offset(1 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x40) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                *dst.offset(2 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x80) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                *dst.offset(3 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x10) != 0 { 0xff } else { 0 }) as BYTE; /* A */
                if x.wrapping_add(1) < (*info).tile_width {
                    *dst.offset(4 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x02) != 0 { 0xff } else { 0 }) as BYTE; /* B */
                    *dst.offset(5 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x04) != 0 { 0xff } else { 0 }) as BYTE; /* G */
                    *dst.offset(6 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x08) != 0 { 0xff } else { 0 }) as BYTE; /* R */
                    *dst.offset(7 as isize) = (if (*src.offset(0 as isize) as ::core::ffi::c_int & 0x01) != 0 { 0xff } else { 0 }) as BYTE; /* A */
                }
                src = src.offset(1);
                dst = dst.offset(8 as isize);
                x = x.wrapping_add(2);
            }
            y = y.wrapping_add(1);
        }

        free(srcdata as *mut ::core::ffi::c_void);
    }
    /* 16bps RGBA */
    else if (*info).source_bpp == 16
        && (*info).samples == 4
        && (*info).frame.bpp == 32
    {
        let mut srcdata: *mut BYTE = core::ptr::null_mut();
        let mut src: *mut BYTE = core::ptr::null_mut();
        let mut dst: *mut BYTE = core::ptr::null_mut();
        let mut x: DWORD = 0;
        let mut y: DWORD = 0;
        let mut count: DWORD = 0;
        let mut width_bytes: DWORD = (*info)
            .tile_width
            .wrapping_mul(12)
            .wrapping_add(7)
            .wrapping_div(8) as DWORD;

        count = width_bytes.wrapping_mul((*info).tile_height);

        srcdata = malloc(count as size_t) as *mut BYTE;
        if srcdata.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            srcdata as *mut ::core::ffi::c_void,
            (*This).cached_tile as *const ::core::ffi::c_void,
            count as size_t,
        );

        y = 0;
        while y < (*info).tile_height {
            src = srcdata.offset(y.wrapping_mul(width_bytes) as isize);
            dst = (*This)
                .cached_tile
                .offset(y.wrapping_mul((*info).tile_width).wrapping_mul(4) as isize);

            x = 0;
            while x < (*info).tile_width {
                *dst.offset(0 as isize) = (((*src.offset(1 as isize) as ::core::ffi::c_int & 0xf0) >> 4) * 17) as BYTE; /* B */
                *dst.offset(1 as isize) = ((*src.offset(0 as isize) as ::core::ffi::c_int & 0x0f) * 17) as BYTE; /* G */
                *dst.offset(2 as isize) = (((*src.offset(0 as isize) as ::core::ffi::c_int & 0xf0) >> 4) * 17) as BYTE; /* R */
                *dst.offset(3 as isize) = ((*src.offset(1 as isize) as ::core::ffi::c_int & 0x0f) * 17) as BYTE; /* A */
                src = src.offset(2 as isize);
                dst = dst.offset(4 as isize);
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }

        free(srcdata as *mut ::core::ffi::c_void);
    }
    /* 8bpp grayscale with extra alpha */
    else if (*info).source_bpp == 16
        && (*info).samples == 2
        && (*info).frame.bpp == 32
    {
        let mut src: *mut BYTE = core::ptr::null_mut();
        let mut dst: *mut DWORD = core::ptr::null_mut();
        let mut count: DWORD = (*info).tile_width.wrapping_mul((*info).tile_height) as DWORD;

        src = (*This)
            .cached_tile
            .offset(
                (*info)
                    .tile_width
                    .wrapping_mul((*info).tile_height)
                    .wrapping_mul(2) as isize,
            )
            .offset(-(2 as isize));
        dst = (*This)
            .cached_tile
            .offset(((*info).tile_size as isize).wrapping_sub(0) as isize)
            .offset(-(4 as isize)) as *mut DWORD;

        while count != 0 {
            count = count.wrapping_sub(1);
            *dst = ((*src.offset(0 as isize) as ::core::ffi::c_int)
                | ((*src.offset(0 as isize) as ::core::ffi::c_int) << 8)
                | ((*src.offset(0 as isize) as ::core::ffi::c_int) << 16)
                | ((*src.offset(1 as isize) as ::core::ffi::c_int) << 24))
                as DWORD;
            dst = dst.offset(-1);
            src = src.offset(-(2 as isize));
        }
    }

    if (*info).reverse_bgr != 0 {
        if (*info).bps == 8 {
            let mut sample_count: UINT = (*info).samples as UINT;

            reverse_bgr8(
                sample_count,
                (*This).cached_tile as LPBYTE,
                (*info).tile_width,
                (*info).tile_height,
                (*info).tile_width.wrapping_mul(sample_count) as INT,
            );
        }
    }

    if swap_bytes != 0 && (*info).bps > 8 {
        let mut row: UINT = 0;
        let mut i: UINT = 0;
        let mut samples_per_row: UINT = 0;
        let mut sample: *mut BYTE = core::ptr::null_mut();
        let mut temp: BYTE = 0;

        samples_per_row = (*info).tile_width.wrapping_mul((*info).samples as UINT);

        match (*info).bps {
            16 => {
                row = 0;
                while row < (*info).tile_height {
                    sample = (*This)
                        .cached_tile
                        .offset(row.wrapping_mul((*info).tile_stride) as isize);
                    i = 0;
                    while i < samples_per_row {
                        temp = *sample.offset(1 as isize);
                        *sample.offset(1 as isize) =
                            *sample.offset(0 as isize);
                        *sample.offset(0 as isize) = temp;
                        sample = sample.offset(2 as isize);
                        i = i.wrapping_add(1);
                    }
                    row = row.wrapping_add(1);
                }
            }
            _ => {
                ERR!("unhandled bps for byte swap %u\n", (*info).bps);
                return E_FAIL;
            }
        }
    }

    if (*info).invert_grayscale != 0 {
        let mut byte: *mut BYTE = core::ptr::null_mut();
        let mut end: *mut BYTE = core::ptr::null_mut();

        if (*info).samples != 1 {
            ERR!("cannot invert grayscale image with %u samples\n", (*info).samples);
            return E_FAIL;
        }

        end = (*This).cached_tile.offset((*info).tile_size as isize);

        byte = (*This).cached_tile;
        while byte != end {
            *byte = !(*byte);
            byte = byte.offset(1);
        }
    }

    (*This).cached_tile_x = tile_x as INT;
    (*This).cached_tile_y = tile_y as INT;

    return S_OK;
}

unsafe extern "C" fn tiff_decoder_copy_pixels(
    iface: *mut decoder,
    frame: UINT,
    prc: *const WICRect,
    stride: UINT,
    buffersize: UINT,
    buffer: *mut BYTE,
) -> HRESULT {
    let This: *mut tiff_decoder = impl_from_decoder(iface);
    let mut hr: HRESULT = 0;
    let mut min_tile_x: UINT = 0;
    let mut max_tile_x: UINT = 0;
    let mut min_tile_y: UINT = 0;
    let mut max_tile_y: UINT = 0;
    let mut tile_x: UINT = 0;
    let mut tile_y: UINT = 0;
    let mut dst_tilepos: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut rc: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let info: *mut tiff_decode_info = core::ptr::addr_of_mut!((*This).cached_decode_info);

    hr = tiff_decoder_select_frame(This, frame as DWORD);
    if hr < (0 as HRESULT) {
        return hr;
    }

    if (*This).cached_tile.is_null() {
        (*This).cached_tile = malloc((*info).tile_size as size_t) as *mut BYTE;
        if (*This).cached_tile.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    min_tile_x = ((*prc).X as UINT).wrapping_div((*info).tile_width);
    min_tile_y = ((*prc).Y as UINT).wrapping_div((*info).tile_height);
    max_tile_x = (((*prc).X as UINT)
        .wrapping_add((*prc).Width as UINT)
        .wrapping_sub(1 as UINT))
        .wrapping_div((*info).tile_width);
    max_tile_y = (((*prc).Y as UINT)
        .wrapping_add((*prc).Height as UINT)
        .wrapping_sub(1 as UINT))
        .wrapping_div((*info).tile_height);

    tile_x = min_tile_x;
    while tile_x <= max_tile_x {
        tile_y = min_tile_y;
        while tile_y <= max_tile_y {
            if tile_x != (*This).cached_tile_x as UINT || tile_y != (*This).cached_tile_y as UINT {
                hr = tiff_decoder_read_tile(This, tile_x, tile_y);
            }

            if hr >= (0 as HRESULT) {
                if ((*prc).X as UINT) < tile_x.wrapping_mul((*info).tile_width) {
                    rc.X = 0 as INT;
                } else {
                    rc.X = ((*prc).X as UINT).wrapping_sub(tile_x.wrapping_mul((*info).tile_width))
                        as INT;
                }

                if ((*prc).Y as UINT) < tile_y.wrapping_mul((*info).tile_height) {
                    rc.Y = 0 as INT;
                } else {
                    rc.Y = ((*prc).Y as UINT).wrapping_sub(tile_y.wrapping_mul((*info).tile_height))
                        as INT;
                }

                if ((*prc).X as UINT).wrapping_add((*prc).Width as UINT)
                    > tile_x
                        .wrapping_add(1 as UINT)
                        .wrapping_mul((*info).tile_width)
                {
                    rc.Width = (*info).tile_width.wrapping_sub(rc.X as UINT) as INT;
                } else if ((*prc).X as UINT) < tile_x.wrapping_mul((*info).tile_width) {
                    rc.Width = (((*prc).Width as UINT).wrapping_add((*prc).X as UINT))
                        .wrapping_sub(tile_x.wrapping_mul((*info).tile_width))
                        as INT;
                } else {
                    rc.Width = (*prc).Width;
                }

                if ((*prc).Y as UINT).wrapping_add((*prc).Height as UINT)
                    > tile_y
                        .wrapping_add(1 as UINT)
                        .wrapping_mul((*info).tile_height)
                {
                    rc.Height = (*info).tile_height.wrapping_sub(rc.Y as UINT) as INT;
                } else if ((*prc).Y as UINT) < tile_y.wrapping_mul((*info).tile_height) {
                    rc.Height = (((*prc).Height as UINT).wrapping_add((*prc).Y as UINT))
                        .wrapping_sub(tile_y.wrapping_mul((*info).tile_height))
                        as INT;
                } else {
                    rc.Height = (*prc).Height;
                }

                dst_tilepos = buffer
                    .offset(
                        stride.wrapping_mul(
                            (rc.Y as UINT)
                                .wrapping_add(tile_y.wrapping_mul((*info).tile_height))
                                .wrapping_sub((*prc).Y as UINT),
                        ) as isize,
                    )
                    .offset(
                        (*info)
                            .frame
                            .bpp
                            .wrapping_mul(
                                (rc.X as UINT)
                                    .wrapping_add(tile_x.wrapping_mul((*info).tile_width))
                                    .wrapping_sub((*prc).X as UINT),
                            )
                            .wrapping_add(7 as UINT)
                            .wrapping_div(8 as UINT) as isize,
                    );

                hr = copy_pixels(
                    (*info).frame.bpp,
                    (*This).cached_tile,
                    (*info).tile_width,
                    (*info).tile_height,
                    (*info).tile_stride as INT,
                    core::ptr::addr_of_mut!(rc),
                    stride,
                    buffersize,
                    dst_tilepos,
                );
            }

            if hr < (0 as HRESULT) {
                TRACE!("<-- 0x%lx\n", hr);
                return hr;
            }

            tile_y = tile_y.wrapping_add(1);
        }
        tile_x = tile_x.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn tiff_decoder_get_color_context(
    mut iface: *mut decoder,
    mut frame: UINT,
    mut num: UINT,
    mut data: *mut *mut BYTE,
    mut datasize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut tiff_decoder = impl_from_decoder(iface);
    let mut profile: *const BYTE = core::ptr::null::<BYTE>();
    let mut len: UINT = 0;
    let mut hr: HRESULT = 0;

    hr = tiff_decoder_select_frame(This, frame as DWORD);
    if hr < 0 {
        return hr;
    }

    if TIFFGetField(
        (*This).tiff,
        TIFFTAG_ICCPROFILE as uint32_t,
        core::ptr::addr_of_mut!(len),
        core::ptr::addr_of_mut!(profile),
    ) == 0
    {
        return E_UNEXPECTED;
    }

    *datasize = len as DWORD;
    *data = malloc(len as usize) as *mut BYTE;
    if (*data).is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy(
        *data as *mut core::ffi::c_void,
        profile as *const core::ffi::c_void,
        len as usize,
    );

    return S_OK;
}

unsafe extern "C" fn tiff_decoder_get_metadata_blocks(
    iface: *mut decoder,
    frame: UINT,
    count: *mut UINT,
    blocks: *mut *mut decoder_block,
) -> HRESULT {
    let This: *mut tiff_decoder = impl_from_decoder(iface);
    let mut hr: HRESULT;
    let mut byte_swapped: BOOL;
    let mut result: decoder_block = core::mem::zeroed();

    hr = tiff_decoder_select_frame(This, frame as DWORD);
    if hr < 0 {
        return hr;
    }

    *count = 1;

    result.offset = TIFFCurrentDirOffset((*This).tiff) as ULONGLONG;
    result.length = 0;

    byte_swapped = TIFFIsByteSwapped((*This).tiff) as BOOL;
    if cfg!(target_endian = "big") {
        result.options = (if byte_swapped != 0 {
            WICPersistOptionLittleEndian
        } else {
            WICPersistOptionBigEndian
        }) as DWORD;
    } else {
        result.options = (if byte_swapped != 0 {
            WICPersistOptionBigEndian
        } else {
            WICPersistOptionLittleEndian
        }) as DWORD;
    }
    result.options |= (WICPersistOptionNoCacheStream | DECODER_BLOCK_FULL_STREAM | DECODER_BLOCK_READER_CLSID) as DWORD;
    result.reader_clsid = CLSID_WICIfdMetadataReader;

    *blocks = malloc(core::mem::size_of::<decoder_block>() as size_t) as *mut decoder_block;
    **blocks = result;

    return S_OK;
}

unsafe extern "C" fn tiff_decoder_destroy(iface: *mut decoder) {
    let mut This: *mut tiff_decoder = impl_from_decoder(iface);
    if !(*This).tiff.is_null() {
        TIFFClose((*This).tiff);
    }
    free((*This).cached_tile as *mut ::core::ffi::c_void);
    free(This as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn tiff_decoder_create(info: *mut decoder_info, result: *mut *mut decoder) -> HRESULT {
    let mut This: *mut tiff_decoder = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<tiff_decoder>()) as *mut tiff_decoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).decoder.vtable = core::ptr::addr_of!(tiff_decoder_vtable);
    (*This).tiff = core::ptr::null_mut();
    (*This).cached_tile = core::ptr::null_mut();
    (*This).cached_tile_x = -1;
    *result = core::ptr::addr_of_mut!((*This).decoder);

    (*info).container_format = GUID_ContainerFormatTiff;
    (*info).block_format = GUID_ContainerFormatTiff;
    (*info).clsid = CLSID_WICTiffDecoder;

    TIFFSetErrorHandler(Some(tiff_error_handler));
    TIFFSetWarningHandler(Some(tiff_warning_handler));
    return S_OK;
}

unsafe extern "C" fn impl_from_encoder(mut iface: *mut encoder) -> *mut tiff_encoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(tiff_encoder, encoder)) as *mut tiff_encoder;
}

unsafe extern "C" fn tiff_encoder_initialize(mut iface: *mut encoder, mut stream: *mut IStream) -> HRESULT {
    let mut This: *mut tiff_encoder = impl_from_encoder(iface);
    let mut tiff: *mut TIFF = core::ptr::null_mut::<TIFF>();

    tiff = tiff_open_stream(stream, b"w\0".as_ptr() as *const i8);

    if tiff.is_null() {
        return E_FAIL;
    }

    (*This).tiff = tiff;

    return S_OK;
}

unsafe extern "C" fn tiff_encoder_get_supported_format(
    iface: *mut encoder,
    pixel_format: *mut GUID,
    bpp: *mut DWORD,
    indexed: *mut BOOL,
) -> HRESULT {
    let mut i: ::core::ffi::c_int;

    if IsEqualGUID!(pixel_format, core::ptr::addr_of!(GUID_WICPixelFormat2bppIndexed)) != false {
        *pixel_format = GUID_WICPixelFormat4bppIndexed;
    }

    i = 0;
    while !formats[i as usize].guid.is_null() {
        if IsEqualGUID!(formats[i as usize].guid, pixel_format) != false {
            break;
        }
        i += 1;
    }

    if formats[i as usize].guid.is_null() {
        i = 0;
    }

    *pixel_format = *formats[i as usize].guid;
    *bpp = formats[i as usize].bpp as DWORD;
    *indexed = formats[i as usize].indexed as BOOL;

    return S_OK;
}

unsafe extern "C" fn tiff_encoder_create_frame(
    mut iface: *mut encoder,
    mut frame: *const encoder_frame,
) -> HRESULT {
    let mut This: *mut tiff_encoder = impl_from_encoder(iface);
    let mut i: ::core::ffi::c_int = 0;

    if (*This).num_frames != 0 as DWORD {
        TIFFWriteDirectory((*This).tiff);
    }

    (*This).num_frames = (*This).num_frames.wrapping_add(1);
    (*This).lines_written = 0 as DWORD;
    (*This).encoder_frame = *frame;

    i = 0 as ::core::ffi::c_int;
    while !formats[i as usize].guid.is_null() {
        if IsEqualGUID!(
            formats[i as usize].guid,
            &raw const (*frame).pixel_format,
        ) != false
        {
            break;
        }
        i += 1;
    }

    (*This).format = &raw const formats[i as usize];

    TIFFSetField(
        (*This).tiff,
        TIFFTAG_PHOTOMETRIC as uint32_t,
        (*(*This).format).photometric as uint16_t as ::core::ffi::c_int,
    );
    TIFFSetField(
        (*This).tiff,
        TIFFTAG_PLANARCONFIG as uint32_t,
        1 as uint16_t as ::core::ffi::c_int,
    );
    TIFFSetField(
        (*This).tiff,
        TIFFTAG_BITSPERSAMPLE as uint32_t,
        (*(*This).format).bps as uint16_t as ::core::ffi::c_int,
    );
    TIFFSetField(
        (*This).tiff,
        TIFFTAG_SAMPLESPERPIXEL as uint32_t,
        (*(*This).format).samples as uint16_t as ::core::ffi::c_int,
    );

    if (*(*This).format).extra_sample != 0 {
        let mut extra_samples: uint16_t = 0;
        extra_samples = (*(*This).format).extra_sample_type as uint16_t;

        TIFFSetField(
            (*This).tiff,
            TIFFTAG_EXTRASAMPLES as uint32_t,
            1 as uint16_t as ::core::ffi::c_int,
            &raw mut extra_samples,
        );
    }

    TIFFSetField(
        (*This).tiff,
        TIFFTAG_IMAGEWIDTH as uint32_t,
        (*frame).width as uint32_t,
    );
    TIFFSetField(
        (*This).tiff,
        TIFFTAG_IMAGELENGTH as uint32_t,
        (*frame).height as uint32_t,
    );

    if (*frame).dpix != 0.0f64 && (*frame).dpiy != 0.0f64 {
        TIFFSetField(
            (*This).tiff,
            TIFFTAG_RESOLUTIONUNIT as uint32_t,
            2 as uint16_t as ::core::ffi::c_int,
        ); /* Inch */
        TIFFSetField(
            (*This).tiff,
            TIFFTAG_XRESOLUTION as uint32_t,
            (*frame).dpix as ::core::ffi::c_float as ::core::ffi::c_double,
        );
        TIFFSetField(
            (*This).tiff,
            TIFFTAG_YRESOLUTION as uint32_t,
            (*frame).dpiy as ::core::ffi::c_float as ::core::ffi::c_double,
        );
    }

    if (*(*This).format).bpp <= 8 as ::core::ffi::c_int
        && (*frame).num_colors != 0
        && (*(*This).format).indexed != 0
    {
        let mut red: [uint16_t; 256] = [0; 256];
        let mut green: [uint16_t; 256] = [0; 256];
        let mut blue: [uint16_t; 256] = [0; 256];
        let mut i: UINT = 0;

        i = 0 as UINT;
        while i < (*frame).num_colors {
            red[i as usize] = (((*frame).palette[i as usize] >> 8)
                & 0xff00 as WICColor) as uint16_t;
            green[i as usize] = (((*frame).palette[i as usize])
                & 0xff00 as WICColor) as uint16_t;
            blue[i as usize] = ((((*frame).palette[i as usize]) << 8)
                & 0xff00 as WICColor) as uint16_t;
            i = i.wrapping_add(1);
        }

        TIFFSetField(
            (*This).tiff,
            TIFFTAG_COLORMAP as uint32_t,
            &raw mut red as *mut uint16_t,
            &raw mut green as *mut uint16_t,
            &raw mut blue as *mut uint16_t,
        );
    }

    return S_OK as HRESULT;
}

unsafe extern "C" fn tiff_encoder_write_lines(
    mut iface: *mut encoder,
    mut data: *mut BYTE,
    mut line_count: DWORD,
    mut stride: DWORD,
) -> HRESULT {
    let mut This: *mut tiff_encoder = impl_from_encoder(iface);
    let mut row_data: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut swapped_data: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut line_size: UINT = 0;
    line_size = (*This)
        .encoder_frame
        .width
        .wrapping_mul((*(*This).format).bpp as UINT)
        .wrapping_add(7 as UINT)
        .wrapping_div(8 as UINT);
    if (*(*This).format).reverse_bgr != 0 {
        swapped_data = malloc(line_size as size_t) as *mut BYTE;
        if swapped_data.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    i = 0 as UINT;
    while (i as DWORD) < line_count {
        row_data = data.offset((i as DWORD).wrapping_mul(stride) as isize);
        if (*(*This).format).reverse_bgr != 0
            && (*(*This).format).bps == 8 as ::core::ffi::c_int
        {
            memcpy(
                swapped_data as *mut ::core::ffi::c_void,
                row_data as *const ::core::ffi::c_void,
                line_size as size_t,
            );
            j = 0 as UINT;
            while j < line_size {
                let mut temp: BYTE = 0;
                temp = *swapped_data.offset(j as isize);
                *swapped_data.offset(j as isize) =
                    *swapped_data.offset(j.wrapping_add(2 as UINT) as isize);
                *swapped_data.offset(j.wrapping_add(2 as UINT) as isize) = temp;
                j = j.wrapping_add((*(*This).format).samples as UINT);
            }
            row_data = swapped_data;
        }
        TIFFWriteScanline(
            (*This).tiff,
            row_data as *mut ::core::ffi::c_void,
            (i as DWORD).wrapping_add((*This).lines_written) as uint32_t,
            0 as uint16_t,
        );
        i = i.wrapping_add(1);
    }
    (*This).lines_written = (*This).lines_written.wrapping_add(line_count);
    return S_OK;
}

unsafe extern "C" fn tiff_encoder_commit_frame(iface: *mut encoder) -> HRESULT {
    S_OK
}

unsafe extern "C" fn tiff_encoder_commit_file(iface: *mut encoder) -> HRESULT {
    let This: *mut tiff_encoder = impl_from_encoder(iface);

    TIFFClose((*This).tiff);
    (*This).tiff = core::ptr::null_mut();

    return S_OK;
}

unsafe extern "C" fn tiff_encoder_destroy(iface: *mut encoder) {
    let This: *mut tiff_encoder = impl_from_encoder(iface);

    if !(*This).tiff.is_null() {
        TIFFClose((*This).tiff);
    }
    free(This as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn tiff_encoder_create(info: *mut encoder_info, result: *mut *mut encoder) -> HRESULT {
    let mut This: *mut tiff_encoder = core::ptr::null_mut::<tiff_encoder>();

    This = malloc(core::mem::size_of::<tiff_encoder>() as size_t) as *mut tiff_encoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).encoder.vtable = core::ptr::addr_of!(tiff_encoder_vtable);
    (*This).tiff = core::ptr::null_mut::<TIFF>();
    (*This).num_frames = 0 as DWORD;

    (*info).flags = (ENCODER_FLAGS_MULTI_FRAME | ENCODER_FLAGS_SUPPORTS_METADATA) as DWORD;
    (*info).container_format = GUID_ContainerFormatTiff;
    (*info).clsid = CLSID_WICTiffEncoder as CLSID;
    (*info).encoder_options[0 as usize] = ENCODER_OPTION_COMPRESSION_METHOD as DWORD;
    (*info).encoder_options[1 as usize] = ENCODER_OPTION_COMPRESSION_QUALITY as DWORD;
    (*info).encoder_options[2 as usize] = ENCODER_OPTION_END as DWORD;

    *result = core::ptr::addr_of_mut!((*This).encoder);

    TIFFSetErrorHandler(Some(
        tiff_error_handler,
    ));
    TIFFSetWarningHandler(Some(
        tiff_warning_handler,
    ));
    return S_OK;
}
