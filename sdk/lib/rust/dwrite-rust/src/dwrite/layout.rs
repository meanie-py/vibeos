use crate::dwrite::analyzer::create_matching_font;
use crate::dwrite::analyzer::debugstr_sa_script;
use crate::dwrite::font::dwrite_fontface_get_glyph_bbox;
use crate::dwrite::format::format_get_font_axisvalues;
use crate::dwrite::format::format_get_fontfallback;
use crate::dwrite::format::format_set_flowdirection;
use crate::dwrite::format::format_set_font_axisvalues;
use crate::dwrite::format::format_set_fontfallback;
use crate::dwrite::format::format_set_linespacing;
use crate::dwrite::format::format_set_optical_alignment;
use crate::dwrite::format::format_set_paralignment;
use crate::dwrite::format::format_set_readingdirection;
use crate::dwrite::format::format_set_textalignment;
use crate::dwrite::format::format_set_trimming;
use crate::dwrite::format::format_set_vertical_orientation;
use crate::dwrite::format::format_set_wordwrapping;
use crate::dwrite::analyzer::get_text_analyzer;
use crate::dwrite::analyzer::lb_is_newline_char;
use crate::dwrite::format::release_format_data;
use crate::dwrite::format::unsafe_impl_from_IDWriteTextFormat;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_69BE2E3F4A5C: [u16; 7] = [0x0054u16, 0x0061, 0x0068, 0x006F, 0x006D, 0x0061, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut identity: DWRITE_MATRIX = DWRITE_MATRIX {
    m11: 1.0f32,
    m12: 0.0f32,
    m21: 0.0f32,
    m22: 1.0f32,
    dx: 0.0f32,
    dy: 0.0f32,
};

pub const LAYOUT_RANGE_ATTR_WEIGHT: i32 = 0;
pub const LAYOUT_RANGE_ATTR_STYLE: i32 = 1;
pub const LAYOUT_RANGE_ATTR_STRETCH: i32 = 2;
pub const LAYOUT_RANGE_ATTR_FONTSIZE: i32 = 3;
pub const LAYOUT_RANGE_ATTR_EFFECT: i32 = 4;
pub const LAYOUT_RANGE_ATTR_INLINE: i32 = 5;
pub const LAYOUT_RANGE_ATTR_UNDERLINE: i32 = 6;
pub const LAYOUT_RANGE_ATTR_STRIKETHROUGH: i32 = 7;
pub const LAYOUT_RANGE_ATTR_PAIR_KERNING: i32 = 8;
pub const LAYOUT_RANGE_ATTR_FONTCOLL: i32 = 9;
pub const LAYOUT_RANGE_ATTR_LOCALE: i32 = 10;
pub const LAYOUT_RANGE_ATTR_FONTFAMILY: i32 = 11;
pub const LAYOUT_RANGE_ATTR_SPACING: i32 = 12;
pub const LAYOUT_RANGE_ATTR_TYPOGRAPHY: i32 = 13;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range_attr_value_u_spacing {
    pub leading: FLOAT,
    pub trailing: FLOAT,
    pub min_advance: FLOAT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union layout_range_attr_value_u {
    pub weight: DWRITE_FONT_WEIGHT,
    pub style: DWRITE_FONT_STYLE,
    pub stretch: DWRITE_FONT_STRETCH,
    pub fontsize: FLOAT,
    pub object: *mut IDWriteInlineObject,
    pub effect: *mut IUnknown,
    pub underline: BOOL,
    pub strikethrough: BOOL,
    pub pair_kerning: BOOL,
    pub collection: *mut IDWriteFontCollection,
    pub locale: *const WCHAR,
    pub fontfamily: *const WCHAR,
    pub spacing: layout_range_attr_value_u_spacing,
    pub typography: *mut IDWriteTypography,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range_attr_value {
    pub range: DWRITE_TEXT_RANGE,
    pub u: layout_range_attr_value_u,
}

pub const LAYOUT_RANGE_REGULAR: i32 = 0;
pub const LAYOUT_RANGE_UNDERLINE: i32 = 1;
pub const LAYOUT_RANGE_STRIKETHROUGH: i32 = 2;
pub const LAYOUT_RANGE_EFFECT: i32 = 3;
pub const LAYOUT_RANGE_SPACING: i32 = 4;
pub const LAYOUT_RANGE_TYPOGRAPHY: i32 = 5;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range_header {
    pub entry: list,
    pub kind: i32,
    pub range: DWRITE_TEXT_RANGE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range {
    pub h: layout_range_header,
    pub weight: DWRITE_FONT_WEIGHT,
    pub style: DWRITE_FONT_STYLE,
    pub fontsize: FLOAT,
    pub stretch: DWRITE_FONT_STRETCH,
    pub object: *mut IDWriteInlineObject,
    pub pair_kerning: BOOL,
    pub collection: *mut IDWriteFontCollection,
    pub locale: [WCHAR; LOCALE_NAME_MAX_LENGTH as usize],
    pub fontfamily: *mut WCHAR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range_bool {
    pub h: layout_range_header,
    pub value: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range_iface {
    pub h: layout_range_header,
    pub iface: *mut IUnknown,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_range_spacing {
    pub h: layout_range_header,
    pub leading: FLOAT,
    pub trailing: FLOAT,
    pub min_advance: FLOAT,
}

pub const LAYOUT_RUN_REGULAR: i32 = 0;
pub const LAYOUT_RUN_INLINE: i32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct inline_object_run {
    pub object: *mut IDWriteInlineObject,
    pub length: UINT16,
    pub bidi_level: UINT8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct regular_layout_run {
    pub descr: DWRITE_GLYPH_RUN_DESCRIPTION,
    pub run: DWRITE_GLYPH_RUN,
    pub sa: DWRITE_SCRIPT_ANALYSIS,
    pub glyphs: *mut UINT16,
    pub clustermap: *mut UINT16,
    pub advances: *mut FLOAT,
    pub offsets: *mut DWRITE_GLYPH_OFFSET,
    /* actual glyph count after shaping, not necessarily the same as reported to Draw() */
    pub glyphcount: UINT32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union layout_run_u {
    pub object: inline_object_run,
    pub regular: regular_layout_run,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_run {
    pub entry: list,
    pub kind: i32,
    pub u: layout_run_u,
    pub baseline: f32,
    pub height: f32,
    /* run text position in range [0, layout-text-length) */
    pub start_position: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_effective_run {
    pub draw_entry: list,
    pub line_entry: list,
    pub entry: list,

    /* Common fields */
    pub first_cluster: UINT32,
    pub start_position: UINT32,
    pub length: UINT32,
    pub effect: *mut IUnknown,
    pub origin: D2D1_POINT_2F,
    pub align_dx: f32,
    pub width: f32,
    pub left: f32,
    pub line: *mut layout_line,
    pub bidi_level: UINT8,
    pub trimming: bool,

    /* Text run fields */
    pub run: *const layout_run,
    pub start: UINT32,
    pub glyphcount: UINT32,
    pub clustermap: *mut UINT16,
    pub underlined: bool,
    pub bbox: D2D1_RECT_F,

    /* Inline object fields */
    pub object: *mut IDWriteInlineObject,
    pub baseline: f32,
    pub is_sideways: bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_underline {
    pub entry: list,
    pub run: *const layout_effective_run,
    pub u: DWRITE_UNDERLINE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_strikethrough {
    pub entry: list,
    pub run: *const layout_effective_run,
    pub s: DWRITE_STRIKETHROUGH,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_cluster {
    /* link to nominal run this cluster belongs to */
    pub run: *const layout_run,
    /* relative to run, first cluster has 0 position */
    pub position: UINT32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_line_bidi {
    pub mask_or: UINT8,
    pub mask_and: UINT8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_line {
    /* Link in layout list. */
    pub entry: list,
    /* Runs for this line, used mainly for reordering. */
    pub runs: list,
    /* height based on content */
    pub height: f32,
    /* baseline based on content */
    pub baseline: f32,
    pub metrics: DWRITE_LINE_METRICS1,
    pub bidi: layout_line_bidi,
}

pub const RECOMPUTE_CLUSTERS: i32 = 1 << 0;
pub const RECOMPUTE_MINIMAL_WIDTH: i32 = 1 << 1;
pub const RECOMPUTE_LINES: i32 = 1 << 2;
pub const RECOMPUTE_OVERHANGS: i32 = 1 << 3;
pub const RECOMPUTE_LINES_AND_OVERHANGS: i32 = RECOMPUTE_LINES | RECOMPUTE_OVERHANGS;
pub const RECOMPUTE_EVERYTHING: i32 = 0xffff;

pub const SCRIPT_ID_MASK: u32 = 0x7fff;

pub const SCRIPT_NO_VISUAL: u32 = 0x8000;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_scripts_range {
    pub start: UINT32,
    pub end: UINT32,
    pub script: UINT16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_scripts {
    pub ranges: *mut layout_scripts_range,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_bidi_levels_range {
    pub start: UINT32,
    pub end: UINT32,
    pub level: UINT8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_bidi_levels {
    pub ranges: *mut layout_bidi_levels_range,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_textlayout_text_source {
    pub offset: u32,
    pub length: u32,
    pub scripts: layout_scripts,
    pub levels: layout_bidi_levels,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_textlayout {
    pub IDWriteTextLayout4_iface: IDWriteTextLayout4,
    pub IDWriteTextFormat3_iface: IDWriteTextFormat3,
    pub IDWriteTextAnalysisSink1_iface: IDWriteTextAnalysisSink1,
    pub IDWriteTextAnalysisSource1_iface: IDWriteTextAnalysisSource1,
    pub refcount: LONG,

    pub factory: *mut IDWriteFactory7,
    pub system_collection: *mut IDWriteFontCollection,

    pub text: *mut WCHAR,
    pub length: UINT32,

    pub text_source: dwrite_textlayout_text_source,

    pub format: dwrite_textformat_data,
    pub strike_ranges: list,
    pub underline_ranges: list,
    pub typographies: list,
    pub effects: list,
    pub spacing: list,
    pub ranges: list,
    pub runs: list,
    /* Lists ready to use with text renderer callbacks. */
    pub text_runs: list,
    pub inlineobjects: list,
    pub underlines: list,
    pub strikethrough: list,
    /* Combined list of textual runs and inline objects */
    pub effective_runs: list,
    pub recompute: USHORT,

    pub nominal_breakpoints: *mut DWRITE_LINE_BREAKPOINT,
    pub actual_breakpoints: *mut DWRITE_LINE_BREAKPOINT,

    pub clusters: *mut layout_cluster,
    pub clustermetrics: *mut DWRITE_CLUSTER_METRICS,
    pub cluster_count: UINT32,
    pub minwidth: FLOAT,

    pub lines: list,
    pub metrics: DWRITE_TEXT_METRICS1,
    pub overhangs: DWRITE_OVERHANG_METRICS,

    pub measuringmode: DWRITE_MEASURING_MODE,

    /* gdi-compatible layout specifics */
    pub ppdip: FLOAT,
    pub transform: DWRITE_MATRIX,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_typography {
    pub IDWriteTypography_iface: IDWriteTypography,
    pub refcount: LONG,

    pub features: *mut DWRITE_FONT_FEATURE,
    pub capacity: usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct itemization_context_level {
    pub value: UINT8,
    pub index: u32,
    pub end: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct itemization_context_script {
    pub script: UINT16,
    pub index: u32,
    pub end: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct itemization_context_range {
    pub value: *mut layout_range,
    pub end: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct itemization_context {
    pub layout: *mut dwrite_textlayout,
    pub run_start: u32,
    pub run_end: u32,

    pub level: itemization_context_level,
    pub script: itemization_context_script,
    pub range: itemization_context_range,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct shaping_context_user_features {
    pub features: *mut *mut DWRITE_TYPOGRAPHIC_FEATURES,
    pub range_lengths: *mut u32,
    pub range_count: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct shaping_context {
    pub analyzer: *mut IDWriteTextAnalyzer2,
    pub run: *mut regular_layout_run,
    pub glyph_props: *mut DWRITE_SHAPING_GLYPH_PROPERTIES,
    pub text_props: *mut DWRITE_SHAPING_TEXT_PROPERTIES,

    pub user_features: shaping_context_user_features,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_final_splitting_params {
    pub strikethrough: BOOL,
    pub underline: BOOL,
    pub effect: *mut IUnknown,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct layout_underline_splitting_params {
    /* points to range data, no additional allocation */
    pub locale: *const WCHAR,
    /* does not hold another reference */
    pub effect: *mut IUnknown,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct reorder_entry {
    pub run: *mut layout_effective_run,
    pub next: *mut reorder_entry,
}
unsafe extern "C" fn impl_from_IDWriteTextLayout4(iface: *mut IDWriteTextLayout4) -> *mut dwrite_textlayout {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dwrite_textlayout, IDWriteTextLayout4_iface)) as *mut dwrite_textlayout;
}

unsafe extern "C" fn impl_from_IDWriteTextFormat3(iface: *mut IDWriteTextFormat3) -> *mut dwrite_textlayout {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dwrite_textlayout, IDWriteTextFormat3_iface)) as *mut dwrite_textlayout;
}

unsafe extern "C" fn impl_from_IDWriteTextAnalysisSink1(
    iface: *mut IDWriteTextAnalysisSink1,
) -> *mut dwrite_textlayout {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(dwrite_textlayout, IDWriteTextAnalysisSink1_iface),
    ) as *mut dwrite_textlayout;
}

unsafe extern "C" fn impl_from_IDWriteTextAnalysisSource1(
    iface: *mut IDWriteTextAnalysisSource1,
) -> *mut dwrite_textlayout {
    return CONTAINING_RECORD!(iface, dwrite_textlayout, IDWriteTextAnalysisSource1_iface);
}

unsafe extern "C" fn impl_from_IDWriteTypography(iface: *mut IDWriteTypography) -> *mut dwrite_typography {
    return CONTAINING_RECORD!(iface, dwrite_typography, IDWriteTypography_iface);
}

unsafe extern "C" fn debugstr_rundescr(
    descr: *const DWRITE_GLYPH_RUN_DESCRIPTION,
) -> *const ::core::ffi::c_char {
    return wine_dbg_sprintf(
        b"[%u,%u)\0".as_ptr() as *const ::core::ffi::c_char,
        (*descr).textPosition,
        (*descr).textPosition.wrapping_add((*descr).stringLength),
    );
}

unsafe extern "C" fn is_layout_gdi_compatible(layout: *const dwrite_textlayout) -> BOOL {
    return ((*layout).measuringmode as ::core::ffi::c_uint
        != DWRITE_MEASURING_MODE_NATURAL as ::core::ffi::c_uint) as ::core::ffi::c_int;
}

unsafe extern "C" fn is_run_rtl(run: *const layout_effective_run) -> BOOL {
    return ((*(*run).run).u.regular.run.bidiLevel & 1 as UINT32) as BOOL;
}

unsafe extern "C" fn alloc_layout_run(
    mut kind: layout_run_kind,
    mut start_position: ::core::ffi::c_uint,
    mut run: *mut *mut layout_run,
) -> HRESULT {
    *run = calloc(1, ::core::mem::size_of::<layout_run>()) as *mut layout_run;
    if (*run).is_null() {
        return E_OUTOFMEMORY;
    }
    (**run).kind = (kind) as i32;
    (**run).start_position = start_position;
    return S_OK;
}

unsafe extern "C" fn free_layout_runs(mut layout: *mut dwrite_textlayout) {
    let mut cur: *mut layout_run = ::core::ptr::null_mut::<layout_run>();
    let mut cur2: *mut layout_run = ::core::ptr::null_mut::<layout_run>();
    cur = ((*layout).runs.next as *mut u8)
        .sub(core::mem::offset_of!(layout_run, entry)) as *mut layout_run;
    cur2 = ((*cur).entry.next as *mut u8)
        .sub(core::mem::offset_of!(layout_run, entry)) as *mut layout_run;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).runs) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        if (*cur).kind as ::core::ffi::c_uint
            == LAYOUT_RUN_REGULAR as ::core::ffi::c_uint
        {
            if !(*cur).u.regular.run.fontFace.is_null() {
                IDWriteFontFace_Release((*cur).u.regular.run.fontFace);
            }
            free((*cur).u.regular.glyphs as *mut ::core::ffi::c_void);
            free((*cur).u.regular.clustermap as *mut ::core::ffi::c_void);
            free((*cur).u.regular.advances as *mut ::core::ffi::c_void);
            free((*cur).u.regular.offsets as *mut ::core::ffi::c_void);
        }
        free(cur as *mut ::core::ffi::c_void);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_run, entry)) as *mut layout_run;
    }
}

unsafe extern "C" fn free_layout_effective_runs(layout: *mut dwrite_textlayout) {
    let mut run: *mut layout_effective_run = core::ptr::null_mut();
    let mut next_run: *mut layout_effective_run = core::ptr::null_mut();
    let mut s: *mut layout_strikethrough = core::ptr::null_mut();
    let mut next_s: *mut layout_strikethrough = core::ptr::null_mut();
    let mut line: *mut layout_line = core::ptr::null_mut();
    let mut next_line: *mut layout_line = core::ptr::null_mut();
    let mut u: *mut layout_underline = core::ptr::null_mut();
    let mut next_u: *mut layout_underline = core::ptr::null_mut();

    line = ((*layout).lines.next as *mut u8)
        .sub(core::mem::offset_of!(layout_line, entry)) as *mut layout_line;
    next_line = ((*line).entry.next as *mut u8)
        .sub(core::mem::offset_of!(layout_line, entry)) as *mut layout_line;
    while &raw mut (*line).entry != &raw mut (*layout).lines {
        list_remove(&raw mut (*line).entry);
        free(line as *mut core::ffi::c_void);
        line = next_line;
        next_line = ((*line).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_line, entry)) as *mut layout_line;
    }

    run = ((*layout).effective_runs.next as *mut u8)
        .sub(core::mem::offset_of!(layout_effective_run, entry)) as *mut layout_effective_run;
    next_run = ((*run).entry.next as *mut u8)
        .sub(core::mem::offset_of!(layout_effective_run, entry)) as *mut layout_effective_run;
    while &raw mut (*run).entry != &raw mut (*layout).effective_runs {
        list_remove(&raw mut (*run).entry);
        free((*run).clustermap as *mut core::ffi::c_void);
        free(run as *mut core::ffi::c_void);
        run = next_run;
        next_run = ((*run).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_effective_run, entry)) as *mut layout_effective_run;
    }
    list_init(&raw mut (*layout).text_runs);
    list_init(&raw mut (*layout).inlineobjects);

    u = ((*layout).underlines.next as *mut u8)
        .sub(core::mem::offset_of!(layout_underline, entry)) as *mut layout_underline;
    next_u = ((*u).entry.next as *mut u8)
        .sub(core::mem::offset_of!(layout_underline, entry)) as *mut layout_underline;
    while &raw mut (*u).entry != &raw mut (*layout).underlines {
        list_remove(&raw mut (*u).entry);
        free(u as *mut core::ffi::c_void);
        u = next_u;
        next_u = ((*u).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_underline, entry)) as *mut layout_underline;
    }

    s = ((*layout).strikethrough.next as *mut u8)
        .sub(core::mem::offset_of!(layout_strikethrough, entry)) as *mut layout_strikethrough;
    next_s = ((*s).entry.next as *mut u8)
        .sub(core::mem::offset_of!(layout_strikethrough, entry)) as *mut layout_strikethrough;
    while &raw mut (*s).entry != &raw mut (*layout).strikethrough {
        list_remove(&raw mut (*s).entry);
        free(s as *mut core::ffi::c_void);
        s = next_s;
        next_s = ((*s).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_strikethrough, entry)) as *mut layout_strikethrough;
    }
}

unsafe extern "C" fn override_break_condition(
    mut existingbreak: DWRITE_BREAK_CONDITION,
    mut newbreak: DWRITE_BREAK_CONDITION,
) -> DWRITE_BREAK_CONDITION {
    match existingbreak {
        DWRITE_BREAK_CONDITION_NEUTRAL => {
            return newbreak;
        }
        DWRITE_BREAK_CONDITION_CAN_BREAK => {
            return if newbreak == DWRITE_BREAK_CONDITION_NEUTRAL {
                existingbreak
            } else {
                newbreak
            };
        }
        /* let's keep stronger conditions as is */
        DWRITE_BREAK_CONDITION_MAY_NOT_BREAK | DWRITE_BREAK_CONDITION_MUST_BREAK => {}
        _ => {
            ERR!("unknown break condition %d\n", existingbreak);
        }
    }

    return existingbreak;
}

unsafe extern "C" fn layout_update_breakpoints_range(
    layout: *mut dwrite_textlayout,
    object: *mut IDWriteInlineObject,
    start: UINT32,
    length: UINT32,
) -> HRESULT {
    let mut before: DWRITE_BREAK_CONDITION = DWRITE_BREAK_CONDITION_NEUTRAL;
    let mut after: DWRITE_BREAK_CONDITION = DWRITE_BREAK_CONDITION_NEUTRAL;

    if (IDWriteInlineObject_GetBreakConditions(
        object,
        core::ptr::addr_of_mut!(before),
        core::ptr::addr_of_mut!(after),
    )) < 0
    {
        before = DWRITE_BREAK_CONDITION_NEUTRAL;
        after = before;
    }

    if (*layout).actual_breakpoints.is_null() {
        (*layout).actual_breakpoints = calloc(
            (*layout).length as usize,
            core::mem::size_of::<DWRITE_LINE_BREAKPOINT>() as usize,
        ) as *mut DWRITE_LINE_BREAKPOINT;
        if (*layout).actual_breakpoints.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*layout).actual_breakpoints as *mut core::ffi::c_void,
            (*layout).nominal_breakpoints as *const core::ffi::c_void,
            core::mem::size_of::<DWRITE_LINE_BREAKPOINT>().wrapping_mul((*layout).length as usize),
        );
    }

    let mut i: UINT32 = start;
    while i < length.wrapping_add(start) {
        /* For the first codepoint check if there's anything before it and update accordingly */
        if i == start {
            if i > 0 {
                let rhs = {
                    let p = (*layout)
                        .actual_breakpoints
                        .offset(i.wrapping_sub(1) as isize);
                    (*p).set_breakConditionAfter(override_break_condition(
                        (*(*layout)
                            .actual_breakpoints
                            .offset(i.wrapping_sub(1) as isize))
                        .breakConditionAfter() as DWRITE_BREAK_CONDITION,
                        before,
                    ) as UINT8);
                    (*p).breakConditionAfter()
                } as UINT8;
                (*(*layout).actual_breakpoints.offset(i as isize)).set_breakConditionBefore(rhs);
            } else {
                (*(*layout).actual_breakpoints.offset(i as isize))
                    .set_breakConditionBefore(before as UINT8);
            }
            (*(*layout).actual_breakpoints.offset(i as isize))
                .set_breakConditionAfter(DWRITE_BREAK_CONDITION_MAY_NOT_BREAK as UINT8);
        }
        /* similar check for the last codepoint */
        else if i == start.wrapping_add(length).wrapping_sub(1) {
            if i == (*layout).length.wrapping_sub(1) {
                (*(*layout).actual_breakpoints.offset(i as isize))
                    .set_breakConditionAfter(after as UINT8);
            } else {
                let rhs_0 = {
                    let p = (*layout)
                        .actual_breakpoints
                        .offset(i.wrapping_add(1) as isize);
                    (*p).set_breakConditionBefore(override_break_condition(
                        (*(*layout)
                            .actual_breakpoints
                            .offset(i.wrapping_add(1) as isize))
                        .breakConditionBefore() as DWRITE_BREAK_CONDITION,
                        after,
                    ) as UINT8);
                    (*p).breakConditionBefore()
                } as UINT8;
                (*(*layout).actual_breakpoints.offset(i as isize)).set_breakConditionAfter(rhs_0);
            }
            (*(*layout).actual_breakpoints.offset(i as isize))
                .set_breakConditionBefore(DWRITE_BREAK_CONDITION_MAY_NOT_BREAK as UINT8);
        }
        /* for all positions within a range disable breaks */
        else {
            (*(*layout).actual_breakpoints.offset(i as isize))
                .set_breakConditionBefore(DWRITE_BREAK_CONDITION_MAY_NOT_BREAK as UINT8);
            (*(*layout).actual_breakpoints.offset(i as isize))
                .set_breakConditionAfter(DWRITE_BREAK_CONDITION_MAY_NOT_BREAK as UINT8);
        }

        (*(*layout).actual_breakpoints.offset(i as isize))
            .set_isSoftHyphen(0 as UINT8);

        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn get_layout_range_by_pos(
    layout: *const dwrite_textlayout,
    pos: UINT32,
) -> *mut layout_range {
    let mut cur: *mut layout_range;
    cur = ((*layout).ranges.next as *mut u8).offset(
        -(core::mem::offset_of!(layout_range, h.entry) as isize),
    ) as *mut layout_range;
    while &raw mut (*cur).h.entry != &raw const (*layout).ranges as *mut list {
        let r: *mut DWRITE_TEXT_RANGE = &raw mut (*cur).h.range;
        if (*r).startPosition <= pos && pos < (*r).startPosition.wrapping_add((*r).length) {
            return cur;
        }
        cur = ((*cur).h.entry.next as *mut u8).offset(
            -(core::mem::offset_of!(layout_range, h.entry) as isize),
        ) as *mut layout_range;
    }
    return core::ptr::null_mut::<layout_range>();
}

unsafe extern "C" fn get_layout_range_header_by_pos(
    ranges: *const list,
    pos: UINT32,
) -> *mut layout_range_header {
    let mut cur: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    cur = ((*ranges).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry) as isize),
    ) as *mut layout_range_header;
    while &raw mut (*cur).entry != ranges as *mut list {
        let r: *mut DWRITE_TEXT_RANGE = &raw mut (*cur).range;
        if (*r).startPosition <= pos && pos < (*r).startPosition.wrapping_add((*r).length) {
            return cur;
        }
        cur = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry) as isize),
        ) as *mut layout_range_header;
    }
    return ::core::ptr::null_mut::<layout_range_header>();
}

unsafe extern "C" fn get_effective_breakpoint(
    layout: *const dwrite_textlayout,
    pos: UINT32,
) -> DWRITE_LINE_BREAKPOINT {
    if !(*layout).actual_breakpoints.is_null() {
        return *(*layout).actual_breakpoints.offset(pos as isize);
    }
    return *(*layout).nominal_breakpoints.offset(pos as isize);
}

unsafe extern "C" fn init_cluster_metrics(
    layout: *const dwrite_textlayout,
    run: *const regular_layout_run,
    start_glyph: UINT16,
    stop_glyph: UINT16,
    stop_position: UINT32,
    length: UINT16,
    metrics: *mut DWRITE_CLUSTER_METRICS,
) {
    let mut breakcondition: UINT8 = 0;
    let mut position: UINT32 = 0;
    let mut j: UINT16 = 0;

    (*metrics).width = 0.0f32 as FLOAT;
    if (*run).run.glyphCount != 0 {
        j = start_glyph;
        while (j as ::core::ffi::c_int) < stop_glyph as ::core::ffi::c_int {
            (*metrics).width += *(*run).run.glyphAdvances.offset(j as isize);
            j = j.wrapping_add(1);
        }
    }
    (*metrics).length = length;

    position = (*run).descr.textPosition.wrapping_add(stop_position);
    if stop_glyph as UINT32 == (*run).glyphcount {
        breakcondition = get_effective_breakpoint(layout, position).breakConditionAfter();
    } else {
        breakcondition = get_effective_breakpoint(layout, position).breakConditionBefore();
        if stop_position != 0 {
            position = position.wrapping_sub(1 as UINT32);
        }
    }

    (*metrics).set_canWrapLineAfter(
        (breakcondition as ::core::ffi::c_int == DWRITE_BREAK_CONDITION_CAN_BREAK as ::core::ffi::c_int
            || breakcondition as ::core::ffi::c_int == DWRITE_BREAK_CONDITION_MUST_BREAK as ::core::ffi::c_int)
            as ::core::ffi::c_int as UINT16 as UINT16,
    );

    if (*metrics).length as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        let mut bp: DWRITE_LINE_BREAKPOINT = get_effective_breakpoint(layout, position);
        (*metrics).set_isWhitespace(bp.isWhitespace() as UINT16 as UINT16);
        (*metrics).set_isNewline(
            ((*metrics).canWrapLineAfter() as ::core::ffi::c_int != 0
                && lb_is_newline_char(*(*layout).text.offset(position as isize)) != 0)
                as ::core::ffi::c_int as UINT16 as UINT16,
        );
        (*metrics).set_isSoftHyphen(bp.isSoftHyphen() as UINT16 as UINT16);
    } else {
        (*metrics).set_isWhitespace(0 as UINT16 as UINT16);
        (*metrics).set_isNewline(0 as UINT16 as UINT16);
        (*metrics).set_isSoftHyphen(0 as UINT16 as UINT16);
    }
    (*metrics).set_isRightToLeft(
        ((*run).run.bidiLevel & 1 as UINT32) as UINT16 as UINT16,
    );
    (*metrics).set_padding(0 as UINT16 as UINT16);
}

unsafe extern "C" fn layout_set_cluster_metrics(layout: *mut dwrite_textlayout, r: *const layout_run, cluster: *mut UINT32) {
    let mut metrics: *mut DWRITE_CLUSTER_METRICS = (*layout).clustermetrics.offset(*cluster as isize);
    let mut c: *mut layout_cluster = (*layout).clusters.offset(*cluster as isize);
    let run: *const regular_layout_run = core::ptr::addr_of!((*r).u.regular);
    let mut i: UINT32 = 0;
    let mut start: UINT32 = 0;

    assert!((*r).kind == LAYOUT_RUN_REGULAR);

    i = 0;
    while i < (*run).descr.stringLength {
        let end: BOOL = (i == (*run).descr.stringLength.wrapping_sub(1)) as BOOL;

        if *(*run).descr.clusterMap.offset(start as isize) != *(*run).descr.clusterMap.offset(i as isize) {
            init_cluster_metrics(
                layout,
                run,
                *(*run).descr.clusterMap.offset(start as isize),
                *(*run).descr.clusterMap.offset(i as isize),
                i,
                i.wrapping_sub(start) as UINT16,
                metrics,
            );
            (*c).position = start;
            (*c).run = r;

            *cluster = (*cluster).wrapping_add(1);
            metrics = metrics.offset(1);
            c = c.offset(1);
            start = i;
        }

        if end != 0 {
            init_cluster_metrics(
                layout,
                run,
                *(*run).descr.clusterMap.offset(start as isize),
                (*run).glyphcount as UINT16,
                i,
                i.wrapping_sub(start).wrapping_add(1) as UINT16,
                metrics,
            );
            (*c).position = start;
            (*c).run = r;

            *cluster = (*cluster).wrapping_add(1);
            return;
        }

        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn layout_get_font_metrics(
    layout: *const dwrite_textlayout,
    fontface: *mut IDWriteFontFace,
    emsize: f32,
    fontmetrics: *mut DWRITE_FONT_METRICS,
) {
    if is_layout_gdi_compatible(layout) != 0 {
        let mut hr: HRESULT = IDWriteFontFace_GetGdiCompatibleMetrics(
            fontface,
            emsize as FLOAT,
            (*layout).ppdip,
            &raw const (*layout).transform,
            fontmetrics,
        );
        if ((hr) < 0) {
            WARN!("failed to get compat metrics, 0x%08lx\n", hr);
        }
    } else {
        IDWriteFontFace_GetMetrics(fontface, fontmetrics);
    }
}

unsafe extern "C" fn layout_get_font_height(emsize: FLOAT, fontmetrics: *const DWRITE_FONT_METRICS, baseline: *mut FLOAT, height: *mut FLOAT) {
    *baseline = (((*fontmetrics).ascent as i32 + (*fontmetrics).lineGap as i32) as FLOAT * emsize as FLOAT / (*fontmetrics).designUnitsPerEm as FLOAT) as FLOAT;
    *height = (((*fontmetrics).ascent as i32 + (*fontmetrics).descent as i32 + (*fontmetrics).lineGap as i32) as FLOAT * emsize as FLOAT / (*fontmetrics).designUnitsPerEm as FLOAT) as FLOAT;
}

unsafe extern "C" fn layout_initialize_text_source(layout: *mut dwrite_textlayout, offset: UINT32, length: UINT32) {
    memset(core::ptr::addr_of_mut!((*layout).text_source) as *mut core::ffi::c_void, 0, core::mem::size_of::<dwrite_textlayout_text_source>());
    (*layout).text_source.offset = offset;
    (*layout).text_source.length = length;
}

unsafe extern "C" fn layout_cleanup_text_source(mut layout: *mut dwrite_textlayout) {
    free((*layout).text_source.scripts.ranges as *mut core::ffi::c_void);
    free((*layout).text_source.levels.ranges as *mut core::ffi::c_void);
    memset(
        core::ptr::addr_of_mut!((*layout).text_source) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<dwrite_textlayout_text_source>(),
    );
}

unsafe extern "C" fn layout_itemize_next_level(context: *mut itemization_context) {
    let layout: *const dwrite_textlayout = (*context).layout;
    let index: ::core::ffi::c_uint = (*context).level.index;
    (*context).level.index = (*context).level.index.wrapping_add(1);

    (*context).level.value = (*(*layout).text_source.levels.ranges.offset(index as isize)).level;
    (*context).level.end = (*(*layout).text_source.levels.ranges.offset(index as isize)).end;
}

unsafe extern "C" fn layout_itemize_next_script(context: *mut itemization_context) {
    let layout: *const dwrite_textlayout = (*context).layout;
    let index: ::core::ffi::c_uint = (*context).script.index;
    (*context).script.index = (*context).script.index.wrapping_add(1);

    (*context).script.script =
        (*(*layout).text_source.scripts.ranges.offset(index as isize)).script;
    (*context).script.end =
        (*(*layout).text_source.scripts.ranges.offset(index as isize)).end as ::core::ffi::c_uint;
}

unsafe extern "C" fn layout_itemize_next_range(context: *mut itemization_context) {
    let layout: *const dwrite_textlayout = (*context).layout;
    let entry: *mut ::core::ffi::c_void = if !(*context).range.value.is_null() {
        list_next(
            &raw const (*layout).ranges,
            &raw mut (*(*context).range.value).h.entry,
        ) as *mut ::core::ffi::c_void
    } else {
        list_head(&raw const (*layout).ranges) as *mut ::core::ffi::c_void
    };
    (*context).range.value = (entry as *mut ::core::ffi::c_char)
        .offset(-(core::mem::offset_of!(layout_range, h.entry)
            as ::core::ffi::c_ulonglong as isize))
        as *mut layout_range;
    let range_end: ::core::ffi::c_uint = (*(*context).range.value)
        .h
        .range
        .startPosition
        .wrapping_add((*(*context).range.value).h.range.length);
    (*context).range.end = (if (*(*context).layout).length < range_end {
        (*(*context).layout).length
    } else {
        range_end
    }) as ::core::ffi::c_uint;
}

unsafe extern "C" fn layout_itemize_set_run_end(context: *mut itemization_context) {
    if !(*(*context).range.value).object.is_null() {
        (*context).run_end = (*context).range.end;
    } else {
        (*context).run_end = (*context).level.end;
        (*context).run_end = min!((*context).run_end, (*context).script.end);
        (*context).run_end = min!((*context).run_end, (*context).range.end);
    }
}

unsafe extern "C" fn layout_itemize_context_init(
    mut layout: *mut dwrite_textlayout,
    mut context: *mut itemization_context,
) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<itemization_context>(),
    );

    (*context).layout = layout;
    layout_itemize_next_level(context);
    layout_itemize_next_script(context);
    layout_itemize_next_range(context);
    layout_itemize_set_run_end(context);
}

unsafe extern "C" fn layout_itemize_get_next(context: *mut itemization_context) -> bool {
    if (*context).run_end == (*(*context).layout).length {
        return false;
    }
    (*context).run_start = (*context).run_end;
    while (*context).level.end <= (*context).run_end {
        layout_itemize_next_level(context);
    }
    while (*context).script.end <= (*context).run_end {
        layout_itemize_next_script(context);
    }
    if (*context).run_end == (*context).range.end {
        layout_itemize_next_range(context);
    }
    layout_itemize_set_run_end(context);
    return true;
}

unsafe extern "C" fn layout_itemize_add_run(mut context: *mut itemization_context) -> HRESULT {
    let mut length: UINT32 =
        ((*context).run_end as UINT32).wrapping_sub((*context).run_start as UINT32);
    let mut run: *mut layout_run = core::ptr::null_mut::<layout_run>();
    let mut hr: HRESULT = 0;
    hr = alloc_layout_run(
        (if !(*(*context).range.value).object.is_null() {
            LAYOUT_RUN_INLINE as ::core::ffi::c_int
        } else {
            LAYOUT_RUN_REGULAR as ::core::ffi::c_int
        }) as layout_run_kind,
        (*context).run_start,
        &raw mut run,
    );
    if hr < 0 as HRESULT {
        return hr;
    }
    if !(*(*context).range.value).object.is_null() {
        hr = layout_update_breakpoints_range(
            (*context).layout,
            (*(*context).range.value).object,
            (*context).run_start as UINT32,
            length,
        );
        if hr < 0 as HRESULT {
            free(run as *mut ::core::ffi::c_void);
            return hr;
        }
        (*run).u.object.object = (*(*context).range.value).object;
        (*run).u.object.length = length as UINT16;
        (*run).u.object.bidi_level = (*context).level.value;
    } else {
        (*run).u.regular.descr.string = (*(*context).layout)
            .text
            .offset((*context).run_start as isize)
            as *mut WCHAR;
        (*run).u.regular.descr.stringLength = length;
        (*run).u.regular.descr.textPosition = (*context).run_start as UINT32;
        (*run).u.regular.sa.script =
            (((*context).script.script as ::core::ffi::c_int) & (SCRIPT_ID_MASK as i32)) as UINT16;
        (*run).u.regular.sa.shapes =
            (if (*context).script.script as ::core::ffi::c_int & (SCRIPT_NO_VISUAL as i32) != 0 {
                DWRITE_SCRIPT_SHAPES_NO_VISUAL as ::core::ffi::c_int
            } else {
                DWRITE_SCRIPT_SHAPES_DEFAULT as ::core::ffi::c_int
            }) as DWRITE_SCRIPT_SHAPES;
        (*run).u.regular.run.bidiLevel = (*context).level.value as UINT32;
    }
    list_add_tail(&raw mut (*(*context).layout).runs, &raw mut (*run).entry);
    return hr;
}

unsafe extern "C" fn layout_itemize(layout: *mut dwrite_textlayout) -> HRESULT {
    let mut context: itemization_context = core::mem::zeroed();
    let mut analyzer: *mut IDWriteTextAnalyzer2 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*layout).length == 0 {
        return S_OK;
    }

    analyzer = get_text_analyzer();

    layout_initialize_text_source(layout, 0, (*layout).length);

    hr = IDWriteTextAnalyzer2_AnalyzeScript(
        analyzer,
        core::ptr::addr_of_mut!((*layout).IDWriteTextAnalysisSource1_iface) as *mut IDWriteTextAnalysisSource,
        0,
        (*layout).length,
        core::ptr::addr_of_mut!((*layout).IDWriteTextAnalysisSink1_iface) as *mut IDWriteTextAnalysisSink,
    );
    if hr >= 0 {
        hr = IDWriteTextAnalyzer2_AnalyzeBidi(
            analyzer,
            core::ptr::addr_of_mut!((*layout).IDWriteTextAnalysisSource1_iface) as *mut IDWriteTextAnalysisSource,
            0,
            (*layout).length,
            core::ptr::addr_of_mut!((*layout).IDWriteTextAnalysisSink1_iface) as *mut IDWriteTextAnalysisSink,
        );
    }

    if hr < 0 {
        layout_cleanup_text_source(layout);
        return hr;
    }

    layout_itemize_context_init(layout, core::ptr::addr_of_mut!(context));
    loop {
        hr = layout_itemize_add_run(core::ptr::addr_of_mut!(context));
        if !(hr == S_OK && layout_itemize_get_next(core::ptr::addr_of_mut!(context))) {
            break;
        }
    }

    layout_cleanup_text_source(layout);
    return hr;
}

unsafe extern "C" fn layout_map_run_characters(
    mut layout: *mut dwrite_textlayout,
    mut r: *mut layout_run,
    mut fallback: *mut IDWriteFontFallback,
    mut remaining: *mut *mut layout_run,
) -> HRESULT {
    let mut run: *mut regular_layout_run = &raw mut (*r).u.regular;
    let mut collection: *mut IDWriteFontCollection = core::ptr::null_mut::<IDWriteFontCollection>();
    let mut range: *mut layout_range = core::ptr::null_mut::<layout_range>();
    let mut length: u32;
    let mut hr: HRESULT = S_OK;

    *remaining = core::ptr::null_mut::<layout_run>();

    range = get_layout_range_by_pos(layout, (*run).descr.textPosition);
    collection = if !(*range).collection.is_null() {
        (*range).collection
    } else {
        (*layout).system_collection
    };

    length = (*run).descr.stringLength;

    while length != 0 {
        let mut mapped_length: u32 = 0;
        let mut font: *mut IDWriteFont = core::ptr::null_mut::<IDWriteFont>();
        let mut scale: f32 = 0.0f32;

        run = &raw mut (*r).u.regular;

        layout_initialize_text_source(layout, (*run).descr.textPosition, (*run).descr.stringLength);
        hr = IDWriteFontFallback_MapCharacters(
            fallback,
            &raw mut (*layout).IDWriteTextAnalysisSource1_iface as *mut IDWriteTextAnalysisSource,
            0,
            (*run).descr.stringLength,
            collection,
            (*range).fontfamily,
            (*range).weight,
            (*range).style,
            (*range).stretch,
            &raw mut mapped_length,
            &raw mut font,
            &raw mut scale,
        );
        if hr < 0 {
            WARN!(
                "%s: failed to map family %s, collection %p, hr %#lx.\n",
                debugstr_rundescr(&raw mut (*run).descr),
                debugstr_w((*range).fontfamily),
                collection,
                hr
            );
            return hr;
        }

        if font.is_null() {
            *remaining = r;
            return S_OK;
        }

        hr = IDWriteFont_CreateFontFace(font, &raw mut (*run).run.fontFace);
        IDWriteFont_Release(font);
        if hr < 0 {
            WARN!("Failed to create a font face, hr %#lx.\n", hr);
            return hr;
        }

        (*run).run.fontEmSize = ((*range).fontsize * scale) as f32;

        if mapped_length < length {
            let mut nextrun: *mut regular_layout_run = core::ptr::null_mut::<regular_layout_run>();
            let mut nextr: *mut layout_run = core::ptr::null_mut::<layout_run>();

            /* Keep mapped part for current run, add another run for the rest. */
            hr = alloc_layout_run(
                (LAYOUT_RUN_REGULAR) as layout_run_kind,
                0,
                &raw mut nextr,
            );
            if hr < 0 {
                return hr;
            }

            *nextr = *r;
            (*nextr).start_position = (*run).descr.textPosition.wrapping_add(mapped_length);
            nextrun = &raw mut (*nextr).u.regular;
            (*nextrun).run.fontFace = core::ptr::null_mut::<IDWriteFontFace>();
            (*nextrun).descr.textPosition = (*nextr).start_position;
            (*nextrun).descr.stringLength = (*run).descr.stringLength.wrapping_sub(mapped_length);
            (*nextrun).descr.string = (*layout)
                .text
                .offset((*nextrun).descr.textPosition as isize);
            (*run).descr.stringLength = mapped_length;
            list_add_after(&raw mut (*r).entry, &raw mut (*nextr).entry);
            r = nextr;
        }

        length = length.wrapping_sub(min!(length, mapped_length));
    }

    return hr;
}

unsafe extern "C" fn layout_run_get_last_resort_font(layout: *const dwrite_textlayout, range: *const layout_range, fontface: *mut *mut IDWriteFontFace, size: *mut FLOAT) -> HRESULT {
    let mut font: *mut IDWriteFont = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (create_matching_font((*range).collection, (*range).fontfamily, (*range).weight, (*range).style,
            (*range).stretch, &raw const IID_IDWriteFont3, &raw mut font as *mut *mut core::ffi::c_void)) < 0
    {
        hr = create_matching_font((*layout).system_collection, RUSTCONV_WSTR_69BE2E3F4A5C.as_ptr() as *const WCHAR, (*range).weight, (*range).style,
                (*range).stretch, &raw const IID_IDWriteFont3, &raw mut font as *mut *mut core::ffi::c_void);
        if hr < 0
        {
            WARN!("Failed to create last resort font, hr %#lx.\n", hr);
            return hr;
        }
    }

    hr = IDWriteFont_CreateFontFace(font, fontface);
    IDWriteFont_Release(font);
    if hr < 0
    {
        WARN!("Failed to create last resort font face, hr %#lx.\n", hr);
        return hr;
    }

    *size = (*range).fontsize;

    return hr;
}

unsafe extern "C" fn layout_resolve_fonts(mut layout: *mut dwrite_textlayout) -> HRESULT {
    let mut system_fallback: *mut IDWriteFontFallback = ::core::ptr::null_mut::<IDWriteFontFallback>();
    let mut r: *mut layout_run = ::core::ptr::null_mut::<layout_run>();
    let mut remaining: *mut layout_run = ::core::ptr::null_mut::<layout_run>();
    let mut hr: HRESULT = 0;

    hr = IDWriteFactory7_GetSystemFontFallback((*layout).factory, &raw mut system_fallback);
    if hr < 0 {
        WARN!("Failed to get system fallback, hr %#lx.\n", hr);
        return hr;
    }

    r = ((*layout).runs.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_run, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut layout_run;
    while &raw mut (*r).entry != &raw mut (*layout).runs {
        let mut run: *mut regular_layout_run = &raw mut (*r).u.regular;
        if !((*r).kind as ::core::ffi::c_uint == LAYOUT_RUN_INLINE as ::core::ffi::c_uint) {
            if (*run).sa.shapes as ::core::ffi::c_uint
                == DWRITE_SCRIPT_SHAPES_NO_VISUAL as ::core::ffi::c_uint
            {
                hr = layout_map_run_characters(layout, r, system_fallback, &raw mut remaining);
                if hr < 0 {
                    WARN!("Failed to map fonts for non-visual run, hr %#lx.\n", hr);
                    break;
                }
            } else {
                if !(*layout).format.fallback.is_null() {
                    hr = layout_map_run_characters(
                        layout,
                        r,
                        (*layout).format.fallback,
                        &raw mut remaining,
                    );
                } else {
                    remaining = r;
                }
                if !remaining.is_null() {
                    hr = layout_map_run_characters(
                        layout,
                        remaining,
                        system_fallback,
                        &raw mut remaining,
                    );
                }
            }
            if !remaining.is_null() {
                hr = layout_run_get_last_resort_font(
                    layout,
                    get_layout_range_by_pos(layout, (*remaining).u.regular.descr.textPosition),
                    &raw mut (*remaining).u.regular.run.fontFace,
                    &raw mut (*remaining).u.regular.run.fontEmSize,
                );
            }
            if hr < 0 {
                break;
            }
        }
        r = ((*r).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_run, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut layout_run;
    }

    IDWriteFontFallback_Release(system_fallback);

    return hr;
}

unsafe extern "C" fn layout_shape_clear_user_features_context(context: *mut shaping_context) {
    let mut i: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < (*context).user_features.range_count {
        free(
            (**(*context).user_features.features.add(i as usize)).features as *mut ::core::ffi::c_void,
        );
        free(
            *(*context).user_features.features.add(i as usize) as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    free((*context).user_features.features as *mut ::core::ffi::c_void);
    memset(
        &raw mut (*context).user_features as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<shaping_context_user_features>(),
    );
}

unsafe extern "C" fn layout_shape_clear_context(context: *mut shaping_context) {
    layout_shape_clear_user_features_context(context);
    free((*context).glyph_props as *mut core::ffi::c_void);
    free((*context).text_props as *mut core::ffi::c_void);
}

unsafe extern "C" fn layout_shape_add_empty_user_features_range(context: *mut shaping_context, length: ::core::ffi::c_uint) -> HRESULT {
    let mut features: *mut DWRITE_TYPOGRAPHIC_FEATURES = core::ptr::null_mut();
    let r: ::core::ffi::c_uint = (*context).user_features.range_count;

    *(*context).user_features.features.offset(r as isize) = calloc(1, core::mem::size_of::<DWRITE_TYPOGRAPHIC_FEATURES>()) as *mut DWRITE_TYPOGRAPHIC_FEATURES;
    features = *(*context).user_features.features.offset(r as isize);
    if features.is_null() {
        return E_OUTOFMEMORY;
    }

    *(*context).user_features.range_lengths.offset(r as isize) = length;
    (*context).user_features.range_count = (*context).user_features.range_count.wrapping_add(1);

    return S_OK;
}

unsafe extern "C" fn layout_shape_get_user_features(layout: *const dwrite_textlayout, context: *mut shaping_context) -> HRESULT {
    let mut i: u32 = 0;
    let mut f: u32 = 0;
    let mut start: u32 = 0;
    let mut r: u32 = 0;
    let mut covered_length: u32 = 0;
    let mut length: u32 = 0;
    let mut feature_count: u32 = 0;
    let run: *mut regular_layout_run = (*context).run;
    let mut features: *mut DWRITE_TYPOGRAPHIC_FEATURES = core::ptr::null_mut();
    let mut range: *mut layout_range_iface = core::ptr::null_mut();
    let mut typography: *mut IDWriteTypography = core::ptr::null_mut();
    let mut hr: HRESULT = E_OUTOFMEMORY;

    'failed: {
        range = get_layout_range_header_by_pos(core::ptr::addr_of!((*layout).typographies), 0) as *mut layout_range_iface;
        if (*range).h.range.length >= (*run).descr.stringLength && (*range).iface.is_null() {
            return S_OK;
        }

        (*context).user_features.features = calloc((*run).descr.stringLength as usize, core::mem::size_of::<*mut DWRITE_TYPOGRAPHIC_FEATURES>()) as *mut *mut DWRITE_TYPOGRAPHIC_FEATURES;
        if (*context).user_features.features.is_null() {
            break 'failed;
        }
        (*context).user_features.range_lengths = calloc((*run).descr.stringLength as usize, core::mem::size_of::<u32>()) as *mut u32;
        if (*context).user_features.range_lengths.is_null() {
            break 'failed;
        }

        i = (*run).descr.textPosition;
        loop {
            if !(i < (*run).descr.textPosition.wrapping_add((*run).descr.stringLength)) {
                break;
            }
            'body: {
                range = get_layout_range_header_by_pos(core::ptr::addr_of!((*layout).typographies), i) as *mut layout_range_iface;
                if range.is_null() || (*range).iface.is_null() {
                    break 'body;
                }

                typography = (*range).iface as *mut IDWriteTypography;
                feature_count = IDWriteTypography_GetFontFeatureCount(typography);
                if feature_count == 0 {
                    i = (*range).h.range.startPosition.wrapping_add((*range).h.range.length);
                    break 'body;
                }

                if start != i {
                    hr = layout_shape_add_empty_user_features_range(context, i.wrapping_sub(start));
                    if hr < 0 {
                        break 'failed;
                    }
                    covered_length = covered_length.wrapping_add(i.wrapping_sub(start));
                    start = start.wrapping_add((*range).h.range.length);
                }

                r = (*context).user_features.range_count;
                *(*context).user_features.features.offset(r as isize) = malloc(core::mem::size_of::<DWRITE_TYPOGRAPHIC_FEATURES>()) as *mut DWRITE_TYPOGRAPHIC_FEATURES;
                features = *(*context).user_features.features.offset(r as isize);
                if features.is_null() {
                    break 'failed;
                }

                length = min!(
                    (*run).descr.textPosition.wrapping_add((*run).descr.stringLength),
                    (*range).h.range.startPosition.wrapping_add((*range).h.range.length),
                )
                .wrapping_sub(i);
                *(*context).user_features.range_lengths.offset(r as isize) = length;
                (*features).featureCount = feature_count;
                (*features).features = calloc(feature_count as usize, core::mem::size_of::<DWRITE_FONT_FEATURE>()) as *mut DWRITE_FONT_FEATURE;
                if (*features).features.is_null() {
                    break 'failed;
                }

                f = 0;
                while f < feature_count {
                    IDWriteTypography_GetFontFeature(typography, f, (*features).features.add(f as usize));
                    f = f.wrapping_add(1);
                }

                i = i.wrapping_add(length);
                covered_length = covered_length.wrapping_add(length);
                (*context).user_features.range_count = (*context).user_features.range_count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        if (*context).user_features.range_count != 0 && covered_length < (*run).descr.stringLength {
            hr = layout_shape_add_empty_user_features_range(context, (*run).descr.stringLength.wrapping_sub(covered_length));
            if hr < 0 {
                break 'failed;
            }
        }

        hr = S_OK;
    }

    if (*context).user_features.range_count == 0 || hr < 0 {
        layout_shape_clear_user_features_context(context);
    }

    return hr;
}

unsafe extern "C" fn layout_shape_get_glyphs(
    layout: *mut dwrite_textlayout,
    context: *mut shaping_context,
) -> HRESULT {
    let mut run: *mut regular_layout_run = (*context).run;
    let mut max_count: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    (*run).descr.localeName = &raw mut (*get_layout_range_by_pos(layout, (*run).descr.textPosition)).locale as *mut WCHAR;
    (*run).clustermap = calloc(
        (*run).descr.stringLength as size_t,
        ::core::mem::size_of::<UINT16>() as size_t,
    ) as *mut UINT16;
    if (*run).clustermap.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    max_count = (3 as UINT32)
        .wrapping_mul((*run).descr.stringLength)
        .wrapping_div(2 as UINT32)
        .wrapping_add(16 as UINT32) as ::core::ffi::c_uint;
    (*run).glyphs = calloc(
        max_count as size_t,
        ::core::mem::size_of::<UINT16>() as size_t,
    ) as *mut UINT16;
    if (*run).glyphs.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    (*context).text_props = calloc(
        (*run).descr.stringLength as size_t,
        ::core::mem::size_of::<DWRITE_SHAPING_TEXT_PROPERTIES>() as size_t,
    ) as *mut DWRITE_SHAPING_TEXT_PROPERTIES;
    (*context).glyph_props = calloc(
        max_count as size_t,
        ::core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>() as size_t,
    ) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES;
    if (*context).text_props.is_null() || (*context).glyph_props.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    hr = layout_shape_get_user_features(layout, context);
    if hr < 0 as HRESULT {
        return hr;
    }

    loop {
        hr = IDWriteTextAnalyzer2_GetGlyphs(
            (*context).analyzer,
            (*run).descr.string,
            (*run).descr.stringLength,
            (*run).run.fontFace,
            (*run).run.isSideways,
            ((*run).run.bidiLevel & 1 as UINT32) as BOOL,
            &raw mut (*run).sa,
            (*run).descr.localeName,
            ::core::ptr::null_mut::<IDWriteNumberSubstitution>(),
            (*context).user_features.features as *mut *const DWRITE_TYPOGRAPHIC_FEATURES,
            (*context).user_features.range_lengths,
            (*context).user_features.range_count as UINT32,
            max_count as UINT32,
            (*run).clustermap,
            (*context).text_props,
            (*run).glyphs,
            (*context).glyph_props,
            &raw mut (*run).glyphcount,
        );
        if hr == E_NOT_SUFFICIENT_BUFFER as HRESULT {
            free((*run).glyphs as *mut ::core::ffi::c_void);
            free((*context).glyph_props as *mut ::core::ffi::c_void);

            max_count = max_count.wrapping_mul(2 as ::core::ffi::c_uint);

            (*run).glyphs = calloc(
                max_count as size_t,
                ::core::mem::size_of::<UINT16>() as size_t,
            ) as *mut UINT16;
            (*context).glyph_props = calloc(
                max_count as size_t,
                ::core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>() as size_t,
            ) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES;
            if (*run).glyphs.is_null() || (*context).glyph_props.is_null() {
                hr = E_OUTOFMEMORY as HRESULT;
                break;
            }

            continue;
        }

        break;
    }

    if hr < 0 as HRESULT {
        WARN!(
            "%s: shaping failed, hr %#lx.\n",
            debugstr_rundescr(&raw mut (*run).descr),
            hr
        );
    }

    (*run).run.glyphIndices = (*run).glyphs;
    (*run).descr.clusterMap = (*run).clustermap;

    return hr;
}

unsafe extern "C" fn layout_get_next_spacing_range(
    layout: *const dwrite_textlayout,
    cur: *const layout_range_spacing,
) -> *mut layout_range_spacing {
    return (list_next(&raw const (*layout).spacing, &raw const (*cur).h.entry) as *mut u8)
        .sub(core::mem::offset_of!(layout_range_header, entry)) as *mut layout_range_header as *mut layout_range_spacing;
}

unsafe extern "C" fn layout_shape_apply_character_spacing(
    layout: *mut dwrite_textlayout,
    context: *mut shaping_context,
) -> HRESULT {
    let run: *mut regular_layout_run = (*context).run;
    let mut first: *mut layout_range_spacing = core::ptr::null_mut();
    let mut last: *mut layout_range_spacing = core::ptr::null_mut();
    let mut cur: *mut layout_range_spacing;
    let mut i: u32;
    let mut length: u32;
    let mut pos: u32;
    let mut start: u32;
    let mut end: u32;
    let mut g0: u32;
    let mut glyph_count: u32;
    let mut h: *mut layout_range_header;
    let mut clustermap: *mut UINT16;

    h = ((*layout).spacing.next as *mut u8).sub(
        core::mem::offset_of!(layout_range_header, entry),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*h).entry) != core::ptr::addr_of_mut!((*layout).spacing) {
        if ((*h).range.startPosition >= (*run).descr.textPosition
            && (*h).range.startPosition
                <= (*run).descr.textPosition.wrapping_add((*run).descr.stringLength))
            || ((*run).descr.textPosition >= (*h).range.startPosition
                && (*run).descr.textPosition
                    <= (*h).range.startPosition.wrapping_add((*h).range.length))
        {
            if first.is_null() {
                last = h as *mut layout_range_spacing;
                first = last;
            }
        } else if !last.is_null() {
            break;
        }
        h = ((*h).entry.next as *mut u8).sub(
            core::mem::offset_of!(layout_range_header, entry),
        ) as *mut layout_range_header;
    }
    if first.is_null() {
        return S_OK;
    }

    clustermap = calloc(
        (*run).descr.stringLength as usize,
        core::mem::size_of::<UINT16>(),
    ) as *mut UINT16;
    if clustermap.is_null() {
        return E_OUTOFMEMORY;
    }

    pos = (*run).descr.textPosition;

    cur = first;
    loop {
        let mut leading: f32 = 0.;
        let mut trailing: f32 = 0.;

        /* The range current spacing settings apply to. */
        start = max!(pos, (*cur).h.range.startPosition);
        end = min!(
            pos.wrapping_add((*run).descr.stringLength),
            (*cur).h.range.startPosition.wrapping_add((*cur).h.range.length),
        );
        pos = end;

        /* Back to run-relative index. */
        start = start.wrapping_sub((*run).descr.textPosition);
        end = end.wrapping_sub((*run).descr.textPosition);

        length = end.wrapping_sub(start);

        g0 = *(*run).descr.clusterMap.offset(start as isize) as u32;

        i = 0;
        while i < length {
            *clustermap.offset(i as isize) = (*(*run)
                .descr
                .clusterMap
                .offset(start.wrapping_add(i) as isize) as i32
                - *(*run).descr.clusterMap.offset(start as isize) as i32)
                as UINT16;
            i = i.wrapping_add(1);
        }

        glyph_count = (if end < (*run).descr.stringLength {
            *(*run).descr.clusterMap.offset(end as isize) as u32 + 1
        } else {
            (*run).glyphcount
        })
        .wrapping_sub(g0);

        /* There is no direction argument for spacing interface, we have to swap arguments here to get desired output. */
        if (*run).run.bidiLevel & 1 != 0 {
            leading = (*cur).trailing as f32;
            trailing = (*cur).leading as f32;
        } else {
            leading = (*cur).leading as f32;
            trailing = (*cur).trailing as f32;
        }
        IDWriteTextAnalyzer2_ApplyCharacterSpacing(
            (*context).analyzer,
            leading as FLOAT,
            trailing as FLOAT,
            (*cur).min_advance,
            length as UINT32,
            glyph_count as UINT32,
            clustermap,
            (*run).advances.offset(g0 as isize) as *mut FLOAT,
            (*run).offsets.offset(g0 as isize) as *mut DWRITE_GLYPH_OFFSET,
            (*context).glyph_props.offset(g0 as isize) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES,
            (*run).advances.offset(g0 as isize) as *mut FLOAT,
            (*run).offsets.offset(g0 as isize) as *mut DWRITE_GLYPH_OFFSET,
        );

        if cur == last {
            break;
        }
        cur = layout_get_next_spacing_range(layout, cur);
    }

    free(clustermap as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "C" fn layout_shape_get_positions(layout: *mut dwrite_textlayout, context: *mut shaping_context) -> HRESULT {
    let run: *mut regular_layout_run = (*context).run;
    let mut hr: HRESULT;

    (*run).advances = calloc((*run).glyphcount as usize, core::mem::size_of::<FLOAT>()) as *mut FLOAT;
    (*run).offsets = calloc((*run).glyphcount as usize, core::mem::size_of::<DWRITE_GLYPH_OFFSET>()) as *mut DWRITE_GLYPH_OFFSET;
    if (*run).advances.is_null() || (*run).offsets.is_null() {
        return E_OUTOFMEMORY;
    }

    /* Get advances and offsets. */
    if is_layout_gdi_compatible(layout) != 0 {
        hr = IDWriteTextAnalyzer2_GetGdiCompatibleGlyphPlacements(
            (*context).analyzer,
            (*run).descr.string,
            (*run).descr.clusterMap,
            (*context).text_props,
            (*run).descr.stringLength,
            (*run).run.glyphIndices,
            (*context).glyph_props,
            (*run).glyphcount,
            (*run).run.fontFace,
            (*run).run.fontEmSize,
            (*layout).ppdip,
            core::ptr::addr_of_mut!((*layout).transform),
            (((*layout).measuringmode as u32) == DWRITE_MEASURING_MODE_GDI_NATURAL) as BOOL,
            (*run).run.isSideways,
            ((*run).run.bidiLevel & 1) as BOOL,
            core::ptr::addr_of_mut!((*run).sa),
            (*run).descr.localeName,
            (*context).user_features.features as *mut *const DWRITE_TYPOGRAPHIC_FEATURES,
            (*context).user_features.range_lengths,
            (*context).user_features.range_count as UINT32,
            (*run).advances,
            (*run).offsets,
        );
    } else {
        hr = IDWriteTextAnalyzer2_GetGlyphPlacements(
            (*context).analyzer,
            (*run).descr.string,
            (*run).descr.clusterMap,
            (*context).text_props,
            (*run).descr.stringLength,
            (*run).run.glyphIndices,
            (*context).glyph_props,
            (*run).glyphcount,
            (*run).run.fontFace,
            (*run).run.fontEmSize,
            (*run).run.isSideways,
            ((*run).run.bidiLevel & 1) as BOOL,
            core::ptr::addr_of_mut!((*run).sa),
            (*run).descr.localeName,
            (*context).user_features.features as *mut *const DWRITE_TYPOGRAPHIC_FEATURES,
            (*context).user_features.range_lengths,
            (*context).user_features.range_count as UINT32,
            (*run).advances,
            (*run).offsets,
        );
    }

    if hr < 0 {
        memset(
            (*run).advances as *mut core::ffi::c_void,
            0,
            ((*run).glyphcount as usize) * core::mem::size_of::<FLOAT>(),
        );
        memset(
            (*run).offsets as *mut core::ffi::c_void,
            0,
            ((*run).glyphcount as usize) * core::mem::size_of::<DWRITE_GLYPH_OFFSET>(),
        );
        WARN!(
            "%s: failed to get glyph placement info, hr %#lx.\n",
            debugstr_rundescr(core::ptr::addr_of_mut!((*run).descr)),
            hr
        );
    }

    if hr >= 0 {
        hr = layout_shape_apply_character_spacing(layout, context);
    }

    (*run).run.glyphAdvances = (*run).advances;
    (*run).run.glyphOffsets = (*run).offsets;

    return hr;
}

unsafe extern "C" fn layout_shape_run(layout: *mut dwrite_textlayout, run: *mut regular_layout_run) -> HRESULT {
    let mut context: shaping_context = core::mem::zeroed();
    let mut hr: HRESULT;

    context.analyzer = get_text_analyzer();
    context.run = run;

    hr = layout_shape_get_glyphs(layout, core::ptr::addr_of_mut!(context));
    if hr >= 0 {
        hr = layout_shape_get_positions(layout, core::ptr::addr_of_mut!(context));
    }

    layout_shape_clear_context(core::ptr::addr_of_mut!(context));

    /* Special treatment for runs that don't produce visual output, shaping code adds normal glyphs for them,
       with valid cluster map and potentially with non-zero advances; layout code exposes those as zero
       width clusters. */
    if (*run).sa.shapes == DWRITE_SCRIPT_SHAPES_NO_VISUAL {
        (*run).run.glyphCount = 0;
    } else {
        (*run).run.glyphCount = (*run).glyphcount;
    }

    return hr;
}

unsafe extern "C" fn layout_compute_runs(layout: *mut dwrite_textlayout) -> HRESULT {
    let mut r: *mut layout_run = ::core::ptr::null_mut::<layout_run>();
    let mut cluster: UINT32 = 0 as UINT32;
    let mut hr: HRESULT = 0;

    free_layout_effective_runs(layout);
    free_layout_runs(layout);

    /* Cluster data arrays are allocated once, assuming one text position per cluster. */
    if (*layout).clustermetrics.is_null() && (*layout).length != 0 {
        (*layout).clustermetrics = calloc(
            (*layout).length as size_t,
            ::core::mem::size_of::<DWRITE_CLUSTER_METRICS>() as size_t,
        ) as *mut DWRITE_CLUSTER_METRICS;
        (*layout).clusters = calloc(
            (*layout).length as size_t,
            ::core::mem::size_of::<layout_cluster>() as size_t,
        ) as *mut layout_cluster;
        if (*layout).clustermetrics.is_null() || (*layout).clusters.is_null() {
            free((*layout).clustermetrics as *mut ::core::ffi::c_void);
            free((*layout).clusters as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY as HRESULT;
        }
    }
    (*layout).cluster_count = 0 as UINT32;

    hr = layout_itemize(layout);
    if hr < 0 as HRESULT {
        WARN!("Itemization failed, hr %#lx.\n", hr);
        return hr;
    }

    hr = layout_resolve_fonts(layout);
    if hr < 0 as HRESULT {
        WARN!("Failed to resolve layout fonts, hr %#lx.\n", hr);
        return hr;
    }

    /* fill run info */
    r = ((*layout).runs.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_run, entry) as isize),
    ) as *mut layout_run;
    while &raw mut (*r).entry != &raw mut (*layout).runs {
        let mut run: *mut regular_layout_run = &raw mut (*r).u.regular;
        let mut fontmetrics: DWRITE_FONT_METRICS = DWRITE_FONT_METRICS {
            designUnitsPerEm: 0 as UINT16,
            ascent: 0,
            descent: 0,
            lineGap: 0,
            capHeight: 0,
            xHeight: 0,
            underlinePosition: 0,
            underlineThickness: 0,
            strikethroughPosition: 0,
            strikethroughThickness: 0,
        };

        /* we need to do very little in case of inline objects */
        if (*r).kind as ::core::ffi::c_uint == LAYOUT_RUN_INLINE as ::core::ffi::c_uint {
            let mut bp: DWRITE_LINE_BREAKPOINT =
                get_effective_breakpoint(layout, (*r).start_position as UINT32);
            let mut metrics: *mut DWRITE_CLUSTER_METRICS =
                (*layout).clustermetrics.offset(cluster as isize) as *mut DWRITE_CLUSTER_METRICS;
            let mut c: *mut layout_cluster =
                (*layout).clusters.offset(cluster as isize) as *mut layout_cluster;
            let mut inlinemetrics: DWRITE_INLINE_OBJECT_METRICS = DWRITE_INLINE_OBJECT_METRICS {
                width: 0.,
                height: 0.,
                baseline: 0.,
                supportsSideways: 0,
            };

            (*metrics).width = 0.0f32 as FLOAT;
            (*metrics).length = (*r).u.object.length;
            (*metrics).set_canWrapLineAfter(0 as UINT16 as UINT16);
            (*metrics).set_isWhitespace(bp.isWhitespace() as UINT16 as UINT16);
            (*metrics).set_isNewline(0 as UINT16 as UINT16);
            (*metrics).set_isSoftHyphen(0 as UINT16 as UINT16);
            (*metrics).set_isRightToLeft(
                (((*r).u.object.bidi_level as ::core::ffi::c_int)
                    & (1 as ::core::ffi::c_int)) as UINT16
                    as UINT16,
            );
            (*metrics).set_padding(0 as UINT16 as UINT16);
            (*c).run = r;
            (*c).position = 0 as UINT32; /* there's always one cluster per inline object, so 0 is valid value */
            cluster = cluster.wrapping_add(1);

            /* it's not fatal if GetMetrics() fails, all returned metrics are ignored */
            hr = IDWriteInlineObject_GetMetrics((*r).u.object.object, &raw mut inlinemetrics);
            if hr < 0 as HRESULT {
                memset(
                    &raw mut inlinemetrics as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<DWRITE_INLINE_OBJECT_METRICS>() as size_t,
                );
                hr = S_OK as HRESULT;
            }
            (*metrics).width = inlinemetrics.width;
            (*r).baseline = inlinemetrics.baseline as ::core::ffi::c_float;
            (*r).height = inlinemetrics.height as ::core::ffi::c_float;

            /* FIXME: use resolved breakpoints in this case too */

            r = ((*r).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(layout_run, entry) as isize),
            ) as *mut layout_run;
            continue;
        }

        hr = layout_shape_run(layout, run);
        if hr < 0 as HRESULT {
            WARN!(
                "%s: shaping failed, hr %#lx.\n",
                debugstr_rundescr(&raw mut (*run).descr),
                hr
            );
        }

        /* baseline derived from font metrics */
        layout_get_font_metrics(
            layout,
            (*run).run.fontFace,
            (*run).run.fontEmSize,
            &raw mut fontmetrics,
        );
        layout_get_font_height(
            (*run).run.fontEmSize,
            &raw mut fontmetrics,
            &raw mut (*r).baseline,
            &raw mut (*r).height,
        );

        layout_set_cluster_metrics(layout, r, &raw mut cluster);

        r = ((*r).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_run, entry) as isize),
        ) as *mut layout_run;
    }

    if hr == S_OK as HRESULT {
        (*layout).cluster_count = cluster;
        if cluster != 0 {
            (*(*layout)
                .clustermetrics
                .offset(cluster.wrapping_sub(1 as UINT32) as isize))
            .set_canWrapLineAfter(1 as UINT16 as UINT16);
        }
    }

    return hr;
}

unsafe extern "C" fn layout_compute(layout: *mut dwrite_textlayout) -> HRESULT {
    let mut hr: HRESULT = 0;

    if ((*layout).recompute as i32 & (RECOMPUTE_CLUSTERS) as i32) == 0 {
        return S_OK;
    }

    /* nominal breakpoints are evaluated only once, because string never changes */
    if (*layout).nominal_breakpoints.is_null() {
        let mut analyzer: *mut IDWriteTextAnalyzer2;

        (*layout).nominal_breakpoints = calloc(
            (*layout).length as size_t,
            core::mem::size_of::<DWRITE_LINE_BREAKPOINT>() as size_t,
        ) as *mut DWRITE_LINE_BREAKPOINT;
        if (*layout).nominal_breakpoints.is_null() {
            return E_OUTOFMEMORY;
        }

        analyzer = get_text_analyzer();

        layout_initialize_text_source(layout, 0 as UINT32, (*layout).length);
        hr = IDWriteTextAnalyzer2_AnalyzeLineBreakpoints(
            analyzer,
            core::ptr::addr_of_mut!((*layout).IDWriteTextAnalysisSource1_iface) as *mut IDWriteTextAnalysisSource,
            0 as UINT32,
            (*layout).length,
            core::ptr::addr_of_mut!((*layout).IDWriteTextAnalysisSink1_iface) as *mut IDWriteTextAnalysisSink,
        );
        if hr < (0) as HRESULT {
            WARN!("Line breakpoints analysis failed, hr %#lx.\n", hr);
        }
    }

    free((*layout).actual_breakpoints as *mut core::ffi::c_void);
    (*layout).actual_breakpoints = core::ptr::null_mut();

    hr = layout_compute_runs(layout);

    if ((TRACE_ON!(__wine_dbch_dwrite)) != 0) {
        let mut cur: *mut layout_run;

        cur = ((*layout).runs.next as *mut u8)
            .sub(core::mem::offset_of!(layout_run, entry)) as *mut layout_run;
        while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).runs) {
            if (*cur).kind as u32 == (LAYOUT_RUN_INLINE) as u32 {
                TRACE!(
                    "run inline object %p, len %u\n",
                    (*cur).u.object.object,
                    (*cur).u.object.length as core::ffi::c_uint
                );
            } else {
                TRACE!(
                    "run [%u,%u], len %u, bidilevel %u\n",
                    (*cur).u.regular.descr.textPosition,
                    (*cur)
                        .u
                        .regular
                        .descr
                        .textPosition
                        .wrapping_add((*cur).u.regular.descr.stringLength)
                        .wrapping_sub((1) as UINT32),
                    (*cur).u.regular.descr.stringLength,
                    (*cur).u.regular.run.bidiLevel
                );
            }
            cur = ((*cur).entry.next as *mut u8)
                .sub(core::mem::offset_of!(layout_run, entry)) as *mut layout_run;
        }
    }

    (*layout).recompute = ((*layout).recompute as i32
        & !((RECOMPUTE_CLUSTERS) as i32)) as USHORT;
    return hr;
}

unsafe extern "C" fn get_cluster_range_width(
    layout: *const dwrite_textlayout,
    mut start: UINT32,
    mut end: UINT32,
) -> FLOAT {
    let mut width: FLOAT = 0.0f32;
    while start < end {
        width += (*(*layout).clustermetrics.offset(start as isize)).width as FLOAT;
        start = start.wrapping_add(1);
    }
    return width;
}

unsafe extern "C" fn layout_get_effect_from_pos(
    layout: *const dwrite_textlayout,
    pos: UINT32,
) -> *mut IUnknown {
    let h: *mut layout_range_header = get_layout_range_header_by_pos(core::ptr::addr_of!((*layout).effects) as *mut list, pos);
    return (*(h as *mut layout_range_iface)).iface;
}

unsafe extern "C" fn layout_get_strikethrough_from_pos(
    layout: *const dwrite_textlayout,
    pos: UINT32,
) -> BOOL {
    let h: *mut layout_range_header = get_layout_range_header_by_pos(core::ptr::addr_of!((*layout).strike_ranges) as *const list, pos);
    return (*(h as *mut layout_range_bool)).value;
}

unsafe extern "C" fn layout_get_underline_from_pos(
    layout: *const dwrite_textlayout,
    pos: UINT32,
) -> BOOL {
    let h: *mut layout_range_header =
        get_layout_range_header_by_pos(core::ptr::addr_of!((*layout).underline_ranges) as *const list, pos);
    return (*(h as *mut layout_range_bool)).value;
}

unsafe extern "C" fn layout_splitting_params_from_pos(
    layout: *const dwrite_textlayout,
    pos: UINT32,
    params: *mut layout_final_splitting_params,
) {
    (*params).strikethrough = layout_get_strikethrough_from_pos(layout, pos);
    (*params).underline = layout_get_underline_from_pos(layout, pos);
    (*params).effect = layout_get_effect_from_pos(layout, pos);
}

unsafe extern "C" fn is_same_splitting_params(
    left: *const layout_final_splitting_params,
    right: *const layout_final_splitting_params,
) -> BOOL {
    return ((*left).strikethrough == (*right).strikethrough
        && (*left).underline == (*right).underline
        && (*left).effect == (*right).effect) as BOOL;
}

unsafe extern "C" fn layout_get_text_run_font_metrics(layout: *const dwrite_textlayout, run: *const layout_effective_run, metrics: *mut DWRITE_FONT_METRICS) {
    memset(metrics as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<DWRITE_FONT_METRICS>() as usize);
    if is_layout_gdi_compatible(layout) != 0 {
        let mut hr: HRESULT = IDWriteFontFace_GetGdiCompatibleMetrics(
            (*(*run).run).u.regular.run.fontFace,
            (*(*run).run).u.regular.run.fontEmSize,
            (*layout).ppdip,
            core::ptr::addr_of!((*layout).transform),
            metrics,
        );
        if hr < 0 {
            WARN!("failed to get font metrics, 0x%08lx\n", hr);
        }
    } else {
        IDWriteFontFace_GetMetrics((*(*run).run).u.regular.run.fontFace, metrics);
    }
}

unsafe extern "C" fn layout_line_update_bidi(line: *mut layout_line, level: UINT8) {
    (*line).bidi.mask_or |= level;
    (*line).bidi.mask_and &= level;
}

unsafe extern "C" fn layout_add_effective_run(
    layout: *mut dwrite_textlayout,
    r: *const layout_run,
    first_cluster: UINT32,
    cluster_count: UINT32,
    line: *mut layout_line,
    params: *mut layout_final_splitting_params,
) -> HRESULT {
    let mut run: *mut layout_effective_run = core::ptr::null_mut::<layout_effective_run>();
    let mut start: UINT32 = 0;
    let mut last_cluster: UINT32 = 0;

    run = calloc(
        1 as size_t,
        core::mem::size_of::<layout_effective_run>() as size_t,
    ) as *mut layout_effective_run;
    if run.is_null() {
        return E_OUTOFMEMORY;
    }

    /* No need to iterate for that, use simple fact that:
       <last cluster position> = <first cluster position> + <sum of cluster lengths not including last one> */
    last_cluster = first_cluster
        .wrapping_add(cluster_count)
        .wrapping_sub(1 as UINT32);
    (*run).start_position = ((*(*layout).clusters.offset(first_cluster as isize)).position
        as ::core::ffi::c_uint)
        .wrapping_add((*(*(*layout).clusters.offset(first_cluster as isize)).run).start_position)
        as UINT32;
    (*run).length = (*(*layout).clusters.offset(last_cluster as isize))
        .position
        .wrapping_sub((*(*layout).clusters.offset(first_cluster as isize)).position)
        .wrapping_add((*(*layout).clustermetrics.offset(last_cluster as isize)).length as UINT32);
    (*run).first_cluster = first_cluster;

    (*run).width = get_cluster_range_width(
        layout,
        first_cluster,
        first_cluster.wrapping_add(cluster_count),
    );

    if (*r).kind as ::core::ffi::c_uint
        == LAYOUT_RUN_INLINE as ::core::ffi::c_uint
    {
        (*run).object = (*r).u.object.object;
        (*run).width = get_cluster_range_width(
            layout,
            first_cluster,
            first_cluster.wrapping_add(cluster_count),
        );
        (*run).baseline = (*r).baseline;

        /* It's not clear how these two are set, possibly directionality
           is derived from surrounding text (replaced text could have
           different ranges which differ in reading direction). */
        (*run).is_sideways = false;
        (*run).bidi_level = (*r).u.object.bidi_level;
        (*run).line = line as *mut layout_line;
        layout_line_update_bidi(line, (*run).bidi_level);

        /* effect assigned from start position and on is used for inline objects */
        (*run).effect = layout_get_effect_from_pos(
            layout,
            (*(*layout).clusters.offset(first_cluster as isize))
                .position
                .wrapping_add(
                    (*(*(*layout).clusters.offset(first_cluster as isize)).run).start_position
                        as UINT32,
                ),
        );

        list_add_tail(&raw mut (*layout).inlineobjects, &raw mut (*run).draw_entry);
        list_add_tail(&raw mut (*layout).effective_runs, &raw mut (*run).entry);
        list_add_tail(&raw mut (*line).runs, &raw mut (*run).line_entry);

        return S_OK;
    }

    (*run).clustermap = calloc(
        (*run).length as size_t,
        core::mem::size_of::<UINT16>() as size_t,
    ) as *mut UINT16;
    if (*run).clustermap.is_null() {
        free(run as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*run).run = r;
    start = (*(*layout).clusters.offset(first_cluster as isize)).position;
    (*run).start = start;
    (*run).bidi_level = (*r).u.regular.run.bidiLevel as UINT8;
    (*run).line = line as *mut layout_line;
    layout_line_update_bidi(line, (*run).bidi_level);

    if (*r).u.regular.run.glyphCount != 0 {
        /* Trim leading and trailing clusters. */
        (*run).glyphcount = (*r)
            .u
            .regular
            .run
            .glyphCount
            .wrapping_sub(*(*r).u.regular.clustermap.offset(start as isize) as UINT32);
        if start.wrapping_add((*run).length) < (*r).u.regular.descr.stringLength {
            (*run).glyphcount = (*run).glyphcount.wrapping_sub(
                (*r).u.regular.run.glyphCount.wrapping_sub(
                    *(*r)
                        .u
                        .regular
                        .clustermap
                        .offset(start.wrapping_add((*run).length) as isize)
                        as UINT32,
                ),
            );
        }
    }

    /* cluster map needs to be shifted */
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*run).length {
        *(*run).clustermap.offset(i as isize) = (*(*r)
            .u
            .regular
            .clustermap
            .offset((start as ::core::ffi::c_uint).wrapping_add(i) as isize)
            as ::core::ffi::c_int
            - *(*r).u.regular.clustermap.offset(start as isize) as ::core::ffi::c_int)
            as UINT16;
        i = i.wrapping_add(1);
    }

    (*run).effect = (*params).effect;
    (*run).underlined = (*params).underline != 0;
    list_add_tail(&raw mut (*layout).text_runs, &raw mut (*run).draw_entry);
    list_add_tail(&raw mut (*layout).effective_runs, &raw mut (*run).entry);
    list_add_tail(&raw mut (*line).runs, &raw mut (*run).line_entry);

    /* Strikethrough style is guaranteed to be consistent within effective run,
       its width equals to run width, thickness and offset are derived from
       font metrics, rest of the values are from layout or run itself */
    if (*params).strikethrough != 0 {
        let mut s: *mut layout_strikethrough = core::ptr::null_mut::<layout_strikethrough>();
        let mut metrics: DWRITE_FONT_METRICS = DWRITE_FONT_METRICS {
            designUnitsPerEm: 0,
            ascent: 0,
            descent: 0,
            lineGap: 0,
            capHeight: 0,
            xHeight: 0,
            underlinePosition: 0,
            underlineThickness: 0,
            strikethroughPosition: 0,
            strikethroughThickness: 0,
        };

        s = malloc(core::mem::size_of::<layout_strikethrough>() as size_t)
            as *mut layout_strikethrough;
        if s.is_null() {
            return E_OUTOFMEMORY;
        }

        layout_get_text_run_font_metrics(layout, run, &raw mut metrics);
        (*s).s.width = (*run).width as FLOAT;
        (*s).s.thickness = metrics.strikethroughThickness as FLOAT * (*r).u.regular.run.fontEmSize
            / metrics.designUnitsPerEm as FLOAT;
        /* Negative offset moves it above baseline as Y coordinate grows downward. */
        (*s).s.offset = -(metrics.strikethroughPosition as FLOAT * (*r).u.regular.run.fontEmSize
            / metrics.designUnitsPerEm as FLOAT);
        (*s).s.readingDirection = (*layout).format.readingdir;
        (*s).s.flowDirection = (*layout).format.flow;
        (*s).s.localeName = (*r).u.regular.descr.localeName;
        (*s).s.measuringMode = (*layout).measuringmode;
        (*s).run = run;

        list_add_tail(&raw mut (*layout).strikethrough, &raw mut (*s).entry);
    }

    return S_OK;
}

unsafe extern "C" fn layout_apply_line_spacing(layout: *mut dwrite_textlayout, line: *mut layout_line) {
    match (*layout).format.spacing.method as UINT32 {
        DWRITE_LINE_SPACING_METHOD_DEFAULT => {
            (*line).metrics.height = (*line).height;
            (*line).metrics.baseline = (*line).baseline;
        }
        DWRITE_LINE_SPACING_METHOD_UNIFORM => {
            (*line).metrics.height = (*layout).format.spacing.height;
            (*line).metrics.baseline = (*layout).format.spacing.baseline;
        }
        DWRITE_LINE_SPACING_METHOD_PROPORTIONAL => {
            (*line).metrics.height = (*line).height * (*layout).format.spacing.height;
            (*line).metrics.baseline = (*line).baseline * (*layout).format.spacing.baseline;
        }
        _ => {
            WARN!("Unknown spacing method %u\n", (*layout).format.spacing.method as UINT32);
        }
    }
}

unsafe extern "C" fn layout_new_line(layout: *mut dwrite_textlayout, ret: *mut *mut layout_line) -> HRESULT {
    let mut line: *mut layout_line = core::ptr::null_mut();

    line = calloc(1, core::mem::size_of::<layout_line>() as size_t) as *mut layout_line;
    if line.is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(core::ptr::addr_of_mut!((*line).runs));
    (*line).bidi.mask_and = 1;
    list_add_tail(core::ptr::addr_of_mut!((*layout).lines), core::ptr::addr_of_mut!((*line).entry));
    (*layout).metrics.lineCount = (*layout).metrics.lineCount.wrapping_add(1);

    *ret = line;

    return S_OK;
}

unsafe extern "C" fn layout_set_line_metrics(
    mut layout: *mut dwrite_textlayout,
    mut line: *mut layout_line,
    mut metrics: *const DWRITE_LINE_METRICS1,
) {
    (*line).metrics = *metrics;
    (*line).height = (*metrics).height as ::core::ffi::c_float;
    (*line).baseline = (*metrics).baseline as ::core::ffi::c_float;
    if (*layout).format.spacing.method as ::core::ffi::c_uint
        != DWRITE_LINE_SPACING_METHOD_DEFAULT as ::core::ffi::c_uint
    {
        layout_apply_line_spacing(layout, line);
    }
}

unsafe extern "C" fn layout_get_next_effective_run(
    mut layout: *const dwrite_textlayout,
    mut cur: *const layout_effective_run,
) -> *mut layout_effective_run {
    let mut e: *mut list = ::core::ptr::null_mut::<list>();
    if cur.is_null() {
        e = list_head(&raw const (*layout).effective_runs as *mut list);
    } else {
        e = list_next(
            &raw const (*layout).effective_runs as *mut list,
            &raw const (*cur).entry as *mut list,
        );
    }
    if e.is_null() {
        return ::core::ptr::null_mut::<layout_effective_run>();
    }
    return (e as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_effective_run, entry) as isize),
    ) as *mut layout_effective_run;
}

unsafe extern "C" fn layout_get_trailing_effective_run(
    layout: *const dwrite_textlayout,
) -> *mut layout_effective_run {
    if list_empty(&raw const (*layout).effective_runs) != 0 {
        return core::ptr::null_mut();
    }

    return LIST_ENTRY!(
        list_tail(&raw const (*layout).effective_runs),
        layout_effective_run,
        entry,
    );
}

unsafe extern "C" fn layout_get_next_text_run(
    layout: *const dwrite_textlayout,
    cur: *const layout_effective_run,
) -> *mut layout_effective_run {
    let mut e: *mut list = core::ptr::null_mut::<list>();
    if cur.is_null() {
        e = list_head(core::ptr::addr_of!((*layout).text_runs) as *mut list) as *mut list;
    } else {
        e = list_next(
            core::ptr::addr_of!((*layout).text_runs) as *mut list,
            core::ptr::addr_of!((*cur).draw_entry) as *mut list,
        ) as *mut list;
    }
    if e.is_null() {
        return core::ptr::null_mut::<layout_effective_run>();
    }
    return (e as *mut u8).offset(
        -(core::mem::offset_of!(layout_effective_run, draw_entry) as isize),
    ) as *mut layout_effective_run;
}

unsafe extern "C" fn layout_get_prev_text_run(
    layout: *const dwrite_textlayout,
    cur: *const layout_effective_run,
) -> *mut layout_effective_run {
    let mut e: *mut list = core::ptr::null_mut::<list>();
    if cur.is_null() {
        e = list_tail(core::ptr::addr_of!((*layout).text_runs) as *mut list) as *mut list;
    } else {
        e = list_prev(
            core::ptr::addr_of!((*layout).text_runs) as *mut list,
            core::ptr::addr_of!((*cur).draw_entry) as *mut list,
        ) as *mut list;
    }
    if e.is_null() {
        return core::ptr::null_mut::<layout_effective_run>();
    }
    (e as *mut u8).offset(
        -(core::mem::offset_of!(layout_effective_run, draw_entry) as isize),
    ) as *mut layout_effective_run
}

unsafe extern "C" fn layout_get_line_width(mut line: *mut layout_line) -> f32 {
    let mut run: *mut layout_effective_run = core::ptr::null_mut::<layout_effective_run>();
    let mut width: f32 = 0.0f32;
    run = ((*line).runs.next as *mut u8)
        .sub(core::mem::offset_of!(layout_effective_run, line_entry)) as *mut layout_effective_run;
    while core::ptr::addr_of!((*run).line_entry) != core::ptr::addr_of_mut!((*line).runs) as *const list {
        width += (*run).width;
        run = ((*run).line_entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_effective_run, line_entry)) as *mut layout_effective_run;
    }
    return width;
}

unsafe extern "C" fn should_skip_transform(m: *const DWRITE_MATRIX, det: *mut FLOAT) -> BOOL {
    *det = (*m).m11 * (*m).m22 - (*m).m12 * (*m).m21;
    return (!(memcmp(
        m as *const core::ffi::c_void,
        core::ptr::addr_of!(identity) as *const core::ffi::c_void,
        core::mem::size_of::<DWRITE_MATRIX>(),
    ) != 0)
        || fabsf(*det) <= 1e-10f32) as BOOL;
}

unsafe extern "C" fn layout_apply_snapping(vec: *mut D2D1_POINT_2F, skiptransform: BOOL, ppdip: FLOAT, m: *const DWRITE_MATRIX, det: FLOAT) {
    if skiptransform == 0 {
        let mut vec2: D2D1_POINT_2F = core::mem::zeroed();

        /* apply transform */
        (*vec).x *= ppdip;
        (*vec).y *= ppdip;

        vec2.x = (*m).m11 * (*vec).x + (*m).m21 * (*vec).y + (*m).dx;
        vec2.y = (*m).m12 * (*vec).x + (*m).m22 * (*vec).y + (*m).dy;

        /* snap */
        vec2.x = floorf(vec2.x + 0.5f32);
        vec2.y = floorf(vec2.y + 0.5f32);

        /* apply inverted transform, we don't care about X component at this point */
        (*vec).x = ((*m).m22 * vec2.x - (*m).m21 * vec2.y + (*m).m21 * (*m).dy - (*m).m22 * (*m).dx) / det;
        (*vec).x /= ppdip;

        (*vec).y = (-(*m).m12 * vec2.x + (*m).m11 * vec2.y - ((*m).m11 * (*m).dy - (*m).m12 * (*m).dx)) / det;
        (*vec).y /= ppdip;
    } else {
        (*vec).x = floorf((*vec).x * ppdip + 0.5f32) / ppdip;
        (*vec).y = floorf((*vec).y * ppdip + 0.5f32) / ppdip;
    }
}

unsafe extern "C" fn layout_apply_leading_alignment(layout: *mut dwrite_textlayout) {
    let is_rtl: BOOL = ((*layout).format.readingdir as ::core::ffi::c_uint
        == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    let mut run: *mut layout_effective_run;

    run = layout_get_next_effective_run(layout, core::ptr::null());
    while !run.is_null() {
        (*run).align_dx = 0.0f32;
        run = layout_get_next_effective_run(layout, run);
    }

    (*layout).metrics.left = if is_rtl != 0 {
        (*layout).metrics.layoutWidth - (*layout).metrics.width
    } else {
        0.0f32
    };
}

unsafe extern "C" fn layout_apply_trailing_alignment(layout: *mut dwrite_textlayout) {
    let is_rtl: bool = (*layout).format.readingdir as ::core::ffi::c_uint
        == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT as ::core::ffi::c_uint;
    let mut run: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
    let mut line: *mut layout_line = ::core::ptr::null_mut::<layout_line>();
    line = ((*layout).lines.next as *mut u8)
        .offset(-(core::mem::offset_of!(layout_line, entry) as isize)) as *mut layout_line;
    while core::ptr::addr_of_mut!((*line).entry) != core::ptr::addr_of_mut!((*layout).lines) {
        let width: f32 = layout_get_line_width(line);
        let mut shift: FLOAT = (*layout).metrics.layoutWidth - width as FLOAT;
        if is_rtl {
            shift *= -1.0f32;
        }
        run = ((*line).runs.next as *mut u8)
            .offset(-(core::mem::offset_of!(layout_effective_run, line_entry) as isize))
            as *mut layout_effective_run;
        while core::ptr::addr_of_mut!((*run).line_entry)
            != core::ptr::addr_of_mut!((*line).runs)
        {
            (*run).align_dx = shift as f32;
            run = ((*run).line_entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(layout_effective_run, line_entry) as isize))
                as *mut layout_effective_run;
        }
        line = ((*line).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(layout_line, entry) as isize)) as *mut layout_line;
    }
    (*layout).metrics.left = if is_rtl {
        0.0f32
    } else {
        (*layout).metrics.layoutWidth - (*layout).metrics.width
    };
}

unsafe extern "C" fn layout_get_centered_shift(
    layout: *const dwrite_textlayout,
    skiptransform: BOOL,
    width: FLOAT,
    det: FLOAT,
) -> FLOAT {
    if is_layout_gdi_compatible(layout) != 0 {
        let mut vec: D2D1_POINT_2F = D2D1_POINT_2F {
            x: (*layout).metrics.layoutWidth - width,
            y: 0.0f32,
        };
        layout_apply_snapping(
            core::ptr::addr_of_mut!(vec),
            skiptransform,
            (*layout).ppdip,
            core::ptr::addr_of!((*layout).transform),
            det,
        );
        return floorf(vec.x / 2.0f32);
    } else {
        return ((*layout).metrics.layoutWidth - width) / 2.0f32;
    }
}

unsafe extern "C" fn layout_apply_centered_alignment(layout: *mut dwrite_textlayout) {
    let is_rtl: BOOL = ((*layout).format.readingdir as ::core::ffi::c_uint
        == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT as ::core::ffi::c_uint) as BOOL;
    let mut run: *mut layout_effective_run = core::ptr::null_mut::<layout_effective_run>();
    let mut line: *mut layout_line = core::ptr::null_mut::<layout_line>();
    let mut skiptransform: BOOL;
    let mut det: FLOAT = 0.0;

    skiptransform = should_skip_transform(
        core::ptr::addr_of_mut!((*layout).transform),
        core::ptr::addr_of_mut!(det),
    );

    line = ((*layout).lines.next as *mut u8)
        .offset(-(core::mem::offset_of!(layout_line, entry) as isize)) as *mut layout_line;
    while core::ptr::addr_of_mut!((*line).entry) != core::ptr::addr_of_mut!((*layout).lines) {
        let width: FLOAT = layout_get_line_width(line);
        let mut shift: FLOAT = layout_get_centered_shift(layout, skiptransform, width, det);

        if is_rtl != 0 {
            shift *= -1.0f32;
        }

        run = ((*line).runs.next as *mut u8)
            .offset(-(core::mem::offset_of!(layout_effective_run, line_entry) as isize))
            as *mut layout_effective_run;
        while core::ptr::addr_of_mut!((*run).line_entry)
            != core::ptr::addr_of_mut!((*line).runs)
        {
            (*run).align_dx = shift;
            run = ((*run).line_entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(layout_effective_run, line_entry) as isize))
                as *mut layout_effective_run;
        }

        line = ((*line).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(layout_line, entry) as isize)) as *mut layout_line;
    }

    (*layout).metrics.left =
        ((*layout).metrics.layoutWidth - (*layout).metrics.width) / 2.0f32;
}

unsafe extern "C" fn layout_apply_text_alignment(layout: *mut dwrite_textlayout) {
    match (*layout).format.textalignment {
        DWRITE_TEXT_ALIGNMENT_LEADING => {
            layout_apply_leading_alignment(layout);
        }
        DWRITE_TEXT_ALIGNMENT_TRAILING => {
            layout_apply_trailing_alignment(layout);
        }
        DWRITE_TEXT_ALIGNMENT_CENTER => {
            layout_apply_centered_alignment(layout);
        }
        DWRITE_TEXT_ALIGNMENT_JUSTIFIED => {
            FIXME!("alignment %d not implemented\n", (*layout).format.textalignment);
        }
        _ => {}
    }
}

unsafe extern "C" fn layout_apply_par_alignment(layout: *mut dwrite_textlayout) {
    let mut run: *mut layout_effective_run = core::ptr::null_mut::<layout_effective_run>();
    let mut line: *mut layout_line = core::ptr::null_mut::<layout_line>();
    let mut origin_y: FLOAT = 0.0f32;

    match (*layout).format.paralign as u32 {
        DWRITE_PARAGRAPH_ALIGNMENT_NEAR => {
            origin_y = 0.0f32 as FLOAT;
        }
        DWRITE_PARAGRAPH_ALIGNMENT_FAR => {
            origin_y = (*layout).metrics.layoutHeight - (*layout).metrics.height;
        }
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER => {
            origin_y = (((*layout).metrics.layoutHeight as f32
                - (*layout).metrics.height as f32)
                / 2.0f32) as FLOAT;
        }
        _ => {}
    }

    (*layout).metrics.top = origin_y;

    line = ((*layout).lines.next as *mut u8).offset(
        -(core::mem::offset_of!(layout_line, entry) as isize),
    ) as *mut layout_line;
    while core::ptr::addr_of_mut!((*line).entry) != core::ptr::addr_of_mut!((*layout).lines) {
        let mut pos_y: f32 = origin_y as f32 + (*line).metrics.baseline as f32;

        run = ((*line).runs.next as *mut u8).offset(
            -(core::mem::offset_of!(layout_effective_run, line_entry) as isize),
        ) as *mut layout_effective_run;
        while core::ptr::addr_of_mut!((*run).line_entry) != core::ptr::addr_of_mut!((*line).runs) {
            /* Baseline is zero for textual runs */
            (*run).origin.y = pos_y - (*run).baseline;

            run = ((*run).line_entry.next as *mut u8).offset(
                -(core::mem::offset_of!(layout_effective_run, line_entry) as isize),
            ) as *mut layout_effective_run;
        }

        origin_y += (*line).metrics.height;

        line = ((*line).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(layout_line, entry) as isize),
        ) as *mut layout_line;
    }
}

unsafe extern "C" fn init_u_splitting_params_from_text_run(
    run: *const layout_effective_run,
    params: *mut layout_underline_splitting_params,
) {
    (*params).locale = (*(*run).run).u.regular.descr.localeName;
    (*params).effect = (*run).effect;
}

unsafe extern "C" fn is_same_u_splitting(
    left: *const layout_underline_splitting_params,
    right: *const layout_underline_splitting_params,
) -> BOOL {
    return ((*left).effect == (*right).effect
        && wcsicmp((*left).locale, (*right).locale) == 0) as BOOL;
}

unsafe extern "C" fn layout_add_underline(
    mut layout: *mut dwrite_textlayout,
    mut first: *mut layout_effective_run,
    mut last: *mut layout_effective_run,
) -> HRESULT {
    let mut thickness: FLOAT = 0.;
    let mut offset: FLOAT = 0.;
    let mut runheight: FLOAT = 0.;
    let mut cur: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
    let mut metrics: DWRITE_FONT_METRICS = DWRITE_FONT_METRICS {
        designUnitsPerEm: 0,
        ascent: 0,
        descent: 0,
        lineGap: 0,
        capHeight: 0,
        xHeight: 0,
        underlinePosition: 0,
        underlineThickness: 0,
        strikethroughPosition: 0,
        strikethroughThickness: 0,
    };
    if first == layout_get_prev_text_run(layout, last) {
        layout_get_text_run_font_metrics(layout, first, &raw mut metrics);
        thickness = metrics.underlineThickness as FLOAT * (*(*first).run).u.regular.run.fontEmSize
            / metrics.designUnitsPerEm as FLOAT;
        offset = metrics.underlinePosition as FLOAT * (*(*first).run).u.regular.run.fontEmSize
            / metrics.designUnitsPerEm as FLOAT;
        runheight = metrics.capHeight as FLOAT * (*(*first).run).u.regular.run.fontEmSize
            / metrics.designUnitsPerEm as FLOAT;
    } else {
        let mut width: FLOAT = 0.0f32;
        runheight = 0.0f32 as FLOAT;
        offset = runheight;
        thickness = offset;
        cur = first;
        loop {
            layout_get_text_run_font_metrics(layout, cur, &raw mut metrics);
            thickness += metrics.underlineThickness as ::core::ffi::c_float
                * (*(*cur).run).u.regular.run.fontEmSize as ::core::ffi::c_float
                / metrics.designUnitsPerEm as ::core::ffi::c_float
                * (*cur).width;
            offset += metrics.underlinePosition as ::core::ffi::c_float
                * (*(*cur).run).u.regular.run.fontEmSize as ::core::ffi::c_float
                / metrics.designUnitsPerEm as ::core::ffi::c_float
                * (*cur).width;
            runheight = if metrics.capHeight as FLOAT * (*(*cur).run).u.regular.run.fontEmSize
                / metrics.designUnitsPerEm as FLOAT
                > runheight
            {
                metrics.capHeight as FLOAT * (*(*cur).run).u.regular.run.fontEmSize
                    / metrics.designUnitsPerEm as FLOAT
            } else {
                runheight
            };
            width += (*cur).width;
            cur = layout_get_next_text_run(layout, cur);
            if !(cur != last) {
                break;
            }
        }
        thickness /= width;
        offset /= width;
    }
    cur = first;
    loop {
        let mut params: layout_underline_splitting_params = layout_underline_splitting_params {
            locale: ::core::ptr::null::<WCHAR>(),
            effect: ::core::ptr::null_mut::<IUnknown>(),
        };
        let mut prev_params: layout_underline_splitting_params =
            layout_underline_splitting_params {
                locale: ::core::ptr::null::<WCHAR>(),
                effect: ::core::ptr::null_mut::<IUnknown>(),
            };
        let mut next: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
        let mut w: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
        let mut u: *mut layout_underline = ::core::ptr::null_mut::<layout_underline>();
        init_u_splitting_params_from_text_run(cur, &raw mut prev_params);
        loop {
            next = layout_get_next_text_run(layout, cur);
            if !(next != last) {
                break;
            }
            init_u_splitting_params_from_text_run(next, &raw mut params);
            if is_same_u_splitting(&raw mut prev_params, &raw mut params) == 0 {
                break;
            }
            cur = next;
        }
        u = malloc(::core::mem::size_of::<layout_underline>() as size_t)
            as *mut layout_underline;
        if u.is_null() {
            return E_OUTOFMEMORY;
        }
        w = cur;
        (*u).u.width = 0.0f32 as FLOAT;
        while w != next {
            (*u).u.width += (*w).width;
            w = layout_get_next_text_run(layout, w);
        }
        (*u).u.thickness = thickness;
        (*u).u.offset = -offset;
        (*u).u.runHeight = runheight;
        (*u).u.readingDirection =
            (if (*cur).bidi_level as ::core::ffi::c_int & 1 != 0 {
                DWRITE_READING_DIRECTION_RIGHT_TO_LEFT as ::core::ffi::c_int
            } else {
                DWRITE_READING_DIRECTION_LEFT_TO_RIGHT as ::core::ffi::c_int
            }) as DWRITE_READING_DIRECTION;
        (*u).u.flowDirection = (*layout).format.flow;
        (*u).u.localeName = (*(*cur).run).u.regular.descr.localeName;
        (*u).u.measuringMode = (*layout).measuringmode;
        (*u).run = cur;
        list_add_tail(&raw mut (*layout).underlines, &raw mut (*u).entry);
        cur = next;
        if !(cur != last) {
            break;
        }
    }
    return S_OK;
}

unsafe extern "C" fn layout_get_last_run(layout: *const dwrite_textlayout) -> *mut regular_layout_run {
    let mut r: *mut layout_run = core::ptr::null_mut();
    let mut e: *mut list = core::ptr::null_mut();

    e = list_tail(core::ptr::addr_of!((*layout).runs) as *mut list);
    if e.is_null() {
        return core::ptr::null_mut();
    }
    r = LIST_ENTRY!(e, layout_run, entry);
    if (*r).kind != LAYOUT_RUN_REGULAR {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*r).u.regular);
}

unsafe extern "C" fn layout_set_dummy_line_metrics(mut layout: *mut dwrite_textlayout) -> HRESULT {
    let mut metrics: DWRITE_LINE_METRICS1 = DWRITE_LINE_METRICS1 {
        length: 0 as UINT32,
        trailingWhitespaceLength: 0,
        newlineLength: 0,
        height: 0.,
        baseline: 0.,
        isTrimmed: 0,
        leadingBefore: 0.,
        leadingAfter: 0.,
    };
    let mut fontmetrics: DWRITE_FONT_METRICS = DWRITE_FONT_METRICS {
        designUnitsPerEm: 0,
        ascent: 0,
        descent: 0,
        lineGap: 0,
        capHeight: 0,
        xHeight: 0,
        underlinePosition: 0,
        underlineThickness: 0,
        strikethroughPosition: 0,
        strikethroughThickness: 0,
    };
    let mut run: *mut regular_layout_run = ::core::ptr::null_mut::<regular_layout_run>();
    let mut fontface: *mut IDWriteFontFace = ::core::ptr::null_mut::<IDWriteFontFace>();
    let mut line: *mut layout_line = ::core::ptr::null_mut::<layout_line>();
    let mut size: ::core::ffi::c_float = 0.;
    let mut hr: HRESULT = 0;
    if (*layout).cluster_count != 0
        && (*(*layout)
            .clustermetrics
            .offset((*layout).cluster_count.wrapping_sub(1) as isize))
        .isNewline()
            == 0
    {
        return S_OK;
    }
    if (*layout).cluster_count == 0 {
        hr = layout_run_get_last_resort_font(
            layout,
            get_layout_range_by_pos(layout, 0),
            &raw mut fontface,
            &raw mut size,
        );
        if hr < 0 {
            return hr;
        }
    } else {
        run = layout_get_last_run(layout);
        if run.is_null() {
            return S_OK;
        } else {
            fontface = (*run).run.fontFace;
            IDWriteFontFace_AddRef(fontface);
            size = (*run).run.fontEmSize as ::core::ffi::c_float;
        }
    }
    layout_get_font_metrics(layout, fontface, size, &raw mut fontmetrics);
    layout_get_font_height(
        size,
        &raw mut fontmetrics,
        &raw mut metrics.baseline,
        &raw mut metrics.height,
    );
    IDWriteFontFace_Release(fontface);
    hr = layout_new_line(layout, &raw mut line);
    if hr >= 0 {
        layout_set_line_metrics(layout, line, &raw mut metrics);
    }
    return hr;
}

unsafe extern "C" fn layout_reorder_last(mut list: *mut reorder_entry) -> *mut reorder_entry {
    if list.is_null() {
        return core::ptr::null_mut();
    }
    while !(*list).next.is_null() {
        list = (*list).next;
    }
    return list;
}

unsafe extern "C" fn layout_reorder_append_run(
    list: *mut reorder_entry,
    run: *mut layout_effective_run,
) -> *mut reorder_entry {
    let mut entry: *mut reorder_entry = core::ptr::null_mut();
    entry = malloc(core::mem::size_of::<reorder_entry>()) as *mut reorder_entry;
    (*entry).run = run;
    (*entry).next = core::ptr::null_mut();

    if !list.is_null() {
        (*layout_reorder_last(list)).next = entry;
        return list;
    } else {
        return entry;
    }
}

unsafe extern "C" fn layout_reorder_prepend_run(
    list: *mut reorder_entry,
    run: *mut layout_effective_run,
) -> *mut reorder_entry {
    let mut entry: *mut reorder_entry = core::ptr::null_mut();
    entry = malloc(core::mem::size_of::<reorder_entry>()) as *mut reorder_entry;
    (*entry).run = run;
    (*entry).next = list;

    return entry;
}

unsafe extern "C" fn layout_reorder_concat(
    mut left: *mut reorder_entry,
    mut right: *mut reorder_entry,
) -> *mut reorder_entry {
    if !right.is_null() {
        if !left.is_null() {
            (*layout_reorder_last(left)).next = right;
        } else {
            left = right;
        }
    }

    return left;
}

unsafe extern "C" fn layout_reorder_get_min_level(
    mut list: *mut reorder_entry,
    mut count: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut min_level: ::core::ffi::c_int = (INT_MAX as i32);
    while {
        let fresh19 = count;
        count = count.wrapping_sub(1);
        fresh19 != 0
    } {
        min_level = min!(min_level, (*(*list).run).bidi_level as ::core::ffi::c_int);
        list = (*list).next;
    }
    return min_level;
}

unsafe extern "C" fn layout_reorder_runs_recursive(list: *mut reorder_entry, count: u32) -> *mut reorder_entry {
    let mut result: *mut reorder_entry = core::ptr::null_mut();
    let mut tmp_list: *mut reorder_entry;
    let mut level_start_node: *mut reorder_entry;
    let mut i: i32;
    let mut level_start_i: i32;
    let mut min_level: i32;

    if count == 0 {
        return core::ptr::null_mut();
    }

    min_level = layout_reorder_get_min_level(list, count);

    level_start_i = 0;
    level_start_node = list;
    tmp_list = list;
    i = 0;
    while (i as u32) < count {
        let run: *mut layout_effective_run = (*tmp_list).run;

        if (*run).bidi_level as i32 == min_level {
            if min_level % 2 != 0 {
                if i > level_start_i {
                    result = layout_reorder_concat(
                        layout_reorder_runs_recursive(level_start_node, (i - level_start_i) as u32),
                        result,
                    );
                }
                result = layout_reorder_prepend_run(result, run);
            } else {
                if i > level_start_i {
                    result = layout_reorder_concat(
                        result,
                        layout_reorder_runs_recursive(level_start_node, (i - level_start_i) as u32),
                    );
                }
                result = layout_reorder_append_run(result, run);
            }

            level_start_i = i + 1;
            level_start_node = (*tmp_list).next;
        }

        tmp_list = (*tmp_list).next;
        i += 1;
    }

    if min_level % 2 != 0 {
        if i > level_start_i {
            result = layout_reorder_concat(
                layout_reorder_runs_recursive(level_start_node, (i - level_start_i) as u32),
                result,
            );
        }
    } else {
        if i > level_start_i {
            result = layout_reorder_concat(
                result,
                layout_reorder_runs_recursive(level_start_node, (i - level_start_i) as u32),
            );
        }
    }

    return result;
}

unsafe extern "C" fn layout_free_reorder_result(mut list: *mut reorder_entry) {
    let mut cur: *mut reorder_entry;
    while !list.is_null() {
        cur = list;
        list = (*list).next;
        free(cur as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn layout_reorder_runs(line: *mut layout_line) {
    let mut logical_list: *mut reorder_entry = core::ptr::null_mut();
    let mut result: *mut reorder_entry;
    let mut cur: *mut reorder_entry;
    let mut run: *mut layout_effective_run;
    let mut next: *mut layout_effective_run;
    let mut needs_reordering: bool;
    let mut needs_reversing: bool;
    let mut count: u32 = 0;
    let mut all_even: bool;
    let mut all_odd: bool;

    all_even = ((*line).bidi.mask_or as i32 & 1) == 0;
    all_odd = ((*line).bidi.mask_and as i32 & 1) == 1;

    needs_reordering = !all_even && !all_odd;
    needs_reversing = all_odd;

    if needs_reordering || needs_reversing {
        /* Transfer to ordered list */
        run = ((*line).runs.next as *mut u8).offset(
            -(core::mem::offset_of!(layout_effective_run, line_entry) as isize),
        ) as *mut layout_effective_run;
        next = ((*run).line_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(layout_effective_run, line_entry) as isize),
        ) as *mut layout_effective_run;
        while core::ptr::addr_of_mut!((*run).line_entry) != core::ptr::addr_of_mut!((*line).runs) {
            logical_list = layout_reorder_append_run(logical_list, run);
            list_remove(core::ptr::addr_of_mut!((*run).line_entry));
            count = count.wrapping_add(1);
            run = next;
            next = ((*run).line_entry.next as *mut u8).offset(
                -(core::mem::offset_of!(layout_effective_run, line_entry) as isize),
            ) as *mut layout_effective_run;
        }

        if needs_reordering {
            result = layout_reorder_runs_recursive(logical_list, count);

            while !result.is_null() {
                cur = result;
                result = (*result).next;

                list_add_tail(
                    core::ptr::addr_of_mut!((*line).runs),
                    core::ptr::addr_of_mut!((*(*cur).run).line_entry),
                );
                free(cur as *mut core::ffi::c_void);
            }
        } else {
            while !logical_list.is_null() {
                cur = logical_list;
                logical_list = (*logical_list).next;

                list_add_head(
                    core::ptr::addr_of_mut!((*line).runs),
                    core::ptr::addr_of_mut!((*(*cur).run).line_entry),
                );
                free(cur as *mut core::ffi::c_void);
            }
        }

        layout_free_reorder_result(logical_list);
    }
}

unsafe extern "C" fn layout_add_line(
    layout: *mut dwrite_textlayout,
    first_cluster: UINT32,
    mut cluster_count: UINT32,
    textpos: *mut UINT32,
) -> HRESULT {
    let is_rtl: BOOL = if (*layout).format.readingdir == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT { 1 } else { 0 };
    let mut params: layout_final_splitting_params = layout_final_splitting_params {
        strikethrough: 0,
        underline: 0,
        effect: ::core::ptr::null_mut::<IUnknown>(),
    };
    let mut prev_params: layout_final_splitting_params = layout_final_splitting_params {
        strikethrough: 0,
        underline: 0,
        effect: ::core::ptr::null_mut::<IUnknown>(),
    };
    let mut sign_metrics: DWRITE_INLINE_OBJECT_METRICS = DWRITE_INLINE_OBJECT_METRICS {
        width: 0.0,
        height: 0.0,
        baseline: 0.0,
        supportsSideways: 0,
    };
    let mut count: UINT32 = 0;
    let mut length: UINT32 = 0;
    let mut start: UINT32 = 0;
    let mut end: UINT32 = 0;
    let mut pos: UINT32 = *textpos;
    let mut line_run: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
    let mut metrics: DWRITE_LINE_METRICS1 = DWRITE_LINE_METRICS1 {
        length: 0,
        trailingWhitespaceLength: 0,
        newlineLength: 0,
        height: 0.0,
        baseline: 0.0,
        isTrimmed: 0,
        leadingBefore: 0.0,
        leadingAfter: 0.0,
    };
    let mut descent: FLOAT = 0.0;
    let mut trailingspacewidth: FLOAT = 0.0;
    let mut append_trimming_run: bool = false;
    let mut run: *const layout_run = ::core::ptr::null::<layout_run>();
    let mut width: f32 = 0.0;
    let mut origin_x: f32 = 0.0;
    let mut line: *mut layout_line = ::core::ptr::null_mut::<layout_line>();
    let mut hr: HRESULT = 0;

    hr = layout_new_line(layout, &raw mut line);
    if hr < 0 {
        return hr;
    }

    /* Set trailing properties for current line */
    trailingspacewidth = 0.0;
    count = cluster_count;
    loop {
        let fresh = count;
        count = count.wrapping_sub(1);
        if !(fresh != 0) {
            break;
        }
        let cluster: *mut DWRITE_CLUSTER_METRICS =
            (*layout).clustermetrics.offset(first_cluster.wrapping_add(count) as isize);
        let lc: *mut layout_cluster =
            (*layout).clusters.offset(first_cluster.wrapping_add(count) as isize);
        let mut ch: WCHAR = 0;

        if (*cluster).isWhitespace() == 0 {
            break;
        }

        /* Every isNewline cluster is also isWhitespace, but not every
           newline character cluster has isNewline set, so go back to original string. */
        ch = *(*layout)
            .text
            .offset(((*(*lc).run).start_position as UINT32).wrapping_add((*lc).position) as isize);
        if (*cluster).length as ::core::ffi::c_int == 1
            && lb_is_newline_char(ch) != 0
        {
            metrics.newlineLength = metrics
                .newlineLength
                .wrapping_add((*cluster).length as UINT32);
        }

        metrics.trailingWhitespaceLength = metrics
            .trailingWhitespaceLength
            .wrapping_add((*cluster).length as UINT32);
        trailingspacewidth += (*cluster).width;
    }

    /* Line length includes every cluster. */
    let mut i: UINT32 = first_cluster;
    while i < first_cluster.wrapping_add(cluster_count) {
        metrics.length = metrics
            .length
            .wrapping_add((*(*layout).clustermetrics.offset(i as isize)).length as UINT32);
        i = i.wrapping_add(1);
    }

    /* Ignore trailing whitespaces, up to a newline. */
    while cluster_count != 0 {
        let cluster: UINT32 = first_cluster
            .wrapping_add(cluster_count)
            .wrapping_sub(1);

        if (*(*layout).clustermetrics.offset(cluster as isize)).isNewline() != 0 {
            break;
        }
        if (*(*layout).clustermetrics.offset(cluster as isize)).isWhitespace() == 0 {
            break;
        }

        cluster_count = cluster_count.wrapping_sub(1);
    }

    /* Does not include trailing space width */
    width = get_cluster_range_width(
        layout,
        first_cluster,
        first_cluster.wrapping_add(cluster_count),
    );

    /* Append trimming run if necessary */

    if width > (*layout).metrics.layoutWidth
        && cluster_count > 1
        && !(*layout).format.trimmingsign.is_null()
        && (*layout).format.trimming.granularity != DWRITE_TRIMMING_GRANULARITY_NONE
    {
        let mut trimmed_width: FLOAT = width;

        hr = IDWriteInlineObject_GetMetrics((*layout).format.trimmingsign, &raw mut sign_metrics);
        if hr >= 0 {
            while cluster_count != 0 {
                if trimmed_width + sign_metrics.width <= (*layout).metrics.layoutWidth {
                    break;
                }

                if (*layout).format.trimming.granularity == DWRITE_TRIMMING_GRANULARITY_CHARACTER {
                    cluster_count = cluster_count.wrapping_sub(1);
                    trimmed_width -= (*(*layout)
                        .clustermetrics
                        .offset(first_cluster.wrapping_add(cluster_count) as isize))
                    .width;
                } else {
                    /* DWRITE_TRIMMING_GRANULARITY_WORD */
                    while cluster_count != 0 {
                        cluster_count = cluster_count.wrapping_sub(1);
                        trimmed_width -= (*(*layout)
                            .clustermetrics
                            .offset(first_cluster.wrapping_add(cluster_count) as isize))
                        .width;
                        if (*(*layout)
                            .clustermetrics
                            .offset(first_cluster.wrapping_add(cluster_count) as isize))
                        .canWrapLineAfter()
                            != 0
                        {
                            break;
                        }
                    }
                }
            }

            append_trimming_run = true;
        } else {
            WARN!(
                "Failed to get trimming sign metrics, lines won't be trimmed, hr %#lx.\n",
                hr
            );
        }

        width = trimmed_width + sign_metrics.width;
    }

    layout_splitting_params_from_pos(layout, pos, &raw mut params);
    prev_params = params;
    run = (*(*layout).clusters.offset(first_cluster as isize)).run;

    /* Form runs from a range of clusters; this is what will be reported with DrawGlyphRun() */
    length = 0;
    start = first_cluster;
    end = first_cluster;
    while end < first_cluster.wrapping_add(cluster_count) {
        layout_splitting_params_from_pos(layout, pos, &raw mut params);

        if run != (*(*layout).clusters.offset(end as isize)).run
            || is_same_splitting_params(&raw mut prev_params, &raw mut params) == 0
        {
            hr = layout_add_effective_run(
                layout,
                run,
                start,
                end.wrapping_sub(start),
                line,
                &raw mut prev_params,
            );
            if hr < 0 {
                return hr;
            }

            run = (*(*layout).clusters.offset(end as isize)).run;
            start = end;
        }

        prev_params = params;
        pos = pos.wrapping_add((*(*layout).clustermetrics.offset(end as isize)).length as UINT32);
        length =
            length.wrapping_add((*(*layout).clustermetrics.offset(end as isize)).length as UINT32);
        end = end.wrapping_add(1);
    }

    /* Final run from what's left from cluster range */
    if end.wrapping_sub(start) != 0 {
        hr = layout_add_effective_run(
            layout,
            run,
            start,
            end.wrapping_sub(start),
            line,
            &raw mut prev_params,
        );
        if hr < 0 {
            return hr;
        }
    }

    if append_trimming_run {
        let mut trimming_sign: *mut layout_effective_run =
            ::core::ptr::null_mut::<layout_effective_run>();

        trimming_sign = calloc(
            1 as size_t,
            ::core::mem::size_of::<layout_effective_run>() as size_t,
        ) as *mut layout_effective_run;
        if trimming_sign.is_null() {
            return E_OUTOFMEMORY;
        }

        (*trimming_sign).start_position = ((*(*layout).clusters.offset(end as isize)).position
            as UINT32)
            .wrapping_add((*(*(*layout).clusters.offset(end as isize)).run).start_position)
            as UINT32;
        (*trimming_sign).length = metrics.length.wrapping_sub(length);
        (*trimming_sign).object = (*layout).format.trimmingsign;
        (*trimming_sign).width = sign_metrics.width;
        (*trimming_sign).baseline = sign_metrics.baseline;
        (*trimming_sign).line = line;

        (*trimming_sign).bidi_level = (*(*(*layout).clusters.offset(end as isize)).run)
            .u
            .regular
            .run
            .bidiLevel as UINT8;
        layout_line_update_bidi(line, (*trimming_sign).bidi_level);
        (*trimming_sign).trimming = true;

        (*trimming_sign).effect =
            layout_get_effect_from_pos(layout, (*trimming_sign).start_position);

        list_add_tail(
            &raw mut (*layout).inlineobjects,
            &raw mut (*trimming_sign).draw_entry,
        );
        list_add_tail(
            &raw mut (*layout).effective_runs,
            &raw mut (*trimming_sign).entry,
        );
        /* TODO: it's possible trimming sign should not appear in reordered list */
        list_add_tail(&raw mut (*line).runs, &raw mut (*trimming_sign).line_entry);
    }

    layout_reorder_runs(line);

    /* Position along baseline, and look for max baseline and descent for this line. */
    origin_x = if is_rtl != 0 {
        (*layout).metrics.layoutWidth - width
    } else {
        0.0
    };
    line_run = ((*line).runs.next as *mut u8).sub(
        core::mem::offset_of!(layout_effective_run, line_entry),
    ) as *mut layout_effective_run;
    while &raw mut (*line_run).line_entry != &raw mut (*line).runs {
        /* Regardless of the paragraph direction, origin location always matches run direction.
           This does not affect inline objects - those are always rendered from visually left side origin. */
        (*line_run).left = origin_x;
        (*line_run).origin.x = (*line_run).left;
        if (*line_run).object.is_null()
            && ((*line_run).bidi_level as ::core::ffi::c_int & 1) != 0
        {
            (*line_run).origin.x += (*line_run).width;
        }
        origin_x += (*line_run).width;
        line_run = ((*line_run).line_entry.next as *mut u8).sub(
            core::mem::offset_of!(layout_effective_run, line_entry),
        ) as *mut layout_effective_run;
    }

    /* Look for max baseline and descent for this line */
    run = (*(*layout).clusters.offset(first_cluster as isize)).run;
    metrics.baseline = (*run).baseline as FLOAT;
    descent = ((*run).height - (*run).baseline) as FLOAT;

    let mut cluster_1: UINT32 = first_cluster.wrapping_add(1);
    while cluster_1 < first_cluster.wrapping_add(cluster_count) {
        run = (*(*layout).clusters.offset(cluster_1 as isize)).run;

        metrics.baseline = max!(metrics.baseline, (*run).baseline as FLOAT);
        descent = max!(descent, (*run).height - (*run).baseline);
        cluster_1 = cluster_1.wrapping_add(1);
    }

    (*layout).metrics.width = max!(width, (*layout).metrics.width);
    (*layout).metrics.widthIncludingTrailingWhitespace = max!(
        width + trailingspacewidth,
        (*layout).metrics.widthIncludingTrailingWhitespace,
    );

    metrics.height = descent + metrics.baseline;

    metrics.isTrimmed = (append_trimming_run || width > (*layout).metrics.layoutWidth) as BOOL;

    *textpos = (*textpos).wrapping_add(metrics.length);

    layout_set_line_metrics(layout, line, &raw mut metrics);
    return hr;
}

unsafe extern "C" fn layout_set_line_positions(layout: *mut dwrite_textlayout) {
    let mut run: *mut layout_effective_run = core::ptr::null_mut();
    let mut line: *mut layout_line = core::ptr::null_mut();
    let mut origin_y: FLOAT = 0.0f32;

    /* Now all line info is here, update effective runs positions in flow direction */
    line = CONTAINING_RECORD!((*layout).lines.next, layout_line, entry);
    while core::ptr::addr_of_mut!((*line).entry) != core::ptr::addr_of_mut!((*layout).lines) {
        let mut pos_y: FLOAT;

        pos_y = origin_y + (*line).metrics.baseline;
        run = CONTAINING_RECORD!((*line).runs.next, layout_effective_run, line_entry);
        while core::ptr::addr_of_mut!((*run).line_entry) != core::ptr::addr_of_mut!((*line).runs) {
            /* Baseline is zero for textual runs */
            (*run).origin.y = pos_y - (*run).baseline;
            run = CONTAINING_RECORD!((*run).line_entry.next, layout_effective_run, line_entry);
        }

        origin_y += (*line).metrics.height;
        line = CONTAINING_RECORD!((*line).entry.next, layout_line, entry);
    }

    (*layout).metrics.height = origin_y;

    /* Initial paragraph alignment is always near */
    if (*layout).format.paralign != DWRITE_PARAGRAPH_ALIGNMENT_NEAR {
        layout_apply_par_alignment(layout);
    }
}

unsafe extern "C" fn layout_compute_lines(mut layout: *mut dwrite_textlayout) -> HRESULT {
    let mut remaining_clusters: UINT32 = (*layout).cluster_count;
    let mut cluster_count: UINT32 = 0;
    let mut wrap_mode: DWRITE_WORD_WRAPPING = (*layout).format.wrapping;
    let mut start_cluster: UINT32 = 0;
    let mut end_cluster: UINT32 = 0;
    let mut break_cluster: UINT32 = 0;
    let mut text_position: UINT32 = 0 as UINT32;
    let mut width: ::core::ffi::c_float = 0.0;
    let mut max_width: ::core::ffi::c_float = 0.0;
    let mut trims: bool = false;
    let mut wraps: bool = false;
    let mut hr: HRESULT = S_OK as HRESULT;

    wraps = wrap_mode as ::core::ffi::c_uint != DWRITE_WORD_WRAPPING_NO_WRAP as ::core::ffi::c_uint;
    trims = (*layout).format.trimming.granularity as ::core::ffi::c_uint
        != DWRITE_TRIMMING_GRANULARITY_NONE as ::core::ffi::c_uint
        && !(*layout).format.trimmingsign.is_null();

    start_cluster = 0 as UINT32;
    break_cluster = (*layout).cluster_count;
    max_width = (*layout).metrics.layoutWidth as ::core::ffi::c_float;
    while remaining_clusters != 0 {
        width = 0.0f32;
        end_cluster = start_cluster;
        while end_cluster < (*layout).cluster_count {
            if (*(*layout).clustermetrics.offset(end_cluster as isize)).isNewline() != 0 {
                break;
            }
            width += (*(*layout).clustermetrics.offset(end_cluster as isize)).width
                as ::core::ffi::c_float;
            if wraps as ::core::ffi::c_int != 0 && width > max_width {
                if end_cluster > start_cluster {
                    end_cluster = end_cluster.wrapping_sub(1);
                }
                break;
            } else {
                if (*(*layout).clustermetrics.offset(end_cluster as isize)).canWrapLineAfter() != 0
                {
                    break_cluster = end_cluster;
                }
                end_cluster = end_cluster.wrapping_add(1);
            }
        }
        end_cluster = min!(
            end_cluster,
            (*layout).cluster_count.wrapping_sub(1 as UINT32),
        );

        /* Adjust end cluster for wrapping. */
        if wraps as ::core::ffi::c_int != 0 && width > max_width {
            if (*(*layout).clustermetrics.offset(end_cluster as isize)).isWhitespace() == 0 {
                match wrap_mode as ::core::ffi::c_uint {
                    DWRITE_WORD_WRAPPING_EMERGENCY_BREAK => {
                        end_cluster = min!(end_cluster, break_cluster);
                    }
                    DWRITE_WORD_WRAPPING_WRAP | DWRITE_WORD_WRAPPING_WHOLE_WORD => {
                        if break_cluster < (*layout).cluster_count {
                            end_cluster = break_cluster;
                        } else if trims as ::core::ffi::c_int != 0
                            || wrap_mode as ::core::ffi::c_uint
                                == DWRITE_WORD_WRAPPING_WHOLE_WORD as ::core::ffi::c_uint
                        {
                            while end_cluster < (*layout).cluster_count {
                                if (*(*layout).clustermetrics.offset(end_cluster as isize))
                                    .canWrapLineAfter()
                                    as ::core::ffi::c_int
                                    != 0
                                    || (*(*layout).clustermetrics.offset(end_cluster as isize))
                                        .isNewline()
                                        as ::core::ffi::c_int
                                        != 0
                                {
                                    break;
                                }
                                end_cluster = end_cluster.wrapping_add(1);
                            }
                            end_cluster = min!(
                                end_cluster,
                                (*layout).cluster_count.wrapping_sub(1 as UINT32),
                            );
                        }
                    }
                    _ => {}
                }
            }
        }

        cluster_count = end_cluster
            .wrapping_sub(start_cluster)
            .wrapping_add(1 as UINT32);
        hr = layout_add_line(layout, start_cluster, cluster_count, &raw mut text_position);
        if hr < (0 as HRESULT) {
            break;
        }

        remaining_clusters = remaining_clusters.wrapping_sub(cluster_count);

        start_cluster = end_cluster.wrapping_add(1 as UINT32);
        break_cluster = (*layout).cluster_count;
    }

    return hr;
}

unsafe extern "C" fn layout_compute_effective_runs(mut layout: *mut dwrite_textlayout) -> HRESULT {
    let mut is_rtl: BOOL = ((*layout).format.readingdir as ::core::ffi::c_uint
        == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT as ::core::ffi::c_uint) as ::core::ffi::c_int;
    let mut run: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
    let mut first_underlined: *mut layout_effective_run =
        ::core::ptr::null_mut::<layout_effective_run>();
    let mut line: *mut layout_line = ::core::ptr::null_mut::<layout_line>();
    let mut hr: HRESULT = 0;
    if (*layout).recompute as ::core::ffi::c_int & RECOMPUTE_LINES as ::core::ffi::c_int == 0 {
        return S_OK;
    }
    free_layout_effective_runs(layout);
    hr = layout_compute(layout);
    if hr < 0 as HRESULT {
        return hr;
    }
    (*layout).metrics.lineCount = 0 as UINT32;
    (*layout).metrics.height = 0.0f32 as FLOAT;
    (*layout).metrics.width = 0.0f32 as FLOAT;
    (*layout).metrics.widthIncludingTrailingWhitespace = 0.0f32 as FLOAT;
    hr = layout_compute_lines(layout);
    if hr < 0 as HRESULT {
        return hr;
    }
    hr = layout_set_dummy_line_metrics(layout);
    if hr < 0 as HRESULT {
        return hr;
    }
    (*layout).metrics.left = (if is_rtl != 0 {
        (*layout).metrics.layoutWidth as ::core::ffi::c_float
            - (*layout).metrics.width as ::core::ffi::c_float
    } else {
        0.0f32
    }) as FLOAT;
    (*layout).metrics.top = 0.0f32 as FLOAT;
    (*layout).metrics.maxBidiReorderingDepth = 1 as UINT32;
    run = layout_get_next_text_run(layout, ::core::ptr::null::<layout_effective_run>());
    first_underlined = if !run.is_null() && (*run).underlined as ::core::ffi::c_int != 0 {
        run
    } else {
        ::core::ptr::null_mut::<layout_effective_run>()
    };
    line = ((*layout).lines.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_line, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut layout_line;
    while &raw mut (*line).entry != &raw mut (*layout).lines {
        while !run.is_null() && (*run).line == line {
            run = layout_get_next_text_run(layout, run);
            if !first_underlined.is_null() && (run.is_null() || !(*run).underlined) {
                layout_add_underline(layout, first_underlined, run);
                first_underlined = ::core::ptr::null_mut::<layout_effective_run>();
            } else if first_underlined.is_null()
                && !run.is_null()
                && (*run).underlined as ::core::ffi::c_int != 0
            {
                first_underlined = run;
            }
        }
        line = ((*line).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_line, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut layout_line;
    }
    layout_set_line_positions(layout);
    if (*layout).format.textalignment as ::core::ffi::c_uint
        != DWRITE_TEXT_ALIGNMENT_LEADING as ::core::ffi::c_uint
    {
        layout_apply_text_alignment(layout);
    }
    (*layout).recompute = ((*layout).recompute as ::core::ffi::c_int
        & !(RECOMPUTE_LINES as ::core::ffi::c_int)) as USHORT;
    return hr;
}

unsafe extern "C" fn is_same_layout_attrvalue(h: *const layout_range_header, attr: layout_range_attr_kind, value: *mut layout_range_attr_value) -> BOOL {
    let range_spacing: *const layout_range_spacing = h as *mut layout_range_spacing;
    let range_iface: *const layout_range_iface = h as *mut layout_range_iface;
    let range_bool: *const layout_range_bool = h as *mut layout_range_bool;
    let range: *const layout_range = h as *mut layout_range;

    match (attr as ::core::ffi::c_uint) as i32 {
        LAYOUT_RANGE_ATTR_WEIGHT => {
            return ((*range).weight == (*value).u.weight) as BOOL;
        }
        LAYOUT_RANGE_ATTR_STYLE => {
            return ((*range).style == (*value).u.style) as BOOL;
        }
        LAYOUT_RANGE_ATTR_STRETCH => {
            return ((*range).stretch == (*value).u.stretch) as BOOL;
        }
        LAYOUT_RANGE_ATTR_FONTSIZE => {
            return ((*range).fontsize == (*value).u.fontsize) as BOOL;
        }
        LAYOUT_RANGE_ATTR_INLINE => {
            return ((*range).object == (*value).u.object) as BOOL;
        }
        LAYOUT_RANGE_ATTR_EFFECT => {
            return ((*range_iface).iface == (*value).u.effect) as BOOL;
        }
        LAYOUT_RANGE_ATTR_UNDERLINE => {
            return ((*range_bool).value == (*value).u.underline) as BOOL;
        }
        LAYOUT_RANGE_ATTR_STRIKETHROUGH => {
            return ((*range_bool).value == (*value).u.strikethrough) as BOOL;
        }
        LAYOUT_RANGE_ATTR_PAIR_KERNING => {
            return ((*range).pair_kerning == (*value).u.pair_kerning) as BOOL;
        }
        LAYOUT_RANGE_ATTR_FONTCOLL => {
            return ((*range).collection == (*value).u.collection) as BOOL;
        }
        LAYOUT_RANGE_ATTR_LOCALE => {
            return (wcsicmp(
                core::ptr::addr_of!((*range).locale) as *const u16,
                (*value).u.locale as *const u16,
            ) == 0) as BOOL;
        }
        LAYOUT_RANGE_ATTR_FONTFAMILY => {
            return (wcscmp((*range).fontfamily as *const u16, (*value).u.fontfamily as *const u16) == 0)
                as BOOL;
        }
        LAYOUT_RANGE_ATTR_SPACING => {
            return ((*range_spacing).leading == (*value).u.spacing.leading
                && (*range_spacing).trailing == (*value).u.spacing.trailing
                && (*range_spacing).min_advance == (*value).u.spacing.min_advance) as BOOL;
        }
        LAYOUT_RANGE_ATTR_TYPOGRAPHY => {
            return ((*range_iface).iface == (*value).u.typography as *mut IUnknown) as BOOL;
        }
        _ => {}
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_same_layout_attributes(
    hleft: *const layout_range_header,
    hright: *const layout_range_header,
) -> BOOL {
    let kind = (*hleft).kind as u32;
    if kind == (LAYOUT_RANGE_REGULAR as layout_run_kind) {
        let left = hleft as *const layout_range;
        let right = hright as *const layout_range;
        return ((*left).weight == (*right).weight
            && (*left).style == (*right).style
            && (*left).stretch == (*right).stretch
            && (*left).fontsize == (*right).fontsize
            && (*left).object == (*right).object
            && (*left).pair_kerning == (*right).pair_kerning
            && (*left).collection == (*right).collection
            && wcsicmp(
                core::ptr::addr_of!((*left).locale) as *const u16,
                core::ptr::addr_of!((*right).locale) as *const u16,
            ) == 0
            && wcscmp((*left).fontfamily, (*right).fontfamily) == 0) as BOOL;
    } else if kind == (LAYOUT_RANGE_UNDERLINE as layout_run_kind) || kind == (LAYOUT_RANGE_STRIKETHROUGH as layout_run_kind) {
        let left = hleft as *const layout_range_bool;
        let right = hright as *const layout_range_bool;
        return ((*left).value == (*right).value) as BOOL;
    } else if kind == (LAYOUT_RANGE_EFFECT as layout_run_kind) || kind == (LAYOUT_RANGE_TYPOGRAPHY as layout_run_kind) {
        let left = hleft as *const layout_range_iface;
        let right = hright as *const layout_range_iface;
        return ((*left).iface == (*right).iface) as BOOL;
    } else if kind == (LAYOUT_RANGE_SPACING as layout_run_kind) {
        let left = hleft as *const layout_range_spacing;
        let right = hright as *const layout_range_spacing;
        return ((*left).leading == (*right).leading
            && (*left).trailing == (*right).trailing
            && (*left).min_advance == (*right).min_advance) as BOOL;
    } else {
        FIXME!("unknown range kind %d\n", (*hleft).kind);
        return (FALSE) as BOOL;
    }
}

unsafe extern "C" fn is_same_text_range(left: *const DWRITE_TEXT_RANGE, right: *const DWRITE_TEXT_RANGE) -> BOOL {
    return ((*left).startPosition == (*right).startPosition && (*left).length == (*right).length) as BOOL;
}

unsafe extern "C" fn alloc_layout_range(
    mut layout: *mut dwrite_textlayout,
    mut r: *const DWRITE_TEXT_RANGE,
    mut kind: layout_range_kind,
) -> *mut layout_range_header {
    let mut h: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    match (kind as ::core::ffi::c_uint) as i32 {
        LAYOUT_RANGE_REGULAR => {
            let mut range: *mut layout_range = core::ptr::null_mut::<layout_range>();
            range = calloc(
                1 as size_t,
                core::mem::size_of::<layout_range>() as size_t,
            ) as *mut layout_range;
            if range.is_null() {
                return core::ptr::null_mut::<layout_range_header>();
            }
            (*range).weight = (*layout).format.weight;
            (*range).style = (*layout).format.style;
            (*range).stretch = (*layout).format.stretch;
            (*range).fontsize = (*layout).format.fontsize as FLOAT;
            (*range).fontfamily = wcsdup((*layout).format.family_name) as *mut WCHAR;
            if (*range).fontfamily.is_null() {
                free(range as *mut ::core::ffi::c_void);
                return core::ptr::null_mut::<layout_range_header>();
            }
            (*range).collection = (*layout).format.collection;
            if !(*range).collection.is_null() {
                IDWriteFontCollection_AddRef((*range).collection);
            }
            wcscpy(
                core::ptr::addr_of_mut!((*range).locale) as *mut WCHAR,
                (*layout).format.locale,
            );
            h = core::ptr::addr_of_mut!((*range).h);
        }
        LAYOUT_RANGE_UNDERLINE | LAYOUT_RANGE_STRIKETHROUGH => {
            let mut range_0: *mut layout_range_bool =
                core::ptr::null_mut::<layout_range_bool>();
            range_0 = calloc(
                1 as size_t,
                core::mem::size_of::<layout_range_bool>() as size_t,
            ) as *mut layout_range_bool;
            if range_0.is_null() {
                return core::ptr::null_mut::<layout_range_header>();
            }
            h = core::ptr::addr_of_mut!((*range_0).h);
        }
        LAYOUT_RANGE_EFFECT | LAYOUT_RANGE_TYPOGRAPHY => {
            let mut range_1: *mut layout_range_iface =
                core::ptr::null_mut::<layout_range_iface>();
            range_1 = calloc(
                1 as size_t,
                core::mem::size_of::<layout_range_iface>() as size_t,
            ) as *mut layout_range_iface;
            if range_1.is_null() {
                return core::ptr::null_mut::<layout_range_header>();
            }
            h = core::ptr::addr_of_mut!((*range_1).h);
        }
        LAYOUT_RANGE_SPACING => {
            let mut range_2: *mut layout_range_spacing =
                core::ptr::null_mut::<layout_range_spacing>();
            range_2 = calloc(
                1 as size_t,
                core::mem::size_of::<layout_range_spacing>() as size_t,
            ) as *mut layout_range_spacing;
            if range_2.is_null() {
                return core::ptr::null_mut::<layout_range_header>();
            }
            h = core::ptr::addr_of_mut!((*range_2).h);
        }
        _ => {
            FIXME!("unknown range kind %d\n", kind as ::core::ffi::c_uint);
            return core::ptr::null_mut::<layout_range_header>();
        }
    }
    (*h).kind = (kind) as i32;
    (*h).range = *r;
    return h;
}

unsafe extern "C" fn alloc_layout_range_from(
    h: *mut layout_range_header,
    r: *const DWRITE_TEXT_RANGE,
) -> *mut layout_range_header {
    let mut ret: *mut layout_range_header = core::ptr::null_mut();

    match ((*h).kind as u32) as i32 {
        LAYOUT_RANGE_REGULAR => {
            let from: *mut layout_range = h as *mut layout_range;
            let mut range: *mut layout_range = core::ptr::null_mut();

            range = malloc(core::mem::size_of::<layout_range>() as size_t) as *mut layout_range;
            if range.is_null() {
                return core::ptr::null_mut();
            }

            *range = *from;
            (*range).fontfamily = wcsdup((*from).fontfamily) as *mut WCHAR;
            if (*range).fontfamily.is_null() {
                free(range as *mut core::ffi::c_void);
                return core::ptr::null_mut();
            }

            /* update refcounts */
            if !(*range).object.is_null() {
                IDWriteInlineObject_AddRef((*range).object);
            }
            if !(*range).collection.is_null() {
                IDWriteFontCollection_AddRef((*range).collection);
            }
            ret = &raw mut (*range).h;
        }
        LAYOUT_RANGE_UNDERLINE | LAYOUT_RANGE_STRIKETHROUGH => {
            let strike: *mut layout_range_bool =
                malloc(core::mem::size_of::<layout_range_bool>() as size_t) as *mut layout_range_bool;
            if strike.is_null() {
                return core::ptr::null_mut();
            }

            *strike = *(h as *mut layout_range_bool);
            ret = &raw mut (*strike).h;
        }
        LAYOUT_RANGE_EFFECT | LAYOUT_RANGE_TYPOGRAPHY => {
            let effect: *mut layout_range_iface =
                malloc(core::mem::size_of::<layout_range_iface>() as size_t) as *mut layout_range_iface;
            if effect.is_null() {
                return core::ptr::null_mut();
            }

            *effect = *(h as *mut layout_range_iface);
            if !(*effect).iface.is_null() {
                IUnknown_AddRef((*effect).iface);
            }
            ret = &raw mut (*effect).h;
        }
        LAYOUT_RANGE_SPACING => {
            let spacing: *mut layout_range_spacing =
                malloc(core::mem::size_of::<layout_range_spacing>() as size_t) as *mut layout_range_spacing;
            if spacing.is_null() {
                return core::ptr::null_mut();
            }

            *spacing = *(h as *mut layout_range_spacing);
            ret = &raw mut (*spacing).h;
        }
        _ => {
            FIXME!("unknown range kind %d\n", (*h).kind as core::ffi::c_int);
            return core::ptr::null_mut();
        }
    }

    (*ret).range = *r;
    return ret;
}

unsafe extern "C" fn free_layout_range(h: *mut layout_range_header) {
    if h.is_null() {
        return;
    }

    match ((*h).kind as u32) as i32 {
        LAYOUT_RANGE_REGULAR => {
            let range: *mut layout_range = h as *mut layout_range;

            if !(*range).object.is_null() {
                IDWriteInlineObject_Release((*range).object);
            }
            if !(*range).collection.is_null() {
                IDWriteFontCollection_Release((*range).collection);
            }
            free((*range).fontfamily as *mut core::ffi::c_void);
        }
        LAYOUT_RANGE_EFFECT | LAYOUT_RANGE_TYPOGRAPHY => {
            let range: *mut layout_range_iface = h as *mut layout_range_iface;

            if !(*range).iface.is_null() {
                IUnknown_Release((*range).iface);
            }
        }
        _ => {}
    }

    free(h as *mut core::ffi::c_void);
}

unsafe extern "C" fn free_layout_ranges_list(mut layout: *mut dwrite_textlayout) {
    let mut cur: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    let mut cur2: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    cur = ((*layout).ranges.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).ranges) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_layout_range(cur);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_range_header;
    }
    cur = ((*layout).underline_ranges.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).underline_ranges) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_layout_range(cur);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_range_header;
    }
    cur = ((*layout).strike_ranges.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).strike_ranges) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_layout_range(cur);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_range_header;
    }
    cur = ((*layout).effects.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).effects) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_layout_range(cur);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_range_header;
    }
    cur = ((*layout).spacing.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).spacing) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_layout_range(cur);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_range_header;
    }
    cur = ((*layout).typographies.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_range_header, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_range_header;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*layout).typographies) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_layout_range(cur);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_range_header, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_range_header;
    }
}

unsafe extern "C" fn find_outer_range(
    ranges: *mut list,
    range: *const DWRITE_TEXT_RANGE,
) -> *mut layout_range_header {
    let mut cur: *mut layout_range_header;
    cur = ((*ranges).next as *mut u8).offset(
        -(core::mem::offset_of!(layout_range_header, entry) as isize),
    ) as *mut layout_range_header;
    while &raw mut (*cur).entry != ranges {
        if (*cur).range.startPosition > (*range).startPosition {
            return core::ptr::null_mut();
        }
        if (*cur).range.startPosition.wrapping_add((*cur).range.length)
            < (*range).startPosition.wrapping_add((*range).length)
            && (*range).startPosition < (*cur).range.startPosition.wrapping_add((*cur).range.length)
        {
            return core::ptr::null_mut();
        }
        if (*cur).range.startPosition.wrapping_add((*cur).range.length)
            >= (*range).startPosition.wrapping_add((*range).length)
        {
            return cur;
        }
        cur = ((*cur).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(layout_range_header, entry) as isize),
        ) as *mut layout_range_header;
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn set_layout_range_iface_attr(mut dest: *mut *mut IUnknown, mut value: *mut IUnknown) -> BOOL {
    if *dest == value {
        return (FALSE) as BOOL;
    }
    if !(*dest).is_null() {
        IUnknown_Release(*dest);
    }
    *dest = value;
    if !(*dest).is_null() {
        IUnknown_AddRef(*dest);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn set_layout_range_attrval(
    mut h: *mut layout_range_header,
    mut attr: layout_range_attr_kind,
    mut value: *mut layout_range_attr_value,
) -> BOOL {
    let mut dest_spacing: *mut layout_range_spacing = h as *mut layout_range_spacing;
    let mut dest_iface: *mut layout_range_iface = h as *mut layout_range_iface;
    let mut dest_bool: *mut layout_range_bool = h as *mut layout_range_bool;
    let mut dest: *mut layout_range = h as *mut layout_range;
    let mut changed: BOOL = (FALSE) as BOOL;
    match (attr as ::core::ffi::c_uint) as i32 {
        LAYOUT_RANGE_ATTR_WEIGHT => {
            changed = ((*dest).weight as ::core::ffi::c_uint
                != (*value).u.weight as ::core::ffi::c_uint)
                as ::core::ffi::c_int as BOOL;
            (*dest).weight = (*value).u.weight;
        }
        LAYOUT_RANGE_ATTR_STYLE => {
            changed = ((*dest).style as ::core::ffi::c_uint
                != (*value).u.style as ::core::ffi::c_uint)
                as ::core::ffi::c_int as BOOL;
            (*dest).style = (*value).u.style;
        }
        LAYOUT_RANGE_ATTR_STRETCH => {
            changed = ((*dest).stretch as ::core::ffi::c_uint
                != (*value).u.stretch as ::core::ffi::c_uint)
                as ::core::ffi::c_int as BOOL;
            (*dest).stretch = (*value).u.stretch;
        }
        LAYOUT_RANGE_ATTR_FONTSIZE => {
            changed = ((*dest).fontsize != (*value).u.fontsize) as ::core::ffi::c_int as BOOL;
            (*dest).fontsize = (*value).u.fontsize;
        }
        LAYOUT_RANGE_ATTR_INLINE => {
            changed = set_layout_range_iface_attr(
                &raw mut (*dest).object as *mut *mut IUnknown,
                (*value).u.object as *mut IUnknown,
            );
        }
        LAYOUT_RANGE_ATTR_EFFECT => {
            changed = set_layout_range_iface_attr(&raw mut (*dest_iface).iface, (*value).u.effect);
        }
        LAYOUT_RANGE_ATTR_UNDERLINE => {
            changed = ((*dest_bool).value != (*value).u.underline) as ::core::ffi::c_int as BOOL;
            (*dest_bool).value = (*value).u.underline;
        }
        LAYOUT_RANGE_ATTR_STRIKETHROUGH => {
            changed =
                ((*dest_bool).value != (*value).u.strikethrough) as ::core::ffi::c_int as BOOL;
            (*dest_bool).value = (*value).u.strikethrough;
        }
        LAYOUT_RANGE_ATTR_PAIR_KERNING => {
            changed =
                ((*dest).pair_kerning != (*value).u.pair_kerning) as ::core::ffi::c_int as BOOL;
            (*dest).pair_kerning = (*value).u.pair_kerning;
        }
        LAYOUT_RANGE_ATTR_FONTCOLL => {
            changed = set_layout_range_iface_attr(
                &raw mut (*dest).collection as *mut *mut IUnknown,
                (*value).u.collection as *mut IUnknown,
            );
        }
        LAYOUT_RANGE_ATTR_LOCALE => {
            changed = (wcsicmp(
                &raw mut (*dest).locale as *mut WCHAR,
                (*value).u.locale as *const wchar_t,
            ) != 0) as ::core::ffi::c_int as BOOL;
            if changed != 0 {
                wcscpy(
                    &raw mut (*dest).locale as *mut wchar_t,
                    (*value).u.locale as *const wchar_t,
                );
                wcslwr(&raw mut (*dest).locale as *mut wchar_t);
            }
        }
        LAYOUT_RANGE_ATTR_FONTFAMILY => {
            changed = (wcscmp(
                (*dest).fontfamily,
                (*value).u.fontfamily as *const wchar_t,
            ) != 0) as ::core::ffi::c_int as BOOL;
            if changed != 0 {
                free((*dest).fontfamily as *mut ::core::ffi::c_void);
                (*dest).fontfamily =
                    wcsdup((*value).u.fontfamily as *const wchar_t) as *mut WCHAR;
            }
        }
        LAYOUT_RANGE_ATTR_SPACING => {
            changed = ((*dest_spacing).leading != (*value).u.spacing.leading
                || (*dest_spacing).trailing != (*value).u.spacing.trailing
                || (*dest_spacing).min_advance != (*value).u.spacing.min_advance)
                as ::core::ffi::c_int as BOOL;
            (*dest_spacing).leading = (*value).u.spacing.leading;
            (*dest_spacing).trailing = (*value).u.spacing.trailing;
            (*dest_spacing).min_advance = (*value).u.spacing.min_advance;
        }
        LAYOUT_RANGE_ATTR_TYPOGRAPHY => {
            changed = set_layout_range_iface_attr(
                &raw mut (*dest_iface).iface,
                (*value).u.typography as *mut IUnknown,
            );
        }
        _ => {}
    }
    return changed;
}

unsafe extern "C" fn is_in_layout_range(outer: *const DWRITE_TEXT_RANGE, inner: *const DWRITE_TEXT_RANGE) -> BOOL {
    return ((*inner).startPosition >= (*outer).startPosition
        && (*inner).startPosition.wrapping_add((*inner).length)
            <= (*outer).startPosition.wrapping_add((*outer).length)) as BOOL;
}

unsafe extern "C" fn return_range(h: *const layout_range_header, r: *mut DWRITE_TEXT_RANGE) -> HRESULT {
    if !r.is_null() {
        *r = (*h).range;
    }
    return S_OK;
}

unsafe extern "C" fn set_layout_range_attr(
    mut layout: *mut dwrite_textlayout,
    mut attr: layout_range_attr_kind,
    mut value: *mut layout_range_attr_value,
) -> HRESULT {
    let mut cur: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    let mut right: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    let mut left: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    let mut outer: *mut layout_range_header = ::core::ptr::null_mut::<layout_range_header>();
    let mut changed: BOOL = (FALSE) as BOOL;
    let mut ranges: *mut list = ::core::ptr::null_mut::<list>();
    let mut r: DWRITE_TEXT_RANGE = DWRITE_TEXT_RANGE {
        startPosition: 0,
        length: 0,
    };
    if (*value).range.length == 0 {
        return S_OK;
    }
    if (!(0 as UINT32)).wrapping_sub((*value).range.startPosition)
        < (*value).range.length
    {
        return E_INVALIDARG;
    }
    match (attr as ::core::ffi::c_uint) as i32 {
        LAYOUT_RANGE_ATTR_WEIGHT
        | LAYOUT_RANGE_ATTR_STYLE
        | LAYOUT_RANGE_ATTR_STRETCH
        | LAYOUT_RANGE_ATTR_FONTSIZE
        | LAYOUT_RANGE_ATTR_INLINE
        | LAYOUT_RANGE_ATTR_PAIR_KERNING
        | LAYOUT_RANGE_ATTR_FONTCOLL
        | LAYOUT_RANGE_ATTR_LOCALE
        | LAYOUT_RANGE_ATTR_FONTFAMILY => {
            ranges = &raw mut (*layout).ranges;
        }
        LAYOUT_RANGE_ATTR_UNDERLINE => {
            ranges = &raw mut (*layout).underline_ranges;
        }
        LAYOUT_RANGE_ATTR_STRIKETHROUGH => {
            ranges = &raw mut (*layout).strike_ranges;
        }
        LAYOUT_RANGE_ATTR_EFFECT => {
            ranges = &raw mut (*layout).effects;
        }
        LAYOUT_RANGE_ATTR_SPACING => {
            ranges = &raw mut (*layout).spacing;
        }
        LAYOUT_RANGE_ATTR_TYPOGRAPHY => {
            ranges = &raw mut (*layout).typographies;
        }
        _ => {
            WINE_FIXME!("unknown attr kind %d\n", attr as ::core::ffi::c_uint);
            return E_FAIL;
        }
    }
    'done: {
        outer = find_outer_range(ranges, &raw mut (*value).range);
        if !outer.is_null() {
            if is_same_layout_attrvalue(outer, attr, value) != 0 {
                return S_OK;
            }
            if is_same_text_range(&raw mut (*outer).range, &raw mut (*value).range) != 0 {
                changed = set_layout_range_attrval(outer, attr, value);
                break 'done;
            } else if (*value).range.startPosition == (*outer).range.startPosition {
                left = alloc_layout_range_from(outer, &raw mut (*value).range);
                if left.is_null() {
                    return E_OUTOFMEMORY;
                }
                changed = set_layout_range_attrval(left, attr, value);
                list_add_before(&raw mut (*outer).entry, &raw mut (*left).entry);
                (*outer).range.startPosition = (*outer)
                    .range
                    .startPosition
                    .wrapping_add((*value).range.length);
                (*outer).range.length = (*outer).range.length.wrapping_sub((*value).range.length);
                break 'done;
            } else if (*value)
                .range
                .startPosition
                .wrapping_add((*value).range.length)
                == (*outer)
                    .range
                    .startPosition
                    .wrapping_add((*outer).range.length)
            {
                right = alloc_layout_range_from(outer, &raw mut (*value).range);
                if right.is_null() {
                    return E_OUTOFMEMORY;
                }
                changed = set_layout_range_attrval(right, attr, value);
                list_add_after(&raw mut (*outer).entry, &raw mut (*right).entry);
                (*outer).range.length = (*outer).range.length.wrapping_sub((*value).range.length);
                break 'done;
            } else {
                r.startPosition = (*value)
                    .range
                    .startPosition
                    .wrapping_add((*value).range.length);
                r.length = (*outer)
                    .range
                    .length
                    .wrapping_add((*outer).range.startPosition)
                    .wrapping_sub(r.startPosition);
                right = alloc_layout_range_from(outer, &raw mut r);
                cur = alloc_layout_range_from(outer, &raw mut (*value).range);
                if right.is_null() || cur.is_null() {
                    free_layout_range(right);
                    free_layout_range(cur);
                    return E_OUTOFMEMORY;
                }
                (*outer).range.length = (*value)
                    .range
                    .startPosition
                    .wrapping_sub((*outer).range.startPosition);
                set_layout_range_attrval(cur, attr, value);
                list_add_after(&raw mut (*outer).entry, &raw mut (*cur).entry);
                list_add_after(&raw mut (*cur).entry, &raw mut (*right).entry);
                (*layout).recompute = RECOMPUTE_EVERYTHING as USHORT;
                return S_OK;
            }
        } else {
            left = get_layout_range_header_by_pos(ranges, (*value).range.startPosition);
            if (*left).range.startPosition == (*value).range.startPosition {
                changed = set_layout_range_attrval(left, attr, value);
            } else {
                r.startPosition = (*value).range.startPosition;
                r.length = (*left)
                    .range
                    .length
                    .wrapping_sub((*value).range.startPosition)
                    .wrapping_add((*left).range.startPosition);
                (*left).range.length = (*left).range.length.wrapping_sub(r.length);
                cur = alloc_layout_range_from(left, &raw mut r);
                changed = set_layout_range_attrval(cur, attr, value);
                list_add_after(&raw mut (*left).entry, &raw mut (*cur).entry);
            }
            cur = (list_next(ranges, &raw mut (*left).entry) as *mut ::core::ffi::c_char)
                .offset(
                    -(core::mem::offset_of!(layout_range_header, entry)
                        as ::core::ffi::c_ulonglong as isize),
                ) as *mut layout_range_header;
            while !cur.is_null()
                && is_in_layout_range(&raw mut (*value).range, &raw mut (*cur).range) != 0
            {
                changed |= set_layout_range_attrval(cur, attr, value);
                cur = (list_next(ranges, &raw mut (*cur).entry)
                    as *mut ::core::ffi::c_char)
                    .offset(
                        -(core::mem::offset_of!(layout_range_header, entry)
                            as ::core::ffi::c_ulonglong as isize),
                    ) as *mut layout_range_header;
            }
            if !cur.is_null()
                && (*cur).range.startPosition
                    < (*value)
                        .range
                        .startPosition
                        .wrapping_add((*value).range.length)
            {
                r.startPosition = (*cur).range.startPosition;
                r.length = (*value)
                    .range
                    .startPosition
                    .wrapping_add((*value).range.length)
                    .wrapping_sub((*cur).range.startPosition);
                left = alloc_layout_range_from(cur, &raw mut r);
                changed |= set_layout_range_attrval(left, attr, value);
                (*cur).range.startPosition = (*cur)
                    .range
                    .startPosition
                    .wrapping_add((*left).range.length);
                (*cur).range.length = (*cur).range.length.wrapping_sub((*left).range.length);
                list_add_before(&raw mut (*cur).entry, &raw mut (*left).entry);
            }
        }
    }
    if changed != 0 {
        let mut next: *mut list = ::core::ptr::null_mut::<list>();
        let mut i: *mut list = ::core::ptr::null_mut::<list>();
        (*layout).recompute = RECOMPUTE_EVERYTHING as USHORT;
        i = list_head(ranges);
        loop {
            next = list_next(ranges, i);
            if next.is_null() {
                break;
            }
            let mut next_range: *mut layout_range_header =
                (next as *mut ::core::ffi::c_char).offset(
                    -(core::mem::offset_of!(layout_range_header, entry)
                        as ::core::ffi::c_ulonglong as isize),
                ) as *mut layout_range_header;
            cur = (i as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(layout_range_header, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut layout_range_header;
            if is_same_layout_attributes(cur, next_range) != 0 {
                (*cur).range.length = (*cur).range.length.wrapping_add((*next_range).range.length);
                list_remove(next);
                free_layout_range(next_range);
            } else {
                i = list_next(ranges, i);
            }
        }
    }

    return S_OK;
}

unsafe extern "C" fn get_string_attribute_ptr(range: *const layout_range, kind: layout_range_attr_kind) -> *const WCHAR {
    let mut str: *const WCHAR = core::ptr::null::<WCHAR>();

    match (kind as ::core::ffi::c_uint) as i32 {
        LAYOUT_RANGE_ATTR_LOCALE => {
            str = core::ptr::addr_of!((*range).locale) as *const WCHAR;
        }
        LAYOUT_RANGE_ATTR_FONTFAMILY => {
            str = (*range).fontfamily;
        }
        _ => {
            str = core::ptr::null::<WCHAR>();
        }
    }

    return str;
}

unsafe extern "C" fn get_string_attribute_length(layout: *const dwrite_textlayout, kind: layout_range_attr_kind, position: UINT32, length: *mut UINT32, r: *mut DWRITE_TEXT_RANGE) -> HRESULT {
    let mut range: *mut layout_range;
    let mut str: *const WCHAR;

    range = get_layout_range_by_pos(layout, position);
    if range.is_null() {
        *length = 0;
        return S_OK;
    }

    str = get_string_attribute_ptr(range, kind);
    *length = wcslen(str) as UINT32;
    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "C" fn get_string_attribute_value(
    layout: *const dwrite_textlayout,
    kind: layout_range_attr_kind,
    position: UINT32,
    ret: *mut WCHAR,
    length: UINT32,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut range: *mut layout_range = core::ptr::null_mut();
    let mut str: *const WCHAR = core::ptr::null();

    if length == 0 {
        return E_INVALIDARG;
    }

    *ret.offset(0 as isize) = 0;
    range = get_layout_range_by_pos(layout, position);
    if range.is_null() {
        return E_INVALIDARG;
    }

    str = get_string_attribute_ptr(range, kind);
    if (length as u64)
        < (wcslen(str as *const wchar_t) as u64)
            .wrapping_add(1 as u64)
    {
        return E_NOT_SUFFICIENT_BUFFER;
    }

    wcscpy(ret as *mut wchar_t, str as *const wchar_t);
    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_QueryInterface(iface: *mut IDWriteTextLayout4, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    *obj = core::ptr::null_mut();

    if (IsEqualIID!(riid, &raw const IID_IDWriteTextLayout4) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextLayout3) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextLayout2) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextLayout1) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextLayout) != 0)
        || (IsEqualIID!(riid, &raw const IID_IUnknown) != 0)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if (IsEqualIID!(riid, &raw const IID_IDWriteTextFormat3) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextFormat2) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextFormat1) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteTextFormat) != 0)
    {
        *obj = core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface) as *mut core::ffi::c_void;
    }

    if !(*obj).is_null() {
        IDWriteTextLayout4_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritetextlayout_AddRef(iface: *mut IDWriteTextLayout4) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*layout).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    return refcount;
}

unsafe extern "system" fn dwritetextlayout_Release(iface: *mut IDWriteTextLayout4) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*layout).refcount) as *mut i32) as ULONG;

    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);

    if refcount == 0 {
        IDWriteFactory7_Release((*layout).factory);
        if !(*layout).system_collection.is_null() {
            IDWriteFontCollection_Release((*layout).system_collection);
        }
        free_layout_ranges_list(layout);
        free_layout_effective_runs(layout);
        free_layout_runs(layout);
        release_format_data(core::ptr::addr_of_mut!((*layout).format));
        free((*layout).nominal_breakpoints as *mut core::ffi::c_void);
        free((*layout).actual_breakpoints as *mut core::ffi::c_void);
        free((*layout).clustermetrics as *mut core::ffi::c_void);
        free((*layout).clusters as *mut core::ffi::c_void);
        free((*layout).text as *mut core::ffi::c_void);
        free(layout as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dwritetextlayout_SetTextAlignment(iface: *mut IDWriteTextLayout4, alignment: DWRITE_TEXT_ALIGNMENT) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetTextAlignment(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), alignment);
}

unsafe extern "system" fn dwritetextlayout_SetParagraphAlignment(
    iface: *mut IDWriteTextLayout4,
    alignment: DWRITE_PARAGRAPH_ALIGNMENT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetParagraphAlignment(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), alignment);
}
unsafe extern "system" fn dwritetextlayout_SetWordWrapping(iface: *mut IDWriteTextLayout4, wrapping: DWRITE_WORD_WRAPPING) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetWordWrapping(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), wrapping);
}

unsafe extern "system" fn dwritetextlayout_SetReadingDirection(
    iface: *mut IDWriteTextLayout4,
    direction: DWRITE_READING_DIRECTION,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetReadingDirection(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), direction);
}

unsafe extern "system" fn dwritetextlayout_SetFlowDirection(
    iface: *mut IDWriteTextLayout4,
    direction: DWRITE_FLOW_DIRECTION,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetFlowDirection(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), direction);
}

unsafe extern "system" fn dwritetextlayout_SetIncrementalTabStop(
    iface: *mut IDWriteTextLayout4,
    tabstop: FLOAT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetIncrementalTabStop(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), tabstop);
}

unsafe extern "system" fn dwritetextlayout_SetTrimming(
    iface: *mut IDWriteTextLayout4,
    trimming: *const DWRITE_TRIMMING,
    trimming_sign: *mut IDWriteInlineObject,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_SetTrimming(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), trimming, trimming_sign);
}

unsafe extern "system" fn dwritetextlayout_SetLineSpacing(
    iface: *mut IDWriteTextLayout4,
    spacing: DWRITE_LINE_SPACING_METHOD,
    line_spacing: FLOAT,
    baseline: FLOAT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat1_SetLineSpacing(
        core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface) as *mut IDWriteTextFormat1,
        spacing,
        line_spacing,
        baseline,
    );
}

unsafe extern "system" fn dwritetextlayout_GetTextAlignment(iface: *mut IDWriteTextLayout4) -> DWRITE_TEXT_ALIGNMENT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetTextAlignment(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetParagraphAlignment(iface: *mut IDWriteTextLayout4) -> DWRITE_PARAGRAPH_ALIGNMENT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetParagraphAlignment(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetWordWrapping(iface: *mut IDWriteTextLayout4) -> DWRITE_WORD_WRAPPING {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetWordWrapping(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetReadingDirection(iface: *mut IDWriteTextLayout4) -> DWRITE_READING_DIRECTION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetReadingDirection(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetFlowDirection(iface: *mut IDWriteTextLayout4) -> DWRITE_FLOW_DIRECTION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFlowDirection(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetIncrementalTabStop(iface: *mut IDWriteTextLayout4) -> FLOAT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetIncrementalTabStop(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetTrimming(
    iface: *mut IDWriteTextLayout4,
    options: *mut DWRITE_TRIMMING,
    trimming_sign: *mut *mut IDWriteInlineObject,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetTrimming(
        core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface),
        options,
        trimming_sign,
    );
}

unsafe extern "system" fn dwritetextlayout_GetLineSpacing(
    iface: *mut IDWriteTextLayout4,
    method: *mut DWRITE_LINE_SPACING_METHOD,
    spacing: *mut FLOAT,
    baseline: *mut FLOAT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat_GetLineSpacing(
        core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface) as *mut IDWriteTextFormat,
        method,
        spacing,
        baseline,
    );
}
unsafe extern "system" fn dwritetextlayout_GetFontCollection(iface: *mut IDWriteTextLayout4, collection: *mut *mut IDWriteFontCollection) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontCollection(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), collection);
}

unsafe extern "system" fn dwritetextlayout_GetFontFamilyNameLength(iface: *mut IDWriteTextLayout4) -> UINT32 {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontFamilyNameLength(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetFontFamilyName(iface: *mut IDWriteTextLayout4, name: *mut WCHAR, size: UINT32) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontFamilyName(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), name, size);
}

unsafe extern "system" fn dwritetextlayout_GetFontWeight(iface: *mut IDWriteTextLayout4) -> DWRITE_FONT_WEIGHT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontWeight(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetFontStyle(iface: *mut IDWriteTextLayout4) -> DWRITE_FONT_STYLE {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontStyle(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetFontStretch(iface: *mut IDWriteTextLayout4) -> DWRITE_FONT_STRETCH {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontStretch(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetFontSize(iface: *mut IDWriteTextLayout4) -> FLOAT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetFontSize(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetLocaleNameLength(iface: *mut IDWriteTextLayout4) -> UINT32 {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetLocaleNameLength(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout_GetLocaleName(iface: *mut IDWriteTextLayout4, name: *mut WCHAR, size: UINT32) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    return IDWriteTextFormat3_GetLocaleName(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), name, size);
}

unsafe extern "system" fn dwritetextlayout_SetMaxWidth(iface: *mut IDWriteTextLayout4, maxWidth: FLOAT) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut changed: BOOL;

    if maxWidth < 0.0f32 {
        return E_INVALIDARG;
    }

    changed = ((*layout).metrics.layoutWidth != maxWidth) as BOOL;
    (*layout).metrics.layoutWidth = maxWidth;

    if changed != 0 {
        (*layout).recompute |= (RECOMPUTE_LINES_AND_OVERHANGS) as u16;
    }
    return S_OK;
}

unsafe extern "system" fn dwritetextlayout_SetMaxHeight(iface: *mut IDWriteTextLayout4, maxHeight: FLOAT) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut changed: BOOL = 0;

    if maxHeight < 0.0f32 {
        return E_INVALIDARG;
    }

    changed = ((*layout).metrics.layoutHeight != maxHeight) as BOOL;
    (*layout).metrics.layoutHeight = maxHeight;

    if changed != 0 {
        (*layout).recompute = ((*layout).recompute as i32 | RECOMPUTE_LINES_AND_OVERHANGS as i32) as USHORT;
    }
    return S_OK;
}
unsafe extern "system" fn dwritetextlayout_SetFontCollection(
    iface: *mut IDWriteTextLayout4,
    collection: *mut IDWriteFontCollection,
    mut range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    WINE_TRACE!("%p, %p, %s.\n", iface, collection, debugstr_range(core::ptr::addr_of_mut!(range)));
    value.range = range;
    value.u.collection = collection;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_FONTCOLL) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}
unsafe extern "system" fn dwritetextlayout_SetFontFamilyName(
    iface: *mut IDWriteTextLayout4,
    name: *const WCHAR,
    range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut range = range;
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    WINE_TRACE!("%p, %s, %s.\n", iface, debugstr_w(name), debugstr_range(core::ptr::addr_of_mut!(range)));

    if name.is_null() {
        return E_INVALIDARG;
    }

    value.range = range;
    value.u.fontfamily = name;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_FONTFAMILY) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn dwritetextlayout_SetFontWeight(iface: *mut IDWriteTextLayout4, weight: DWRITE_FONT_WEIGHT, mut range: DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    TRACE!("%p, %d, %s.\n", iface, weight as u32, debugstr_range(&raw mut range));

    if (weight as UINT32) > DWRITE_FONT_WEIGHT_ULTRA_BLACK {
        return E_INVALIDARG;
    }

    value.range = range;
    value.u.weight = weight;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_WEIGHT) as layout_range_attr_kind, &raw mut value);
}
unsafe extern "system" fn dwritetextlayout_SetFontStyle(
    iface: *mut IDWriteTextLayout4,
    style: DWRITE_FONT_STYLE,
    mut range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    WINE_TRACE!("%p, %d, %s.\n", iface, style as ::core::ffi::c_uint, debugstr_range(core::ptr::addr_of_mut!(range)));

    if (style as UINT32) > (DWRITE_FONT_STYLE_ITALIC as UINT32) {
        return E_INVALIDARG;
    }

    value.range = range;
    value.u.style = style;
    return set_layout_range_attr(
        layout,
        (LAYOUT_RANGE_ATTR_STYLE) as layout_range_attr_kind,
        core::ptr::addr_of_mut!(value),
    );
}
unsafe extern "system" fn dwritetextlayout_SetFontStretch(iface: *mut IDWriteTextLayout4, stretch: DWRITE_FONT_STRETCH, range: DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    if stretch == DWRITE_FONT_STRETCH_UNDEFINED || (stretch as UINT32) > DWRITE_FONT_STRETCH_ULTRA_EXPANDED {
        return E_INVALIDARG;
    }

    value.range = range;
    value.u.stretch = stretch;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_STRETCH) as layout_range_attr_kind, &mut value as *mut layout_range_attr_value);
}

unsafe extern "system" fn dwritetextlayout_SetFontSize(iface: *mut IDWriteTextLayout4, size: FLOAT, mut range: DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    WINE_TRACE!("%p, %.8e, %s.\n", iface, size as f64, debugstr_range(core::ptr::addr_of_mut!(range)));
    if size <= 0.0f32 {
        return E_INVALIDARG;
    }
    value.range = range;
    value.u.fontsize = size;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_FONTSIZE) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}
unsafe extern "system" fn dwritetextlayout_SetUnderline(
    mut iface: *mut IDWriteTextLayout4,
    mut underline: BOOL,
    mut range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();
    WINE_TRACE!("%p, %d, %s.\n", iface, underline, debugstr_range(core::ptr::addr_of_mut!(range)));
    value.range = range;
    value.u.underline = underline;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_UNDERLINE) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn dwritetextlayout_SetStrikethrough(iface: *mut IDWriteTextLayout4, strikethrough: BOOL, mut range: DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();
    WINE_TRACE!("%p, %d, %s.\n", iface, strikethrough, debugstr_range(&raw mut range));
    value.range = range;
    value.u.strikethrough = strikethrough;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_STRIKETHROUGH) as layout_range_attr_kind, &raw mut value);
}

unsafe extern "system" fn dwritetextlayout_SetDrawingEffect(iface: *mut IDWriteTextLayout4, effect: *mut IUnknown, mut range: DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    TRACE!("%p, %p, %s.\n", iface, effect, debugstr_range(&raw mut range));

    value.range = range;
    value.u.effect = effect;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_EFFECT) as layout_range_attr_kind, &raw mut value);
}

unsafe extern "system" fn dwritetextlayout_SetInlineObject(
    iface: *mut IDWriteTextLayout4,
    object: *mut IDWriteInlineObject,
    range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    value.range = range;
    value.u.object = object;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_INLINE) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn dwritetextlayout_SetTypography(iface: *mut IDWriteTextLayout4, typography: *mut IDWriteTypography, mut range: DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();
    WINE_TRACE!("%p, %p, %s.\n", iface, typography, debugstr_range(core::ptr::addr_of_mut!(range)));
    value.range = range;
    value.u.typography = typography;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_TYPOGRAPHY) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn dwritetextlayout_SetLocaleName(
    iface: *mut IDWriteTextLayout4,
    locale: *const WCHAR,
    range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut range = range;
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = layout_range_attr_value {
        range: DWRITE_TEXT_RANGE {
            startPosition: 0,
            length: 0,
        },
        u: layout_range_attr_value_u {
            weight: 0 as DWRITE_FONT_WEIGHT,
        },
    };
    WINE_TRACE!("%p, %s, %s.\n", iface, debugstr_w(locale), debugstr_range(core::ptr::addr_of_mut!(range)));
    if locale.is_null()
        || wcslen(locale) as u64
            > (LOCALE_NAME_MAX_LENGTH - 1) as u64
    {
        return E_INVALIDARG;
    }
    value.range = range;
    value.u.locale = locale;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_LOCALE) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}
unsafe extern "system" fn dwritetextlayout_GetMaxWidth(iface: *mut IDWriteTextLayout4) -> FLOAT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return (*layout).metrics.layoutWidth;
}
unsafe extern "system" fn dwritetextlayout_GetMaxHeight(iface: *mut IDWriteTextLayout4) -> FLOAT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return (*layout).metrics.layoutHeight;
}

unsafe extern "system" fn dwritetextlayout_layout_GetFontCollection(iface: *mut IDWriteTextLayout4, position: UINT32, collection: *mut *mut IDWriteFontCollection, r: *mut DWRITE_TEXT_RANGE) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range;

    range = get_layout_range_by_pos(layout, position);
    *collection = (*range).collection;
    if !(*collection).is_null() {
        IDWriteFontCollection_AddRef(*collection);
    }

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetFontFamilyNameLength(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    length: *mut UINT32,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return get_string_attribute_length(layout, (LAYOUT_RANGE_ATTR_FONTFAMILY) as layout_range_attr_kind, position, length, r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetFontFamilyName(
    mut iface: *mut IDWriteTextLayout4,
    mut position: UINT32,
    mut name: *mut WCHAR,
    mut length: UINT32,
    mut r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return get_string_attribute_value(layout, (LAYOUT_RANGE_ATTR_FONTFAMILY) as layout_range_attr_kind, position, name, length, r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetFontWeight(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    weight: *mut DWRITE_FONT_WEIGHT,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range = core::ptr::null_mut();

    range = get_layout_range_by_pos(layout, position);
    *weight = (*range).weight;

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}
unsafe extern "system" fn dwritetextlayout_layout_GetFontStyle(
    mut iface: *mut IDWriteTextLayout4,
    mut position: UINT32,
    mut style: *mut DWRITE_FONT_STYLE,
    mut r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range = core::ptr::null_mut::<layout_range>();
    WINE_TRACE!("%p, %u, %p, %p.\n", iface, position, style, r);
    range = get_layout_range_by_pos(layout, position);
    *style = (*range).style;
    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetFontStretch(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    stretch: *mut DWRITE_FONT_STRETCH,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range;

    TRACE!("%p, %u, %p, %p.\n", iface, position, stretch, r);

    range = get_layout_range_by_pos(layout, position);
    *stretch = (*range).stretch;
    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetFontSize(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    size: *mut FLOAT,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range = core::ptr::null_mut::<layout_range>();
    WINE_TRACE!("%p, %u, %p, %p.\n", iface, position, size, r);
    range = get_layout_range_by_pos(layout, position);
    *size = (*range).fontsize;
    return return_range(&raw mut (*range).h, r);
}

unsafe extern "system" fn dwritetextlayout_GetUnderline(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    underline: *mut BOOL,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range_bool = core::ptr::null_mut::<layout_range_bool>();

    TRACE!("%p, %u, %p, %p.\n", iface, position, underline, r);

    range = get_layout_range_header_by_pos(core::ptr::addr_of_mut!((*layout).underline_ranges), position)
        as *mut layout_range_bool;
    *underline = (*range).value;

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_GetStrikethrough(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    strikethrough: *mut BOOL,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range_bool;

    range = get_layout_range_header_by_pos(core::ptr::addr_of_mut!((*layout).strike_ranges), position) as *mut layout_range_bool;
    *strikethrough = (*range).value;

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_GetDrawingEffect(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    effect: *mut *mut IUnknown,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range_iface;

    range = get_layout_range_header_by_pos(core::ptr::addr_of_mut!((*layout).effects), position)
        as *mut layout_range_iface;
    *effect = (*range).iface;
    if !(*effect).is_null() {
        IUnknown_AddRef(*effect);
    }

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_GetInlineObject(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    object: *mut *mut IDWriteInlineObject,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range = core::ptr::null_mut::<layout_range>();
    WINE_TRACE!("%p, %u, %p, %p.\n", iface, position, object, r);
    range = get_layout_range_by_pos(layout, position);
    *object = (*range).object;
    if !(*object).is_null() {
        IDWriteInlineObject_AddRef(*object);
    }
    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout_GetTypography(
    mut iface: *mut IDWriteTextLayout4,
    mut position: UINT32,
    mut typography: *mut *mut IDWriteTypography,
    mut r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range_iface = ::core::ptr::null_mut::<layout_range_iface>();
    WINE_TRACE!("%p, %u, %p, %p.\n", iface, position, typography, r);
    range = get_layout_range_header_by_pos(&raw mut (*layout).typographies, position)
        as *mut layout_range_iface;
    *typography = (*range).iface as *mut IDWriteTypography;
    if !(*typography).is_null() {
        IDWriteTypography_AddRef(*typography);
    }
    return return_range(&raw mut (*range).h, r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetLocaleNameLength(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    length: *mut UINT32,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return get_string_attribute_length(layout, (LAYOUT_RANGE_ATTR_LOCALE) as layout_range_attr_kind, position, length, r);
}

unsafe extern "system" fn dwritetextlayout_layout_GetLocaleName(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    locale: *mut WCHAR,
    length: UINT32,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    TRACE!(
        "%p, %u, %p, %u, %p.\n",
        iface,
        position,
        locale,
        length,
        r
    );

    return get_string_attribute_value(
        layout,
        (LAYOUT_RANGE_ATTR_LOCALE) as layout_range_attr_kind,
        position,
        locale,
        length,
        r,
    );
}

unsafe extern "C" fn renderer_apply_snapping(coord: FLOAT, skiptransform: BOOL, ppdip: FLOAT, det: FLOAT, m: *const DWRITE_MATRIX) -> FLOAT {
    let mut vec: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };
    let mut vec2: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };

    if skiptransform == 0 {
        /* apply transform */
        vec.x = 0.0f32;
        vec.y = coord * ppdip;

        vec2.x = (*m).m11 * vec.x + (*m).m21 * vec.y + (*m).dx;
        vec2.y = (*m).m12 * vec.x + (*m).m22 * vec.y + (*m).dy;

        /* snap */
        vec2.x = floorf(vec2.x + 0.5f32);
        vec2.y = floorf(vec2.y + 0.5f32);

        /* apply inverted transform, we don't care about X component at this point */
        vec.y = (-(*m).m12 * vec2.x + (*m).m11 * vec2.y - ((*m).m11 * (*m).dy - (*m).m12 * (*m).dx)) / det;
        vec.y /= ppdip;
    } else {
        vec.y = floorf(coord * ppdip + 0.5f32) / ppdip;
    }

    return vec.y;
}
unsafe extern "system" fn dwritetextlayout_Draw(
    mut iface: *mut IDWriteTextLayout4,
    mut context: *mut ::core::ffi::c_void,
    mut renderer: *mut IDWriteTextRenderer,
    mut origin_x: FLOAT,
    mut origin_y: FLOAT,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut disabled: BOOL = (FALSE) as BOOL;
    let mut skiptransform: BOOL = (FALSE) as BOOL;
    let mut run: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
    let mut s: *mut layout_strikethrough = ::core::ptr::null_mut::<layout_strikethrough>();
    let mut u: *mut layout_underline = ::core::ptr::null_mut::<layout_underline>();
    let mut det: FLOAT = 0.0f32;
    let mut ppdip: FLOAT = 0.0f32;
    let mut m: DWRITE_MATRIX = DWRITE_MATRIX {
        m11: 0.0f32,
        m12: 0.0f32,
        m21: 0.0f32,
        m22: 0.0f32,
        dx: 0.0f32,
        dy: 0.0f32,
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p, %p, %.8e, %.8e.\n", iface, context, renderer, origin_x as ::core::ffi::c_double, origin_y as ::core::ffi::c_double);

    hr = layout_compute_effective_runs(layout);
    if (hr) < 0 {
        return hr;
    }

    hr = IDWriteTextRenderer_IsPixelSnappingDisabled(renderer, context, &raw mut disabled);
    if (hr) < 0 {
        return hr;
    }

    if disabled == 0 {
        hr = IDWriteTextRenderer_GetPixelsPerDip(renderer, context, &raw mut ppdip);
        if (hr) < 0 {
            return hr;
        }

        hr = IDWriteTextRenderer_GetCurrentTransform(renderer, context, &raw mut m);
        if (hr) < 0 {
            return hr;
        }

        /* it's only allowed to have a diagonal/antidiagonal transform matrix */
        if ppdip <= 0.0f32
            || m.m11 * m.m22 != 0.0f32 && (m.m12 != 0.0f32 || m.m21 != 0.0f32)
            || m.m12 * m.m21 != 0.0f32 && (m.m11 != 0.0f32 || m.m22 != 0.0f32)
        {
            disabled = (TRUE) as BOOL;
        } else {
            skiptransform = should_skip_transform(&raw mut m, &raw mut det);
        }
    }

    /* 1. Textual runs */
    run = ((*layout).text_runs.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_effective_run, draw_entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_effective_run;
    while &raw mut (*run).draw_entry != &raw mut (*layout).text_runs {
        let mut regular: *const regular_layout_run = &raw const (*(*run).run).u.regular;
        let mut start_glyph: UINT32 =
            *(*regular).clustermap.offset((*run).start as isize) as UINT32;
        let mut descr: DWRITE_GLYPH_RUN_DESCRIPTION = DWRITE_GLYPH_RUN_DESCRIPTION {
            localeName: ::core::ptr::null::<WCHAR>(),
            string: ::core::ptr::null::<WCHAR>(),
            stringLength: 0,
            clusterMap: ::core::ptr::null::<UINT16>(),
            textPosition: 0,
        };
        let mut glyph_run: DWRITE_GLYPH_RUN = DWRITE_GLYPH_RUN {
            fontFace: ::core::ptr::null_mut::<IDWriteFontFace>(),
            fontEmSize: 0.0f32,
            glyphCount: 0,
            glyphIndices: ::core::ptr::null::<UINT16>(),
            glyphAdvances: ::core::ptr::null::<FLOAT>(),
            glyphOffsets: ::core::ptr::null::<DWRITE_GLYPH_OFFSET>(),
            isSideways: 0,
            bidiLevel: 0,
        };

        /* Everything but cluster map will be reused from nominal run, as we only need
           to adjust some pointers. Cluster map however is rebuilt when effective run is added,
           it can't be reused because it has to start with 0 index for each reported run. */
        glyph_run = (*regular).run;
        glyph_run.glyphCount = (*run).glyphcount;

        /* fixup glyph data arrays */
        glyph_run.glyphIndices = glyph_run.glyphIndices.offset(start_glyph as isize);
        glyph_run.glyphAdvances = glyph_run.glyphAdvances.offset(start_glyph as isize);
        glyph_run.glyphOffsets = glyph_run.glyphOffsets.offset(start_glyph as isize);

        /* description */
        descr = (*regular).descr;
        descr.stringLength = (*run).length;
        descr.string = descr.string.offset((*run).start as isize);
        descr.clusterMap = (*run).clustermap;
        descr.textPosition = descr.textPosition.wrapping_add((*run).start);

        /* return value is ignored */
        IDWriteTextRenderer_DrawGlyphRun(
            renderer,
            context,
            (*run).origin.x as FLOAT + (*run).align_dx as FLOAT + origin_x,
            if disabled != 0 {
                (*run).origin.y as FLOAT + origin_y
            } else {
                renderer_apply_snapping(
                    (*run).origin.y as FLOAT + origin_y,
                    skiptransform,
                    ppdip,
                    det,
                    &raw mut m,
                )
            },
            (*layout).measuringmode,
            &raw mut glyph_run,
            &raw mut descr,
            (*run).effect,
        );
        run = ((*run).draw_entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_effective_run, draw_entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_effective_run;
    }

    /* 2. Inline objects */
    run = ((*layout).inlineobjects.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_effective_run, draw_entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_effective_run;
    while &raw mut (*run).draw_entry != &raw mut (*layout).inlineobjects {
        IDWriteTextRenderer_DrawInlineObject(
            renderer,
            context,
            (*run).origin.x as FLOAT + (*run).align_dx as FLOAT + origin_x,
            if disabled != 0 {
                (*run).origin.y as FLOAT + origin_y
            } else {
                renderer_apply_snapping(
                    (*run).origin.y as FLOAT + origin_y,
                    skiptransform,
                    ppdip,
                    det,
                    &raw mut m,
                )
            },
            (*run).object,
            (*run).is_sideways as BOOL,
            (*run).bidi_level as BOOL & 1,
            (*run).effect,
        );
        run = ((*run).draw_entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_effective_run, draw_entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_effective_run;
    }

    /* 3. Underlines */
    u = ((*layout).underlines.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_underline, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut layout_underline;
    while &raw mut (*u).entry != &raw mut (*layout).underlines {
        /* horizontal underline always grows from left to right, width is always added to origin regardless of run direction */
        IDWriteTextRenderer_DrawUnderline(
            renderer,
            context,
            (if is_run_rtl((*u).run) != 0 {
                (*(*u).run).origin.x as FLOAT - (*(*u).run).width as FLOAT
            } else {
                (*(*u).run).origin.x as FLOAT
            }) + (*(*u).run).align_dx as FLOAT
                + origin_x,
            if disabled != 0 {
                (*(*u).run).origin.y as FLOAT + origin_y
            } else {
                renderer_apply_snapping(
                    (*(*u).run).origin.y as FLOAT + origin_y,
                    skiptransform,
                    ppdip,
                    det,
                    &raw mut m,
                )
            },
            &raw mut (*u).u,
            (*(*u).run).effect,
        );
        u = ((*u).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_underline, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_underline;
    }

    /* 4. Strikethrough */
    s = ((*layout).strikethrough.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(layout_strikethrough, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut layout_strikethrough;
    while &raw mut (*s).entry != &raw mut (*layout).strikethrough {
        IDWriteTextRenderer_DrawStrikethrough(
            renderer,
            context,
            (*(*s).run).origin.x as FLOAT + (*(*s).run).align_dx as FLOAT + origin_x,
            if disabled != 0 {
                (*(*s).run).origin.y as FLOAT + origin_y
            } else {
                renderer_apply_snapping(
                    (*(*s).run).origin.y as FLOAT + origin_y,
                    skiptransform,
                    ppdip,
                    det,
                    &raw mut m,
                )
            },
            &raw mut (*s).s,
            (*(*s).run).effect,
        );
        s = ((*s).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_strikethrough, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_strikethrough;
    }

    return S_OK;
}
unsafe extern "system" fn dwritetextlayout_GetLineMetrics(
    iface: *mut IDWriteTextLayout4,
    metrics: *mut DWRITE_LINE_METRICS,
    max_count: UINT32,
    count: *mut UINT32,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut line_count: ::core::ffi::c_uint;
    let mut line: *mut layout_line;
    let mut hr: HRESULT;

    TRACE!(
        "%p, %p, %u, %p.\n",
        iface,
        metrics,
        max_count,
        count
    );

    hr = layout_compute_effective_runs(layout);
    if hr < 0 {
        return hr;
    }

    if !metrics.is_null() {
        line_count = min!(max_count, (*layout).metrics.lineCount) as ::core::ffi::c_uint;
        line = ((*layout).lines.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(layout_line, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut layout_line;
        while core::ptr::addr_of_mut!((*line).entry)
            != core::ptr::addr_of_mut!((*layout).lines)
        {
            if i >= line_count {
                break;
            }
            let fresh36 = i;
            i = i.wrapping_add(1);
            memcpy(
                metrics.offset(fresh36 as isize) as *mut DWRITE_LINE_METRICS
                    as *mut ::core::ffi::c_void,
                core::ptr::addr_of_mut!((*line).metrics) as *const ::core::ffi::c_void,
                core::mem::size_of::<DWRITE_LINE_METRICS>() as size_t,
            );
            line = ((*line).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(layout_line, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut layout_line;
        }
    }

    *count = (*layout).metrics.lineCount;
    return if max_count >= (*layout).metrics.lineCount {
        S_OK
    } else {
        E_NOT_SUFFICIENT_BUFFER
    };
}

unsafe extern "C" fn layout_update_metrics(layout: *mut dwrite_textlayout) -> HRESULT {
    layout_compute_effective_runs(layout)
}
unsafe extern "system" fn dwritetextlayout_GetMetrics(iface: *mut IDWriteTextLayout4, metrics: *mut DWRITE_TEXT_METRICS) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut hr: HRESULT;

    hr = layout_update_metrics(layout);
    if hr == S_OK {
        memcpy(
            metrics as *mut core::ffi::c_void,
            core::ptr::addr_of!((*layout).metrics) as *const core::ffi::c_void,
            core::mem::size_of::<DWRITE_TEXT_METRICS>(),
        );
    }

    return hr;
}

unsafe extern "C" fn d2d_rect_offset(rect: *mut D2D1_RECT_F, x: FLOAT, y: FLOAT) {
    (*rect).left += x;
    (*rect).right += x;
    (*rect).top += y;
    (*rect).bottom += y;
}

unsafe extern "C" fn d2d_rect_is_empty(rect: *const D2D1_RECT_F) -> BOOL {
    return (((*rect).left >= (*rect).right) || ((*rect).top >= (*rect).bottom)) as BOOL;
}

unsafe extern "C" fn d2d_rect_union(dst: *mut D2D1_RECT_F, src: *const D2D1_RECT_F) {
    if d2d_rect_is_empty(dst) != 0 {
        if d2d_rect_is_empty(src) != 0 {
            (*dst).left = 0.0f32;
            (*dst).right = 0.0f32;
            (*dst).top = 0.0f32;
            (*dst).bottom = 0.0f32;
            return;
        } else {
            *dst = *src;
        }
    } else {
        if d2d_rect_is_empty(src) == 0 {
            (*dst).left = if (*dst).left < (*src).left { (*dst).left } else { (*src).left };
            (*dst).right = if (*dst).right > (*src).right { (*dst).right } else { (*src).right };
            (*dst).top = if (*dst).top < (*src).top { (*dst).top } else { (*src).top };
            (*dst).bottom = if (*dst).bottom > (*src).bottom { (*dst).bottom } else { (*src).bottom };
        }
    }
}

unsafe extern "C" fn layout_get_text_run_bbox(
    layout: *mut dwrite_textlayout,
    run: *mut layout_effective_run,
    bbox: *mut D2D1_RECT_F,
) {
    let regular: *const regular_layout_run = core::ptr::addr_of!((*(*run).run).u.regular);
    let start_glyph: UINT32 = *(*regular).clustermap.offset((*run).start as isize) as UINT32;
    let mut baseline_origin: D2D1_POINT_2F = D2D_POINT_2F {
        x: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        y: 0.,
    };
    let mut origins: *mut D2D1_POINT_2F = ::core::ptr::null_mut::<D2D1_POINT_2F>();
    let mut glyph_run: DWRITE_GLYPH_RUN = DWRITE_GLYPH_RUN {
        fontFace: ::core::ptr::null_mut::<IDWriteFontFace>(),
        fontEmSize: 0.,
        glyphCount: 0,
        glyphIndices: ::core::ptr::null::<UINT16>(),
        glyphAdvances: ::core::ptr::null::<FLOAT>(),
        glyphOffsets: ::core::ptr::null::<DWRITE_GLYPH_OFFSET>(),
        isSideways: 0,
        bidiLevel: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    memset(
        bbox as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<D2D1_RECT_F>() as size_t,
    );

    if (*run).bbox.top == (*run).bbox.bottom {
        let mut glyph_bitmap: dwrite_glyphbitmap = dwrite_glyphbitmap {
            simulations: 0,
            emsize: 0.,
            glyph: 0,
            pitch: 0,
            bbox: tagRECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            buf: ::core::ptr::null_mut::<BYTE>(),
            m: ::core::ptr::null_mut::<DWRITE_MATRIX>(),
        };

        glyph_run = (*regular).run;
        glyph_run.glyphCount = (*run).glyphcount;
        glyph_run.glyphIndices =
            (*regular).run.glyphIndices.offset(start_glyph as isize) as *const UINT16;
        glyph_run.glyphAdvances =
            (*regular).run.glyphAdvances.offset(start_glyph as isize) as *const FLOAT;
        glyph_run.glyphOffsets =
            (*regular).run.glyphOffsets.offset(start_glyph as isize) as *const DWRITE_GLYPH_OFFSET;

        memset(
            core::ptr::addr_of_mut!(glyph_bitmap) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<dwrite_glyphbitmap>() as size_t,
        );
        glyph_bitmap.simulations =
            IDWriteFontFace_GetSimulations(glyph_run.fontFace) as DWORD;
        glyph_bitmap.emsize = glyph_run.fontEmSize as ::core::ffi::c_float;

        origins = calloc(
            glyph_run.glyphCount as size_t,
            ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
        ) as *mut D2D1_POINT_2F;
        if origins.is_null() {
            return;
        }

        hr = compute_glyph_origins(
            core::ptr::addr_of_mut!(glyph_run),
            (*layout).measuringmode,
            baseline_origin,
            core::ptr::addr_of_mut!((*layout).transform),
            origins,
        );
        if hr < 0 {
            WARN!("Failed to compute glyph origins, hr %#lx.\n", hr);
            free(origins as *mut ::core::ffi::c_void);
            return;
        }

        i = 0 as ::core::ffi::c_uint;
        while i < glyph_run.glyphCount {
            let mut glyph_bbox: D2D1_RECT_F = D2D_RECT_F {
                left: 0.,
                top: 0.,
                right: 0.,
                bottom: 0.,
            };

            glyph_bitmap.glyph = *glyph_run.glyphIndices.offset(i as isize);
            dwrite_fontface_get_glyph_bbox(
                glyph_run.fontFace,
                core::ptr::addr_of_mut!(glyph_bitmap),
            );

            glyph_bbox.left = glyph_bitmap.bbox.left as ::core::ffi::c_float;
            glyph_bbox.top = glyph_bitmap.bbox.top as ::core::ffi::c_float;
            glyph_bbox.right = glyph_bitmap.bbox.right as ::core::ffi::c_float;
            glyph_bbox.bottom = glyph_bitmap.bbox.bottom as ::core::ffi::c_float;

            d2d_rect_offset(
                core::ptr::addr_of_mut!(glyph_bbox),
                (*origins.offset(i as isize)).x as FLOAT,
                (*origins.offset(i as isize)).y as FLOAT,
            );
            d2d_rect_union(
                core::ptr::addr_of_mut!((*run).bbox),
                core::ptr::addr_of_mut!(glyph_bbox),
            );
            i = i.wrapping_add(1);
        }

        free(origins as *mut ::core::ffi::c_void);
    }

    *bbox = (*run).bbox;
    d2d_rect_offset(
        bbox,
        (*run).origin.x as FLOAT + (*run).align_dx as FLOAT,
        (*run).origin.y as FLOAT,
    );
}

unsafe extern "C" fn layout_get_inlineobj_bbox(run: *const layout_effective_run, bbox: *mut D2D1_RECT_F) {
    let mut overhang_metrics: DWRITE_OVERHANG_METRICS = DWRITE_OVERHANG_METRICS {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    };
    let mut metrics: DWRITE_INLINE_OBJECT_METRICS = DWRITE_INLINE_OBJECT_METRICS {
        width: 0.0,
        height: 0.0,
        baseline: 0.0,
        supportsSideways: 0,
    };
    let mut hr: HRESULT = 0;

    hr = IDWriteInlineObject_GetMetrics((*run).object, core::ptr::addr_of_mut!(metrics));
    if hr < 0 {
        WARN!("Failed to get inline object metrics, hr %#lx.\n", hr);
        memset(
            bbox as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<D2D1_RECT_F>(),
        );
        return;
    }

    (*bbox).left = (*run).origin.x + (*run).align_dx;
    (*bbox).right = (*bbox).left + metrics.width;
    (*bbox).top = (*run).origin.y;
    (*bbox).bottom = (*bbox).top + metrics.height;

    IDWriteInlineObject_GetOverhangMetrics((*run).object, core::ptr::addr_of_mut!(overhang_metrics));

    (*bbox).left -= overhang_metrics.left;
    (*bbox).right += overhang_metrics.right;
    (*bbox).top -= overhang_metrics.top;
    (*bbox).bottom += overhang_metrics.bottom;
}
unsafe extern "system" fn dwritetextlayout_GetOverhangMetrics(
    mut iface: *mut IDWriteTextLayout4,
    mut overhangs: *mut DWRITE_OVERHANG_METRICS,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut run: *mut layout_effective_run = core::ptr::null_mut::<layout_effective_run>();
    let mut bbox: D2D1_RECT_F = D2D1_RECT_F {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    };
    let mut hr: HRESULT = 0;

    memset(
        overhangs as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DWRITE_OVERHANG_METRICS>() as size_t,
    );

    if (*layout).recompute & (RECOMPUTE_OVERHANGS as USHORT) == 0 {
        *overhangs = (*layout).overhangs;
        return S_OK;
    }

    hr = layout_compute_effective_runs(layout);
    if hr < 0 {
        return hr;
    }

    run = ((*layout).effective_runs.next as *mut u8)
        .sub(core::mem::offset_of!(layout_effective_run, entry))
        as *mut layout_effective_run;
    while core::ptr::addr_of_mut!((*run).entry) as *mut core::ffi::c_void
        != core::ptr::addr_of_mut!((*layout).effective_runs) as *mut core::ffi::c_void
    {
        let mut run_bbox: D2D1_RECT_F = D2D1_RECT_F {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
        };

        if !(*run).object.is_null() {
            layout_get_inlineobj_bbox(run, core::ptr::addr_of_mut!(run_bbox));
        } else {
            layout_get_text_run_bbox(layout, run, core::ptr::addr_of_mut!(run_bbox));
        }
        d2d_rect_union(
            core::ptr::addr_of_mut!(bbox),
            core::ptr::addr_of_mut!(run_bbox),
        );

        run = ((*run).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_effective_run, entry))
            as *mut layout_effective_run;
    }

    /* Deltas from layout box. */
    (*layout).overhangs.left = -bbox.left as FLOAT;
    (*layout).overhangs.top = -bbox.top as FLOAT;
    (*layout).overhangs.right = bbox.right as FLOAT - (*layout).metrics.layoutWidth;
    (*layout).overhangs.bottom = bbox.bottom as FLOAT - (*layout).metrics.layoutHeight;
    (*layout).recompute &= !(RECOMPUTE_OVERHANGS as USHORT);

    *overhangs = (*layout).overhangs;

    return S_OK;
}

unsafe extern "system" fn dwritetextlayout_GetClusterMetrics(
    iface: *mut IDWriteTextLayout4,
    metrics: *mut DWRITE_CLUSTER_METRICS,
    max_count: UINT32,
    count: *mut UINT32,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut hr: HRESULT;

    hr = layout_compute(layout);
    if hr < 0 {
        return hr;
    }

    if !metrics.is_null() {
        memcpy(
            metrics as *mut core::ffi::c_void,
            (*layout).clustermetrics as *const core::ffi::c_void,
            (core::mem::size_of::<DWRITE_CLUSTER_METRICS>())
                .wrapping_mul(min!(max_count, (*layout).cluster_count) as usize),
        );
    }

    *count = (*layout).cluster_count;
    return if max_count >= (*layout).cluster_count {
        S_OK
    } else {
        E_NOT_SUFFICIENT_BUFFER
    };
}
unsafe extern "system" fn dwritetextlayout_DetermineMinWidth(iface: *mut IDWriteTextLayout4, min_width: *mut FLOAT) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut start: UINT32;
    let mut width: FLOAT;
    let mut hr: HRESULT;

    if min_width.is_null() {
        return E_INVALIDARG;
    }

    'width_done: {
        if ((*layout).recompute as i32 & RECOMPUTE_MINIMAL_WIDTH as i32) == 0 {
            break 'width_done;
        }

        *min_width = 0.0f32 as FLOAT;
        hr = layout_compute(layout);
        if hr < 0 as HRESULT {
            return hr;
        }

        start = 0 as UINT32;
        while start < (*layout).cluster_count {
            let mut end: UINT32 = start;
            let mut j: UINT32;
            let mut next: UINT32;

            while (*(*layout).clustermetrics.offset(end as isize)).canWrapLineAfter() == 0 {
                end = end.wrapping_add(1);
            }
            end = end.wrapping_add(1);

            next = end;

            while end > start
                && (*(*layout)
                    .clustermetrics
                    .offset(end.wrapping_sub(1 as UINT32) as isize))
                .isWhitespace() as ::core::ffi::c_int
                    != 0
            {
                end = end.wrapping_sub(1);
            }

            width = 0.0f32 as FLOAT;
            j = start;
            while j < end {
                width += (*(*layout).clustermetrics.offset(j as isize)).width;
                j = j.wrapping_add(1);
            }

            start = next;

            if width > (*layout).minwidth {
                (*layout).minwidth = width;
            }
        }
        (*layout).recompute = ((*layout).recompute as i32
            & !(RECOMPUTE_MINIMAL_WIDTH as i32)) as USHORT;
    }

    *min_width = (*layout).minwidth;
    return S_OK;
}
unsafe extern "system" fn dwritetextlayout_HitTestPoint(
    iface: *mut IDWriteTextLayout4,
    pointX: FLOAT,
    pointY: FLOAT,
    is_trailinghit: *mut BOOL,
    is_inside: *mut BOOL,
    metrics: *mut DWRITE_HIT_TEST_METRICS,
) -> HRESULT {
    // FIXME("%p, %.8e, %.8e, %p, %p, %p): stub\n", iface, pointX, pointY, is_trailinghit, is_inside, metrics);
    E_NOTIMPL
}

unsafe extern "C" fn layout_get_effective_run_for_position(
    layout: *mut dwrite_textlayout,
    position: UINT32,
) -> *mut layout_effective_run {
    let mut run: *mut layout_effective_run;

    /* TODO: this should be indexed by text position */
    // LIST_FOR_EACH_ENTRY(run, &layout->effective_runs, struct layout_effective_run, entry)
    run = ((*layout).effective_runs.next as *mut u8)
        .sub(core::mem::offset_of!(layout_effective_run, entry)) as *mut layout_effective_run;
    while core::ptr::addr_of_mut!((*run).entry)
        != core::ptr::addr_of_mut!((*layout).effective_runs)
    {
        if (*run).start_position <= position
            && position < (*run).start_position.wrapping_add((*run).length)
        {
            return run;
        }
        run = ((*run).entry.next as *mut u8)
            .sub(core::mem::offset_of!(layout_effective_run, entry)) as *mut layout_effective_run;
    }

    return core::ptr::null_mut();
}
unsafe extern "system" fn dwritetextlayout_HitTestTextPosition(
    mut iface: *mut IDWriteTextLayout4,
    mut position: UINT32,
    mut is_trailinghit: BOOL,
    mut point_x: *mut FLOAT,
    mut point_y: *mut FLOAT,
    mut metrics: *mut DWRITE_HIT_TEST_METRICS,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut run: *mut layout_effective_run = ::core::ptr::null_mut::<layout_effective_run>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %u, %d, %p, %p, %p.\n", iface, position, is_trailinghit, point_x, point_y, metrics);
    hr = layout_compute_effective_runs(layout);
    if hr < (0) as HRESULT {
        return hr;
    }
    position = min!(position, (*layout).length);
    if position == (*layout).length {
        let mut line: *mut layout_line =
            (list_tail(&raw mut (*layout).lines) as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(layout_line, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut layout_line;
        let mut level: UINT8 = 0;
        run = layout_get_trailing_effective_run(layout);
        level = (if !(*run).object.is_null() {
            (*run).bidi_level as UINT32
        } else {
            (*(*run).run).u.regular.run.bidiLevel
        }) as UINT8;
        (*metrics).textPosition = position;
        (*metrics).length = 0 as UINT32;
        (*metrics).left = ((*run).left + (*run).align_dx + (*run).width) as FLOAT;
        (*metrics).top = (*layout).metrics.height - (*line).metrics.height;
        (*metrics).width = 0.0f32 as FLOAT;
        (*metrics).height = (*line).metrics.height;
        (*metrics).bidiLevel = level as UINT32;
        (*metrics).isText = ((*run).trimming as ::core::ffi::c_int != 0 || (*run).object.is_null())
            as ::core::ffi::c_int as BOOL;
        (*metrics).isTrimmed = (*run).trimming as BOOL;
        *point_x = (*metrics).left;
        *point_y = (*metrics).top;
        return S_OK;
    }
    run = layout_get_effective_run_for_position(layout, position);
    if run.is_null() {
        WINE_FIXME!("Couldn't find a run for position %u\n", position);
        return E_FAIL;
    }
    if !(*run).object.is_null() {
        (*metrics).textPosition = (*run).start_position;
        (*metrics).length = (*run).length;
        (*metrics).left = ((*run).origin.x + (*run).align_dx) as FLOAT;
        (*metrics).top = ((*run).origin.y - (*(*run).line).baseline) as FLOAT;
        (*metrics).height = 0.0f32 as FLOAT;
        (*metrics).width = (*run).width as FLOAT;
        (*metrics).bidiLevel = (*run).bidi_level as UINT32;
        (*metrics).isText = (*run).trimming as BOOL;
        (*metrics).isTrimmed = (*run).trimming as BOOL;
    } else {
        let mut cluster: ::core::ffi::c_uint = 0;
        let mut cursor: ::core::ffi::c_uint = (*run).start_position as ::core::ffi::c_uint;
        cluster = (*run).first_cluster as ::core::ffi::c_uint;
        while cluster < (*layout).cluster_count {
            if position >= cursor
                && position
                    < cursor.wrapping_add(
                        (*(*layout).clustermetrics.offset(cluster as isize)).length
                            as ::core::ffi::c_uint,
                    )
            {
                break;
            }
            cursor = cursor.wrapping_add(
                (*(*layout).clustermetrics.offset(cluster as isize)).length as ::core::ffi::c_uint,
            );
            cluster = cluster.wrapping_add(1);
        }
        (*metrics).textPosition = position;
        (*metrics).length = (*(*layout).clustermetrics.offset(cluster as isize)).length as UINT32;
        (*metrics).bidiLevel = (*(*run).run).u.regular.run.bidiLevel;
        (*metrics).width = (*(*layout).clustermetrics.offset(cluster as isize)).width;
        (*metrics).left = ((*run).left + (*run).align_dx) as FLOAT;
        if (*metrics).bidiLevel & ((1) as UINT32) != 0 {
            (*metrics).left += (*run).width;
            (*metrics).left -=
                get_cluster_range_width(layout, (*run).first_cluster, cluster as UINT32);
            (*metrics).left -= (*metrics).width;
        } else {
            (*metrics).left +=
                get_cluster_range_width(layout, (*run).first_cluster, cluster as UINT32);
        }
        (*metrics).top = ((*run).origin.y - (*(*run).line).baseline) as FLOAT;
        (*metrics).height = (*(*run).line).height as FLOAT;
        (*metrics).isText = (TRUE) as BOOL;
        (*metrics).isTrimmed = (FALSE) as BOOL;
    }
    *point_x = if ((*metrics).bidiLevel & ((1) as UINT32) != 0)
        as ::core::ffi::c_int
        == (is_trailinghit != 0) as ::core::ffi::c_int
    {
        (*metrics).left
    } else {
        (*metrics).left + (*metrics).width
    };
    *point_y = (*metrics).top;
    return S_OK;
}
unsafe extern "system" fn dwritetextlayout_HitTestTextRange(
    iface: *mut IDWriteTextLayout4,
    textPosition: UINT32,
    textLength: UINT32,
    originX: FLOAT,
    originY: FLOAT,
    metrics: *mut DWRITE_HIT_TEST_METRICS,
    max_metricscount: UINT32,
    actual_metricscount: *mut UINT32,
) -> HRESULT {
    // FIXME("%p, %u, %u, %f, %f, %p, %u, %p): stub\n", iface, textPosition, textLength, originX, originY, metrics, max_metricscount, actual_metricscount);
    E_NOTIMPL
}

unsafe extern "system" fn dwritetextlayout1_SetPairKerning(
    iface: *mut IDWriteTextLayout4,
    is_pairkerning_enabled: BOOL,
    range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    value.range = range;
    value.u.pair_kerning = (is_pairkerning_enabled != 0) as BOOL;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_PAIR_KERNING) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn dwritetextlayout1_GetPairKerning(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    is_pairkerning_enabled: *mut BOOL,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range = core::ptr::null_mut();

    range = get_layout_range_by_pos(layout, position);
    *is_pairkerning_enabled = (*range).pair_kerning;

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}
unsafe extern "system" fn dwritetextlayout1_SetCharacterSpacing(
    iface: *mut IDWriteTextLayout4,
    leading: FLOAT,
    trailing: FLOAT,
    min_advance: FLOAT,
    mut range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut value: layout_range_attr_value = core::mem::zeroed();

    TRACE!(
        "%p, %.8e, %.8e, %.8e, %s.\n",
        iface,
        leading as core::ffi::c_double,
        trailing as core::ffi::c_double,
        min_advance as core::ffi::c_double,
        debugstr_range(core::ptr::addr_of_mut!(range))
    );

    if min_advance < 0.0f32 {
        return E_INVALIDARG;
    }

    value.range = range;
    value.u.spacing.leading = leading;
    value.u.spacing.trailing = trailing;
    value.u.spacing.min_advance = min_advance;
    return set_layout_range_attr(layout, (LAYOUT_RANGE_ATTR_SPACING) as layout_range_attr_kind, core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn dwritetextlayout1_GetCharacterSpacing(
    iface: *mut IDWriteTextLayout4,
    position: UINT32,
    leading: *mut FLOAT,
    trailing: *mut FLOAT,
    min_advance: *mut FLOAT,
    r: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut range: *mut layout_range_spacing = core::ptr::null_mut::<layout_range_spacing>();

    WINE_TRACE!("%p, %u, %p, %p, %p, %p.\n", iface, position, leading, trailing, min_advance, r);

    range = get_layout_range_header_by_pos(core::ptr::addr_of_mut!((*layout).spacing), position)
        as *mut layout_range_spacing;
    *leading = (*range).leading;
    *trailing = (*range).trailing;
    *min_advance = (*range).min_advance;

    return return_range(core::ptr::addr_of_mut!((*range).h), r);
}

unsafe extern "system" fn dwritetextlayout2_GetMetrics(
    iface: *mut IDWriteTextLayout4,
    metrics: *mut DWRITE_TEXT_METRICS1,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p.\n", iface, metrics);
    hr = layout_update_metrics(layout);
    if hr >= 0 {
        *metrics = (*layout).metrics;
    }
    return hr;
}

unsafe extern "C" fn layout_set_vertical_orientation(
    layout: *mut dwrite_textlayout,
    orientation: DWRITE_VERTICAL_GLYPH_ORIENTATION,
) -> HRESULT {
    let mut changed: BOOL = 0;
    let mut hr: HRESULT = 0;

    hr = format_set_vertical_orientation(core::ptr::addr_of_mut!((*layout).format), orientation, core::ptr::addr_of_mut!(changed));
    if hr < 0 {
        return hr;
    }

    if changed != 0 {
        (*layout).recompute = (RECOMPUTE_EVERYTHING as u16);
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextlayout2_SetVerticalGlyphOrientation(
    mut iface: *mut IDWriteTextLayout4,
    mut orientation: DWRITE_VERTICAL_GLYPH_ORIENTATION,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    WINE_TRACE!("%p, %d.\n", iface, orientation as ::core::ffi::c_uint);
    return layout_set_vertical_orientation(layout, orientation);
}

unsafe extern "system" fn dwritetextlayout2_GetVerticalGlyphOrientation(iface: *mut IDWriteTextLayout4) -> DWRITE_VERTICAL_GLYPH_ORIENTATION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return (*layout).format.vertical_orientation;
}

unsafe extern "system" fn dwritetextlayout2_SetLastLineWrapping(
    iface: *mut IDWriteTextLayout4,
    lastline_wrapping_enabled: BOOL,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    WINE_TRACE!("%p, %d.\n", iface, lastline_wrapping_enabled);
    return IDWriteTextFormat3_SetLastLineWrapping(
        &raw mut (*layout).IDWriteTextFormat3_iface,
        lastline_wrapping_enabled,
    );
}

unsafe extern "system" fn dwritetextlayout2_GetLastLineWrapping(iface: *mut IDWriteTextLayout4) -> BOOL {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    TRACE!("%p.\n", iface);

    return IDWriteTextFormat3_GetLastLineWrapping(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout2_SetOpticalAlignment(
    iface: *mut IDWriteTextLayout4,
    alignment: DWRITE_OPTICAL_ALIGNMENT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return IDWriteTextFormat3_SetOpticalAlignment(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface), alignment);
}

unsafe extern "system" fn dwritetextlayout2_GetOpticalAlignment(
    mut iface: *mut IDWriteTextLayout4,
) -> DWRITE_OPTICAL_ALIGNMENT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    WINE_TRACE!("%p.\n", iface);
    return IDWriteTextFormat3_GetOpticalAlignment(core::ptr::addr_of_mut!((*layout).IDWriteTextFormat3_iface));
}

unsafe extern "system" fn dwritetextlayout2_SetFontFallback(iface: *mut IDWriteTextLayout4, fallback: *mut IDWriteFontFallback) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return format_set_fontfallback(core::ptr::addr_of_mut!((*layout).format), fallback);
}

unsafe extern "system" fn dwritetextlayout2_GetFontFallback(
    iface: *mut IDWriteTextLayout4,
    fallback: *mut *mut IDWriteFontFallback,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    WINE_TRACE!("%p, %p.\n", iface, fallback);
    return format_get_fontfallback(core::ptr::addr_of_mut!((*layout).format), fallback);
}

unsafe extern "system" fn dwritetextlayout3_InvalidateLayout(iface: *mut IDWriteTextLayout4) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    (*layout).recompute = RECOMPUTE_EVERYTHING as USHORT;
    return S_OK;
}

unsafe extern "system" fn dwritetextlayout3_SetLineSpacing(iface: *mut IDWriteTextLayout4, spacing: *const DWRITE_LINE_SPACING) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut line: *mut layout_line = core::ptr::null_mut::<layout_line>();
    let mut changed: BOOL = 0;
    let mut hr: HRESULT = 0;

    hr = format_set_linespacing(core::ptr::addr_of_mut!((*layout).format), spacing, core::ptr::addr_of_mut!(changed));
    if hr < 0 {
        return hr;
    }

    if changed != 0 {
        if ((*layout).recompute & (RECOMPUTE_LINES as u16)) == 0 {
            line = ((*layout).lines.next as *mut u8)
                .offset(-(core::mem::offset_of!(layout_line, entry) as isize)) as *mut layout_line;
            while core::ptr::addr_of_mut!((*line).entry) != core::ptr::addr_of_mut!((*layout).lines) {
                layout_apply_line_spacing(layout, line);
                line = ((*line).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(layout_line, entry) as isize)) as *mut layout_line;
            }
            layout_set_line_positions(layout);
        }

        (*layout).recompute |= (RECOMPUTE_OVERHANGS) as u16;
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextlayout3_GetLineSpacing(iface: *mut IDWriteTextLayout4, spacing: *mut DWRITE_LINE_SPACING) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    *spacing = (*layout).format.spacing;
    return S_OK;
}

unsafe extern "system" fn dwritetextlayout3_GetLineMetrics(
    iface: *mut IDWriteTextLayout4,
    metrics: *mut DWRITE_LINE_METRICS1,
    max_count: UINT32,
    count: *mut UINT32,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);
    let mut i: UINT32 = 0;
    let mut line_count: UINT32 = 0;
    let mut line: *mut layout_line = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = layout_compute_effective_runs(layout);
    if hr < 0 {
        return hr;
    }

    if !metrics.is_null() {
        line_count = min!(max_count, (*layout).metrics.lineCount);
        line = ((*layout).lines.next as *mut u8)
            .offset(-(core::mem::offset_of!(layout_line, entry) as isize))
            as *mut layout_line;
        while &raw mut (*line).entry != &raw mut (*layout).lines {
            if i >= line_count {
                break;
            }
            let fresh15 = i;
            i = i.wrapping_add(1);
            *metrics.offset(fresh15 as isize) = (*line).metrics;
            line = ((*line).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(layout_line, entry) as isize))
                as *mut layout_line;
        }
    }

    *count = (*layout).metrics.lineCount;
    return if max_count >= (*layout).metrics.lineCount {
        S_OK
    } else {
        E_NOT_SUFFICIENT_BUFFER
    };
}

unsafe extern "system" fn dwritetextlayout4_SetFontAxisValues(
    iface: *mut IDWriteTextLayout4,
    axis_values: *const DWRITE_FONT_AXIS_VALUE,
    num_values: UINT32,
    range: DWRITE_TEXT_RANGE,
) -> HRESULT {
    let mut range = range;
    WINE_FIXME!("%p, %p, %u, %s.\n", iface, axis_values, num_values, debugstr_range(core::ptr::addr_of_mut!(range)));
    return E_NOTIMPL;
}
unsafe extern "system" fn dwritetextlayout4_GetFontAxisValueCount(
    iface: *mut IDWriteTextLayout4,
    pos: UINT32,
) -> UINT32 {
    // FIXME("%p, %u.\n", iface, pos);
    0
}
unsafe extern "system" fn dwritetextlayout4_GetFontAxisValues(
    iface: *mut IDWriteTextLayout4,
    pos: UINT32,
    values: *mut DWRITE_FONT_AXIS_VALUE,
    num_values: UINT32,
    range: *mut DWRITE_TEXT_RANGE,
) -> HRESULT {
    // FIXME("%p, %u, %p, %u, %p.\n", iface, pos, values, num_values, range);
    E_NOTIMPL
}
unsafe extern "system" fn dwritetextlayout4_GetAutomaticFontAxes(iface: *mut IDWriteTextLayout4) -> DWRITE_AUTOMATIC_FONT_AXES {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    return (*layout).format.automatic_axes;
}
unsafe extern "system" fn dwritetextlayout4_SetAutomaticFontAxes(
    iface: *mut IDWriteTextLayout4,
    axes: DWRITE_AUTOMATIC_FONT_AXES,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextLayout4(iface);

    if (axes as u32) > DWRITE_AUTOMATIC_FONT_AXES_OPTICAL_SIZE {
        return E_INVALIDARG;
    }

    (*layout).format.automatic_axes = axes;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_QueryInterface(
    mut iface: *mut IDWriteTextFormat3,
    riid: *const IID,
    mut obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %s, %p.\n", iface, debugstr_guid(riid as *const _GUID), obj);
    return IDWriteTextLayout4_QueryInterface(
        core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface),
        riid,
        obj,
    );
}

unsafe extern "system" fn dwritetextformat_layout_AddRef(iface: *mut IDWriteTextFormat3) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    return IDWriteTextLayout4_AddRef(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextformat_layout_Release(iface: *mut IDWriteTextFormat3) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    return IDWriteTextLayout4_Release(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextformat_layout_SetTextAlignment(
    iface: *mut IDWriteTextFormat3,
    alignment: DWRITE_TEXT_ALIGNMENT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut changed: BOOL = 0;
    let mut hr: HRESULT;

    hr = format_set_textalignment(core::ptr::addr_of_mut!((*layout).format), alignment, core::ptr::addr_of_mut!(changed));
    if hr < 0 {
        return hr;
    }

    if changed != 0 {
        /* if layout is not ready there's nothing to align */
        if ((*layout).recompute as u32 & (RECOMPUTE_LINES as u32)) == 0 {
            layout_apply_text_alignment(layout);
        }
        (*layout).recompute = ((*layout).recompute as u32 | (RECOMPUTE_OVERHANGS) as u32) as USHORT;
    }

    return S_OK;
}
unsafe extern "system" fn dwritetextformat_layout_SetParagraphAlignment(
    mut iface: *mut IDWriteTextFormat3,
    mut alignment: DWRITE_PARAGRAPH_ALIGNMENT,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut changed: BOOL = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %d.\n", iface, alignment as ::core::ffi::c_uint);
    hr = format_set_paralignment(
        core::ptr::addr_of_mut!((*layout).format),
        alignment,
        core::ptr::addr_of_mut!(changed),
    );
    if hr < 0 {
        return hr;
    }
    if changed != 0 {
        if ((*layout).recompute as i32 & RECOMPUTE_LINES as i32) == 0 {
            layout_apply_par_alignment(layout);
        }
        (*layout).recompute = ((*layout).recompute as i32
            | RECOMPUTE_OVERHANGS as i32) as USHORT;
    }
    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_SetWordWrapping(iface: *mut IDWriteTextFormat3, wrapping: DWRITE_WORD_WRAPPING) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut changed: BOOL = 0;
    let mut hr: HRESULT;

    hr = format_set_wordwrapping(core::ptr::addr_of_mut!((*layout).format), wrapping, core::ptr::addr_of_mut!(changed));
    if hr < 0 {
        return hr;
    }

    if changed != 0 {
        (*layout).recompute = (((*layout).recompute as i32) | RECOMPUTE_LINES_AND_OVERHANGS) as USHORT;
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_SetReadingDirection(
    iface: *mut IDWriteTextFormat3,
    direction: DWRITE_READING_DIRECTION,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut changed: BOOL = 0;
    let mut hr: HRESULT;

    TRACE!("%p, %d.\n", iface, direction);

    hr = format_set_readingdirection(core::ptr::addr_of_mut!((*layout).format), direction, core::ptr::addr_of_mut!(changed));
    if hr < 0 {
        return hr;
    }

    if changed != 0 {
        (*layout).recompute = (RECOMPUTE_EVERYTHING as u16);
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_SetFlowDirection(
    iface: *mut IDWriteTextFormat3,
    direction: DWRITE_FLOW_DIRECTION,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut changed: BOOL = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = format_set_flowdirection(core::ptr::addr_of_mut!((*layout).format), direction, core::ptr::addr_of_mut!(changed));
    if hr < 0 {
        return hr;
    }

    if changed != 0 {
        (*layout).recompute = RECOMPUTE_EVERYTHING as USHORT;
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_SetIncrementalTabStop(iface: *mut IDWriteTextFormat3, tabstop: FLOAT) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    if tabstop <= 0.0f32 {
        return E_INVALIDARG;
    }

    (*layout).format.tabstop = tabstop;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_SetTrimming(iface: *mut IDWriteTextFormat3, trimming: *const DWRITE_TRIMMING, trimming_sign: *mut IDWriteInlineObject) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut changed: BOOL = 0;
    let mut hr: HRESULT = 0;

    hr = format_set_trimming(core::ptr::addr_of_mut!((*layout).format), trimming, trimming_sign, core::ptr::addr_of_mut!(changed));

    if changed != 0 {
        (*layout).recompute |= RECOMPUTE_LINES_AND_OVERHANGS as USHORT;
    }

    return hr;
}
unsafe extern "system" fn dwritetextformat_layout_SetLineSpacing(
    iface: *mut IDWriteTextFormat3,
    method: DWRITE_LINE_SPACING_METHOD,
    height: FLOAT,
    baseline: FLOAT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    let mut spacing: DWRITE_LINE_SPACING = DWRITE_LINE_SPACING {
        method: DWRITE_LINE_SPACING_METHOD_DEFAULT,
        height: 0.,
        baseline: 0.,
        leadingBefore: 0.,
        fontLineGapUsage: DWRITE_FONT_LINE_GAP_USAGE_DEFAULT,
    };
    WINE_TRACE!("%p, %d, %.8e, %.8e.\n", iface, method as ::core::ffi::c_uint, height as ::core::ffi::c_double, baseline as ::core::ffi::c_double);
    spacing = (*layout).format.spacing;
    spacing.method = method;
    spacing.height = height;
    spacing.baseline = baseline;
    return IDWriteTextLayout4_SetLineSpacing(
        core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface),
        core::ptr::addr_of_mut!(spacing),
    );
}
unsafe extern "system" fn dwritetextformat_layout_GetTextAlignment(iface: *mut IDWriteTextFormat3) -> DWRITE_TEXT_ALIGNMENT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.textalignment;
}

unsafe extern "system" fn dwritetextformat_layout_GetParagraphAlignment(iface: *mut IDWriteTextFormat3) -> DWRITE_PARAGRAPH_ALIGNMENT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.paralign;
}

unsafe extern "system" fn dwritetextformat_layout_GetWordWrapping(iface: *mut IDWriteTextFormat3) -> DWRITE_WORD_WRAPPING {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.wrapping;
}

unsafe extern "system" fn dwritetextformat_layout_GetReadingDirection(iface: *mut IDWriteTextFormat3) -> DWRITE_READING_DIRECTION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    // TRACE("%p.\n", iface); (debug trace elided: no trace macro is available in this pass)

    return (*layout).format.readingdir;
}

unsafe extern "system" fn dwritetextformat_layout_GetFlowDirection(iface: *mut IDWriteTextFormat3) -> DWRITE_FLOW_DIRECTION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.flow;
}

unsafe extern "system" fn dwritetextformat_layout_GetIncrementalTabStop(iface: *mut IDWriteTextFormat3) -> FLOAT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*layout).format.tabstop as FLOAT;
}

unsafe extern "system" fn dwritetextformat_layout_GetTrimming(iface: *mut IDWriteTextFormat3, options: *mut DWRITE_TRIMMING, trimming_sign: *mut *mut IDWriteInlineObject) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    *options = (*layout).format.trimming;
    *trimming_sign = (*layout).format.trimmingsign;
    if !(*trimming_sign).is_null() {
        IDWriteInlineObject_AddRef(*trimming_sign);
    }
    return S_OK;
}
unsafe extern "system" fn dwritetextformat_layout_GetLineSpacing(
    iface: *mut IDWriteTextFormat3,
    method: *mut DWRITE_LINE_SPACING_METHOD,
    spacing: *mut FLOAT,
    baseline: *mut FLOAT,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %p, %p, %p.\n", iface, method, spacing, baseline);
    *method = (*layout).format.spacing.method;
    *spacing = (*layout).format.spacing.height;
    *baseline = (*layout).format.spacing.baseline;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_GetFontCollection(
    iface: *mut IDWriteTextFormat3,
    collection: *mut *mut IDWriteFontCollection,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    *collection = (*layout).format.collection;
    if !(*collection).is_null() {
        IDWriteFontCollection_AddRef(*collection);
    }
    return S_OK;
}
unsafe extern "system" fn dwritetextformat_layout_GetFontFamilyNameLength(iface: *mut IDWriteTextFormat3) -> UINT32 {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.family_len as UINT32;
}

unsafe extern "system" fn dwritetextformat_layout_GetFontFamilyName(iface: *mut IDWriteTextFormat3, name: *mut WCHAR, size: UINT32) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    if size <= (*layout).format.family_len {
        return E_NOT_SUFFICIENT_BUFFER;
    }
    wcscpy(name, (*layout).format.family_name);
    return S_OK;
}

unsafe extern "system" fn dwritetextformat_layout_GetFontWeight(mut iface: *mut IDWriteTextFormat3) -> DWRITE_FONT_WEIGHT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.weight;
}

unsafe extern "system" fn dwritetextformat_layout_GetFontStyle(iface: *mut IDWriteTextFormat3) -> DWRITE_FONT_STYLE {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.style;
}

unsafe extern "system" fn dwritetextformat_layout_GetFontStretch(iface: *mut IDWriteTextFormat3) -> DWRITE_FONT_STRETCH {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.stretch;
}

unsafe extern "system" fn dwritetextformat_layout_GetFontSize(mut iface: *mut IDWriteTextFormat3) -> FLOAT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*layout).format.fontsize as FLOAT;
}
unsafe extern "system" fn dwritetextformat_layout_GetLocaleNameLength(
    mut iface: *mut IDWriteTextFormat3,
) -> UINT32 {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*layout).format.locale_len as UINT32;
}

unsafe extern "system" fn dwritetextformat_layout_GetLocaleName(
    iface: *mut IDWriteTextFormat3,
    name: *mut WCHAR,
    size: UINT32,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %p, %u.\n", iface, name, size);
    if size <= (*layout).format.locale_len {
        return E_NOT_SUFFICIENT_BUFFER;
    }
    wcscpy(name, (*layout).format.locale);
    return S_OK;
}
unsafe extern "system" fn dwritetextformat1_layout_SetVerticalGlyphOrientation(
    mut iface: *mut IDWriteTextFormat3,
    mut orientation: DWRITE_VERTICAL_GLYPH_ORIENTATION,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %d.\n", iface, orientation as ::core::ffi::c_uint);
    return layout_set_vertical_orientation(layout, orientation);
}

unsafe extern "system" fn dwritetextformat1_layout_GetVerticalGlyphOrientation(iface: *mut IDWriteTextFormat3) -> DWRITE_VERTICAL_GLYPH_ORIENTATION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.vertical_orientation;
}

unsafe extern "system" fn dwritetextformat1_layout_SetLastLineWrapping(iface: *mut IDWriteTextFormat3, lastline_wrapping_enabled: BOOL) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    TRACE!("%p, %d.\n", iface, lastline_wrapping_enabled);

    (*layout).format.last_line_wrapping = (lastline_wrapping_enabled != 0) as BOOL;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat1_layout_GetLastLineWrapping(iface: *mut IDWriteTextFormat3) -> BOOL {
    TRACE!("%p.\n", iface);
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.last_line_wrapping;
}

unsafe extern "system" fn dwritetextformat1_layout_SetOpticalAlignment(iface: *mut IDWriteTextFormat3, alignment: DWRITE_OPTICAL_ALIGNMENT) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %d.\n", iface, alignment as u32);
    return format_set_optical_alignment(core::ptr::addr_of_mut!((*layout).format), alignment);
}

unsafe extern "system" fn dwritetextformat1_layout_GetOpticalAlignment(iface: *mut IDWriteTextFormat3) -> DWRITE_OPTICAL_ALIGNMENT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.optical_alignment;
}

unsafe extern "system" fn dwritetextformat1_layout_SetFontFallback(iface: *mut IDWriteTextFormat3, fallback: *mut IDWriteFontFallback) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %p.\n", iface, fallback);
    return IDWriteTextLayout4_SetFontFallback(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface), fallback);
}

unsafe extern "system" fn dwritetextformat1_layout_GetFontFallback(
    iface: *mut IDWriteTextFormat3,
    fallback: *mut *mut IDWriteFontFallback,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %p.\n", iface, fallback);
    return IDWriteTextLayout4_GetFontFallback(
        core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface),
        fallback,
    );
}

unsafe extern "system" fn dwritetextformat2_layout_SetLineSpacing(iface: *mut IDWriteTextFormat3, spacing: *const DWRITE_LINE_SPACING) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    return IDWriteTextLayout4_SetLineSpacing(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface), spacing);
}

unsafe extern "system" fn dwritetextformat2_layout_GetLineSpacing(
    iface: *mut IDWriteTextFormat3,
    spacing: *mut DWRITE_LINE_SPACING,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    return IDWriteTextLayout4_GetLineSpacing(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface), spacing);
}
unsafe extern "system" fn dwritetextformat3_layout_SetFontAxisValues(
    mut iface: *mut IDWriteTextFormat3,
    mut axis_values: *const DWRITE_FONT_AXIS_VALUE,
    mut num_values: UINT32,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %p, %u.\n", iface, axis_values, num_values);
    return format_set_font_axisvalues(
        core::ptr::addr_of_mut!((*layout).format),
        axis_values,
        num_values,
    );
}

unsafe extern "system" fn dwritetextformat3_layout_GetFontAxisValueCount(iface: *mut IDWriteTextFormat3) -> UINT32 {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return (*layout).format.axis_values_count;
}

unsafe extern "system" fn dwritetextformat3_layout_GetFontAxisValues(
    iface: *mut IDWriteTextFormat3,
    axis_values: *mut DWRITE_FONT_AXIS_VALUE,
    num_values: UINT32,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);

    return format_get_font_axisvalues(
        core::ptr::addr_of_mut!((*layout).format),
        axis_values,
        num_values,
    );
}

unsafe extern "system" fn dwritetextformat3_layout_GetAutomaticFontAxes(iface: *mut IDWriteTextFormat3) -> DWRITE_AUTOMATIC_FONT_AXES {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    return IDWriteTextLayout4_GetAutomaticFontAxes(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextformat3_layout_SetAutomaticFontAxes(
    iface: *mut IDWriteTextFormat3,
    axes: DWRITE_AUTOMATIC_FONT_AXES,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextFormat3(iface);
    return IDWriteTextLayout4_SetAutomaticFontAxes(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface), axes);
}
unsafe extern "system" fn dwritetextlayout_sink_QueryInterface(
    iface: *mut IDWriteTextAnalysisSink1,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if (IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalysisSink1)) != 0)
        || (IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalysisSink)) != 0)
        || (IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0)
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteTextAnalysisSink1_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritetextlayout_sink_AddRef(iface: *mut IDWriteTextAnalysisSink1) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSink1(iface);
    return IDWriteTextLayout4_AddRef(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextlayout_sink_Release(iface: *mut IDWriteTextAnalysisSink1) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSink1(iface);
    return IDWriteTextLayout4_Release(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}
unsafe extern "system" fn dwritetextlayout_sink_SetScriptAnalysis(
    iface: *mut IDWriteTextAnalysisSink1,
    position: UINT32,
    length: UINT32,
    sa: *const DWRITE_SCRIPT_ANALYSIS,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSink1(iface);
    let scripts: *mut layout_scripts = core::ptr::addr_of_mut!((*layout).text_source.scripts);
    let mut script: UINT32 = 0;

    TRACE!(
        "[%u,%u) script=%u:%s\n",
        position,
        position.wrapping_add(length),
        (*sa).script as i32,
        debugstr_sa_script((*sa).script)
    );

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*scripts).ranges) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*scripts).capacity),
        (*scripts).count.wrapping_add(1),
        pointee_size((*scripts).ranges),
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    script = (*sa).script as UINT32;
    if (*sa).shapes as UINT32 == DWRITE_SCRIPT_SHAPES_NO_VISUAL {
        script |= SCRIPT_NO_VISUAL as UINT32;
    }
    (*(*scripts).ranges.add((*scripts).count)).script = script as UINT16;
    (*(*scripts).ranges.add((*scripts).count)).start = position;
    (*(*scripts).ranges.add((*scripts).count)).end = position.wrapping_add(length);
    (*scripts).count = (*scripts).count.wrapping_add(1);

    return S_OK;
}

unsafe extern "system" fn dwritetextlayout_sink_SetLineBreakpoints(iface: *mut IDWriteTextAnalysisSink1, position: UINT32, length: UINT32, breakpoints: *const DWRITE_LINE_BREAKPOINT) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSink1(iface);

    if position.wrapping_add(length) > (*layout).length {
        return E_FAIL;
    }

    memcpy(
        (*layout).nominal_breakpoints.add(position as usize) as *mut ::core::ffi::c_void,
        breakpoints as *const ::core::ffi::c_void,
        (length as usize).wrapping_mul(::core::mem::size_of::<DWRITE_LINE_BREAKPOINT>()),
    );
    return S_OK;
}

unsafe extern "system" fn dwritetextlayout_sink_SetBidiLevel(iface: *mut IDWriteTextAnalysisSink1, position: UINT32, length: UINT32, explicitLevel: UINT8, resolvedLevel: UINT8) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSink1(iface);
    let levels: *mut layout_bidi_levels = core::ptr::addr_of_mut!((*layout).text_source.levels);

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*levels).ranges) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*levels).capacity),
        (*levels).count.wrapping_add(1 as size_t),
        pointee_size((*levels).ranges) as size_t,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    (*(*levels).ranges.offset((*levels).count as isize)).level = resolvedLevel;
    (*(*levels).ranges.offset((*levels).count as isize)).start = position;
    (*(*levels).ranges.offset((*levels).count as isize)).end = position.wrapping_add(length);
    (*levels).count = (*levels).count.wrapping_add(1);

    return S_OK;
}
unsafe extern "system" fn dwritetextlayout_sink_SetNumberSubstitution(
    iface: *mut IDWriteTextAnalysisSink1,
    position: UINT32,
    length: UINT32,
    substitution: *mut IDWriteNumberSubstitution,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dwritetextlayout_sink_SetGlyphOrientation(
    iface: *mut IDWriteTextAnalysisSink1,
    position: UINT32,
    length: UINT32,
    angle: DWRITE_GLYPH_ORIENTATION_ANGLE,
    adjusted_bidi_level: UINT8,
    is_sideways: BOOL,
    is_rtl: BOOL,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn dwritetextlayout_source_QueryInterface(
    iface: *mut IDWriteTextAnalysisSource1,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalysisSource1)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalysisSource)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteTextAnalysisSource1_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritetextlayout_source_AddRef(iface: *mut IDWriteTextAnalysisSource1) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSource1(iface);
    return IDWriteTextLayout4_AddRef(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextlayout_source_Release(iface: *mut IDWriteTextAnalysisSource1) -> ULONG {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSource1(iface);
    return IDWriteTextLayout4_Release(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextlayout_source_GetTextAtPosition(
    iface: *mut IDWriteTextAnalysisSource1,
    position: UINT32,
    text: *mut *const WCHAR,
    text_len: *mut UINT32,
) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSource1(iface);

    if position < (*layout).text_source.length {
        *text = (*layout).text.add(
            position.wrapping_add((*layout).text_source.offset) as usize,
        ) as *const WCHAR;
        *text_len = (*layout).text_source.length.wrapping_sub(position);
    } else {
        *text = core::ptr::null();
        *text_len = 0;
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextlayout_source_GetTextBeforePosition(iface: *mut IDWriteTextAnalysisSource1, position: UINT32, text: *mut *const WCHAR, text_len: *mut UINT32) -> HRESULT {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSource1(iface);

    if position != 0 && position < (*layout).text_source.length {
        *text = (*layout).text.offset((*layout).text_source.offset as isize) as *const WCHAR;
        *text_len = position;
    } else {
        *text = core::ptr::null::<WCHAR>();
        *text_len = 0;
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextlayout_source_GetParagraphReadingDirection(iface: *mut IDWriteTextAnalysisSource1) -> DWRITE_READING_DIRECTION {
    let layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSource1(iface);
    return IDWriteTextLayout4_GetReadingDirection(core::ptr::addr_of_mut!((*layout).IDWriteTextLayout4_iface));
}

unsafe extern "system" fn dwritetextlayout_source_GetLocaleName(
    mut iface: *mut IDWriteTextAnalysisSource1,
    mut position: UINT32,
    mut text_len: *mut UINT32,
    mut locale: *mut *const WCHAR,
) -> HRESULT {
    let mut layout: *mut dwrite_textlayout = impl_from_IDWriteTextAnalysisSource1(iface);
    let mut range: *mut layout_range = ::core::ptr::null_mut::<layout_range>();
    let mut next: *mut layout_range = ::core::ptr::null_mut::<layout_range>();
    let mut end: ::core::ffi::c_uint = 0;
    if position < (*layout).text_source.length {
        position = (position as ::core::ffi::c_uint).wrapping_add((*layout).text_source.offset)
            as UINT32 as UINT32;
        end = (*layout)
            .text_source
            .offset
            .wrapping_add((*layout).text_source.length);
        range = get_layout_range_by_pos(layout, position);
        *locale = &raw mut (*range).locale as *mut WCHAR;
        *text_len = (*range)
            .h
            .range
            .startPosition
            .wrapping_add((*range).h.range.length)
            .wrapping_sub(position);
        next = (list_next(&raw mut (*layout).ranges, &raw mut (*range).h.entry)
            as *mut ::core::ffi::c_char)
            .offset(
                -(core::mem::offset_of!(layout_range, h.entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut layout_range;
        while !next.is_null()
            && (*next).h.range.startPosition < end
            && wcscmp(
                &raw mut (*range).locale as *mut WCHAR,
                &raw mut (*next).locale as *mut WCHAR,
            ) == 0
        {
            *text_len = (*text_len).wrapping_add((*next).h.range.length);
            next = (list_next(&raw mut (*layout).ranges, &raw mut (*next).h.entry)
                as *mut ::core::ffi::c_char)
                .offset(
                    -(core::mem::offset_of!(layout_range, h.entry)
                        as ::core::ffi::c_ulonglong as isize),
                ) as *mut layout_range;
        }
        *text_len = min!(
            *text_len,
            ((*layout).text_source.length as UINT32).wrapping_sub(position),
        ) as UINT32;
    } else {
        *locale = ::core::ptr::null::<WCHAR>();
        *text_len = 0 as UINT32;
    }
    return S_OK;
}
unsafe extern "system" fn dwritetextlayout_source_GetNumberSubstitution(
    iface: *mut IDWriteTextAnalysisSource1,
    position: UINT32,
    text_len: *mut UINT32,
    substitution: *mut *mut IDWriteNumberSubstitution,
) -> HRESULT {
    // FIXME("%u %p %p: stub\n", position, text_len, substitution);
    E_NOTIMPL
}
unsafe extern "system" fn dwritetextlayout_source_GetVerticalGlyphOrientation(
    iface: *mut IDWriteTextAnalysisSource1,
    position: UINT32,
    length: *mut UINT32,
    orientation: *mut DWRITE_VERTICAL_GLYPH_ORIENTATION,
    bidi_level: *mut UINT8,
) -> HRESULT {
    // FIXME("%u %p %p %p: stub\n", position, length, orientation, bidi_level);
    E_NOTIMPL
}

unsafe extern "C" fn layout_format_from_textformat(
    mut layout: *mut dwrite_textlayout,
    mut format: *mut IDWriteTextFormat,
) -> HRESULT {
    let mut textformat: *mut dwrite_textformat = ::core::ptr::null_mut::<dwrite_textformat>();
    let mut format1: *mut IDWriteTextFormat1 = ::core::ptr::null_mut::<IDWriteTextFormat1>();
    let mut format3: *mut IDWriteTextFormat3 = ::core::ptr::null_mut::<IDWriteTextFormat3>();
    let mut len: UINT32 = 0;
    let mut hr: HRESULT = 0;
    textformat = unsafe_impl_from_IDWriteTextFormat(format);
    if !textformat.is_null() {
        (*layout).format = (*textformat).format;
        (*layout).format.locale = wcsdup((*textformat).format.locale) as *mut WCHAR;
        (*layout).format.family_name = wcsdup((*textformat).format.family_name) as *mut WCHAR;
        if (*layout).format.locale.is_null() || (*layout).format.family_name.is_null() {
            free((*layout).format.locale as *mut ::core::ffi::c_void);
            free((*layout).format.family_name as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        if !(*layout).format.trimmingsign.is_null() {
            IDWriteInlineObject_AddRef((*layout).format.trimmingsign);
        }
        if !(*layout).format.collection.is_null() {
            IDWriteFontCollection_AddRef((*layout).format.collection);
        }
        if !(*layout).format.fallback.is_null() {
            IDWriteFontFallback_AddRef((*layout).format.fallback);
        }
        return S_OK;
    }
    (*layout).format.weight = IDWriteTextFormat_GetFontWeight(format);
    (*layout).format.style = IDWriteTextFormat_GetFontStyle(format);
    (*layout).format.stretch = IDWriteTextFormat_GetFontStretch(format);
    (*layout).format.fontsize = IDWriteTextFormat_GetFontSize(format) as ::core::ffi::c_float;
    (*layout).format.tabstop = IDWriteTextFormat_GetIncrementalTabStop(format) as ::core::ffi::c_float;
    (*layout).format.textalignment = IDWriteTextFormat_GetTextAlignment(format);
    (*layout).format.paralign = IDWriteTextFormat_GetParagraphAlignment(format);
    (*layout).format.wrapping = IDWriteTextFormat_GetWordWrapping(format);
    (*layout).format.readingdir = IDWriteTextFormat_GetReadingDirection(format);
    (*layout).format.flow = IDWriteTextFormat_GetFlowDirection(format);
    hr = IDWriteTextFormat_GetLineSpacing(
        format,
        &raw mut (*layout).format.spacing.method,
        &raw mut (*layout).format.spacing.height,
        &raw mut (*layout).format.spacing.baseline,
    );
    if hr < 0 {
        return hr;
    }
    hr = IDWriteTextFormat_GetTrimming(
        format,
        &raw mut (*layout).format.trimming,
        &raw mut (*layout).format.trimmingsign,
    );
    if hr < 0 {
        return hr;
    }
    len = IDWriteTextFormat_GetLocaleNameLength(format);
    (*layout).format.locale = malloc(
        (len.wrapping_add(1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if (*layout).format.locale.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = IDWriteTextFormat_GetLocaleName(
        format,
        (*layout).format.locale,
        len.wrapping_add(1),
    );
    if hr < 0 {
        return hr;
    }
    (*layout).format.locale_len = len as ::core::ffi::c_uint;
    len = IDWriteTextFormat_GetFontFamilyNameLength(format);
    (*layout).format.family_name = malloc(
        (len.wrapping_add(1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if (*layout).format.family_name.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = IDWriteTextFormat_GetFontFamilyName(
        format,
        (*layout).format.family_name,
        len.wrapping_add(1),
    );
    if hr < 0 {
        return hr;
    }
    (*layout).format.family_len = len as ::core::ffi::c_uint;
    hr = IDWriteTextFormat_QueryInterface(
        format,
        &raw const IID_IDWriteTextFormat1,
        &raw mut format1 as *mut *mut ::core::ffi::c_void,
    );
    if hr == S_OK {
        let mut format2: *mut IDWriteTextFormat2 = ::core::ptr::null_mut::<IDWriteTextFormat2>();
        (*layout).format.vertical_orientation = IDWriteTextFormat1_GetVerticalGlyphOrientation(format1);
        (*layout).format.optical_alignment = IDWriteTextFormat1_GetOpticalAlignment(format1);
        IDWriteTextFormat1_GetFontFallback(format1, &raw mut (*layout).format.fallback);
        if IDWriteTextFormat1_QueryInterface(
            format1,
            &raw const IID_IDWriteTextFormat2,
            &raw mut format2 as *mut *mut ::core::ffi::c_void,
        ) == S_OK
        {
            IDWriteTextFormat2_GetLineSpacing(format2, &raw mut (*layout).format.spacing);
            IDWriteTextFormat2_Release(format2);
        }
        IDWriteTextFormat1_Release(format1);
    }
    hr = IDWriteTextFormat_QueryInterface(
        format,
        &raw const IID_IDWriteTextFormat3,
        &raw mut format3 as *mut *mut ::core::ffi::c_void,
    );
    if hr == S_OK {
        (*layout).format.automatic_axes = IDWriteTextFormat3_GetAutomaticFontAxes(format3);
        IDWriteTextFormat3_Release(format3);
    }
    return IDWriteTextFormat_GetFontCollection(format, &raw mut (*layout).format.collection);
}

unsafe extern "C" fn init_textlayout(
    mut desc: *const textlayout_desc,
    mut layout: *mut dwrite_textlayout,
) -> HRESULT {
    let mut range: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    let mut strike: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    let mut underline: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    let mut effect: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    let mut spacing: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    let mut typography: *mut layout_range_header = core::ptr::null_mut::<layout_range_header>();
    static mut r: DWRITE_TEXT_RANGE = DWRITE_TEXT_RANGE {
        startPosition: 0 as UINT32,
        length: !(0 as UINT32),
    };
    let mut hr: HRESULT = 0;
    (*layout).IDWriteTextLayout4_iface.lpVtbl = &raw const dwritetextlayoutvtbl;
    (*layout).IDWriteTextFormat3_iface.lpVtbl = &raw const dwritetextformat3_layout_vtbl;
    (*layout).IDWriteTextAnalysisSink1_iface.lpVtbl = &raw const dwritetextlayoutsinkvtbl;
    (*layout).IDWriteTextAnalysisSource1_iface.lpVtbl = &raw const dwritetextlayoutsourcevtbl;
    (*layout).refcount = 1 as LONG;
    (*layout).length = (*desc).length;
    (*layout).recompute = RECOMPUTE_EVERYTHING as USHORT;
    list_init(&raw mut (*layout).text_runs);
    list_init(&raw mut (*layout).inlineobjects);
    list_init(&raw mut (*layout).underlines);
    list_init(&raw mut (*layout).strikethrough);
    list_init(&raw mut (*layout).effective_runs);
    list_init(&raw mut (*layout).runs);
    list_init(&raw mut (*layout).lines);
    list_init(&raw mut (*layout).ranges);
    list_init(&raw mut (*layout).strike_ranges);
    list_init(&raw mut (*layout).underline_ranges);
    list_init(&raw mut (*layout).effects);
    list_init(&raw mut (*layout).spacing);
    list_init(&raw mut (*layout).typographies);
    (*layout).metrics.layoutWidth = (*desc).max_width;
    (*layout).metrics.layoutHeight = (*desc).max_height;

    (*layout).text = heap_strdupnW((*desc).string, (*desc).length) as *mut WCHAR;
    if (*desc).length != 0 && (*layout).text.is_null() {
        hr = E_OUTOFMEMORY;
    } else {
        hr = layout_format_from_textformat(layout, (*desc).format);
        if !(hr < (0 as HRESULT)) {
            range = alloc_layout_range(layout, &raw const r, (LAYOUT_RANGE_REGULAR) as layout_range_kind);
            strike = alloc_layout_range(layout, &raw const r, (LAYOUT_RANGE_STRIKETHROUGH) as layout_range_kind);
            underline = alloc_layout_range(layout, &raw const r, (LAYOUT_RANGE_UNDERLINE) as layout_range_kind);
            effect = alloc_layout_range(layout, &raw const r, (LAYOUT_RANGE_EFFECT) as layout_range_kind);
            spacing = alloc_layout_range(layout, &raw const r, (LAYOUT_RANGE_SPACING) as layout_range_kind);
            typography = alloc_layout_range(layout, &raw const r, (LAYOUT_RANGE_TYPOGRAPHY) as layout_range_kind);
            if range.is_null()
                || strike.is_null()
                || effect.is_null()
                || spacing.is_null()
                || typography.is_null()
                || underline.is_null()
            {
                free_layout_range(range);
                free_layout_range(strike);
                free_layout_range(underline);
                free_layout_range(effect);
                free_layout_range(spacing);
                free_layout_range(typography);
                hr = E_OUTOFMEMORY;
            } else {
                (*layout).measuringmode = (if (*desc).is_gdi_compatible != 0 {
                    if (*desc).use_gdi_natural != 0 {
                        DWRITE_MEASURING_MODE_GDI_NATURAL as ::core::ffi::c_int
                    } else {
                        DWRITE_MEASURING_MODE_GDI_CLASSIC as ::core::ffi::c_int
                    }
                } else {
                    DWRITE_MEASURING_MODE_NATURAL as ::core::ffi::c_int
                }) as DWRITE_MEASURING_MODE;
                (*layout).ppdip = (*desc).ppdip;
                (*layout).transform = if !(*desc).transform.is_null() {
                    *(*desc).transform
                } else {
                    identity
                };

                (*layout).factory = (*desc).factory;
                IDWriteFactory7_AddRef((*layout).factory);
                list_add_head(&raw mut (*layout).ranges, &raw mut (*range).entry);
                list_add_head(&raw mut (*layout).strike_ranges, &raw mut (*strike).entry);
                list_add_head(
                    &raw mut (*layout).underline_ranges,
                    &raw mut (*underline).entry,
                );
                list_add_head(&raw mut (*layout).effects, &raw mut (*effect).entry);
                list_add_head(&raw mut (*layout).spacing, &raw mut (*spacing).entry);
                list_add_head(
                    &raw mut (*layout).typographies,
                    &raw mut (*typography).entry,
                );

                hr = IDWriteFactory5_GetSystemFontCollection(
                    (*layout).factory as *mut IDWriteFactory5,
                    FALSE as BOOL,
                    &raw mut (*layout).system_collection as *mut *mut IDWriteFontCollection1,
                    FALSE as BOOL,
                );
                if !(hr < (0 as HRESULT)) {
                    return S_OK;
                }
            }
        }
    }
    // fail:
    IDWriteTextLayout4_Release(&raw mut (*layout).IDWriteTextLayout4_iface);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_textlayout(desc: *const textlayout_desc, layout: *mut *mut IDWriteTextLayout) -> HRESULT {
    let mut object: *mut dwrite_textlayout = core::ptr::null_mut();
    let mut hr: HRESULT;

    *layout = core::ptr::null_mut();

    if (*desc).max_width < 0.0f32 || (*desc).max_height < 0.0f32 {
        return E_INVALIDARG;
    }

    if (*desc).format.is_null() || (*desc).string.is_null() {
        return E_INVALIDARG;
    }

    object = calloc(
        1 as usize,
        core::mem::size_of::<dwrite_textlayout>() as usize,
    ) as *mut dwrite_textlayout;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = init_textlayout(desc, object);
    if hr == S_OK {
        *layout = core::ptr::addr_of_mut!((*object).IDWriteTextLayout4_iface) as *mut IDWriteTextLayout;
    }

    return hr;
}

unsafe extern "system" fn dwritetypography_QueryInterface(iface: *mut IDWriteTypography, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IDWriteTypography) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteTypography_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}
unsafe extern "system" fn dwritetypography_AddRef(mut iface: *mut IDWriteTypography) -> ULONG {
    let mut typography: *mut dwrite_typography = impl_from_IDWriteTypography(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*typography).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn dwritetypography_Release(iface: *mut IDWriteTypography) -> ULONG {
    let typography: *mut dwrite_typography = impl_from_IDWriteTypography(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*typography).refcount) as *mut i32,
    ) as ULONG;

    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);

    if refcount == 0 {
        free((*typography).features as *mut core::ffi::c_void);
        free(typography as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dwritetypography_AddFontFeature(iface: *mut IDWriteTypography, feature: DWRITE_FONT_FEATURE) -> HRESULT {
    let typography: *mut dwrite_typography = impl_from_IDWriteTypography(iface);

    TRACE!("%p, %s, %u.\n", iface, debugstr_fourcc(feature.nameTag as u32), feature.parameter);

    if ((dwrite_array_reserve(
        core::ptr::addr_of_mut!((*typography).features) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*typography).capacity),
        (*typography).count + 1,
        core::mem::size_of::<DWRITE_FONT_FEATURE>(),
    )) == 0) {
        return E_OUTOFMEMORY;
    }

    let fresh = (*typography).count;
    (*typography).count = (*typography).count.wrapping_add(1);
    *(*typography).features.add(fresh) = feature;

    return S_OK;
}
unsafe extern "system" fn dwritetypography_GetFontFeatureCount(iface: *mut IDWriteTypography) -> UINT32 {
    let typography: *mut dwrite_typography = impl_from_IDWriteTypography(iface);

    return (*typography).count as UINT32;
}

unsafe extern "system" fn dwritetypography_GetFontFeature(
    iface: *mut IDWriteTypography,
    index: UINT32,
    feature: *mut DWRITE_FONT_FEATURE,
) -> HRESULT {
    let typography: *mut dwrite_typography = impl_from_IDWriteTypography(iface);

    if index as usize >= (*typography).count {
        return E_INVALIDARG;
    }

    *feature = *(*typography).features.offset(index as isize);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_typography(mut ret: *mut *mut IDWriteTypography) -> HRESULT {
    let mut typography: *mut dwrite_typography = core::ptr::null_mut::<dwrite_typography>();

    *ret = core::ptr::null_mut::<IDWriteTypography>();

    typography = calloc(
        1 as size_t,
        core::mem::size_of::<dwrite_typography>() as size_t,
    ) as *mut dwrite_typography;

    if typography.is_null() {
        return E_OUTOFMEMORY;
    }

    (*typography).IDWriteTypography_iface.lpVtbl = core::ptr::addr_of!(dwritetypographyvtbl);
    (*typography).refcount = 1 as LONG;

    *ret = core::ptr::addr_of_mut!((*typography).IDWriteTypography_iface);

    return S_OK;
}

// COM vtable tables — generated from layout.c by vtbl_gen.py
/// layout.c:4793 `static const IDWriteTextLayout4Vtbl dwritetextlayoutvtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetextlayoutvtbl: IDWriteTextLayout4Vtbl = IDWriteTextLayout4Vtbl {
    QueryInterface: Some(dwritetextlayout_QueryInterface),
    AddRef: Some(dwritetextlayout_AddRef),
    Release: Some(dwritetextlayout_Release),
    SetTextAlignment: Some(dwritetextlayout_SetTextAlignment),
    SetParagraphAlignment: Some(dwritetextlayout_SetParagraphAlignment),
    SetWordWrapping: Some(dwritetextlayout_SetWordWrapping),
    SetReadingDirection: Some(dwritetextlayout_SetReadingDirection),
    SetFlowDirection: Some(dwritetextlayout_SetFlowDirection),
    SetIncrementalTabStop: Some(dwritetextlayout_SetIncrementalTabStop),
    SetTrimming: Some(dwritetextlayout_SetTrimming),
    SetLineSpacing: Some(dwritetextlayout_SetLineSpacing),
    GetTextAlignment: Some(dwritetextlayout_GetTextAlignment),
    GetParagraphAlignment: Some(dwritetextlayout_GetParagraphAlignment),
    GetWordWrapping: Some(dwritetextlayout_GetWordWrapping),
    GetReadingDirection: Some(dwritetextlayout_GetReadingDirection),
    GetFlowDirection: Some(dwritetextlayout_GetFlowDirection),
    GetIncrementalTabStop: Some(dwritetextlayout_GetIncrementalTabStop),
    GetTrimming: Some(dwritetextlayout_GetTrimming),
    GetLineSpacing: Some(dwritetextlayout_GetLineSpacing),
    GetFontCollection: Some(dwritetextlayout_GetFontCollection),
    GetFontFamilyNameLength: Some(dwritetextlayout_GetFontFamilyNameLength),
    GetFontFamilyName: Some(dwritetextlayout_GetFontFamilyName),
    GetFontWeight: Some(dwritetextlayout_GetFontWeight),
    GetFontStyle: Some(dwritetextlayout_GetFontStyle),
    GetFontStretch: Some(dwritetextlayout_GetFontStretch),
    GetFontSize: Some(dwritetextlayout_GetFontSize),
    GetLocaleNameLength: Some(dwritetextlayout_GetLocaleNameLength),
    GetLocaleName: Some(dwritetextlayout_GetLocaleName),
    SetMaxWidth: Some(dwritetextlayout_SetMaxWidth),
    SetMaxHeight: Some(dwritetextlayout_SetMaxHeight),
    SetFontCollection: Some(dwritetextlayout_SetFontCollection),
    SetFontFamilyName: Some(dwritetextlayout_SetFontFamilyName),
    SetFontWeight: Some(dwritetextlayout_SetFontWeight),
    SetFontStyle: Some(dwritetextlayout_SetFontStyle),
    SetFontStretch: Some(dwritetextlayout_SetFontStretch),
    SetFontSize: Some(dwritetextlayout_SetFontSize),
    SetUnderline: Some(dwritetextlayout_SetUnderline),
    SetStrikethrough: Some(dwritetextlayout_SetStrikethrough),
    SetDrawingEffect: Some(dwritetextlayout_SetDrawingEffect),
    SetInlineObject: Some(dwritetextlayout_SetInlineObject),
    SetTypography: Some(dwritetextlayout_SetTypography),
    SetLocaleName: Some(dwritetextlayout_SetLocaleName),
    GetMaxWidth: Some(dwritetextlayout_GetMaxWidth),
    GetMaxHeight: Some(dwritetextlayout_GetMaxHeight),
    IDWriteTextLayout_GetFontCollection: Some(dwritetextlayout_layout_GetFontCollection),
    IDWriteTextLayout_GetFontFamilyNameLength: Some(dwritetextlayout_layout_GetFontFamilyNameLength),
    IDWriteTextLayout_GetFontFamilyName: Some(dwritetextlayout_layout_GetFontFamilyName),
    IDWriteTextLayout_GetFontWeight: Some(dwritetextlayout_layout_GetFontWeight),
    IDWriteTextLayout_GetFontStyle: Some(dwritetextlayout_layout_GetFontStyle),
    IDWriteTextLayout_GetFontStretch: Some(dwritetextlayout_layout_GetFontStretch),
    IDWriteTextLayout_GetFontSize: Some(dwritetextlayout_layout_GetFontSize),
    GetUnderline: Some(dwritetextlayout_GetUnderline),
    GetStrikethrough: Some(dwritetextlayout_GetStrikethrough),
    GetDrawingEffect: Some(dwritetextlayout_GetDrawingEffect),
    GetInlineObject: Some(dwritetextlayout_GetInlineObject),
    GetTypography: Some(dwritetextlayout_GetTypography),
    IDWriteTextLayout_GetLocaleNameLength: Some(dwritetextlayout_layout_GetLocaleNameLength),
    IDWriteTextLayout_GetLocaleName: Some(dwritetextlayout_layout_GetLocaleName),
    Draw: Some(dwritetextlayout_Draw),
    GetLineMetrics: Some(dwritetextlayout_GetLineMetrics),
    GetMetrics: Some(dwritetextlayout_GetMetrics),
    GetOverhangMetrics: Some(dwritetextlayout_GetOverhangMetrics),
    GetClusterMetrics: Some(dwritetextlayout_GetClusterMetrics),
    DetermineMinWidth: Some(dwritetextlayout_DetermineMinWidth),
    HitTestPoint: Some(dwritetextlayout_HitTestPoint),
    HitTestTextPosition: Some(dwritetextlayout_HitTestTextPosition),
    HitTestTextRange: Some(dwritetextlayout_HitTestTextRange),
    SetPairKerning: Some(dwritetextlayout1_SetPairKerning),
    GetPairKerning: Some(dwritetextlayout1_GetPairKerning),
    SetCharacterSpacing: Some(dwritetextlayout1_SetCharacterSpacing),
    GetCharacterSpacing: Some(dwritetextlayout1_GetCharacterSpacing),
    IDWriteTextLayout2_GetMetrics: Some(dwritetextlayout2_GetMetrics),
    SetVerticalGlyphOrientation: Some(dwritetextlayout2_SetVerticalGlyphOrientation),
    GetVerticalGlyphOrientation: Some(dwritetextlayout2_GetVerticalGlyphOrientation),
    SetLastLineWrapping: Some(dwritetextlayout2_SetLastLineWrapping),
    GetLastLineWrapping: Some(dwritetextlayout2_GetLastLineWrapping),
    SetOpticalAlignment: Some(dwritetextlayout2_SetOpticalAlignment),
    GetOpticalAlignment: Some(dwritetextlayout2_GetOpticalAlignment),
    SetFontFallback: Some(dwritetextlayout2_SetFontFallback),
    GetFontFallback: Some(dwritetextlayout2_GetFontFallback),
    InvalidateLayout: Some(dwritetextlayout3_InvalidateLayout),
    IDWriteTextLayout3_SetLineSpacing: Some(dwritetextlayout3_SetLineSpacing),
    IDWriteTextLayout3_GetLineSpacing: Some(dwritetextlayout3_GetLineSpacing),
    IDWriteTextLayout3_GetLineMetrics: Some(dwritetextlayout3_GetLineMetrics),
    SetFontAxisValues: Some(dwritetextlayout4_SetFontAxisValues),
    GetFontAxisValueCount: Some(dwritetextlayout4_GetFontAxisValueCount),
    GetFontAxisValues: Some(dwritetextlayout4_GetFontAxisValues),
    GetAutomaticFontAxes: Some(dwritetextlayout4_GetAutomaticFontAxes),
    SetAutomaticFontAxes: Some(dwritetextlayout4_SetAutomaticFontAxes),
};

/// layout.c:5359 `static const IDWriteTextFormat3Vtbl dwritetextformat3_layout_vtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetextformat3_layout_vtbl: IDWriteTextFormat3Vtbl = IDWriteTextFormat3Vtbl {
    QueryInterface: Some(dwritetextformat_layout_QueryInterface),
    AddRef: Some(dwritetextformat_layout_AddRef),
    Release: Some(dwritetextformat_layout_Release),
    SetTextAlignment: Some(dwritetextformat_layout_SetTextAlignment),
    SetParagraphAlignment: Some(dwritetextformat_layout_SetParagraphAlignment),
    SetWordWrapping: Some(dwritetextformat_layout_SetWordWrapping),
    SetReadingDirection: Some(dwritetextformat_layout_SetReadingDirection),
    SetFlowDirection: Some(dwritetextformat_layout_SetFlowDirection),
    SetIncrementalTabStop: Some(dwritetextformat_layout_SetIncrementalTabStop),
    SetTrimming: Some(dwritetextformat_layout_SetTrimming),
    SetLineSpacing: Some(dwritetextformat_layout_SetLineSpacing),
    GetTextAlignment: Some(dwritetextformat_layout_GetTextAlignment),
    GetParagraphAlignment: Some(dwritetextformat_layout_GetParagraphAlignment),
    GetWordWrapping: Some(dwritetextformat_layout_GetWordWrapping),
    GetReadingDirection: Some(dwritetextformat_layout_GetReadingDirection),
    GetFlowDirection: Some(dwritetextformat_layout_GetFlowDirection),
    GetIncrementalTabStop: Some(dwritetextformat_layout_GetIncrementalTabStop),
    GetTrimming: Some(dwritetextformat_layout_GetTrimming),
    GetLineSpacing: Some(dwritetextformat_layout_GetLineSpacing),
    GetFontCollection: Some(dwritetextformat_layout_GetFontCollection),
    GetFontFamilyNameLength: Some(dwritetextformat_layout_GetFontFamilyNameLength),
    GetFontFamilyName: Some(dwritetextformat_layout_GetFontFamilyName),
    GetFontWeight: Some(dwritetextformat_layout_GetFontWeight),
    GetFontStyle: Some(dwritetextformat_layout_GetFontStyle),
    GetFontStretch: Some(dwritetextformat_layout_GetFontStretch),
    GetFontSize: Some(dwritetextformat_layout_GetFontSize),
    GetLocaleNameLength: Some(dwritetextformat_layout_GetLocaleNameLength),
    GetLocaleName: Some(dwritetextformat_layout_GetLocaleName),
    SetVerticalGlyphOrientation: Some(dwritetextformat1_layout_SetVerticalGlyphOrientation),
    GetVerticalGlyphOrientation: Some(dwritetextformat1_layout_GetVerticalGlyphOrientation),
    SetLastLineWrapping: Some(dwritetextformat1_layout_SetLastLineWrapping),
    GetLastLineWrapping: Some(dwritetextformat1_layout_GetLastLineWrapping),
    SetOpticalAlignment: Some(dwritetextformat1_layout_SetOpticalAlignment),
    GetOpticalAlignment: Some(dwritetextformat1_layout_GetOpticalAlignment),
    SetFontFallback: Some(dwritetextformat1_layout_SetFontFallback),
    GetFontFallback: Some(dwritetextformat1_layout_GetFontFallback),
    IDWriteTextFormat2_SetLineSpacing: Some(dwritetextformat2_layout_SetLineSpacing),
    IDWriteTextFormat2_GetLineSpacing: Some(dwritetextformat2_layout_GetLineSpacing),
    SetFontAxisValues: Some(dwritetextformat3_layout_SetFontAxisValues),
    GetFontAxisValueCount: Some(dwritetextformat3_layout_GetFontAxisValueCount),
    GetFontAxisValues: Some(dwritetextformat3_layout_GetFontAxisValues),
    GetAutomaticFontAxes: Some(dwritetextformat3_layout_GetAutomaticFontAxes),
    SetAutomaticFontAxes: Some(dwritetextformat3_layout_SetAutomaticFontAxes),
};

/// layout.c:5509 `static const IDWriteTextAnalysisSink1Vtbl dwritetextlayoutsinkvtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetextlayoutsinkvtbl: IDWriteTextAnalysisSink1Vtbl = IDWriteTextAnalysisSink1Vtbl {
    QueryInterface: Some(dwritetextlayout_sink_QueryInterface),
    AddRef: Some(dwritetextlayout_sink_AddRef),
    Release: Some(dwritetextlayout_sink_Release),
    SetScriptAnalysis: Some(dwritetextlayout_sink_SetScriptAnalysis),
    SetLineBreakpoints: Some(dwritetextlayout_sink_SetLineBreakpoints),
    SetBidiLevel: Some(dwritetextlayout_sink_SetBidiLevel),
    SetNumberSubstitution: Some(dwritetextlayout_sink_SetNumberSubstitution),
    SetGlyphOrientation: Some(dwritetextlayout_sink_SetGlyphOrientation),
};

/// layout.c:5647 `static const IDWriteTextAnalysisSource1Vtbl dwritetextlayoutsourcevtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetextlayoutsourcevtbl: IDWriteTextAnalysisSource1Vtbl = IDWriteTextAnalysisSource1Vtbl {
    QueryInterface: Some(dwritetextlayout_source_QueryInterface),
    AddRef: Some(dwritetextlayout_source_AddRef),
    Release: Some(dwritetextlayout_source_Release),
    GetTextAtPosition: Some(dwritetextlayout_source_GetTextAtPosition),
    GetTextBeforePosition: Some(dwritetextlayout_source_GetTextBeforePosition),
    GetParagraphReadingDirection: Some(dwritetextlayout_source_GetParagraphReadingDirection),
    GetLocaleName: Some(dwritetextlayout_source_GetLocaleName),
    GetNumberSubstitution: Some(dwritetextlayout_source_GetNumberSubstitution),
    GetVerticalGlyphOrientation: Some(dwritetextlayout_source_GetVerticalGlyphOrientation),
};

/// layout.c:5945 `static const IDWriteTypographyVtbl dwritetypographyvtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetypographyvtbl: IDWriteTypographyVtbl = IDWriteTypographyVtbl {
    QueryInterface: Some(dwritetypography_QueryInterface),
    AddRef: Some(dwritetypography_AddRef),
    Release: Some(dwritetypography_Release),
    AddFontFeature: Some(dwritetypography_AddFontFeature),
    GetFontFeatureCount: Some(dwritetypography_GetFontFeatureCount),
    GetFontFeature: Some(dwritetypography_GetFontFeature),
};
