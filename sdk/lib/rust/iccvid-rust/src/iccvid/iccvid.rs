use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut ICCVID_hModule: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut uiclip: [::core::ffi::c_uchar; 1024] = [0; 1024];

static mut in_buffer: *mut ::core::ffi::c_uchar =
    ::core::ptr::null::<::core::ffi::c_uchar>() as *mut ::core::ffi::c_uchar;

static mut uiclp: *mut ::core::ffi::c_uchar =
    ::core::ptr::null::<::core::ffi::c_uchar>() as *mut ::core::ffi::c_uchar;

// WINE_DEFAULT_DEBUG_CHANNEL(iccvid): debug channel declaration handled by the crate's DPRINT/TRACE macros.

pub const ICCVID_MAGIC: DWORD = 0x6469_7663; // mmioFOURCC('c','v','i','d')

pub const MAX_STRIPS: usize = 32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvid_codebook {
    pub y0: u8,
    pub y1: u8,
    pub y2: u8,
    pub y3: u8,
    pub u: i8,
    pub v: i8,
    pub r: [u8; 4],
    pub g: [u8; 4],
    pub b: [u8; 4],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cinepak_info {
    pub v4_codebook: [*mut cvid_codebook; MAX_STRIPS],
    pub v1_codebook: [*mut cvid_codebook; MAX_STRIPS],
    pub strip_num: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _ICCVID_Info {
    pub dwMagic: DWORD,
    pub bits_per_pixel: i32,
    pub cvinfo: *mut cinepak_info,
}

pub type ICCVID_Info = _ICCVID_Info;
pub type PICCVID_Info = *mut ICCVID_Info;

pub type fn_cvid_v1 = Option<unsafe extern "C" fn(
    frm: *mut u8,
    limit: *mut u8,
    stride: i32,
    inverted: BOOL,
    cb: *mut cvid_codebook,
)>;

pub type fn_cvid_v4 = Option<unsafe extern "C" fn(
    frm: *mut u8,
    limit: *mut u8,
    stride: i32,
    inverted: BOOL,
    cb0: *mut cvid_codebook,
    cb1: *mut cvid_codebook,
    cb2: *mut cvid_codebook,
    cb3: *mut cvid_codebook,
)>;

unsafe extern "C" fn read_codebook(c: *mut cvid_codebook, mode: ::core::ffi::c_int) {
    let mut uvr: ::core::ffi::c_int = 0;
    let mut uvg: ::core::ffi::c_int = 0;
    let mut uvb: ::core::ffi::c_int = 0;
    if mode != 0 {
        (*c).y0 = get_byte!();
        (*c).y1 = get_byte!();
        (*c).y2 = get_byte!();
        (*c).y3 = get_byte!();
        (*c).v = 0 as ::core::ffi::c_char;
        (*c).u = (*c).v;

        (*c).b[0 as usize] = (*c).y0;
        (*c).g[0 as usize] = (*c).b[0 as usize];
        (*c).r[0 as usize] = (*c).g[0 as usize];
        (*c).b[1 as usize] = (*c).y1;
        (*c).g[1 as usize] = (*c).b[1 as usize];
        (*c).r[1 as usize] = (*c).g[1 as usize];
        (*c).b[2 as usize] = (*c).y2;
        (*c).g[2 as usize] = (*c).b[2 as usize];
        (*c).r[2 as usize] = (*c).g[2 as usize];
        (*c).b[3 as usize] = (*c).y3;
        (*c).g[3 as usize] = (*c).b[3 as usize];
        (*c).r[3 as usize] = (*c).g[3 as usize];
    } else {
        (*c).y0 = get_byte!();
        (*c).y1 = get_byte!();
        (*c).y2 = get_byte!();
        (*c).y3 = get_byte!();
        (*c).u = get_byte!() as ::core::ffi::c_char;
        (*c).v = get_byte!() as ::core::ffi::c_char;

        uvr = ((*c).v as ::core::ffi::c_int) << 1;
        uvg = -(((*c).u as ::core::ffi::c_int + 1) >> 1)
            - ((*c).v as ::core::ffi::c_int);
        uvb = ((*c).u as ::core::ffi::c_int) << 1;

        (*c).r[0 as usize] =
            *uiclp.offset(((*c).y0 as ::core::ffi::c_int + uvr) as isize);
        (*c).g[0 as usize] =
            *uiclp.offset(((*c).y0 as ::core::ffi::c_int + uvg) as isize);
        (*c).b[0 as usize] =
            *uiclp.offset(((*c).y0 as ::core::ffi::c_int + uvb) as isize);
        (*c).r[1 as usize] =
            *uiclp.offset(((*c).y1 as ::core::ffi::c_int + uvr) as isize);
        (*c).g[1 as usize] =
            *uiclp.offset(((*c).y1 as ::core::ffi::c_int + uvg) as isize);
        (*c).b[1 as usize] =
            *uiclp.offset(((*c).y1 as ::core::ffi::c_int + uvb) as isize);
        (*c).r[2 as usize] =
            *uiclp.offset(((*c).y2 as ::core::ffi::c_int + uvr) as isize);
        (*c).g[2 as usize] =
            *uiclp.offset(((*c).y2 as ::core::ffi::c_int + uvg) as isize);
        (*c).b[2 as usize] =
            *uiclp.offset(((*c).y2 as ::core::ffi::c_int + uvb) as isize);
        (*c).r[3 as usize] =
            *uiclp.offset(((*c).y3 as ::core::ffi::c_int + uvr) as isize);
        (*c).g[3 as usize] =
            *uiclp.offset(((*c).y3 as ::core::ffi::c_int + uvg) as isize);
        (*c).b[3 as usize] =
            *uiclp.offset(((*c).y3 as ::core::ffi::c_int + uvb) as isize);
    };
}

unsafe extern "C" fn get_addr(
    mut inverted: BOOL,
    mut x: ::core::ffi::c_ulong,
    mut y: ::core::ffi::c_ulong,
    mut frm_stride: ::core::ffi::c_int,
    mut bpp: ::core::ffi::c_int,
    mut out_height: ::core::ffi::c_uint,
) -> ::core::ffi::c_long {
    if inverted != 0 {
        return y
            .wrapping_mul(frm_stride as ::core::ffi::c_ulong)
            .wrapping_add(x.wrapping_mul(bpp as ::core::ffi::c_ulong))
            as ::core::ffi::c_long;
    } else {
        return (out_height.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_ulong)
            .wrapping_sub(y)
            .wrapping_mul(frm_stride as ::core::ffi::c_ulong)
            .wrapping_add(x.wrapping_mul(bpp as ::core::ffi::c_ulong))
            as ::core::ffi::c_long;
    };
}

unsafe extern "C" fn cvid_v1_32(frm: *mut u8, limit: *mut u8, stride: i32, inverted: BOOL, cb: *mut cvid_codebook) {
    let vptr: *mut c_ulong = frm as *mut c_ulong;
    let mut row_inc: i32;
    let mut x: i32;
    let mut y: i32;

    if inverted == 0 {
        row_inc = -stride / 4;
    } else {
        row_inc = stride / 4;
    }

    /* fill 4x4 block of pixels with colour values from codebook */
    y = 0;
    while y < 4 {
        if vptr.offset((y * row_inc) as isize) < limit as *mut c_ulong {
            return;
        }
        x = 0;
        while x < 4 {
            *vptr.offset((y * row_inc + x) as isize) = MAKECOLOUR32!(
                (*cb).r[(x / 2 + (y / 2) * 2) as usize] as i32,
                (*cb).g[(x / 2 + (y / 2) * 2) as usize] as i32,
                (*cb).b[(x / 2 + (y / 2) * 2) as usize] as i32,
            ) as c_ulong;
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn get_stride(width: ::core::ffi::c_int, depth: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((depth * width + 31) >> 3) & !3;
}

unsafe extern "C" fn cvid_v4_32(
    mut frm: *mut ::core::ffi::c_uchar,
    mut limit: *mut ::core::ffi::c_uchar,
    mut stride: ::core::ffi::c_int,
    mut inverted: BOOL,
    mut cb0: *mut cvid_codebook,
    mut cb1: *mut cvid_codebook,
    mut cb2: *mut cvid_codebook,
    mut cb3: *mut cvid_codebook,
) {
    let mut vptr: *mut ::core::ffi::c_ulong = frm as *mut ::core::ffi::c_ulong;
    let mut row_inc: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut cb: [*mut cvid_codebook; 4] = [cb0, cb1, cb2, cb3];
    if inverted == 0 {
        row_inc = -stride / 4 as ::core::ffi::c_int;
    } else {
        row_inc = stride / 4 as ::core::ffi::c_int;
    }
    y = 0 as ::core::ffi::c_int;
    while y < 4 as ::core::ffi::c_int {
        if (vptr.offset((y * row_inc) as isize) as *mut ::core::ffi::c_ulong)
            < (limit as *mut ::core::ffi::c_ulong)
        {
            return;
        }
        x = 0 as ::core::ffi::c_int;
        while x < 4 as ::core::ffi::c_int {
            *vptr.offset((y * row_inc + x) as isize) = MAKECOLOUR32!(
                (*cb[(x / 2 as ::core::ffi::c_int
                    + y / 2 as ::core::ffi::c_int
                        * 2 as ::core::ffi::c_int)
                    as usize])
                    .r[(x % 2 as ::core::ffi::c_int
                        + y % 2 as ::core::ffi::c_int
                            * 2 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int,
                (*cb[(x / 2 as ::core::ffi::c_int
                    + y / 2 as ::core::ffi::c_int
                        * 2 as ::core::ffi::c_int)
                    as usize])
                    .g[(x % 2 as ::core::ffi::c_int
                        + y % 2 as ::core::ffi::c_int
                            * 2 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int,
                (*cb[(x / 2 as ::core::ffi::c_int
                    + y / 2 as ::core::ffi::c_int
                        * 2 as ::core::ffi::c_int)
                    as usize])
                    .b[(x % 2 as ::core::ffi::c_int
                        + y % 2 as ::core::ffi::c_int
                            * 2 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int,
            ) as ::core::ffi::c_ulong;
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn cvid_v1_24(vptr: *mut u8, limit: *mut u8, stride: i32, inverted: BOOL, cb: *mut cvid_codebook) {
    let mut row_inc: i32;
    let mut x: i32;
    let mut y: i32;

    if inverted == 0 {
        row_inc = -stride;
    } else {
        row_inc = stride;
    }

    /* fill 4x4 block of pixels with colour values from codebook */
    y = 0;
    while y < 4 {
        if vptr.offset((y * row_inc) as isize) < limit {
            return;
        }
        x = 0;
        while x < 4 {
            *vptr.offset((y * row_inc + x * 3 + 0) as isize) =
                (*cb).b[(x / 2 + (y / 2) * 2) as usize];
            *vptr.offset((y * row_inc + x * 3 + 1) as isize) =
                (*cb).g[(x / 2 + (y / 2) * 2) as usize];
            *vptr.offset((y * row_inc + x * 3 + 2) as isize) =
                (*cb).r[(x / 2 + (y / 2) * 2) as usize];
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn cvid_v4_24(vptr: *mut u8, limit: *mut u8, stride: i32, inverted: i32, cb0: *mut cvid_codebook, cb1: *mut cvid_codebook, cb2: *mut cvid_codebook, cb3: *mut cvid_codebook) {
    let mut row_inc: i32;
    let mut cb: [*mut cvid_codebook; 4] = [cb0, cb1, cb2, cb3];
    let mut x: i32;
    let mut y: i32;

    if inverted == 0 {
        row_inc = -stride;
    } else {
        row_inc = stride;
    }

    /* fill 4x4 block of pixels with colour values from codebooks */
    y = 0;
    while y < 4 {
        if (vptr.offset((y * row_inc) as isize) as *mut u8) < limit {
            return;
        }
        x = 0;
        while x < 4 {
            *vptr.offset(
                (y * row_inc + x * 3 + 0) as isize,
            ) = (*cb[(x / 2 + (y / 2) * 2) as usize])
                .b[(x % 2 + (y % 2) * 2) as usize];
            *vptr.offset(
                (y * row_inc + x * 3 + 1) as isize,
            ) = (*cb[(x / 2 + (y / 2) * 2) as usize])
                .g[(x % 2 + (y % 2) * 2) as usize];
            *vptr.offset(
                (y * row_inc + x * 3 + 2) as isize,
            ) = (*cb[(x / 2 + (y / 2) * 2) as usize])
                .r[(x % 2 + (y % 2) * 2) as usize];
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn cvid_v1_16(frm: *mut ::core::ffi::c_uchar, limit: *mut ::core::ffi::c_uchar, stride: ::core::ffi::c_int, inverted: BOOL, cb: *mut cvid_codebook) {
    let mut vptr: *mut ::core::ffi::c_ushort = frm as *mut ::core::ffi::c_ushort;
    let mut row_inc: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    if inverted == 0 {
        row_inc = -stride / 2 as ::core::ffi::c_int;
    } else {
        row_inc = stride / 2 as ::core::ffi::c_int;
    }
    y = 0 as ::core::ffi::c_int;
    while y < 4 as ::core::ffi::c_int {
        if (vptr.offset((y * row_inc) as isize) as *mut ::core::ffi::c_ushort)
            < limit as *mut ::core::ffi::c_ushort
        {
            return;
        }
        x = 0 as ::core::ffi::c_int;
        while x < 4 as ::core::ffi::c_int {
            *vptr.offset((y * row_inc + x) as isize) = MAKECOLOUR16!(
                (*cb).r[(x / 2 as ::core::ffi::c_int
                    + y / 2 as ::core::ffi::c_int
                        * 2 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
                (*cb).g[(x / 2 as ::core::ffi::c_int
                    + y / 2 as ::core::ffi::c_int
                        * 2 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
                (*cb).b[(x / 2 as ::core::ffi::c_int
                    + y / 2 as ::core::ffi::c_int
                        * 2 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
            ) as ::core::ffi::c_ushort;
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn cvid_v4_16(frm: *mut ::core::ffi::c_uchar, limit: *mut ::core::ffi::c_uchar, stride: ::core::ffi::c_int, inverted: BOOL, cb0: *mut cvid_codebook, cb1: *mut cvid_codebook, cb2: *mut cvid_codebook, cb3: *mut cvid_codebook) {
    let mut vptr: *mut ::core::ffi::c_ushort = frm as *mut ::core::ffi::c_ushort;
    let mut row_inc: ::core::ffi::c_int = 0;
    let mut cb: [*mut cvid_codebook; 4] = [cb0, cb1, cb2, cb3];
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;

    if inverted == 0 {
        row_inc = -stride / 2;
    } else {
        row_inc = stride / 2;
    }

    /* fill 4x4 block of pixels with colour values from codebooks */
    y = 0;
    while y < 4 {
        if (vptr.offset((y * row_inc) as isize) as *mut ::core::ffi::c_ushort)
            < limit as *mut ::core::ffi::c_ushort
        {
            return;
        }
        x = 0;
        while x < 4 {
            *vptr.offset((y * row_inc + x) as isize) = MAKECOLOUR16!(
                (*cb[(x / 2 + (y / 2) * 2) as usize]).r
                    [(x % 2 + (y % 2) * 2) as usize]
                    as ::core::ffi::c_int,
                (*cb[(x / 2 + (y / 2) * 2) as usize]).g
                    [(x % 2 + (y % 2) * 2) as usize]
                    as ::core::ffi::c_int,
                (*cb[(x / 2 + (y / 2) * 2) as usize]).b
                    [(x % 2 + (y % 2) * 2) as usize]
                    as ::core::ffi::c_int,
            ) as ::core::ffi::c_ushort;
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn cvid_v1_15(frm: *mut u8, limit: *mut u8, stride: i32, inverted: BOOL, cb: *mut cvid_codebook) {
    let vptr: *mut u16 = frm as *mut u16;
    let mut row_inc: i32;
    let mut x: i32;
    let mut y: i32;

    if inverted == 0 {
        row_inc = -stride / 2;
    } else {
        row_inc = stride / 2;
    }

    /* fill 4x4 block of pixels with colour values from codebook */
    y = 0;
    while y < 4 {
        if (vptr.offset((y * row_inc) as isize) as *mut u16) < limit as *mut u16 {
            return;
        }
        x = 0;
        while x < 4 {
            *vptr.offset((y * row_inc + x) as isize) = MAKECOLOUR15!(
                (*cb).r[(x / 2 + (y / 2) * 2) as usize] as i32,
                (*cb).g[(x / 2 + (y / 2) * 2) as usize] as i32,
                (*cb).b[(x / 2 + (y / 2) * 2) as usize] as i32,
            ) as u16;
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn cvid_v4_15(frm: *mut ::core::ffi::c_uchar, limit: *mut ::core::ffi::c_uchar, stride: ::core::ffi::c_int, inverted: BOOL, cb0: *mut cvid_codebook, cb1: *mut cvid_codebook, cb2: *mut cvid_codebook, cb3: *mut cvid_codebook) {
    let mut vptr: *mut ::core::ffi::c_ushort = frm as *mut ::core::ffi::c_ushort;
    let mut row_inc: ::core::ffi::c_int = 0;
    let mut cb: [*mut cvid_codebook; 4] = [cb0, cb1, cb2, cb3];
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;

    if inverted == 0 {
        row_inc = -stride / 2;
    } else {
        row_inc = stride / 2;
    }

    y = 0;
    while y < 4 {
        if (vptr.offset((y * row_inc) as isize) as *mut ::core::ffi::c_ushort)
            < limit as *mut ::core::ffi::c_ushort
        {
            return;
        }
        x = 0;
        while x < 4 {
            *vptr.offset((y * row_inc + x) as isize) =
                MAKECOLOUR15!(
                    (*cb[(x / 2 + (y / 2) * 2) as usize]).r[(x % 2 + (y % 2) * 2) as usize] as ::core::ffi::c_int,
                    (*cb[(x / 2 + (y / 2) * 2) as usize]).g[(x % 2 + (y % 2) * 2) as usize] as ::core::ffi::c_int,
                    (*cb[(x / 2 + (y / 2) * 2) as usize]).b[(x % 2 + (y % 2) * 2) as usize] as ::core::ffi::c_int,
                ) as ::core::ffi::c_ushort;
            x += 1;
        }
        y += 1;
    }
}

unsafe extern "C" fn decode_cinepak_init() -> *mut cinepak_info {
    let mut cvinfo: *mut cinepak_info = core::ptr::null_mut();
    let mut i: core::ffi::c_int;

    cvinfo = malloc(core::mem::size_of::<cinepak_info>() as usize) as *mut cinepak_info;
    if cvinfo.is_null() {
        return core::ptr::null_mut();
    }
    (*cvinfo).strip_num = 0 as core::ffi::c_uint;

    if uiclp.is_null() {
        uiclp = (core::ptr::addr_of_mut!(uiclip) as *mut core::ffi::c_uchar)
            .offset(512 as isize);
        i = -(512 as core::ffi::c_int);
        while i < 512 as core::ffi::c_int {
            *uiclp.offset(i as isize) = (if i < 0 as core::ffi::c_int {
                0 as core::ffi::c_int
            } else if i > 255 as core::ffi::c_int {
                255 as core::ffi::c_int
            } else {
                i
            }) as core::ffi::c_uchar;
            i += 1;
        }
    }

    return cvinfo;
}

unsafe extern "C" fn free_cvinfo(cvinfo: *mut cinepak_info) {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*cvinfo).strip_num {
        free((*cvinfo).v4_codebook[i as usize] as *mut ::core::ffi::c_void);
        free((*cvinfo).v1_codebook[i as usize] as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free(cvinfo as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn decode_cinepak(cvinfo: *mut cinepak_info, buf: *mut ::core::ffi::c_uchar, size: ::core::ffi::c_int, output: *mut ::core::ffi::c_uchar, out_width: ::core::ffi::c_uint, out_height: ::core::ffi::c_uint, bit_per_pixel: ::core::ffi::c_int, inverted: BOOL) {
    let mut v4_codebook: *mut cvid_codebook = core::ptr::null_mut();
    let mut v1_codebook: *mut cvid_codebook = core::ptr::null_mut();
    let mut codebook: *mut cvid_codebook = core::ptr::null_mut();
    let mut x: ::core::ffi::c_ulong = 0;
    let mut y: ::core::ffi::c_ulong = 0;
    let mut y_bottom: ::core::ffi::c_ulong = 0;
    let mut cnum: ::core::ffi::c_ulong = 0;
    let mut strip_id: ::core::ffi::c_ulong = 0;
    let mut chunk_id: ::core::ffi::c_ulong = 0;
    let mut x0: ::core::ffi::c_ulong = 0;
    let mut y0: ::core::ffi::c_ulong = 0;
    let mut x1: ::core::ffi::c_ulong = 0;
    let mut y1: ::core::ffi::c_ulong = 0;
    let mut ci: ::core::ffi::c_ulong = 0;
    let mut flag: ::core::ffi::c_ulong = 0;
    let mut mask: ::core::ffi::c_ulong = 0;
    let mut top_size: ::core::ffi::c_long = 0;
    let mut chunk_size: ::core::ffi::c_long = 0;
    let mut frm_ptr: *mut ::core::ffi::c_uchar = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut cur_strip: ::core::ffi::c_uint = 0;
    let mut addr: ::core::ffi::c_uint = 0;
    let mut d0: ::core::ffi::c_int = 0;
    let mut d1: ::core::ffi::c_int = 0;
    let mut d2: ::core::ffi::c_int = 0;
    let mut d3: ::core::ffi::c_int = 0;
    let mut frm_stride: ::core::ffi::c_int = 0;
    let mut bpp: ::core::ffi::c_int = 3;
    let mut cvid_v1: fn_cvid_v1 = Some(cvid_v1_24);
    let mut cvid_v4: fn_cvid_v4 = Some(cvid_v4_24);
    let mut frame: frame_header = frame_header {
        flags: 0,
        length: 0,
        width: 0,
        height: 0,
        strips: 0,
    };

    y = 0;
    y_bottom = 0;
    in_buffer = buf;

    frame.flags = get_byte!() as u8;
    frame.length = ((get_byte!() as ::core::ffi::c_int) << 16) as ::core::ffi::c_ulong;
    frame.length |= ((get_byte!() as ::core::ffi::c_int) << 8) as ::core::ffi::c_ulong;
    frame.length |= get_byte!() as ::core::ffi::c_ulong;

    match bit_per_pixel {
        15 => {
            bpp = 2;
            cvid_v1 = Some(cvid_v1_15);
            cvid_v4 = Some(cvid_v4_15);
        }
        16 => {
            bpp = 2;
            cvid_v1 = Some(cvid_v1_16);
            cvid_v4 = Some(cvid_v4_16);
        }
        24 => {
            bpp = 3;
            cvid_v1 = Some(cvid_v1_24);
            cvid_v4 = Some(cvid_v4_24);
        }
        32 => {
            bpp = 4;
            cvid_v1 = Some(cvid_v1_32);
            cvid_v4 = Some(cvid_v4_32);
        }
        _ => {}
    }

    frm_stride = get_stride(out_width as ::core::ffi::c_int, bpp * 8);
    frm_ptr = output;

    if frame.length != size as ::core::ffi::c_ulong {
        if (frame.length & 0x01) != 0 {
            frame.length = frame.length.wrapping_add(1); /* AVIs tend to have a size mismatch */
        }
        if frame.length != size as ::core::ffi::c_ulong {
            ERR!("CVID: corruption %d (QT/AVI) != %ld (CV)\n", size, frame.length);
            /* return; */
        }
    }

    frame.width = get_word!() as u16;
    frame.height = get_word!() as u16;
    frame.strips = get_word!() as u16;

    if (frame.strips as ::core::ffi::c_uint) > (*cvinfo).strip_num {
        if (frame.strips as ::core::ffi::c_int) >= (MAX_STRIPS as i32) {
            ERR!("CVID: strip overflow (more than %d)\n", MAX_STRIPS);
            return;
        }

        i = (*cvinfo).strip_num;
        while i < (frame.strips as ::core::ffi::c_uint) {
            (*cvinfo).v4_codebook[i as usize] = malloc(core::mem::size_of::<cvid_codebook>() * 260) as *mut cvid_codebook;
            if (*cvinfo).v4_codebook[i as usize].is_null() {
                ERR!("CVID: codebook v4 alloc err\n");
                return;
            }

            (*cvinfo).v1_codebook[i as usize] = malloc(core::mem::size_of::<cvid_codebook>() * 260) as *mut cvid_codebook;
            if (*cvinfo).v1_codebook[i as usize].is_null() {
                ERR!("CVID: codebook v1 alloc err\n");
                return;
            }
            i = i.wrapping_add(1);
        }
    }
    (*cvinfo).strip_num = frame.strips as ::core::ffi::c_uint;

    cur_strip = 0;
    while cur_strip < (frame.strips as ::core::ffi::c_uint) {
        v4_codebook = (*cvinfo).v4_codebook[cur_strip as usize];
        v1_codebook = (*cvinfo).v1_codebook[cur_strip as usize];

        if (cur_strip > 0) && ((frame.flags as ::core::ffi::c_int & 0x01) == 0) {
            memcpy(
                (*cvinfo).v4_codebook[cur_strip as usize] as *mut ::core::ffi::c_void,
                (*cvinfo).v4_codebook[(cur_strip - 1) as usize] as *const ::core::ffi::c_void,
                260 * core::mem::size_of::<cvid_codebook>(),
            );
            memcpy(
                (*cvinfo).v1_codebook[cur_strip as usize] as *mut ::core::ffi::c_void,
                (*cvinfo).v1_codebook[(cur_strip - 1) as usize] as *const ::core::ffi::c_void,
                260 * core::mem::size_of::<cvid_codebook>(),
            );
        }

        strip_id = get_word!() as ::core::ffi::c_ulong;        /* 1000 = key strip, 1100 = iter strip */
        top_size = get_word!() as ::core::ffi::c_long;
        y0 = get_word!() as ::core::ffi::c_ulong;        /* FIXME: most of these are ignored at the moment */
        x0 = get_word!() as ::core::ffi::c_ulong;
        y1 = get_word!() as ::core::ffi::c_ulong;
        x1 = get_word!() as ::core::ffi::c_ulong;

        y_bottom = y_bottom.wrapping_add(y1);
        top_size -= 12;
        x = 0;
        if x1 != out_width as ::core::ffi::c_ulong {
            WARN!("CVID: Warning x1 (%ld) != width (%d)\n", x1, out_width);
        }

        while top_size > 0 {
            chunk_id = get_word!() as ::core::ffi::c_ulong;
            chunk_size = get_word!() as ::core::ffi::c_long;

            top_size -= chunk_size;
            chunk_size -= 4;

            match chunk_id {
                /* -------------------- Codebook Entries -------------------- */
                0x2000 | 0x2200 => {
                    codebook = if chunk_id == 0x2200 { v1_codebook } else { v4_codebook };
                    cnum = (chunk_size / 6) as ::core::ffi::c_ulong;
                    i = 0;
                    while (i as ::core::ffi::c_ulong) < cnum {
                        read_codebook(codebook.offset(i as isize), 0);
                        i = i.wrapping_add(1);
                    }
                }

                0x2400 | 0x2600 => {        /* 8 bit per pixel */
                    codebook = if chunk_id == 0x2600 { v1_codebook } else { v4_codebook };
                    cnum = (chunk_size / 4) as ::core::ffi::c_ulong;
                    i = 0;
                    while (i as ::core::ffi::c_ulong) < cnum {
                        read_codebook(codebook.offset(i as isize), 1);
                        i = i.wrapping_add(1);
                    }
                }

                0x2100 | 0x2300 => {
                    codebook = if chunk_id == 0x2300 { v1_codebook } else { v4_codebook };

                    ci = 0;
                    while chunk_size > 0 {
                        flag = get_long!() as ::core::ffi::c_ulong;
                        chunk_size -= 4;

                        i = 0;
                        while i < 32 {
                            if (flag & 0x80000000) != 0 {
                                chunk_size -= 6;
                                read_codebook(codebook.offset(ci as isize), 0);
                            }

                            ci = ci.wrapping_add(1);
                            flag <<= 1;
                            i = i.wrapping_add(1);
                        }
                    }
                    while chunk_size > 0 {
                        skip_byte!();
                        chunk_size -= 1;
                    }
                }

                0x2500 | 0x2700 => {        /* 8 bit per pixel */
                    codebook = if chunk_id == 0x2700 { v1_codebook } else { v4_codebook };

                    ci = 0;
                    while chunk_size > 0 {
                        flag = get_long!() as ::core::ffi::c_ulong;
                        chunk_size -= 4;

                        i = 0;
                        while i < 32 {
                            if (flag & 0x80000000) != 0 {
                                chunk_size -= 4;
                                read_codebook(codebook.offset(ci as isize), 1);
                            }

                            ci = ci.wrapping_add(1);
                            flag <<= 1;
                            i = i.wrapping_add(1);
                        }
                    }
                    while chunk_size > 0 {
                        skip_byte!();
                        chunk_size -= 1;
                    }
                }

                /* -------------------- Frame -------------------- */
                0x3000 => {
                    while (chunk_size > 0) && (y < y_bottom) {
                        flag = get_long!() as ::core::ffi::c_ulong;
                        chunk_size -= 4;

                        i = 0;
                        while i < 32 {
                            if y >= y_bottom {
                                break;
                            }
                            if (flag & 0x80000000) != 0 {    /* 4 bytes per block */
                                d0 = get_byte!() as ::core::ffi::c_int;
                                d1 = get_byte!() as ::core::ffi::c_int;
                                d2 = get_byte!() as ::core::ffi::c_int;
                                d3 = get_byte!() as ::core::ffi::c_int;
                                chunk_size -= 4;

                                addr = get_addr(inverted, x, y, frm_stride, bpp, out_height) as ::core::ffi::c_uint;
                                (cvid_v4.unwrap_unchecked())(
                                    frm_ptr.offset(addr as isize),
                                    output,
                                    frm_stride,
                                    inverted,
                                    v4_codebook.offset(d0 as isize),
                                    v4_codebook.offset(d1 as isize),
                                    v4_codebook.offset(d2 as isize),
                                    v4_codebook.offset(d3 as isize),
                                );
                            } else {       /* 1 byte per block */
                                addr = get_addr(inverted, x, y, frm_stride, bpp, out_height) as ::core::ffi::c_uint;
                                (cvid_v1.unwrap_unchecked())(
                                    frm_ptr.offset(addr as isize),
                                    output,
                                    frm_stride,
                                    inverted,
                                    v1_codebook.offset(get_byte!() as isize),
                                );

                                chunk_size -= 1;
                            }

                            x = x.wrapping_add(4);
                            if x >= out_width as ::core::ffi::c_ulong {
                                x = 0;
                                y = y.wrapping_add(4);
                            }
                            flag <<= 1;
                            i = i.wrapping_add(1);
                        }
                    }
                    while chunk_size > 0 {
                        skip_byte!();
                        chunk_size -= 1;
                    }
                }

                0x3100 => {
                    while (chunk_size > 0) && (y < y_bottom) {
                        /* ---- flag bits: 0 = SKIP, 10 = V1, 11 = V4 ---- */
                        flag = get_long!() as ::core::ffi::c_ulong;
                        chunk_size -= 4;
                        mask = 0x80000000;

                        while (mask != 0) && (y < y_bottom) {
                            if (flag & mask) != 0 {
                                if mask == 1 {
                                    if chunk_size < 0 {
                                        break;
                                    }
                                    flag = get_long!() as ::core::ffi::c_ulong;
                                    chunk_size -= 4;
                                    mask = 0x80000000;
                                } else {
                                    mask >>= 1;
                                }

                                if (flag & mask) != 0 {        /* V4 */
                                    d0 = get_byte!() as ::core::ffi::c_int;
                                    d1 = get_byte!() as ::core::ffi::c_int;
                                    d2 = get_byte!() as ::core::ffi::c_int;
                                    d3 = get_byte!() as ::core::ffi::c_int;
                                    chunk_size -= 4;

                                    addr = get_addr(inverted, x, y, frm_stride, bpp, out_height) as ::core::ffi::c_uint;
                                    (cvid_v4.unwrap_unchecked())(
                                        frm_ptr.offset(addr as isize),
                                        output,
                                        frm_stride,
                                        inverted,
                                        v4_codebook.offset(d0 as isize),
                                        v4_codebook.offset(d1 as isize),
                                        v4_codebook.offset(d2 as isize),
                                        v4_codebook.offset(d3 as isize),
                                    );
                                } else {        /* V1 */
                                    chunk_size -= 1;

                                    addr = get_addr(inverted, x, y, frm_stride, bpp, out_height) as ::core::ffi::c_uint;
                                    (cvid_v1.unwrap_unchecked())(
                                        frm_ptr.offset(addr as isize),
                                        output,
                                        frm_stride,
                                        inverted,
                                        v1_codebook.offset(get_byte!() as isize),
                                    );
                                }
                            }        /* else SKIP */

                            mask >>= 1;
                            x = x.wrapping_add(4);
                            if x >= out_width as ::core::ffi::c_ulong {
                                x = 0;
                                y = y.wrapping_add(4);
                            }
                        }
                    }

                    while chunk_size > 0 {
                        skip_byte!();
                        chunk_size -= 1;
                    }
                }

                0x3200 => {        /* each byte is a V1 codebook */
                    while (chunk_size > 0) && (y < y_bottom) {
                        addr = get_addr(inverted, x, y, frm_stride, bpp, out_height) as ::core::ffi::c_uint;
                        (cvid_v1.unwrap_unchecked())(
                            frm_ptr.offset(addr as isize),
                            output,
                            frm_stride,
                            inverted,
                            v1_codebook.offset(get_byte!() as isize),
                        );

                        chunk_size -= 1;
                        x = x.wrapping_add(4);
                        if x >= out_width as ::core::ffi::c_ulong {
                            x = 0;
                            y = y.wrapping_add(4);
                        }
                    }
                    while chunk_size > 0 {
                        skip_byte!();
                        chunk_size -= 1;
                    }
                }

                _ => {
                    ERR!("CVID: unknown chunk_id %08lx\n", chunk_id);
                    while chunk_size > 0 {
                        skip_byte!();
                        chunk_size -= 1;
                    }
                }
            }
        }
        cur_strip = cur_strip.wrapping_add(1);
    }

    if frame.length != size as ::core::ffi::c_ulong {
        if (frame.length & 0x01) != 0 {
            frame.length = frame.length.wrapping_add(1); /* AVIs tend to have a size mismatch */
        }
        if frame.length != size as ::core::ffi::c_ulong {
            let mut xlen: ::core::ffi::c_long = 0;
            skip_byte!();
            xlen = ((get_byte!() as ::core::ffi::c_int) << 16) as ::core::ffi::c_long;
            xlen |= ((get_byte!() as ::core::ffi::c_int) << 8) as ::core::ffi::c_long;
            xlen |= get_byte!() as ::core::ffi::c_long; /* Read Len */
            WARN!("CVID: END INFO chunk size %d cvid size1 %ld cvid size2 %ld\n",
                  size, frame.length, xlen);
        }
    }
}

unsafe extern "C" fn ICCVID_dump_BITMAPINFO(bmi: *const BITMAPINFO) {
    WINE_TRACE!("planes = %d\nbpp    = %d\nheight = %ld\nwidth  = %ld\ncompr  = %s\n", (*bmi).bmiHeader.biPlanes as i32, (*bmi).bmiHeader.biBitCount as i32, (*bmi).bmiHeader.biHeight, (*bmi).bmiHeader.biWidth, debugstr_fourcc((*bmi).bmiHeader.biCompression as u32));
}

unsafe extern "C" fn ICCVID_CheckMask(bmiColors: *mut RGBQUAD, redMask: COLORREF, blueMask: COLORREF, greenMask: COLORREF) -> i32 {
    let realRedMask: COLORREF = MAKECOLOUR32!(
        (*bmiColors.offset(0 as isize)).rgbRed as u32,
        (*bmiColors.offset(0 as isize)).rgbGreen as u32,
        (*bmiColors.offset(0 as isize)).rgbBlue as u32,
    );
    let realBlueMask: COLORREF = MAKECOLOUR32!(
        (*bmiColors.offset(1 as isize)).rgbRed as u32,
        (*bmiColors.offset(1 as isize)).rgbGreen as u32,
        (*bmiColors.offset(1 as isize)).rgbBlue as u32,
    );
    let realGreenMask: COLORREF = MAKECOLOUR32!(
        (*bmiColors.offset(2 as isize)).rgbRed as u32,
        (*bmiColors.offset(2 as isize)).rgbGreen as u32,
        (*bmiColors.offset(2 as isize)).rgbBlue as u32,
    );

    if (realRedMask == redMask) &&
        (realBlueMask == blueMask) &&
        (realGreenMask == greenMask)
    {
        return (TRUE as i32);
    }
    return (FALSE as i32);
}

unsafe extern "C" fn ICCVID_DecompressQuery(info: *mut ICCVID_Info, in_0: LPBITMAPINFO, out: LPBITMAPINFO) -> LRESULT {
    if info.is_null() || (*info).dwMagic != ICCVID_MAGIC {
        return (ICERR_BADPARAM) as LRESULT;
    }
    ICCVID_dump_BITMAPINFO(in_0 as *const BITMAPINFO);
    if (*in_0).bmiHeader.biCompression != ICCVID_MAGIC {
        return (ICERR_BADFORMAT) as LRESULT;
    }
    if !out.is_null() {
        ICCVID_dump_BITMAPINFO(out as *const BITMAPINFO);
        if (*in_0).bmiHeader.biPlanes != (*out).bmiHeader.biPlanes {
            return (ICERR_BADFORMAT) as LRESULT;
        }
        if (*in_0).bmiHeader.biHeight != (*out).bmiHeader.biHeight {
            if (*in_0).bmiHeader.biHeight != -(*out).bmiHeader.biHeight {
                return (ICERR_BADFORMAT) as LRESULT;
            }
        }
        if (*in_0).bmiHeader.biWidth != (*out).bmiHeader.biWidth {
            return (ICERR_BADFORMAT) as LRESULT;
        }
        match (*out).bmiHeader.biCompression {
            BI_RGB => {
                if (*out).bmiHeader.biBitCount == 16
                    || (*out).bmiHeader.biBitCount == 24
                    || (*out).bmiHeader.biBitCount == 32
                {
                    return (ICERR_OK) as LRESULT;
                }

            }
            BI_BITFIELDS => {
                if (*out).bmiHeader.biBitCount == 16
                    && ICCVID_CheckMask(
                        core::ptr::addr_of_mut!((*out).bmiColors) as *mut RGBQUAD,
                        0x7C00,
                        0x03E0,
                        0x001F,
                    ) != 0
                {
                    return (ICERR_OK) as LRESULT;
                }
                if (*out).bmiHeader.biBitCount == 16
                    && ICCVID_CheckMask(
                        core::ptr::addr_of_mut!((*out).bmiColors) as *mut RGBQUAD,
                        0xF800,
                        0x07E0,
                        0x001F,
                    ) != 0
                {
                    return (ICERR_OK) as LRESULT;
                }
            }
            _ => {}
        }
        return (ICERR_BADFORMAT) as LRESULT;
    }
    return (ICERR_OK) as LRESULT;
}

unsafe extern "C" fn ICCVID_DecompressGetFormat(
    info: *mut ICCVID_Info,
    in_0: LPBITMAPINFO,
    out: LPBITMAPINFO,
) -> LRESULT {
    let mut size: DWORD;

    if info.is_null() || (*info).dwMagic != ICCVID_MAGIC as DWORD {
        return ICERR_BADPARAM as LRESULT;
    }

    size = (*in_0).bmiHeader.biSize;
    if ((*in_0).bmiHeader.biBitCount as i32) <= 8 as i32 {
        size = size.wrapping_add(
            (*in_0).bmiHeader.biClrUsed.wrapping_mul(core::mem::size_of::<RGBQUAD>() as DWORD),
        );
    }

    if !out.is_null() {
        memcpy(
            out as *mut core::ffi::c_void,
            in_0 as *const core::ffi::c_void,
            size as usize,
        );
        (*out).bmiHeader.biBitCount = 24 as WORD;
        (*out).bmiHeader.biCompression = BI_RGB as DWORD;
        (*out).bmiHeader.biSizeImage = (get_stride(
            (*in_0).bmiHeader.biWidth as i32,
            24 as i32,
        ) as LONG
            * (*in_0).bmiHeader.biHeight) as DWORD;
        return ICERR_OK as LRESULT;
    }
    return size as LRESULT;
}

unsafe extern "C" fn ICCVID_DecompressBegin(
    info: *mut ICCVID_Info,
    in_: LPBITMAPINFO,
    out: LPBITMAPINFO,
) -> LRESULT {
    if info.is_null() || (*info).dwMagic != ICCVID_MAGIC {
        return ICERR_BADPARAM as LRESULT;
    }
    (*info).bits_per_pixel = (*out).bmiHeader.biBitCount as i32;
    if (*info).bits_per_pixel == 16 {
        if (*out).bmiHeader.biCompression == BI_BITFIELDS as DWORD {
            if ICCVID_CheckMask(
                core::ptr::addr_of_mut!((*out).bmiColors) as *mut RGBQUAD,
                0x7C00 as COLORREF,
                0x03E0 as COLORREF,
                0x001F as COLORREF,
            ) != 0
            {
                (*info).bits_per_pixel = 15;
            } else if ICCVID_CheckMask(
                core::ptr::addr_of_mut!((*out).bmiColors) as *mut RGBQUAD,
                0xF800 as COLORREF,
                0x07E0 as COLORREF,
                0x001F as COLORREF,
            ) != 0
            {
                (*info).bits_per_pixel = 16;
            } else {
                return ICERR_UNSUPPORTED as LRESULT;
            }
        } else {
            (*info).bits_per_pixel = 15;
        }
    }
    if !(*info).cvinfo.is_null() {
        free_cvinfo((*info).cvinfo);
    }
    (*info).cvinfo = decode_cinepak_init();
    return ICERR_OK as LRESULT;
}
unsafe extern "C" fn ICCVID_Decompress(info: *mut ICCVID_Info, icd: *mut ICDECOMPRESS, size: DWORD) -> LRESULT {
    let mut width: LONG;
    let mut height: LONG;
    let mut inverted: BOOL;

    if info.is_null() || (*info).dwMagic != ICCVID_MAGIC {
        return ICERR_BADPARAM as LRESULT;
    }
    if (*info).cvinfo.is_null() {
        ERR!("ICM_DECOMPRESS sent after ICM_DECOMPRESS_END\n");
        return ICERR_BADPARAM as LRESULT;
    }

    width = (*(*icd).lpbiInput).biWidth;
    height = (*(*icd).lpbiInput).biHeight;
    inverted = (-(*(*icd).lpbiOutput).biHeight == height) as BOOL;

    decode_cinepak(
        (*info).cvinfo,
        (*icd).lpInput as *mut u8,
        (*(*icd).lpbiInput).biSizeImage as i32,
        (*icd).lpOutput as *mut u8,
        width as u32,
        height as u32,
        (*info).bits_per_pixel,
        inverted,
    );

    return ICERR_OK as LRESULT;
}

unsafe extern "C" fn ICCVID_DecompressEx(
    info: *mut ICCVID_Info,
    icd: *mut ICDECOMPRESSEX,
    size: DWORD,
) -> LRESULT {
    let mut width: LONG;
    let mut height: LONG;
    let mut inverted: BOOL;

    if info.is_null() || (*info).dwMagic != ICCVID_MAGIC {
        return ICERR_BADPARAM as LRESULT;
    }
    if (*info).cvinfo.is_null() {
        ERR!("ICM_DECOMPRESSEX sent after ICM_DECOMPRESS_END\n");
        return ICERR_BADPARAM as LRESULT;
    }

    /* FIXME: flags are ignored */

    width = (*(*icd).lpbiSrc).biWidth;
    height = (*(*icd).lpbiSrc).biHeight;
    inverted = (-(*(*icd).lpbiDst).biHeight == height) as i32 as BOOL;

    decode_cinepak(
        (*info).cvinfo,
        (*icd).lpSrc as *mut u8,
        ((*(*icd).lpbiSrc).biSizeImage) as i32,
        (*icd).lpDst as *mut u8,
        width as u32,
        height as u32,
        (*info).bits_per_pixel,
        inverted,
    );

    return ICERR_OK as LRESULT;
}

unsafe extern "C" fn ICCVID_Close(info: *mut ICCVID_Info) -> LRESULT {
    if info.is_null() || (*info).dwMagic != ICCVID_MAGIC {
        return 0 as LRESULT;
    }
    if !(*info).cvinfo.is_null() {
        free_cvinfo((*info).cvinfo);
    }
    free(info as *mut core::ffi::c_void);
    return 1 as LRESULT;
}

unsafe extern "C" fn ICCVID_GetInfo( mut info: *mut ICCVID_Info, mut icinfo: *mut ICINFO, mut dwSize: DWORD ) -> LRESULT {
    if icinfo.is_null() {
        return core::mem::size_of::<ICINFO>() as LRESULT;
    }
    if (dwSize as usize) < core::mem::size_of::<ICINFO>() as usize {
        return 0 as LRESULT;
    }

    (*icinfo).dwSize = core::mem::size_of::<ICINFO>() as DWORD;
    (*icinfo).fccType = ICTYPE_VIDEO as DWORD;
    (*icinfo).fccHandler = if !info.is_null() {
        (*info).dwMagic
    } else {
        ICCVID_MAGIC as DWORD
    };
    (*icinfo).dwFlags = 0 as DWORD;
    (*icinfo).dwVersion = ICVERSION as DWORD;
    (*icinfo).dwVersionICM = ICVERSION as DWORD;

    LoadStringW(
        ICCVID_hModule,
        IDS_NAME as UINT,
        core::ptr::addr_of_mut!((*icinfo).szName) as LPWSTR,
        ARRAY_SIZE!((*icinfo).szName) as core::ffi::c_int,
    );
    LoadStringW(
        ICCVID_hModule,
        IDS_DESCRIPTION as UINT,
        core::ptr::addr_of_mut!((*icinfo).szDescription) as LPWSTR,
        ARRAY_SIZE!((*icinfo).szDescription) as core::ffi::c_int,
    );
    /* msvfw32 will fill icinfo->szDriver for us */

    return core::mem::size_of::<ICINFO>() as LRESULT;
}

unsafe extern "C" fn ICCVID_DecompressEnd(info: *mut ICCVID_Info) -> LRESULT {
    if !(*info).cvinfo.is_null() {
        free_cvinfo((*info).cvinfo);
        (*info).cvinfo = core::ptr::null_mut();
    }
    return (ICERR_OK) as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn ICCVID_DriverProc(
    dwDriverId: DWORD_PTR,
    hdrvr: HDRVR,
    msg: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    let mut info: *mut ICCVID_Info = dwDriverId as *mut ICCVID_Info;

    match msg {
        DRV_LOAD => {
            TRACE!("Loaded\n");
            return 1 as LRESULT;
        }
        DRV_ENABLE => {
            return 0 as LRESULT;
        }
        DRV_DISABLE => {
            return 0 as LRESULT;
        }
        DRV_FREE => {
            return 0 as LRESULT;
        }

        DRV_OPEN => {
            let mut icinfo: *mut ICINFO = lParam2 as *mut ICINFO;

            if !icinfo.is_null()
                && compare_fourcc!((*icinfo).fccType, ICTYPE_VIDEO) != 0
            {
                return 0 as LRESULT;
            }

            info = malloc(core::mem::size_of::<ICCVID_Info>() as size_t)
                as *mut ICCVID_Info;
            if !info.is_null() {
                (*info).dwMagic = ICCVID_MAGIC;
                (*info).cvinfo = core::ptr::null_mut::<cinepak_info>();
            }
            return info as LRESULT;
        }

        DRV_CLOSE => {
            return ICCVID_Close(info) as LRESULT;
        }

        ICM_GETINFO => {
            return ICCVID_GetInfo(
                info,
                lParam1 as *mut ICINFO,
                lParam2 as DWORD,
            ) as LRESULT;
        }

        ICM_DECOMPRESS_QUERY => {
            return ICCVID_DecompressQuery(
                info,
                lParam1 as LPBITMAPINFO,
                lParam2 as LPBITMAPINFO,
            ) as LRESULT;
        }
        ICM_DECOMPRESS_GET_FORMAT => {
            return ICCVID_DecompressGetFormat(
                info,
                lParam1 as LPBITMAPINFO,
                lParam2 as LPBITMAPINFO,
            ) as LRESULT;
        }
        ICM_DECOMPRESS_BEGIN => {
            return ICCVID_DecompressBegin(
                info,
                lParam1 as LPBITMAPINFO,
                lParam2 as LPBITMAPINFO,
            ) as LRESULT;
        }
        ICM_DECOMPRESS => {
            return ICCVID_Decompress(
                info,
                lParam1 as *mut ICDECOMPRESS,
                lParam2 as DWORD,
            ) as LRESULT;
        }
        ICM_DECOMPRESSEX => {
            return ICCVID_DecompressEx(
                info,
                lParam1 as *mut ICDECOMPRESSEX,
                lParam2 as DWORD,
            ) as LRESULT;
        }

        ICM_DECOMPRESS_END => {
            return ICCVID_DecompressEnd(info) as LRESULT;
        }

        ICM_COMPRESS_QUERY => {
            FIXME!("compression not implemented\n");
            return ICERR_BADFORMAT as LRESULT;
        }

        ICM_CONFIGURE => {
            return ICERR_UNSUPPORTED as LRESULT;
        }

        _ => {
            FIXME!("Unknown message: %04x %Id %Id\n", msg, lParam1, lParam2);
        }
    }
    return ICERR_UNSUPPORTED as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hModule: HINSTANCE, dwReason: DWORD, lpReserved: LPVOID) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hModule as HMODULE);
            ICCVID_hModule = hModule;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
