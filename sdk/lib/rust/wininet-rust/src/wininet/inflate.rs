// wininet's inflate.c is the same zlib inflate as dbghelp's (identical function set; dbghelp's copy
// only adds a DBGHELP_STATIC_LIB include guard). Haiku could not translate it here (`inflate` hit
// the 32k output cap; `inflate_fast` rejected), so this is dbghelp-rust's translation, copied
// from winedlls3 @ 0ba0fc0c15a. OWED: one shared inflate crate both modules link.
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
pub const DEF_WBITS: i32 = 15; // MAX_WBITS (zlib.h)

pub const BASE: u32 = 65521; // largest prime smaller than 65536

pub const NMAX: u32 = 5552;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct code {
    pub op: u8,
    pub bits: u8,
    pub val: u16,
}

pub const ENOUGH_LENS: u32 = 852;

pub const ENOUGH_DISTS: u32 = 592;

pub const ENOUGH: u32 = ENOUGH_LENS + ENOUGH_DISTS;

pub type codetype = i32;
pub const CODES: codetype = 0;
pub const LENS: codetype = 1;
pub const DISTS: codetype = 2;

pub type inflate_mode = i32;
pub const HEAD: inflate_mode = 16180;
pub const FLAGS: inflate_mode = 16181;
pub const TIME: inflate_mode = 16182;
pub const OS: inflate_mode = 16183;
pub const EXLEN: inflate_mode = 16184;
pub const EXTRA: inflate_mode = 16185;
pub const NAME: inflate_mode = 16186;
pub const COMMENT: inflate_mode = 16187;
pub const HCRC: inflate_mode = 16188;
pub const DICTID: inflate_mode = 16189;
pub const DICT: inflate_mode = 16190;
pub const TYPEDO: inflate_mode = 16192;
pub const STORED: inflate_mode = 16193;
pub const COPY_: inflate_mode = 16194;
pub const TYPE: inflate_mode = 16191;
pub const COPY: inflate_mode = 16195;
pub const SYNC: inflate_mode = 16211;
pub const TABLE: inflate_mode = 16196;
pub const LENLENS: inflate_mode = 16197;
pub const CODELENS: inflate_mode = 16198;
pub const LEN_: inflate_mode = 16199;
pub const LEN: inflate_mode = 16200;
pub const LENEXT: inflate_mode = 16201;
pub const DIST: inflate_mode = 16202;
pub const DISTEXT: inflate_mode = 16203;
pub const MATCH: inflate_mode = 16204;
pub const LIT: inflate_mode = 16205;
pub const CHECK: inflate_mode = 16206;
pub const LENGTH: inflate_mode = 16207;
pub const DONE: inflate_mode = 16208;
pub const BAD: inflate_mode = 16209;
pub const MEM: inflate_mode = 16210;

#[repr(C)]
pub struct inflate_state {
    pub strm: z_streamp,
    pub mode: inflate_mode,
    pub last: i32,
    pub wrap: i32,
    pub havedict: i32,
    pub flags: i32,
    pub dmax: u32,
    pub check: u32,
    pub total: u32,
    pub head: gz_headerp,
    pub wbits: u32,
    pub wsize: u32,
    pub whave: u32,
    pub wnext: u32,
    pub window: *mut u8,
    pub hold: u32,
    pub bits: u32,
    pub length: u32,
    pub offset: u32,
    pub extra: u32,
    pub lencode: *const code,
    pub distcode: *const code,
    pub lenbits: u32,
    pub distbits: u32,
    pub ncode: u32,
    pub nlen: u32,
    pub ndist: u32,
    pub have: u32,
    pub next: *mut code,
    pub lens: [u16; 320],
    pub work: [u16; 288],
    pub codes: [code; 1444],
    pub sane: i32,
    pub back: i32,
    pub was: u32,
}

pub const MAXBITS: u32 = 15;

unsafe extern "C" fn adler32(mut adler: uLong, mut buf: *const Bytef, mut len: uInt) -> uLong {
    let mut sum2: ::core::ffi::c_ulong = 0;
    let mut n: ::core::ffi::c_uint = 0;

    /* split Adler-32 into component sums */
    sum2 = ((adler >> 16) & 0xffff) as ::core::ffi::c_ulong;
    adler &= 0xffff as uLong;

    /* in case user likes doing a byte at a time, keep it fast */
    if len == 1 as uInt {
        adler = adler.wrapping_add(*buf.offset(0 as isize) as uLong);
        if adler >= BASE as uLong {
            adler = adler.wrapping_sub(BASE as uLong);
        }
        sum2 = sum2.wrapping_add(adler as ::core::ffi::c_ulong);
        if sum2 >= BASE as ::core::ffi::c_ulong {
            sum2 = sum2.wrapping_sub(BASE as ::core::ffi::c_ulong);
        }
        return adler | ((sum2 as uLong) << 16);
    }

    /* initial Adler-32 value (deferred check for len == 1 speed) */
    if buf == core::ptr::null() {
        return 1 as uLong;
    }

    /* in case short lengths are provided, keep it somewhat fast */
    if len < 16 as uInt {
        loop {
            let fresh50 = len;
            len = len.wrapping_sub(1);
            if !(fresh50 != 0) {
                break;
            }
            let fresh51 = buf;
            buf = buf.offset(1);
            adler = adler.wrapping_add(*fresh51 as uLong);
            sum2 = sum2.wrapping_add(adler as ::core::ffi::c_ulong);
        }
        if adler >= BASE as uLong {
            adler = adler.wrapping_sub(BASE as uLong);
        }
        MOD28!(sum2); /* only added so many BASE's */
        return adler | ((sum2 as uLong) << 16);
    }

    /* do length NMAX blocks -- requires just one modulo operation */
    while len >= NMAX as uInt {
        len = len.wrapping_sub(NMAX as uInt);
        n = (NMAX / 16) as ::core::ffi::c_uint; /* NMAX is divisible by 16 */
        loop {
            // DO16(buf): inflate.c's DO1 adds into the CALLER's adler/sum2, which a
            // hygienic prelude macro cannot name, so the 16 unrolled steps are written here.
            for k in 0..16 {
                adler = adler.wrapping_add(*buf.add(k) as uLong);
                sum2 = sum2.wrapping_add(adler as ::core::ffi::c_ulong);
            } /* 16 sums unrolled */
            buf = buf.offset(16 as isize);
            n = n.wrapping_sub(1);
            if !(n != 0) {
                break;
            }
        }
        MOD!(adler);
        MOD!(sum2);
    }

    /* do remaining bytes (less than NMAX, still just one modulo) */
    if len != 0 {
        /* avoid modulos if none remaining */
        while len >= 16 as uInt {
            len = len.wrapping_sub(16 as uInt);
            // DO16(buf): inflate.c's DO1 adds into the CALLER's adler/sum2, which a
            // hygienic prelude macro cannot name, so the 16 unrolled steps are written here.
            for k in 0..16 {
                adler = adler.wrapping_add(*buf.add(k) as uLong);
                sum2 = sum2.wrapping_add(adler as ::core::ffi::c_ulong);
            }
            buf = buf.offset(16 as isize);
        }
        loop {
            let fresh52 = len;
            len = len.wrapping_sub(1);
            if !(fresh52 != 0) {
                break;
            }
            let fresh53 = buf;
            buf = buf.offset(1);
            adler = adler.wrapping_add(*fresh53 as uLong);
            sum2 = sum2.wrapping_add(adler as ::core::ffi::c_ulong);
        }
        MOD!(adler);
        MOD!(sum2);
    }

    /* return recombined sums */
    return adler | ((sum2 as uLong) << 16);
}

unsafe extern "C" fn inflate_fast(mut strm: z_streamp, mut start: ::core::ffi::c_uint) {
    let mut state: *mut inflate_state = ::core::ptr::null_mut::<inflate_state>();
    let mut in_0: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut last: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut beg: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut end: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut wsize: ::core::ffi::c_uint = 0;
    let mut whave: ::core::ffi::c_uint = 0;
    let mut wnext: ::core::ffi::c_uint = 0;
    let mut window: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut hold: ::core::ffi::c_ulong = 0;
    let mut bits: ::core::ffi::c_uint = 0;
    let mut lcode: *const code = ::core::ptr::null::<code>();
    let mut dcode: *const code = ::core::ptr::null::<code>();
    let mut lmask: ::core::ffi::c_uint = 0;
    let mut dmask: ::core::ffi::c_uint = 0;
    let mut here: code = code {
        op: 0,
        bits: 0,
        val: 0,
    };
    let mut op: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_uint = 0;
    let mut dist: ::core::ffi::c_uint = 0;
    let mut from: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();

    // Compiled-out (#ifdef INFLATE_STRICT / INFLATE_ALLOW_INVALID_DISTANCE_TOOFAR_ARRR) constants.
    if false {
        let _ = (
            BAD,
            0,
            0,
            0,
        );
    }

    state = (*strm).state as *mut inflate_state;
    in_0 = (*strm).next_in as *const ::core::ffi::c_uchar;
    last = in_0.offset((*strm).avail_in.wrapping_sub(5 as uInt) as isize);
    out = (*strm).next_out as *mut ::core::ffi::c_uchar;
    beg = out.offset(-((start as uInt).wrapping_sub((*strm).avail_out) as isize));
    end = out.offset((*strm).avail_out.wrapping_sub(257 as uInt) as isize);
    wsize = (*state).wsize;
    whave = (*state).whave;
    wnext = (*state).wnext;
    window = (*state).window;
    hold = (*state).hold;
    bits = (*state).bits;
    lcode = (*state).lencode;
    dcode = (*state).distcode;
    lmask = ((1 as ::core::ffi::c_uint) << (*state).lenbits)
        .wrapping_sub(1 as ::core::ffi::c_uint);
    dmask = ((1 as ::core::ffi::c_uint) << (*state).distbits)
        .wrapping_sub(1 as ::core::ffi::c_uint);

    'do_loop: loop {
        if bits < 15 as ::core::ffi::c_uint {
            let fresh54 = in_0;
            in_0 = in_0.offset(1);
            hold = hold.wrapping_add((*fresh54 as ::core::ffi::c_ulong) << bits);
            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
            let fresh55 = in_0;
            in_0 = in_0.offset(1);
            hold = hold.wrapping_add((*fresh55 as ::core::ffi::c_ulong) << bits);
            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
        }
        here = *lcode.offset((hold & lmask as ::core::ffi::c_ulong) as isize);

        // at == 0: label dolen; at == 1: label dodist
        let mut at: u8 = 0;
        'dispatch: loop {
            if at == 0 {
                // dolen:
                op = here.bits as ::core::ffi::c_uint;
                hold >>= op;
                bits = bits.wrapping_sub(op);
                op = here.op as ::core::ffi::c_uint;
                if op == 0 as ::core::ffi::c_uint {
                    Tracevv!((
                        here.val >= 0x20 && here.val < 0x7f,
                        here.val,
                    ));
                    let fresh56 = out;
                    out = out.offset(1);
                    *fresh56 = here.val as ::core::ffi::c_uchar;
                    break 'dispatch;
                } else if (op & 16 as ::core::ffi::c_uint) != 0 {
                    len = here.val as ::core::ffi::c_uint;
                    op &= 15 as ::core::ffi::c_uint;
                    if op != 0 {
                        if bits < op {
                            let fresh57 = in_0;
                            in_0 = in_0.offset(1);
                            hold = hold.wrapping_add((*fresh57 as ::core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                        }
                        len = len.wrapping_add(
                            hold as ::core::ffi::c_uint
                                & ((1 as ::core::ffi::c_uint) << op)
                                    .wrapping_sub(1 as ::core::ffi::c_uint),
                        );
                        hold >>= op;
                        bits = bits.wrapping_sub(op);
                    }
                    Tracevv!(len);
                    if bits < 15 as ::core::ffi::c_uint {
                        let fresh58 = in_0;
                        in_0 = in_0.offset(1);
                        hold = hold.wrapping_add((*fresh58 as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                        let fresh59 = in_0;
                        in_0 = in_0.offset(1);
                        hold = hold.wrapping_add((*fresh59 as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                    }
                    here = *dcode.offset((hold & dmask as ::core::ffi::c_ulong) as isize);
                    // fall through to dodist:
                    at = 1;
                    continue 'dispatch;
                } else if (op & 64 as ::core::ffi::c_uint)
                    == 0 as ::core::ffi::c_uint
                {
                    here = *lcode.offset(
                        (here.val as ::core::ffi::c_ulong).wrapping_add(
                            hold & ((1 as ::core::ffi::c_uint) << op)
                                .wrapping_sub(1 as ::core::ffi::c_uint)
                                as ::core::ffi::c_ulong,
                        ) as isize,
                    );
                    // goto dolen;
                    at = 0;
                    continue 'dispatch;
                } else if (op & 32 as ::core::ffi::c_uint) != 0 {
                    Tracevv!(());
                    (*state).mode = TYPE;
                    break 'do_loop;
                } else {
                    (*strm).msg = b"invalid literal/length code\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    break 'do_loop;
                }
            } else {
                // dodist:
                op = here.bits as ::core::ffi::c_uint;
                hold >>= op;
                bits = bits.wrapping_sub(op);
                op = here.op as ::core::ffi::c_uint;
                if (op & 16 as ::core::ffi::c_uint) != 0 {
                    dist = here.val as ::core::ffi::c_uint;
                    op &= 15 as ::core::ffi::c_uint;
                    if bits < op {
                        let fresh60 = in_0;
                        in_0 = in_0.offset(1);
                        hold = hold.wrapping_add((*fresh60 as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                        if bits < op {
                            let fresh61 = in_0;
                            in_0 = in_0.offset(1);
                            hold = hold.wrapping_add((*fresh61 as ::core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                        }
                    }
                    dist = dist.wrapping_add(
                        hold as ::core::ffi::c_uint
                            & ((1 as ::core::ffi::c_uint) << op)
                                .wrapping_sub(1 as ::core::ffi::c_uint),
                    );
                    hold >>= op;
                    bits = bits.wrapping_sub(op);
                    Tracevv!(dist);
                    op = out.offset_from(beg) as ::core::ffi::c_longlong as ::core::ffi::c_uint;
                    if dist > op {
                        op = dist.wrapping_sub(op);
                        if op > whave {
                            if (*state).sane != 0 {
                                (*strm).msg = b"invalid distance too far back\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char;
                                (*state).mode = BAD;
                                break 'do_loop;
                            }
                        }
                        from = window;
                        if wnext == 0 as ::core::ffi::c_uint {
                            from = from.offset(wsize.wrapping_sub(op) as isize);
                            if op < len {
                                len = len.wrapping_sub(op);
                                loop {
                                    let fresh62 = from;
                                    from = from.offset(1);
                                    let fresh63 = out;
                                    out = out.offset(1);
                                    *fresh63 = *fresh62;
                                    op = op.wrapping_sub(1);
                                    if !(op != 0) {
                                        break;
                                    }
                                }
                                from = out.offset(-(dist as isize));
                            }
                        } else if wnext < op {
                            from = from.offset(wsize.wrapping_add(wnext).wrapping_sub(op) as isize);
                            op = op.wrapping_sub(wnext);
                            if op < len {
                                len = len.wrapping_sub(op);
                                loop {
                                    let fresh64 = from;
                                    from = from.offset(1);
                                    let fresh65 = out;
                                    out = out.offset(1);
                                    *fresh65 = *fresh64;
                                    op = op.wrapping_sub(1);
                                    if !(op != 0) {
                                        break;
                                    }
                                }
                                from = window;
                                if wnext < len {
                                    op = wnext;
                                    len = len.wrapping_sub(op);
                                    loop {
                                        let fresh66 = from;
                                        from = from.offset(1);
                                        let fresh67 = out;
                                        out = out.offset(1);
                                        *fresh67 = *fresh66;
                                        op = op.wrapping_sub(1);
                                        if !(op != 0) {
                                            break;
                                        }
                                    }
                                    from = out.offset(-(dist as isize));
                                }
                            }
                        } else {
                            from = from.offset(wnext.wrapping_sub(op) as isize);
                            if op < len {
                                len = len.wrapping_sub(op);
                                loop {
                                    let fresh68 = from;
                                    from = from.offset(1);
                                    let fresh69 = out;
                                    out = out.offset(1);
                                    *fresh69 = *fresh68;
                                    op = op.wrapping_sub(1);
                                    if !(op != 0) {
                                        break;
                                    }
                                }
                                from = out.offset(-(dist as isize));
                            }
                        }
                        while len > 2 as ::core::ffi::c_uint {
                            let fresh70 = from;
                            from = from.offset(1);
                            let fresh71 = out;
                            out = out.offset(1);
                            *fresh71 = *fresh70;
                            let fresh72 = from;
                            from = from.offset(1);
                            let fresh73 = out;
                            out = out.offset(1);
                            *fresh73 = *fresh72;
                            let fresh74 = from;
                            from = from.offset(1);
                            let fresh75 = out;
                            out = out.offset(1);
                            *fresh75 = *fresh74;
                            len = len.wrapping_sub(3 as ::core::ffi::c_uint);
                        }
                        if len != 0 {
                            let fresh76 = from;
                            from = from.offset(1);
                            let fresh77 = out;
                            out = out.offset(1);
                            *fresh77 = *fresh76;
                            if len > 1 as ::core::ffi::c_uint {
                                let fresh78 = from;
                                from = from.offset(1);
                                let fresh79 = out;
                                out = out.offset(1);
                                *fresh79 = *fresh78;
                            }
                        }
                    } else {
                        from = out.offset(-(dist as isize));
                        loop {
                            let fresh80 = from;
                            from = from.offset(1);
                            let fresh81 = out;
                            out = out.offset(1);
                            *fresh81 = *fresh80;
                            let fresh82 = from;
                            from = from.offset(1);
                            let fresh83 = out;
                            out = out.offset(1);
                            *fresh83 = *fresh82;
                            let fresh84 = from;
                            from = from.offset(1);
                            let fresh85 = out;
                            out = out.offset(1);
                            *fresh85 = *fresh84;
                            len = len.wrapping_sub(3 as ::core::ffi::c_uint);
                            if !(len > 2 as ::core::ffi::c_uint) {
                                break;
                            }
                        }
                        if len != 0 {
                            let fresh86 = from;
                            from = from.offset(1);
                            let fresh87 = out;
                            out = out.offset(1);
                            *fresh87 = *fresh86;
                            if len > 1 as ::core::ffi::c_uint {
                                let fresh88 = from;
                                from = from.offset(1);
                                let fresh89 = out;
                                out = out.offset(1);
                                *fresh89 = *fresh88;
                            }
                        }
                    }
                    break 'dispatch;
                } else if (op & 64 as ::core::ffi::c_uint)
                    == 0 as ::core::ffi::c_uint
                {
                    here = *dcode.offset(
                        (here.val as ::core::ffi::c_ulong).wrapping_add(
                            hold & ((1 as ::core::ffi::c_uint) << op)
                                .wrapping_sub(1 as ::core::ffi::c_uint)
                                as ::core::ffi::c_ulong,
                        ) as isize,
                    );
                    // goto dodist;
                    at = 1;
                    continue 'dispatch;
                } else {
                    (*strm).msg = b"invalid distance code\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    break 'do_loop;
                }
            }
        }

        if !(in_0 < last && out < end) {
            break;
        }
    }

    len = bits >> 3 as ::core::ffi::c_int;
    in_0 = in_0.offset(-(len as isize));
    bits = bits.wrapping_sub(len << 3 as ::core::ffi::c_int);
    hold &= ((1 as ::core::ffi::c_uint) << bits)
        .wrapping_sub(1 as ::core::ffi::c_uint)
        as ::core::ffi::c_ulong;
    (*strm).next_in = in_0 as *const Bytef;
    (*strm).next_out = out as *mut Bytef;
    (*strm).avail_in = (if in_0 < last {
        5 as ::core::ffi::c_longlong
            + last.offset_from(in_0) as ::core::ffi::c_longlong
    } else {
        5 as ::core::ffi::c_longlong
            - in_0.offset_from(last) as ::core::ffi::c_longlong
    }) as ::core::ffi::c_uint as uInt;
    (*strm).avail_out = (if out < end {
        257 as ::core::ffi::c_longlong
            + end.offset_from(out) as ::core::ffi::c_longlong
    } else {
        257 as ::core::ffi::c_longlong
            - out.offset_from(end) as ::core::ffi::c_longlong
    }) as ::core::ffi::c_uint as uInt;
    (*state).hold = hold;
    (*state).bits = bits;
}

unsafe extern "C" fn inflate_table(
    mut type_0: codetype,
    mut lens: *mut ::core::ffi::c_ushort,
    mut codes: ::core::ffi::c_uint,
    mut table: *mut *mut code,
    mut bits: *mut ::core::ffi::c_uint,
    mut work: *mut ::core::ffi::c_ushort,
) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_uint = 0;
    let mut sym: ::core::ffi::c_uint = 0;
    let mut min: ::core::ffi::c_uint = 0;
    let mut max: ::core::ffi::c_uint = 0;
    let mut root: ::core::ffi::c_uint = 0;
    let mut curr: ::core::ffi::c_uint = 0;
    let mut drop_0: ::core::ffi::c_uint = 0;
    let mut left: ::core::ffi::c_int = 0;
    let mut used: ::core::ffi::c_uint = 0;
    let mut huff: ::core::ffi::c_uint = 0;
    let mut incr: ::core::ffi::c_uint = 0;
    let mut fill: ::core::ffi::c_uint = 0;
    let mut low: ::core::ffi::c_uint = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    let mut here: code = code {
        op: 0,
        bits: 0,
        val: 0,
    };
    let mut next: *mut code = ::core::ptr::null_mut::<code>();
    let mut base: *const ::core::ffi::c_ushort = ::core::ptr::null::<::core::ffi::c_ushort>();
    let mut extra: *const ::core::ffi::c_ushort = ::core::ptr::null::<::core::ffi::c_ushort>();
    let mut match_0: ::core::ffi::c_uint = 0;
    let mut count: [::core::ffi::c_ushort; MAXBITS as usize + 1] =
        [0; MAXBITS as usize + 1];
    let mut offs: [::core::ffi::c_ushort; MAXBITS as usize + 1] =
        [0; MAXBITS as usize + 1];
    static lbase: [::core::ffi::c_ushort; 31] = [
        3, 4, 5, 6,
        7, 8, 9, 10,
        11, 13, 15, 17,
        19, 23, 27, 31,
        35, 43, 51, 59,
        67, 83, 99, 115,
        131, 163, 195, 227,
        258, 0, 0,
    ];
    static lext: [::core::ffi::c_ushort; 31] = [
        16, 16, 16, 16,
        16, 16, 16, 16,
        17, 17, 17, 17,
        18, 18, 18, 18,
        19, 19, 19, 19,
        20, 20, 20, 20,
        21, 21, 21, 21,
        16, 77, 202,
    ];
    static dbase: [::core::ffi::c_ushort; 32] = [
        1, 2, 3, 4,
        5, 7, 9, 13,
        17, 25, 33, 49,
        65, 97, 129, 193,
        257, 385, 513, 769,
        1025, 1537, 2049, 3073,
        4097, 6145,
        8193, 12289, 16385, 24577,
        0, 0,
    ];
    static dext: [::core::ffi::c_ushort; 32] = [
        16, 16, 16, 16,
        17, 17, 18, 18,
        19, 19, 20, 20,
        21, 21, 22, 22,
        23, 23, 24, 24,
        25, 25, 26, 26,
        27, 27,
        28, 28, 29, 29,
        64, 64,
    ];

    /* accumulate lengths for codes (assumes lens[] all in 0..MAXBITS) */
    len = 0;
    while len <= MAXBITS {
        count[len as usize] = 0;
        len = len.wrapping_add(1);
    }
    sym = 0;
    while sym < codes {
        count[*lens.offset(sym as isize) as usize] =
            count[*lens.offset(sym as isize) as usize].wrapping_add(1);
        sym = sym.wrapping_add(1);
    }

    /* bound code lengths, force root to be within code lengths */
    root = *bits;
    max = MAXBITS;
    while max >= 1 {
        if count[max as usize] as ::core::ffi::c_int != 0 {
            break;
        }
        max = max.wrapping_sub(1);
    }
    if root > max {
        root = max;
    }
    if max == 0 {
        /* no symbols to code at all */
        here.op = 64 as ::core::ffi::c_uchar; /* invalid code marker */
        here.bits = 1 as ::core::ffi::c_uchar;
        here.val = 0 as ::core::ffi::c_ushort;
        let fresh90 = *table;
        *table = (*table).offset(1);
        *fresh90 = here; /* make a table to force an error */
        let fresh91 = *table;
        *table = (*table).offset(1);
        *fresh91 = here;
        *bits = 1;
        return 0; /* no symbols, but wait for decoding to report error */
    }
    min = 1;
    while min < max {
        if count[min as usize] as ::core::ffi::c_int != 0 {
            break;
        }
        min = min.wrapping_add(1);
    }
    if root < min {
        root = min;
    }

    /* check for an over-subscribed or incomplete set of lengths */
    left = 1;
    len = 1;
    while len <= MAXBITS {
        left <<= 1;
        left -= count[len as usize] as ::core::ffi::c_int;
        if left < 0 {
            return -1; /* over-subscribed */
        }
        len = len.wrapping_add(1);
    }
    if left > 0
        && ((type_0 as ::core::ffi::c_int) == CODES
            || max != 1)
    {
        return -1; /* incomplete set */
    }

    /* generate offsets into symbol table for each length for sorting */
    offs[1 as usize] = 0;
    len = 1;
    while len < MAXBITS {
        offs[len.wrapping_add(1) as usize] =
            (offs[len as usize] as ::core::ffi::c_int + count[len as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_ushort;
        len = len.wrapping_add(1);
    }

    /* sort symbols by length, by symbol order within each length */
    sym = 0;
    while sym < codes {
        if *lens.offset(sym as isize) as ::core::ffi::c_int != 0 {
            let fresh92 = offs[*lens.offset(sym as isize) as usize];
            offs[*lens.offset(sym as isize) as usize] =
                offs[*lens.offset(sym as isize) as usize].wrapping_add(1);
            *work.offset(fresh92 as isize) = sym as ::core::ffi::c_ushort;
        }
        sym = sym.wrapping_add(1);
    }

    /* set up for code type */
    match type_0 as ::core::ffi::c_int {
        CODES => {
            extra = work as *const ::core::ffi::c_ushort;
            base = extra; /* dummy value--not used */
            match_0 = 20;
        }
        LENS => {
            base = &raw const lbase as *const ::core::ffi::c_ushort;
            extra = &raw const lext as *const ::core::ffi::c_ushort;
            match_0 = 257;
        }
        _ => {
            /* DISTS */
            base = &raw const dbase as *const ::core::ffi::c_ushort;
            extra = &raw const dext as *const ::core::ffi::c_ushort;
            match_0 = 0;
        }
    }

    /* initialize state for loop */
    huff = 0; /* starting code */
    sym = 0; /* starting code symbol */
    len = min; /* starting code length */
    next = *table; /* current table to fill in */
    curr = root; /* current table index bits */
    drop_0 = 0; /* current bits to drop from code for index */
    low = (-(1 as ::core::ffi::c_int)) as ::core::ffi::c_uint; /* trigger new sub-table when len > root */
    used = (1 as ::core::ffi::c_uint) << root; /* use root table entries */
    mask = used.wrapping_sub(1 as ::core::ffi::c_uint); /* mask for comparing low */

    /* check available table space */
    if ((type_0 as ::core::ffi::c_int) == LENS && used > ENOUGH_LENS)
        || ((type_0 as ::core::ffi::c_int) == DISTS && used > ENOUGH_DISTS)
    {
        return 1;
    }

    /* process all codes and make table entries */
    loop {
        /* create table entry */
        here.bits = len.wrapping_sub(drop_0) as ::core::ffi::c_uchar;
        if (*work.offset(sym as isize) as ::core::ffi::c_uint)
            .wrapping_add(1 as ::core::ffi::c_uint)
            < match_0
        {
            here.op = 0 as ::core::ffi::c_uchar;
            here.val = *work.offset(sym as isize);
        } else if *work.offset(sym as isize) as ::core::ffi::c_uint >= match_0 {
            here.op = *extra.offset(
                (*work.offset(sym as isize) as ::core::ffi::c_uint).wrapping_sub(match_0) as isize,
            ) as ::core::ffi::c_uchar;
            here.val = *base.offset(
                (*work.offset(sym as isize) as ::core::ffi::c_uint).wrapping_sub(match_0) as isize,
            );
        } else {
            here.op = (32 + 64) as ::core::ffi::c_uchar; /* end of block */
            here.val = 0 as ::core::ffi::c_ushort;
        }

        /* replicate for those indices with low len bits equal to huff */
        incr = (1 as ::core::ffi::c_uint) << len.wrapping_sub(drop_0);
        fill = (1 as ::core::ffi::c_uint) << curr;
        min = fill; /* save offset to next table */
        loop {
            fill = fill.wrapping_sub(incr);
            *next.offset((huff >> drop_0).wrapping_add(fill) as isize) = here;
            if !(fill != 0 as ::core::ffi::c_uint) {
                break;
            }
        }

        /* backwards increment the len-bit code huff */
        incr = (1 as ::core::ffi::c_uint)
            << len.wrapping_sub(1 as ::core::ffi::c_uint);
        while huff & incr != 0 {
            incr >>= 1;
        }
        if incr != 0 as ::core::ffi::c_uint {
            huff &= incr.wrapping_sub(1 as ::core::ffi::c_uint);
            huff = huff.wrapping_add(incr);
        } else {
            huff = 0 as ::core::ffi::c_uint;
        }

        /* go to next symbol, update count, len */
        sym = sym.wrapping_add(1);
        count[len as usize] = count[len as usize].wrapping_sub(1);
        if count[len as usize] as ::core::ffi::c_int == 0 {
            if len == max {
                break;
            }
            len = *lens.offset(*work.offset(sym as isize) as isize) as ::core::ffi::c_uint;
        }

        /* create new sub-table if needed */
        if len > root && (huff & mask) != low {
            /* if first time, transition to sub-tables */
            if drop_0 == 0 as ::core::ffi::c_uint {
                drop_0 = root;
            }

            /* increment past last table */
            next = next.offset(min as isize); /* here min is 1 << curr */

            /* determine length of next table */
            curr = len.wrapping_sub(drop_0);
            left = (1 as ::core::ffi::c_int) << curr;
            while curr.wrapping_add(drop_0) < max {
                left -= count[curr.wrapping_add(drop_0) as usize] as ::core::ffi::c_int;
                if left <= 0 {
                    break;
                }
                curr = curr.wrapping_add(1);
                left <<= 1;
            }

            /* check for enough space */
            used = used.wrapping_add((1 as ::core::ffi::c_uint) << curr);
            if ((type_0 as ::core::ffi::c_int) == LENS && used > ENOUGH_LENS)
                || ((type_0 as ::core::ffi::c_int) == DISTS && used > ENOUGH_DISTS)
            {
                return 1;
            }

            /* point entry in root table to sub-table */
            low = huff & mask;
            (*(*table).offset(low as isize)).op = curr as ::core::ffi::c_uchar;
            (*(*table).offset(low as isize)).bits = root as ::core::ffi::c_uchar;
            (*(*table).offset(low as isize)).val =
                next.offset_from(*table) as ::core::ffi::c_longlong as ::core::ffi::c_ushort;
        }
    }

    /* fill in remaining table entry if code is incomplete (guaranteed to have
       at most one remaining entry, since if the code is incomplete, the
       maximum code length that was allowed to get this far is one bit) */
    if huff != 0 as ::core::ffi::c_uint {
        here.op = 64 as ::core::ffi::c_uchar; /* invalid code marker */
        here.bits = len.wrapping_sub(drop_0) as ::core::ffi::c_uchar;
        here.val = 0 as ::core::ffi::c_ushort;
        *next.offset(huff as isize) = here;
    }

    /* set return parameters */
    *table = (*table).offset(used as isize);
    *bits = root;
    return 0;
}

unsafe extern "C" fn inflateStateCheck(strm: z_streamp) -> ::core::ffi::c_int {
    let mut state: *mut inflate_state;
    if strm == core::ptr::null_mut()
        || (*strm).zalloc.is_none()
        || (*strm).zfree.is_none()
    {
        return 1;
    }
    state = (*strm).state as *mut inflate_state;
    if state == core::ptr::null_mut()
        || (*state).strm != strm
        || ((*state).mode as ::core::ffi::c_uint) < HEAD as ::core::ffi::c_uint
        || ((*state).mode as ::core::ffi::c_uint) > SYNC as ::core::ffi::c_uint
    {
        return 1;
    }
    return 0;
}

unsafe extern "C" fn inflateResetKeep(mut strm: z_streamp) -> ::core::ffi::c_int {
    let mut state: *mut inflate_state;

    if inflateStateCheck(strm) != 0 {
        return Z_STREAM_ERROR;
    }
    state = (*strm).state as *mut inflate_state;
    (*state).total = 0 as ::core::ffi::c_ulong;
    (*strm).total_out = (*state).total as uLong;
    (*strm).total_in = (*strm).total_out;
    (*strm).msg = core::ptr::null_mut();
    if (*state).wrap != 0 {
        (*strm).adler = ((*state).wrap & 1 as ::core::ffi::c_int) as uLong;
    }
    (*state).mode = HEAD;
    (*state).last = 0 as ::core::ffi::c_int;
    (*state).havedict = 0 as ::core::ffi::c_int;
    (*state).dmax = 32768 as ::core::ffi::c_uint;
    (*state).head = core::ptr::null_mut();
    (*state).hold = 0 as ::core::ffi::c_ulong;
    (*state).bits = 0 as ::core::ffi::c_uint;
    (*state).next = &raw mut (*state).codes as *mut code;
    (*state).distcode = (*state).next;
    (*state).lencode = (*state).distcode;
    (*state).sane = 1 as ::core::ffi::c_int;
    (*state).back = -(1 as ::core::ffi::c_int);
    Tracev!((__iob_func().add(2), "inflate: reset\n"));
    return (Z_OK as i32);
}

unsafe extern "C" fn inflateReset(mut strm: z_streamp) -> ::core::ffi::c_int {
    let mut state: *mut inflate_state = ::core::ptr::null_mut::<inflate_state>();
    if inflateStateCheck(strm) != 0 {
        return Z_STREAM_ERROR;
    }
    state = (*strm).state as *mut inflate_state;
    (*state).wsize = 0;
    (*state).whave = 0;
    (*state).wnext = 0;
    return inflateResetKeep(strm);
}

unsafe extern "C" fn inflateReset2(
    mut strm: z_streamp,
    mut windowBits: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut wrap: ::core::ffi::c_int = 0;
    let mut state: *mut inflate_state = ::core::ptr::null_mut::<inflate_state>();

    /* get the state */
    if inflateStateCheck(strm) != 0 {
        return Z_STREAM_ERROR;
    }
    state = (*strm).state as *mut inflate_state;

    /* extract wrap request from windowBits parameter */
    if windowBits < 0 {
        wrap = 0;
        windowBits = -windowBits;
    } else {
        wrap = (windowBits >> 4) + 5;
        if windowBits < 48 {
            windowBits &= 15;
        }
    }

    /* set number of window bits, free window if different */
    if windowBits != 0
        && (windowBits < 8 || windowBits > 15)
    {
        return Z_STREAM_ERROR;
    }
    if (*state).window != core::ptr::null_mut() && (*state).wbits != windowBits as ::core::ffi::c_uint {
        ZFREE!(strm, (*state).window as voidpf);
        (*state).window = core::ptr::null_mut();
    }

    /* update state and reset the rest of it */
    (*state).wrap = wrap;
    (*state).wbits = windowBits as ::core::ffi::c_uint;
    return inflateReset(strm);
}
#[no_mangle]
pub unsafe extern "C" fn inflateInit2(strm: z_streamp, windowBits: i32) -> i32 {
    let mut ret: i32 = 0;
    let mut state: *mut inflate_state;

    (*strm).msg = core::ptr::null_mut(); /* in case we return an error */
    state = ZALLOC!(strm, 1, core::mem::size_of::<inflate_state>() as u32) as *mut inflate_state;
    if state == core::ptr::null_mut() {
        return Z_MEM_ERROR;
    }
    Tracev!((b"inflate: allocated\n\0".as_ptr() as *const i8));
    (*strm).state = state as *mut internal_state;
    (*state).strm = strm;
    (*state).window = core::ptr::null_mut();
    (*state).mode = HEAD; /* to pass state test in inflateReset2() */
    ret = inflateReset2(strm, windowBits);
    if ret != (Z_OK as i32) {
        ZFREE!(strm, state);
        (*strm).state = core::ptr::null_mut();
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn inflateInit(strm: z_streamp) -> i32 {
    return inflateInit2(strm, DEF_WBITS);
}

unsafe extern "C" fn fixedtables(state: *mut inflate_state) {
    static mut lenfix: [code; 512] = [
        code { op: 96 as u8, bits: 7 as u8, val: 0 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 80 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 16 as u16 }, code { op: 20 as u8, bits: 8 as u8, val: 115 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 31 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 112 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 48 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 192 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 10 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 96 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 32 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 160 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 0 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 128 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 64 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 224 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 6 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 88 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 24 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 144 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 59 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 120 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 56 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 208 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 17 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 104 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 40 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 176 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 8 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 136 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 72 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 240 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 4 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 84 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 20 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 227 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 43 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 116 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 52 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 200 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 13 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 100 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 36 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 168 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 4 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 132 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 68 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 232 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 8 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 92 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 28 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 152 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 83 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 124 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 60 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 216 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 23 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 108 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 44 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 184 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 12 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 140 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 76 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 248 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 3 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 82 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 18 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 163 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 35 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 114 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 50 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 196 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 11 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 98 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 34 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 164 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 2 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 130 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 66 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 228 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 7 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 90 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 26 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 148 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 67 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 122 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 58 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 212 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 19 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 106 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 42 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 180 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 10 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 138 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 74 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 244 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 5 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 86 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 22 as u16 }, code { op: 64 as u8, bits: 8 as u8, val: 0 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 51 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 118 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 54 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 204 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 15 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 102 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 38 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 172 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 6 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 134 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 70 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 236 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 9 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 94 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 30 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 156 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 99 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 126 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 62 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 220 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 27 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 110 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 46 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 188 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 14 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 142 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 78 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 252 as u16 },
        code { op: 96 as u8, bits: 7 as u8, val: 0 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 81 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 17 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 131 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 31 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 113 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 49 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 194 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 10 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 97 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 33 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 162 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 1 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 129 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 65 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 226 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 6 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 89 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 25 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 146 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 59 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 121 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 57 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 210 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 17 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 105 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 41 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 178 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 9 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 137 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 73 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 242 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 4 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 85 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 21 as u16 }, code { op: 16 as u8, bits: 8 as u8, val: 258 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 43 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 117 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 53 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 202 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 13 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 101 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 37 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 170 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 5 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 133 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 69 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 234 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 8 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 93 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 29 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 154 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 83 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 125 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 61 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 218 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 23 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 109 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 45 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 186 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 13 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 141 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 77 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 250 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 3 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 83 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 19 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 195 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 35 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 115 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 51 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 198 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 11 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 99 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 35 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 166 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 3 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 131 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 67 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 230 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 7 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 91 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 27 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 150 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 67 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 123 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 59 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 214 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 19 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 107 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 43 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 182 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 11 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 139 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 75 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 246 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 5 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 87 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 23 as u16 }, code { op: 64 as u8, bits: 8 as u8, val: 0 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 51 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 119 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 55 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 206 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 15 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 103 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 39 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 174 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 7 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 135 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 71 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 238 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 9 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 95 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 31 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 158 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 99 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 127 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 63 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 222 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 27 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 111 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 47 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 190 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 15 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 143 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 79 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 254 as u16 },
        code { op: 96 as u8, bits: 7 as u8, val: 0 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 80 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 16 as u16 }, code { op: 20 as u8, bits: 8 as u8, val: 115 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 31 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 112 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 48 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 193 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 10 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 96 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 32 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 161 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 0 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 128 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 64 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 225 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 6 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 88 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 24 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 145 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 59 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 120 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 56 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 209 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 17 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 104 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 40 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 177 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 8 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 136 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 72 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 241 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 4 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 84 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 20 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 227 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 43 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 116 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 52 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 201 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 13 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 100 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 36 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 169 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 4 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 132 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 68 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 233 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 8 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 92 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 28 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 153 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 83 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 124 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 60 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 217 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 23 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 108 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 44 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 185 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 12 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 140 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 76 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 249 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 3 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 82 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 18 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 163 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 35 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 114 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 50 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 197 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 11 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 98 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 34 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 165 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 2 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 130 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 66 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 229 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 7 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 90 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 26 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 149 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 67 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 122 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 58 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 213 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 19 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 106 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 42 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 181 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 10 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 138 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 74 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 245 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 5 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 86 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 22 as u16 }, code { op: 64 as u8, bits: 8 as u8, val: 0 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 51 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 118 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 54 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 205 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 15 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 102 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 38 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 173 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 6 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 134 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 70 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 237 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 9 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 94 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 30 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 157 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 99 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 126 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 62 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 221 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 27 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 110 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 46 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 189 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 14 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 142 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 78 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 253 as u16 },
        code { op: 96 as u8, bits: 7 as u8, val: 0 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 81 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 17 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 131 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 31 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 113 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 49 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 195 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 10 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 97 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 33 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 163 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 1 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 129 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 65 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 227 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 6 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 89 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 25 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 147 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 59 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 121 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 57 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 211 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 17 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 105 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 41 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 179 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 9 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 137 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 73 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 243 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 4 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 85 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 21 as u16 }, code { op: 16 as u8, bits: 8 as u8, val: 258 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 43 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 117 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 53 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 203 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 13 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 101 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 37 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 171 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 5 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 133 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 69 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 235 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 8 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 93 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 29 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 155 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 83 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 125 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 61 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 219 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 23 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 109 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 45 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 187 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 13 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 141 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 77 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 251 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 3 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 83 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 19 as u16 }, code { op: 21 as u8, bits: 8 as u8, val: 195 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 35 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 115 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 51 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 199 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 11 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 99 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 35 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 167 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 3 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 131 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 67 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 231 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 7 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 91 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 27 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 151 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 67 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 123 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 59 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 215 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 19 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 107 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 43 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 183 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 11 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 139 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 75 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 247 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 5 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 87 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 23 as u16 }, code { op: 64 as u8, bits: 8 as u8, val: 0 as u16 },
        code { op: 19 as u8, bits: 7 as u8, val: 51 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 119 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 55 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 207 as u16 },
        code { op: 17 as u8, bits: 7 as u8, val: 15 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 103 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 39 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 175 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 7 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 135 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 71 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 239 as u16 },
        code { op: 16 as u8, bits: 7 as u8, val: 9 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 95 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 31 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 159 as u16 },
        code { op: 20 as u8, bits: 7 as u8, val: 99 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 127 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 63 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 223 as u16 },
        code { op: 18 as u8, bits: 7 as u8, val: 27 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 111 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 47 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 191 as u16 },
        code { op: 0 as u8, bits: 8 as u8, val: 15 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 143 as u16 }, code { op: 0 as u8, bits: 8 as u8, val: 79 as u16 }, code { op: 0 as u8, bits: 9 as u8, val: 255 as u16 },
    ];
    static mut distfix: [code; 32] = [
        code { op: 16 as u8, bits: 5 as u8, val: 1 as u16 }, code { op: 23 as u8, bits: 5 as u8, val: 257 as u16 }, code { op: 19 as u8, bits: 5 as u8, val: 17 as u16 }, code { op: 27 as u8, bits: 5 as u8, val: 4097 as u16 },
        code { op: 17 as u8, bits: 5 as u8, val: 5 as u16 }, code { op: 25 as u8, bits: 5 as u8, val: 1025 as u16 }, code { op: 21 as u8, bits: 5 as u8, val: 65 as u16 }, code { op: 29 as u8, bits: 5 as u8, val: 16385 as u16 },
        code { op: 16 as u8, bits: 5 as u8, val: 3 as u16 }, code { op: 24 as u8, bits: 5 as u8, val: 513 as u16 }, code { op: 20 as u8, bits: 5 as u8, val: 33 as u16 }, code { op: 28 as u8, bits: 5 as u8, val: 8193 as u16 },
        code { op: 18 as u8, bits: 5 as u8, val: 9 as u16 }, code { op: 26 as u8, bits: 5 as u8, val: 2049 as u16 }, code { op: 22 as u8, bits: 5 as u8, val: 129 as u16 }, code { op: 64 as u8, bits: 5 as u8, val: 0 as u16 },
        code { op: 16 as u8, bits: 5 as u8, val: 2 as u16 }, code { op: 23 as u8, bits: 5 as u8, val: 385 as u16 }, code { op: 19 as u8, bits: 5 as u8, val: 25 as u16 }, code { op: 27 as u8, bits: 5 as u8, val: 6145 as u16 },
        code { op: 17 as u8, bits: 5 as u8, val: 7 as u16 }, code { op: 25 as u8, bits: 5 as u8, val: 1537 as u16 }, code { op: 21 as u8, bits: 5 as u8, val: 97 as u16 }, code { op: 29 as u8, bits: 5 as u8, val: 24577 as u16 },
        code { op: 16 as u8, bits: 5 as u8, val: 4 as u16 }, code { op: 24 as u8, bits: 5 as u8, val: 769 as u16 }, code { op: 20 as u8, bits: 5 as u8, val: 49 as u16 }, code { op: 28 as u8, bits: 5 as u8, val: 12289 as u16 },
        code { op: 18 as u8, bits: 5 as u8, val: 13 as u16 }, code { op: 26 as u8, bits: 5 as u8, val: 3073 as u16 }, code { op: 22 as u8, bits: 5 as u8, val: 193 as u16 }, code { op: 64 as u8, bits: 5 as u8, val: 0 as u16 },
    ];
    (*state).lencode = &raw const lenfix as *const code;
    (*state).lenbits = 9 as ::core::ffi::c_uint;
    (*state).distcode = &raw const distfix as *const code;
    (*state).distbits = 5 as ::core::ffi::c_uint;
}
unsafe extern "C" fn updatewindow( strm: z_streamp, end: *const Bytef, mut copy: c_uint ) -> c_int {
    let mut state: *mut inflate_state;
    let mut dist: c_uint;

    state = (*strm).state as *mut inflate_state;

    /* if it hasn't been done already, allocate space for the window */
    if (*state).window == core::ptr::null_mut() {
        (*state).window = ZALLOC!(strm, 1 << (*state).wbits,
                               core::mem::size_of::<u8>() as uInt) as *mut u8;
        if (*state).window == core::ptr::null_mut() { return 1; }
    }

    /* if window not in use yet, initialize */
    if (*state).wsize == 0 {
        (*state).wsize = 1 << (*state).wbits;
        (*state).wnext = 0;
        (*state).whave = 0;
    }

    /* copy state->wsize or less output bytes into the circular window */
    if copy >= (*state).wsize {
        zmemcpy((*state).window as *mut c_void,
            end.offset(-((*state).wsize as isize)) as *const c_void,
            (*state).wsize as usize);
        (*state).wnext = 0;
        (*state).whave = (*state).wsize;
    }
    else {
        dist = (*state).wsize.wrapping_sub((*state).wnext);
        if dist > copy { dist = copy; }
        zmemcpy(((*state).window).offset((*state).wnext as isize) as *mut c_void,
            end.offset(-(copy as isize)) as *const c_void,
            dist as usize);
        copy = copy.wrapping_sub(dist);
        if copy != 0 {
            zmemcpy((*state).window as *mut c_void,
                end.offset(-(copy as isize)) as *const c_void,
                copy as usize);
            (*state).wnext = copy;
            (*state).whave = (*state).wsize;
        }
        else {
            (*state).wnext = (*state).wnext.wrapping_add(dist);
            if (*state).wnext == (*state).wsize { (*state).wnext = 0; }
            if (*state).whave < (*state).wsize { (*state).whave = (*state).whave.wrapping_add(dist); }
        }
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn inflate(mut strm: z_streamp, mut flush: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut state: *mut inflate_state = ::core::ptr::null_mut::<inflate_state>();
    let mut next: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut put: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut have: ::core::ffi::c_uint = 0;
    let mut left: ::core::ffi::c_uint = 0;
    let mut hold: ::core::ffi::c_ulong = 0;
    let mut bits: ::core::ffi::c_uint = 0;
    let mut in_0: ::core::ffi::c_uint = 0;
    let mut out: ::core::ffi::c_uint = 0;
    let mut copy: ::core::ffi::c_uint = 0;
    let mut from: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut here: code = code { op: 0, bits: 0, val: 0 };
    let mut last: code = code { op: 0, bits: 0, val: 0 };
    let mut len: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut hbuf: [::core::ffi::c_uchar; 4] = [0; 4];
    static order: [::core::ffi::c_ushort; 19] = [
        16 as ::core::ffi::c_ushort,
        17 as ::core::ffi::c_ushort,
        18 as ::core::ffi::c_ushort,
        0 as ::core::ffi::c_ushort,
        8 as ::core::ffi::c_ushort,
        7 as ::core::ffi::c_ushort,
        9 as ::core::ffi::c_ushort,
        6 as ::core::ffi::c_ushort,
        10 as ::core::ffi::c_ushort,
        5 as ::core::ffi::c_ushort,
        11 as ::core::ffi::c_ushort,
        4 as ::core::ffi::c_ushort,
        12 as ::core::ffi::c_ushort,
        3 as ::core::ffi::c_ushort,
        13 as ::core::ffi::c_ushort,
        2 as ::core::ffi::c_ushort,
        14 as ::core::ffi::c_ushort,
        1 as ::core::ffi::c_ushort,
        15 as ::core::ffi::c_ushort,
    ];

    if inflateStateCheck(strm) != 0
        || (*strm).next_out == core::ptr::null_mut()
        || ((*strm).next_in == core::ptr::null()
            && (*strm).avail_in != (0 as uInt))
    {
        return Z_STREAM_ERROR;
    }

    state = (*strm).state as *mut inflate_state;
    if (*state).mode as ::core::ffi::c_uint == TYPE as ::core::ffi::c_uint {
        (*state).mode = TYPEDO;
    }
    // LOAD()
    put = (*strm).next_out as *mut ::core::ffi::c_uchar;
    left = (*strm).avail_out as ::core::ffi::c_uint;
    next = (*strm).next_in as *const ::core::ffi::c_uchar;
    have = (*strm).avail_in as ::core::ffi::c_uint;
    hold = (*state).hold;
    bits = (*state).bits;
    in_0 = have;
    out = left;
    ret = (Z_OK as i32);

    'inf_leave: {
        'sw: loop {
            let m: ::core::ffi::c_uint = (*state).mode as ::core::ffi::c_uint;
            let at: ::core::ffi::c_uint = if m == HEAD as ::core::ffi::c_uint { 0 }
                else if m == FLAGS as ::core::ffi::c_uint { 1 }
                else if m == TIME as ::core::ffi::c_uint { 2 }
                else if m == OS as ::core::ffi::c_uint { 3 }
                else if m == EXLEN as ::core::ffi::c_uint { 4 }
                else if m == EXTRA as ::core::ffi::c_uint { 5 }
                else if m == NAME as ::core::ffi::c_uint { 6 }
                else if m == COMMENT as ::core::ffi::c_uint { 7 }
                else if m == HCRC as ::core::ffi::c_uint { 8 }
                else if m == DICTID as ::core::ffi::c_uint { 9 }
                else if m == DICT as ::core::ffi::c_uint { 10 }
                else if m == TYPE as ::core::ffi::c_uint { 11 }
                else if m == TYPEDO as ::core::ffi::c_uint { 12 }
                else if m == STORED as ::core::ffi::c_uint { 13 }
                else if m == COPY_ as ::core::ffi::c_uint { 14 }
                else if m == COPY as ::core::ffi::c_uint { 15 }
                else if m == TABLE as ::core::ffi::c_uint { 16 }
                else if m == LENLENS as ::core::ffi::c_uint { 17 }
                else if m == CODELENS as ::core::ffi::c_uint { 18 }
                else if m == LEN_ as ::core::ffi::c_uint { 19 }
                else if m == LEN as ::core::ffi::c_uint { 20 }
                else if m == LENEXT as ::core::ffi::c_uint { 21 }
                else if m == DIST as ::core::ffi::c_uint { 22 }
                else if m == DISTEXT as ::core::ffi::c_uint { 23 }
                else if m == MATCH as ::core::ffi::c_uint { 24 }
                else if m == LIT as ::core::ffi::c_uint { 25 }
                else if m == CHECK as ::core::ffi::c_uint { 26 }
                else if m == LENGTH as ::core::ffi::c_uint { 27 }
                else if m == DONE as ::core::ffi::c_uint { 28 }
                else if m == BAD as ::core::ffi::c_uint { 29 }
                else if m == MEM as ::core::ffi::c_uint { 30 }
                else if m == SYNC as ::core::ffi::c_uint { 31 }
                else { 31 };

            // ---- case HEAD
            if at <= 0 {
                if (*state).wrap == (0 as ::core::ffi::c_int) {
                    (*state).mode = TYPEDO;
                    continue 'sw;
                }
                while bits < (16 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                if ((*state).wrap & (2 as ::core::ffi::c_int)) != 0
                    && hold == (0x8b1f as ::core::ffi::c_ulong)
                {
                    if (*state).wbits == (0 as ::core::ffi::c_uint) {
                        (*state).wbits = 15 as ::core::ffi::c_uint;
                    }
                    (*state).check = RtlComputeCrc32(
                        0 as DWORD,
                        core::ptr::null(),
                        0 as DWORD,
                    ) as ::core::ffi::c_ulong;
                    // CRC2(state->check, hold)
                    hbuf[0] = hold as ::core::ffi::c_uchar;
                    hbuf[1] = (hold >> 8) as ::core::ffi::c_uchar;
                    (*state).check = RtlComputeCrc32(
                        (*state).check as DWORD,
                        &raw mut hbuf as *mut ::core::ffi::c_uchar,
                        2 as DWORD,
                    ) as ::core::ffi::c_ulong;
                    // INITBITS()
                    hold = 0;
                    bits = 0;
                    (*state).mode = FLAGS;
                    continue 'sw;
                }
                (*state).flags = 0 as ::core::ffi::c_int;
                if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).done = -(1 as ::core::ffi::c_int);
                }
                if ((*state).wrap & (1 as ::core::ffi::c_int)) == 0
                    || (((((hold as ::core::ffi::c_uint)
                        & (((1 as ::core::ffi::c_uint) << (8 as ::core::ffi::c_uint))
                            .wrapping_sub(1)))
                        << (8 as ::core::ffi::c_uint)) as ::core::ffi::c_ulong)
                        .wrapping_add(hold >> (8 as ::core::ffi::c_uint))
                        % (31 as ::core::ffi::c_ulong))
                        != 0
                {
                    (*strm).msg = b"incorrect header check\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                if ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (4 as ::core::ffi::c_uint))
                        .wrapping_sub(1)))
                    != (Z_DEFLATED as ::core::ffi::c_uint)
                {
                    (*strm).msg = b"unknown compression method\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                // DROPBITS(4)
                hold >>= 4 as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(4 as ::core::ffi::c_uint);
                len = ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (4 as ::core::ffi::c_uint))
                        .wrapping_sub(1)))
                    .wrapping_add(8 as ::core::ffi::c_uint);
                if (*state).wbits == (0 as ::core::ffi::c_uint) {
                    (*state).wbits = len;
                }
                if len > (15 as ::core::ffi::c_uint) || len > (*state).wbits {
                    (*strm).msg = b"invalid window size\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).dmax = (1 as ::core::ffi::c_uint) << len;
                (*state).check = adler32(
                    0 as uLong,
                    core::ptr::null(),
                    0 as uInt,
                ) as ::core::ffi::c_ulong;
                (*strm).adler = (*state).check as uLong;
                (*state).mode = if hold & (0x200 as ::core::ffi::c_ulong) != 0 {
                    DICTID
                } else {
                    TYPE
                };
                hold = 0;
                bits = 0;
                continue 'sw;
            }

            // ---- case FLAGS (falls through)
            if at <= 1 {
                while bits < (16 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                (*state).flags = hold as ::core::ffi::c_int;
                if ((*state).flags & (0xff as ::core::ffi::c_int)) != (Z_DEFLATED as ::core::ffi::c_int) {
                    (*strm).msg = b"unknown compression method\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                if ((*state).flags & (0xe000 as ::core::ffi::c_int)) != 0 {
                    (*strm).msg = b"unknown header flags set\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).text = (((hold >> (8 as ::core::ffi::c_uint))
                        & (1 as ::core::ffi::c_ulong)) as ::core::ffi::c_int);
                }
                if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                    && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                {
                    hbuf[0] = hold as ::core::ffi::c_uchar;
                    hbuf[1] = (hold >> 8) as ::core::ffi::c_uchar;
                    (*state).check = RtlComputeCrc32(
                        (*state).check as DWORD,
                        &raw mut hbuf as *mut ::core::ffi::c_uchar,
                        2 as DWORD,
                    ) as ::core::ffi::c_ulong;
                }
                hold = 0;
                bits = 0;
                (*state).mode = TIME;
            }

            // ---- case TIME (falls through)
            if at <= 2 {
                while bits < (32 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).time = hold as uLong;
                }
                if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                    && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                {
                    hbuf[0] = hold as ::core::ffi::c_uchar;
                    hbuf[1] = (hold >> 8) as ::core::ffi::c_uchar;
                    hbuf[2] = (hold >> 16) as ::core::ffi::c_uchar;
                    hbuf[3] = (hold >> 24) as ::core::ffi::c_uchar;
                    (*state).check = RtlComputeCrc32(
                        (*state).check as DWORD,
                        &raw mut hbuf as *mut ::core::ffi::c_uchar,
                        4 as DWORD,
                    ) as ::core::ffi::c_ulong;
                }
                hold = 0;
                bits = 0;
                (*state).mode = OS;
            }

            // ---- case OS (falls through)
            if at <= 3 {
                while bits < (16 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).xflags = (hold & (0xff as ::core::ffi::c_ulong)) as ::core::ffi::c_int;
                    (*(*state).head).os = (hold >> (8 as ::core::ffi::c_uint)) as ::core::ffi::c_int;
                }
                if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                    && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                {
                    hbuf[0] = hold as ::core::ffi::c_uchar;
                    hbuf[1] = (hold >> 8) as ::core::ffi::c_uchar;
                    (*state).check = RtlComputeCrc32(
                        (*state).check as DWORD,
                        &raw mut hbuf as *mut ::core::ffi::c_uchar,
                        2 as DWORD,
                    ) as ::core::ffi::c_ulong;
                }
                hold = 0;
                bits = 0;
                (*state).mode = EXLEN;
            }

            // ---- case EXLEN (falls through)
            if at <= 4 {
                if ((*state).flags & (0x0400 as ::core::ffi::c_int)) != 0 {
                    while bits < (16 as ::core::ffi::c_uint) {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    (*state).length = hold as ::core::ffi::c_uint;
                    if (*state).head != core::ptr::null_mut() {
                        (*(*state).head).extra_len = hold as ::core::ffi::c_uint as uInt;
                    }
                    if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                        && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                    {
                        hbuf[0] = hold as ::core::ffi::c_uchar;
                        hbuf[1] = (hold >> 8) as ::core::ffi::c_uchar;
                        (*state).check = RtlComputeCrc32(
                            (*state).check as DWORD,
                            &raw mut hbuf as *mut ::core::ffi::c_uchar,
                            2 as DWORD,
                        ) as ::core::ffi::c_ulong;
                    }
                    hold = 0;
                    bits = 0;
                } else if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).extra = core::ptr::null_mut();
                }
                (*state).mode = EXTRA;
            }

            // ---- case EXTRA (falls through)
            if at <= 5 {
                if ((*state).flags & (0x0400 as ::core::ffi::c_int)) != 0 {
                    copy = (*state).length;
                    if copy > have {
                        copy = have;
                    }
                    if copy != 0 {
                        if (*state).head != core::ptr::null_mut()
                            && (*(*state).head).extra != core::ptr::null_mut()
                        {
                            len = ((*(*state).head).extra_len as ::core::ffi::c_uint).wrapping_sub((*state).length);
                            zmemcpy(
                                (*(*state).head).extra.offset(len as isize) as *mut ::core::ffi::c_void,
                                next as *const ::core::ffi::c_void,
                                (if len.wrapping_add(copy) > (*(*state).head).extra_max {
                                    ((*(*state).head).extra_max as ::core::ffi::c_uint).wrapping_sub(len)
                                } else {
                                    copy
                                }) as size_t,
                            );
                        }
                        if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                            && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                        {
                            (*state).check = RtlComputeCrc32(
                                (*state).check as DWORD,
                                next as *const BYTE,
                                copy as DWORD,
                            ) as ::core::ffi::c_ulong;
                        }
                        have = have.wrapping_sub(copy);
                        next = next.offset(copy as isize);
                        (*state).length = (*state).length.wrapping_sub(copy);
                    }
                    if (*state).length != 0 {
                        break 'inf_leave;
                    }
                }
                (*state).length = 0 as ::core::ffi::c_uint;
                (*state).mode = NAME;
            }

            // ---- case NAME (falls through)
            if at <= 6 {
                if ((*state).flags & (0x0800 as ::core::ffi::c_int)) != 0 {
                    if have == (0 as ::core::ffi::c_uint) {
                        break 'inf_leave;
                    }
                    copy = 0 as ::core::ffi::c_uint;
                    loop {
                        let idx = copy;
                        copy = copy.wrapping_add(1);
                        len = (*next.offset(idx as isize)) as ::core::ffi::c_uint;
                        if (*state).head != core::ptr::null_mut()
                            && (*(*state).head).name != core::ptr::null_mut()
                            && (*state).length < (*(*state).head).name_max
                        {
                            let fresh = (*state).length;
                            (*state).length = (*state).length.wrapping_add(1);
                            *(*(*state).head).name.offset(fresh as isize) = len as Bytef;
                        }
                        if !(len != 0 && copy < have) {
                            break;
                        }
                    }
                    if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                        && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                    {
                        (*state).check = RtlComputeCrc32(
                            (*state).check as DWORD,
                            next as *const BYTE,
                            copy as DWORD,
                        ) as ::core::ffi::c_ulong;
                    }
                    have = have.wrapping_sub(copy);
                    next = next.offset(copy as isize);
                    if len != 0 {
                        break 'inf_leave;
                    }
                } else if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).name = core::ptr::null_mut();
                }
                (*state).length = 0 as ::core::ffi::c_uint;
                (*state).mode = COMMENT;
            }

            // ---- case COMMENT (falls through)
            if at <= 7 {
                if ((*state).flags & (0x1000 as ::core::ffi::c_int)) != 0 {
                    if have == (0 as ::core::ffi::c_uint) {
                        break 'inf_leave;
                    }
                    copy = 0 as ::core::ffi::c_uint;
                    loop {
                        let idx = copy;
                        copy = copy.wrapping_add(1);
                        len = (*next.offset(idx as isize)) as ::core::ffi::c_uint;
                        if (*state).head != core::ptr::null_mut()
                            && (*(*state).head).comment != core::ptr::null_mut()
                            && (*state).length < (*(*state).head).comm_max
                        {
                            let fresh = (*state).length;
                            (*state).length = (*state).length.wrapping_add(1);
                            *(*(*state).head).comment.offset(fresh as isize) = len as Bytef;
                        }
                        if !(len != 0 && copy < have) {
                            break;
                        }
                    }
                    if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0
                        && ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                    {
                        (*state).check = RtlComputeCrc32(
                            (*state).check as DWORD,
                            next as *const BYTE,
                            copy as DWORD,
                        ) as ::core::ffi::c_ulong;
                    }
                    have = have.wrapping_sub(copy);
                    next = next.offset(copy as isize);
                    if len != 0 {
                        break 'inf_leave;
                    }
                } else if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).comment = core::ptr::null_mut();
                }
                (*state).mode = HCRC;
            }

            // ---- case HCRC
            if at <= 8 {
                if ((*state).flags & (0x0200 as ::core::ffi::c_int)) != 0 {
                    while bits < (16 as ::core::ffi::c_uint) {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    if ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                        && hold != ((*state).check & (0xffff as ::core::ffi::c_ulong))
                    {
                        (*strm).msg = b"header crc mismatch\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                        (*state).mode = BAD;
                        continue 'sw;
                    }
                    hold = 0;
                    bits = 0;
                }
                if (*state).head != core::ptr::null_mut() {
                    (*(*state).head).hcrc = (((*state).flags >> (9 as ::core::ffi::c_int))
                        & (1 as ::core::ffi::c_int));
                    (*(*state).head).done = 1 as ::core::ffi::c_int;
                }
                (*state).check = RtlComputeCrc32(
                    0 as DWORD,
                    core::ptr::null(),
                    0 as DWORD,
                ) as ::core::ffi::c_ulong;
                (*strm).adler = (*state).check as uLong;
                (*state).mode = TYPE;
                continue 'sw;
            }

            // ---- case DICTID (falls through)
            if at <= 9 {
                while bits < (32 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                // ZSWAP32(hold)
                (*state).check = ((hold >> 24) & 0xff)
                    .wrapping_add((hold >> 8) & 0xff00)
                    .wrapping_add((hold & 0xff00) << 8)
                    .wrapping_add((hold & 0xff) << 24);
                (*strm).adler = (*state).check as uLong;
                hold = 0;
                bits = 0;
                (*state).mode = DICT;
            }

            // ---- case DICT (falls through)
            if at <= 10 {
                if (*state).havedict == (0 as ::core::ffi::c_int) {
                    // RESTORE()
                    (*strm).next_out = put as *mut Bytef;
                    (*strm).avail_out = left as uInt;
                    (*strm).next_in = next as *const Bytef;
                    (*strm).avail_in = have as uInt;
                    (*state).hold = hold;
                    (*state).bits = bits;
                    return (Z_NEED_DICT as i32);
                }
                (*state).check = adler32(
                    0 as uLong,
                    core::ptr::null(),
                    0 as uInt,
                ) as ::core::ffi::c_ulong;
                (*strm).adler = (*state).check as uLong;
                (*state).mode = TYPE;
            }

            // ---- case TYPE (falls through)
            if at <= 11 {
                if flush == (Z_BLOCK as ::core::ffi::c_int)
                    || flush == (Z_TREES as ::core::ffi::c_int)
                {
                    break 'inf_leave;
                }
            }

            // ---- case TYPEDO (falls through into nothing; ends with break)
            if at <= 12 {
                if (*state).last != 0 {
                    hold >>= bits & 7;
                    bits = bits.wrapping_sub(bits & 7);
                    (*state).mode = CHECK;
                    continue 'sw;
                }
                while bits < (3 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                (*state).last = ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (1 as ::core::ffi::c_uint))
                        .wrapping_sub(1))) as ::core::ffi::c_int;
                // DROPBITS(1)
                hold >>= 1 as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(1 as ::core::ffi::c_uint);
                match ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (2 as ::core::ffi::c_uint))
                        .wrapping_sub(1)))
                {
                    0 => {
                        (*state).mode = STORED;
                    }
                    1 => {
                        fixedtables(state);
                        (*state).mode = LEN_;
                        if flush == (Z_TREES as ::core::ffi::c_int) {
                            hold >>= 2 as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(2 as ::core::ffi::c_uint);
                            break 'inf_leave;
                        }
                    }
                    2 => {
                        (*state).mode = TABLE;
                    }
                    3 => {
                        (*strm).msg = b"invalid block type\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                        (*state).mode = BAD;
                    }
                    _ => {}
                }
                // DROPBITS(2)
                hold >>= 2 as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(2 as ::core::ffi::c_uint);
                continue 'sw;
            }

            // ---- case STORED (falls through)
            if at <= 13 {
                hold >>= bits & 7;
                bits = bits.wrapping_sub(bits & 7);
                while bits < (32 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                if (hold & (0xffff as ::core::ffi::c_ulong))
                    != ((hold >> (16 as ::core::ffi::c_uint)) ^ (0xffff as ::core::ffi::c_ulong))
                {
                    (*strm).msg = b"invalid stored block lengths\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).length = (hold as ::core::ffi::c_uint) & (0xffff as ::core::ffi::c_uint);
                hold = 0;
                bits = 0;
                (*state).mode = COPY_;
                if flush == (Z_TREES as ::core::ffi::c_int) {
                    break 'inf_leave;
                }
            }

            // ---- case COPY_ (falls through)
            if at <= 14 {
                (*state).mode = COPY;
            }

            // ---- case COPY (ends with continue)
            if at <= 15 {
                copy = (*state).length;
                if copy != 0 {
                    if copy > have {
                        copy = have;
                    }
                    if copy > left {
                        copy = left;
                    }
                    if copy == (0 as ::core::ffi::c_uint) {
                        break 'inf_leave;
                    }
                    zmemcpy(
                        put as *mut ::core::ffi::c_void,
                        next as *const ::core::ffi::c_void,
                        copy as size_t,
                    );
                    have = have.wrapping_sub(copy);
                    next = next.offset(copy as isize);
                    left = left.wrapping_sub(copy);
                    put = put.offset(copy as isize);
                    (*state).length = (*state).length.wrapping_sub(copy);
                    continue 'sw;
                }
                (*state).mode = TYPE;
                continue 'sw;
            }

            // ---- case TABLE
            if at <= 16 {
                while bits < (14 as ::core::ffi::c_uint) {
                    if have == 0 { break 'inf_leave; }
                    have = have.wrapping_sub(1);
                    let fresh = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8);
                }
                (*state).nlen = ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (5 as ::core::ffi::c_uint))
                        .wrapping_sub(1)))
                    .wrapping_add(257 as ::core::ffi::c_uint);
                hold >>= 5 as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(5 as ::core::ffi::c_uint);
                (*state).ndist = ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (5 as ::core::ffi::c_uint))
                        .wrapping_sub(1)))
                    .wrapping_add(1 as ::core::ffi::c_uint);
                hold >>= 5 as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(5 as ::core::ffi::c_uint);
                (*state).ncode = ((hold as ::core::ffi::c_uint)
                    & (((1 as ::core::ffi::c_uint) << (4 as ::core::ffi::c_uint))
                        .wrapping_sub(1)))
                    .wrapping_add(4 as ::core::ffi::c_uint);
                hold >>= 4 as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(4 as ::core::ffi::c_uint);
                if (*state).nlen > (286 as ::core::ffi::c_uint)
                    || (*state).ndist > (30 as ::core::ffi::c_uint)
                {
                    (*strm).msg = b"too many length or distance symbols\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).have = 0 as ::core::ffi::c_uint;
                (*state).mode = LENLENS;
                continue 'sw;
            }

            // ---- case LENLENS
            if at <= 17 {
                while (*state).have < (*state).ncode {
                    while bits < (3 as ::core::ffi::c_uint) {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    let fresh2 = (*state).have;
                    (*state).have = (*state).have.wrapping_add(1);
                    (*state).lens[order[fresh2 as usize] as usize] = ((hold as ::core::ffi::c_uint)
                        & (((1 as ::core::ffi::c_uint) << (3 as ::core::ffi::c_uint))
                            .wrapping_sub(1))) as ::core::ffi::c_ushort;
                    hold >>= 3 as ::core::ffi::c_uint;
                    bits = bits.wrapping_sub(3 as ::core::ffi::c_uint);
                }
                while (*state).have < (19 as ::core::ffi::c_uint) {
                    let fresh3 = (*state).have;
                    (*state).have = (*state).have.wrapping_add(1);
                    (*state).lens[order[fresh3 as usize] as usize] = 0 as ::core::ffi::c_ushort;
                }
                (*state).next = &raw mut (*state).codes as *mut code;
                (*state).lencode = (*state).next as *const code;
                (*state).lenbits = 7 as ::core::ffi::c_uint;
                ret = inflate_table(
                    CODES,
                    &raw mut (*state).lens as *mut ::core::ffi::c_ushort,
                    19 as ::core::ffi::c_uint,
                    &raw mut (*state).next,
                    &raw mut (*state).lenbits,
                    &raw mut (*state).work as *mut ::core::ffi::c_ushort,
                );
                if ret != 0 {
                    (*strm).msg = b"invalid code lengths set\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).have = 0 as ::core::ffi::c_uint;
                (*state).mode = CODELENS;
                continue 'sw;
            }

            // ---- case CODELENS
            if at <= 18 {
                while (*state).have < (*state).nlen + (*state).ndist {
                    loop {
                        here = *(*state).lencode.offset(
                            (((hold as ::core::ffi::c_uint)
                                & (((1 as ::core::ffi::c_uint) << (*state).lenbits).wrapping_sub(1)))) as isize,
                        );
                        if (here.bits as ::core::ffi::c_uint) <= bits {
                            break;
                        }
                        loop {
                            if have == (0 as ::core::ffi::c_uint) {
                                break 'inf_leave;
                            }
                            have = have.wrapping_sub(1);
                            let fresh = next;
                            next = next.offset(1);
                            hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                            if !((0 as ::core::ffi::c_int) != 0) {
                                break;
                            }
                        }
                    }
                    if (here.val as ::core::ffi::c_int) < (16 as ::core::ffi::c_int) {
                        hold >>= here.bits as ::core::ffi::c_uint;
                        bits = bits.wrapping_sub(here.bits as ::core::ffi::c_uint);
                        let fresh4 = (*state).have;
                        (*state).have = (*state).have.wrapping_add(1);
                        (*state).lens[fresh4 as usize] = here.val;
                    } else {
                        if (here.val as ::core::ffi::c_int) == (16 as ::core::ffi::c_int) {
                            while bits < (here.bits as ::core::ffi::c_uint)
                                .wrapping_add(2 as ::core::ffi::c_uint)
                            {
                                if have == 0 { break 'inf_leave; }
                                have = have.wrapping_sub(1);
                                let fresh = next;
                                next = next.offset(1);
                                hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            hold >>= here.bits as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(here.bits as ::core::ffi::c_uint);
                            if (*state).have == (0 as ::core::ffi::c_uint) {
                                (*strm).msg = b"invalid bit length repeat\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                                (*state).mode = BAD;
                                break;
                            }
                            len = (*state).lens[((*state).have.wrapping_sub(1 as ::core::ffi::c_uint)) as usize]
                                as ::core::ffi::c_uint;
                            copy = (3 as ::core::ffi::c_uint).wrapping_add(
                                ((hold as ::core::ffi::c_uint)
                                    & (((1 as ::core::ffi::c_uint) << (2 as ::core::ffi::c_uint))
                                        .wrapping_sub(1))),
                            );
                            hold >>= 2 as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(2 as ::core::ffi::c_uint);
                        } else if (here.val as ::core::ffi::c_int) == (17 as ::core::ffi::c_int) {
                            while bits < (here.bits as ::core::ffi::c_uint)
                                .wrapping_add(3 as ::core::ffi::c_uint)
                            {
                                if have == 0 { break 'inf_leave; }
                                have = have.wrapping_sub(1);
                                let fresh = next;
                                next = next.offset(1);
                                hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            hold >>= here.bits as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(here.bits as ::core::ffi::c_uint);
                            len = 0 as ::core::ffi::c_uint;
                            copy = (3 as ::core::ffi::c_uint).wrapping_add(
                                ((hold as ::core::ffi::c_uint)
                                    & (((1 as ::core::ffi::c_uint) << (3 as ::core::ffi::c_uint))
                                        .wrapping_sub(1))),
                            );
                            hold >>= 3 as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(3 as ::core::ffi::c_uint);
                        } else {
                            while bits < (here.bits as ::core::ffi::c_uint)
                                .wrapping_add(7 as ::core::ffi::c_uint)
                            {
                                if have == 0 { break 'inf_leave; }
                                have = have.wrapping_sub(1);
                                let fresh = next;
                                next = next.offset(1);
                                hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            hold >>= here.bits as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(here.bits as ::core::ffi::c_uint);
                            len = 0 as ::core::ffi::c_uint;
                            copy = (11 as ::core::ffi::c_uint).wrapping_add(
                                ((hold as ::core::ffi::c_uint)
                                    & (((1 as ::core::ffi::c_uint) << (7 as ::core::ffi::c_uint))
                                        .wrapping_sub(1))),
                            );
                            hold >>= 7 as ::core::ffi::c_uint;
                            bits = bits.wrapping_sub(7 as ::core::ffi::c_uint);
                        }
                        if (*state).have.wrapping_add(copy) > (*state).nlen.wrapping_add((*state).ndist) {
                            (*strm).msg = b"invalid bit length repeat\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                            (*state).mode = BAD;
                            break;
                        }
                        loop {
                            let fresh5 = copy;
                            copy = copy.wrapping_sub(1);
                            if !(fresh5 != 0) {
                                break;
                            }
                            let fresh6 = (*state).have;
                            (*state).have = (*state).have.wrapping_add(1);
                            (*state).lens[fresh6 as usize] = len as ::core::ffi::c_ushort;
                        }
                    }
                }

                // handle error breaks in while
                if (*state).mode as ::core::ffi::c_uint == BAD as ::core::ffi::c_uint {
                    continue 'sw;
                }

                // check for end-of-block code
                if (*state).lens[256 as usize] as ::core::ffi::c_int
                    == (0 as ::core::ffi::c_int)
                {
                    (*strm).msg = b"invalid code -- missing end-of-block\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }

                (*state).next = &raw mut (*state).codes as *mut code;
                (*state).lencode = (*state).next as *const code;
                (*state).lenbits = 9 as ::core::ffi::c_uint;
                ret = inflate_table(
                    LENS,
                    &raw mut (*state).lens as *mut ::core::ffi::c_ushort,
                    (*state).nlen,
                    &raw mut (*state).next,
                    &raw mut (*state).lenbits,
                    &raw mut (*state).work as *mut ::core::ffi::c_ushort,
                );
                if ret != 0 {
                    (*strm).msg = b"invalid literal/lengths set\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).distcode = (*state).next as *const code;
                (*state).distbits = 6 as ::core::ffi::c_uint;
                ret = inflate_table(
                    DISTS,
                    (&raw mut (*state).lens as *mut ::core::ffi::c_ushort).offset((*state).nlen as isize),
                    (*state).ndist,
                    &raw mut (*state).next,
                    &raw mut (*state).distbits,
                    &raw mut (*state).work as *mut ::core::ffi::c_ushort,
                );
                if ret != 0 {
                    (*strm).msg = b"invalid distances set\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).mode = LEN_;
                if flush == (Z_TREES as ::core::ffi::c_int) {
                    break 'inf_leave;
                }
            }

            // ---- case LEN_ (falls through)
            if at <= 19 {
                (*state).mode = LEN;
            }

            // ---- case LEN (falls through to LENEXT on slow path)
            if at <= 20 {
                if have >= (6 as ::core::ffi::c_uint)
                    && left >= (258 as ::core::ffi::c_uint)
                {
                    // RESTORE()
                    (*strm).next_out = put as *mut Bytef;
                    (*strm).avail_out = left as uInt;
                    (*strm).next_in = next as *const Bytef;
                    (*strm).avail_in = have as uInt;
                    (*state).hold = hold;
                    (*state).bits = bits;
                    inflate_fast(strm, out);
                    // LOAD()
                    put = (*strm).next_out as *mut ::core::ffi::c_uchar;
                    left = (*strm).avail_out as ::core::ffi::c_uint;
                    next = (*strm).next_in as *const ::core::ffi::c_uchar;
                    have = (*strm).avail_in as ::core::ffi::c_uint;
                    hold = (*state).hold;
                    bits = (*state).bits;
                    if (*state).mode as ::core::ffi::c_uint == TYPE as ::core::ffi::c_uint {
                        (*state).back = -(1 as ::core::ffi::c_int);
                    }
                    continue 'sw;
                }
                (*state).back = 0 as ::core::ffi::c_int;
                loop {
                    here = *(*state).lencode.offset(
                        (((hold as ::core::ffi::c_uint)
                            & (((1 as ::core::ffi::c_uint) << (*state).lenbits).wrapping_sub(1)))) as isize,
                    );
                    if (here.bits as ::core::ffi::c_uint) <= bits {
                        break;
                    }
                    loop {
                        if have == (0 as ::core::ffi::c_uint) {
                            break 'inf_leave;
                        }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                        if !((0 as ::core::ffi::c_int) != 0) {
                            break;
                        }
                    }
                }
                if (here.op as ::core::ffi::c_int) != 0
                    && ((here.op as ::core::ffi::c_int) & (0xf0 as ::core::ffi::c_int))
                        == (0 as ::core::ffi::c_int)
                {
                    last = here;
                    loop {
                        here = *(*state).lencode.offset(
                            ((last.val as ::core::ffi::c_uint).wrapping_add(
                                ((hold as ::core::ffi::c_uint)
                                    & (((1 as ::core::ffi::c_uint)
                                        << ((last.bits as ::core::ffi::c_uint) + (last.op as ::core::ffi::c_uint)))
                                        .wrapping_sub(1)))
                                    >> (last.bits as ::core::ffi::c_uint),
                            )) as isize,
                        );
                        if ((last.bits as ::core::ffi::c_uint) + (here.bits as ::core::ffi::c_uint)) <= bits {
                            break;
                        }
                        loop {
                            if have == (0 as ::core::ffi::c_uint) {
                                break 'inf_leave;
                            }
                            have = have.wrapping_sub(1);
                            let fresh = next;
                            next = next.offset(1);
                            hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                            if !((0 as ::core::ffi::c_int) != 0) {
                                break;
                            }
                        }
                    }
                    hold >>= last.bits as ::core::ffi::c_uint;
                    bits = bits.wrapping_sub(last.bits as ::core::ffi::c_uint);
                    (*state).back += last.bits as ::core::ffi::c_int;
                }
                hold >>= here.bits as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(here.bits as ::core::ffi::c_uint);
                (*state).back += here.bits as ::core::ffi::c_int;
                (*state).length = here.val as ::core::ffi::c_uint;
                if (here.op as ::core::ffi::c_int) == (0 as ::core::ffi::c_int) {
                    let _ = ((here.val as ::core::ffi::c_int) >= (0x20 as ::core::ffi::c_int))
                        && ((here.val as ::core::ffi::c_int) < (0x7f as ::core::ffi::c_int));
                    (*state).mode = LIT;
                    continue 'sw;
                }
                if (here.op as ::core::ffi::c_int) & (32 as ::core::ffi::c_int) != 0 {
                    (*state).back = -(1 as ::core::ffi::c_int);
                    (*state).mode = TYPE;
                    continue 'sw;
                }
                if (here.op as ::core::ffi::c_int) & (64 as ::core::ffi::c_int) != 0 {
                    (*strm).msg = b"invalid literal/length code\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).extra = (here.op as ::core::ffi::c_uint) & (15 as ::core::ffi::c_uint);
                (*state).mode = LENEXT;
            }

            // ---- case LENEXT (falls through)
            if at <= 21 {
                if (*state).extra != 0 {
                    while bits < (*state).extra {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    (*state).length = (*state).length.wrapping_add(
                        ((hold as ::core::ffi::c_uint)
                            & (((1 as ::core::ffi::c_uint) << (*state).extra).wrapping_sub(1))),
                    );
                    hold >>= (*state).extra;
                    bits = bits.wrapping_sub((*state).extra);
                    (*state).back += (*state).extra as ::core::ffi::c_int;
                }
                let _ = (0x20 as ::core::ffi::c_int) * 0;
                (*state).was = (*state).length;
                (*state).mode = DIST;
            }

            // ---- case DIST (falls through)
            if at <= 22 {
                loop {
                    here = *(*state).distcode.offset(
                        (((hold as ::core::ffi::c_uint)
                            & (((1 as ::core::ffi::c_uint) << (*state).distbits).wrapping_sub(1)))) as isize,
                    );
                    if (here.bits as ::core::ffi::c_uint) <= bits {
                        break;
                    }
                    loop {
                        if have == (0 as ::core::ffi::c_uint) {
                            break 'inf_leave;
                        }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                        if !((0 as ::core::ffi::c_int) != 0) {
                            break;
                        }
                    }
                }
                if ((here.op as ::core::ffi::c_int) & (0xf0 as ::core::ffi::c_int))
                    == (0 as ::core::ffi::c_int)
                {
                    last = here;
                    loop {
                        here = *(*state).distcode.offset(
                            ((last.val as ::core::ffi::c_uint).wrapping_add(
                                ((hold as ::core::ffi::c_uint)
                                    & (((1 as ::core::ffi::c_uint)
                                        << ((last.bits as ::core::ffi::c_uint) + (last.op as ::core::ffi::c_uint)))
                                        .wrapping_sub(1)))
                                    >> (last.bits as ::core::ffi::c_uint),
                            )) as isize,
                        );
                        if ((last.bits as ::core::ffi::c_uint) + (here.bits as ::core::ffi::c_uint)) <= bits {
                            break;
                        }
                        loop {
                            if have == (0 as ::core::ffi::c_uint) {
                                break 'inf_leave;
                            }
                            have = have.wrapping_sub(1);
                            let fresh = next;
                            next = next.offset(1);
                            hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as ::core::ffi::c_uint);
                            if !((0 as ::core::ffi::c_int) != 0) {
                                break;
                            }
                        }
                    }
                    hold >>= last.bits as ::core::ffi::c_uint;
                    bits = bits.wrapping_sub(last.bits as ::core::ffi::c_uint);
                    (*state).back += last.bits as ::core::ffi::c_int;
                }
                hold >>= here.bits as ::core::ffi::c_uint;
                bits = bits.wrapping_sub(here.bits as ::core::ffi::c_uint);
                (*state).back += here.bits as ::core::ffi::c_int;
                if ((here.op as ::core::ffi::c_int) & (64 as ::core::ffi::c_int)) != 0 {
                    (*strm).msg = b"invalid distance code\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    (*state).mode = BAD;
                    continue 'sw;
                }
                (*state).offset = here.val as ::core::ffi::c_uint;
                (*state).extra = (here.op as ::core::ffi::c_uint) & (15 as ::core::ffi::c_uint);
                (*state).mode = DISTEXT;
            }

            // ---- case DISTEXT (falls through)
            if at <= 23 {
                if (*state).extra != 0 {
                    while bits < (*state).extra {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    (*state).offset = (*state).offset.wrapping_add(
                        ((hold as ::core::ffi::c_uint)
                            & (((1 as ::core::ffi::c_uint) << (*state).extra).wrapping_sub(1))),
                    );
                    hold >>= (*state).extra;
                    bits = bits.wrapping_sub((*state).extra);
                    (*state).back += (*state).extra as ::core::ffi::c_int;
                }
                (*state).mode = MATCH;
            }

            // ---- case MATCH (ends with break)
            if at <= 24 {
                if left == (0 as ::core::ffi::c_uint) {
                    break 'inf_leave;
                }
                copy = out.wrapping_sub(left);
                if (*state).offset > copy {
                    copy = (*state).offset.wrapping_sub(copy);
                    if copy > (*state).whave {
                        if (*state).sane != 0 {
                            (*strm).msg = b"invalid distance too far back\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                            (*state).mode = BAD;
                            continue 'sw;
                        }
                    }
                    if copy > (*state).wnext {
                        copy = copy.wrapping_sub((*state).wnext);
                        from = (*state).window.offset((*state).wsize.wrapping_sub(copy) as isize);
                    } else {
                        from = (*state).window.offset((*state).wnext.wrapping_sub(copy) as isize);
                    }
                    if copy > (*state).length {
                        copy = (*state).length;
                    }
                } else {
                    from = put.offset(-((*state).offset as isize));
                    copy = (*state).length;
                }
                if copy > left {
                    copy = left;
                }
                left = left.wrapping_sub(copy);
                (*state).length = (*state).length.wrapping_sub(copy);
                loop {
                    *put = *from;
                    put = put.offset(1);
                    from = from.offset(1);
                    copy = copy.wrapping_sub(1);
                    if copy == 0 {
                        break;
                    }
                }
                if (*state).length == (0 as ::core::ffi::c_uint) {
                    (*state).mode = LEN;
                }
                continue 'sw;
            }

            // ---- case LIT (ends with break)
            if at <= 25 {
                if left == (0 as ::core::ffi::c_uint) {
                    break 'inf_leave;
                }
                *put = (*state).length as ::core::ffi::c_uchar;
                put = put.offset(1);
                left = left.wrapping_sub(1);
                (*state).mode = LEN;
                continue 'sw;
            }

            // ---- case CHECK (falls through)
            if at <= 26 {
                if (*state).wrap != 0 {
                    while bits < (32 as ::core::ffi::c_uint) {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    out = out.wrapping_sub(left);
                    (*strm).total_out = (*strm).total_out.wrapping_add(out as uLong);
                    (*state).total = (*state).total.wrapping_add(out as ::core::ffi::c_ulong);
                    if ((*state).wrap & (4 as ::core::ffi::c_int)) != 0 && out != 0 {
                        (*state).check = (if (*state).flags != 0 {
                            RtlComputeCrc32(
                                (*state).check as DWORD,
                                put.offset(-(out as isize)) as *const BYTE,
                                out as DWORD,
                            ) as ::core::ffi::c_ulong
                        } else {
                            adler32(
                                (*state).check as uLong,
                                put.offset(-(out as isize)) as *const Bytef,
                                out as uInt,
                            ) as ::core::ffi::c_ulong
                        });
                        (*strm).adler = (*state).check as uLong;
                    }
                    out = left;
                    if ((*state).wrap & (4 as ::core::ffi::c_int)) != 0
                        && (if (*state).flags != 0 {
                            hold
                        } else {
                            (hold >> 24 & 0xff)
                                .wrapping_add(hold >> 8 & 0xff00)
                                .wrapping_add((hold & 0xff00) << 8)
                                .wrapping_add((hold & 0xff) << 24)
                        }) != (*state).check
                    {
                        (*strm).msg = b"incorrect data check\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                        (*state).mode = BAD;
                        continue 'sw;
                    }
                    hold = 0;
                    bits = 0;
                }
                (*state).mode = LENGTH;
            }

            // ---- case LENGTH (falls through)
            if at <= 27 {
                if (*state).wrap != 0 && (*state).flags != 0 {
                    while bits < (32 as ::core::ffi::c_uint) {
                        if have == 0 { break 'inf_leave; }
                        have = have.wrapping_sub(1);
                        let fresh = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh as ::core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    if hold != ((*state).total & (0xffffffff as ::core::ffi::c_ulong)) {
                        (*strm).msg = b"incorrect length check\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                        (*state).mode = BAD;
                        continue 'sw;
                    }
                    hold = 0;
                    bits = 0;
                }
                (*state).mode = DONE;
            }

            // ---- case DONE
            if at <= 28 {
                ret = Z_STREAM_END as ::core::ffi::c_int;
                break 'inf_leave;
            }

            // ---- case BAD
            if at <= 29 {
                ret = Z_DATA_ERROR as ::core::ffi::c_int;
                break 'inf_leave;
            }

            // ---- case MEM
            if at <= 30 {
                return Z_MEM_ERROR as ::core::ffi::c_int;
            }

            // ---- case SYNC / default
            return Z_STREAM_ERROR as ::core::ffi::c_int;
        }
    }

    // inf_leave:
    (*strm).next_out = put as *mut Bytef;
    (*strm).avail_out = left as uInt;
    (*strm).next_in = next as *const Bytef;
    (*strm).avail_in = have as uInt;
    (*state).hold = hold;
    (*state).bits = bits;
    if (*state).wsize != 0
        || (out != (*strm).avail_out as ::core::ffi::c_uint
            && ((*state).mode as ::core::ffi::c_uint) < (BAD as ::core::ffi::c_uint)
            && (((*state).mode as ::core::ffi::c_uint) < (CHECK as ::core::ffi::c_uint)
                || flush != (Z_FINISH as ::core::ffi::c_int)))
    {
        if updatewindow(
            strm,
            (*strm).next_out as *const Bytef,
            out.wrapping_sub((*strm).avail_out as ::core::ffi::c_uint),
        ) != 0
        {
            (*state).mode = MEM;
            return Z_MEM_ERROR as ::core::ffi::c_int;
        }
    }
    in_0 = in_0.wrapping_sub((*strm).avail_in as ::core::ffi::c_uint);
    out = out.wrapping_sub((*strm).avail_out as ::core::ffi::c_uint);
    (*strm).total_in = (*strm).total_in.wrapping_add(in_0 as uLong);
    (*strm).total_out = (*strm).total_out.wrapping_add(out as uLong);
    (*state).total = (*state).total.wrapping_add(out as ::core::ffi::c_ulong);
    if ((*state).wrap & (4 as ::core::ffi::c_int)) != 0 && out != 0 {
        (*state).check = (if (*state).flags != 0 {
            RtlComputeCrc32(
                (*state).check as DWORD,
                (*strm).next_out.offset(-(out as isize)) as *const BYTE,
                out as DWORD,
            ) as ::core::ffi::c_ulong
        } else {
            adler32(
                (*state).check as uLong,
                (*strm).next_out.offset(-(out as isize)) as *const Bytef,
                out as uInt,
            ) as ::core::ffi::c_ulong
        });
        (*strm).adler = (*state).check as uLong;
    }
    (*strm).data_type = ((*state).bits as ::core::ffi::c_int)
        + (if (*state).last != 0 {
            64 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        })
        + (if (*state).mode as ::core::ffi::c_uint == TYPE as ::core::ffi::c_uint {
            128 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        })
        + (if (*state).mode as ::core::ffi::c_uint == LEN_ as ::core::ffi::c_uint
            || (*state).mode as ::core::ffi::c_uint == COPY_ as ::core::ffi::c_uint
        {
            256 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        });
    if ((in_0 == (0 as ::core::ffi::c_uint)
        && out == (0 as ::core::ffi::c_uint))
        || flush == (Z_FINISH as ::core::ffi::c_int))
        && ret == (Z_OK as ::core::ffi::c_int)
    {
        ret = Z_BUF_ERROR as ::core::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn inflateEnd(mut strm: z_streamp) -> ::core::ffi::c_int {
    let mut state: *mut inflate_state;
    if inflateStateCheck(strm) != 0 {
        return Z_STREAM_ERROR;
    }
    state = (*strm).state as *mut inflate_state;
    if (*state).window != core::ptr::null_mut() {
        ZFREE!(strm, (*state).window as voidpf);
    }
    ZFREE!(strm, (*strm).state as voidpf);
    (*strm).state = core::ptr::null_mut();
    Tracev!(b"inflate: end\n\0".as_ptr() as *const i8);
    return (Z_OK as i32);
}
