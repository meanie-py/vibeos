use crate::dwrite::opentype::opentype_get_typographic_features;
use crate::dwrite::opentype::opentype_is_whitespace;
use crate::dwrite::opentype::opentype_layout_apply_gpos_features;
use crate::dwrite::opentype::opentype_layout_apply_gsub_features;
use crate::dwrite::opentype::opentype_layout_check_feature;
use crate::dwrite::opentype::opentype_layout_find_language;
use crate::dwrite::opentype::opentype_layout_find_script;
use crate::dwrite::opentype::opentype_layout_scriptshaping_cache_init;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut default_shaper: shaper = unsafe {
    shaper {
        collect_features: None,
        setup_masks: Some(
            default_shaper_setup_masks
                as unsafe extern "C" fn(*mut scriptshaping_context, *const shaping_features) -> (),
        ),
    }
};

// COBJMACROS: feature flag with no value; no Rust declaration needed.
// WINE_DEFAULT_DEBUG_CHANNEL(dwrite): function-like debug-channel macro; no declaration emitted.
// GET_BE_DWORD(x): function-like macro; inlined at use sites as RtlUlongByteSwap(x) on little-endian targets.
#[no_mangle]
pub unsafe extern "C" fn create_scriptshaping_cache(
    mut context: *mut ::core::ffi::c_void,
    mut font_ops: *const shaping_font_ops,
) -> *mut scriptshaping_cache {
    let mut cache: *mut scriptshaping_cache = ::core::ptr::null_mut::<scriptshaping_cache>();
    cache = calloc(
        1 as size_t,
        ::core::mem::size_of::<scriptshaping_cache>() as size_t,
    ) as *mut scriptshaping_cache;
    if cache.is_null() {
        return ::core::ptr::null_mut::<scriptshaping_cache>();
    }
    (*cache).font = font_ops as *const shaping_font_ops;
    (*cache).context = context;
    opentype_layout_scriptshaping_cache_init(cache);
    (*cache).upem = (*(*cache).font)
        .get_font_upem
        .unwrap_unchecked()((*cache).context);
    return cache;
}
#[no_mangle]
pub unsafe extern "C" fn release_scriptshaping_cache(cache: *mut scriptshaping_cache) {
    if cache.is_null() {
        return;
    }
    ((*(*cache).font).release_font_table.unwrap_unchecked())((*cache).context, (*cache).gdef.table.context);
    ((*(*cache).font).release_font_table.unwrap_unchecked())((*cache).context, (*cache).gsub.table.context);
    ((*(*cache).font).release_font_table.unwrap_unchecked())((*cache).context, (*cache).gpos.table.context);
    free(cache as *mut core::ffi::c_void);
}

unsafe extern "C" fn shape_select_script(
    mut cache: *const scriptshaping_cache,
    mut kind: DWORD,
    mut scripts: *const u32,
    mut script_index: *mut u32,
) -> u32 {
    static mut fallback_scripts: [u32; 4] = [
        ('T' as u8 as u32) << 24 | ('L' as u8 as u32) << 16 | ('F' as u8 as u32) << 8 | 'D' as u8 as u32,
        ('t' as u8 as u32) << 24 | ('l' as u8 as u32) << 16 | ('f' as u8 as u32) << 8 | 'd' as u8 as u32,
        ('n' as u8 as u32) << 24 | ('t' as u8 as u32) << 16 | ('a' as u8 as u32) << 8 | 'l' as u8 as u32,
        0,
    ];
    let mut script: u32 = 0;

    while !scripts.is_null() && *scripts != 0 {
        script = opentype_layout_find_script(
            cache,
            kind as u32,
            *scripts as DWORD,
            script_index,
        );
        if script != 0 {
            return script;
        }
        scripts = scripts.offset(1);
    }

    scripts = core::ptr::addr_of!(fallback_scripts) as *const u32;
    while *scripts != 0 {
        script = opentype_layout_find_script(
            cache,
            kind as u32,
            *scripts as DWORD,
            script_index,
        );
        if script != 0 {
            return script;
        }
        scripts = scripts.offset(1);
    }

    return 0;
}

unsafe extern "C" fn shape_select_language(
    cache: *const scriptshaping_cache,
    kind: DWORD,
    mut script_index: ::core::ffi::c_uint,
    mut language: DWORD,
    language_index: *mut ::core::ffi::c_uint,
) -> DWORD {
    /* Specified language -> 'dflt'. */
    language = opentype_layout_find_language(cache, kind as ::core::ffi::c_uint, language, script_index, language_index) as DWORD;
    if language != 0 {
        return language;
    }

    language = opentype_layout_find_language(
        cache,
        kind as ::core::ffi::c_uint,
        DWRITE_MAKE_OPENTYPE_TAG!('d' as i32, 'f' as i32, 'l' as i32, 't' as i32) as DWORD,
        script_index,
        language_index,
    ) as DWORD;
    if language != 0 {
        return language;
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn shape_add_feature_full(features: *mut shaping_features, tag: u32, flags: u32, value: u32) {
    let mut i: u32 = (*features).count as u32;
    if dwrite_array_reserve(
        &raw mut (*features).features as *mut *mut core::ffi::c_void,
        &raw mut (*features).capacity,
        (*features).count.wrapping_add(1 as _) as _,
        core::mem::size_of::<shaping_feature>() as _,
    ) == 0
    {
        return;
    }
    (*(*features).features.offset(i as isize)).tag = tag;
    (*(*features).features.offset(i as isize)).flags = flags;
    (*(*features).features.offset(i as isize)).max_value = value;
    (*(*features).features.offset(i as isize)).default_value =
        if flags & FEATURE_GLOBAL as u32 != 0 {
            value
        } else {
            0 as u32
        };
    (*(*features).features.offset(i as isize)).stage = (*features).stage;
    (*features).count = (*features).count.wrapping_add(1);
}

unsafe extern "C" fn shape_add_feature(features: *mut shaping_features, tag: core::ffi::c_uint) {
    shape_add_feature_full(features, tag, FEATURE_GLOBAL, 1);
}
#[no_mangle]
pub unsafe extern "C" fn shape_enable_feature(
    features: *mut shaping_features,
    tag: ::core::ffi::c_uint,
    flags: ::core::ffi::c_uint,
) {
    shape_add_feature_full(features, tag, FEATURE_GLOBAL | flags, 1);
}
#[no_mangle]
pub unsafe extern "C" fn shape_start_next_stage(features: *mut shaping_features, func: stage_func) {
    (*features).stages[(*features).stage as usize].func = func;
    (*features).stage = (*features).stage.wrapping_add(1);
}

unsafe extern "C" fn features_sorting_compare(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut left: *const shaping_feature = a as *const shaping_feature;
    let mut right: *const shaping_feature = b as *const shaping_feature;
    return if (*left).tag != (*right).tag {
        if (*left).tag < (*right).tag {
            -1
        } else {
            1
        }
    } else {
        0
    };
}

unsafe extern "C" fn shape_merge_features(
    mut context: *mut scriptshaping_context,
    mut features: *mut shaping_features,
) {
    let mut user_features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES =
        (*context).user_features.features;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    if !user_features.is_null() && !(*context).user_features.range_lengths.is_null() {
        let mut flags: ::core::ffi::c_uint = (if (*context).user_features.range_count
            == 1
            && *(*context)
                .user_features
                .range_lengths
                .offset(0 as isize)
                == (*context).length
        {
            FEATURE_GLOBAL
        } else {
            0
        }) as ::core::ffi::c_uint;
        i = 0 as ::core::ffi::c_uint;
        while i < (*context).user_features.range_count {
            j = 0 as ::core::ffi::c_uint;
            while j < (**user_features.offset(i as isize)).featureCount {
                shape_add_feature_full(
                    features,
                    (*(**user_features.offset(i as isize))
                        .features
                        .offset(j as isize))
                    .nameTag as ::core::ffi::c_uint,
                    flags,
                    (*(**user_features.offset(i as isize))
                        .features
                        .offset(j as isize))
                    .parameter as ::core::ffi::c_uint,
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    qsort(
        (*features).features as *mut ::core::ffi::c_void,
        (*features).count,
        ::core::mem::size_of::<shaping_feature>() as size_t,
        Some(
            features_sorting_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    i = 1 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*features).count {
        if (*(*features).features.offset(i as isize)).tag
            != (*(*features).features.offset(j as isize)).tag
        {
            j = j.wrapping_add(1);
            *(*features).features.offset(j as isize) = *(*features).features.offset(i as isize);
        } else {
            if (*(*features).features.offset(i as isize)).flags
                & FEATURE_GLOBAL as ::core::ffi::c_uint
                != 0
            {
                (*(*features).features.offset(j as isize)).flags |=
                    FEATURE_GLOBAL as ::core::ffi::c_uint;
                (*(*features).features.offset(j as isize)).max_value =
                    (*(*features).features.offset(i as isize)).max_value;
                (*(*features).features.offset(j as isize)).default_value =
                    (*(*features).features.offset(i as isize)).default_value;
            } else {
                if (*(*features).features.offset(j as isize)).flags
                    & FEATURE_GLOBAL as ::core::ffi::c_uint
                    != 0
                {
                    (*(*features).features.offset(j as isize)).flags ^=
                        FEATURE_GLOBAL as ::core::ffi::c_uint;
                }
                (*(*features).features.offset(j as isize)).max_value = max!(
                    (*(*features).features.offset(j as isize)).max_value,
                    (*(*features).features.offset(i as isize)).max_value,
                );
            }
            (*(*features).features.offset(j as isize)).flags |=
                (*(*features).features.offset(i as isize)).flags
                    & FEATURE_HAS_FALLBACK as ::core::ffi::c_uint;
            (*(*features).features.offset(j as isize)).stage = min!(
                (*(*features).features.offset(j as isize)).stage,
                (*(*features).features.offset(i as isize)).stage,
            );
        }
        i = i.wrapping_add(1);
    }
    (*features).count = j.wrapping_add(1 as ::core::ffi::c_uint) as size_t;
}

unsafe extern "C" fn default_shaper_setup_masks(
    context: *mut scriptshaping_context,
    features: *const shaping_features,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*context).glyph_count {
        let fresh15 = &mut *(*context).u.buffer.glyph_props.offset(i as isize);
        (*fresh15).set_justification(
            (if opentype_is_whitespace((*(*context).glyph_infos.offset(i as isize)).codepoint)
                as ::core::ffi::c_int
                != 0
            {
                SCRIPT_JUSTIFY_BLANK as ::core::ffi::c_int
            } else {
                SCRIPT_JUSTIFY_CHARACTER as ::core::ffi::c_int
            }) as UINT16,
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shape_set_shaper(mut context: *mut scriptshaping_context) {
    match (*context).script {
        3 | 81 => {
            (*context).shaper = core::ptr::addr_of!(arabic_shaper);
        }
        _ => {
            (*context).shaper = core::ptr::addr_of!(default_shaper);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn shape_get_positions(
    mut context: *mut scriptshaping_context,
    mut scripts: *const ::core::ffi::c_uint,
) -> HRESULT {
    static mut common_features: [shaping_feature; 4] = [
        shaping_feature {
            tag: ('m' as i32 as UINT8 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int
                | ('v' as i32 as UINT8 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_int
                | ('b' as i32 as UINT8 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int
                | 'a' as i32 as UINT8 as ::core::ffi::c_uint,
            index: 0,
            flags: 0,
            max_value: 0,
            default_value: 0,
            mask: 0,
            shift: 0,
            stage: 0,
        },
        shaping_feature {
            tag: ('m' as i32 as UINT8 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int
                | ('w' as i32 as UINT8 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_int
                | ('l' as i32 as UINT8 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int
                | 'b' as i32 as UINT8 as ::core::ffi::c_uint,
            index: 0,
            flags: 0,
            max_value: 0,
            default_value: 0,
            mask: 0,
            shift: 0,
            stage: 0,
        },
        shaping_feature {
            tag: ('k' as i32 as UINT8 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int
                | ('r' as i32 as UINT8 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_int
                | ('a' as i32 as UINT8 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int
                | 'm' as i32 as UINT8 as ::core::ffi::c_uint,
            index: FEATURE_MANUAL_JOINERS as ::core::ffi::c_uint,
            flags: 0,
            max_value: 0,
            default_value: 0,
            mask: 0,
            shift: 0,
            stage: 0,
        },
        shaping_feature {
            tag: ('k' as i32 as UINT8 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int
                | ('m' as i32 as UINT8 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_int
                | ('k' as i32 as UINT8 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int
                | 'm' as i32 as UINT8 as ::core::ffi::c_uint,
            index: FEATURE_MANUAL_JOINERS as ::core::ffi::c_uint,
            flags: 0,
            max_value: 0,
            default_value: 0,
            mask: 0,
            shift: 0,
            stage: 0,
        },
    ];
    static mut horizontal_features: [::core::ffi::c_uint; 3] = [
        ('s' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
            | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
            | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
            | 'c' as i32 as UINT8 as UINT32,
        ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
            | ('s' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
            | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
            | 'd' as i32 as UINT8 as UINT32,
        ('n' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
            | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
            | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
            | 'k' as i32 as UINT8 as UINT32,
    ];
    let mut cache: *mut scriptshaping_cache = (*context).cache;
    let mut script_index: ::core::ffi::c_uint = 0;
    let mut language_index: ::core::ffi::c_uint = 0;
    let mut script: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut features: shaping_features = shaping_features {
        features: ::core::ptr::null_mut::<shaping_feature>(),
        count: 0,
        capacity: 0,
        stage: 0,
        stages: [shaping_stage {
            func: None,
            last_lookup: 0,
        }; 16],
    };
    shape_set_shaper(context);
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of::<[shaping_feature; 4]>() as usize)
            .wrapping_div(::core::mem::size_of::<shaping_feature>() as usize)
    {
        shape_add_feature_full(
            &raw mut features,
            common_features[i as usize].tag,
            FEATURE_GLOBAL as ::core::ffi::c_uint
                | common_features[i as usize].flags,
            1 as ::core::ffi::c_uint,
        );
        i = i.wrapping_add(1);
    }
    if (*context).is_sideways == 0 {
        i = 0 as ::core::ffi::c_uint;
        while (i as usize)
            < (::core::mem::size_of::<[::core::ffi::c_uint; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
        {
            shape_add_feature(&raw mut features, horizontal_features[i as usize]);
            i = i.wrapping_add(1);
        }
    }
    shape_merge_features(context, &raw mut features);
    if !(*cache).gpos.table.data.is_null() {
        script = shape_select_script(
            cache,
            MS_GPOS_TAG as DWORD,
            scripts,
            &raw mut script_index,
        );
        if script != 0 {
            let mut language: DWORD = (*context).language_tag as DWORD;
            language = shape_select_language(
                cache,
                MS_GPOS_TAG as DWORD,
                script_index,
                language,
                &raw mut language_index,
            );
            if language != 0 {
                WINE_TRACE!("script %s, language %s.\n", debugstr_fourcc(script), if language != !(0 as ::core::ffi::c_uint) as DWORD { debugstr_fourcc(language as ::core::ffi::c_uint) } else { b"deflangsys\0" as *const u8 as *const ::core::ffi::c_char });
                opentype_layout_apply_gpos_features(
                    context,
                    script_index,
                    language_index,
                    &raw mut features,
                );
            }
        }
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*context).glyph_count {
        if (*(*context).u.pos.glyph_props.offset(i as isize)).isZeroWidthSpace() != 0 {
            *(*context).advances.offset(i as isize) = 0.0f32;
        }
        i = i.wrapping_add(1);
    }
    free(features.features as *mut ::core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn shape_get_script_lang_index(context: *mut scriptshaping_context, scripts: *const u32, table: u32, script_index: *mut u32, language_index: *mut u32) -> u32 {
    let mut script: u32;

    /* Resolve script tag to actually supported script. */
    script = shape_select_script((*context).cache, table as DWORD, scripts, script_index);
    if script != 0 {
        let mut language: u32 = (*context).language_tag as u32;
        language = shape_select_language((*context).cache, table as DWORD, *script_index, language as DWORD, language_index) as u32;
        if language != 0 {
            return script;
        }
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn shape_get_glyphs(context: *mut scriptshaping_context, scripts: *const u32) -> HRESULT {
    static common_features: [u32; 3] = [
        DWRITE_MAKE_OPENTYPE_TAG!('c', 'c', 'm', 'p'),
        DWRITE_MAKE_OPENTYPE_TAG!('l', 'o', 'c', 'l'),
        DWRITE_MAKE_OPENTYPE_TAG!('r', 'l', 'i', 'g'),
    ];
    static horizontal_features: [u32; 4] = [
        DWRITE_MAKE_OPENTYPE_TAG!('c', 'a', 'l', 't'),
        DWRITE_MAKE_OPENTYPE_TAG!('c', 'l', 'i', 'g'),
        DWRITE_MAKE_OPENTYPE_TAG!('l', 'i', 'g', 'a'),
        DWRITE_MAKE_OPENTYPE_TAG!('r', 'c', 'l', 't'),
    ];
    let mut script_index: u32 = core::mem::zeroed();
    let mut language_index: u32 = core::mem::zeroed();
    let mut features: shaping_features = core::mem::zeroed::<shaping_features>();
    let mut i: u32;

    shape_set_shaper(context);

    if (*context).is_sideways == 0 {
        if (*context).is_rtl != 0 {
            shape_enable_feature(
                core::ptr::addr_of_mut!(features),
                DWRITE_MAKE_OPENTYPE_TAG!('r', 't', 'l', 'a'),
                0,
            );
            shape_add_feature_full(
                core::ptr::addr_of_mut!(features),
                DWRITE_MAKE_OPENTYPE_TAG!('r', 't', 'l', 'm'),
                0,
                1,
            );
        } else {
            shape_enable_feature(
                core::ptr::addr_of_mut!(features),
                DWRITE_MAKE_OPENTYPE_TAG!('l', 't', 'r', 'a'),
                0,
            );
            shape_enable_feature(
                core::ptr::addr_of_mut!(features),
                DWRITE_MAKE_OPENTYPE_TAG!('l', 't', 'r', 'm'),
                0,
            );
        }
    }

    if (*(*context).shaper).collect_features.is_some() {
        (*(*context).shaper)
            .collect_features
            .unwrap_unchecked()(context, core::ptr::addr_of_mut!(features));
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(common_features) as usize {
        shape_add_feature(core::ptr::addr_of_mut!(features), common_features[i as usize]);
        i = i.wrapping_add(1);
    }

    /* Horizontal features */
    if (*context).is_sideways == 0 {
        i = 0;
        while (i as usize) < ARRAY_SIZE!(horizontal_features) as usize {
            shape_add_feature(core::ptr::addr_of_mut!(features), horizontal_features[i as usize]);
            i = i.wrapping_add(1);
        }
    } else {
        shape_enable_feature(
            core::ptr::addr_of_mut!(features),
            DWRITE_MAKE_OPENTYPE_TAG!('v', 'e', 'r', 't'),
            FEATURE_GLOBAL_SEARCH,
        );
    }

    shape_merge_features(context, core::ptr::addr_of_mut!(features));

    /* Resolve script tag to actually supported script. */
    shape_get_script_lang_index(
        context,
        scripts,
        MS_GSUB_TAG,
        core::ptr::addr_of_mut!(script_index),
        core::ptr::addr_of_mut!(language_index),
    );
    opentype_layout_apply_gsub_features(
        context,
        script_index,
        language_index,
        core::ptr::addr_of_mut!(features),
    );

    free(features.features as *mut core::ffi::c_void);

    return if (*context).glyph_count <= (*context).u.subst.max_glyph_count {
        S_OK
    } else {
        E_NOT_SUFFICIENT_BUFFER
    };
}

unsafe extern "C" fn tag_array_sorting_compare(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> i32 {
    let mut left: u32 = GET_BE_DWORD!(*(a as *const u32));
    let mut right: u32 = GET_BE_DWORD!(*(b as *const u32));
    return if left != right {
        if left < right {
            -1
        } else {
            1
        }
    } else {
        0
    };
}
#[no_mangle]
pub unsafe extern "C" fn shape_get_typographic_features(
    context: *mut scriptshaping_context,
    scripts: *const ::core::ffi::c_uint,
    max_tagcount: ::core::ffi::c_uint,
    actual_tagcount: *mut ::core::ffi::c_uint,
    tags: *mut DWRITE_FONT_FEATURE_TAG,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut script_index: ::core::ffi::c_uint = core::mem::zeroed();
    let mut language_index: ::core::ffi::c_uint = core::mem::zeroed();
    let mut t: tag_array = core::mem::zeroed();

    /* Collect from both tables, sort and remove duplicates. */

    shape_get_script_lang_index(context, scripts, MS_GSUB_TAG, core::ptr::addr_of_mut!(script_index), core::ptr::addr_of_mut!(language_index));
    opentype_get_typographic_features(core::ptr::addr_of_mut!((*(*context).cache).gsub), script_index, language_index, core::ptr::addr_of_mut!(t));

    shape_get_script_lang_index(context, scripts, MS_GPOS_TAG, core::ptr::addr_of_mut!(script_index), core::ptr::addr_of_mut!(language_index));
    opentype_get_typographic_features(core::ptr::addr_of_mut!((*(*context).cache).gpos), script_index, language_index, core::ptr::addr_of_mut!(t));

    if t.count == 0 {
        *actual_tagcount = 0;
        return S_OK;
    }

    /* Sort and remove duplicates. */
    qsort(
        t.tags as *mut ::core::ffi::c_void,
        t.count,
        ::core::mem::size_of::<::core::ffi::c_uint>() as usize,
        Some(
            tag_array_sorting_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );

    i = 1;
    j = 0;
    while (i as usize) < t.count {
        if *t.tags.add(i as usize) != *t.tags.add(j as usize) {
            j = j.wrapping_add(1);
            *t.tags.add(j as usize) = *t.tags.add(i as usize);
        }
        i = i.wrapping_add(1);
    }
    t.count = j.wrapping_add(1) as usize;

    if t.count <= max_tagcount as usize {
        memcpy(
            tags as *mut ::core::ffi::c_void,
            t.tags as *const ::core::ffi::c_void,
            t.count.wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize),
        );
    }

    *actual_tagcount = t.count as ::core::ffi::c_uint;

    free(t.tags as *mut ::core::ffi::c_void);

    return if t.count <= max_tagcount as usize {
        S_OK
    } else {
        E_NOT_SUFFICIENT_BUFFER
    };
}
#[no_mangle]
pub unsafe extern "C" fn shape_check_typographic_feature(
    mut context: *mut scriptshaping_context,
    mut scripts: *const ::core::ffi::c_uint,
    mut tag: ::core::ffi::c_uint,
    mut glyph_count: ::core::ffi::c_uint,
    mut glyphs: *const UINT16,
    mut feature_applies: *mut UINT8,
) -> HRESULT {
    static tables: [::core::ffi::c_uint; 2] = [MS_GSUB_TAG, MS_GPOS_TAG];
    let mut feature: shaping_feature = shaping_feature {
        tag: tag,
        index: 0,
        flags: 0,
        max_value: 0,
        default_value: 0,
        mask: 0,
        shift: 0,
        stage: 0,
    };
    let mut script_index: ::core::ffi::c_uint = 0;
    let mut language_index: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    memset(
        feature_applies as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (glyph_count as usize).wrapping_mul(::core::mem::size_of::<UINT8>() as usize),
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(tables) as usize {
        shape_get_script_lang_index(
            context,
            scripts,
            tables[i as usize],
            &raw mut script_index,
            &raw mut language_index,
        );
        (*context).table = if tables[i as usize] == MS_GSUB_TAG {
            &raw mut (*(*context).cache).gsub
        } else {
            &raw mut (*(*context).cache).gpos
        };
        /* Skip second table if feature applies to all. */
        if opentype_layout_check_feature(
            context,
            script_index,
            language_index,
            &raw mut feature,
            glyph_count,
            glyphs,
            feature_applies,
        ) != 0
        {
            break;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}
