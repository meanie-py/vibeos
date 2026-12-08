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

// extern const unsigned short bidi_bracket_table[]; (defined elsewhere, not emitted here)
// extern const unsigned short bidi_direction_table[]; (defined elsewhere, not emitted here)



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
pub struct tagStackItem {
    pub level: i32,
    pub override_: i32,
    pub isolate: i32,
}
pub type StackItem = tagStackItem;

#[repr(C)]
pub struct tagRun {
    pub start: i32,
    pub end: i32,
    pub e: u16,
}
pub type Run = tagRun;

#[repr(C)]
pub struct tagRunChar {
    pub ch: u16,
    pub pcls: *mut u16,
}
pub type RunChar = tagRunChar;

#[repr(C)]
pub struct tagIsolatedRun {
    pub entry: list,
    pub length: i32,
    pub sos: u16,
    pub eos: u16,
    pub e: u16,
    pub item: [RunChar; 1],
}
pub type IsolatedRun = tagIsolatedRun;

#[repr(C)]
pub struct tagBracketPair {
    pub start: i32,
    pub end: i32,
}
pub type BracketPair = tagBracketPair;

unsafe extern "C" fn dump_types(header: *const i8, types: *mut WORD, start: i32, end: i32) {
    let mut i: i32;
    let mut len: i32 = 0;
    TRACE!("%s:", header);
    i = start;
    while i < end && len < 200 {
        TRACE!(" %s", debug_type[*types.offset(i as isize) as usize].as_ptr());
        len += strlen(debug_type[*types.offset(i as isize) as usize].as_ptr()) as i32
            + 1;
        i += 1;
    }
    if i != end {
        TRACE!("...");
    }
    TRACE!("\n");
}

unsafe extern "C" fn classify(string: *const WCHAR, chartype: *mut WORD, count: DWORD, c: *const SCRIPT_CONTROL) {
    let mut i: u32 = 0 as u32;
    while i < count {
        *chartype.offset(i as isize) = get_table_entry_32(
            &raw const bidi_direction_table as *const ::core::ffi::c_ushort,
            *string.offset(i as isize) as UINT,
        ) as WORD;
        if (*c).fLegacyBidiClass() as ::core::ffi::c_int != 0
            && *chartype.offset(i as isize) as ::core::ffi::c_int == ES as ::core::ffi::c_int
        {
            if *string.offset(i as isize) as ::core::ffi::c_int == '+' as i32
                || *string.offset(i as isize) as ::core::ffi::c_int == '-' as i32
            {
                *chartype.offset(i as isize) = NI as WORD;
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn GreaterEven(i: ::core::ffi::c_int) -> WORD {
    return (if odd!(i) != 0 {
        i + 1
    } else {
        i + 2
    }) as WORD;
}

unsafe extern "C" fn GreaterOdd(i: ::core::ffi::c_int) -> WORD {
    return (if odd!(i) != 0 {
        i + 2
    } else {
        i + 1
    }) as WORD;
}

unsafe extern "C" fn EmbeddingDirection(level: ::core::ffi::c_int) -> WORD {
    return if odd!(level) != 0 { 2 /* R */ } else { 1 /* L */ };
}

unsafe extern "C" fn resolveExplicit(
    mut level: ::core::ffi::c_int,
    mut pclass: *mut WORD,
    mut poutLevel: *mut WORD,
    mut poutOverrides: *mut WORD,
    mut count: ::core::ffi::c_int,
    mut initialOverride: BOOL,
) {
    /* X1 */
    let mut overflow_isolate_count: ::core::ffi::c_int = 0;
    let mut overflow_embedding_count: ::core::ffi::c_int = 0;
    let mut valid_isolate_count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int;

    let mut stack: [StackItem; (MAX_DEPTH + 2) as usize] = [StackItem {
        level: 0,
        override_: 0,
        isolate: 0,
    }; (MAX_DEPTH + 2) as usize];
    let mut stack_top: ::core::ffi::c_int = MAX_DEPTH + 1;
    // bidi.c's push_stack/pop_stack/valid_level name this function's locals, which a
    // crate-level macro_rules! cannot see (hygiene): defined here, they shadow the prelude's.
    macro_rules! push_stack {
        ($l:expr, $o:expr, $i:expr $(,)?) => {{
            stack_top -= 1;
            stack[stack_top as usize].level = ($l) as i32;
            stack[stack_top as usize].override_ = ($o) as i32;
            stack[stack_top as usize].isolate = ($i) as i32;
        }};
    }
    macro_rules! pop_stack {
        ($(,)?) => {{
            stack_top += 1;
        }};
    }
    macro_rules! valid_level {
        ($x:expr $(,)?) => {
            (($x) <= MAX_DEPTH && overflow_isolate_count == 0 && overflow_embedding_count == 0)
        };
    }

    stack[stack_top as usize].level = level;
    stack[stack_top as usize].override_ = NI;
    stack[stack_top as usize].isolate = (FALSE as i32);

    if initialOverride != 0 {
        if odd!(level) != 0 {
            push_stack!(level, R, FALSE);
        } else {
            push_stack!(level, L, FALSE);
        }
    }

    i = 0;
    while i < count {
        *poutOverrides.offset(i as isize) = stack[stack_top as usize].override_ as WORD;

        /* X2 */
        if *pclass.offset(i as isize) as ::core::ffi::c_int == RLE {
            let mut least_odd: ::core::ffi::c_int =
                GreaterOdd(stack[stack_top as usize].level) as ::core::ffi::c_int;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if valid_level!(least_odd) != false {
                push_stack!(least_odd, NI, FALSE);
            } else if overflow_isolate_count == 0 {
                overflow_embedding_count += 1;
            }
        }
        /* X3 */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == LRE {
            let mut least_even: ::core::ffi::c_int =
                GreaterEven(stack[stack_top as usize].level) as ::core::ffi::c_int;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if valid_level!(least_even) != false {
                push_stack!(least_even, NI, FALSE);
            } else if overflow_isolate_count == 0 {
                overflow_embedding_count += 1;
            }
        }
        /* X4 */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == RLO {
            let mut least_odd: ::core::ffi::c_int =
                GreaterOdd(stack[stack_top as usize].level) as ::core::ffi::c_int;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if valid_level!(least_odd) != false {
                push_stack!(least_odd, R, FALSE);
            } else if overflow_isolate_count == 0 {
                overflow_embedding_count += 1;
            }
        }
        /* X5 */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == LRO {
            let mut least_even: ::core::ffi::c_int =
                GreaterEven(stack[stack_top as usize].level) as ::core::ffi::c_int;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if valid_level!(least_even) != false {
                push_stack!(least_even, L, FALSE);
            } else if overflow_isolate_count == 0 {
                overflow_embedding_count += 1;
            }
        }
        /* X5a */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == RLI {
            let mut least_odd: ::core::ffi::c_int =
                GreaterOdd(stack[stack_top as usize].level) as ::core::ffi::c_int;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if valid_level!(least_odd) != false {
                valid_isolate_count += 1;
                push_stack!(least_odd, NI, TRUE);
            } else {
                overflow_isolate_count += 1;
            }
        }
        /* X5b */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == LRI {
            let mut least_even: ::core::ffi::c_int =
                GreaterEven(stack[stack_top as usize].level) as ::core::ffi::c_int;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if valid_level!(least_even) != false {
                valid_isolate_count += 1;
                push_stack!(least_even, NI, TRUE);
            } else {
                overflow_isolate_count += 1;
            }
        }
        /* X5c */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == FSI {
            let mut j: ::core::ffi::c_int;
            let mut new_level: ::core::ffi::c_int = 0;
            let mut skipping: ::core::ffi::c_int = 0;
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            j = i + 1;
            while j < count {
                if *pclass.offset(j as isize) as ::core::ffi::c_int == LRI
                    || *pclass.offset(j as isize) as ::core::ffi::c_int == RLI
                    || *pclass.offset(j as isize) as ::core::ffi::c_int == FSI
                {
                    skipping += 1;
                    j += 1;
                    continue;
                } else if *pclass.offset(j as isize) as ::core::ffi::c_int == PDI
                {
                    if skipping != 0 {
                        skipping -= 1;
                    } else {
                        break;
                    }
                    j += 1;
                    continue;
                }

                if skipping != 0 {
                    j += 1;
                    continue;
                }

                if *pclass.offset(j as isize) as ::core::ffi::c_int == L {
                    new_level = 0;
                    break;
                } else if *pclass.offset(j as isize) as ::core::ffi::c_int == R
                    || *pclass.offset(j as isize) as ::core::ffi::c_int == AL
                {
                    new_level = 1;
                    break;
                }
                j += 1;
            }
            if odd!(new_level) != 0 {
                let mut least_odd: ::core::ffi::c_int =
                    GreaterOdd(stack[stack_top as usize].level) as ::core::ffi::c_int;
                if valid_level!(least_odd) != false {
                    valid_isolate_count += 1;
                    push_stack!(least_odd, NI, TRUE);
                } else {
                    overflow_isolate_count += 1;
                }
            } else {
                let mut least_even: ::core::ffi::c_int =
                    GreaterEven(stack[stack_top as usize].level) as ::core::ffi::c_int;
                if valid_level!(least_even) != false {
                    valid_isolate_count += 1;
                    push_stack!(least_even, NI, TRUE);
                } else {
                    overflow_isolate_count += 1;
                }
            }
        }
        /* X6 */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int != B
            && *pclass.offset(i as isize) as ::core::ffi::c_int != BN
            && *pclass.offset(i as isize) as ::core::ffi::c_int != PDI
            && *pclass.offset(i as isize) as ::core::ffi::c_int != PDF
        {
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if stack[stack_top as usize].override_ != NI {
                *pclass.offset(i as isize) = stack[stack_top as usize].override_ as WORD;
            }
        }
        /* X6a */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == PDI {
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
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
        }
        /* X7 */
        else if *pclass.offset(i as isize) as ::core::ffi::c_int == PDF {
            *poutLevel.offset(i as isize) = stack[stack_top as usize].level as WORD;
            if overflow_isolate_count != 0 {
                /* do nothing */
            } else if overflow_embedding_count != 0 {
                overflow_embedding_count -= 1;
            } else if stack[stack_top as usize].isolate == 0
                && stack_top < (MAX_DEPTH + 1)
            {
                pop_stack!();
            }
        }
        /* X8: Nothing */

        i += 1;
    }

    /* X9: Based on 5.2 Retaining Explicit Formatting Characters */
    i = 0;
    while i < count {
        if *pclass.offset(i as isize) as ::core::ffi::c_int == RLE
            || *pclass.offset(i as isize) as ::core::ffi::c_int == LRE
            || *pclass.offset(i as isize) as ::core::ffi::c_int == RLO
            || *pclass.offset(i as isize) as ::core::ffi::c_int == LRO
            || *pclass.offset(i as isize) as ::core::ffi::c_int == PDF
        {
            *pclass.offset(i as isize) = BN as WORD;
        }
        i += 1;
    }
}

unsafe extern "C" fn previousValidChar(pcls: *const WORD, mut index: ::core::ffi::c_int, mut back_fence: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if index == -1 || index == back_fence {
        return index;
    }
    index -= 1;
    while index > back_fence && *pcls.offset(index as isize) as ::core::ffi::c_int == BN {
        index -= 1;
    }
    return index;
}

unsafe extern "C" fn nextValidChar(pcls: *const WORD, mut index: i32, front_fence: i32) -> i32 {
    if index == front_fence {
        return index;
    }
    index += 1;
    while index < front_fence && *pcls.offset(index as isize) == (BN as u16) {
        index += 1;
    }
    return index;
}

unsafe extern "C" fn iso_nextValidChar(iso_run: *mut IsolatedRun, mut index: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if index >= (*iso_run).length - 1 {
        return -1;
    }
    index += 1;
    while index < (*iso_run).length
        && *(*(core::ptr::addr_of_mut!((*iso_run).item) as *mut RunChar).offset(index as isize)).pcls
            as ::core::ffi::c_int
            == BN
    {
        index += 1;
    }
    if index == (*iso_run).length {
        return -1;
    }
    return index;
}

unsafe extern "C" fn iso_previousValidChar(
    iso_run: *mut IsolatedRun,
    mut index: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if index <= 0 {
        return -1;
    }
    index -= 1;
    while index > -1
        && *(*(core::ptr::addr_of_mut!((*iso_run).item) as *mut RunChar).offset(index as isize)).pcls
            as ::core::ffi::c_int
            == BN
    {
        index -= 1;
    }
    return index;
}

unsafe extern "C" fn iso_dump_types(header: *const ::core::ffi::c_char, iso_run: *mut IsolatedRun) {
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    TRACE!("%s:", header);
    TRACE!("[ ");
    while i < (*iso_run).length && len < 200 {
        let s: *const ::core::ffi::c_char = debug_type[*(*((&raw mut (*iso_run).item) as *mut RunChar).offset(i as isize)).pcls as usize].as_ptr();
        TRACE!(" %s", s);
        len = len.wrapping_add(
            (strlen(s) + 1 as usize) as ::core::ffi::c_int,
        );
        i += 1;
    }
    if i != (*iso_run).length {
        TRACE!("...");
    }
    TRACE!(" ]\n");
}

unsafe extern "C" fn resolveWeak(iso_run: *mut IsolatedRun) {
    let mut i: ::core::ffi::c_int = 0;
    let item = &raw mut (*iso_run).item as *mut RunChar;

    /* W1 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == NSM as ::core::ffi::c_int
        {
            let mut j: ::core::ffi::c_int = iso_previousValidChar(iso_run, i);
            if j == -(1 as ::core::ffi::c_int) {
                *(*item.offset(i as isize)).pcls = (*iso_run).sos;
            } else if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                >= LRI as ::core::ffi::c_int
            {
                *(*item.offset(i as isize)).pcls = ON as WORD;
            } else {
                *(*item.offset(i as isize)).pcls = *(*item.offset(j as isize)).pcls;
            }
        }
        i += 1;
    }

    /* W2 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == EN as ::core::ffi::c_int
        {
            let mut j: ::core::ffi::c_int = iso_previousValidChar(iso_run, i);
            while j > -(1 as ::core::ffi::c_int) {
                if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                    == R as ::core::ffi::c_int
                    || (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == L as ::core::ffi::c_int
                    || (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == AL as ::core::ffi::c_int
                {
                    if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == AL as ::core::ffi::c_int
                    {
                        *(*item.offset(i as isize)).pcls = AN as WORD;
                    }
                    break;
                }
                j = iso_previousValidChar(iso_run, j);
            }
        }
        i += 1;
    }

    /* W3 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == AL as ::core::ffi::c_int
        {
            *(*item.offset(i as isize)).pcls = R as WORD;
        }
        i += 1;
    }

    /* W4 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == ES as ::core::ffi::c_int
        {
            let b: ::core::ffi::c_int = iso_previousValidChar(iso_run, i);
            let f: ::core::ffi::c_int = iso_nextValidChar(iso_run, i);

            if b > -(1 as ::core::ffi::c_int)
                && f > -(1 as ::core::ffi::c_int)
                && (*(*item.offset(b as isize)).pcls as ::core::ffi::c_int)
                    == EN as ::core::ffi::c_int
                && (*(*item.offset(f as isize)).pcls as ::core::ffi::c_int)
                    == EN as ::core::ffi::c_int
            {
                *(*item.offset(i as isize)).pcls = EN as WORD;
            }
        } else if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == CS as ::core::ffi::c_int
        {
            let b: ::core::ffi::c_int = iso_previousValidChar(iso_run, i);
            let f: ::core::ffi::c_int = iso_nextValidChar(iso_run, i);

            if b > -(1 as ::core::ffi::c_int)
                && f > -(1 as ::core::ffi::c_int)
                && (*(*item.offset(b as isize)).pcls as ::core::ffi::c_int)
                    == EN as ::core::ffi::c_int
                && (*(*item.offset(f as isize)).pcls as ::core::ffi::c_int)
                    == EN as ::core::ffi::c_int
            {
                *(*item.offset(i as isize)).pcls = EN as WORD;
            } else if b > -(1 as ::core::ffi::c_int)
                && f > -(1 as ::core::ffi::c_int)
                && (*(*item.offset(b as isize)).pcls as ::core::ffi::c_int)
                    == AN as ::core::ffi::c_int
                && (*(*item.offset(f as isize)).pcls as ::core::ffi::c_int)
                    == AN as ::core::ffi::c_int
            {
                *(*item.offset(i as isize)).pcls = AN as WORD;
            }
        }
        i += 1;
    }

    /* W5 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == ET as ::core::ffi::c_int
        {
            let mut j: ::core::ffi::c_int;
            j = i - (1 as ::core::ffi::c_int);
            while j > -(1 as ::core::ffi::c_int) {
                if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                    == BN as ::core::ffi::c_int
                {
                    /* continue */
                } else if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                    == ET as ::core::ffi::c_int
                {
                    /* continue */
                } else if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                    == EN as ::core::ffi::c_int
                {
                    *(*item.offset(i as isize)).pcls = EN as WORD;
                } else {
                    break;
                }
                j -= 1;
            }
            if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
                == ET as ::core::ffi::c_int
            {
                j = i + (1 as ::core::ffi::c_int);
                while j < (*iso_run).length {
                    if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == BN as ::core::ffi::c_int
                    {
                        /* continue */
                    } else if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == ET as ::core::ffi::c_int
                    {
                        /* continue */
                    } else if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == EN as ::core::ffi::c_int
                    {
                        *(*item.offset(i as isize)).pcls = EN as WORD;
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
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == ET as ::core::ffi::c_int
            || (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
                == ES as ::core::ffi::c_int
            || (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
                == CS as ::core::ffi::c_int
            || (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
                == ON as ::core::ffi::c_int
        {
            let b: ::core::ffi::c_int = i - (1 as ::core::ffi::c_int);
            let f: ::core::ffi::c_int = i + (1 as ::core::ffi::c_int);
            if b > -(1 as ::core::ffi::c_int)
                && (*(*item.offset(b as isize)).pcls as ::core::ffi::c_int)
                    == BN as ::core::ffi::c_int
            {
                *(*item.offset(b as isize)).pcls = ON as WORD;
            }
            if f < (*iso_run).length
                && (*(*item.offset(f as isize)).pcls as ::core::ffi::c_int)
                    == BN as ::core::ffi::c_int
            {
                *(*item.offset(f as isize)).pcls = ON as WORD;
            }

            *(*item.offset(i as isize)).pcls = ON as WORD;
        }
        i += 1;
    }

    /* W7 */
    i = 0 as ::core::ffi::c_int;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as ::core::ffi::c_int)
            == EN as ::core::ffi::c_int
        {
            let mut j: ::core::ffi::c_int = iso_previousValidChar(iso_run, i);
            while j > -(1 as ::core::ffi::c_int) {
                if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                    == R as ::core::ffi::c_int
                    || (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == L as ::core::ffi::c_int
                {
                    if (*(*item.offset(j as isize)).pcls as ::core::ffi::c_int)
                        == L as ::core::ffi::c_int
                    {
                        *(*item.offset(i as isize)).pcls = L as WORD;
                    }
                    break;
                }
                j = iso_previousValidChar(iso_run, j);
            }
            if (*iso_run).sos as ::core::ffi::c_int == L as ::core::ffi::c_int
                && j == -(1 as ::core::ffi::c_int)
            {
                *(*item.offset(i as isize)).pcls = L as WORD;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn compr(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> i32 {
    return (*(a as *mut BracketPair)).start - (*(b as *mut BracketPair)).start;
}

unsafe extern "C" fn computeBracketPairs(iso_run: *mut IsolatedRun) -> *mut BracketPair {
    let mut open_stack: *mut WCHAR = core::ptr::null_mut();
    let mut stack_index: *mut i32 = core::ptr::null_mut();
    let mut stack_top: i32 = (*iso_run).length;
    let mut pair_count: u32 = 0;
    let mut out: *mut BracketPair = core::ptr::null_mut();
    let mut out_size: SIZE_T = 0;
    let mut i: i32;

    open_stack = malloc(((*iso_run).length as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    stack_index = malloc(((*iso_run).length as usize) * core::mem::size_of::<i32>()) as *mut i32;

    i = 0;
    while i < (*iso_run).length {
        'body: {
            let ubv: u16 = get_table_entry_16(
                &raw const bidi_bracket_table as *const u16,
                (*(core::ptr::addr_of_mut!((*iso_run).item) as *mut RunChar).offset(i as isize)).ch,
            );

            if ubv == 0 {
                break 'body;
            }

            if ((ubv as i32) >> 8) == 0 {
                stack_top -= 1;
                *open_stack.offset(stack_top as isize) = (((*(core::ptr::addr_of_mut!((*iso_run).item) as *mut RunChar).offset(i as isize)).ch as i32)
                    + (((ubv as i32) & 0xff) as i8) as i32) as WCHAR;
                /* Deal with canonical equivalent U+2329/232A and U+3008/3009. */
                if *open_stack.offset(stack_top as isize) as i32 == 0x232a {
                    *open_stack.offset(stack_top as isize) = 0x3009;
                }
                *stack_index.offset(stack_top as isize) = i;
            } else if ((ubv as i32) >> 8) == 1 {
                let mut j: u32;

                j = stack_top as u32;
                'jloop: while j < (*iso_run).length as u32 {
                    'jbody: {
                        let mut c: WCHAR =
                            (*(core::ptr::addr_of_mut!((*iso_run).item) as *mut RunChar).offset(i as isize)).ch;

                        if c as i32 == 0x232a {
                            c = 0x3009;
                        }

                        if c as i32 != *open_stack.offset(j as isize) as i32 {
                            break 'jbody;
                        }

                        if !(usp10_array_reserve(
                            core::ptr::addr_of_mut!(out) as *mut *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!(out_size),
                            (pair_count + 2) as SIZE_T,
                            core::mem::size_of::<BracketPair>() as SIZE_T,
                        ) != 0)
                        {
                            ERR!("Failed to grow output array.\n");
                        }

                        (*out.offset(pair_count as isize)).start = *stack_index.offset(j as isize);
                        (*out.offset(pair_count as isize)).end = i;
                        pair_count += 1;

                        (*out.offset(pair_count as isize)).start = -1;
                        stack_top = (j + 1) as i32;
                        break 'jloop;
                    }
                    j += 1;
                }
            }
        }
        i += 1;
    }

    free(open_stack as *mut core::ffi::c_void);
    free(stack_index as *mut core::ffi::c_void);

    if pair_count == 0 {
        return core::ptr::null_mut();
    }

    qsort(
        out as *mut core::ffi::c_void,
        pair_count as usize,
        core::mem::size_of::<BracketPair>(),
        Some(compr as unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32),
    );

    return out;
}

unsafe extern "C" fn resolveNeutrals(iso_run: *mut IsolatedRun) {
    let mut i: i32;
    let mut pairs: *mut BracketPair = core::ptr::null_mut();
    let item: *mut RunChar = core::ptr::addr_of_mut!((*iso_run).item) as *mut RunChar;

    /* Translate isolates into NI */
    i = 0;
    while i < (*iso_run).length {
        if (*(*item.offset(i as isize)).pcls as i32) >= LRI {
            *(*item.offset(i as isize)).pcls = NI as WORD;
        }

        match *(*item.offset(i as isize)).pcls as i32 {
            B | S | WS => {
                *(*item.offset(i as isize)).pcls = NI as WORD;
            }
            _ => {}
        }

        ASSERT!(
            ((*(*item.offset(i as isize)).pcls as i32) < 5)
                || ((*(*item.offset(i as isize)).pcls as i32) == BN)
        );
        i += 1;
    }

    /* N0: Skipping bracketed pairs for now */
    pairs = computeBracketPairs(iso_run);
    if !pairs.is_null() {
        let mut p: *mut BracketPair = pairs.offset(0 as isize);
        let mut i: i32 = 0;
        while (*p).start >= 0 {
            let mut j: i32;
            let mut e: i32 = EmbeddingDirection((*iso_run).e as i32) as i32;
            let mut o: i32 = EmbeddingDirection((*iso_run).e as i32 + 1) as i32;
            let mut flag_o: BOOL = (FALSE as i32);

            /* N0.b */
            j = (*p).start + 1;
            while j < (*p).end {
                if N0_TYPE!(*(*item.offset(j as isize)).pcls as i32) == e {
                    *(*item.offset((*p).start as isize)).pcls = e as WORD;
                    *(*item.offset((*p).end as isize)).pcls = e as WORD;
                    break;
                } else if N0_TYPE!(*(*item.offset(j as isize)).pcls as i32) == o {
                    flag_o = (TRUE as i32);
                }
                j += 1;
            }

            /* N0.c */
            if j == (*p).end && flag_o != 0 {
                j = (*p).start;
                while j >= 0 {
                    if N0_TYPE!(*(*item.offset(j as isize)).pcls as i32) == o {
                        *(*item.offset((*p).start as isize)).pcls = o as WORD;
                        *(*item.offset((*p).end as isize)).pcls = o as WORD;
                        break;
                    } else if N0_TYPE!(*(*item.offset(j as isize)).pcls as i32) == e {
                        *(*item.offset((*p).start as isize)).pcls = e as WORD;
                        *(*item.offset((*p).end as isize)).pcls = e as WORD;
                        break;
                    }
                    j -= 1;
                }
                if (j) < 0 {
                    *(*item.offset((*p).start as isize)).pcls = (*iso_run).sos;
                    *(*item.offset((*p).end as isize)).pcls = (*iso_run).sos;
                }
            }

            i += 1;
            p = pairs.offset(i as isize);
        }
        free(pairs as *mut core::ffi::c_void);
    }

    /* N1 */
    i = 0;
    while i < (*iso_run).length {
        let mut l: WORD = 0;
        let mut r: WORD = 0;

        'next: {
            if *(*item.offset(i as isize)).pcls as i32 == NI {
                let mut j: i32;
                let mut b: i32 = iso_previousValidChar(iso_run, i);

                if b == -1 {
                    l = (*iso_run).sos;
                    b = 0;
                } else {
                    if *(*item.offset(b as isize)).pcls as i32 == R as i32
                        || *(*item.offset(b as isize)).pcls as i32 == AN
                        || *(*item.offset(b as isize)).pcls as i32 == EN
                    {
                        l = R as WORD;
                    } else if *(*item.offset(b as isize)).pcls as i32 == L as i32 {
                        l = L as WORD;
                    } else {
                        /* No string type */
                        break 'next;
                    }
                }

                j = iso_nextValidChar(iso_run, i);
                while j > -1
                    && *(*item.offset(j as isize)).pcls as i32 == NI
                {
                    j = iso_nextValidChar(iso_run, j);
                }

                if j == -1 {
                    r = (*iso_run).eos;
                    j = (*iso_run).length;
                } else if *(*item.offset(j as isize)).pcls as i32 == R as i32
                    || *(*item.offset(j as isize)).pcls as i32 == AN
                    || *(*item.offset(j as isize)).pcls as i32 == EN
                {
                    r = R as WORD;
                } else if *(*item.offset(j as isize)).pcls as i32 == L as i32 {
                    r = L as WORD;
                } else {
                    /* No string type */
                    break 'next;
                }

                if r == l {
                    b = i;
                    while b < j && b < (*iso_run).length {
                        *(*item.offset(b as isize)).pcls = r;
                        b += 1;
                    }
                }
            }
        }
        i += 1;
    }

    /* N2 */
    i = 0;
    while i < (*iso_run).length {
        if *(*item.offset(i as isize)).pcls as i32 == NI {
            let mut b: i32 = i - 1;
            let mut f: i32 = i + 1;
            *(*item.offset(i as isize)).pcls = EmbeddingDirection((*iso_run).e as i32);
            if b > -1 && *(*item.offset(b as isize)).pcls as i32 == BN {
                *(*item.offset(b as isize)).pcls = EmbeddingDirection((*iso_run).e as i32);
            }
            if f < (*iso_run).length && *(*item.offset(f as isize)).pcls as i32 == BN {
                *(*item.offset(f as isize)).pcls = EmbeddingDirection((*iso_run).e as i32);
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn resolveImplicit(pcls: *const WORD, plevel: *mut WORD, sos: ::core::ffi::c_int, eos: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;

    /* I1/2 */
    i = sos;
    while i <= eos {
        'body: {
            if *pcls.offset(i as isize) == (BN as u16) {
                break 'body;
            }

            ASSERT!(*pcls.offset(i as isize) > 0); /* "No Neutrals allowed to survive here." */
            ASSERT!(*pcls.offset(i as isize) < 5); /* "Out of range." */

            if odd!(*plevel.offset(i as isize) as ::core::ffi::c_int) != 0
                && (*pcls.offset(i as isize) == L as WORD
                    || *pcls.offset(i as isize) == (EN as u16)
                    || *pcls.offset(i as isize) == (AN as u16))
            {
                let ref mut fresh29 = *plevel.offset(i as isize);
                *fresh29 = (*fresh29).wrapping_add(1);
            } else if odd!(*plevel.offset(i as isize) as ::core::ffi::c_int) == 0
                && *pcls.offset(i as isize) == R as WORD
            {
                let ref mut fresh30 = *plevel.offset(i as isize);
                *fresh30 = (*fresh30).wrapping_add(1);
            } else if odd!(*plevel.offset(i as isize) as ::core::ffi::c_int) == 0
                && (*pcls.offset(i as isize) == (EN as u16)
                    || *pcls.offset(i as isize) == (AN as u16))
            {
                let ref mut fresh31 = *plevel.offset(i as isize);
                *fresh31 = (*fresh31).wrapping_add(2);
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn resolveResolved(
    mut baselevel: ::core::ffi::c_uint,
    mut pcls: *const WORD,
    mut plevel: *mut WORD,
    mut sos: ::core::ffi::c_int,
    mut eos: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = sos;
    while i <= eos {
        if *pcls.offset(i as isize) as ::core::ffi::c_int == B as ::core::ffi::c_int
            || *pcls.offset(i as isize) as ::core::ffi::c_int == S as ::core::ffi::c_int
        {
            let mut j: ::core::ffi::c_int = i - 1;
            while i > sos
                && j >= sos
                && (*pcls.offset(j as isize) as ::core::ffi::c_int == WS
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == FSI
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == LRI
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == RLI
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == PDI
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == LRE
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == RLE
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == LRO
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == RLO
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == PDF
                    || *pcls.offset(j as isize) as ::core::ffi::c_int == BN)
            {
                let fresh27 = j;
                j = j - 1;
                *plevel.offset(fresh27 as isize) = baselevel as WORD;
            }
            *plevel.offset(i as isize) = baselevel as WORD;
        } else if *pcls.offset(i as isize) as ::core::ffi::c_int == LRE
            || *pcls.offset(i as isize) as ::core::ffi::c_int == RLE
            || *pcls.offset(i as isize) as ::core::ffi::c_int == LRO
            || *pcls.offset(i as isize) as ::core::ffi::c_int == RLO
            || *pcls.offset(i as isize) as ::core::ffi::c_int == PDF
            || *pcls.offset(i as isize) as ::core::ffi::c_int == BN
        {
            *plevel.offset(i as isize) = (if i != 0 {
                *plevel.offset((i - 1) as isize) as ::core::ffi::c_uint
            } else {
                baselevel
            }) as WORD;
        }
        if i == eos
            && (*pcls.offset(i as isize) as ::core::ffi::c_int == WS
                || *pcls.offset(i as isize) as ::core::ffi::c_int == FSI
                || *pcls.offset(i as isize) as ::core::ffi::c_int == LRI
                || *pcls.offset(i as isize) as ::core::ffi::c_int == RLI
                || *pcls.offset(i as isize) as ::core::ffi::c_int == PDI
                || *pcls.offset(i as isize) as ::core::ffi::c_int == LRE
                || *pcls.offset(i as isize) as ::core::ffi::c_int == RLE
                || *pcls.offset(i as isize) as ::core::ffi::c_int == LRO
                || *pcls.offset(i as isize) as ::core::ffi::c_int == RLO
                || *pcls.offset(i as isize) as ::core::ffi::c_int == PDF
                || *pcls.offset(i as isize) as ::core::ffi::c_int == BN)
        {
            let mut j_0: ::core::ffi::c_int = i;
            while j_0 >= sos
                && (*pcls.offset(j_0 as isize) as ::core::ffi::c_int == WS
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == FSI
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == LRI
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == RLI
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == PDI
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == LRE
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == RLE
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == LRO
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == RLO
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == PDF
                    || *pcls.offset(j_0 as isize) as ::core::ffi::c_int == BN)
            {
                let fresh28 = j_0;
                j_0 = j_0 - 1;
                *plevel.offset(fresh28 as isize) = baselevel as WORD;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn computeIsolatingRunsSet(
    mut baselevel: ::core::ffi::c_uint,
    mut pcls: *mut WORD,
    mut pLevel: *const WORD,
    mut string: *const WCHAR,
    mut uCount: ::core::ffi::c_uint,
    mut set: *mut list,
) {
    let mut run_start: ::core::ffi::c_int = 0;
    let mut run_end: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut run_count: ::core::ffi::c_int = 0;
    let mut runs: *mut Run = ::core::ptr::null_mut::<Run>();
    let mut current_isolated: *mut IsolatedRun = ::core::ptr::null_mut::<IsolatedRun>();

    runs = calloc((uCount as usize) as _, (::core::mem::size_of::<Run>()) as _) as *mut Run;
    if runs.is_null() {
        return;
    }

    list_init(set);

    /* Build Runs */
    run_start = 0;
    while (run_start as ::core::ffi::c_uint) < uCount {
        run_end = nextValidChar(pcls, run_start, uCount as ::core::ffi::c_int);
        while (run_end as ::core::ffi::c_uint) < uCount
            && *pLevel.offset(run_end as isize) as ::core::ffi::c_int
                == *pLevel.offset(run_start as isize) as ::core::ffi::c_int
        {
            run_end = nextValidChar(pcls, run_end, uCount as ::core::ffi::c_int);
        }
        run_end -= 1;
        (*runs.offset(run_count as isize)).start = run_start;
        (*runs.offset(run_count as isize)).end = run_end;
        (*runs.offset(run_count as isize)).e = *pLevel.offset(run_start as isize);
        run_start = nextValidChar(pcls, run_end, uCount as ::core::ffi::c_int);
        run_count += 1;
    }

    /* Build Isolating Runs */
    i = 0;
    while i < run_count {
        let mut k: ::core::ffi::c_int = i;
        if (*runs.offset(k as isize)).start >= 0 {
            let mut type_fence: ::core::ffi::c_int = 0;
            let mut real_end: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;

            current_isolated = malloc(
                (core::mem::offset_of!(IsolatedRun, item) as usize)
                    + (uCount as usize) * core::mem::size_of::<RunChar>(),
            ) as *mut IsolatedRun;
            if current_isolated.is_null() {
                break;
            }

            run_start = (*runs.offset(k as isize)).start;
            (*current_isolated).e = (*runs.offset(k as isize)).e;
            (*current_isolated).length = (*runs.offset(k as isize)).end
                - (*runs.offset(k as isize)).start
                + 1;

            j = 0;
            while j < (*current_isolated).length {
                (*(&raw mut (*current_isolated).item as *mut RunChar).offset(j as isize)).pcls =
                    pcls.offset(((*runs.offset(k as isize)).start + j) as isize) as *mut WORD;
                (*(&raw mut (*current_isolated).item as *mut RunChar).offset(j as isize)).ch =
                    *string.offset(((*runs.offset(k as isize)).start + j) as isize);
                j += 1;
            }

            run_end = (*runs.offset(k as isize)).end;

            WINE_TRACE!("{ [%i -- %i]", run_start, run_end);

            if *pcls.offset(run_end as isize) as ::core::ffi::c_int
                == BN as ::core::ffi::c_int
            {
                run_end = previousValidChar(pcls, run_end, (*runs.offset(k as isize)).start);
            }

            while (run_end as ::core::ffi::c_uint) < uCount
                && (*pcls.offset(run_end as isize) as ::core::ffi::c_int
                    == RLI as ::core::ffi::c_int
                    || *pcls.offset(run_end as isize) as ::core::ffi::c_int
                        == LRI as ::core::ffi::c_int
                    || *pcls.offset(run_end as isize) as ::core::ffi::c_int
                        == FSI as ::core::ffi::c_int)
            {
                j = k + 1;
                loop {
                    while j < run_count
                        && *pcls.offset((*runs.offset(j as isize)).start as isize)
                            as ::core::ffi::c_int
                            != PDI as ::core::ffi::c_int
                    {
                        j += 1;
                    }
                    if !(j < run_count
                        && (*runs.offset(i as isize)).e as ::core::ffi::c_int
                            != (*runs.offset(j as isize)).e as ::core::ffi::c_int)
                    {
                        break;
                    }
                    j += 1;
                }

                if j != run_count {
                    let mut m: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = (*current_isolated).length;

                    (*current_isolated).length += (*runs.offset(j as isize)).end
                        - (*runs.offset(j as isize)).start
                        + 1;
                    m = 0;
                    while l < (*current_isolated).length {
                        (*(&raw mut (*current_isolated).item as *mut RunChar)
                            .offset(l as isize))
                        .pcls = pcls
                            .offset(((*runs.offset(j as isize)).start + m) as isize)
                            as *mut WORD;
                        (*(&raw mut (*current_isolated).item as *mut RunChar)
                            .offset(l as isize))
                        .ch = *string.offset(((*runs.offset(j as isize)).start + m) as isize);
                        l += 1;
                        m += 1;
                    }

                    WINE_TRACE!("[%i -- %i]", (*runs.offset(j as isize)).start, (*runs.offset(j as isize)).end);

                    run_end = (*runs.offset(j as isize)).end;
                    if *pcls.offset(run_end as isize) as ::core::ffi::c_int
                        == BN as ::core::ffi::c_int
                    {
                        run_end = previousValidChar(
                            pcls,
                            run_end,
                            (*runs.offset(i as isize)).start,
                        );
                    }
                    (*runs.offset(j as isize)).start = -(1);
                    k = j;
                } else {
                    run_end = uCount as ::core::ffi::c_int;
                    break;
                }
            }

            type_fence = previousValidChar(pcls, run_start, -(1));

            if type_fence == -(1) {
                (*current_isolated).sos =
                    (if baselevel > *pLevel.offset(run_start as isize) as ::core::ffi::c_uint {
                        baselevel
                    } else {
                        *pLevel.offset(run_start as isize) as ::core::ffi::c_uint
                    }) as WORD;
            } else {
                (*current_isolated).sos = (if *pLevel.offset(type_fence as isize)
                    as ::core::ffi::c_int
                    > *pLevel.offset(run_start as isize) as ::core::ffi::c_int
                {
                    *pLevel.offset(type_fence as isize) as ::core::ffi::c_int
                } else {
                    *pLevel.offset(run_start as isize) as ::core::ffi::c_int
                }) as WORD;
            }

            (*current_isolated).sos =
                EmbeddingDirection((*current_isolated).sos as ::core::ffi::c_int);

            if run_end as ::core::ffi::c_uint == uCount {
                (*current_isolated).eos = (*current_isolated).sos;
            } else {
                /* eos could be an BN */
                if *pcls.offset(run_end as isize) as ::core::ffi::c_int
                    == BN as ::core::ffi::c_int
                {
                    real_end = previousValidChar(
                        pcls,
                        run_end,
                        run_start - 1,
                    );
                    if real_end < run_start {
                        real_end = run_start;
                    }
                } else {
                    real_end = run_end;
                }

                type_fence =
                    nextValidChar(pcls, run_end, uCount as ::core::ffi::c_int);
                if type_fence as ::core::ffi::c_uint == uCount {
                    (*current_isolated).eos =
                        (if baselevel > *pLevel.offset(real_end as isize) as ::core::ffi::c_uint {
                            baselevel
                        } else {
                            *pLevel.offset(real_end as isize) as ::core::ffi::c_uint
                        }) as WORD;
                } else {
                    (*current_isolated).eos = (if *pLevel.offset(type_fence as isize)
                        as ::core::ffi::c_int
                        > *pLevel.offset(real_end as isize) as ::core::ffi::c_int
                    {
                        *pLevel.offset(type_fence as isize) as ::core::ffi::c_int
                    } else {
                        *pLevel.offset(real_end as isize) as ::core::ffi::c_int
                    }) as WORD;
                }

                (*current_isolated).eos =
                    EmbeddingDirection((*current_isolated).eos as ::core::ffi::c_int);
            }

            list_add_tail(set, &raw mut (*current_isolated).entry);

            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int))
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default as *mut __wine_debug_channel;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/win32/usp10/bidi.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"computeIsolatingRunsSet\0" as *const u8 as *const ::core::ffi::c_char,
                    1076 as ::core::ffi::c_int,
                    b" } level %i {%s <--> %s}\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*current_isolated).e as ::core::ffi::c_int,
                    &raw const *(&raw const debug_type as *const [::core::ffi::c_char; 4])
                        .offset((*current_isolated).sos as isize)
                        as *const ::core::ffi::c_char,
                    &raw const *(&raw const debug_type as *const [::core::ffi::c_char; 4])
                        .offset((*current_isolated).eos as isize)
                        as *const ::core::ffi::c_char,
                );
            }
        }
        i += 1;
    }

    free(runs as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn BIDI_DetermineLevels(lpString: *const WCHAR, uCount: ::core::ffi::c_uint, s: *const SCRIPT_STATE, c: *const SCRIPT_CONTROL, lpOutLevels: *mut WORD, lpOutOverrides: *mut WORD) -> BOOL {
    let mut chartype: *mut WORD = ::core::ptr::null_mut::<WORD>();
    let mut baselevel: ::core::ffi::c_uint = 0;
    let mut IsolatingRuns: list = list {
        next: ::core::ptr::null_mut::<list>(),
        prev: ::core::ptr::null_mut::<list>(),
    };
    let mut iso_run: *mut IsolatedRun = ::core::ptr::null_mut::<IsolatedRun>();
    let mut next: *mut IsolatedRun = ::core::ptr::null_mut::<IsolatedRun>();

    chartype = malloc(
        (uCount as size_t).wrapping_mul(::core::mem::size_of::<WORD>() as size_t),
    ) as *mut WORD;
    if chartype.is_null() {
        WARN!("Out of memory\n");
        return (FALSE) as BOOL;
    }

    baselevel = (*s).uBidiLevel() as ::core::ffi::c_uint;

    classify(lpString, chartype, uCount as DWORD, c);
    if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
        dump_types(
            b"Start \0".as_ptr() as *const ::core::ffi::c_char,
            chartype,
            0,
            uCount as ::core::ffi::c_int,
        );
    }

    memset(
        lpOutOverrides as *mut ::core::ffi::c_void,
        0,
        (::core::mem::size_of::<WORD>() as size_t).wrapping_mul(uCount as size_t),
    );

    /* resolve explicit */
    resolveExplicit(
        baselevel as ::core::ffi::c_int,
        chartype,
        lpOutLevels,
        lpOutOverrides,
        uCount as ::core::ffi::c_int,
        (*s).fOverrideDirection() as BOOL,
    );
    if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
        dump_types(
            b"After Explicit\0".as_ptr() as *const ::core::ffi::c_char,
            chartype,
            0,
            uCount as ::core::ffi::c_int,
        );
    }

    /* X10/BD13: Computer Isolating runs */
    computeIsolatingRunsSet(
        baselevel,
        chartype,
        lpOutLevels,
        lpString,
        uCount,
        ::core::ptr::addr_of_mut!(IsolatingRuns),
    );

    /* LIST_FOR_EACH_ENTRY_SAFE(iso_run, next, &IsolatingRuns, IsolatedRun, entry) */
    iso_run = (IsolatingRuns.next as *mut ::core::ffi::c_char).offset(
        -(::core::mem::offset_of!(IsolatedRun, entry) as isize),
    ) as *mut IsolatedRun;
    next = ((*iso_run).entry.next as *mut ::core::ffi::c_char).offset(
        -(::core::mem::offset_of!(IsolatedRun, entry) as isize),
    ) as *mut IsolatedRun;
    while ::core::ptr::addr_of_mut!((*iso_run).entry)
        != ::core::ptr::addr_of_mut!(IsolatingRuns)
    {
        if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
            iso_dump_types(
                b"Run\0".as_ptr() as *const ::core::ffi::c_char,
                iso_run,
            );
        }

        /* resolve weak */
        resolveWeak(iso_run);
        if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
            iso_dump_types(
                b"After Weak\0".as_ptr() as *const ::core::ffi::c_char,
                iso_run,
            );
        }

        /* resolve neutrals */
        resolveNeutrals(iso_run);
        if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
            iso_dump_types(
                b"After Neutrals\0".as_ptr() as *const ::core::ffi::c_char,
                iso_run,
            );
        }

        list_remove(::core::ptr::addr_of_mut!((*iso_run).entry));
        free(iso_run as *mut ::core::ffi::c_void);
        iso_run = next;
        next = ((*iso_run).entry.next as *mut ::core::ffi::c_char).offset(
            -(::core::mem::offset_of!(IsolatedRun, entry) as isize),
        ) as *mut IsolatedRun;
    }

    if ((TRACE_ON!(__wine_dbch_bidi)) != 0) {
        dump_types(
            b"Before Implicit\0".as_ptr() as *const ::core::ffi::c_char,
            chartype,
            0,
            uCount as ::core::ffi::c_int,
        );
    }
    /* resolveImplicit */
    resolveImplicit(
        chartype,
        lpOutLevels,
        0,
        uCount.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int,
    );

    /* resolveResolvedLevels */
    classify(lpString, chartype, uCount as DWORD, c);
    resolveResolved(
        baselevel,
        chartype,
        lpOutLevels,
        0,
        uCount.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int,
    );

    free(chartype as *mut ::core::ffi::c_void);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn reverse(mut pidx: *mut ::core::ffi::c_int, mut cch: ::core::ffi::c_int) {
    let mut temp: ::core::ffi::c_int = 0;
    let mut ich: ::core::ffi::c_int = 0;
    loop {
        cch -= 1;
        if !(ich < cch) {
            break;
        }
        temp = *pidx.offset(ich as isize);
        *pidx.offset(ich as isize) = *pidx.offset(cch as isize);
        *pidx.offset(cch as isize) = temp;
        ich += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn BIDI_ReorderV2lLevel(mut level: ::core::ffi::c_int, mut pIndices: *mut ::core::ffi::c_int, mut plevel: *const BYTE, mut cch: ::core::ffi::c_int, mut fReverse: BOOL) -> INT {
    let mut ich: ::core::ffi::c_int = 0;

    /* true as soon as first odd level encountered */
    fReverse = ((fReverse != 0) || (odd!(level) != 0)) as ::core::ffi::c_int as BOOL;

    while ich < cch {
        if (*plevel.offset(ich as isize) as ::core::ffi::c_int) < level {
            break;
        } else if (*plevel.offset(ich as isize) as ::core::ffi::c_int) > level {
            ich += BIDI_ReorderV2lLevel(
                level + 1,
                pIndices.offset(ich as isize),
                plevel.offset(ich as isize),
                cch - ich,
                fReverse,
            ) as ::core::ffi::c_int
                - 1;
        }
        ich += 1;
    }
    if fReverse != 0 {
        reverse(pIndices, ich);
    }
    return ich as INT;
}

#[no_mangle]
pub unsafe extern "C" fn BIDI_ReorderL2vLevel(level: ::core::ffi::c_int, pIndices: *mut ::core::ffi::c_int, plevel: *const BYTE, cch: ::core::ffi::c_int, mut fReverse: BOOL) -> INT {
    let mut ich: c_int = 0;
    let mut newlevel: c_int = -1;

    /* true as soon as first odd level encountered */
    fReverse = (fReverse != 0 || odd!(level) != 0) as c_int as BOOL;

    while ich < cch {
        if (*plevel.offset(ich as isize) as c_int) < level {
            break;
        } else if (*plevel.offset(ich as isize) as c_int) > level {
            newlevel = ich;
        }
        ich += 1;
    }
    if fReverse != 0 {
        reverse(pIndices, ich);
    }

    if newlevel >= 0 {
        ich = 0;
        while ich < cch {
            if (*plevel.offset(ich as isize) as c_int) < level {
                break;
            } else if (*plevel.offset(ich as isize) as c_int) > level {
                ich += BIDI_ReorderL2vLevel(
                    level + 1,
                    pIndices.offset(ich as isize),
                    plevel.offset(ich as isize),
                    cch - ich,
                    fReverse,
                ) as c_int
                    - 1;
            }
            ich += 1;
        }
    }

    return ich as INT;
}
#[no_mangle]
pub unsafe extern "C" fn BIDI_GetStrengths(string: *const WCHAR, count: ::core::ffi::c_uint, c: *const SCRIPT_CONTROL, strength: *mut WORD) -> BOOL {
    let mut i: ::core::ffi::c_uint;

    classify(string, strength, count as DWORD, c);
    i = 0;
    while i < count {
        match *strength.offset(i as isize) as ::core::ffi::c_int {
            L | LRE | LRO | R | AL | RLE | RLO => {
                *strength.offset(i as isize) = BIDI_STRONG as WORD;
                // break
            }
            PDF | EN | ES | ET | AN | CS | BN => {
                *strength.offset(i as isize) = BIDI_WEAK as WORD;
                // break
            }
            B | S | WS | ON => {
                *strength.offset(i as isize) = BIDI_NEUTRAL as WORD;
            }
            _ => {
                /* Neutrals and NSM */
                *strength.offset(i as isize) = BIDI_NEUTRAL as WORD;
            }
        }
        i = i.wrapping_add(1);
    }
    return (TRUE) as BOOL;
}
