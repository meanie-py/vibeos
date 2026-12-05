use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(uniscribe): debug-channel macro, no Rust declaration emitted.

pub const b_BK: i32 = 1;
pub const b_CR: i32 = 2;
pub const b_LF: i32 = 3;
pub const b_CM: i32 = 4;
pub const b_SG: i32 = 5;
pub const b_GL: i32 = 6;
pub const b_CB: i32 = 7;
pub const b_SP: i32 = 8;
pub const b_ZW: i32 = 9;
pub const b_NL: i32 = 10;
pub const b_WJ: i32 = 11;
pub const b_JL: i32 = 12;
pub const b_JV: i32 = 13;
pub const b_JT: i32 = 14;
pub const b_H2: i32 = 15;
pub const b_H3: i32 = 16;
pub const b_XX: i32 = 17;
pub const b_OP: i32 = 18;
pub const b_CL: i32 = 19;
pub const b_CP: i32 = 20;
pub const b_QU: i32 = 21;
pub const b_NS: i32 = 22;
pub const b_EX: i32 = 23;
pub const b_SY: i32 = 24;
pub const b_IS: i32 = 25;
pub const b_PR: i32 = 26;
pub const b_PO: i32 = 27;
pub const b_NU: i32 = 28;
pub const b_AL: i32 = 29;
pub const b_ID: i32 = 30;
pub const b_IN: i32 = 31;
pub const b_HY: i32 = 32;
pub const b_BB: i32 = 33;
pub const b_BA: i32 = 34;
pub const b_SA: i32 = 35;
pub const b_AI: i32 = 36;
pub const b_B2: i32 = 37;
pub const b_HL: i32 = 38;
pub const b_CJ: i32 = 39;
pub const b_RI: i32 = 40;
pub const b_EB: i32 = 41;
pub const b_EM: i32 = 42;
pub const b_ZWJ: i32 = 43;
pub const b_AK: i32 = 44;
pub const b_AP: i32 = 45;
pub const b_AS: i32 = 46;
pub const b_VF: i32 = 47;
pub const b_VI: i32 = 48;
pub const b_HH: i32 = 49;

pub const b_r: i32 = 1;
pub const b_s: i32 = 2;
pub const b_x: i32 = 3;

unsafe extern "C" fn debug_output_breaks(breaks: *const i16, count: i32) {
    if TRACE_ON!(__wine_dbch_uniscribe) != 0 {
        let mut i: i32 = 0;
        while i < count && i < 200 {
            match *breaks.offset(i as isize) as i32 {
                3 => {
                    // b_x
                    TRACE!("x");
                }
                1 => {
                    // b_r
                    TRACE!("!");
                }
                2 => {
                    // b_s
                    TRACE!("+");
                }
                _ => {
                    TRACE!("*");
                }
            }
            i += 1;
        }
        if i == 200 {
            TRACE!("...");
        }
        TRACE!("]\n");
    }
}

unsafe extern "C" fn else_break(before: *mut i16, class: i16) {
    if *before as i32 == 0 {
        *before = class;
    }
}
#[no_mangle]
pub unsafe extern "C" fn BREAK_line(mut chars: *const WCHAR, mut count: ::core::ffi::c_int, mut sa: *const SCRIPT_ANALYSIS, mut la: *mut SCRIPT_LOGATTR) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut break_class: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    let mut break_before: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    WINE_TRACE!("In      %s\n", debugstr_wn(chars, count));

    break_class = malloc(
        (count as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>()),
    ) as *mut ::core::ffi::c_short;
    break_before = malloc(
        (count as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>()),
    ) as *mut ::core::ffi::c_short;

    i = 0 as ::core::ffi::c_int;
    while i < count {
        *break_class.offset(i as isize) = get_table_entry_32(
            &raw const wine_linebreak_table as *const ::core::ffi::c_ushort,
            *chars.offset(i as isize) as UINT,
        ) as ::core::ffi::c_short;
        *break_before.offset(i as isize) = 0 as ::core::ffi::c_short;

        memset(
            la.offset(i as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<SCRIPT_LOGATTR>(),
        );

        (*la.offset(i as isize)).set_fCharStop(TRUE as BYTE);
        match *break_class.offset(i as isize) as ::core::ffi::c_int {
            1 | 9 | 8 => {
                (*la.offset(i as isize)).set_fWhiteSpace(TRUE as BYTE);
            }
            4 => {
                (*la.offset(i as isize)).set_fCharStop(FALSE as BYTE);
            }
            _ => {}
        }
        i += 1;
    }

    /* LB1 */
    /* TODO: Have outside algorithms for these scripts */
    i = 0 as ::core::ffi::c_int;
    while i < count {
        match *break_class.offset(i as isize) as ::core::ffi::c_int {
            36 | 35 | 5 | 17 => {
                *break_class.offset(i as isize) = b_AL as ::core::ffi::c_short;
            }
            39 => {
                *break_class.offset(i as isize) = b_NS as ::core::ffi::c_short;
            }
            _ => {}
        }
        i += 1;
    }

    /* LB2 - LB3 */
    *break_before.offset(0 as isize) = b_x as ::core::ffi::c_short;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let mut fall: bool = false;
        match *break_class.offset(i as isize) as ::core::ffi::c_int {
            /* LB4 - LB6 */
            2 => {
                /* b_CR */
                if i < count - 1
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_LF as ::core::ffi::c_int
                {
                    else_break(
                        break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                    fall = false;
                } else {
                    fall = true;
                }
            }
            3 | 10 | 1 => {
                /* b_LF, b_NL, b_BK */
                fall = true;
            }
            8 => {
                /* b_SP */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
                fall = false;
            }
            9 => {
                /* b_ZW */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
                /* LB8 */
                while i < count - 1
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_SP as ::core::ffi::c_int
                {
                    i += 1;
                }
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_s as ::core::ffi::c_short,
                );
                fall = false;
            }
            _ => {
                fall = false;
            }
        }
        if fall {
            if i < count - 1 {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_r as ::core::ffi::c_short,
                );
            }
            else_break(
                break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                b_x as ::core::ffi::c_short,
            );
        }
        i += 1;
    }

    debug_output_breaks(break_before as *const ::core::ffi::c_short, count);

    /* LB9 - LB10 */
    i = 0 as ::core::ffi::c_int;
    while i < count {
        if *break_class.offset(i as isize) as ::core::ffi::c_int == b_CM as ::core::ffi::c_int {
            if i > 0 {
                match *break_class.offset((i - 1) as isize) as ::core::ffi::c_int {
                    8 | 1 | 2 | 3 | 10 | 9 => {
                        *break_class.offset(i as isize) = b_AL as ::core::ffi::c_short;
                    }
                    _ => {
                        *break_class.offset(i as isize) =
                            *break_class.offset((i - 1) as isize);
                    }
                }
            } else {
                *break_class.offset(i as isize) = b_AL as ::core::ffi::c_short;
            }
        }
        i += 1;
    }

    i = 0 as ::core::ffi::c_int;
    while i < count {
        match *break_class.offset(i as isize) as ::core::ffi::c_int {
            /* LB11 */
            11 => {
                /* b_WJ */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
                if i < count - 1 {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                }
            }
            /* LB12 */
            6 => {
                /* b_GL */
                if i < count - 1 {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                }
                /* LB12a */
                if i > 0 {
                    if *break_class.offset((i - 1) as isize) as ::core::ffi::c_int
                        != b_SP as ::core::ffi::c_int
                        && *break_class.offset((i - 1) as isize) as ::core::ffi::c_int
                            != b_BA as ::core::ffi::c_int
                        && *break_class.offset((i - 1) as isize) as ::core::ffi::c_int
                            != b_HY as ::core::ffi::c_int
                        && *break_class.offset((i - 1) as isize) as ::core::ffi::c_int
                            != b_HH as ::core::ffi::c_int
                    {
                        else_break(
                            break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                    }
                }
            }
            /* LB13 */
            19 | 20 | 23 | 25 | 24 => {
                /* b_CL, b_CP, b_EX, b_IS, b_SY */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
            /* LB14 */
            17 => {
                /* b_OP */
                while i < count - 1
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_SP as ::core::ffi::c_int
                {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                    i += 1;
                }
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
            /* LB15 */
            18 => {
                /* b_QU */
                j = i + 1;
                while j < count - 1
                    && *break_class.offset(j as isize) as ::core::ffi::c_int == b_SP as ::core::ffi::c_int
                {
                    j += 1;
                }
                if *break_class.offset(j as isize) as ::core::ffi::c_int == b_OP as ::core::ffi::c_int {
                    while j > i {
                        else_break(
                            break_before.offset(j as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                        j -= 1;
                    }
                }
            }
            /* LB16 */
            22 => {
                /* b_NS */
                j = i - 1;
                while j > 0
                    && *break_class.offset(j as isize) as ::core::ffi::c_int == b_SP as ::core::ffi::c_int
                {
                    j -= 1;
                }
                if *break_class.offset(j as isize) as ::core::ffi::c_int == b_CL as ::core::ffi::c_int
                    || *break_class.offset(j as isize) as ::core::ffi::c_int == b_CP as ::core::ffi::c_int
                {
                    j += 1;
                    while j <= i {
                        else_break(
                            break_before.offset(j as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                        j += 1;
                    }
                }
            }
            /* LB17 */
            37 => {
                /* b_B2 */
                j = i + 1;
                while j < count
                    && *break_class.offset(j as isize) as ::core::ffi::c_int == b_SP as ::core::ffi::c_int
                {
                    j += 1;
                }
                if *break_class.offset(j as isize) as ::core::ffi::c_int == b_B2 as ::core::ffi::c_int {
                    while j > i {
                        else_break(
                            break_before.offset(j as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                        j -= 1;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }

    debug_output_breaks(break_before as *const ::core::ffi::c_short, count);

    i = 0 as ::core::ffi::c_int;
    while i < count {
        match *break_class.offset(i as isize) as ::core::ffi::c_int {
            /* LB18 */
            8 => {
                /* b_SP */
                if i < count - 1 {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_s as ::core::ffi::c_short,
                    );
                }
            }
            /* LB19 */
            18 => {
                /* b_QU */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
                if i < count - 1 {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                }
            }
            /* LB20 */
            7 => {
                /* b_CB */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_s as ::core::ffi::c_short,
                );
                if i < count - 1 {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_s as ::core::ffi::c_short,
                    );
                }
            }
            /* LB21 */
            34 | 32 | 49 | 22 => {
                /* b_BA, b_HY, b_HH, b_NS */
                else_break(
                    break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
            33 => {
                /* b_BB */
                if i < count - 1 {
                    else_break(
                        break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                        b_x as ::core::ffi::c_short,
                    );
                }
            }
            /* LB21a */
            38 => {
                /* b_HL */
                if i < count - 2 {
                    match *break_class.offset((i + 1) as isize) as ::core::ffi::c_int {
                        32 | 49 | 34 => {
                            else_break(
                                break_before.offset((i + 2) as isize) as *mut ::core::ffi::c_short,
                                b_x as ::core::ffi::c_short,
                            );
                        }
                        _ => {}
                    }
                }
            }
            /* LB22 */
            31 => {
                /* b_IN */
                if i > 0 {
                    match *break_class.offset((i - 1) as isize) as ::core::ffi::c_int {
                        29 | 38 | 30 | 31 | 28 => {
                            else_break(
                                break_before.offset(i as isize) as *mut ::core::ffi::c_short,
                                b_x as ::core::ffi::c_short,
                            );
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        if i < count - 1 {
            /* LB23 */
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_ID as ::core::ffi::c_int
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_PO as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_AL as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_HL as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_NU as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_AL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_NU as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
            /* LB24 */
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PR as ::core::ffi::c_int
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_ID as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PR as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_AL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PR as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PO as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_AL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PO as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }

            /* LB25 */
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_CL as ::core::ffi::c_int
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_PO as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_CP as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_PO as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_CL as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_PR as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_CP as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_PR as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_NU as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_PO as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_NU as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_PR as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PO as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_OP as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PO as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PR as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_OP as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_PR as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_HY as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_IS as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_NU as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_SY as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }

            /* LB26 */
            if *break_class.offset(i as isize) as ::core::ffi::c_int == b_JL as ::core::ffi::c_int {
                match *break_class.offset((i + 1) as isize) as ::core::ffi::c_int {
                    12 | 13 | 15 | 16 => {
                        else_break(
                            break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                    }
                    _ => {}
                }
            }
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_JV as ::core::ffi::c_int
                || *break_class.offset(i as isize) as ::core::ffi::c_int == b_H2 as ::core::ffi::c_int)
                && (*break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_JV as ::core::ffi::c_int
                    || *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_JT as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_JT as ::core::ffi::c_int
                || *break_class.offset(i as isize) as ::core::ffi::c_int == b_H3 as ::core::ffi::c_int)
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_JT as ::core::ffi::c_int
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }

            /* LB27 */
            match *break_class.offset(i as isize) as ::core::ffi::c_int {
                12 | 13 | 14 | 15 | 16 => {
                    if *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_IN as ::core::ffi::c_int
                        || *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                            == b_PO as ::core::ffi::c_int
                    {
                        else_break(
                            break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                    }
                }
                _ => {}
            }
            if *break_class.offset(i as isize) as ::core::ffi::c_int == b_PR as ::core::ffi::c_int {
                match *break_class.offset((i + 1) as isize) as ::core::ffi::c_int {
                    12 | 13 | 14 | 15 | 16 => {
                        else_break(
                            break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                            b_x as ::core::ffi::c_short,
                        );
                    }
                    _ => {}
                }
            }

            /* LB28 */
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_AL as ::core::ffi::c_int
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_AL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_AL as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_HL as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_AL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_HL as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }

            /* LB29 */
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_IS as ::core::ffi::c_int
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_AL as ::core::ffi::c_int)
                || (*break_class.offset(i as isize) as ::core::ffi::c_int == b_IS as ::core::ffi::c_int
                    && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }

            /* LB30 */
            if (*break_class.offset(i as isize) as ::core::ffi::c_int == b_AL as ::core::ffi::c_int
                || *break_class.offset(i as isize) as ::core::ffi::c_int == b_HL as ::core::ffi::c_int
                || *break_class.offset(i as isize) as ::core::ffi::c_int == b_NU as ::core::ffi::c_int)
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_OP as ::core::ffi::c_int
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
            if *break_class.offset(i as isize) as ::core::ffi::c_int == b_CP as ::core::ffi::c_int
                && (*break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_AL as ::core::ffi::c_int
                    || *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_HL as ::core::ffi::c_int
                    || *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                        == b_NU as ::core::ffi::c_int)
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }

            /* LB30a */
            if *break_class.offset(i as isize) as ::core::ffi::c_int == b_RI as ::core::ffi::c_int
                && *break_class.offset((i + 1) as isize) as ::core::ffi::c_int
                    == b_RI as ::core::ffi::c_int
            {
                else_break(
                    break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
                    b_x as ::core::ffi::c_short,
                );
            }
        }
        i += 1;
    }
    debug_output_breaks(break_before as *const ::core::ffi::c_short, count);

    /* LB31 */
    i = 0 as ::core::ffi::c_int;
    while i < count - 1 {
        else_break(
            break_before.offset((i + 1) as isize) as *mut ::core::ffi::c_short,
            b_s as ::core::ffi::c_short,
        );
        i += 1;
    }

    debug_output_breaks(break_before as *const ::core::ffi::c_short, count);
    i = 0 as ::core::ffi::c_int;
    while i < count {
        if *break_before.offset(i as isize) as ::core::ffi::c_int != b_x as ::core::ffi::c_int {
            (*la.offset(i as isize)).set_fSoftBreak(TRUE as BYTE);
            (*la.offset(i as isize)).set_fWordStop(TRUE as BYTE);
        }
        i += 1;
    }

    free(break_before as *mut ::core::ffi::c_void);
    free(break_class as *mut ::core::ffi::c_void);
}
