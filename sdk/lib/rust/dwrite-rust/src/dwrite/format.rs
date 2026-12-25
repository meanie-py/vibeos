// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_795BE3664A9A: [u16; 2] = [0x2026u16, 0x0000];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dwrite): debug-channel macro, no declaration emitted.
// #define COBJMACROS: flag-only macro, no constant emitted.

#[repr(C)]
#[allow(non_snake_case)]
#[derive(Copy, Clone)]
pub struct dwrite_trimmingsign {
    pub IDWriteInlineObject_iface: IDWriteInlineObject,
    pub refcount: LONG,
    pub layout: *mut IDWriteTextLayout,
}

static dwritetextformat_GetIncrementalTabStop_FILE: [u8; 0] = [];
unsafe extern "C" fn impl_from_IDWriteInlineObject(iface: *mut IDWriteInlineObject) -> *mut dwrite_trimmingsign {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dwrite_trimmingsign, IDWriteInlineObject_iface)) as *mut dwrite_trimmingsign;
}
#[no_mangle]
pub unsafe extern "C" fn release_format_data(data: *mut dwrite_textformat_data) {
    if !(*data).collection.is_null() {
        IDWriteFontCollection_Release((*data).collection);
    }
    if !(*data).fallback.is_null() {
        IDWriteFontFallback_Release((*data).fallback);
    }
    if !(*data).trimmingsign.is_null() {
        IDWriteInlineObject_Release((*data).trimmingsign);
    }
    free((*data).family_name as *mut core::ffi::c_void);
    free((*data).locale as *mut core::ffi::c_void);
    free((*data).axis_values as *mut core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IDWriteTextFormat3(iface: *mut IDWriteTextFormat3) -> *mut dwrite_textformat {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dwrite_textformat, IDWriteTextFormat3_iface)) as *mut dwrite_textformat;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_textalignment(mut format: *mut dwrite_textformat_data, mut alignment: DWRITE_TEXT_ALIGNMENT, mut changed: *mut BOOL) -> HRESULT {
    if alignment as UINT32 > DWRITE_TEXT_ALIGNMENT_JUSTIFIED {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = ((*format).textalignment as ::core::ffi::c_uint
            != alignment as ::core::ffi::c_uint) as ::core::ffi::c_int as BOOL;
    }
    (*format).textalignment = alignment;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_paralignment(mut format: *mut dwrite_textformat_data, mut alignment: DWRITE_PARAGRAPH_ALIGNMENT, mut changed: *mut BOOL) -> HRESULT {
    if (alignment as UINT32) > DWRITE_PARAGRAPH_ALIGNMENT_CENTER {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = ((*format).paralign as ::core::ffi::c_uint != alignment as ::core::ffi::c_uint) as ::core::ffi::c_int as BOOL;
    }
    (*format).paralign = alignment;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_readingdirection(format: *mut dwrite_textformat_data, direction: DWRITE_READING_DIRECTION, changed: *mut BOOL) -> HRESULT {
    if direction as UINT32 > DWRITE_READING_DIRECTION_BOTTOM_TO_TOP {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = ((*format).readingdir as UINT32 != direction as UINT32) as BOOL;
    }
    (*format).readingdir = direction;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_wordwrapping(format: *mut dwrite_textformat_data, wrapping: DWRITE_WORD_WRAPPING, changed: *mut BOOL) -> HRESULT {
    if (wrapping as UINT32) > DWRITE_WORD_WRAPPING_CHARACTER as UINT32 {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = ((*format).wrapping as UINT32 != wrapping as UINT32) as BOOL;
    }
    (*format).wrapping = wrapping;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_flowdirection(format: *mut dwrite_textformat_data, direction: DWRITE_FLOW_DIRECTION, changed: *mut BOOL) -> HRESULT {
    if (direction as UINT32) > (DWRITE_FLOW_DIRECTION_RIGHT_TO_LEFT as UINT32) {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = (((*format).flow as UINT32) != (direction as UINT32)) as BOOL;
    }
    (*format).flow = direction;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_trimming(mut format: *mut dwrite_textformat_data, mut trimming: *const DWRITE_TRIMMING, mut trimming_sign: *mut IDWriteInlineObject, mut changed: *mut BOOL) -> HRESULT {
    if !changed.is_null() {
        *changed = FALSE as BOOL;
    }
    if (*trimming).granularity as UINT32 > DWRITE_TRIMMING_GRANULARITY_WORD as UINT32 {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = (memcmp(
            core::ptr::addr_of_mut!((*format).trimming) as *const ::core::ffi::c_void,
            trimming as *const ::core::ffi::c_void,
            core::mem::size_of::<DWRITE_TRIMMING>() as size_t,
        ) != 0) as ::core::ffi::c_int as BOOL;
        if (*format).trimmingsign != trimming_sign {
            *changed = TRUE as BOOL;
        }
    }
    (*format).trimming = *trimming;
    if !(*format).trimmingsign.is_null() {
        IDWriteInlineObject_Release((*format).trimmingsign);
    }
    (*format).trimmingsign = trimming_sign;
    if !(*format).trimmingsign.is_null() {
        IDWriteInlineObject_AddRef((*format).trimmingsign);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_linespacing(format: *mut dwrite_textformat_data, spacing: *const DWRITE_LINE_SPACING, changed: *mut BOOL) -> HRESULT {
    if (*spacing).height < 0.0f32
        || (*spacing).leadingBefore < 0.0f32
        || (*spacing).leadingBefore > 1.0f32
        || (*spacing).method as UINT32 > DWRITE_LINE_SPACING_METHOD_PROPORTIONAL
    {
        return E_INVALIDARG;
    }

    if !changed.is_null() {
        *changed = (memcmp(
            spacing as *const core::ffi::c_void,
            core::ptr::addr_of!((*format).spacing) as *const core::ffi::c_void,
            core::mem::size_of::<DWRITE_LINE_SPACING>() as size_t,
        ) != 0) as core::ffi::c_int as BOOL;
    }

    (*format).spacing = *spacing;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_font_axisvalues(format: *mut dwrite_textformat_data, axis_values: *const DWRITE_FONT_AXIS_VALUE, num_values: ::core::ffi::c_uint) -> HRESULT {
    free((*format).axis_values as *mut core::ffi::c_void);
    (*format).axis_values = core::ptr::null_mut();
    (*format).axis_values_count = 0;

    if num_values != 0 {
        (*format).axis_values = calloc(num_values as usize, core::mem::size_of::<DWRITE_FONT_AXIS_VALUE>()) as *mut DWRITE_FONT_AXIS_VALUE;
        if (*format).axis_values.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*format).axis_values as *mut core::ffi::c_void,
            axis_values as *const core::ffi::c_void,
            (num_values as usize).wrapping_mul(core::mem::size_of::<DWRITE_FONT_AXIS_VALUE>()),
        );
        (*format).axis_values_count = num_values;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_get_font_axisvalues(format: *mut dwrite_textformat_data, axis_values: *mut DWRITE_FONT_AXIS_VALUE, num_values: ::core::ffi::c_uint) -> HRESULT {
    if (*format).axis_values_count == 0 {
        if num_values != 0 {
            memset(axis_values as *mut ::core::ffi::c_void, 0, (num_values as usize).wrapping_mul(::core::mem::size_of::<DWRITE_FONT_AXIS_VALUE>()));
        }
        return S_OK;
    }

    if num_values < (*format).axis_values_count {
        return E_NOT_SUFFICIENT_BUFFER;
    }

    memcpy(axis_values as *mut ::core::ffi::c_void, (*format).axis_values as *const ::core::ffi::c_void, (min!(num_values, (*format).axis_values_count) as usize).wrapping_mul(::core::mem::size_of::<DWRITE_FONT_AXIS_VALUE>()));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_get_fontfallback(format: *const dwrite_textformat_data, fallback: *mut *mut IDWriteFontFallback) -> HRESULT {
    *fallback = (*format).fallback;
    if !(*fallback).is_null() {
        IDWriteFontFallback_AddRef(*fallback);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_fontfallback(format: *mut dwrite_textformat_data, fallback: *mut IDWriteFontFallback) -> HRESULT {
    if !(*format).fallback.is_null() {
        IDWriteFontFallback_Release((*format).fallback);
    }
    (*format).fallback = fallback;
    if !fallback.is_null() {
        IDWriteFontFallback_AddRef(fallback);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_optical_alignment(format: *mut dwrite_textformat_data, alignment: DWRITE_OPTICAL_ALIGNMENT) -> HRESULT {
    if (alignment as UINT32) > DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS {
        return E_INVALIDARG;
    }
    (*format).optical_alignment = alignment;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn format_set_vertical_orientation(mut format: *mut dwrite_textformat_data, mut orientation: DWRITE_VERTICAL_GLYPH_ORIENTATION, mut changed: *mut BOOL) -> HRESULT {
    if orientation as UINT32 > DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED as UINT32 {
        return E_INVALIDARG;
    }
    if !changed.is_null() {
        *changed = ((*format).vertical_orientation as UINT32 != orientation as UINT32) as BOOL;
    }
    (*format).vertical_orientation = orientation;
    return S_OK;
}
unsafe extern "system" fn dwritetextformat_QueryInterface(iface: *mut IDWriteTextFormat3, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextFormat3)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextFormat2)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextFormat1)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextFormat)) != 0  ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteTextFormat3_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}
unsafe extern "system" fn dwritetextformat_AddRef(mut iface: *mut IDWriteTextFormat3) -> ULONG {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        &raw mut (*format).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn dwritetextformat_Release(mut iface: *mut IDWriteTextFormat3) -> ULONG {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*format).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);
    if refcount == 0 {
        release_format_data(core::ptr::addr_of_mut!((*format).format));
        free(format as *mut ::core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn dwritetextformat_SetTextAlignment(iface: *mut IDWriteTextFormat3, alignment: DWRITE_TEXT_ALIGNMENT) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return format_set_textalignment(core::ptr::addr_of_mut!((*format).format), alignment, core::ptr::null_mut());
}

unsafe extern "system" fn dwritetextformat_SetParagraphAlignment(
    iface: *mut IDWriteTextFormat3,
    alignment: DWRITE_PARAGRAPH_ALIGNMENT,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    TRACE!("%p, %d.\n", iface, alignment as u32);

    return format_set_paralignment(
        core::ptr::addr_of_mut!((*format).format),
        alignment,
        core::ptr::null_mut::<BOOL>(),
    );
}

unsafe extern "system" fn dwritetextformat_SetWordWrapping(iface: *mut IDWriteTextFormat3, wrapping: DWRITE_WORD_WRAPPING) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return format_set_wordwrapping(core::ptr::addr_of_mut!((*format).format), wrapping, core::ptr::null_mut());
}
unsafe extern "system" fn dwritetextformat_SetReadingDirection(iface: *mut IDWriteTextFormat3, direction: DWRITE_READING_DIRECTION) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return format_set_readingdirection(core::ptr::addr_of_mut!((*format).format), direction, core::ptr::null_mut());
}

unsafe extern "system" fn dwritetextformat_SetFlowDirection(
    iface: *mut IDWriteTextFormat3,
    direction: DWRITE_FLOW_DIRECTION,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %d.\n", iface, direction as ::core::ffi::c_uint);
    return format_set_flowdirection(
        core::ptr::addr_of_mut!((*format).format),
        direction,
        core::ptr::null_mut::<BOOL>(),
    );
}

unsafe extern "system" fn dwritetextformat_SetIncrementalTabStop(iface: *mut IDWriteTextFormat3, tabstop: f32) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %f.\n", iface, tabstop as f64);
    if tabstop <= 0.0f32 {
        return E_INVALIDARG;
    }
    (*format).format.tabstop = tabstop;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat_SetTrimming(
    iface: *mut IDWriteTextFormat3,
    trimming: *const DWRITE_TRIMMING,
    trimming_sign: *mut IDWriteInlineObject,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %p, %p.\n", iface, trimming, trimming_sign);
    return format_set_trimming(
        core::ptr::addr_of_mut!((*format).format),
        trimming,
        trimming_sign,
        core::ptr::null_mut::<BOOL>(),
    );
}
unsafe extern "system" fn dwritetextformat_SetLineSpacing(
    mut iface: *mut IDWriteTextFormat3,
    mut method: DWRITE_LINE_SPACING_METHOD,
    mut height: ::core::ffi::c_float,
    mut baseline: ::core::ffi::c_float,
) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    let mut spacing: DWRITE_LINE_SPACING = DWRITE_LINE_SPACING {
        method: DWRITE_LINE_SPACING_METHOD_DEFAULT,
        height: 0.,
        baseline: 0.,
        leadingBefore: 0.,
        fontLineGapUsage: DWRITE_FONT_LINE_GAP_USAGE_DEFAULT,
    };
    WINE_TRACE!("%p, %d, %f, %f.\n", iface, method as ::core::ffi::c_uint, height as ::core::ffi::c_double, baseline as ::core::ffi::c_double);
    spacing = (*format).format.spacing;
    spacing.method = method;
    spacing.height = height as FLOAT;
    spacing.baseline = baseline as FLOAT;
    return format_set_linespacing(
        &raw mut (*format).format,
        &raw mut spacing,
        ::core::ptr::null_mut::<BOOL>(),
    );
}
unsafe extern "system" fn dwritetextformat_GetTextAlignment(iface: *mut IDWriteTextFormat3) -> DWRITE_TEXT_ALIGNMENT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.textalignment;
}

unsafe extern "system" fn dwritetextformat_GetParagraphAlignment(iface: *mut IDWriteTextFormat3) -> DWRITE_PARAGRAPH_ALIGNMENT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.paralign;
}
unsafe extern "system" fn dwritetextformat_GetWordWrapping(iface: *mut IDWriteTextFormat3) -> DWRITE_WORD_WRAPPING {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.wrapping;
}
unsafe extern "system" fn dwritetextformat_GetReadingDirection(iface: *mut IDWriteTextFormat3) -> DWRITE_READING_DIRECTION {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.readingdir;
}
unsafe extern "system" fn dwritetextformat_GetFlowDirection(iface: *mut IDWriteTextFormat3) -> DWRITE_FLOW_DIRECTION {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.flow;
}
unsafe extern "system" fn dwritetextformat_GetIncrementalTabStop(
    mut iface: *mut IDWriteTextFormat3,
) -> f32 {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*format).format.tabstop;
}

unsafe extern "system" fn dwritetextformat_GetTrimming(iface: *mut IDWriteTextFormat3, options: *mut DWRITE_TRIMMING, trimming_sign: *mut *mut IDWriteInlineObject) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    *options = (*format).format.trimming;
    *trimming_sign = (*format).format.trimmingsign;
    if !(*trimming_sign).is_null() {
        IDWriteInlineObject_AddRef(*trimming_sign);
    }

    return S_OK;
}

unsafe extern "system" fn dwritetextformat_GetLineSpacing(
    iface: *mut IDWriteTextFormat3,
    method: *mut DWRITE_LINE_SPACING_METHOD,
    spacing: *mut f32,
    baseline: *mut f32,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    *method = (*format).format.spacing.method;
    *spacing = (*format).format.spacing.height;
    *baseline = (*format).format.spacing.baseline;
    return S_OK;
}
unsafe extern "system" fn dwritetextformat_GetFontCollection(
    iface: *mut IDWriteTextFormat3,
    collection: *mut *mut IDWriteFontCollection,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    WINE_TRACE!("%p, %p.\n", iface, collection);

    *collection = (*format).format.collection;
    IDWriteFontCollection_AddRef(*collection);

    return S_OK;
}
unsafe extern "system" fn dwritetextformat_GetFontFamilyNameLength(
    mut iface: *mut IDWriteTextFormat3,
) -> UINT32 {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*format).format.family_len as UINT32;
}
unsafe extern "system" fn dwritetextformat_GetFontFamilyName(
    mut iface: *mut IDWriteTextFormat3,
    mut name: *mut WCHAR,
    mut size: UINT32,
) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %p, %u.\n", iface, name, size);
    if size <= (*format).format.family_len {
        return E_NOT_SUFFICIENT_BUFFER;
    }
    wcscpy(name as *mut wchar_t, (*format).format.family_name);
    return S_OK;
}
unsafe extern "system" fn dwritetextformat_GetFontWeight(iface: *mut IDWriteTextFormat3) -> DWRITE_FONT_WEIGHT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.weight;
}
unsafe extern "system" fn dwritetextformat_GetFontStyle(iface: *mut IDWriteTextFormat3) -> DWRITE_FONT_STYLE {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.style;
}
unsafe extern "system" fn dwritetextformat_GetFontStretch(iface: *mut IDWriteTextFormat3) -> DWRITE_FONT_STRETCH {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.stretch;
}

unsafe extern "system" fn dwritetextformat_GetFontSize(iface: *mut IDWriteTextFormat3) -> f32 {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.fontsize;
}
unsafe extern "system" fn dwritetextformat_GetLocaleNameLength(iface: *mut IDWriteTextFormat3) -> UINT32 {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.locale_len;
}

unsafe extern "system" fn dwritetextformat_GetLocaleName(
    iface: *mut IDWriteTextFormat3,
    name: *mut WCHAR,
    size: UINT32,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %p %u.\n", iface, name, size);
    if size <= (*format).format.locale_len {
        return E_NOT_SUFFICIENT_BUFFER;
    }
    wcscpy(name, (*format).format.locale);
    return S_OK;
}

unsafe extern "system" fn dwritetextformat1_SetVerticalGlyphOrientation(
    iface: *mut IDWriteTextFormat3,
    orientation: DWRITE_VERTICAL_GLYPH_ORIENTATION,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %d.\n", iface, orientation as u32);
    return format_set_vertical_orientation(
        core::ptr::addr_of_mut!((*format).format),
        orientation,
        core::ptr::null_mut::<BOOL>(),
    );
}
unsafe extern "system" fn dwritetextformat1_GetVerticalGlyphOrientation(
    mut iface: *mut IDWriteTextFormat3,
) -> DWRITE_VERTICAL_GLYPH_ORIENTATION {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*format).format.vertical_orientation;
}

unsafe extern "system" fn dwritetextformat1_SetLastLineWrapping(iface: *mut IDWriteTextFormat3, lastline_wrapping_enabled: BOOL) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    (*format).format.last_line_wrapping = (lastline_wrapping_enabled != 0) as BOOL;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat1_GetLastLineWrapping(iface: *mut IDWriteTextFormat3) -> BOOL {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.last_line_wrapping;
}

unsafe extern "system" fn dwritetextformat1_SetOpticalAlignment(
    iface: *mut IDWriteTextFormat3,
    alignment: DWRITE_OPTICAL_ALIGNMENT,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %d.\n", iface, alignment as u32);

    return format_set_optical_alignment(core::ptr::addr_of_mut!((*format).format), alignment);
}

unsafe extern "system" fn dwritetextformat1_GetOpticalAlignment(iface: *mut IDWriteTextFormat3) -> DWRITE_OPTICAL_ALIGNMENT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.optical_alignment;
}

unsafe extern "system" fn dwritetextformat1_SetFontFallback(iface: *mut IDWriteTextFormat3, fallback: *mut IDWriteFontFallback) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    TRACE!("%p, %p.\n", iface, fallback);
    return format_set_fontfallback(core::ptr::addr_of_mut!((*format).format), fallback);
}
unsafe extern "system" fn dwritetextformat1_GetFontFallback(
    iface: *mut IDWriteTextFormat3,
    fallback: *mut *mut IDWriteFontFallback,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    TRACE!("%p, %p.\n", iface, fallback);

    return format_get_fontfallback(core::ptr::addr_of_mut!((*format).format), fallback);
}
unsafe extern "system" fn dwritetextformat2_SetLineSpacing(iface: *mut IDWriteTextFormat3, spacing: *const DWRITE_LINE_SPACING) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return format_set_linespacing(core::ptr::addr_of_mut!((*format).format), spacing, core::ptr::null_mut());
}

unsafe extern "system" fn dwritetextformat2_GetLineSpacing(iface: *mut IDWriteTextFormat3, spacing: *mut DWRITE_LINE_SPACING) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    *spacing = (*format).format.spacing;
    return S_OK;
}

unsafe extern "system" fn dwritetextformat3_SetFontAxisValues(
    iface: *mut IDWriteTextFormat3,
    axis_values: *const DWRITE_FONT_AXIS_VALUE,
    num_values: UINT32,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return format_set_font_axisvalues(
        core::ptr::addr_of_mut!((*format).format),
        axis_values,
        num_values,
    );
}
unsafe extern "system" fn dwritetextformat3_GetFontAxisValueCount(iface: *mut IDWriteTextFormat3) -> UINT32 {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    TRACE!("%p.\n", iface);

    return (*format).format.axis_values_count as UINT32;
}

unsafe extern "system" fn dwritetextformat3_GetFontAxisValues(
    iface: *mut IDWriteTextFormat3,
    axis_values: *mut DWRITE_FONT_AXIS_VALUE,
    num_values: UINT32,
) -> HRESULT {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);
    WINE_TRACE!("%p, %p, %u.\n", iface, axis_values, num_values);
    return format_get_font_axisvalues(
        &raw mut (*format).format,
        axis_values,
        num_values as ::core::ffi::c_uint,
    );
}
unsafe extern "system" fn dwritetextformat3_GetAutomaticFontAxes(iface: *mut IDWriteTextFormat3) -> DWRITE_AUTOMATIC_FONT_AXES {
    let format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    return (*format).format.automatic_axes;
}

unsafe extern "system" fn dwritetextformat3_SetAutomaticFontAxes(iface: *mut IDWriteTextFormat3, axes: DWRITE_AUTOMATIC_FONT_AXES) -> HRESULT {
    let mut format: *mut dwrite_textformat = impl_from_IDWriteTextFormat3(iface);

    (*format).format.automatic_axes = axes;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDWriteTextFormat(iface: *mut IDWriteTextFormat) -> *mut dwrite_textformat {
    return if (*iface).lpVtbl == core::ptr::addr_of!(dwritetextformatvtbl) as *mut IDWriteTextFormatVtbl as *const IDWriteTextFormatVtbl {
        ((iface as usize).wrapping_sub(core::mem::offset_of!(dwrite_textformat, IDWriteTextFormat3_iface))) as *mut dwrite_textformat
    } else {
        core::ptr::null_mut::<dwrite_textformat>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn create_text_format(family_name: *const WCHAR, collection: *mut IDWriteFontCollection, weight: DWRITE_FONT_WEIGHT, style: DWRITE_FONT_STYLE, stretch: DWRITE_FONT_STRETCH, size: ::core::ffi::c_float, locale: *const WCHAR, riid: *const IID, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut dwrite_textformat = core::ptr::null_mut::<dwrite_textformat>();
    let mut hr: HRESULT = 0;

    *out = core::ptr::null_mut();

    if size <= 0.0f32 {
        return E_INVALIDARG as HRESULT;
    }

    if (weight as UINT32) > DWRITE_FONT_WEIGHT_ULTRA_BLACK as UINT32
        || (stretch as UINT32) == DWRITE_FONT_STRETCH_UNDEFINED as UINT32
        || (stretch as UINT32) > DWRITE_FONT_STRETCH_ULTRA_EXPANDED as UINT32
        || (style as UINT32) > DWRITE_FONT_STYLE_ITALIC as UINT32
    {
        return E_INVALIDARG as HRESULT;
    }

    object = calloc(
        1 as size_t,
        core::mem::size_of::<dwrite_textformat>() as size_t,
    ) as *mut dwrite_textformat;
    if object.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    (*object).IDWriteTextFormat3_iface.lpVtbl = &raw const dwritetextformatvtbl;
    (*object).refcount = 1 as LONG;
    (*object).format.family_name = wcsdup(family_name as *const wchar_t) as *mut WCHAR;
    (*object).format.family_len = wcslen(family_name as *const wchar_t) as core::ffi::c_uint;
    (*object).format.locale = wcsdup(locale as *const wchar_t) as *mut WCHAR;
    (*object).format.locale_len = wcslen(locale as *const wchar_t) as core::ffi::c_uint;
    /* Force locale name to lower case, layout will inherit this modified value. */
    wcslwr((*object).format.locale as *mut wchar_t);
    (*object).format.weight = weight;
    (*object).format.style = style;
    (*object).format.fontsize = size;
    (*object).format.tabstop = 4.0f32 * size;
    (*object).format.stretch = stretch;
    (*object).format.last_line_wrapping = TRUE as BOOL;
    (*object).format.collection = collection;
    IDWriteFontCollection_AddRef((*object).format.collection);

    hr = IDWriteTextFormat3_QueryInterface(&raw mut (*object).IDWriteTextFormat3_iface, riid, out);
    IDWriteTextFormat3_Release(&raw mut (*object).IDWriteTextFormat3_iface);

    return hr;
}

unsafe extern "system" fn dwritetrimmingsign_QueryInterface(iface: *mut IDWriteInlineObject, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IDWriteInlineObject) != 0 {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteInlineObject_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritetrimmingsign_AddRef(iface: *mut IDWriteInlineObject) -> ULONG {
    let sign: *mut dwrite_trimmingsign = impl_from_IDWriteInlineObject(iface);
    let refcount: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*sign).refcount))) as ULONG;

    return refcount;
}

unsafe extern "system" fn dwritetrimmingsign_Release(iface: *mut IDWriteInlineObject) -> ULONG {
    let sign: *mut dwrite_trimmingsign = impl_from_IDWriteInlineObject(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*sign).refcount) as *mut LONG) as ULONG;

    if refcount == 0 {
        IDWriteTextLayout_Release((*sign).layout);
        free(sign as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dwritetrimmingsign_Draw(
    iface: *mut IDWriteInlineObject,
    context: *mut ::core::ffi::c_void,
    renderer: *mut IDWriteTextRenderer,
    originX: FLOAT,
    originY: FLOAT,
    is_sideways: BOOL,
    is_rtl: BOOL,
    effect: *mut IUnknown,
) -> HRESULT {
    let sign: *mut dwrite_trimmingsign = impl_from_IDWriteInlineObject(iface);
    let mut line: DWRITE_LINE_METRICS = DWRITE_LINE_METRICS {
        length: 0,
        trailingWhitespaceLength: 0,
        newlineLength: 0,
        height: 0.,
        baseline: 0.,
        isTrimmed: 0,
    };
    let mut line_count: UINT32 = 0;
    WINE_TRACE!("%p, %p, %p, %.2f, %.2f, %d, %d, %p.\n", iface, context, renderer, originX as ::core::ffi::c_double, originY as ::core::ffi::c_double, is_sideways, is_rtl, effect);
    IDWriteTextLayout_GetLineMetrics(
        (*sign).layout,
        core::ptr::addr_of_mut!(line),
        1 as UINT32,
        core::ptr::addr_of_mut!(line_count),
    );
    return IDWriteTextLayout_Draw(
        (*sign).layout,
        context,
        renderer,
        originX,
        originY - line.baseline,
    );
}

unsafe extern "system" fn dwritetrimmingsign_GetMetrics(iface: *mut IDWriteInlineObject, ret: *mut DWRITE_INLINE_OBJECT_METRICS) -> HRESULT {
    let sign: *mut dwrite_trimmingsign = impl_from_IDWriteInlineObject(iface);
    let mut metrics: DWRITE_TEXT_METRICS = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    hr = IDWriteTextLayout_GetMetrics((*sign).layout, core::ptr::addr_of_mut!(metrics));
    if hr < 0 {
        memset(ret as *mut core::ffi::c_void, 0, core::mem::size_of::<DWRITE_INLINE_OBJECT_METRICS>());
        return hr;
    }

    (*ret).width = metrics.width;
    (*ret).height = 0.0f32;
    (*ret).baseline = 0.0f32;
    (*ret).supportsSideways = (FALSE as i32);
    return S_OK;
}
unsafe extern "system" fn dwritetrimmingsign_GetOverhangMetrics(
    mut iface: *mut IDWriteInlineObject,
    mut overhangs: *mut DWRITE_OVERHANG_METRICS,
) -> HRESULT {
    let mut sign: *mut dwrite_trimmingsign = impl_from_IDWriteInlineObject(iface);
    return IDWriteTextLayout_GetOverhangMetrics((*sign).layout, overhangs);
}

unsafe extern "system" fn dwritetrimmingsign_GetBreakConditions(iface: *mut IDWriteInlineObject, before: *mut DWRITE_BREAK_CONDITION, after: *mut DWRITE_BREAK_CONDITION) -> HRESULT {
    // C: `*before = *after = DWRITE_BREAK_CONDITION_NEUTRAL;`
    *after = DWRITE_BREAK_CONDITION_NEUTRAL;
    *before = *after;
    return S_OK;
}

unsafe extern "C" fn is_reading_direction_horz(direction: DWRITE_READING_DIRECTION) -> BOOL {
    return ((direction == DWRITE_READING_DIRECTION_LEFT_TO_RIGHT) || (direction == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT)) as BOOL;
}

unsafe extern "C" fn is_reading_direction_vert(direction: DWRITE_READING_DIRECTION) -> BOOL {
    return if (direction == DWRITE_READING_DIRECTION_TOP_TO_BOTTOM) || (direction == DWRITE_READING_DIRECTION_BOTTOM_TO_TOP) { 1 } else { 0 };
}

unsafe extern "C" fn is_flow_direction_horz(direction: DWRITE_FLOW_DIRECTION) -> BOOL {
    if (direction == DWRITE_FLOW_DIRECTION_LEFT_TO_RIGHT) || (direction == DWRITE_FLOW_DIRECTION_RIGHT_TO_LEFT) {
        return 1;
    }
    return 0;
}

unsafe extern "C" fn is_flow_direction_vert(direction: DWRITE_FLOW_DIRECTION) -> BOOL {
    return (direction == DWRITE_FLOW_DIRECTION_TOP_TO_BOTTOM || direction == DWRITE_FLOW_DIRECTION_BOTTOM_TO_TOP) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn create_trimmingsign(factory: *mut IDWriteFactory7, format: *mut IDWriteTextFormat, sign: *mut *mut IDWriteInlineObject) -> HRESULT {
    let mut object: *mut dwrite_trimmingsign = core::ptr::null_mut::<dwrite_trimmingsign>();
    let mut reading: DWRITE_READING_DIRECTION = DWRITE_READING_DIRECTION_LEFT_TO_RIGHT;
    let mut flow: DWRITE_FLOW_DIRECTION = DWRITE_FLOW_DIRECTION_TOP_TO_BOTTOM;
    let mut hr: HRESULT = 0;

    *sign = core::ptr::null_mut::<IDWriteInlineObject>();

    if format.is_null() {
        return E_INVALIDARG;
    }

    reading = IDWriteTextFormat_GetReadingDirection(format);
    flow = IDWriteTextFormat_GetFlowDirection(format);

    if (is_reading_direction_horz(reading) != 0 && is_flow_direction_horz(flow) != 0)
        || (is_reading_direction_vert(reading) != 0 && is_flow_direction_vert(flow) != 0)
    {
        return DWRITE_E_FLOWDIRECTIONCONFLICTS;
    }

    object = calloc(
        1 as usize,
        core::mem::size_of::<dwrite_trimmingsign>() as usize,
    ) as *mut dwrite_trimmingsign;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDWriteInlineObject_iface.lpVtbl = core::ptr::addr_of!(dwritetrimmingsignvtbl);
    (*object).refcount = 1;

    hr = IDWriteFactory7_CreateTextLayout(
        factory,
        RUSTCONV_WSTR_795BE3664A9A.as_ptr(),
        1,
        format,
        0.0f32,
        0.0f32,
        core::ptr::addr_of_mut!((*object).layout),
    );
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    IDWriteTextLayout_SetWordWrapping((*object).layout, DWRITE_WORD_WRAPPING_NO_WRAP);
    IDWriteTextLayout_SetParagraphAlignment((*object).layout, DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
    IDWriteTextLayout_SetTextAlignment((*object).layout, DWRITE_TEXT_ALIGNMENT_LEADING);

    *sign = core::ptr::addr_of_mut!((*object).IDWriteInlineObject_iface);

    return S_OK;
}

// COM vtable tables — generated from format.c by vtbl_gen.py
/// format.c:661 `static const IDWriteTextFormat3Vtbl dwritetextformatvtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetextformatvtbl: IDWriteTextFormat3Vtbl = IDWriteTextFormat3Vtbl {
    QueryInterface: Some(dwritetextformat_QueryInterface),
    AddRef: Some(dwritetextformat_AddRef),
    Release: Some(dwritetextformat_Release),
    SetTextAlignment: Some(dwritetextformat_SetTextAlignment),
    SetParagraphAlignment: Some(dwritetextformat_SetParagraphAlignment),
    SetWordWrapping: Some(dwritetextformat_SetWordWrapping),
    SetReadingDirection: Some(dwritetextformat_SetReadingDirection),
    SetFlowDirection: Some(dwritetextformat_SetFlowDirection),
    SetIncrementalTabStop: Some(dwritetextformat_SetIncrementalTabStop),
    SetTrimming: Some(dwritetextformat_SetTrimming),
    SetLineSpacing: Some(dwritetextformat_SetLineSpacing),
    GetTextAlignment: Some(dwritetextformat_GetTextAlignment),
    GetParagraphAlignment: Some(dwritetextformat_GetParagraphAlignment),
    GetWordWrapping: Some(dwritetextformat_GetWordWrapping),
    GetReadingDirection: Some(dwritetextformat_GetReadingDirection),
    GetFlowDirection: Some(dwritetextformat_GetFlowDirection),
    GetIncrementalTabStop: Some(dwritetextformat_GetIncrementalTabStop),
    GetTrimming: Some(dwritetextformat_GetTrimming),
    GetLineSpacing: Some(dwritetextformat_GetLineSpacing),
    GetFontCollection: Some(dwritetextformat_GetFontCollection),
    GetFontFamilyNameLength: Some(dwritetextformat_GetFontFamilyNameLength),
    GetFontFamilyName: Some(dwritetextformat_GetFontFamilyName),
    GetFontWeight: Some(dwritetextformat_GetFontWeight),
    GetFontStyle: Some(dwritetextformat_GetFontStyle),
    GetFontStretch: Some(dwritetextformat_GetFontStretch),
    GetFontSize: Some(dwritetextformat_GetFontSize),
    GetLocaleNameLength: Some(dwritetextformat_GetLocaleNameLength),
    GetLocaleName: Some(dwritetextformat_GetLocaleName),
    SetVerticalGlyphOrientation: Some(dwritetextformat1_SetVerticalGlyphOrientation),
    GetVerticalGlyphOrientation: Some(dwritetextformat1_GetVerticalGlyphOrientation),
    SetLastLineWrapping: Some(dwritetextformat1_SetLastLineWrapping),
    GetLastLineWrapping: Some(dwritetextformat1_GetLastLineWrapping),
    SetOpticalAlignment: Some(dwritetextformat1_SetOpticalAlignment),
    GetOpticalAlignment: Some(dwritetextformat1_GetOpticalAlignment),
    SetFontFallback: Some(dwritetextformat1_SetFontFallback),
    GetFontFallback: Some(dwritetextformat1_GetFontFallback),
    IDWriteTextFormat2_SetLineSpacing: Some(dwritetextformat2_SetLineSpacing),
    IDWriteTextFormat2_GetLineSpacing: Some(dwritetextformat2_GetLineSpacing),
    SetFontAxisValues: Some(dwritetextformat3_SetFontAxisValues),
    GetFontAxisValueCount: Some(dwritetextformat3_GetFontAxisValueCount),
    GetFontAxisValues: Some(dwritetextformat3_GetFontAxisValues),
    GetAutomaticFontAxes: Some(dwritetextformat3_GetAutomaticFontAxes),
    SetAutomaticFontAxes: Some(dwritetextformat3_SetAutomaticFontAxes),
};

/// format.c:856 `static const IDWriteInlineObjectVtbl dwritetrimmingsignvtbl`  (slot order: rust:types_amd64.rs)
pub static dwritetrimmingsignvtbl: IDWriteInlineObjectVtbl = IDWriteInlineObjectVtbl {
    QueryInterface: Some(dwritetrimmingsign_QueryInterface),
    AddRef: Some(dwritetrimmingsign_AddRef),
    Release: Some(dwritetrimmingsign_Release),
    Draw: Some(dwritetrimmingsign_Draw),
    GetMetrics: Some(dwritetrimmingsign_GetMetrics),
    GetOverhangMetrics: Some(dwritetrimmingsign_GetOverhangMetrics),
    GetBreakConditions: Some(dwritetrimmingsign_GetBreakConditions),
};
