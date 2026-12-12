use crate::dwrite::bracket::bidi_bracket_table;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut debug_type: [[::core::ffi::c_char; 4]; 23] = unsafe {
    [
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"ON\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"L\0\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"R\0\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"AN\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"EN\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"AL\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"NSM\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"CS\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"ES\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"ET\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"BN\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"S\0\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"WS\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"B\0\0\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"RLO\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"RLE\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"LRO\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"LRE\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"PDF\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"LRI\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"RLI\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"FSI\0"),
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"PDI\0"),
    ]
};

// WINE_DEFAULT_DEBUG_CHANNEL(bidi): debug-channel declaration, no Rust equivalent emitted here.

// `extern const unsigned short bidi_bracket_table[];` and
// `extern const unsigned short bidi_direction_table[];` are declarations only.
// Their definitions (and element counts) are not in this preamble, so they are
// not emitted here and must be provided by the file that defines them.

// ASSERT(x), odd(x), push_stack, pop_stack, valid_level: function-like macros, skipped.

pub const MAX_DEPTH: i32 = 125;

pub const L: i32 = 1;
pub const R: i32 = 2;
pub const AN: i32 = 3;
pub const EN: i32 = 4;
pub const AL: i32 = 5;
pub const NSM: i32 = 6;
pub const CS: i32 = 7;
pub const ES: i32 = 8;
pub const ET: i32 = 9;
pub const BN: i32 = 10;
pub const S: i32 = 11;
pub const WS: i32 = 12;
pub const RLO: i32 = 14;
pub const RLE: i32 = 15;
pub const LRO: i32 = 16;
pub const LRE: i32 = 17;
pub const PDF: i32 = 18;
pub const LRI: i32 = 19;
pub const RLI: i32 = 20;
pub const FSI: i32 = 21;
pub const PDI: i32 = 22;
pub const NI: i32 = ON;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct StackItem {
    pub level: UINT8,
    pub override_: UINT8,
    pub isolate: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Run {
    pub start: i32,
    pub end: i32,
    pub e: UINT8,
}
pub type PRun = *mut Run;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RunChar {
    pub ch: WCHAR,
    pub class: *mut UINT8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IsolatedRun {
    pub entry: list,
    pub length: i32,
    pub sos: UINT8,
    pub eos: UINT8,
    pub e: UINT8,
    pub item: [RunChar; 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct BracketPair {
    pub start: i32,
    pub end: i32,
}


unsafe extern "C" fn bidi_dump_types(header: *const ::core::ffi::c_char, chars: *const bidi_char, start: UINT32, end: UINT32) {
    let mut i: ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0;
    TRACE!("%s:", header);
    i = start as ::core::ffi::c_int;
    while (i as UINT32) < end && len < 200 {
        TRACE!(" %s", &raw const *(&raw const debug_type as *const [::core::ffi::c_char; 4]).offset((*chars.offset(i as isize)).bidi_class as isize) as *const ::core::ffi::c_char);
        len = (len as usize).wrapping_add(
            strlen(
                &raw const *(&raw const debug_type as *const [::core::ffi::c_char; 4]).offset((*chars.offset(i as isize)).bidi_class as isize) as *const ::core::ffi::c_char,
            )
            .wrapping_add(1 as usize),
        ) as ::core::ffi::c_int;
        i += 1;
    }
    if i as UINT32 != end {
        TRACE!("...");
    }
    TRACE!("\n");
}

unsafe extern "C" fn get_greater_even_level(mut level: UINT8) -> UINT8 {
    return (if odd!(level) != 0 {
        level as i32 + 1
    } else {
        level as i32 + 2
    }) as UINT8;
}

unsafe extern "C" fn get_greater_odd_level(level: UINT8) -> UINT8 {
    return (if odd!(level as i32) != 0 {
        level as i32 + 2
    } else {
        level as i32 + 1
    }) as UINT8;
}

unsafe extern "C" fn get_embedding_direction(level: UINT8) -> UINT8 {
    return if (level & 1) != 0 { (R as u8) } else { (L as u8) };
}

unsafe extern "C" fn bidi_resolve_explicit(
    chars: *mut bidi_char,
    count: ::core::ffi::c_uint,
    baselevel: UINT8,
) {
    /* X1 */
    let mut overflow_isolate_count: ::core::ffi::c_int = 0;
    let mut overflow_embedding_count: ::core::ffi::c_int = 0;
    let mut valid_isolate_count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_uint;

    let mut stack: [StackItem; (MAX_DEPTH + 2) as usize] = [StackItem {
        level: 0,
        override_: 0,
        isolate: 0,
    }; (MAX_DEPTH + 2) as usize];
    let mut stack_top: ::core::ffi::c_int = MAX_DEPTH + 1;
    // bidi.c:187-195: these macros name THIS function's locals, so they are defined here (a
    // prelude macro_rules! cannot see them).
    macro_rules! push_stack {
        ($l:expr, $o:expr, $i:expr $(,)?) => {{
            stack_top -= 1;
            stack[stack_top as usize].level = ($l) as UINT8;
            stack[stack_top as usize].override_ = ($o) as UINT8;
            stack[stack_top as usize].isolate = ($i) as BOOL;
        }};
    }
    macro_rules! pop_stack {
        () => {{
            stack_top += 1;
        }};
    }
    macro_rules! valid_level {
        ($x:expr $(,)?) => {
            (($x) as ::core::ffi::c_int <= MAX_DEPTH
                && overflow_isolate_count == 0
                && overflow_embedding_count == 0)
        };
    }

    stack[stack_top as usize].level = baselevel;
    stack[stack_top as usize].override_ = (NI) as u8;
    stack[stack_top as usize].isolate = (FALSE as i32);

    i = 0;
    while i < count {
        let c: *mut bidi_char = chars.offset(i as isize);
        let mut least_odd: UINT8 = 0;
        let mut least_even: UINT8 = 0;

        'sw: {
            match ((*c).bidi_class) as i32 {
                /* X2 */
                RLE => {
                    least_odd = get_greater_odd_level(stack[stack_top as usize].level);
                    (*c).resolved = if valid_level!(least_odd) != false {
                        least_odd
                    } else {
                        stack[stack_top as usize].level
                    };
                    if valid_level!(least_odd) != false {
                        push_stack!(least_odd, NI, FALSE);
                    } else if overflow_isolate_count == 0 {
                        overflow_embedding_count += 1;
                    }
                    break 'sw;
                }

                /* X3 */
                LRE => {
                    least_even = get_greater_even_level(stack[stack_top as usize].level);
                    (*c).resolved = if valid_level!(least_even) != false {
                        least_even
                    } else {
                        stack[stack_top as usize].level
                    };
                    if valid_level!(least_even) != false {
                        push_stack!(least_even, NI, FALSE);
                    } else if overflow_isolate_count == 0 {
                        overflow_embedding_count += 1;
                    }
                    break 'sw;
                }

                /* X4 */
                RLO => {
                    least_odd = get_greater_odd_level(stack[stack_top as usize].level);
                    (*c).resolved = stack[stack_top as usize].level;
                    if valid_level!(least_odd) != false {
                        push_stack!(least_odd, R, FALSE);
                    } else if overflow_isolate_count == 0 {
                        overflow_embedding_count += 1;
                    }
                    break 'sw;
                }

                /* X5 */
                LRO => {
                    least_even = get_greater_even_level(stack[stack_top as usize].level);
                    (*c).resolved = stack[stack_top as usize].level;
                    if valid_level!(least_even) != false {
                        push_stack!(least_even, L, FALSE);
                    } else if overflow_isolate_count == 0 {
                        overflow_embedding_count += 1;
                    }
                    break 'sw;
                }

                /* X5a */
                RLI => {
                    least_odd = get_greater_odd_level(stack[stack_top as usize].level);
                    (*c).resolved = stack[stack_top as usize].level;
                    if valid_level!(least_odd) != false {
                        valid_isolate_count += 1;
                        push_stack!(least_odd, NI, TRUE);
                    } else {
                        overflow_isolate_count += 1;
                    }
                    break 'sw;
                }

                /* X5b */
                LRI => {
                    least_even = get_greater_even_level(stack[stack_top as usize].level);
                    (*c).resolved = stack[stack_top as usize].level;
                    if valid_level!(least_even) != false {
                        valid_isolate_count += 1;
                        push_stack!(least_even, NI, TRUE);
                    } else {
                        overflow_isolate_count += 1;
                    }
                    break 'sw;
                }

                /* X5c */
                FSI => {
                    let mut new_level: UINT8 = 0;
                    let mut skipping: ::core::ffi::c_int = 0;
                    let mut j: ::core::ffi::c_int;

                    (*c).resolved = stack[stack_top as usize].level;
                    j = i.wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
                    'scan: while (j as ::core::ffi::c_uint) < count {
                        'body: {
                            let p: *const bidi_char = chars.offset(j as isize);

                            if (*p).bidi_class == (LRI as u8)
                                || (*p).bidi_class == (RLI as u8)
                                || (*p).bidi_class == (FSI as u8)
                            {
                                skipping += 1;
                                break 'body;
                            } else if (*p).bidi_class == (PDI as u8) {
                                if skipping != 0 {
                                    skipping -= 1;
                                } else {
                                    break 'scan;
                                }
                                break 'body;
                            }

                            if skipping != 0 {
                                break 'body;
                            }

                            if (*p).bidi_class == (L as u8) {
                                new_level = 0;
                                break 'scan;
                            } else if (*p).bidi_class == (R as u8) || (*p).bidi_class == (AL as u8) {
                                new_level = 1;
                                break 'scan;
                            }
                        }
                        j += 1;
                    }
                    if odd!(new_level) != 0 {
                        least_odd = get_greater_odd_level(stack[stack_top as usize].level);
                        if valid_level!(least_odd) != false {
                            valid_isolate_count += 1;
                            push_stack!(least_odd, NI, TRUE);
                        } else {
                            overflow_isolate_count += 1;
                        }
                    } else {
                        least_even = get_greater_even_level(stack[stack_top as usize].level);
                        if valid_level!(least_even) != false {
                            valid_isolate_count += 1;
                            push_stack!(least_even, NI, TRUE);
                        } else {
                            overflow_isolate_count += 1;
                        }
                    }
                    break 'sw;
                }

                /* X6 */
                ON
                | L
                | R
                | AN
                | EN
                | AL
                | NSM
                | CS
                | ES
                | ET
                | S
                | WS => {
                    (*c).resolved = stack[stack_top as usize].level;
                    if (stack[stack_top as usize].override_) as i32 != NI {
                        (*c).resolved = stack[stack_top as usize].override_;
                    }
                    break 'sw;
                }

                /* X6a */
                PDI => {
                    if overflow_isolate_count != 0 {
                        overflow_isolate_count -= 1;
                    } else if valid_isolate_count == 0 {
                        /* do nothing */
                    } else {
                        overflow_embedding_count = 0;
                        while stack[stack_top as usize].isolate == 0 {
                            pop_stack!();
                        }
                        pop_stack!();
                        valid_isolate_count -= 1;
                    }
                    (*c).resolved = stack[stack_top as usize].level;
                    break 'sw;
                }

                /* X7 */
                PDF => {
                    (*c).resolved = stack[stack_top as usize].level;
                    if overflow_isolate_count != 0 {
                        /* do nothing */
                    } else if overflow_embedding_count != 0 {
                        overflow_embedding_count -= 1;
                    } else if stack[stack_top as usize].isolate == 0
                        && stack_top < (MAX_DEPTH + 1)
                    {
                        pop_stack!();
                    }
                    break 'sw;
                }

                /* X8 */
                _ => {
                    (*c).resolved = baselevel;
                    break 'sw;
                }
            }
        }

        (*c).explicit = (*c).resolved;
        i = i.wrapping_add(1);
    }

    /* X9: Based on 5.2 Retaining Explicit Formatting Characters */
    i = 0;
    while i < count {
        match ((*chars.offset(i as isize)).bidi_class) as i32 {
            RLE
            | LRE
            | RLO
            | LRO
            | PDF => {
                (*chars.offset(i as isize)).bidi_class = (BN as u8);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn get_prev_valid_char_index(
    chars: *const bidi_char,
    mut index: ::core::ffi::c_int,
    back_fence: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if index == -1 || index == back_fence {
        return index;
    }
    index -= 1;
    while index > back_fence
        && (*chars.offset(index as isize)).bidi_class as ::core::ffi::c_int
            == BN as ::core::ffi::c_int
    {
        index -= 1;
    }
    return index;
}

unsafe extern "C" fn get_next_valid_char_index(chars: *const bidi_char, index: ::core::ffi::c_int, front_fence: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut index = index;
    if index == front_fence {
        return index;
    }
    index += 1;
    while index < front_fence && (*chars.offset(index as isize)).bidi_class as ::core::ffi::c_int == BN {
        index += 1;
    }
    return index;
}

unsafe extern "C" fn get_next_valid_char_from_run(
    mut run: *mut IsolatedRun,
    mut index: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if index >= (*run).length - 1 {
        return -1;
    }
    index += 1;
    while index < (*run).length
        && *(*(&raw mut (*run).item as *mut RunChar).offset(index as isize)).class
            as ::core::ffi::c_int
            == BN
    {
        index += 1;
    }
    if index == (*run).length {
        return -1;
    }
    return index;
}

unsafe extern "C" fn get_prev_valid_char_from_run(
    run: *mut IsolatedRun,
    mut index: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if index <= 0 {
        return -1;
    }
    index -= 1;
    while index > -1
        && *(*(core::ptr::addr_of_mut!((*run).item) as *mut RunChar).offset(index as isize)).class
            as ::core::ffi::c_int
            == BN as ::core::ffi::c_int
    {
        index -= 1;
    }
    return index;
}

unsafe extern "C" fn iso_dump_types(header: *const ::core::ffi::c_char, run: *mut IsolatedRun) {
    let mut i: ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0;
    TRACE!("%s:", header);
    TRACE!("[ ");
    i = 0;
    while i < (*run).length && len < 200 {
        TRACE!(
            " %s",
            (&raw const debug_type as *const [::core::ffi::c_char; 4]).offset(
                *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class as isize,
            ) as *const ::core::ffi::c_char
        );
        len += (strlen(
            (&raw const debug_type as *const [::core::ffi::c_char; 4]).offset(
                *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class as isize,
            ) as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int)
            + 1;
        i += 1;
    }
    if i != (*run).length {
        TRACE!("...");
    }
    TRACE!(" ]\n");
}

unsafe extern "C" fn bidi_is_isolate(class: UINT8) -> BOOL {
    return (class as ::core::ffi::c_int == LRI as ::core::ffi::c_int
        || class as ::core::ffi::c_int == RLI as ::core::ffi::c_int
        || class as ::core::ffi::c_int == FSI as ::core::ffi::c_int
        || class as ::core::ffi::c_int == PDI as ::core::ffi::c_int)
        as BOOL;
}

unsafe extern "C" fn bidi_resolve_weak(iso_run: *mut IsolatedRun) {
    let mut i: ::core::ffi::c_int = 0;

    /* W1 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == NSM as UINT8
        {
            let mut j: ::core::ffi::c_int = get_prev_valid_char_from_run(iso_run, i);
            if j == -(1 as ::core::ffi::c_int) {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    (*iso_run).sos;
            } else if bidi_is_isolate(
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class,
            ) != 0
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    ON as UINT8;
            } else {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class;
            }
        }
        i += 1;
    }

    /* W2 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == EN as UINT8
        {
            let mut j: ::core::ffi::c_int = get_prev_valid_char_from_run(iso_run, i);
            while j > -(1 as ::core::ffi::c_int) {
                if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                    == R as UINT8
                    || *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == L as UINT8
                    || *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == AL as UINT8
                {
                    if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == AL as UINT8
                    {
                        *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                            AN as UINT8;
                    }
                    break;
                }
                j = get_prev_valid_char_from_run(iso_run, j);
            }
        }
        i += 1;
    }

    /* W3 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == AL as UINT8
        {
            *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                R as UINT8;
        }
        i += 1;
    }

    /* W4 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == ES as UINT8
        {
            let b: ::core::ffi::c_int = get_prev_valid_char_from_run(iso_run, i);
            let f: ::core::ffi::c_int = get_next_valid_char_from_run(iso_run, i);

            if b > -(1 as ::core::ffi::c_int)
                && f > -(1 as ::core::ffi::c_int)
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(b as isize)).class
                    == EN as UINT8
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(f as isize)).class
                    == EN as UINT8
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    EN as UINT8;
            }
        } else if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == CS as UINT8
        {
            let b: ::core::ffi::c_int = get_prev_valid_char_from_run(iso_run, i);
            let f: ::core::ffi::c_int = get_next_valid_char_from_run(iso_run, i);

            if b > -(1 as ::core::ffi::c_int)
                && f > -(1 as ::core::ffi::c_int)
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(b as isize)).class
                    == EN as UINT8
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(f as isize)).class
                    == EN as UINT8
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    EN as UINT8;
            } else if b > -(1 as ::core::ffi::c_int)
                && f > -(1 as ::core::ffi::c_int)
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(b as isize)).class
                    == AN as UINT8
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(f as isize)).class
                    == AN as UINT8
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    AN as UINT8;
            }
        }
        i += 1;
    }

    /* W5 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == ET as UINT8
        {
            let mut j: ::core::ffi::c_int = 0;
            j = i - (1 as ::core::ffi::c_int);
            while j > -(1 as ::core::ffi::c_int) {
                if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                    == BN as UINT8
                {
                    j -= 1;
                    continue;
                }
                if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                    == ET as UINT8
                {
                    j -= 1;
                    continue;
                } else if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                    == EN as UINT8
                {
                    *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                        EN as UINT8;
                } else {
                    break;
                }
                j -= 1;
            }
            if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
                == ET as UINT8
            {
                j = i + (1 as ::core::ffi::c_int);
                while j < (*iso_run).length {
                    if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == BN as UINT8
                    {
                        j += 1;
                        continue;
                    }
                    if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == ET as UINT8
                    {
                        j += 1;
                        continue;
                    } else if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize))
                        .class
                        == EN as UINT8
                    {
                        *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                            EN as UINT8;
                    } else {
                        break;
                    }
                    j += 1;
                }
            }
        }
        i += 1;
    }

    /* W6 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == ET as UINT8
            || *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
                == ES as UINT8
            || *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
                == CS as UINT8
            || *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
                == ON as UINT8
        {
            let b: ::core::ffi::c_int = i - (1 as ::core::ffi::c_int);
            let f: ::core::ffi::c_int = i + (1 as ::core::ffi::c_int);
            if b > -(1 as ::core::ffi::c_int)
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(b as isize)).class
                    == BN as UINT8
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(b as isize)).class =
                    ON as UINT8;
            }
            if f < (*iso_run).length
                && *(*(&raw mut (*iso_run).item as *mut RunChar).offset(f as isize)).class
                    == BN as UINT8
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(f as isize)).class =
                    ON as UINT8;
            }

            *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                ON as UINT8;
        }
        i += 1;
    }

    /* W7 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class
            == EN as UINT8
        {
            let mut j: ::core::ffi::c_int = 0;
            j = get_prev_valid_char_from_run(iso_run, i);
            while j > -(1 as ::core::ffi::c_int) {
                if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                    == R as UINT8
                    || *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == L as UINT8
                {
                    if *(*(&raw mut (*iso_run).item as *mut RunChar).offset(j as isize)).class
                        == L as UINT8
                    {
                        *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                            L as UINT8;
                    }
                    break;
                }
                j = get_prev_valid_char_from_run(iso_run, j);
            }
            if (*iso_run).sos == L as UINT8
                && j == -(1 as ::core::ffi::c_int)
            {
                *(*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).class =
                    L as UINT8;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn bracketpair_compr(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    return (*(a as *mut BracketPair)).start - (*(b as *mut BracketPair)).start;
}

unsafe extern "C" fn bidi_compute_bracket_pairs(mut iso_run: *mut IsolatedRun) -> *mut BracketPair {
    let mut open_stack: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut stack_index: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stack_top: ::core::ffi::c_int = (*iso_run).length;
    let mut out: *mut BracketPair = ::core::ptr::null_mut::<BracketPair>();
    let mut pair_count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int;

    open_stack = malloc(
        (::core::mem::size_of::<WCHAR>() as usize).wrapping_mul((*iso_run).length as usize),
    ) as *mut WCHAR;
    stack_index = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*iso_run).length as usize),
    ) as *mut ::core::ffi::c_int;
    out = malloc(
        (::core::mem::size_of::<BracketPair>() as usize).wrapping_mul((*iso_run).length as usize),
    ) as *mut BracketPair;

    if open_stack.is_null() || stack_index.is_null() || out.is_null() {
        free(open_stack as *mut ::core::ffi::c_void);
        free(stack_index as *mut ::core::ffi::c_void);
        free(out as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<BracketPair>();
    }

    (*out.offset(0 as isize)).start = -1;

    i = 0;
    while i < (*iso_run).length {
        let mut ubv: ::core::ffi::c_ushort = get_table_entry_16(
            &raw const bidi_bracket_table as *const ::core::ffi::c_ushort,
            (*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).ch,
        );
        if ubv != 0 {
            if (ubv as ::core::ffi::c_int >> 8) == 0 {
                stack_top -= 1;
                *open_stack.offset(stack_top as isize) =
                    ((*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).ch
                        as ::core::ffi::c_int
                        + ((ubv as ::core::ffi::c_int & 0xff) as ::core::ffi::c_schar
                            as ::core::ffi::c_int)) as WCHAR;
                if *open_stack.offset(stack_top as isize) as ::core::ffi::c_int
                    == 0x232A
                {
                    *open_stack.offset(stack_top as isize) = 0x3009 as WCHAR;
                }
                *stack_index.offset(stack_top as isize) = i;
            } else if (ubv as ::core::ffi::c_int >> 8) == 1 {
                let mut j: ::core::ffi::c_int = 0;
                if !(stack_top == (*iso_run).length) {
                    j = stack_top;
                    while j < (*iso_run).length {
                        let mut c: WCHAR =
                            (*(&raw mut (*iso_run).item as *mut RunChar).offset(i as isize)).ch;
                        if c as ::core::ffi::c_int == 0x232A {
                            c = 0x3009 as WCHAR;
                        }
                        if c as ::core::ffi::c_int
                            == *open_stack.offset(j as isize) as ::core::ffi::c_int
                        {
                            (*out.offset(pair_count as isize)).start =
                                *stack_index.offset(j as isize);
                            (*out.offset(pair_count as isize)).end = i;
                            pair_count += 1;
                            (*out.offset(pair_count as isize)).start = -1;
                            stack_top = j + 1;
                            break;
                        } else {
                            j += 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }

    if pair_count == 0 {
        free(out as *mut ::core::ffi::c_void);
        out = ::core::ptr::null_mut::<BracketPair>();
    } else if pair_count > 1 {
        qsort(
            out as *mut ::core::ffi::c_void,
            pair_count as usize,
            ::core::mem::size_of::<BracketPair>() as usize,
            Some(
                bracketpair_compr
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
    }

    free(open_stack as *mut ::core::ffi::c_void);
    free(stack_index as *mut ::core::ffi::c_void);
    return out;
}

unsafe extern "C" fn get_rule_N0_class(mut class: UINT8) -> UINT8 {
    return if class == (AN as UINT8) || class == (EN as UINT8) {
        (R as u8)
    } else {
        class
    };
}

unsafe extern "C" fn bidi_resolve_neutrals(mut run: *mut IsolatedRun) {
    let mut pairs: *mut BracketPair = ::core::ptr::null_mut::<BracketPair>();
    let mut i: ::core::ffi::c_int = 0;

    /* Translate isolates into NI */
    i = 0;
    while i < (*run).length {
        let c: ::core::ffi::c_int =
            *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class
                as ::core::ffi::c_int;
        if c == B as ::core::ffi::c_int
            || c == S as ::core::ffi::c_int
            || c == WS
            || c == FSI
            || c == LRI
            || c == RLI
            || c == PDI
        {
            *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class =
                NI as UINT8;
        }

        /* "Only NI, L, R, AN, EN and BN are allowed" */
        ASSERT!(
            *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class
                as ::core::ffi::c_int
                <= EN
                || *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class
                    as ::core::ffi::c_int
                    == BN
        );
        i += 1;
    }

    /* N0: Skipping bracketed pairs for now */
    pairs = bidi_compute_bracket_pairs(run);
    if !pairs.is_null() {
        let mut p: *mut BracketPair = pairs;
        let mut i: ::core::ffi::c_int = 0;
        while (*p).start >= 0 {
            let mut e: UINT8 = get_embedding_direction((*run).e);
            let mut o: UINT8 = get_embedding_direction(
                ((*run).e as ::core::ffi::c_int + 1) as UINT8,
            );
            let mut flag_o: BOOL = (FALSE) as BOOL;
            let mut j: ::core::ffi::c_int = 0;

            /* N0.b */
            j = (*p).start + 1;
            while j < (*p).end {
                if get_rule_N0_class(
                    *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class,
                ) as ::core::ffi::c_int
                    == e as ::core::ffi::c_int
                {
                    *(*(&raw mut (*run).item as *mut RunChar).offset((*p).start as isize)).class =
                        e;
                    *(*(&raw mut (*run).item as *mut RunChar).offset((*p).end as isize)).class = e;
                    break;
                } else if get_rule_N0_class(
                    *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class,
                ) as ::core::ffi::c_int
                    == o as ::core::ffi::c_int
                {
                    flag_o = (TRUE) as BOOL;
                }
                j += 1;
            }

            /* N0.c */
            if j == (*p).end && flag_o != 0 {
                j = (*p).start;
                while j >= 0 {
                    if get_rule_N0_class(
                        *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class,
                    ) as ::core::ffi::c_int
                        == o as ::core::ffi::c_int
                    {
                        *(*(&raw mut (*run).item as *mut RunChar).offset((*p).start as isize))
                            .class = o;
                        *(*(&raw mut (*run).item as *mut RunChar).offset((*p).end as isize))
                            .class = o;
                        break;
                    } else if get_rule_N0_class(
                        *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class,
                    ) as ::core::ffi::c_int
                        == e as ::core::ffi::c_int
                    {
                        *(*(&raw mut (*run).item as *mut RunChar).offset((*p).start as isize))
                            .class = e;
                        *(*(&raw mut (*run).item as *mut RunChar).offset((*p).end as isize))
                            .class = e;
                        break;
                    } else {
                        j -= 1;
                    }
                }
                if j < 0 {
                    *(*(&raw mut (*run).item as *mut RunChar).offset((*p).start as isize)).class =
                        (*run).sos;
                    *(*(&raw mut (*run).item as *mut RunChar).offset((*p).end as isize)).class =
                        (*run).sos;
                }
            }

            i += 1;
            p = pairs.offset(i as isize) as *mut BracketPair;
        }
        free(pairs as *mut ::core::ffi::c_void);
    }

    /* N1 */
    i = 0;
    while i < (*run).length {
        let mut l: UINT8 = 0;
        let mut r: UINT8 = 0;

        'n1: {
            if *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class
                as ::core::ffi::c_int
                == NI
            {
                let mut b: ::core::ffi::c_int = get_prev_valid_char_from_run(run, i);
                let mut j: ::core::ffi::c_int = 0;

                if b == -(1) {
                    l = (*run).sos;
                    b = 0;
                } else {
                    if *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class
                        as ::core::ffi::c_int
                        == R as ::core::ffi::c_int
                        || *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class
                            as ::core::ffi::c_int
                            == AN
                        || *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class
                            as ::core::ffi::c_int
                            == EN
                    {
                        l = R as UINT8;
                    } else if *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class
                        as ::core::ffi::c_int
                        == L as ::core::ffi::c_int
                    {
                        l = L as UINT8;
                    } else {
                        /* No string type */
                        break 'n1;
                    }
                }
                j = get_next_valid_char_from_run(run, i);
                while j > -(1)
                    && *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class
                        as ::core::ffi::c_int
                        == NI
                {
                    j = get_next_valid_char_from_run(run, j);
                }
                if j == -(1) {
                    r = (*run).eos;
                    j = (*run).length;
                } else if *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class
                    as ::core::ffi::c_int
                    == R as ::core::ffi::c_int
                    || *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class
                        as ::core::ffi::c_int
                        == AN
                    || *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class
                        as ::core::ffi::c_int
                        == EN
                {
                    r = R as UINT8;
                } else if *(*(&raw mut (*run).item as *mut RunChar).offset(j as isize)).class
                    as ::core::ffi::c_int
                    == L as ::core::ffi::c_int
                {
                    r = L as UINT8;
                } else {
                    /* No string type */
                    break 'n1;
                }

                if r as ::core::ffi::c_int == l as ::core::ffi::c_int {
                    b = i;
                    while b < j && b < (*run).length {
                        *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class = r;
                        b += 1;
                    }
                }
            }
        }
        i += 1;
    }

    /* N2 */
    i = 0;
    while i < (*run).length {
        if *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class as ::core::ffi::c_int
            == NI
        {
            let mut b: ::core::ffi::c_int = i - 1;
            let mut f: ::core::ffi::c_int = i + 1;

            *(*(&raw mut (*run).item as *mut RunChar).offset(i as isize)).class =
                get_embedding_direction((*run).e);
            if b > -(1)
                && *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class
                    as ::core::ffi::c_int
                    == BN
            {
                *(*(&raw mut (*run).item as *mut RunChar).offset(b as isize)).class =
                    get_embedding_direction((*run).e);
            }
            if f < (*run).length
                && *(*(&raw mut (*run).item as *mut RunChar).offset(f as isize)).class
                    as ::core::ffi::c_int
                    == BN
            {
                *(*(&raw mut (*run).item as *mut RunChar).offset(f as isize)).class =
                    get_embedding_direction((*run).e);
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn bidi_resolve_implicit(chars: *mut bidi_char, count: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    /* I1/2 */
    while i < count {
        let c: *mut bidi_char = chars.add(i as usize);

        if (*c).bidi_class as ::core::ffi::c_int != BN as ::core::ffi::c_int {
            ASSERT!((*c).bidi_class as ::core::ffi::c_int != ON as ::core::ffi::c_int); /* "No Neutrals allowed to survive here." */
            ASSERT!((*c).bidi_class as ::core::ffi::c_int <= EN as ::core::ffi::c_int); /* "Out of range." */

            if odd!((*c).resolved as ::core::ffi::c_int) != 0
                && ((*c).bidi_class as ::core::ffi::c_int == L as ::core::ffi::c_int
                    || (*c).bidi_class as ::core::ffi::c_int == EN as ::core::ffi::c_int
                    || (*c).bidi_class as ::core::ffi::c_int == AN as ::core::ffi::c_int)
            {
                (*c).resolved = (*c).resolved.wrapping_add(1);
            } else if odd!((*c).resolved as ::core::ffi::c_int) == 0
                && (*c).bidi_class as ::core::ffi::c_int == R as ::core::ffi::c_int
            {
                (*c).resolved = (*c).resolved.wrapping_add(1);
            } else if odd!((*c).resolved as ::core::ffi::c_int) == 0
                && ((*c).bidi_class as ::core::ffi::c_int == EN as ::core::ffi::c_int
                    || (*c).bidi_class as ::core::ffi::c_int == AN as ::core::ffi::c_int)
            {
                (*c).resolved = ((*c).resolved as ::core::ffi::c_int
                    + 2 as ::core::ffi::c_int) as UINT8;
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn is_rule_L1_reset_class(mut class: UINT8) -> BOOL {
    match class as ::core::ffi::c_int {
        WS
        | FSI
        | LRI
        | RLI
        | PDI
        | LRE
        | RLE
        | LRO
        | RLO
        | PDF
        | BN => return (TRUE as i32),
        _ => return (FALSE as i32),
    }
}

unsafe extern "C" fn bidi_resolve_resolved(
    mut chars: *mut bidi_char,
    mut count: ::core::ffi::c_uint,
    mut baselevel: UINT8,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut sos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut eos: ::core::ffi::c_int =
        count.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;

    /* L1 */
    i = sos;
    while i <= eos {
        match (*chars.offset(i as isize)).nominal_bidi_class as ::core::ffi::c_int {
            13 | 11 => {
                let mut j: ::core::ffi::c_int = i - 1 as ::core::ffi::c_int;
                while i > sos
                    && j >= sos
                    && is_rule_L1_reset_class((*chars.offset(j as isize)).nominal_bidi_class) != 0
                {
                    let fresh15 = j;
                    j = j - 1;
                    (*chars.offset(fresh15 as isize)).resolved = baselevel;
                }
                (*chars.offset(i as isize)).resolved = baselevel;
            }
            LRE | RLE | LRO
            | RLO | PDF | BN => {
                (*chars.offset(i as isize)).resolved = (if i != 0 {
                    (*chars.offset(
                        (i - 1 as ::core::ffi::c_int) as isize,
                    ))
                    .resolved as ::core::ffi::c_int
                } else {
                    baselevel as ::core::ffi::c_int
                }) as UINT8;
            }
            _ => {}
        }

        if i == eos
            && is_rule_L1_reset_class((*chars.offset(i as isize)).nominal_bidi_class) != 0
        {
            let mut j_0: ::core::ffi::c_int = i;
            while j_0 >= sos
                && is_rule_L1_reset_class((*chars.offset(j_0 as isize)).nominal_bidi_class) != 0
            {
                let fresh16 = j_0;
                j_0 = j_0 - 1;
                (*chars.offset(fresh16 as isize)).resolved = baselevel;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn bidi_compute_isolating_runs_set(
    chars: *mut bidi_char,
    count: u32,
    baselevel: UINT8,
    set: *mut list,
) -> HRESULT {
    let mut run_start: i32;
    let mut run_end: i32;
    let mut i: i32;
    let mut run_count: i32 = 0;
    let mut hr: HRESULT = S_OK;
    let mut runs: *mut Run;

    runs = calloc(count as usize, core::mem::size_of::<Run>()) as *mut Run;
    if runs.is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(set);

    /* Build Runs */
    run_start = 0;
    while (run_start as u32) < count {
        run_end = get_next_valid_char_index(chars, run_start, count as i32);
        while (run_end as u32) < count
            && (*chars.offset(run_end as isize)).resolved
                == (*chars.offset(run_start as isize)).resolved
        {
            run_end = get_next_valid_char_index(chars, run_end, count as i32);
        }
        run_end -= 1;
        (*runs.offset(run_count as isize)).start = run_start;
        (*runs.offset(run_count as isize)).end = run_end;
        (*runs.offset(run_count as isize)).e = (*chars.offset(run_start as isize)).resolved;
        run_start = get_next_valid_char_index(chars, run_end, count as i32);
        run_count += 1;
    }

    /* Build Isolating Runs */
    i = 0;
    while i < run_count {
        let mut k: i32 = i;
        if (*runs.offset(k as isize)).start >= 0 {
            let mut current_isolated: *mut IsolatedRun;
            let mut type_fence: i32;
            let mut real_end: i32;
            let mut j: i32;

            current_isolated = malloc(
                core::mem::size_of::<IsolatedRun>()
                    + core::mem::size_of::<RunChar>() * count as usize,
            ) as *mut IsolatedRun;
            if current_isolated.is_null() {
                hr = E_OUTOFMEMORY;
                break;
            }

            run_start = (*runs.offset(k as isize)).start;
            (*current_isolated).e = (*runs.offset(k as isize)).e;
            (*current_isolated).length = (*runs.offset(k as isize)).end
                - (*runs.offset(k as isize)).start
                + 1;

            j = 0;
            while j < (*current_isolated).length {
                (*(&raw mut (*current_isolated).item as *mut RunChar).offset(j as isize)).class =
                    &raw mut (*chars.offset(((*runs.offset(k as isize)).start + j) as isize))
                        .bidi_class;
                (*(&raw mut (*current_isolated).item as *mut RunChar).offset(j as isize)).ch =
                    (*chars.offset(((*runs.offset(k as isize)).start + j) as isize)).ch as WCHAR;
                j += 1;
            }

            run_end = (*runs.offset(k as isize)).end;

            WINE_TRACE!("{ [%i -- %i]", run_start, run_end);

            if (*chars.offset(run_end as isize)).bidi_class == (BN as u8) {
                run_end = get_prev_valid_char_index(
                    chars,
                    run_end,
                    (*runs.offset(k as isize)).start,
                );
            }

            while (run_end as u32) < count
                && ((*chars.offset(run_end as isize)).bidi_class == (RLI as u8)
                    || (*chars.offset(run_end as isize)).bidi_class == (LRI as u8)
                    || (*chars.offset(run_end as isize)).bidi_class == (FSI as u8))
            {
                j = k + 1;
                loop {
                    while j < run_count
                        && (*chars.offset((*runs.offset(j as isize)).start as isize)).bidi_class
                            != (PDI as u8)
                    {
                        j += 1;
                    }
                    if !(j < run_count
                        && (*runs.offset(i as isize)).e != (*runs.offset(j as isize)).e)
                    {
                        break;
                    }
                    j += 1;
                }

                if j != run_count {
                    let mut l: i32 = (*current_isolated).length;
                    let mut m: i32;

                    (*current_isolated).length += (*runs.offset(j as isize)).end
                        - (*runs.offset(j as isize)).start
                        + 1;
                    m = 0;
                    while l < (*current_isolated).length {
                        (*(&raw mut (*current_isolated).item as *mut RunChar)
                            .offset(l as isize))
                        .class = &raw mut (*chars
                            .offset(((*runs.offset(j as isize)).start + m) as isize))
                        .bidi_class;
                        (*(&raw mut (*current_isolated).item as *mut RunChar)
                            .offset(l as isize))
                        .ch = (*chars.offset(((*runs.offset(j as isize)).start + m) as isize))
                            .ch as WCHAR;
                        l += 1;
                        m += 1;
                    }

                    WINE_TRACE!("[%i -- %i]", (*runs.offset(j as isize)).start, (*runs.offset(j as isize)).end);

                    run_end = (*runs.offset(j as isize)).end;
                    if (*chars.offset(run_end as isize)).bidi_class == (BN as u8) {
                        run_end = get_prev_valid_char_index(
                            chars,
                            run_end,
                            (*runs.offset(i as isize)).start,
                        );
                    }
                    (*runs.offset(j as isize)).start = -1;
                    k = j;
                } else {
                    run_end = count as i32;
                    break;
                }
            }

            type_fence = get_prev_valid_char_index(chars, run_start, -1);

            if type_fence == -1 {
                (*current_isolated).sos = max!(
                    baselevel,
                    (*chars.offset(run_start as isize)).resolved,
                );
            } else {
                (*current_isolated).sos = max!(
                    (*chars.offset(type_fence as isize)).resolved,
                    (*chars.offset(run_start as isize)).resolved,
                );
            }

            (*current_isolated).sos = get_embedding_direction((*current_isolated).sos);

            if run_end as u32 == count {
                (*current_isolated).eos = (*current_isolated).sos;
            } else {
                /* eos could be an BN */
                if (*chars.offset(run_end as isize)).resolved == (BN as u8) {
                    real_end = get_prev_valid_char_index(
                        chars,
                        run_end,
                        run_start - 1,
                    );
                    if real_end < run_start {
                        real_end = run_start;
                    }
                } else {
                    real_end = run_end;
                }

                type_fence = get_next_valid_char_index(chars, run_end, count as i32);
                if type_fence as u32 == count {
                    (*current_isolated).eos = max!(
                        baselevel,
                        (*chars.offset(real_end as isize)).resolved,
                    );
                } else {
                    (*current_isolated).eos = max!(
                        (*chars.offset(type_fence as isize)).resolved,
                        (*chars.offset(real_end as isize)).resolved,
                    );
                }

                (*current_isolated).eos = get_embedding_direction((*current_isolated).eos);
            }

            list_add_tail(set, &raw mut (*current_isolated).entry);

            if (*__wine_dbch___default).flags as i32
                & (1 as i32) << __WINE_DBCL_TRACE as i32
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    (__dbcl_1) as u32,
                    __dbch_1,
                    b"dll/directx/wine/dwrite/bidi.c\0"
                        as *const u8 as *const i8,
                    b"bidi_compute_isolating_runs_set\0" as *const u8 as *const i8,
                    1061 as i32,
                    b" } level %i {%s <--> %s}\n\0" as *const u8 as *const i8,
                    (*current_isolated).e as i32,
                    &raw const *(&raw const debug_type as *const [i8; 4])
                        .offset((*current_isolated).sos as isize)
                        as *const i8,
                    &raw const *(&raw const debug_type as *const [i8; 4])
                        .offset((*current_isolated).eos as isize)
                        as *const i8,
                );
            }
        }
        i += 1;
    }

    free(runs as *mut core::ffi::c_void);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn bidi_computelevels(
    chars: *mut bidi_char,
    count: ::core::ffi::c_uint,
    baselevel: UINT8,
) -> HRESULT {
    let mut iso_run: *mut IsolatedRun = core::ptr::null_mut();
    let mut next: *mut IsolatedRun = core::ptr::null_mut();
    let mut IsolatingRuns: list = list {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
    };
    let mut hr: HRESULT = 0;

    if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
        bidi_dump_types(
            b"start \0".as_ptr() as *const i8,
            chars,
            0 as UINT32,
            count as UINT32,
        );
    }

    bidi_resolve_explicit(chars, count, baselevel);

    if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
        bidi_dump_types(
            b"after explicit\0".as_ptr() as *const i8,
            chars,
            0 as UINT32,
            count as UINT32,
        );
    }

    /* X10/BD13: Compute Isolating runs */
    hr = bidi_compute_isolating_runs_set(chars, count, baselevel, core::ptr::addr_of_mut!(IsolatingRuns));
    if hr < (0 as HRESULT) {
        WARN!("Failed to compute isolating runs set, hr %#lx.\n", hr);
        return hr;
    }

    iso_run = (IsolatingRuns.next as *mut u8)
        .sub(core::mem::offset_of!(IsolatedRun, entry)) as *mut IsolatedRun;
    next = ((*iso_run).entry.next as *mut u8)
        .sub(core::mem::offset_of!(IsolatedRun, entry)) as *mut IsolatedRun;
    while core::ptr::addr_of_mut!((*iso_run).entry) != core::ptr::addr_of_mut!(IsolatingRuns) {
        if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
            iso_dump_types(b"run\0".as_ptr() as *const i8, iso_run);
        }

        bidi_resolve_weak(iso_run);
        if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
            iso_dump_types(b"after weak\0".as_ptr() as *const i8, iso_run);
        }

        bidi_resolve_neutrals(iso_run);
        if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
            iso_dump_types(b"after neutrals\0".as_ptr() as *const i8, iso_run);
        }

        list_remove(core::ptr::addr_of_mut!((*iso_run).entry));
        free(iso_run as *mut core::ffi::c_void);
        iso_run = next;
        next = ((*iso_run).entry.next as *mut u8)
            .sub(core::mem::offset_of!(IsolatedRun, entry)) as *mut IsolatedRun;
    }

    if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
        bidi_dump_types(
            b"before implicit\0".as_ptr() as *const i8,
            chars,
            0 as UINT32,
            count as UINT32,
        );
    }
    bidi_resolve_implicit(chars, count);

    bidi_resolve_resolved(chars, count, baselevel);

    return S_OK as HRESULT;
}
