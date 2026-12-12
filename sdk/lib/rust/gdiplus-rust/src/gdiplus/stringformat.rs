use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut default_drawstring_format: GpStringFormat = GpStringFormat {
    attr: 0 as INT,
    lang: LANG_NEUTRAL as LANGID,
    digitlang: LANG_NEUTRAL as LANGID,
    align: StringAlignmentNear,
    trimming: StringTrimmingCharacter,
    hkprefix: HotkeyPrefixNone,
    line_align: StringAlignmentNear,
    digitsub: StringDigitSubstituteUser,
    tabcount: 0 as INT,
    firsttab: 0.0f32,
    tabs: ::core::ptr::null::<REAL>() as *mut REAL,
    character_ranges: ::core::ptr::null::<CharacterRange>() as *mut CharacterRange,
    range_count: 0 as INT,
    generic_typographic: FALSE,
};

static mut generic_default_format: GpStringFormat = GpStringFormat {
    attr: 0,
    lang: 0,
    digitlang: 0,
    align: StringAlignmentNear,
    trimming: StringTrimmingNone,
    hkprefix: HotkeyPrefixNone,
    line_align: StringAlignmentNear,
    digitsub: StringDigitSubstituteUser,
    tabcount: 0,
    firsttab: 0.,
    tabs: ::core::ptr::null::<REAL>() as *mut REAL,
    character_ranges: ::core::ptr::null::<CharacterRange>() as *mut CharacterRange,
    range_count: 0,
    generic_typographic: 0,
};

static mut generic_typographic_format: GpStringFormat = GpStringFormat {
    attr: 0,
    lang: 0,
    digitlang: 0,
    align: StringAlignmentNear,
    trimming: StringTrimmingNone,
    hkprefix: HotkeyPrefixNone,
    line_align: StringAlignmentNear,
    digitsub: StringDigitSubstituteUser,
    tabcount: 0,
    firsttab: 0.,
    tabs: ::core::ptr::null::<REAL>() as *mut REAL,
    character_ranges: ::core::ptr::null::<CharacterRange>() as *mut CharacterRange,
    range_count: 0,
    generic_typographic: 0,
};

// WINE_DEFAULT_DEBUG_CHANNEL(gdiplus): debug channel for this file.
// The macro expands to a per-file debug channel object and a pointer to it.
#[no_mangle]
pub unsafe extern "C" fn init_generic_string_formats() {
    memcpy(
        core::ptr::addr_of_mut!(generic_default_format) as *mut core::ffi::c_void,
        core::ptr::addr_of!(default_drawstring_format) as *const core::ffi::c_void,
        core::mem::size_of::<GpStringFormat>() as usize,
    );

    memcpy(
        core::ptr::addr_of_mut!(generic_typographic_format) as *mut core::ffi::c_void,
        core::ptr::addr_of!(default_drawstring_format) as *const core::ffi::c_void,
        core::mem::size_of::<GpStringFormat>() as usize,
    );
    generic_typographic_format.attr = (StringFormatFlagsNoFitBlackBox as core::ffi::c_int
        | StringFormatFlagsLineLimit as core::ffi::c_int
        | StringFormatFlagsNoClip as core::ffi::c_int) as INT;
    generic_typographic_format.trimming = StringTrimmingNone;
    generic_typographic_format.generic_typographic = TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn free_generic_string_formats() {
    free(generic_default_format.character_ranges as *mut core::ffi::c_void);
    free(generic_default_format.tabs as *mut core::ffi::c_void);

    free(generic_typographic_format.character_ranges as *mut core::ffi::c_void);
    free(generic_typographic_format.tabs as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateStringFormat(
    mut attr: INT,
    mut lang: LANGID,
    mut format: *mut *mut GpStringFormat,
) -> GpStatus {
    WINE_TRACE!("(%i, %x, %p)\n", attr, lang as ::core::ffi::c_int, format);
    if format.is_null() {
        return InvalidParameter;
    }
    *format = calloc(
        1 as usize,
        core::mem::size_of::<GpStringFormat>() as usize,
    ) as *mut GpStringFormat;
    if (*format).is_null() {
        return OutOfMemory;
    }
    (**format).attr = attr;
    (**format).lang = lang;
    (**format).digitlang = LANG_NEUTRAL as LANGID;
    (**format).trimming = StringTrimmingCharacter;
    (**format).digitsub = StringDigitSubstituteUser;
    (**format).character_ranges = ::core::ptr::null_mut::<CharacterRange>();
    (**format).range_count = 0 as INT;
    (**format).generic_typographic = FALSE as BOOL;
    (**format).tabcount = 0 as INT;
    (**format).firsttab = 0.0f32;
    (**format).tabs = ::core::ptr::null_mut::<REAL>();
    WINE_TRACE!("<-- %p\n", *format);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteStringFormat(format: *mut GpStringFormat) -> GpStatus {
    if format.is_null() {
        return InvalidParameter;
    }
    if format == core::ptr::addr_of_mut!(generic_default_format) || format == core::ptr::addr_of_mut!(generic_typographic_format) {
        return Ok_0;
    }
    free((*format).character_ranges as *mut core::ffi::c_void);
    free((*format).tabs as *mut core::ffi::c_void);
    free(format as *mut core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipStringFormatGetGenericDefault(format: *mut *mut GpStringFormat) -> GpStatus {
    if format.is_null() {
        return InvalidParameter;
    }

    *format = core::ptr::addr_of_mut!(generic_default_format);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatAlign(
    format: *mut GpStringFormat,
    align: *mut StringAlignment,
) -> GpStatus {
    if format.is_null() || align.is_null() {
        return InvalidParameter;
    }

    *align = (*format).align;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatDigitSubstitution(
    format: *const GpStringFormat,
    language: *mut LANGID,
    substitute: *mut StringDigitSubstitute,
) -> GpStatus {
    if format.is_null() {
        return InvalidParameter;
    }

    if !language.is_null() {
        *language = (*format).digitlang;
    }
    if !substitute.is_null() {
        *substitute = (*format).digitsub;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatFlags(
    format: *const GpStringFormat,
    flags: *mut INT,
) -> GpStatus {
    if !(!format.is_null() && !flags.is_null()) {
        return InvalidParameter;
    }

    *flags = (*format).attr;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatHotkeyPrefix(format: *const GpStringFormat, hkpx: *mut INT) -> GpStatus {
    if format.is_null() || hkpx.is_null() {
        return InvalidParameter;
    }

    *hkpx = (*format).hkprefix as INT;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatLineAlign(
    format: *mut GpStringFormat,
    align: *mut StringAlignment,
) -> GpStatus {
    if format.is_null() || align.is_null() {
        return InvalidParameter;
    }

    *align = (*format).line_align;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatMeasurableCharacterRangeCount(
    format: *const GpStringFormat,
    count: *mut INT,
) -> GpStatus {
    if !(!format.is_null() && !count.is_null()) {
        return InvalidParameter;
    }

    // TRACE("%p %p\n", format, count); -- trace logging omitted (not in C source; no debug channel available)

    *count = (*format).range_count;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatTabStopCount(format: *const GpStringFormat, count: *mut INT) -> GpStatus {
    if format.is_null() || count.is_null() {
        return InvalidParameter;
    }

    *count = (*format).tabcount;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatTabStops(format: *const GpStringFormat, count: INT, firsttab: *mut REAL, tabs: *mut REAL) -> GpStatus {
    if format.is_null() || firsttab.is_null() || tabs.is_null() {
        return InvalidParameter;
    }

    /* native simply crashes on count < 0 */
    if count != 0 {
        memcpy(tabs as *mut core::ffi::c_void, (*format).tabs as *const core::ffi::c_void, (core::mem::size_of::<REAL>() as usize).wrapping_mul(count as usize));
    }

    *firsttab = (*format).firsttab;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetStringFormatTrimming(
    format: *mut GpStringFormat,
    trimming: *mut StringTrimming,
) -> GpStatus {
    if format.is_null() || trimming.is_null() {
        return InvalidParameter;
    }

    *trimming = (*format).trimming;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatAlign(
    format: *mut GpStringFormat,
    align: StringAlignment,
) -> GpStatus {
    TRACE!("(%p, %i)\n", format, align as u32);

    if format.is_null() {
        return InvalidParameter;
    }

    (*format).align = align;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatDigitSubstitution(
    mut format: *mut GpStringFormat,
    mut language: LANGID,
    mut substitute: StringDigitSubstitute,
) -> GpStatus {
    TRACE!(
        "(%p, %x, %i)\n",
        format,
        language as i32,
        substitute as u32
    );

    if format.is_null() {
        return InvalidParameter;
    }

    (*format).digitlang = language;
    (*format).digitsub = substitute;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatHotkeyPrefix(format: *mut GpStringFormat, hkpx: INT) -> GpStatus {
    WINE_TRACE!("(%p, %i)\n", format, hkpx);

    if format.is_null() || hkpx < 0 || hkpx > 2 {
        return InvalidParameter;
    }

    (*format).hkprefix = hkpx as HotkeyPrefix;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatLineAlign(
    format: *mut GpStringFormat,
    align: StringAlignment,
) -> GpStatus {
    if (*__wine_dbch___default).flags as i32
        & (1i32 << __WINE_DBCL_TRACE as i32)
        != 0
    {
        TRACE!("(%p, %i)\n", format, align as u32);
    }

    if format.is_null() {
        return InvalidParameter;
    }

    (*format).line_align = align;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatMeasurableCharacterRanges(
    format: *mut GpStringFormat,
    rangeCount: INT,
    ranges: *const CharacterRange,
) -> GpStatus {
    let mut new_ranges: *mut CharacterRange = core::ptr::null_mut();

    if !(!format.is_null() && !ranges.is_null()) {
        return InvalidParameter;
    }

    new_ranges = malloc(
        (rangeCount as usize).wrapping_mul(core::mem::size_of::<CharacterRange>()),
    ) as *mut CharacterRange;
    if new_ranges.is_null() {
        return OutOfMemory;
    }

    free((*format).character_ranges as *mut core::ffi::c_void);
    (*format).character_ranges = new_ranges;
    memcpy(
        (*format).character_ranges as *mut core::ffi::c_void,
        ranges as *const core::ffi::c_void,
        core::mem::size_of::<CharacterRange>().wrapping_mul(rangeCount as usize),
    );
    (*format).range_count = rangeCount;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatTabStops(
    mut format: *mut GpStringFormat,
    mut firsttab: REAL,
    mut count: INT,
    mut tabs: *const REAL,
) -> GpStatus {
    WINE_TRACE!("(%p, %0.2f, %i, %p)\n", format, firsttab as ::core::ffi::c_double, count, tabs);

    if format.is_null() || tabs.is_null() {
        return InvalidParameter;
    }

    if count > 0 {
        if (firsttab as ::core::ffi::c_double) < 0.0f64 {
            return NotImplemented;
        }
        if (*format).tabcount < count {
            let mut ptr: *mut REAL = ::core::ptr::null_mut::<REAL>();
            ptr = realloc(
                (*format).tabs as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<REAL>()).wrapping_mul(count as usize),
            ) as *mut REAL;
            if ptr.is_null() {
                return OutOfMemory;
            }
            (*format).tabs = ptr;
        }
        (*format).firsttab = firsttab;
        (*format).tabcount = count;
        memcpy(
            (*format).tabs as *mut ::core::ffi::c_void,
            tabs as *const ::core::ffi::c_void,
            (::core::mem::size_of::<REAL>()).wrapping_mul(count as usize),
        );
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatTrimming(
    mut format: *mut GpStringFormat,
    mut trimming: StringTrimming,
) -> GpStatus {
    TRACE!("(%p, %i)\n", format, trimming as u32);

    if format.is_null() {
        return InvalidParameter;
    }

    (*format).trimming = trimming;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetStringFormatFlags(
    format: *mut GpStringFormat,
    flags: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %x)\n", format, flags);
    if format.is_null() {
        return InvalidParameter;
    }
    (*format).attr = flags;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneStringFormat(
    format: *const GpStringFormat,
    newFormat: *mut *mut GpStringFormat,
) -> GpStatus {
    if format.is_null() || newFormat.is_null() {
        return InvalidParameter;
    }

    *newFormat = malloc(core::mem::size_of::<GpStringFormat>() as size_t) as *mut GpStringFormat;
    if (*newFormat).is_null() {
        return OutOfMemory;
    }

    **newFormat = *format;

    if (*format).tabcount > 0 {
        (**newFormat).tabs = malloc(
            (core::mem::size_of::<REAL>() as size_t).wrapping_mul((*format).tabcount as size_t),
        ) as *mut REAL;
        if (**newFormat).tabs.is_null() {
            free(*newFormat as *mut ::core::ffi::c_void);
            return OutOfMemory;
        }
        memcpy(
            (**newFormat).tabs as *mut ::core::ffi::c_void,
            (*format).tabs as *const ::core::ffi::c_void,
            (core::mem::size_of::<REAL>() as size_t).wrapping_mul((*format).tabcount as size_t),
        );
    } else {
        (**newFormat).tabs = core::ptr::null_mut::<REAL>();
    }

    if (*format).range_count > 0 {
        (**newFormat).character_ranges = malloc(
            (core::mem::size_of::<CharacterRange>() as size_t)
                .wrapping_mul((*format).range_count as size_t),
        ) as *mut CharacterRange;
        if (**newFormat).character_ranges.is_null() {
            free((**newFormat).tabs as *mut ::core::ffi::c_void);
            free(*newFormat as *mut ::core::ffi::c_void);
            return OutOfMemory;
        }
        memcpy(
            (**newFormat).character_ranges as *mut ::core::ffi::c_void,
            (*format).character_ranges as *const ::core::ffi::c_void,
            (core::mem::size_of::<CharacterRange>() as size_t)
                .wrapping_mul((*format).range_count as size_t),
        );
    } else {
        (**newFormat).character_ranges = core::ptr::null_mut::<CharacterRange>();
    }

    WINE_TRACE!("%p %p\n", format, newFormat);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipStringFormatGetGenericTypographic(
    mut format: *mut *mut GpStringFormat,
) -> GpStatus {
    if format.is_null() {
        return InvalidParameter;
    }

    *format = core::ptr::addr_of_mut!(generic_typographic_format);

    WINE_TRACE!("%p => %p\n", format, *format);

    return Ok_0;
}
