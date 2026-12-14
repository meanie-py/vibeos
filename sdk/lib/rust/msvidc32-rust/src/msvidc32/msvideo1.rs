use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut MSVIDC32_hModule: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// WINE_DEFAULT_DEBUG_CHANNEL(msvidc32): debug-channel macro, no Rust declaration emitted.

pub const CRAM_MAGIC: u32 = 0x4D41_5243; // mmioFOURCC('C','R','A','M')

pub const MSVC_MAGIC: u32 = 0x4356_534D; // mmioFOURCC('M','S','V','C')

pub const WHAM_MAGIC: u32 = 0x4D41_4857; // mmioFOURCC('W','H','A','M')

pub const PALETTE_COUNT: i32 = 256;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Msvideo1Context {
    pub dwMagic: DWORD,
    pub depth: i32,
}

unsafe extern "C" fn get_stride(width: ::core::ffi::c_int, depth: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((depth * width + 31) >> 3) & !3;
}

unsafe extern "C" fn msvideo1_decode_8bit(
    width: c_int,
    height: c_int,
    buf: *const u8,
    buf_size: c_int,
    pixels: *mut u8,
    stride: c_int,
) {
    let mut block_ptr: c_int = 0;
    let mut pixel_ptr: c_int = 0;
    let mut total_blocks: c_int = 0;
    let mut pixel_x: c_int = 0;
    let mut pixel_y: c_int = 0;
    let mut block_x: c_int = 0;
    let mut block_y: c_int = 0;
    let mut blocks_wide: c_int = 0;
    let mut blocks_high: c_int = 0;
    let mut block_inc: c_int = 0;
    let mut row_dec: c_int = 0;

    let mut stream_ptr: c_int = 0;
    let mut byte_a: u8 = 0;
    let mut byte_b: u8 = 0;
    let mut flags: u16 = 0;
    let mut skip_blocks: c_int = 0;
    let mut colors: [u8; 8] = [0; 8];

    stream_ptr = 0;
    skip_blocks = 0;
    blocks_wide = width / 4;
    blocks_high = height / 4;
    total_blocks = blocks_wide * blocks_high;
    block_inc = 4;
    if false {
        row_dec = stride + 4;
    } else {
        row_dec = -(stride - 4);
    }

    block_y = blocks_high;
    while block_y > 0 {
        if false {
            block_ptr = ((block_y * 4) - 1) * stride;
        } else {
            block_ptr = ((blocks_high - block_y) * 4) * stride;
        }
        block_x = blocks_wide;
        while block_x > 0 {
            if skip_blocks != 0 {
                block_ptr += block_inc;
                skip_blocks -= 1;
                total_blocks -= 1;
            } else {
                pixel_ptr = block_ptr;

                if stream_ptr + 2 > buf_size {
                    WARN!(
                        "stream_ptr out of bounds (%d >= %d)\n",
                        stream_ptr + 2,
                        buf_size
                    );
                    return;
                }
                byte_a = *buf.offset(stream_ptr as isize);
                stream_ptr += 1;
                byte_b = *buf.offset(stream_ptr as isize);
                stream_ptr += 1;

                if (byte_a as c_int) == 0
                    && (byte_b as c_int) == 0
                    && total_blocks == 0
                {
                    return;
                } else if ((byte_b as c_int) & 0xFC) == 0x84 {
                    skip_blocks = ((((byte_b as c_int) - 0x84)
                        << 8)
                        + (byte_a as c_int))
                        - 1;
                } else if (byte_b as c_int) < 0x80 {
                    flags = (((byte_b as c_int) << 8)
                        | (byte_a as c_int)) as u16;

                    if stream_ptr + 2 > buf_size {
                        WARN!(
                            "stream_ptr out of bounds (%d >= %d)\n",
                            stream_ptr + 2,
                            buf_size
                        );
                        return;
                    }
                    colors[0 as usize] = *buf.offset(stream_ptr as isize);
                    stream_ptr += 1;
                    colors[1 as usize] = *buf.offset(stream_ptr as isize);
                    stream_ptr += 1;

                    pixel_y = 0;
                    while pixel_y < 4 {
                        pixel_x = 0;
                        while pixel_x < 4 {
                            *pixels.offset(pixel_ptr as isize) = colors[((flags & 0x1)
                                ^ 1)
                                as usize];
                            pixel_ptr += 1;
                            pixel_x += 1;
                            flags >>= 1;
                        }
                        pixel_ptr -= row_dec;
                        pixel_y += 1;
                    }
                } else if (byte_b as c_int) >= 0x90 {
                    flags = (((byte_b as c_int) << 8)
                        | (byte_a as c_int)) as u16;

                    if stream_ptr + 8 > buf_size {
                        WARN!(
                            "stream_ptr out of bounds (%d >= %d)\n",
                            stream_ptr + 8,
                            buf_size
                        );
                        return;
                    }
                    memcpy(
                        core::ptr::addr_of_mut!(colors) as *mut c_void,
                        buf.offset(stream_ptr as isize) as *const c_void,
                        8 as usize,
                    );
                    stream_ptr += 8;

                    pixel_y = 0;
                    while pixel_y < 4 {
                        pixel_x = 0;
                        while pixel_x < 4 {
                            *pixels.offset(pixel_ptr as isize) = colors[(((pixel_y & 0x2)
                                << 1)
                                + (pixel_x & 0x2)
                                + (((flags as c_int) & 0x1)
                                    ^ 1))
                                as usize];
                            pixel_ptr += 1;
                            pixel_x += 1;
                            flags >>= 1;
                        }
                        pixel_ptr -= row_dec;
                        pixel_y += 1;
                    }
                } else {
                    colors[0 as usize] = byte_a;

                    pixel_y = 0;
                    while pixel_y < 4 {
                        pixel_x = 0;
                        while pixel_x < 4 {
                            *pixels.offset(pixel_ptr as isize) =
                                colors[0 as usize];
                            pixel_ptr += 1;
                            pixel_x += 1;
                        }
                        pixel_ptr -= row_dec;
                        pixel_y += 1;
                    }
                }

                block_ptr += block_inc;
                total_blocks -= 1;
            }
            block_x -= 1;
        }
        block_y -= 1;
    }
}

unsafe extern "C" fn msvideo1_decode_16bit(
    width: ::core::ffi::c_int,
    height: ::core::ffi::c_int,
    buf: *const ::core::ffi::c_uchar,
    buf_size: ::core::ffi::c_int,
    pixels: *mut ::core::ffi::c_ushort,
    stride: ::core::ffi::c_int,
) {
    let mut block_ptr: ::core::ffi::c_int = 0;
    let mut pixel_ptr: ::core::ffi::c_int = 0;
    let mut total_blocks: ::core::ffi::c_int = 0;
    let mut pixel_x: ::core::ffi::c_int = 0;
    let mut pixel_y: ::core::ffi::c_int = 0;
    let mut block_x: ::core::ffi::c_int = 0;
    let mut block_y: ::core::ffi::c_int = 0;
    let mut blocks_wide: ::core::ffi::c_int = 0;
    let mut blocks_high: ::core::ffi::c_int = 0;
    let mut block_inc: ::core::ffi::c_int = 0;
    let mut row_dec: ::core::ffi::c_int = 0;
    let mut stream_ptr: ::core::ffi::c_int = 0;
    let mut byte_a: ::core::ffi::c_uchar = 0;
    let mut byte_b: ::core::ffi::c_uchar = 0;
    let mut flags: ::core::ffi::c_ushort = 0;
    let mut skip_blocks: ::core::ffi::c_int = 0;
    let mut colors: [::core::ffi::c_ushort; 8] =
        [0; 8];

    stream_ptr = 0;
    skip_blocks = 0;
    blocks_wide = width / 4;
    blocks_high = height / 4;
    total_blocks = blocks_wide * blocks_high;
    block_inc = 4;
    if false {
        row_dec = stride + 4;
    } else {
        row_dec = -(stride - 4);
    }

    block_y = blocks_high;
    while block_y > 0 {
        if false {
            block_ptr = ((block_y * 4) - 1) * stride;
        } else {
            block_ptr = ((blocks_high - block_y) * 4) * stride;
        }

        block_x = blocks_wide;
        while block_x > 0 {
            'block_body: {
                /* check if this block should be skipped */
                if skip_blocks != 0 {
                    block_ptr += block_inc;
                    skip_blocks -= 1;
                    total_blocks -= 1;
                    break 'block_body;
                }

                pixel_ptr = block_ptr;

                /* get the next two bytes in the encoded data stream */
                if stream_ptr + 2 > buf_size {
                    WARN!(
                        "stream_ptr out of bounds (%d >= %d)\n",
                        stream_ptr + 2,
                        buf_size
                    );
                    return;
                }
                byte_a = *buf.offset(stream_ptr as isize);
                stream_ptr += 1;
                byte_b = *buf.offset(stream_ptr as isize);
                stream_ptr += 1;

                /* check if the decode is finished */
                if (byte_a as ::core::ffi::c_int == 0)
                    && (byte_b as ::core::ffi::c_int == 0)
                    && (total_blocks == 0)
                {
                    return;
                } else if ((byte_b as ::core::ffi::c_int) & 0xFC)
                    == 0x84
                {
                    /* skip code, but don't count the current block */
                    skip_blocks = ((((byte_b as ::core::ffi::c_int) - 0x84)
                        << 8)
                        + (byte_a as ::core::ffi::c_int))
                        - 1;
                } else if (byte_b as ::core::ffi::c_int) < 0x80 {
                    /* 2- or 8-color encoding modes */
                    flags = ((((byte_b as ::core::ffi::c_int) << 8)
                        | (byte_a as ::core::ffi::c_int)))
                        as ::core::ffi::c_ushort;

                    if stream_ptr + 4 > buf_size {
                        WARN!(
                            "stream_ptr out of bounds (%d >= %d)\n",
                            stream_ptr + 4,
                            buf_size
                        );
                        return;
                    }
                    colors[0 as usize] = ((((*buf
                        .offset((stream_ptr + 1) as isize))
                        as ::core::ffi::c_int)
                        << 8)
                        | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                        as ::core::ffi::c_ushort;
                    stream_ptr += 2;
                    colors[1 as usize] = ((((*buf
                        .offset((stream_ptr + 1) as isize))
                        as ::core::ffi::c_int)
                        << 8)
                        | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                        as ::core::ffi::c_ushort;
                    stream_ptr += 2;

                    if ((colors[0 as usize] as ::core::ffi::c_int)
                        & 0x8000)
                        != 0
                    {
                        /* 8-color encoding */
                        if stream_ptr + 12 > buf_size {
                            WARN!(
                                "stream_ptr out of bounds (%d >= %d)\n",
                                stream_ptr + 12,
                                buf_size
                            );
                            return;
                        }
                        colors[2 as usize] = ((((*buf
                            .offset((stream_ptr + 1) as isize))
                            as ::core::ffi::c_int)
                            << 8)
                            | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                            as ::core::ffi::c_ushort;
                        stream_ptr += 2;
                        colors[3 as usize] = ((((*buf
                            .offset((stream_ptr + 1) as isize))
                            as ::core::ffi::c_int)
                            << 8)
                            | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                            as ::core::ffi::c_ushort;
                        stream_ptr += 2;
                        colors[4 as usize] = ((((*buf
                            .offset((stream_ptr + 1) as isize))
                            as ::core::ffi::c_int)
                            << 8)
                            | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                            as ::core::ffi::c_ushort;
                        stream_ptr += 2;
                        colors[5 as usize] = ((((*buf
                            .offset((stream_ptr + 1) as isize))
                            as ::core::ffi::c_int)
                            << 8)
                            | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                            as ::core::ffi::c_ushort;
                        stream_ptr += 2;
                        colors[6 as usize] = ((((*buf
                            .offset((stream_ptr + 1) as isize))
                            as ::core::ffi::c_int)
                            << 8)
                            | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                            as ::core::ffi::c_ushort;
                        stream_ptr += 2;
                        colors[7 as usize] = ((((*buf
                            .offset((stream_ptr + 1) as isize))
                            as ::core::ffi::c_int)
                            << 8)
                            | ((*buf.offset(stream_ptr as isize)) as ::core::ffi::c_int))
                            as ::core::ffi::c_ushort;
                        stream_ptr += 2;

                        pixel_y = 0;
                        while pixel_y < 4 {
                            pixel_x = 0;
                            while pixel_x < 4 {
                                let fresh_p = pixel_ptr;
                                pixel_ptr += 1;
                                *pixels.offset(fresh_p as isize) = colors[(((pixel_y
                                    & 0x2)
                                    << 1)
                                    + (pixel_x & 0x2)
                                    + (((flags as ::core::ffi::c_int) & 0x1)
                                        ^ 1))
                                    as usize];
                                pixel_x += 1;
                                flags = (((flags as ::core::ffi::c_int)
                                    >> 1))
                                    as ::core::ffi::c_ushort;
                            }
                            pixel_ptr -= row_dec;
                            pixel_y += 1;
                        }
                    } else {
                        /* 2-color encoding */
                        pixel_y = 0;
                        while pixel_y < 4 {
                            pixel_x = 0;
                            while pixel_x < 4 {
                                let fresh_p = pixel_ptr;
                                pixel_ptr += 1;
                                *pixels.offset(fresh_p as isize) = colors[(((flags
                                    as ::core::ffi::c_int)
                                    & 0x1)
                                    ^ 1)
                                    as usize];
                                pixel_x += 1;
                                flags = (((flags as ::core::ffi::c_int)
                                    >> 1))
                                    as ::core::ffi::c_ushort;
                            }
                            pixel_ptr -= row_dec;
                            pixel_y += 1;
                        }
                    }
                } else {
                    /* otherwise, it's a 1-color block */
                    colors[0 as usize] = ((((byte_b as ::core::ffi::c_int)
                        << 8)
                        | (byte_a as ::core::ffi::c_int)))
                        as ::core::ffi::c_ushort;

                    pixel_y = 0;
                    while pixel_y < 4 {
                        pixel_x = 0;
                        while pixel_x < 4 {
                            let fresh_p = pixel_ptr;
                            pixel_ptr += 1;
                            *pixels.offset(fresh_p as isize) =
                                colors[0 as usize];
                            pixel_x += 1;
                        }
                        pixel_ptr -= row_dec;
                        pixel_y += 1;
                    }
                }

                block_ptr += block_inc;
                total_blocks -= 1;
            }
            block_x -= 1;
        }
        block_y -= 1;
    }
}

unsafe extern "C" fn CRAM_DecompressQuery(
    info: *mut Msvideo1Context,
    in_: LPBITMAPINFO,
    out: LPBITMAPINFO,
) -> LRESULT {
    if info.is_null() || (*info).dwMagic != CRAM_MAGIC {
        return ICERR_BADPARAM as LRESULT;
    }

    if ((*in_).bmiHeader.biCompression != CRAM_MAGIC)
        && ((*in_).bmiHeader.biCompression != MSVC_MAGIC)
        && ((*in_).bmiHeader.biCompression != WHAM_MAGIC)
    {
        return ICERR_BADFORMAT as LRESULT;
    }

    if ((*in_).bmiHeader.biBitCount != 16)
        && ((*in_).bmiHeader.biBitCount != 8)
    {
        return ICERR_BADFORMAT as LRESULT;
    }

    /* output must be same dimensions as input */
    if !out.is_null() {
        if ((*in_).bmiHeader.biBitCount != (*out).bmiHeader.biBitCount)
            && (((*in_).bmiHeader.biBitCount != 16)
                || ((*out).bmiHeader.biBitCount != 24))
        {
            return ICERR_BADFORMAT as LRESULT;
        }

        if ((*in_).bmiHeader.biPlanes != (*out).bmiHeader.biPlanes)
            || ((*in_).bmiHeader.biHeight != (*out).bmiHeader.biHeight)
            || ((*in_).bmiHeader.biWidth != (*out).bmiHeader.biWidth)
        {
            return ICERR_BADFORMAT as LRESULT;
        }
    }

    return ICERR_OK as LRESULT;
}

unsafe extern "C" fn CRAM_DecompressGetFormat(
    mut info: *mut Msvideo1Context,
    mut in_0: LPBITMAPINFO,
    mut out: LPBITMAPINFO,
) -> LRESULT {
    let mut size: DWORD = 0;
    TRACE!(
        "ICM_DECOMPRESS_GETFORMAT %p %p %p\n",
        info,
        in_0,
        out
    );
    if info.is_null() || (*info).dwMagic != CRAM_MAGIC as DWORD {
        return ICERR_BADPARAM as LRESULT;
    }
    size = (*in_0).bmiHeader.biSize;
    if ((*in_0).bmiHeader.biBitCount as i32) <= (8 as i32) {
        size = size.wrapping_add(
            ((*in_0).bmiHeader.biClrUsed as DWORD)
                .wrapping_mul(core::mem::size_of::<RGBQUAD>() as DWORD),
        );
    }
    if ((*in_0).bmiHeader.biBitCount as i32) != (8 as i32)
        && ((*in_0).bmiHeader.biBitCount as i32) != (16 as i32)
    {
        return ICERR_BADFORMAT as LRESULT;
    }
    if !out.is_null() {
        memcpy(
            out as *mut core::ffi::c_void,
            in_0 as *const core::ffi::c_void,
            size as usize,
        );
        (*out).bmiHeader.biWidth = (*in_0).bmiHeader.biWidth & !(1 as LONG);
        (*out).bmiHeader.biHeight = (*in_0).bmiHeader.biHeight & !(1 as LONG);
        (*out).bmiHeader.biCompression = BI_RGB as DWORD;
        (*out).bmiHeader.biSizeImage = ((*in_0).bmiHeader.biHeight
            * get_stride(
                (*out).bmiHeader.biWidth as i32,
                (*out).bmiHeader.biBitCount as i32,
            ) as LONG) as DWORD;
        return ICERR_OK as LRESULT;
    }
    return size as LRESULT;
}

unsafe extern "C" fn CRAM_DecompressBegin(info: *mut Msvideo1Context, in_0: LPBITMAPINFO, out: LPBITMAPINFO) -> LRESULT {
    TRACE!("ICM_DECOMPRESS_BEGIN %p %p %p\n", info, in_0, out);

    if info.is_null() || (*info).dwMagic != CRAM_MAGIC {
        return ICERR_BADPARAM as LRESULT;
    }

    TRACE!("bitmap is %d bpp\n", (*in_0).bmiHeader.biBitCount as i32);

    if (*in_0).bmiHeader.biBitCount as i32 == 8 {
        (*info).depth = 8;
    } else if (*in_0).bmiHeader.biBitCount as i32 == 16 {
        (*info).depth = 16;
    } else {
        (*info).depth = 0;
        FIXME!("Unsupported output format %i\n", (*in_0).bmiHeader.biBitCount as i32);
    }

    return ICERR_OK as LRESULT;
}

unsafe extern "C" fn convert_depth(
    mut input: *mut ::core::ffi::c_char,
    mut depth_in: ::core::ffi::c_int,
    mut output: *mut ::core::ffi::c_char,
    mut out_hdr: *mut BITMAPINFOHEADER,
) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut stride_in: ::core::ffi::c_int =
        get_stride((*out_hdr).biWidth as ::core::ffi::c_int, depth_in);
    let mut stride_out: ::core::ffi::c_int = get_stride(
        (*out_hdr).biWidth as ::core::ffi::c_int,
        (*out_hdr).biBitCount as ::core::ffi::c_int,
    );
    if depth_in == 16
        && (*out_hdr).biBitCount as ::core::ffi::c_int == 24
    {
        static mut convert_5to8: [::core::ffi::c_uchar; 32] = [
            0x00 as ::core::ffi::c_uchar,
            0x08 as ::core::ffi::c_uchar,
            0x10 as ::core::ffi::c_uchar,
            0x19 as ::core::ffi::c_uchar,
            0x21 as ::core::ffi::c_uchar,
            0x29 as ::core::ffi::c_uchar,
            0x31 as ::core::ffi::c_uchar,
            0x3a as ::core::ffi::c_uchar,
            0x42 as ::core::ffi::c_uchar,
            0x4a as ::core::ffi::c_uchar,
            0x52 as ::core::ffi::c_uchar,
            0x5a as ::core::ffi::c_uchar,
            0x63 as ::core::ffi::c_uchar,
            0x6b as ::core::ffi::c_uchar,
            0x73 as ::core::ffi::c_uchar,
            0x7b as ::core::ffi::c_uchar,
            0x84 as ::core::ffi::c_uchar,
            0x8c as ::core::ffi::c_uchar,
            0x94 as ::core::ffi::c_uchar,
            0x9c as ::core::ffi::c_uchar,
            0xa5 as ::core::ffi::c_uchar,
            0xad as ::core::ffi::c_uchar,
            0xb5 as ::core::ffi::c_uchar,
            0xbd as ::core::ffi::c_uchar,
            0xc5 as ::core::ffi::c_uchar,
            0xce as ::core::ffi::c_uchar,
            0xd6 as ::core::ffi::c_uchar,
            0xde as ::core::ffi::c_uchar,
            0xe6 as ::core::ffi::c_uchar,
            0xef as ::core::ffi::c_uchar,
            0xf7 as ::core::ffi::c_uchar,
            0xff as ::core::ffi::c_uchar,
        ];
        y = 0 as ::core::ffi::c_int;
        while (y as LONG) < (*out_hdr).biHeight {
            let mut src_row: *mut WORD = input.offset((y * stride_in) as isize) as *mut WORD;
            let mut out_row: *mut ::core::ffi::c_char = output.offset((y * stride_out) as isize);
            x = 0 as ::core::ffi::c_int;
            while (x as LONG) < (*out_hdr).biWidth {
                let mut pixel: WORD = *src_row;
                src_row = src_row.offset(1);
                *out_row = convert_5to8[((pixel as ::core::ffi::c_uint
                    & 0x7c00 as ::core::ffi::c_uint)
                    >> 10 as ::core::ffi::c_uint)
                    as usize] as ::core::ffi::c_char;
                out_row = out_row.offset(1);
                *out_row = convert_5to8[((pixel as ::core::ffi::c_uint
                    & 0x03e0 as ::core::ffi::c_uint)
                    >> 5 as ::core::ffi::c_uint)
                    as usize] as ::core::ffi::c_char;
                out_row = out_row.offset(1);
                *out_row = convert_5to8[(pixel as ::core::ffi::c_uint
                    & 0x001f as ::core::ffi::c_uint)
                    as usize] as ::core::ffi::c_char;
                out_row = out_row.offset(1);
                x += 1;
            }
            y += 1;
        }
    } else {
        FIXME!(
            "Conversion from %d to %d bit unimplemented\n",
            depth_in,
            (*out_hdr).biBitCount as ::core::ffi::c_int
        );
    }
}

unsafe extern "C" fn CRAM_Decompress(
    info: *mut Msvideo1Context,
    icd: *mut ICDECOMPRESS,
    size: DWORD,
) -> LRESULT {
    let mut width: LONG = 0;
    let mut height: LONG = 0;
    let mut stride: LONG = 0;
    let mut sz: LONG = 0;
    let mut output: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    if info.is_null() || (*info).dwMagic != CRAM_MAGIC {
        return ICERR_BADPARAM as LRESULT;
    }

    /* FIXME: flags are ignored */

    width = (*(*icd).lpbiInput).biWidth;
    height = (*(*icd).lpbiInput).biHeight;
    sz = (*(*icd).lpbiInput).biSizeImage as LONG;

    output = (*icd).lpOutput as *mut ::core::ffi::c_void;

    if (*(*icd).lpbiOutput).biBitCount as ::core::ffi::c_int != (*info).depth {
        output = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ((*(*icd).lpbiOutput).biWidth * (*(*icd).lpbiOutput).biHeight * (*info).depth as LONG
                / 8 as LONG) as SIZE_T,
        ) as *mut ::core::ffi::c_void;
        if output.is_null() {
            return ICERR_MEMORY as LRESULT;
        }
    }

    if (*info).depth == 8 as ::core::ffi::c_int {
        stride = get_stride(
            width as ::core::ffi::c_int,
            8 as ::core::ffi::c_int,
        ) as LONG;
        msvideo1_decode_8bit(
            width as ::core::ffi::c_int,
            height as ::core::ffi::c_int,
            (*icd).lpInput as *const ::core::ffi::c_uchar,
            sz as ::core::ffi::c_int,
            output as *mut ::core::ffi::c_uchar,
            stride as ::core::ffi::c_int,
        );
    } else {
        stride = (get_stride(
            width as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
        ) / 2 as ::core::ffi::c_int) as LONG;
        msvideo1_decode_16bit(
            width as ::core::ffi::c_int,
            height as ::core::ffi::c_int,
            (*icd).lpInput as *const ::core::ffi::c_uchar,
            sz as ::core::ffi::c_int,
            output as *mut ::core::ffi::c_ushort,
            stride as ::core::ffi::c_int,
        );
    }

    if (*(*icd).lpbiOutput).biBitCount as ::core::ffi::c_int != (*info).depth {
        convert_depth(
            output as *mut ::core::ffi::c_char,
            (*info).depth,
            (*icd).lpOutput as *mut ::core::ffi::c_char,
            (*icd).lpbiOutput as *mut BITMAPINFOHEADER,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            output as PVOID,
        );
    }

    return ICERR_OK as LRESULT;
}

unsafe extern "C" fn CRAM_DecompressEx(
    mut info: *mut Msvideo1Context,
    mut icd: *mut ICDECOMPRESSEX,
    mut size: DWORD,
) -> LRESULT {
    let mut width: LONG = 0;
    let mut height: LONG = 0;
    let mut stride: LONG = 0;
    let mut sz: LONG = 0;
    let mut output: LPVOID = core::ptr::null_mut();

    if info.is_null() || (*info).dwMagic != CRAM_MAGIC {
        return (ICERR_BADPARAM) as LRESULT;
    }

    /* FIXME: flags are ignored */

    width = (*(*icd).lpbiSrc).biWidth;
    height = (*(*icd).lpbiSrc).biHeight;
    sz = (*(*icd).lpbiSrc).biSizeImage as LONG;

    output = (*icd).lpDst as LPVOID;

    if (*(*icd).lpbiDst).biBitCount as i32 != (*info).depth {
        output = HeapAlloc(
            GetProcessHeap(),
            0,
            ((*(*icd).lpbiDst).biWidth * (*(*icd).lpbiDst).biHeight * (*info).depth as LONG
                / 8) as SIZE_T,
        ) as LPVOID;
        if output.is_null() {
            return (ICERR_MEMORY) as LRESULT;
        }
    }

    if (*info).depth == 8 {
        stride = get_stride(width, 8) as LONG;
        msvideo1_decode_8bit(
            width,
            height,
            (*icd).lpSrc as *const u8,
            sz,
            output as *mut u8,
            stride,
        );
    } else {
        stride = (get_stride(width, 16) / 2) as LONG;
        msvideo1_decode_16bit(
            width,
            height,
            (*icd).lpSrc as *const u8,
            sz,
            output as *mut u16,
            stride,
        );
    }

    if (*(*icd).lpbiDst).biBitCount as i32 != (*info).depth {
        convert_depth(
            output as *mut i8,
            (*info).depth,
            (*icd).lpDst as *mut i8,
            (*icd).lpbiDst as *mut BITMAPINFOHEADER,
        );
        HeapFree(GetProcessHeap(), 0, output);
    }

    return (ICERR_OK) as LRESULT;
}

unsafe extern "C" fn CRAM_GetInfo(
    info: *const Msvideo1Context,
    icinfo: *mut ICINFO,
    dwSize: DWORD,
) -> LRESULT {
    if icinfo.is_null() {
        return core::mem::size_of::<ICINFO>() as LRESULT;
    }
    if (dwSize as usize) < core::mem::size_of::<ICINFO>() {
        return 0 as LRESULT;
    }

    (*icinfo).dwSize = core::mem::size_of::<ICINFO>() as DWORD;
    (*icinfo).fccType = ICTYPE_VIDEO;
    (*icinfo).fccHandler = MSVC_MAGIC;
    // #else branch (not compiled under __REACTOS__): info ? info->dwMagic : COMMENT_TOKEN_ECHO____
    let _non_reactos_fallback = CRAM_MAGIC;
    (*icinfo).dwFlags = 0;
    (*icinfo).dwVersion = ICVERSION;
    (*icinfo).dwVersionICM = ICVERSION;

    LoadStringW(
        MSVIDC32_hModule,
        IDS_NAME as UINT,
        core::ptr::addr_of_mut!((*icinfo).szName) as LPWSTR,
        ARRAY_SIZE!((*icinfo).szName) as ::core::ffi::c_int,
    );
    LoadStringW(
        MSVIDC32_hModule,
        IDS_DESCRIPTION as UINT,
        core::ptr::addr_of_mut!((*icinfo).szDescription) as LPWSTR,
        ARRAY_SIZE!((*icinfo).szDescription) as ::core::ffi::c_int,
    );
    /* msvfw32 will fill icinfo->szDriver for us */

    return core::mem::size_of::<ICINFO>() as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn CRAM_DriverProc(
    dwDriverId: DWORD_PTR,
    hdrvr: HDRVR,
    msg: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    let mut info: *mut Msvideo1Context = dwDriverId as *mut Msvideo1Context;
    let mut r: LRESULT = ICERR_UNSUPPORTED as LRESULT;

    match msg {
        DRV_LOAD => {
            TRACE!("Loaded\n");
            r = 1 as LRESULT;
        }

        DRV_ENABLE => {}

        DRV_OPEN => {
            let mut icinfo: *mut ICINFO = lParam2 as *mut ICINFO;

            if !icinfo.is_null()
                && compare_fourcc!((*icinfo).fccType, ICTYPE_VIDEO as DWORD) != 0
            {
                return 0 as LRESULT;
            }

            info = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                core::mem::size_of::<Msvideo1Context>() as SIZE_T,
            ) as *mut Msvideo1Context;
            if !info.is_null() {
                memset(
                    info as *mut core::ffi::c_void,
                    0 as core::ffi::c_int,
                    core::mem::size_of::<Msvideo1Context>() as size_t,
                );
                (*info).dwMagic = CRAM_MAGIC as DWORD;
            }
            r = info as LRESULT;
        }

        DRV_CLOSE => {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                info as PVOID,
            );
        }

        DRV_DISABLE => {}

        DRV_FREE => {}

        ICM_GETINFO => {
            r = CRAM_GetInfo(
                info,
                lParam1 as *mut ICINFO,
                lParam2 as DWORD,
            );
        }

        ICM_DECOMPRESS_QUERY => {
            r = CRAM_DecompressQuery(
                info,
                lParam1 as LPBITMAPINFO,
                lParam2 as LPBITMAPINFO,
            );
        }

        ICM_DECOMPRESS_GET_FORMAT => {
            r = CRAM_DecompressGetFormat(
                info,
                lParam1 as LPBITMAPINFO,
                lParam2 as LPBITMAPINFO,
            );
        }

        ICM_DECOMPRESS_GET_PALETTE => {
            FIXME!("ICM_DECOMPRESS_GET_PALETTE\n");
        }

        ICM_DECOMPRESSEX_QUERY => {
            FIXME!("ICM_DECOMPRESSEX_QUERY\n");
        }

        ICM_DECOMPRESS => {
            r = CRAM_Decompress(
                info,
                lParam1 as *mut ICDECOMPRESS,
                lParam2 as DWORD,
            );
        }

        ICM_DECOMPRESS_BEGIN => {
            r = CRAM_DecompressBegin(
                info,
                lParam1 as LPBITMAPINFO,
                lParam2 as LPBITMAPINFO,
            );
        }

        ICM_DECOMPRESSEX => {
            r = CRAM_DecompressEx(
                info,
                lParam1 as *mut ICDECOMPRESSEX,
                lParam2 as DWORD,
            );
        }

        ICM_DECOMPRESS_END => {
            r = ICERR_OK as LRESULT;
        }

        ICM_COMPRESS_QUERY => {
            r = ICERR_BADFORMAT as LRESULT;
            FIXME!("compression not implemented\n");
        }

        ICM_COMPRESS_GET_FORMAT | ICM_COMPRESS_END | ICM_COMPRESS => {
            FIXME!("compression not implemented\n");
        }

        ICM_CONFIGURE => {}

        _ => {
            FIXME!("Unknown message: %04x %Id %Id\n", msg, lParam1, lParam2);
        }
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hModule: HINSTANCE, dwReason: DWORD, lpReserved: LPVOID) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hModule);
            MSVIDC32_hModule = hModule;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
