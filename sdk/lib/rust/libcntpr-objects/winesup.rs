//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/string/winesup.c as libcntpr builds it (`_LIBCNT_`): the fixed "C" locale
//! the kernel's Wine-derived CRT code reads through `get_locinfo()`, and scanf's float
//! store `_internal_handle_float`. libcntpr compiles with `-mlong-double-64` on every
//! arch, so the C's `long double` is `f64` and this is exact.
#![no_std]
#![allow(non_upper_case_globals, non_camel_case_types)]

/// locale.h's `struct lconv`.
#[repr(C)]
pub struct lconv {
    decimal_point: *const u8,
    thousands_sep: *const u8,
    grouping: *const u8,
    int_curr_symbol: *const u8,
    currency_symbol: *const u8,
    mon_decimal_point: *const u8,
    mon_thousands_sep: *const u8,
    mon_grouping: *const u8,
    positive_sign: *const u8,
    negative_sign: *const u8,
    int_frac_digits: i8,
    frac_digits: i8,
    p_cs_precedes: i8,
    p_sep_by_space: i8,
    n_cs_precedes: i8,
    n_sep_by_space: i8,
    p_sign_posn: i8,
    n_sign_posn: i8,
}

#[repr(C)]
pub struct LC_ID {
    w_language: u16,
    w_country: u16,
    w_code_page: u16,
}

#[repr(C)]
pub struct lc_category {
    locale: *mut u8,
    wlocale: *mut u16,
    refcount: *mut i32,
    wrefcount: *mut i32,
}

/// crtdefs.h's `threadlocinfo` (`struct threadlocaleinfostruct`).
#[repr(C)]
pub struct threadlocinfo {
    refcount: i32,
    lc_codepage: u32,
    lc_collate_cp: u32,
    lc_handle: [u32; 6],
    lc_id: [LC_ID; 6],
    lc_category: [lc_category; 6],
    lc_clike: i32,
    mb_cur_max: i32,
    lconv_intl_refcount: *mut i32,
    lconv_num_refcount: *mut i32,
    lconv_mon_refcount: *mut i32,
    lconv: *mut lconv,
    ctype1_refcount: *mut i32,
    ctype1: *mut u16,
    pctype: *const u16,
    pclmap: *const u8,
    pcumap: *const u8,
    lc_time_curr: *mut u8,
}

const NO_ID: LC_ID = LC_ID { w_language: 0, w_country: 0, w_code_page: 0 };
const NO_CATEGORY: lc_category = lc_category {
    locale: core::ptr::null_mut(),
    wlocale: core::ptr::null_mut(),
    refcount: core::ptr::null_mut(),
    wrefcount: core::ptr::null_mut(),
};

// The C's values, its odd ones included (" " grouping, "?" and "/" for the monetary
// separators, 4 for the precedence flags): nothing in the kernel formats money.
static mut _LIBCNT_lconv: lconv = lconv {
    decimal_point: c".".as_ptr().cast(),
    thousands_sep: c",".as_ptr().cast(),
    grouping: c" ".as_ptr().cast(),
    int_curr_symbol: c"$".as_ptr().cast(),
    currency_symbol: c"$".as_ptr().cast(),
    mon_decimal_point: c".".as_ptr().cast(),
    mon_thousands_sep: c"?".as_ptr().cast(),
    mon_grouping: c"/".as_ptr().cast(),
    positive_sign: c"+".as_ptr().cast(),
    negative_sign: c"-".as_ptr().cast(),
    int_frac_digits: 4,
    frac_digits: 4,
    p_cs_precedes: 4,
    p_sep_by_space: 1,
    n_cs_precedes: 0,
    n_sep_by_space: 1,
    p_sign_posn: 1,
    n_sign_posn: 1,
};

#[no_mangle]
pub static mut _LIBCNT_locinfo: threadlocinfo = threadlocinfo {
    refcount: 2,
    lc_codepage: 0, // CP_ACP
    lc_collate_cp: 0,
    lc_handle: [0; 6],
    lc_id: [NO_ID; 6],
    lc_category: [NO_CATEGORY; 6],
    lc_clike: 0,
    mb_cur_max: 2,
    lconv_intl_refcount: core::ptr::null_mut(),
    lconv_num_refcount: core::ptr::null_mut(),
    lconv_mon_refcount: core::ptr::null_mut(),
    lconv: &raw mut _LIBCNT_lconv,
    ctype1_refcount: core::ptr::null_mut(),
    ctype1: core::ptr::null_mut(),
    pctype: core::ptr::null(),
    pclmap: core::ptr::null(),
    pcumap: core::ptr::null(),
    lc_time_curr: core::ptr::null_mut(),
};

/// Scale the scanned mantissa `d` by 10^`exp`, then (unless
/// `suppress`) store it through the next `va_arg` pointer as a double (`l`/`L` prefix) or
/// a float. `ap` is the caller's `va_list *`; `va_list` is a `char *` whose slots are
/// pointer-sized, which is the width of the pointer being fetched.
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn _internal_handle_float(
    negative: i32,
    mut exp: i32,
    suppress: i32,
    d: u64,
    l_or_l_prefix: i32,
    ap: *mut *mut u8,
) {
    let mut cur: f64 = 1.0;
    let mut expcnt: f64 = 10.0;

    // The C saves the FP control word, masks every exception and restores it around the
    // arithmetic, but under `_LIBCNT_` winesup.h makes `_control87` an inline returning 0,
    // so the kernel build has never touched the control word. Neither does this.

    let negexp = exp < 0;
    if negexp {
        // C's `exp = -exp` at INT_MIN: clang wraps; so does this, and the loop still ends.
        exp = exp.wrapping_neg();
    }
    while exp != 0 {
        if exp & 1 != 0 {
            cur *= expcnt;
        }
        exp /= 2;
        expcnt *= expcnt;
    }
    cur = if negexp { d as f64 / cur } else { d as f64 * cur };

    if suppress == 0 {
        let slot = *ap as *mut *mut u8;
        *ap = (*ap).add(core::mem::size_of::<*mut u8>());
        let v = if negative != 0 { -cur } else { cur };
        if l_or_l_prefix != 0 {
            *(*slot as *mut f64) = v;
        } else {
            *(*slot as *mut f32) = v as f32;
        }
    }
}
