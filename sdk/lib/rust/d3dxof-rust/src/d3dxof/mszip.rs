use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut Zipborder: [cab_UBYTE; 19] = [
    16 as ::core::ffi::c_int as cab_UBYTE,
    17 as ::core::ffi::c_int as cab_UBYTE,
    18 as ::core::ffi::c_int as cab_UBYTE,
    0 as ::core::ffi::c_int as cab_UBYTE,
    8 as ::core::ffi::c_int as cab_UBYTE,
    7 as ::core::ffi::c_int as cab_UBYTE,
    9 as ::core::ffi::c_int as cab_UBYTE,
    6 as ::core::ffi::c_int as cab_UBYTE,
    10 as ::core::ffi::c_int as cab_UBYTE,
    5 as ::core::ffi::c_int as cab_UBYTE,
    11 as ::core::ffi::c_int as cab_UBYTE,
    4 as ::core::ffi::c_int as cab_UBYTE,
    12 as ::core::ffi::c_int as cab_UBYTE,
    3 as ::core::ffi::c_int as cab_UBYTE,
    13 as ::core::ffi::c_int as cab_UBYTE,
    2 as ::core::ffi::c_int as cab_UBYTE,
    14 as ::core::ffi::c_int as cab_UBYTE,
    1 as ::core::ffi::c_int as cab_UBYTE,
    15 as ::core::ffi::c_int as cab_UBYTE,
];

static mut Zipcplens: [cab_UWORD; 31] = [
    3 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    6 as ::core::ffi::c_int as cab_UWORD,
    7 as ::core::ffi::c_int as cab_UWORD,
    8 as ::core::ffi::c_int as cab_UWORD,
    9 as ::core::ffi::c_int as cab_UWORD,
    10 as ::core::ffi::c_int as cab_UWORD,
    11 as ::core::ffi::c_int as cab_UWORD,
    13 as ::core::ffi::c_int as cab_UWORD,
    15 as ::core::ffi::c_int as cab_UWORD,
    17 as ::core::ffi::c_int as cab_UWORD,
    19 as ::core::ffi::c_int as cab_UWORD,
    23 as ::core::ffi::c_int as cab_UWORD,
    27 as ::core::ffi::c_int as cab_UWORD,
    31 as ::core::ffi::c_int as cab_UWORD,
    35 as ::core::ffi::c_int as cab_UWORD,
    43 as ::core::ffi::c_int as cab_UWORD,
    51 as ::core::ffi::c_int as cab_UWORD,
    59 as ::core::ffi::c_int as cab_UWORD,
    67 as ::core::ffi::c_int as cab_UWORD,
    83 as ::core::ffi::c_int as cab_UWORD,
    99 as ::core::ffi::c_int as cab_UWORD,
    115 as ::core::ffi::c_int as cab_UWORD,
    131 as ::core::ffi::c_int as cab_UWORD,
    163 as ::core::ffi::c_int as cab_UWORD,
    195 as ::core::ffi::c_int as cab_UWORD,
    227 as ::core::ffi::c_int as cab_UWORD,
    258 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
];

static mut Zipcpdist: [cab_UWORD; 30] = [
    1 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    7 as ::core::ffi::c_int as cab_UWORD,
    9 as ::core::ffi::c_int as cab_UWORD,
    13 as ::core::ffi::c_int as cab_UWORD,
    17 as ::core::ffi::c_int as cab_UWORD,
    25 as ::core::ffi::c_int as cab_UWORD,
    33 as ::core::ffi::c_int as cab_UWORD,
    49 as ::core::ffi::c_int as cab_UWORD,
    65 as ::core::ffi::c_int as cab_UWORD,
    97 as ::core::ffi::c_int as cab_UWORD,
    129 as ::core::ffi::c_int as cab_UWORD,
    193 as ::core::ffi::c_int as cab_UWORD,
    257 as ::core::ffi::c_int as cab_UWORD,
    385 as ::core::ffi::c_int as cab_UWORD,
    513 as ::core::ffi::c_int as cab_UWORD,
    769 as ::core::ffi::c_int as cab_UWORD,
    1025 as ::core::ffi::c_int as cab_UWORD,
    1537 as ::core::ffi::c_int as cab_UWORD,
    2049 as ::core::ffi::c_int as cab_UWORD,
    3073 as ::core::ffi::c_int as cab_UWORD,
    4097 as ::core::ffi::c_int as cab_UWORD,
    6145 as ::core::ffi::c_int as cab_UWORD,
    8193 as ::core::ffi::c_int as cab_UWORD,
    12289 as ::core::ffi::c_int as cab_UWORD,
    16385 as ::core::ffi::c_int as cab_UWORD,
    24577 as ::core::ffi::c_int as cab_UWORD,
];

static mut Zipcplext: [cab_UWORD; 31] = [
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    1 as ::core::ffi::c_int as cab_UWORD,
    1 as ::core::ffi::c_int as cab_UWORD,
    1 as ::core::ffi::c_int as cab_UWORD,
    1 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    99 as ::core::ffi::c_int as cab_UWORD,
    99 as ::core::ffi::c_int as cab_UWORD,
];

static mut Zipcpdext: [cab_UWORD; 30] = [
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    0 as ::core::ffi::c_int as cab_UWORD,
    1 as ::core::ffi::c_int as cab_UWORD,
    1 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    2 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    3 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    4 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    5 as ::core::ffi::c_int as cab_UWORD,
    6 as ::core::ffi::c_int as cab_UWORD,
    6 as ::core::ffi::c_int as cab_UWORD,
    7 as ::core::ffi::c_int as cab_UWORD,
    7 as ::core::ffi::c_int as cab_UWORD,
    8 as ::core::ffi::c_int as cab_UWORD,
    8 as ::core::ffi::c_int as cab_UWORD,
    9 as ::core::ffi::c_int as cab_UWORD,
    9 as ::core::ffi::c_int as cab_UWORD,
    10 as ::core::ffi::c_int as cab_UWORD,
    10 as ::core::ffi::c_int as cab_UWORD,
    11 as ::core::ffi::c_int as cab_UWORD,
    11 as ::core::ffi::c_int as cab_UWORD,
    12 as ::core::ffi::c_int as cab_UWORD,
    12 as ::core::ffi::c_int as cab_UWORD,
    13 as ::core::ffi::c_int as cab_UWORD,
    13 as ::core::ffi::c_int as cab_UWORD,
];

static mut Zipmask: [cab_UWORD; 17] = [
    0 as ::core::ffi::c_int as cab_UWORD,
    0x1 as ::core::ffi::c_int as cab_UWORD,
    0x3 as ::core::ffi::c_int as cab_UWORD,
    0x7 as ::core::ffi::c_int as cab_UWORD,
    0xf as ::core::ffi::c_int as cab_UWORD,
    0x1f as ::core::ffi::c_int as cab_UWORD,
    0x3f as ::core::ffi::c_int as cab_UWORD,
    0x7f as ::core::ffi::c_int as cab_UWORD,
    0xff as ::core::ffi::c_int as cab_UWORD,
    0x1ff as ::core::ffi::c_int as cab_UWORD,
    0x3ff as ::core::ffi::c_int as cab_UWORD,
    0x7ff as ::core::ffi::c_int as cab_UWORD,
    0xfff as ::core::ffi::c_int as cab_UWORD,
    0x1fff as ::core::ffi::c_int as cab_UWORD,
    0x3fff as ::core::ffi::c_int as cab_UWORD,
    0x7fff as ::core::ffi::c_int as cab_UWORD,
    0xffff as ::core::ffi::c_int as cab_UWORD,
];

// WINE_DEFAULT_DEBUG_CHANNEL(d3dxof): function-like macro, skipped (debug channel handled by the crate's DPRINT macros).
// THOSE_ZIP_CONSTS: unexpanded object-like macro with no visible definition in this file, so there is nothing to translate.

unsafe extern "C" fn fdi_Ziphuft_free(hfdi: HFDI, t: *mut Ziphuft) {
    let mut p: *mut Ziphuft = core::ptr::null_mut();
    let mut q: *mut Ziphuft = core::ptr::null_mut();
    p = t;
    while !p.is_null() {
        p = p.offset(-1);
        q = (*p).v.t;
        PFDI_FREE!(hfdi, p as *mut ::core::ffi::c_void);
        p = q;
    }
}

unsafe extern "C" fn fdi_Ziphuft_build(
    mut b: *mut cab_ULONG,
    mut n: cab_ULONG,
    mut s: cab_ULONG,
    mut d: *const cab_UWORD,
    mut e: *const cab_UWORD,
    mut t: *mut *mut Ziphuft,
    mut m: *mut cab_LONG,
    mut decomp_state: *mut fdi_decomp_state,
) -> cab_LONG {
    let mut a: cab_ULONG = 0;
    let mut el: cab_ULONG = 0;
    let mut f: cab_ULONG = 0;
    let mut g: cab_LONG = 0;
    let mut h: cab_LONG = 0;
    let mut i: cab_ULONG = 0;
    let mut j: cab_ULONG = 0;
    let mut k: cab_LONG = 0;
    let mut l: *mut cab_LONG = core::ptr::null_mut();
    let mut p: *mut cab_ULONG = core::ptr::null_mut();
    let mut q: *mut Ziphuft = core::ptr::null_mut();
    let mut r: Ziphuft = Ziphuft {
        e: 0,
        b: 0,
        v: Ziphuft__bindgen_ty_1 { n: 0 },
    };
    let mut w: cab_LONG = 0;
    let mut xp: *mut cab_ULONG = core::ptr::null_mut();
    let mut y: cab_LONG = 0;
    let mut z: cab_ULONG = 0;

    l = (core::ptr::addr_of_mut!((*decomp_state).methods.zip.lx) as *mut cab_LONG)
        .offset(1 as isize);

    el = if n > 256 as cab_ULONG {
        *b.offset(256 as isize)
    } else {
        ZIPBMAX as cab_ULONG
    };

    i = 0 as cab_ULONG;
    while i < (ZIPBMAX + 1) as cab_ULONG {
        (*decomp_state).methods.zip.c[i as usize] = 0 as cab_ULONG;
        i = i.wrapping_add(1);
    }
    p = b;
    i = n;
    loop {
        (*decomp_state).methods.zip.c[*p as usize] =
            (*decomp_state).methods.zip.c[*p as usize].wrapping_add(1);
        p = p.offset(1);
        i = i.wrapping_sub(1);
        if !(i != 0) {
            break;
        }
    }
    if (*decomp_state).methods.zip.c[0 as usize] == n {
        *t = core::ptr::null_mut();
        *m = 0 as cab_LONG;
        return 0 as cab_LONG;
    }

    j = 1 as cab_ULONG;
    while j <= ZIPBMAX as cab_ULONG {
        if (*decomp_state).methods.zip.c[j as usize] != 0 {
            break;
        }
        j = j.wrapping_add(1);
    }
    k = j as cab_LONG;
    if (*m as cab_ULONG) < j {
        *m = j as cab_LONG;
    }
    i = ZIPBMAX as cab_ULONG;
    while i != 0 {
        if (*decomp_state).methods.zip.c[i as usize] != 0 {
            break;
        }
        i = i.wrapping_sub(1);
    }
    g = i as cab_LONG;
    if (*m as cab_ULONG) > i {
        *m = i as cab_LONG;
    }

    y = (1 as cab_LONG) << j;
    while j < i {
        y = (y as cab_ULONG).wrapping_sub((*decomp_state).methods.zip.c[j as usize]) as cab_LONG;
        if y < 0 as cab_LONG {
            return 2 as cab_LONG;
        }
        j = j.wrapping_add(1);
        y <<= 1;
    }
    y = (y as cab_ULONG).wrapping_sub((*decomp_state).methods.zip.c[i as usize]) as cab_LONG;
    if y < 0 as cab_LONG {
        return 2 as cab_LONG;
    }
    (*decomp_state).methods.zip.c[i as usize] =
        (*decomp_state).methods.zip.c[i as usize].wrapping_add(y as cab_ULONG);

    j = 0 as cab_ULONG;
    (*decomp_state).methods.zip.x[1 as usize] = j;
    p = (core::ptr::addr_of_mut!((*decomp_state).methods.zip.c) as *mut cab_ULONG)
        .offset(1 as isize);
    xp = (core::ptr::addr_of_mut!((*decomp_state).methods.zip.x) as *mut cab_ULONG)
        .offset(2 as isize);
    loop {
        i = i.wrapping_sub(1);
        if !(i != 0) {
            break;
        }
        let fresh15 = p;
        p = p.offset(1);
        j = j.wrapping_add(*fresh15);
        let fresh16 = xp;
        xp = xp.offset(1);
        *fresh16 = j;
    }

    p = b;
    i = 0 as cab_ULONG;
    loop {
        let fresh17 = p;
        p = p.offset(1);
        j = *fresh17;
        if j != 0 as cab_ULONG {
            let fresh18 = (*decomp_state).methods.zip.x[j as usize];
            (*decomp_state).methods.zip.x[j as usize] =
                (*decomp_state).methods.zip.x[j as usize].wrapping_add(1);
            (*decomp_state).methods.zip.v[fresh18 as usize] = i;
        }
        i = i.wrapping_add(1);
        if !(i < n) {
            break;
        }
    }

    i = 0 as cab_ULONG;
    (*decomp_state).methods.zip.x[0 as usize] = i;
    p = core::ptr::addr_of_mut!((*decomp_state).methods.zip.v) as *mut cab_ULONG;
    h = -(1 as cab_LONG);
    *l.offset(-(1 as isize)) = 0 as cab_LONG;
    w = *l.offset(-(1 as isize));
    (*decomp_state).methods.zip.u[0 as usize] = core::ptr::null_mut();
    q = core::ptr::null_mut();
    z = 0 as cab_ULONG;

    while k <= g {
        a = (*decomp_state).methods.zip.c[k as usize];
        loop {
            let fresh20 = a;
            a = a.wrapping_sub(1);
            if !(fresh20 != 0) {
                break;
            }
            while k > w + *l.offset(h as isize) {
                let fresh21 = h;
                h = h + 1;
                w += *l.offset(fresh21 as isize);

                z = (g - w) as cab_ULONG;
                if z > (*m as cab_ULONG) {
                    z = *m as cab_ULONG;
                }
                j = (k - w) as cab_ULONG;
                f = (1 as cab_ULONG) << j;
                if f > a.wrapping_add(1 as cab_ULONG) {
                    f = f.wrapping_sub(a.wrapping_add(1 as cab_ULONG));
                    xp = (core::ptr::addr_of_mut!((*decomp_state).methods.zip.c) as *mut cab_ULONG)
                        .offset(k as isize);
                    loop {
                        j = j.wrapping_add(1);
                        if !(j < z) {
                            break;
                        }
                        f <<= 1;
                        xp = xp.offset(1);
                        if f <= *xp {
                            break;
                        }
                        f = f.wrapping_sub(*xp);
                    }
                }
                if (w as cab_ULONG).wrapping_add(j) > el && (w as cab_ULONG) < el {
                    j = el.wrapping_sub(w as cab_ULONG);
                }
                z = (1 as cab_ULONG) << j;
                *l.offset(h as isize) = j as cab_LONG;

                q = PFDI_ALLOC!(
                    (*decomp_state).hfdi,
                    ((z.wrapping_add(1 as cab_ULONG)) as usize)
                        .wrapping_mul(core::mem::size_of::<Ziphuft>() as usize)
                        as ULONG,
                ) as *mut Ziphuft;
                if q.is_null() {
                    if h != 0 {
                        fdi_Ziphuft_free(
                            (*decomp_state).hfdi as HFDI,
                            (*decomp_state).methods.zip.u[0 as usize],
                        );
                    }
                    return 3 as cab_LONG;
                }
                *t = q.offset(1 as isize);
                t = core::ptr::addr_of_mut!((*q).v.t);
                *t = core::ptr::null_mut();
                q = q.offset(1);
                (*decomp_state).methods.zip.u[h as usize] = q;

                if h != 0 {
                    (*decomp_state).methods.zip.x[h as usize] = i;
                    r.b = *l.offset((h - 1) as isize) as cab_UBYTE;
                    r.e = (16 as cab_ULONG).wrapping_add(j) as cab_UBYTE;
                    r.v.t = q;
                    j = (i
                        & (((1 as cab_ULONG) << w)
                            .wrapping_sub(1 as cab_ULONG)))
                        >> (w - *l.offset((h - 1) as isize));
                    *(*decomp_state).methods.zip.u[(h - 1) as usize]
                        .offset(j as isize) = r;
                }
            }

            r.b = (k - w) as cab_UBYTE;
            if p >= (core::ptr::addr_of_mut!((*decomp_state).methods.zip.v) as *mut cab_ULONG)
                .offset(n as isize)
            {
                r.e = 99 as cab_UBYTE;
            } else if *p < s {
                r.e = (if *p < 256 as cab_ULONG {
                    16
                } else {
                    15
                }) as cab_UBYTE;
                r.v.n = *p as cab_UWORD;
                p = p.offset(1);
            } else {
                r.e = *e.offset((*p).wrapping_sub(s) as isize) as cab_UBYTE;
                r.v.n = *d.offset((*p).wrapping_sub(s) as isize);
                p = p.offset(1);
            }

            f = (1 as cab_ULONG) << (k - w);
            j = i >> w;
            while j < z {
                *q.offset(j as isize) = r;
                j = j.wrapping_add(f);
            }

            j = (1 as cab_ULONG) << (k - 1);
            while (i & j) != 0 {
                i ^= j;
                j >>= 1;
            }
            i ^= j;

            while (i & (((1 as cab_ULONG) << w)
                .wrapping_sub(1 as cab_ULONG)))
                != (*decomp_state).methods.zip.x[h as usize]
            {
                h -= 1;
                w -= *l.offset(h as isize);
            }
        }
        k += 1;
    }

    *m = *l.offset(0 as isize);
    return (y != 0 as cab_LONG && g != 1 as cab_LONG)
        as cab_LONG;
}

unsafe extern "C" fn fdi_Zipinflate_codes(
    mut tl: *const Ziphuft,
    mut td: *const Ziphuft,
    mut bl: cab_LONG,
    mut bd: cab_LONG,
    mut decomp_state: *mut fdi_decomp_state,
) -> cab_LONG {
    let mut e: cab_ULONG = 0;
    let mut n: cab_ULONG = 0;
    let mut d: cab_ULONG = 0;
    let mut w: cab_ULONG = 0;
    let mut t: *const Ziphuft = ::core::ptr::null::<Ziphuft>();
    let mut ml: cab_ULONG = 0;
    let mut md: cab_ULONG = 0;
    let mut b: cab_ULONG = 0;
    let mut k: cab_ULONG = 0;
    b = (*decomp_state).methods.zip.bb;
    k = (*decomp_state).methods.zip.bk;
    w = (*decomp_state).methods.zip.window_posn;
    ml = Zipmask[bl as usize] as cab_ULONG;
    md = Zipmask[bd as usize] as cab_ULONG;
    loop {
        while k < bl as cab_ULONG {
            let fresh24 = (*decomp_state).methods.zip.inpos;
            (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
            let mut c: cab_LONG = *fresh24 as cab_LONG;
            b |= (c as cab_ULONG) << k;
            k = k.wrapping_add(8 as cab_ULONG);
        }
        t = tl.offset((b & ml) as isize);
        e = (*t).e as cab_ULONG;
        if e > 16 as cab_ULONG {
            loop {
                if e == 99 as cab_ULONG {
                    return 1 as cab_LONG;
                }
                b >>= (*t).b as ::core::ffi::c_int;
                k = k.wrapping_sub((*t).b as cab_ULONG);
                e = e.wrapping_sub(16 as cab_ULONG);
                while k < e {
                    let fresh25 = (*decomp_state).methods.zip.inpos;
                    (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
                    let mut c_0: cab_LONG = *fresh25 as cab_LONG;
                    b |= (c_0 as cab_ULONG) << k;
                    k = k.wrapping_add(8 as cab_ULONG);
                }
                t = (*t)
                    .v
                    .t
                    .offset((b & Zipmask[e as usize] as cab_ULONG) as isize);
                e = (*t).e as cab_ULONG;
                if !(e > 16 as cab_ULONG) {
                    break;
                }
            }
        }
        b >>= (*t).b as ::core::ffi::c_int;
        k = k.wrapping_sub((*t).b as cab_ULONG);
        if e == 16 as cab_ULONG {
            let fresh26 = w;
            w = w.wrapping_add(1);
            (*decomp_state).outbuf[fresh26 as usize] = (*t).v.n as cab_UBYTE;
        } else {
            if e == 15 as cab_ULONG {
                break;
            }
            while k < e {
                let fresh27 = (*decomp_state).methods.zip.inpos;
                (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
                let mut c_1: cab_LONG = *fresh27 as cab_LONG;
                b |= (c_1 as cab_ULONG) << k;
                k = k.wrapping_add(8 as cab_ULONG);
            }
            n = ((*t).v.n as cab_ULONG).wrapping_add(b & Zipmask[e as usize] as cab_ULONG);
            b >>= e;
            k = k.wrapping_sub(e);
            while k < bd as cab_ULONG {
                let fresh28 = (*decomp_state).methods.zip.inpos;
                (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
                let mut c_2: cab_LONG = *fresh28 as cab_LONG;
                b |= (c_2 as cab_ULONG) << k;
                k = k.wrapping_add(8 as cab_ULONG);
            }
            t = td.offset((b & md) as isize);
            e = (*t).e as cab_ULONG;
            if e > 16 as cab_ULONG {
                loop {
                    if e == 99 as cab_ULONG {
                        return 1 as cab_LONG;
                    }
                    b >>= (*t).b as ::core::ffi::c_int;
                    k = k.wrapping_sub((*t).b as cab_ULONG);
                    e = e.wrapping_sub(16 as cab_ULONG);
                    while k < e {
                        let fresh29 = (*decomp_state).methods.zip.inpos;
                        (*decomp_state).methods.zip.inpos =
                            (*decomp_state).methods.zip.inpos.offset(1);
                        let mut c_3: cab_LONG = *fresh29 as cab_LONG;
                        b |= (c_3 as cab_ULONG) << k;
                        k = k.wrapping_add(8 as cab_ULONG);
                    }
                    t = (*t)
                        .v
                        .t
                        .offset((b & Zipmask[e as usize] as cab_ULONG) as isize);
                    e = (*t).e as cab_ULONG;
                    if !(e > 16 as cab_ULONG) {
                        break;
                    }
                }
            }
            b >>= (*t).b as ::core::ffi::c_int;
            k = k.wrapping_sub((*t).b as cab_ULONG);
            while k < e {
                let fresh30 = (*decomp_state).methods.zip.inpos;
                (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
                let mut c_4: cab_LONG = *fresh30 as cab_LONG;
                b |= (c_4 as cab_ULONG) << k;
                k = k.wrapping_add(8 as cab_ULONG);
            }
            d = w
                .wrapping_sub((*t).v.n as cab_ULONG)
                .wrapping_sub(b & Zipmask[e as usize] as cab_ULONG);
            b >>= e;
            k = k.wrapping_sub(e);
            loop {
                d &= (ZIPWSIZE - 1) as cab_ULONG;
                e = (ZIPWSIZE as cab_ULONG).wrapping_sub(if d > w { d } else { w });
                e = if e < n { e } else { n };
                n = n.wrapping_sub(e);
                loop {
                    let fresh31 = d;
                    d = d.wrapping_add(1);
                    let fresh32 = w;
                    w = w.wrapping_add(1);
                    (*decomp_state).outbuf[fresh32 as usize] =
                        (*decomp_state).outbuf[fresh31 as usize];
                    e = e.wrapping_sub(1);
                    if !(e != 0) {
                        break;
                    }
                }
                if !(n != 0) {
                    break;
                }
            }
        }
    }
    (*decomp_state).methods.zip.window_posn = w;
    (*decomp_state).methods.zip.bb = b;
    (*decomp_state).methods.zip.bk = k;
    return 0 as cab_LONG;
}

unsafe extern "C" fn fdi_Zipinflate_stored(decomp_state: *mut fdi_decomp_state) -> cab_LONG {
    let mut n: cab_ULONG;
    let mut w: cab_ULONG;
    let mut b: cab_ULONG;
    let mut k: cab_ULONG;

    /* make local copies of globals */
    b = (*decomp_state).methods.zip.bb;
    k = (*decomp_state).methods.zip.bk;
    w = (*decomp_state).methods.zip.window_posn;

    /* go to byte boundary */
    n = k & 7;
    ZIPDUMPBITS!(b, k, n);

    /* get the length and its complement */
    ZIPNEEDBITS!(decomp_state, b, k, 16);
    n = b & 0xffff;
    ZIPDUMPBITS!(b, k, 16);
    ZIPNEEDBITS!(decomp_state, b, k, 16);
    if n != (!b & 0xffff) {
        return 1; /* error in compressed data */
    }
    ZIPDUMPBITS!(b, k, 16);

    /* read and output the compressed data */
    loop {
        let fresh = n;
        n = n.wrapping_sub(1);
        if fresh == 0 {
            break;
        }
        ZIPNEEDBITS!(decomp_state, b, k, 8);
        (*decomp_state).outbuf[w as usize] = b as cab_UBYTE;
        w = w.wrapping_add(1);
        ZIPDUMPBITS!(b, k, 8);
    }

    /* restore the globals from the locals */
    (*decomp_state).methods.zip.window_posn = w; /* restore global window pointer */
    (*decomp_state).methods.zip.bb = b; /* restore global bit buffer */
    (*decomp_state).methods.zip.bk = k;
    return 0;
}

unsafe extern "C" fn fdi_Zipinflate_fixed(decomp_state: *mut fdi_decomp_state) -> cab_LONG {
    let mut fixed_tl: *mut Ziphuft = core::ptr::null_mut::<Ziphuft>();
    let mut fixed_td: *mut Ziphuft = core::ptr::null_mut::<Ziphuft>();
    let mut fixed_bl: cab_LONG = 0;
    let mut fixed_bd: cab_LONG = 0;
    let mut i: cab_LONG = 0; /* temporary variable */
    let mut l: *mut cab_ULONG = core::ptr::null_mut::<cab_ULONG>();

    l = core::ptr::addr_of_mut!((*decomp_state).methods.zip.ll) as *mut cab_ULONG;

    /* literal table */
    i = 0;
    while i < 144 {
        *l.offset(i as isize) = 8;
        i += 1;
    }
    while i < 256 {
        *l.offset(i as isize) = 9;
        i += 1;
    }
    while i < 280 {
        *l.offset(i as isize) = 7;
        i += 1;
    }
    while i < 288 {
        /* make a complete, but wrong code set */
        *l.offset(i as isize) = 8;
        i += 1;
    }
    fixed_bl = 7;
    i = fdi_Ziphuft_build(
        l,
        288,
        257,
        &raw const Zipcplens as *const cab_UWORD,
        &raw const Zipcplext as *const cab_UWORD,
        &raw mut fixed_tl,
        &raw mut fixed_bl,
        decomp_state,
    );
    if i != 0 {
        return i;
    }

    /* distance table */
    i = 0;
    while i < 30 {
        /* make an incomplete code set */
        *l.offset(i as isize) = 5;
        i += 1;
    }
    fixed_bd = 5;
    i = fdi_Ziphuft_build(
        l,
        30,
        0,
        &raw const Zipcpdist as *const cab_UWORD,
        &raw const Zipcpdext as *const cab_UWORD,
        &raw mut fixed_td,
        &raw mut fixed_bd,
        decomp_state,
    );
    if i > 1 {
        fdi_Ziphuft_free((*decomp_state).hfdi as HFDI, fixed_tl);
        return i;
    }

    /* decompress until an end-of-block code */
    i = fdi_Zipinflate_codes(fixed_tl, fixed_td, fixed_bl, fixed_bd, decomp_state);

    fdi_Ziphuft_free((*decomp_state).hfdi as HFDI, fixed_td);
    fdi_Ziphuft_free((*decomp_state).hfdi as HFDI, fixed_tl);
    return i;
}

unsafe extern "C" fn fdi_Zipinflate_dynamic(decomp_state: *mut fdi_decomp_state) -> cab_LONG {
    let mut i: cab_LONG;
    let mut j: cab_ULONG;
    let mut ll: *mut cab_ULONG;
    let mut l: cab_ULONG;
    let mut m: cab_ULONG;
    let mut n: cab_ULONG;
    let mut tl: *mut Ziphuft = core::ptr::null_mut();
    let mut td: *mut Ziphuft = core::ptr::null_mut();
    let mut bl: cab_LONG;
    let mut bd: cab_LONG;
    let mut nb: cab_ULONG;
    let mut nl: cab_ULONG;
    let mut nd: cab_ULONG;
    let mut b: cab_ULONG;
    let mut k: cab_ULONG;

    /* make local bit buffer */
    b = (*decomp_state).methods.zip.bb;
    k = (*decomp_state).methods.zip.bk;
    ll = ((*decomp_state).methods.zip.ll).as_mut_ptr();

    /* read in table lengths */
    ZIPNEEDBITS!(decomp_state, b, k, 5);
    nl = 257 + (b & 0x1f);      /* number of literal/length codes */
    ZIPDUMPBITS!(b, k, 5);
    ZIPNEEDBITS!(decomp_state, b, k, 5);
    nd = 1 + (b & 0x1f);        /* number of distance codes */
    ZIPDUMPBITS!(b, k, 5);
    ZIPNEEDBITS!(decomp_state, b, k, 4);
    nb = 4 + (b & 0xf);         /* number of bit length codes */
    ZIPDUMPBITS!(b, k, 4);
    if nl > 288 || nd > 32 {
        return 1;                   /* bad lengths */
    }

    /* read in bit-length-code lengths */
    j = 0;
    while j < nb {
        ZIPNEEDBITS!(decomp_state, b, k, 3);
        *ll.offset(Zipborder[j as usize] as isize) = b & 7;
        ZIPDUMPBITS!(b, k, 3);
        j = j.wrapping_add(1);
    }
    while j < 19 {
        *ll.offset(Zipborder[j as usize] as isize) = 0;
        j = j.wrapping_add(1);
    }

    /* build decoding table for trees--single level, 7 bit lookup */
    bl = 7;
    i = fdi_Ziphuft_build(ll, 19, 19, core::ptr::null(), core::ptr::null(), &raw mut tl, &raw mut bl, decomp_state);
    if i != 0 {
        if i == 1 {
            fdi_Ziphuft_free((*decomp_state).hfdi, tl);
        }
        return i;                   /* incomplete code set */
    }

    /* read in literal and distance code lengths */
    n = nl.wrapping_add(nd);
    m = Zipmask[bl as usize] as cab_ULONG;
    l = 0;
    i = l as cab_LONG;
    while (i as cab_ULONG) < n {
        ZIPNEEDBITS!(decomp_state, b, k, bl as cab_ULONG);
        td = tl.offset((b & m) as isize);
        j = (*td).b as cab_ULONG;
        ZIPDUMPBITS!(b, k, j);
        j = (*td).v.n as cab_ULONG;
        if j < 16 {                 /* length of code in bits (0..15) */
            l = j;
            *ll.offset(i as isize) = l;             /* save last length in l */
            i = i + 1;
        } else if j == 16 {           /* repeat last length 3 to 6 times */
            ZIPNEEDBITS!(decomp_state, b, k, 2);
            j = 3 + (b & 3);
            ZIPDUMPBITS!(b, k, 2);
            if (i as cab_ULONG).wrapping_add(j) > n {
                return 1;
            }
            while j != 0 {
                j = j.wrapping_sub(1);
                *ll.offset(i as isize) = l;
                i = i + 1;
            }
        } else if j == 17 {           /* 3 to 10 zero length codes */
            ZIPNEEDBITS!(decomp_state, b, k, 3);
            j = 3 + (b & 7);
            ZIPDUMPBITS!(b, k, 3);
            if (i as cab_ULONG).wrapping_add(j) > n {
                return 1;
            }
            while j != 0 {
                j = j.wrapping_sub(1);
                *ll.offset(i as isize) = 0;
                i = i + 1;
            }
            l = 0;
        } else {                        /* j == 18: 11 to 138 zero length codes */
            ZIPNEEDBITS!(decomp_state, b, k, 7);
            j = 11 + (b & 0x7f);
            ZIPDUMPBITS!(b, k, 7);
            if (i as cab_ULONG).wrapping_add(j) > n {
                return 1;
            }
            while j != 0 {
                j = j.wrapping_sub(1);
                *ll.offset(i as isize) = 0;
                i = i + 1;
            }
            l = 0;
        }
    }

    /* free decoding table for trees */
    fdi_Ziphuft_free((*decomp_state).hfdi, tl);

    /* restore the global bit buffer */
    (*decomp_state).methods.zip.bb = b;
    (*decomp_state).methods.zip.bk = k;

    /* build the decoding tables for literal/length and distance codes */
    bl = (ZIPLBITS) as cab_LONG;
    i = fdi_Ziphuft_build(ll, nl, 257, &raw const Zipcplens as *const cab_UWORD, &raw const Zipcplext as *const cab_UWORD, &raw mut tl, &raw mut bl, decomp_state);
    if i != 0 {
        if i == 1 {
            fdi_Ziphuft_free((*decomp_state).hfdi, tl);
        }
        return i;                   /* incomplete code set */
    }
    bd = (ZIPDBITS) as cab_LONG;
    fdi_Ziphuft_build(ll.offset(nl as isize), nd, 0, &raw const Zipcpdist as *const cab_UWORD, &raw const Zipcpdext as *const cab_UWORD, &raw mut td, &raw mut bd, decomp_state);

    /* decompress until an end-of-block code */
    if fdi_Zipinflate_codes(tl, td, bl, bd, decomp_state) != 0 {
        return 1;
    }

    /* free the decoding tables, return */
    fdi_Ziphuft_free((*decomp_state).hfdi, tl);
    fdi_Ziphuft_free((*decomp_state).hfdi, td);
    return 0;
}

unsafe extern "C" fn fdi_Zipinflate_block(
    e: *mut cab_LONG,
    decomp_state: *mut fdi_decomp_state,
) -> cab_LONG {
    let mut t: cab_ULONG = 0;
    let mut b: cab_ULONG = 0;
    let mut k: cab_ULONG = 0;
    b = (*decomp_state).methods.zip.bb;
    k = (*decomp_state).methods.zip.bk;
    while k < 1 as cab_ULONG {
        let fresh53 = (*decomp_state).methods.zip.inpos;
        (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
        let mut c: cab_LONG = *fresh53 as cab_LONG;
        b |= (c as cab_ULONG) << k;
        k = k.wrapping_add(8 as cab_ULONG);
    }
    *e = (b as ::core::ffi::c_int & 1 as ::core::ffi::c_int) as cab_LONG;
    b >>= 1 as ::core::ffi::c_int;
    k = k.wrapping_sub(1 as cab_ULONG);
    while k < 2 as cab_ULONG {
        let fresh54 = (*decomp_state).methods.zip.inpos;
        (*decomp_state).methods.zip.inpos = (*decomp_state).methods.zip.inpos.offset(1);
        let mut c_0: cab_LONG = *fresh54 as cab_LONG;
        b |= (c_0 as cab_ULONG) << k;
        k = k.wrapping_add(8 as cab_ULONG);
    }
    t = b & 3 as cab_ULONG;
    b >>= 2 as ::core::ffi::c_int;
    k = k.wrapping_sub(2 as cab_ULONG);
    (*decomp_state).methods.zip.bb = b;
    (*decomp_state).methods.zip.bk = k;
    if t == 2 as cab_ULONG {
        return fdi_Zipinflate_dynamic(decomp_state);
    }
    if t == 0 as cab_ULONG {
        return fdi_Zipinflate_stored(decomp_state);
    }
    if t == 1 as cab_ULONG {
        return fdi_Zipinflate_fixed(decomp_state);
    }
    return 2 as cab_LONG;
}

unsafe extern "C" fn ZIPfdi_decomp(
    mut inlen: ::core::ffi::c_int,
    mut outlen: ::core::ffi::c_int,
    mut decomp_state: *mut fdi_decomp_state,
) -> ::core::ffi::c_int {
    let mut e: cab_LONG = 0;
    WINE_TRACE!("(inlen == %d, outlen == %d)\n", inlen, outlen);
    (*decomp_state).methods.zip.inpos = core::ptr::addr_of_mut!((*decomp_state).inbuf) as *mut cab_UBYTE;
    (*decomp_state).methods.zip.window_posn = 0 as cab_ULONG;
    (*decomp_state).methods.zip.bk = (*decomp_state).methods.zip.window_posn;
    (*decomp_state).methods.zip.bb = (*decomp_state).methods.zip.bk;
    if outlen > (ZIPWSIZE as i32) {
        return (DECR_DATAFORMAT as i32);
    }
    if *(*decomp_state)
        .methods
        .zip
        .inpos
        .offset(0 as isize) as ::core::ffi::c_int
        != 0x43 as ::core::ffi::c_int
        || *(*decomp_state)
            .methods
            .zip
            .inpos
            .offset(1 as isize) as ::core::ffi::c_int
            != 0x4B as ::core::ffi::c_int
    {
        return (DECR_ILLEGALDATA as i32);
    }
    (*decomp_state).methods.zip.inpos = (*decomp_state)
        .methods
        .zip
        .inpos
        .offset(2 as isize);
    loop {
        if fdi_Zipinflate_block(core::ptr::addr_of_mut!(e), decomp_state) != 0 {
            return (DECR_ILLEGALDATA as i32);
        }
        if !(e == 0) {
            break;
        }
    }
    return (DECR_OK as i32);
}

unsafe extern "C" fn fdi_alloc(cb: ULONG) -> *mut core::ffi::c_void {
    return HeapAlloc(GetProcessHeap(), 0, cb as SIZE_T) as *mut core::ffi::c_void;
}

unsafe extern "C" fn fdi_free(pv: *mut core::ffi::c_void) {
    HeapFree(GetProcessHeap(), 0 as DWORD, pv as PVOID);
}

#[no_mangle]
pub unsafe extern "C" fn mszip_decompress(mut inlen: ::core::ffi::c_int, mut outlen: ::core::ffi::c_int, mut inbuffer: *mut ::core::ffi::c_char, mut outbuffer: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut decomp_state: fdi_decomp_state = core::mem::zeroed();
    let mut fdi: FDI_Int = core::mem::zeroed();
    WINE_TRACE!("(%u, %u, %p, %p)\n", inlen, outlen, inbuffer, outbuffer);
    if (inlen > (CAB_INPUTMAX as i32)) || (outlen > (CAB_BLOCKMAX as i32)) {
        WINE_FIXME!("Big file not supported yet (inlen = %u, outlen = %u)\n", inlen, outlen);
        return (DECR_DATAFORMAT as i32);
    }
    fdi.pfnalloc =
        Some(fdi_alloc as unsafe extern "C" fn(ULONG) -> *mut ::core::ffi::c_void) as PFNALLOC;
    fdi.pfnfree = Some(fdi_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()) as PFNFREE;
    decomp_state.hfdi = core::ptr::addr_of_mut!(fdi) as *mut ::core::ffi::c_void;
    memcpy(
        core::ptr::addr_of_mut!(decomp_state.inbuf) as *mut cab_UBYTE as *mut ::core::ffi::c_void,
        inbuffer as *const ::core::ffi::c_void,
        inlen as usize,
    );
    ret = ZIPfdi_decomp(
        inlen as ::core::ffi::c_int,
        outlen as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(decomp_state),
    );
    memcpy(
        outbuffer as *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!(decomp_state.outbuf) as *mut cab_UBYTE as *const ::core::ffi::c_void,
        outlen as usize,
    );
    return ret;
}
