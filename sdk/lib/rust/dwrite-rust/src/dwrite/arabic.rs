use crate::dwrite::arabic_table::arabic_shaping_table;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut arabic_features: [::core::ffi::c_uint; 7] = [
    ('l' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('s' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'i' as i32 as UINT8 as UINT32,
    ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'f' as i32 as UINT8 as UINT32,
    ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'f' as i32 as UINT8 as UINT32,
    ('3' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'f' as i32 as UINT8 as UINT32,
    ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'm' as i32 as UINT8 as UINT32,
    ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'm' as i32 as UINT8 as UINT32,
    ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
        | ('i' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
        | ('n' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
        | 'i' as i32 as UINT8 as UINT32,
];

static mut arabic_state_table: [[arabic_state_table_entry; 6]; 7] = [
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FIN2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 5 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: INIT as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: INIT as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 3 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: INIT as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 4 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: INIT as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MEDI as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MEDI as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 3 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MEDI as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 4 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MEDI as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FINA as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MED2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MED2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MED2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FIN2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 5 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: MED2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FIN2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 5 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
    [
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 0 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 1 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 2 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: FIN3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 5 as ::core::ffi::c_uchar,
        },
        arabic_state_table_entry {
            prev_action: NONE as ::core::ffi::c_int as ::core::ffi::c_uchar,
            curr_action: ISOL as ::core::ffi::c_int as ::core::ffi::c_uchar,
            next_state: 6 as ::core::ffi::c_uchar,
        },
    ],
];

#[no_mangle]
pub static mut arabic_shaper: shaper = unsafe {
    shaper {
        collect_features: Some(
            arabic_collect_features
                as unsafe extern "C" fn(*mut scriptshaping_context, *mut shaping_features) -> (),
        ),
        setup_masks: Some(
            arabic_setup_masks
                as unsafe extern "C" fn(*mut scriptshaping_context, *const shaping_features) -> (),
        ),
    }
};

pub const ISOL: i32 = 0;
pub const FINA: i32 = 1;
pub const FIN2: i32 = 2;
pub const FIN3: i32 = 3;
pub const MEDI: i32 = 4;
pub const MED2: i32 = 5;
pub const NUM_FEATURES: i32 = NONE;

pub const JOINING_TYPE_U: i32 = 0;
pub const JOINING_TYPE_L: i32 = 1;
pub const JOINING_TYPE_R: i32 = 2;
pub const JOINING_TYPE_D: i32 = 3;
pub const JOINING_TYPE_C: i32 = JOINING_TYPE_D;
pub const JOINING_GROUP_ALAPH: i32 = 4;
pub const JOINING_GROUP_DALATH_RISH: i32 = 5;
pub const JOINING_TYPES: i32 = 6;
pub const JOINING_TYPE_T: i32 = 6;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct arabic_state_table_entry {
    pub prev_action: u8,
    pub curr_action: u8,
    pub next_state: u8,
}

// arabic_shaping_table: `extern const unsigned short arabic_shaping_table[];`
// Unsized extern declaration; defined elsewhere, so no Rust static is emitted here.
// arabic_state_table and arabic_shaper: defined by c2rust file-scope data, not emitted.

unsafe extern "C" fn feature_is_syriac(tag: ::core::ffi::c_uint) -> BOOL {
    return (tag == arabic_features[FIN2 as usize]
        || tag == arabic_features[FIN3 as usize]
        || tag == arabic_features[MED2 as usize]) as BOOL;
}

unsafe extern "C" fn arabic_collect_features(context: *mut scriptshaping_context, features: *mut shaping_features) {
    let mut i: u32;

    shape_enable_feature(features, DWRITE_MAKE_OPENTYPE_TAG!('c' as u8, 'c' as u8, 'm' as u8, 'p' as u8), 0);
    shape_enable_feature(features, DWRITE_MAKE_OPENTYPE_TAG!('l' as u8, 'o' as u8, 'c' as u8, 'l' as u8), 0);
    shape_start_next_stage(features, None);

    i = 0;
    while (i as usize) < ARRAY_SIZE!(arabic_features) as usize {
        let flags: u32 = if (*context).script == Script_Arabic
            && feature_is_syriac(arabic_features[i as usize]) == 0
        {
            FEATURE_HAS_FALLBACK
        } else {
            0
        };
        shape_add_feature_full(features, arabic_features[i as usize], flags, 1);
        shape_start_next_stage(features, None);
        i = i.wrapping_add(1);
    }

    shape_enable_feature(features, DWRITE_MAKE_OPENTYPE_TAG!('r' as u8, 'l' as u8, 'i' as u8, 'g' as u8), FEATURE_MANUAL_ZWJ | FEATURE_HAS_FALLBACK);

    shape_enable_feature(features, DWRITE_MAKE_OPENTYPE_TAG!('r' as u8, 'c' as u8, 'l' as u8, 't' as u8), FEATURE_MANUAL_ZWJ);
    shape_enable_feature(features, DWRITE_MAKE_OPENTYPE_TAG!('c' as u8, 'a' as u8, 'l' as u8, 't' as u8), FEATURE_MANUAL_ZWJ);
    shape_start_next_stage(features, None);

    shape_enable_feature(features, DWRITE_MAKE_OPENTYPE_TAG!('m' as u8, 's' as u8, 'e' as u8, 't' as u8), 0);
}

unsafe extern "C" fn arabic_get_joining_type(ch: UINT) -> u16 {
    return get_table_entry_32(core::ptr::addr_of!(arabic_shaping_table) as *const u16, ch);
}

unsafe extern "C" fn arabic_set_shaping_action(
    context: *mut scriptshaping_context,
    idx: ::core::ffi::c_uint,
    action: arabic_shaping_action,
) {
    (*(*context).glyph_infos.offset(idx as isize)).props &=
        !((0xf << 16) as ::core::ffi::c_uint);
    (*(*context).glyph_infos.offset(idx as isize)).props |=
        ((action as ::core::ffi::c_uint & 0xf) << 16);
}

unsafe extern "C" fn arabic_get_shaping_action(context: *const scriptshaping_context, idx: ::core::ffi::c_uint) -> arabic_shaping_action {
    return (((*(*context).glyph_infos.offset(idx as isize)).props >> 16) & 0xf) as arabic_shaping_action;
}

unsafe extern "C" fn arabic_setup_masks(
    context: *mut scriptshaping_context,
    features: *const shaping_features,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut prev: ::core::ffi::c_uint = !(0);
    let mut state: ::core::ffi::c_uint = 0;
    let mut masks: [::core::ffi::c_uint; (NUM_FEATURES + 1) as usize] =
        [0; (NUM_FEATURES + 1) as usize];

    i = 0;
    while i < (*context).glyph_count {
        let mut this_type: ::core::ffi::c_ushort =
            arabic_get_joining_type((*(*context).glyph_infos.add(i as usize)).codepoint as UINT);
        let mut entry: *const arabic_state_table_entry = core::ptr::null();

        if this_type as ::core::ffi::c_int == JOINING_TYPE_T as ::core::ffi::c_int {
            arabic_set_shaping_action(context, i, (NONE) as arabic_shaping_action);
            i = i.wrapping_add(1);
            continue;
        }

        entry = (&raw const arabic_state_table as *const arabic_state_table_entry)
            .add(state as usize * 6 + this_type as usize);

        if (*entry).prev_action as ::core::ffi::c_int != NONE as ::core::ffi::c_int
            && prev != !(0)
        {
            arabic_set_shaping_action(context, prev, (*entry).prev_action as arabic_shaping_action);
        }

        arabic_set_shaping_action(context, i, (*entry).curr_action as arabic_shaping_action);

        prev = i;
        state = (*entry).next_state as ::core::ffi::c_uint;

        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (NUM_FEATURES) as u32 {
        masks[i as usize] = shape_get_feature_1_mask(features, arabic_features[i as usize]);
        i = i.wrapping_add(1);
    }
    masks[NONE as usize] = 0;

    /* Unaffected glyphs get action NONE with zero mask. */
    i = 0;
    while i < (*context).glyph_count {
        let mut action: arabic_shaping_action = arabic_get_shaping_action(context, i);
        if action as ::core::ffi::c_uint != NONE as ::core::ffi::c_uint {
            opentype_layout_unsafe_to_break(context, i, i + 1);
        }
        (*(*context).glyph_infos.add(i as usize)).mask |= masks[action as usize];
        i = i.wrapping_add(1);
    }
}
