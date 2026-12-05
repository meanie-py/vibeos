use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn debug_output_string(str: *const WCHAR, char_count: ::core::ffi::c_uint, f: lexical_function) {
    let mut i: ::core::ffi::c_int = 0;
    if TRACE_ON!(__wine_dbch_uniscribe) != 0 {
        i = 0;
        while (i as ::core::ffi::c_uint) < char_count {
            match (f.unwrap_unchecked())(*str.offset(i as isize)) {
                11 => {
                    // lex_Consonant
                    TRACE!("C");
                }
                13 => {
                    // lex_Ra
                    TRACE!("Ra");
                }
                10 => {
                    // lex_Vowel
                    TRACE!("V");
                }
                16 => {
                    // lex_Nukta
                    TRACE!("N");
                }
                0 => {
                    // lex_Halant
                    TRACE!("H");
                }
                7 => {
                    // lex_ZWNJ
                    TRACE!("Zwnj");
                }
                6 => {
                    // lex_ZWJ
                    TRACE!("Zwj");
                }
                2 => {
                    // lex_Matra_post
                    TRACE!("Mp");
                }
                4 => {
                    // lex_Matra_above
                    TRACE!("Ma");
                }
                5 => {
                    // lex_Matra_below
                    TRACE!("Mb");
                }
                3 => {
                    // lex_Matra_pre
                    TRACE!("Mm");
                }
                9 => {
                    // lex_Modifier
                    TRACE!("Sm");
                }
                14 => {
                    // lex_Vedic
                    TRACE!("Vd");
                }
                15 => {
                    // lex_Anudatta
                    TRACE!("A");
                }
                1 => {
                    // lex_Composed_Vowel
                    TRACE!("t");
                }
                _ => {
                    TRACE!("X");
                }
            }
            i += 1;
        }
        TRACE!("\n");
    }
}

unsafe extern "C" fn is_matra(type_: ::core::ffi::c_int) -> BOOL {
    return (type_ == lex_Matra_above as ::core::ffi::c_int
        || type_ == lex_Matra_below as ::core::ffi::c_int
        || type_ == lex_Matra_pre as ::core::ffi::c_int
        || type_ == lex_Matra_post as ::core::ffi::c_int
        || type_ == lex_Composed_Vowel as ::core::ffi::c_int) as BOOL;
}

unsafe extern "C" fn is_joiner(mut type_0: ::core::ffi::c_int) -> BOOL {
    return (type_0 == lex_ZWJ as ::core::ffi::c_int || type_0 == lex_ZWNJ as ::core::ffi::c_int)
        as BOOL;
}

unsafe extern "C" fn consonant_header(input: *const WCHAR, cChar: ::core::ffi::c_uint, start: ::core::ffi::c_uint, mut next: ::core::ffi::c_uint, lex: lexical_function) -> ::core::ffi::c_int {
    if is_consonant((lex.unwrap_unchecked())(*input.offset(next as isize))) == 0 {
        return -1;
    }
    next = next.wrapping_add(1);
    if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Nukta as ::core::ffi::c_int {
        next = next.wrapping_add(1);
    }
    if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Halant as ::core::ffi::c_int {
        next = next.wrapping_add(1);
        if next < cChar && is_joiner((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0 {
            next = next.wrapping_add(1);
        }
        if next < cChar && is_consonant((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0 {
            return next as ::core::ffi::c_int;
        }
    } else if next < cChar
        && is_joiner((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0
        && (lex.unwrap_unchecked())(*input.offset(next.wrapping_add(1) as isize)) == lex_Halant as ::core::ffi::c_int
    {
        next = next.wrapping_add(2);
        if next < cChar && is_consonant((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0 {
            return next as ::core::ffi::c_int;
        }
    }
    return -1;
}

unsafe extern "C" fn parse_consonant_syllable(
    input: *const WCHAR,
    cChar: ::core::ffi::c_uint,
    start: ::core::ffi::c_uint,
    main: *mut ::core::ffi::c_uint,
    mut next: ::core::ffi::c_uint,
    lex: lexical_function,
) -> ::core::ffi::c_int {
    let mut check: ::core::ffi::c_int;
    let mut headers: ::core::ffi::c_int = 0;
    loop {
        check = consonant_header(input, cChar, start, next, lex);
        if check != -1 {
            next = check as ::core::ffi::c_uint;
            headers += 1;
        }
        if !(check != -1) {
            break;
        }
    }
    if headers != 0
        || is_consonant((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0
    {
        *main = next;
        next = next.wrapping_add(1);
    } else {
        return -1;
    }
    if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Nukta as ::core::ffi::c_int
    {
        next = next.wrapping_add(1);
    }
    if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize))
            == lex_Anudatta as ::core::ffi::c_int
    {
        next = next.wrapping_add(1);
    }

    if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Halant as ::core::ffi::c_int
    {
        next = next.wrapping_add(1);
        if next < cChar
            && is_joiner((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0
        {
            next = next.wrapping_add(1);
        }
    } else if next < cChar {
        while next < cChar
            && is_matra((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0
        {
            next = next.wrapping_add(1);
        }
        if next < cChar
            && (lex.unwrap_unchecked())(*input.offset(next as isize))
                == lex_Nukta as ::core::ffi::c_int
        {
            next = next.wrapping_add(1);
        }
        if next < cChar
            && (lex.unwrap_unchecked())(*input.offset(next as isize))
                == lex_Halant as ::core::ffi::c_int
        {
            next = next.wrapping_add(1);
        }
    }
    if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize))
            == lex_Modifier as ::core::ffi::c_int
    {
        next = next.wrapping_add(1);
    }
    if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Vedic as ::core::ffi::c_int
    {
        next = next.wrapping_add(1);
    }
    return next as ::core::ffi::c_int;
}

unsafe extern "C" fn parse_vowel_syllable(
    input: *const WCHAR,
    cChar: ::core::ffi::c_uint,
    start: ::core::ffi::c_uint,
    mut next: ::core::ffi::c_uint,
    lex: lexical_function,
) -> ::core::ffi::c_int {
    if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Nukta as ::core::ffi::c_int {
        next = next.wrapping_add(1);
    }
    if next < cChar
        && is_joiner((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0
        && (lex.unwrap_unchecked())(*input.offset(next.wrapping_add(1) as isize)) == lex_Halant as ::core::ffi::c_int
        && is_consonant((lex.unwrap_unchecked())(*input.offset(next.wrapping_add(2) as isize))) != 0
    {
        next = next.wrapping_add(3);
    } else if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Halant as ::core::ffi::c_int
        && is_consonant((lex.unwrap_unchecked())(*input.offset(next.wrapping_add(1) as isize))) != 0
    {
        next = next.wrapping_add(2);
    } else if next < cChar
        && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_ZWJ as ::core::ffi::c_int
        && is_consonant((lex.unwrap_unchecked())(*input.offset(next.wrapping_add(1) as isize))) != 0
    {
        next = next.wrapping_add(2);
    }

    if next < cChar && is_matra((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0 {
        while next < cChar && is_matra((lex.unwrap_unchecked())(*input.offset(next as isize))) != 0 {
            next = next.wrapping_add(1);
        }
        if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Nukta as ::core::ffi::c_int {
            next = next.wrapping_add(1);
        }
        if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Halant as ::core::ffi::c_int {
            next = next.wrapping_add(1);
        }
    }

    if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Modifier as ::core::ffi::c_int {
        next = next.wrapping_add(1);
    }
    if next < cChar && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Vedic as ::core::ffi::c_int {
        next = next.wrapping_add(1);
    }
    return next as ::core::ffi::c_int;
}

unsafe extern "C" fn Indic_process_next_syllable(input: *const WCHAR, cChar: ::core::ffi::c_uint, start: ::core::ffi::c_uint, main: *mut ::core::ffi::c_uint, next: ::core::ffi::c_uint, lex: lexical_function) -> ::core::ffi::c_int {
    if (lex.unwrap_unchecked())(*input.add(next as usize)) == lex_Vowel as ::core::ffi::c_int {
        *main = next;
        return parse_vowel_syllable(input, cChar, start, next.wrapping_add(1), lex);
    } else if cChar > next.wrapping_add(3)
        && (lex.unwrap_unchecked())(*input.add(next as usize)) == lex_Ra as ::core::ffi::c_int
        && (lex.unwrap_unchecked())(*input.add(next.wrapping_add(1) as usize)) == lex_Halant as ::core::ffi::c_int
        && (lex.unwrap_unchecked())(*input.add(next.wrapping_add(2) as usize)) == lex_Vowel as ::core::ffi::c_int
    {
        *main = next.wrapping_add(2);
        return parse_vowel_syllable(input, cChar, start, next.wrapping_add(3), lex);
    }

    else if start == next && (lex.unwrap_unchecked())(*input.add(next as usize)) == lex_NBSP as ::core::ffi::c_int {
        *main = next;
        return parse_vowel_syllable(input, cChar, start, next.wrapping_add(1), lex);
    } else if start == next
        && cChar > next.wrapping_add(3)
        && (lex.unwrap_unchecked())(*input.add(next as usize)) == lex_Ra as ::core::ffi::c_int
        && (lex.unwrap_unchecked())(*input.add(next.wrapping_add(1) as usize)) == lex_Halant as ::core::ffi::c_int
        && (lex.unwrap_unchecked())(*input.add(next.wrapping_add(2) as usize)) == lex_NBSP as ::core::ffi::c_int
    {
        *main = next.wrapping_add(2);
        return parse_vowel_syllable(input, cChar, start, next.wrapping_add(3), lex);
    }

    return parse_consonant_syllable(input, cChar, start, main, next, lex);
}

unsafe extern "C" fn Consonant_is_post_base_form(hdc: HDC, psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache, pwChar: *const WCHAR, s: *const IndicSyllable, lexical: lexical_function, modern: BOOL) -> BOOL {
    if is_consonant((lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize))) != 0
        && (*s).base > (*s).start
        && (lexical.unwrap_unchecked())(*pwChar.offset(((*s).base as i32 - 1) as isize)) == lex_Halant as i32
    {
        if modern != 0 {
            return (SHAPE_does_GSUB_feature_apply_to_chars(hdc, psa, psc, pwChar.offset(((*s).base as i32 - 1) as isize), 1, 2, b"pstf\0".as_ptr() as *const i8) > 0) as i32;
        } else {
            let mut cc: [WCHAR; 2] = [0; 2];
            cc[0] = *pwChar.offset((*s).base as isize);
            cc[1] = *pwChar.offset(((*s).base as i32 - 1) as isize);
            return (SHAPE_does_GSUB_feature_apply_to_chars(hdc, psa, psc, core::ptr::addr_of_mut!(cc) as *mut WCHAR, 1, 2, b"pstf\0".as_ptr() as *const i8) > 0) as i32;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn Consonant_is_below_base_form(hdc: HDC, psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache, pwChar: *const WCHAR, s: *const IndicSyllable, lexical: lexical_function, modern: BOOL) -> BOOL {
    if is_consonant((lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize))) != 0
        && (*s).base > (*s).start
        && (lexical.unwrap_unchecked())(*pwChar.offset(((*s).base as i32 - 1) as isize)) == lex_Halant as i32
    {
        if modern != 0 {
            return ((SHAPE_does_GSUB_feature_apply_to_chars(
                hdc,
                psa,
                psc,
                pwChar.offset(((*s).base as i32 - 1) as isize),
                1,
                2,
                b"blwf\0".as_ptr() as *const i8,
            ) > 0) as BOOL);
        } else {
            let mut cc: [WCHAR; 2] = [0; 2];
            cc[0] = *pwChar.offset((*s).base as isize);
            cc[1] = *pwChar.offset(((*s).base as i32 - 1) as isize);
            return ((SHAPE_does_GSUB_feature_apply_to_chars(
                hdc,
                psa,
                psc,
                core::ptr::addr_of_mut!(cc) as *mut WCHAR,
                1,
                2,
                b"blwf\0".as_ptr() as *const i8,
            ) > 0) as BOOL);
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn Consonant_is_pre_base_form(hdc: HDC, psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache, pwChar: *const WCHAR, s: *const IndicSyllable, lexical: lexical_function, modern: BOOL) -> BOOL {
    if is_consonant((lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize))) != 0 && (*s).base > (*s).start && (lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize - 1 as isize)) == lex_Halant as i32 {
        if modern != 0 {
            return (SHAPE_does_GSUB_feature_apply_to_chars(hdc, psa, psc, pwChar.offset((*s).base as isize - 1 as isize), 1, 2, b"pref\0".as_ptr() as *const i8) > 0) as BOOL;
        } else {
            let mut cc: [WCHAR; 2] = [0; 2];
            cc[0 as usize] = *pwChar.offset((*s).base as isize);
            cc[1 as usize] = *pwChar.offset((*s).base as isize - 1 as isize);
            return (SHAPE_does_GSUB_feature_apply_to_chars(hdc, psa, psc, core::ptr::addr_of_mut!(cc) as *mut WCHAR, 1, 2, b"pref\0".as_ptr() as *const i8) > 0) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn Consonant_is_ralf(
    hdc: HDC,
    psa: *mut SCRIPT_ANALYSIS,
    psc: *mut ScriptCache,
    pwChar: *const WCHAR,
    s: *const IndicSyllable,
    lexical: lexical_function,
) -> BOOL {
    if ((lexical.unwrap_unchecked())(*pwChar.offset((*s).start as isize)) == lex_Ra as i32)
        && (*s).end > (*s).start
        && (lexical.unwrap_unchecked())(
            *pwChar.offset(((*s).start as i32 + 1) as isize),
        ) == lex_Halant as i32
    {
        return (SHAPE_does_GSUB_feature_apply_to_chars(
            hdc,
            psa,
            psc,
            pwChar.offset((*s).start as isize),
            1,
            2,
            b"rphf\0".as_ptr() as *const i8,
        ) > 0) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn FindBaseConsonant(
    mut hdc: HDC,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut psc: *mut ScriptCache,
    mut input: *const WCHAR,
    mut s: *mut IndicSyllable,
    mut lex: lexical_function,
    mut modern: BOOL,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut blwf: BOOL = (FALSE as i32);
    let mut pref: BOOL = (FALSE as i32);

    /* remove ralf from consideration */
    if Consonant_is_ralf(hdc, psa, psc, input, s, lex) != 0 {
        (*s).ralf = (*s).start;
        (*s).start += 2;
    }

    /* try to find a base consonant */
    if is_consonant((lex.unwrap_unchecked())(*input.offset((*s).base as isize))) == 0 {
        i = (*s).end as ::core::ffi::c_int;
        while i >= (*s).start {
            if is_consonant((lex.unwrap_unchecked())(*input.offset(i as isize))) != 0 {
                (*s).base = i as INT;
                break;
            } else {
                i -= 1;
            }
        }
    }

    loop {
        blwf = Consonant_is_below_base_form(hdc, psa, psc, input, s, lex, modern);
        if !(blwf != 0
            || Consonant_is_post_base_form(hdc, psa, psc, input, s, lex, modern) != 0
            || {
                pref = Consonant_is_pre_base_form(hdc, psa, psc, input, s, lex, modern);
                pref != 0
            })
        {
            break;
        }
        if blwf != 0 && (*s).blwf == -1 {
            (*s).blwf = ((*s).base as ::core::ffi::c_int - 1) as INT;
        }
        if pref != 0 && (*s).pref == -1 {
            (*s).pref = ((*s).base as ::core::ffi::c_int - 1) as INT;
        }

        i = (*s).base as ::core::ffi::c_int - 1;
        while i >= (*s).start {
            if is_consonant((lex.unwrap_unchecked())(*input.offset(i as isize))) != 0 {
                (*s).base = i as INT;
                break;
            } else {
                i -= 1;
            }
        }
    }

    if (*s).ralf >= 0 {
        (*s).start = (*s).ralf;
    }

    if (*s).ralf == (*s).base {
        (*s).ralf = -1 as INT;
    }

    return (*s).base as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Indic_ParseSyllables(mut hdc: HDC, mut psa: *mut SCRIPT_ANALYSIS, mut psc: *mut ScriptCache, mut input: *const WCHAR, mut cChar: ::core::ffi::c_uint, mut syllables: *mut *mut IndicSyllable, mut syllable_count: *mut ::core::ffi::c_int, mut lex: lexical_function, mut modern: BOOL) {
    let mut center: ::core::ffi::c_uint = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut next: ::core::ffi::c_int = 0;

    *syllable_count = 0;

    if lex.is_none() {
        ERR!("Failure to have required functions\n");
        return;
    }

    debug_output_string(input, cChar, lex);
    while next != -1 {
        while ((next as ::core::ffi::c_uint) < cChar)
            && (lex.unwrap_unchecked())(*input.offset(next as isize)) == lex_Generic as ::core::ffi::c_int
        {
            next += 1;
        }
        index = next;
        if next as ::core::ffi::c_uint >= cChar {
            break;
        }
        next = Indic_process_next_syllable(
            input,
            cChar,
            0,
            core::ptr::addr_of_mut!(center),
            index as ::core::ffi::c_uint,
            lex,
        );
        if next != -1 {
            *syllables = realloc(
                *syllables as *mut ::core::ffi::c_void,
                core::mem::size_of::<IndicSyllable>()
                    .wrapping_mul((*syllable_count + 1) as usize),
            ) as *mut IndicSyllable;
            (*(*syllables).offset(*syllable_count as isize)).start = index as INT;
            (*(*syllables).offset(*syllable_count as isize)).base = center as INT;
            (*(*syllables).offset(*syllable_count as isize)).ralf = -1 as INT;
            (*(*syllables).offset(*syllable_count as isize)).blwf = -1 as INT;
            (*(*syllables).offset(*syllable_count as isize)).pref = -1 as INT;
            (*(*syllables).offset(*syllable_count as isize)).end =
                (next - 1) as INT;
            FindBaseConsonant(
                hdc,
                psa,
                psc,
                input,
                (*syllables).offset(*syllable_count as isize) as *mut IndicSyllable,
                lex,
                modern,
            );
            index = next;
            *syllable_count = *syllable_count + 1;
        } else if (index as ::core::ffi::c_uint) < cChar {
            index += 1;
            next = index;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn Indic_ReorderCharacters(hdc: HDC, psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache, input: *mut WCHAR, cChar: ::core::ffi::c_uint, syllables: *mut *mut IndicSyllable, syllable_count: *mut ::core::ffi::c_int, lex: lexical_function, reorder_f: reorder_function, modern: BOOL) {
    let mut i: ::core::ffi::c_int;
    if reorder_f.is_none() {
        ERR!("Failure to have required functions\n");
        return;
    }

    Indic_ParseSyllables(hdc, psa, psc, input, cChar, syllables, syllable_count, lex, modern);
    i = 0;
    while i < *syllable_count {
        let reorder_f = reorder_f.unwrap_unchecked();
        reorder_f(input, (*syllables).offset(i as isize), lex);
        i += 1;
    }
}
