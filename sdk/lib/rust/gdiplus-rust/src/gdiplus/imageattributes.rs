use crate::gdiplus::graphics::apply_image_attributes;
use crate::prelude::*;
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn GdipCloneImageAttributes(
    imageattr: *const GpImageAttributes,
    cloneImageattr: *mut *mut GpImageAttributes,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut remap_tables: [color_remap_table; 5] = core::mem::zeroed();
    let _ = 0;
    let mut i: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p, %p)\n", imageattr, cloneImageattr);
    if imageattr.is_null() || cloneImageattr.is_null() {
        return InvalidParameter;
    }
    i = 0;
    while i < ColorAdjustTypeCount as ::core::ffi::c_int {
        if (*imageattr).colorremaptables[i as usize].enabled != 0 {
            remap_tables[i as usize].enabled = TRUE as BOOL;
            remap_tables[i as usize].mapsize = (*imageattr).colorremaptables[i as usize].mapsize;
            remap_tables[i as usize].colormap = malloc(
                (::core::mem::size_of::<ColorMap>() as size_t)
                    .wrapping_mul(remap_tables[i as usize].mapsize as size_t),
            ) as *mut ColorMap;
            if !remap_tables[i as usize].colormap.is_null() {
                memcpy(
                    remap_tables[i as usize].colormap as *mut ::core::ffi::c_void,
                    (*imageattr).colorremaptables[i as usize].colormap
                        as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<ColorMap>() as size_t)
                        .wrapping_mul(remap_tables[i as usize].mapsize as size_t),
                );
            } else {
                stat = OutOfMemory;
                break;
            }
        }
        i += 1;
    }
    if stat == Ok_0 {
        stat = GdipCreateImageAttributes(cloneImageattr);
    }
    if stat == Ok_0 {
        **cloneImageattr = *imageattr;
        memcpy(
            &raw mut (**cloneImageattr).colorremaptables as *mut color_remap_table
                as *mut ::core::ffi::c_void,
            &raw mut remap_tables as *mut color_remap_table as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[color_remap_table; 5]>() as size_t,
        );
    }
    if stat != Ok_0 {
        i = 0;
        while i < ColorAdjustTypeCount as ::core::ffi::c_int {
            free(remap_tables[i as usize].colormap as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateImageAttributes(
    mut imageattr: *mut *mut GpImageAttributes,
) -> GpStatus {
    if imageattr.is_null() {
        return InvalidParameter;
    }
    *imageattr = calloc(
        1,
        core::mem::size_of::<GpImageAttributes>(),
    ) as *mut GpImageAttributes;
    if (*imageattr).is_null() {
        return OutOfMemory;
    }
    (**imageattr).wrap = WrapModeClamp;
    WINE_TRACE!("<-- %p\n", *imageattr);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDisposeImageAttributes(imageattr: *mut GpImageAttributes) -> GpStatus {
    let mut i: ::core::ffi::c_int = 0;

    if imageattr.is_null() {
        return InvalidParameter;
    }
    while i < ColorAdjustTypeCount as ::core::ffi::c_int {
        free((*imageattr).colorremaptables[i as usize].colormap as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(imageattr as *mut ::core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageAttributesAdjustedPalette(
    mut imageattr: *mut GpImageAttributes,
    mut palette: *mut ColorPalette,
    mut type_0: ColorAdjustType,
) -> GpStatus {
    TRACE!(
        "(%p,%p,%u)\n",
        imageattr,
        palette,
        type_0 as u32
    );
    if imageattr.is_null()
        || palette.is_null()
        || (*palette).Count == 0
        || type_0 as u32 >= ColorAdjustTypeCount as u32
        || type_0 as u32 <= ColorAdjustTypeDefault as u32
    {
        return InvalidParameter;
    }
    apply_image_attributes(
        imageattr,
        &raw mut (*palette).Entries as *mut ARGB as LPBYTE,
        (*palette).Count,
        1 as UINT,
        0 as INT,
        type_0,
        PixelFormat32bppARGB,
    );
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesColorKeys(
    imageattr: *mut GpImageAttributes,
    type_: ColorAdjustType,
    enableFlag: BOOL,
    colorLow: ARGB,
    colorHigh: ARGB,
) -> GpStatus {
    WINE_TRACE!("(%p,%u,%i,%08lx,%08lx)\n", imageattr, type_ as core::ffi::c_uint, enableFlag, colorLow, colorHigh);
    if imageattr.is_null()
        || type_ as core::ffi::c_uint
            >= ColorAdjustTypeCount as core::ffi::c_int as core::ffi::c_uint
    {
        return InvalidParameter;
    }
    (*imageattr).colorkeys[type_ as usize].enabled = enableFlag;
    (*imageattr).colorkeys[type_ as usize].low = colorLow;
    (*imageattr).colorkeys[type_ as usize].high = colorHigh;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesColorMatrix(
    mut imageattr: *mut GpImageAttributes,
    mut type_: ColorAdjustType,
    mut enableFlag: BOOL,
    mut colorMatrix: *const ColorMatrix,
    mut grayMatrix: *const ColorMatrix,
    mut flags: ColorMatrixFlags,
) -> GpStatus {
    TRACE!(
        "(%p,%u,%i,%p,%p,%u)\n",
        imageattr,
        type_ as u32,
        enableFlag,
        colorMatrix,
        grayMatrix,
        flags as u32
    );
    if imageattr.is_null()
        || type_ as u32 >= ColorAdjustTypeCount as u32
        || flags as u32 > ColorMatrixFlagsAltGray as u32
    {
        return InvalidParameter;
    }
    if enableFlag != 0 {
        if colorMatrix.is_null() {
            return InvalidParameter;
        }
        if flags as u32 == ColorMatrixFlagsAltGray as u32 {
            if grayMatrix.is_null() {
                return InvalidParameter;
            }
            (*imageattr).colormatrices[type_ as usize].graymatrix = *grayMatrix;
        }
        (*imageattr).colormatrices[type_ as usize].colormatrix = *colorMatrix;
        (*imageattr).colormatrices[type_ as usize].flags = flags;
    }
    (*imageattr).colormatrices[type_ as usize].enabled = enableFlag;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesWrapMode(
    mut imageAttr: *mut GpImageAttributes,
    mut wrap: WrapMode,
    mut argb: ARGB,
    mut clamp: BOOL,
) -> GpStatus {
    TRACE!(
        "(%p,%u,%08lx,%i)\n",
        imageAttr,
        wrap as ::core::ffi::c_uint,
        argb,
        clamp
    );
    if imageAttr.is_null()
        || wrap as ::core::ffi::c_uint > WrapModeClamp as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    (*imageAttr).wrap = wrap;
    (*imageAttr).outside_color = argb;
    (*imageAttr).clamp = clamp;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesCachedBackground(
    imageAttr: *mut GpImageAttributes,
    enableFlag: BOOL,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%i)\n", imageAttr, enableFlag);

    let fresh15 = calls;
    calls = calls + 1;
    if fresh15 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesGamma(
    imageAttr: *mut GpImageAttributes,
    type_0: ColorAdjustType,
    enableFlag: BOOL,
    gamma: REAL,
) -> GpStatus {
    if imageAttr.is_null()
        || enableFlag != 0 && gamma <= 0.0
        || type_0 as u32 >= ColorAdjustTypeCount as u32
    {
        return InvalidParameter;
    }
    (*imageAttr).gamma_enabled[type_0 as usize] = enableFlag;
    (*imageAttr).gamma[type_0 as usize] = gamma;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesNoOp(
    mut imageAttr: *mut GpImageAttributes,
    mut type_0: ColorAdjustType,
    mut enableFlag: BOOL,
) -> GpStatus {
    WINE_TRACE!("(%p,%u,%i)\n", imageAttr, type_0 as ::core::ffi::c_uint, enableFlag);
    if type_0 as ::core::ffi::c_uint
        >= ColorAdjustTypeCount as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    (*imageAttr).noop[type_0 as usize] = (if enableFlag != 0 {
        IMAGEATTR_NOOP_SET
    } else {
        IMAGEATTR_NOOP_CLEAR
    }) as imageattr_noop;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesOutputChannel(
    imageAttr: *mut GpImageAttributes,
    type_: ColorAdjustType,
    enableFlag: BOOL,
    channelFlags: ColorChannelFlags,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%u,%i,%x)\n", imageAttr, type_, enableFlag, channelFlags);

    let fresh16 = calls;
    calls = calls + 1;
    if fresh16 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesOutputChannelColorProfile(
    imageAttr: *mut GpImageAttributes,
    type_0: ColorAdjustType,
    enableFlag: BOOL,
    colorProfileFilename: *const WCHAR, // C: GDIPCONST WCHAR* (GDIPCONST expands to const)
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!(
        "(%p,%u,%i,%s)\n",
        imageAttr,
        type_0 as u32,
        enableFlag,
        debugstr_w(colorProfileFilename)
    );

    let fresh17 = calls;
    calls = calls + 1;
    if fresh17 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesRemapTable(
    mut imageAttr: *mut GpImageAttributes,
    mut type_0: ColorAdjustType,
    mut enableFlag: BOOL,
    mut mapSize: UINT,
    mut map: *const ColorMap,
) -> GpStatus {
    let mut new_map: *mut ColorMap = ::core::ptr::null_mut::<ColorMap>();
    WINE_TRACE!("(%p,%u,%i,%u,%p)\n", imageAttr, type_0 as ::core::ffi::c_uint, enableFlag, mapSize, map);
    if imageAttr.is_null()
        || type_0 as ::core::ffi::c_uint
            >= ColorAdjustTypeCount as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    if enableFlag != 0 {
        if map.is_null() || mapSize == 0 {
            return InvalidParameter;
        }
        new_map = malloc(
            (::core::mem::size_of::<ColorMap>() as size_t).wrapping_mul(mapSize as size_t),
        ) as *mut ColorMap;
        if new_map.is_null() {
            return OutOfMemory;
        }
        memcpy(
            new_map as *mut ::core::ffi::c_void,
            map as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ColorMap>() as size_t).wrapping_mul(mapSize as size_t),
        );
        free(
            (*imageAttr).colorremaptables[type_0 as usize].colormap as *mut ::core::ffi::c_void,
        );
        (*imageAttr).colorremaptables[type_0 as usize].mapsize = mapSize as INT;
        (*imageAttr).colorremaptables[type_0 as usize].colormap = new_map;
    } else {
        free(
            (*imageAttr).colorremaptables[type_0 as usize].colormap as *mut ::core::ffi::c_void,
        );
        (*imageAttr).colorremaptables[type_0 as usize].colormap =
            ::core::ptr::null_mut::<ColorMap>();
    }
    (*imageAttr).colorremaptables[type_0 as usize].enabled = enableFlag;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesThreshold(
    imageAttr: *mut GpImageAttributes,
    type_: ColorAdjustType,
    enableFlag: BOOL,
    threshold: REAL,
) -> GpStatus {
    static mut calls: i32 = 0;

    let fresh18 = calls;
    calls = calls + 1;
    if fresh18 == 0 {
        FIXME!("not implemented\n");
    }

    // The C returns NotImplemented (6); the translation had 3, which is OutOfMemory.
    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImageAttributesToIdentity(
    imageAttr: *mut GpImageAttributes,
    type_: ColorAdjustType,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%u)\n", imageAttr, type_ as u32);

    let fresh19 = calls;
    calls = calls + 1;
    if fresh19 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetImageAttributes(
    imageAttr: *mut GpImageAttributes,
    type_: ColorAdjustType,
) -> GpStatus {
    if imageAttr.is_null()
        || type_ as ::core::ffi::c_uint
            >= ColorAdjustTypeCount as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    memset(
        core::ptr::addr_of_mut!((*imageAttr).colormatrices[type_ as usize]) as *mut color_matrix
            as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<color_matrix>() as size_t,
    );
    GdipSetImageAttributesColorKeys(imageAttr, type_, FALSE, 0, 0);
    GdipSetImageAttributesRemapTable(
        imageAttr,
        type_,
        FALSE,
        0,
        ::core::ptr::null::<ColorMap>(),
    );
    GdipSetImageAttributesGamma(imageAttr, type_, FALSE, 0.0f32);
    (*imageAttr).noop[type_ as usize] = IMAGEATTR_NOOP_UNDEFINED;

    return Ok_0;
}
