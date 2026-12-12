use crate::gdiplus::brush::GdipCloneBrush;
use crate::gdiplus::customlinecap::GdipCloneCustomLineCap;
use crate::gdiplus::brush::GdipCreateSolidFill;
use crate::gdiplus::brush::GdipDeleteBrush;
use crate::gdiplus::customlinecap::GdipDeleteCustomLineCap;
use crate::gdiplus::brush::GdipGetSolidFillColor;
use crate::gdiplus::matrix::GdipIsMatrixInvertible;
use crate::gdiplus::matrix::GdipMultiplyMatrix;
use crate::gdiplus::matrix::GdipRotateMatrix;
use crate::gdiplus::matrix::GdipScaleMatrix;
use crate::gdiplus::matrix::GdipSetMatrixElements;
use crate::gdiplus::brush::GdipSetSolidFillColor;
use crate::gdiplus::matrix::GdipTranslateMatrix;
use crate::gdiplus::gdiplus::debugstr_matrix;
use crate::prelude::*;
use core::ffi::c_void;


// gdiplusenums.h: each PenType equals its BrushType (SolidColor 0 .. LinearGradient 4). These were
// invented as LinearGradient 0, SolidColor 1, .., so GdipGetPenFillType answered the wrong type.
#[allow(non_upper_case_globals)]
const PenTypeLinearGradient: GpPenType = PenType_PenTypeLinearGradient;
#[allow(non_upper_case_globals)]
const PenTypeSolidColor: GpPenType = PenType_PenTypeSolidColor;
#[allow(non_upper_case_globals)]
const PenTypeHatchFill: GpPenType = PenType_PenTypeHatchFill;
#[allow(non_upper_case_globals)]
const PenTypeTextureFill: GpPenType = PenType_PenTypeTextureFill;
#[allow(non_upper_case_globals)]
const PenTypePathGradient: GpPenType = PenType_PenTypePathGradient;
#[allow(non_upper_case_globals)]
const PenTypeUnknown: GpPenType = PenType_PenTypeUnknown;

const InvalidParameter: GpStatus = 2;
const NotImplemented: GpStatus = 6;
pub const BrushTypeSolidColor: u32 = 0;

unsafe extern "C" fn gdip_to_gdi_dash(mut dash: GpDashStyle) -> DWORD {
    match dash as ::core::ffi::c_uint {
        0 => return PS_SOLID as DWORD,
        1 => return PS_DASH as DWORD,
        2 => return PS_DOT as DWORD,
        3 => return PS_DASHDOT as DWORD,
        4 => return PS_DASHDOTDOT as DWORD,
        5 => return PS_USERSTYLE as DWORD,
        _ => {
            ERR!("Not a member of GpDashStyle enumeration\n");
            return 0 as DWORD;
        }
    }
}

unsafe extern "C" fn gdip_to_gdi_join(mut join: GpLineJoin) -> DWORD {
    match join as ::core::ffi::c_uint {
        2 => return PS_JOIN_ROUND as DWORD, // LineJoinRound
        1 => return PS_JOIN_BEVEL as DWORD, // LineJoinBevel
        0 | 3 => return PS_JOIN_MITER as DWORD, // LineJoinMiter, LineJoinMiterClipped
        _ => {
            ERR!("Not a member of GpLineJoin enumeration\n");
            return 0 as DWORD;
        }
    }
}

unsafe extern "C" fn bt_to_pt(mut bt: GpBrushType) -> GpPenType {
    match bt as ::core::ffi::c_uint {
        0 => return PenTypeSolidColor,
        1 => return PenTypeHatchFill,
        2 => return PenTypeTextureFill,
        3 => return PenTypePathGradient,
        4 => return PenTypeLinearGradient,
        _ => return PenTypeUnknown,
    };
}

#[no_mangle]
pub unsafe extern "system" fn GdipClonePen(pen: *mut GpPen, clonepen: *mut *mut GpPen) -> GpStatus {
    let mut stat: GpStatus;

    TRACE!("(%p, %p)\n", pen, clonepen);

    if pen.is_null() || clonepen.is_null() {
        return InvalidParameter;
    }

    *clonepen = malloc(core::mem::size_of::<GpPen>()) as *mut GpPen;
    if (*clonepen).is_null() {
        return OutOfMemory;
    }

    **clonepen = *pen;

    (**clonepen).customstart = core::ptr::null_mut();
    (**clonepen).customend = core::ptr::null_mut();
    (**clonepen).brush = core::ptr::null_mut();
    (**clonepen).dashes = core::ptr::null_mut();
    (**clonepen).compound_array = core::ptr::null_mut();

    stat = GdipCloneBrush((*pen).brush, core::ptr::addr_of_mut!((**clonepen).brush));

    if stat == Ok_0 && !(*pen).customstart.is_null() {
        stat = GdipCloneCustomLineCap((*pen).customstart, core::ptr::addr_of_mut!((**clonepen).customstart));
    }

    if stat == Ok_0 && !(*pen).customend.is_null() {
        stat = GdipCloneCustomLineCap((*pen).customend, core::ptr::addr_of_mut!((**clonepen).customend));
    }

    if stat == Ok_0 && !(*pen).dashes.is_null() {
        (**clonepen).dashes = malloc(
            ((*pen).numdashes as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
        ) as *mut REAL;
        if !(**clonepen).dashes.is_null() {
            memcpy(
                (**clonepen).dashes as *mut core::ffi::c_void,
                (*pen).dashes as *const core::ffi::c_void,
                ((*pen).numdashes as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
            );
        } else {
            stat = OutOfMemory;
        }
    }

    if stat == Ok_0 && !(*pen).compound_array.is_null() {
        (**clonepen).compound_array = malloc(
            ((*pen).compound_array_size as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
        ) as *mut REAL;
        if !(**clonepen).compound_array.is_null() {
            memcpy(
                (**clonepen).compound_array as *mut core::ffi::c_void,
                (*pen).compound_array as *const core::ffi::c_void,
                ((*pen).compound_array_size as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
            );
        } else {
            stat = OutOfMemory;
        }
    }

    if stat != Ok_0 {
        GdipDeletePen(*clonepen);
        *clonepen = core::ptr::null_mut();
        return stat;
    }

    TRACE!("<-- %p\n", *clonepen);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePen1(
    mut color: ARGB,
    mut width: REAL,
    mut unit: GpUnit,
    mut pen: *mut *mut GpPen,
) -> GpStatus {
    let mut brush: *mut GpBrush = core::ptr::null_mut::<GpBrush>();
    let mut status: GpStatus = Ok_0;
    WINE_TRACE!("(%lx, %.2f, %d, %p)\n", color, width as core::ffi::c_double, unit as core::ffi::c_uint, pen);
    GdipCreateSolidFill(color, core::ptr::addr_of_mut!(brush) as *mut *mut GpSolidFill);
    status = GdipCreatePen2(brush, width, unit, pen);
    GdipDeleteBrush(brush);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePen2(
    brush: *mut GpBrush,
    width: REAL,
    unit: GpUnit,
    pen: *mut *mut GpPen,
) -> GpStatus {
    let mut gp_pen: *mut GpPen = core::ptr::null_mut();
    let mut clone_brush: *mut GpBrush = core::ptr::null_mut();

    if pen.is_null() || brush.is_null() {
        return InvalidParameter;
    }

    gp_pen = calloc(1, core::mem::size_of::<GpPen>()) as *mut GpPen;
    if gp_pen.is_null() {
        return OutOfMemory;
    }

    (*gp_pen).style = GP_DEFAULT_PENSTYLE as UINT;
    (*gp_pen).width = width;
    (*gp_pen).unit = unit;
    (*gp_pen).endcap = LineCapFlat;
    (*gp_pen).join = LineJoinMiter;
    (*gp_pen).miterlimit = 10.0f32;
    (*gp_pen).dash = DashStyleSolid;
    (*gp_pen).offset = 0.0f32;
    (*gp_pen).customstart = core::ptr::null_mut();
    (*gp_pen).customend = core::ptr::null_mut();
    (*gp_pen).compound_array = core::ptr::null_mut();
    (*gp_pen).compound_array_size = 0 as INT;
    GdipSetMatrixElements(
        core::ptr::addr_of_mut!((*gp_pen).transform),
        1.0f32,
        0.0f32,
        0.0f32,
        1.0f32,
        0.0f32,
        0.0f32,
    );

    if !((*gp_pen).unit as u32 == UnitWorld as u32 || (*gp_pen).unit as u32 == UnitPixel as u32) {
        free(gp_pen as *mut core::ffi::c_void);
        return NotImplemented;
    }

    GdipCloneBrush(brush, core::ptr::addr_of_mut!(clone_brush));
    (*gp_pen).brush = clone_brush;

    *pen = gp_pen;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeletePen(pen: *mut GpPen) -> GpStatus {
    TRACE!("(%p)\n", pen);

    if pen.is_null() {
        return InvalidParameter;
    }

    GdipDeleteBrush((*pen).brush);
    GdipDeleteCustomLineCap((*pen).customstart);
    GdipDeleteCustomLineCap((*pen).customend);
    free((*pen).compound_array as *mut ::core::ffi::c_void);
    free((*pen).dashes as *mut ::core::ffi::c_void);
    free(pen as *mut ::core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenBrushFill(pen: *mut GpPen, brush: *mut *mut GpBrush) -> GpStatus {
    if pen.is_null() || brush.is_null() {
        return InvalidParameter;
    }

    return GdipCloneBrush((*pen).brush, brush);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenColor(pen: *mut GpPen, argb: *mut ARGB) -> GpStatus {
    if pen.is_null() || argb.is_null() {
        return InvalidParameter;
    }

    if (*(*pen).brush).bt as u32 != BrushTypeSolidColor {
        return NotImplemented;
    }

    return GdipGetSolidFillColor((*pen).brush as *mut GpSolidFill, argb);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenCustomEndCap(pen: *mut GpPen, customCap: *mut *mut GpCustomLineCap) -> GpStatus {
    if pen.is_null() || customCap.is_null() {
        return InvalidParameter;
    }

    if (*pen).customend.is_null() {
        *customCap = core::ptr::null_mut();
        return Ok_0;
    }

    return GdipCloneCustomLineCap((*pen).customend, customCap);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenCustomStartCap(pen: *mut GpPen, customCap: *mut *mut GpCustomLineCap) -> GpStatus {
    if pen.is_null() || customCap.is_null() {
        return InvalidParameter;
    }

    if (*pen).customstart.is_null() {
        *customCap = core::ptr::null_mut();
        return Ok_0;
    }

    return GdipCloneCustomLineCap((*pen).customstart, customCap);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenDashArray(pen: *mut GpPen, dash: *mut REAL, count: INT) -> GpStatus {
    if pen.is_null() || dash.is_null() || count > (*pen).numdashes {
        return InvalidParameter;
    }

    /* note: if you pass a negative value for count, it crashes native gdiplus. */
    if count < 0 {
        return GenericError;
    }

    memcpy(
        dash as *mut core::ffi::c_void,
        (*pen).dashes as *const core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenDashCap197819(
    mut pen: *mut GpPen,
    mut dashCap: *mut GpDashCap,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, dashCap);
    if pen.is_null() || dashCap.is_null() {
        return InvalidParameter;
    }
    *dashCap = (*pen).dashcap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenDashCount(mut pen: *mut GpPen, mut count: *mut INT) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, count);
    if pen.is_null() || count.is_null() {
        return InvalidParameter;
    }
    *count = (*pen).numdashes;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenDashOffset(pen: *mut GpPen, offset: *mut REAL) -> GpStatus {
    TRACE!("(%p, %p)\n", pen, offset);
    if pen.is_null() || offset.is_null() {
        return InvalidParameter;
    }
    *offset = (*pen).offset;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenDashStyle(pen: *mut GpPen, dash: *mut GpDashStyle) -> GpStatus {
    TRACE!("(%p, %p)\n", pen, dash);
    if pen.is_null() || dash.is_null() {
        return InvalidParameter;
    }
    *dash = (*pen).dash;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenEndCap(pen: *mut GpPen, endCap: *mut GpLineCap) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, endCap);
    if pen.is_null() || endCap.is_null() {
        return InvalidParameter;
    }
    *endCap = (*pen).endcap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenFillType(pen: *mut GpPen, type_: *mut GpPenType) -> GpStatus {
    if pen.is_null() || type_.is_null() {
        return InvalidParameter;
    }

    *type_ = bt_to_pt((*(*pen).brush).bt);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenLineJoin(
    mut pen: *mut GpPen,
    mut lineJoin: *mut GpLineJoin,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, lineJoin);
    if pen.is_null() || lineJoin.is_null() {
        return InvalidParameter;
    }
    *lineJoin = (*pen).join;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenMode(
    mut pen: *mut GpPen,
    mut mode: *mut GpPenAlignment,
) -> GpStatus {
    TRACE!("(%p, %p)\n", pen, mode);
    if pen.is_null() || mode.is_null() {
        return InvalidParameter;
    }
    *mode = (*pen).align;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenMiterLimit(pen: *mut GpPen, miterLimit: *mut REAL) -> GpStatus {
    TRACE!("(%p, %p)\n", pen, miterLimit);
    if pen.is_null() || miterLimit.is_null() {
        return InvalidParameter;
    }
    *miterLimit = (*pen).miterlimit;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenStartCap(
    mut pen: *mut GpPen,
    mut startCap: *mut GpLineCap,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, startCap);
    if pen.is_null() || startCap.is_null() {
        return 2; // InvalidParameter
    }
    *startCap = (*pen).startcap;
    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenUnit(mut pen: *mut GpPen, mut unit: *mut GpUnit) -> GpStatus {
    TRACE!("(%p, %p)\n", pen, unit);
    if pen.is_null() || unit.is_null() {
        return InvalidParameter;
    }
    *unit = (*pen).unit;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenWidth(mut pen: *mut GpPen, mut width: *mut REAL) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, width);
    if pen.is_null() || width.is_null() {
        return InvalidParameter;
    }
    *width = (*pen).width;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetPenTransform(pen: *mut GpPen) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }

    GdipSetMatrixElements(
        core::ptr::addr_of_mut!((*pen).transform),
        1.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenTransform(pen: *mut GpPen, matrix: *mut GpMatrix) -> GpStatus {
    static mut calls: i32 = 0;
    let mut result: BOOL = 0; // C: uninitialised, set by GdipIsMatrixInvertible

    if pen.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    let old_calls = calls;
    calls = calls + 1;
    if old_calls == 0 {
        FIXME!("(%p,%p) Semi-stub\n", pen, matrix);
    }

    GdipIsMatrixInvertible(matrix, core::ptr::addr_of_mut!(result));
    if result == 0 {
        return InvalidParameter;
    }
    (*pen).transform = *matrix;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenTransform(mut pen: *mut GpPen, mut matrix: *mut GpMatrix) -> GpStatus {
    WINE_TRACE!("(%p,%s)\n", pen, debugstr_matrix(matrix));
    if pen.is_null() || matrix.is_null() {
        return InvalidParameter;
    }
    *matrix = (*pen).transform;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslatePenTransform(pen: *mut GpPen, dx: REAL, dy: REAL, order: GpMatrixOrder) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }
    return GdipTranslateMatrix(core::ptr::addr_of_mut!((*pen).transform), dx, dy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipScalePenTransform(pen: *mut GpPen, sx: REAL, sy: REAL, order: GpMatrixOrder) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }
    return GdipScaleMatrix(core::ptr::addr_of_mut!((*pen).transform), sx, sy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipRotatePenTransform(
    pen: *mut GpPen,
    angle: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }

    return GdipRotateMatrix(core::ptr::addr_of_mut!((*pen).transform), angle, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipMultiplyPenTransform(
    pen: *mut GpPen,
    matrix: *const GpMatrix,
    order: GpMatrixOrder,
) -> GpStatus {
    WINE_TRACE!("(%p,%s,%u)\n", pen, debugstr_matrix(matrix), order as ::core::ffi::c_uint);
    if pen.is_null() {
        return InvalidParameter;
    }
    return GdipMultiplyMatrix(core::ptr::addr_of_mut!((*pen).transform), matrix, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenBrushFill(pen: *mut GpPen, brush: *mut GpBrush) -> GpStatus {
    if pen.is_null() || brush.is_null() {
        return InvalidParameter;
    }
    GdipDeleteBrush((*pen).brush);
    return GdipCloneBrush(brush, core::ptr::addr_of_mut!((*pen).brush));
}
#[no_mangle]
pub unsafe extern "system" fn GdipSetPenColor(pen: *mut GpPen, argb: ARGB) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }
    if (*(*pen).brush).bt as u32 != BrushTypeSolidColor as u32 {
        return NotImplemented;
    }
    return GdipSetSolidFillColor((*pen).brush as *mut GpSolidFill, argb);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenCompoundArray(
    mut pen: *mut GpPen,
    mut compoundarray: *mut REAL,
    mut count: INT,
) -> GpStatus {
    TRACE!("(%p, %p, %i)\n", pen, compoundarray, count);
    if pen.is_null() || compoundarray.is_null() || count > (*pen).compound_array_size {
        return InvalidParameter;
    }
    if !(*pen).compound_array.is_null() && count > 0 {
        memcpy(
            compoundarray as *mut core::ffi::c_void,
            (*pen).compound_array as *const core::ffi::c_void,
            (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
        );
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPenCompoundCount(
    mut pen: *mut GpPen,
    mut count: *mut INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", pen, count);
    if pen.is_null() || count.is_null() {
        return InvalidParameter;
    }
    *count = (*pen).compound_array_size;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenCompoundArray(
    pen: *mut GpPen,
    compoundarray: *const REAL,
    count: INT,
) -> GpStatus {
    let mut i: INT;
    let mut tmp: *mut REAL;

    if pen.is_null()
        || compoundarray.is_null()
        || count < 2
        || count % 2 == 1
        || *compoundarray < 0.0
        || *compoundarray > 1.0
    {
        return InvalidParameter;
    }

    i = 1;
    while i < count {
        if (*compoundarray.offset(i as isize))
            < *compoundarray.offset((i - 1) as isize)
            || *compoundarray.offset(i as isize) > 1.0
        {
            return InvalidParameter;
        }
        i += 1;
    }

    tmp = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    ) as *mut REAL;
    if tmp.is_null() {
        return OutOfMemory;
    }
    free((*pen).compound_array as *mut core::ffi::c_void);
    (*pen).compound_array = tmp;
    memcpy(
        (*pen).compound_array as *mut core::ffi::c_void,
        compoundarray as *const core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );
    (*pen).compound_array_size = count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenCustomEndCap(pen: *mut GpPen, customCap: *mut GpCustomLineCap) -> GpStatus {
    let mut cap: *mut GpCustomLineCap = core::ptr::null_mut();
    let mut ret: GpStatus;

    /* native crashes on pen == NULL, customCap != NULL */
    if customCap.is_null() {
        return InvalidParameter;
    }

    ret = GdipCloneCustomLineCap(customCap, &mut cap);
    if ret == Ok_0 {
        GdipDeleteCustomLineCap((*pen).customend);
        (*pen).endcap = LineCapCustom;
        (*pen).customend = cap;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenCustomStartCap(
    pen: *mut GpPen,
    customCap: *mut GpCustomLineCap,
) -> GpStatus {
    let mut cap: *mut GpCustomLineCap = core::ptr::null_mut();
    let mut ret: GpStatus;

    /* native crashes on pen == NULL, customCap != NULL */
    if customCap.is_null() {
        return InvalidParameter;
    }

    ret = GdipCloneCustomLineCap(customCap, &mut cap);
    if ret == Ok_0 {
        GdipDeleteCustomLineCap((*pen).customstart);
        (*pen).startcap = LineCapCustom;
        (*pen).customstart = cap;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenDashArray(pen: *mut GpPen, dash: *const REAL, count: INT) -> GpStatus {
    let mut i: INT;
    TRACE!("(%p, %p, %d)\n", pen, dash, count);
    if pen.is_null() || dash.is_null() {
        return InvalidParameter;
    }
    if count <= 0 {
        return OutOfMemory;
    }
    i = 0;
    while i < count {
        if *dash.offset(i as isize) <= 0.0 {
            return InvalidParameter;
        }
        i += 1;
    }
    free((*pen).dashes as *mut core::ffi::c_void);
    (*pen).dashes = core::ptr::null_mut();
    if count > 0 {
        (*pen).dashes = malloc(
            (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
        ) as *mut REAL;
    }
    if (*pen).dashes.is_null() {
        (*pen).numdashes = 0;
        return OutOfMemory;
    }
    GdipSetPenDashStyle(pen, DashStyleCustom);
    memcpy(
        (*pen).dashes as *mut core::ffi::c_void,
        dash as *const core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );
    (*pen).numdashes = count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenDashCap197819(pen: *mut GpPen, dashCap: GpDashCap) -> GpStatus {
    TRACE!("(%p, %d)\n", pen, dashCap);
    if pen.is_null() {
        return InvalidParameter;
    }
    (*pen).dashcap = dashCap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenDashOffset(pen: *mut GpPen, offset: REAL) -> GpStatus {
    WINE_TRACE!("(%p, %.2f)\n", pen, offset as ::core::ffi::c_double);
    if pen.is_null() {
        return InvalidParameter;
    }
    (*pen).offset = offset;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenDashStyle(
    mut pen: *mut GpPen,
    mut dash: GpDashStyle,
) -> GpStatus {
    WINE_TRACE!("(%p, %d)\n", pen, dash as ::core::ffi::c_uint);
    if pen.is_null() {
        return InvalidParameter;
    }
    if dash as ::core::ffi::c_uint != DashStyleCustom as ::core::ffi::c_int as ::core::ffi::c_uint {
        free((*pen).dashes as *mut ::core::ffi::c_void);
        (*pen).dashes = ::core::ptr::null_mut::<REAL>();
        (*pen).numdashes = 0 as INT;
    }
    (*pen).dash = dash;
    (*pen).style &= !((PS_ALTERNATE
        | PS_SOLID
        | PS_DASH
        | PS_DOT
        | PS_DASHDOT
        | PS_DASHDOTDOT
        | PS_NULL
        | PS_USERSTYLE
        | PS_INSIDEFRAME) as UINT);
    (*pen).style |= gdip_to_gdi_dash(dash) as ::core::ffi::c_uint;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenEndCap(pen: *mut GpPen, cap: GpLineCap) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }

    /* The old custom cap gets deleted even if the new style is LineCapCustom. */
    GdipDeleteCustomLineCap((*pen).customend);
    (*pen).customend = core::ptr::null_mut();
    (*pen).endcap = cap;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenLineCap197819(
    pen: *mut GpPen,
    start: GpLineCap,
    end: GpLineCap,
    dash: GpDashCap,
) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }

    GdipDeleteCustomLineCap((*pen).customend);
    GdipDeleteCustomLineCap((*pen).customstart);
    (*pen).customend = core::ptr::null_mut();
    (*pen).customstart = core::ptr::null_mut();

    (*pen).startcap = start;
    (*pen).endcap = end;
    (*pen).dashcap = dash;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenLineJoin(mut pen: *mut GpPen, mut join: GpLineJoin) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }
    (*pen).join = join;
    (*pen).style &= !(PS_JOIN_ROUND | PS_JOIN_BEVEL | PS_JOIN_MITER) as UINT;
    (*pen).style |= gdip_to_gdi_join(join) as UINT;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenMiterLimit(pen: *mut GpPen, limit: REAL) -> GpStatus {
    WINE_TRACE!("(%p, %.2f)\n", pen, limit as ::core::ffi::c_double);
    if pen.is_null() {
        return InvalidParameter;
    }
    (*pen).miterlimit = limit;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenStartCap(pen: *mut GpPen, cap: GpLineCap) -> GpStatus {
    if pen.is_null() {
        return InvalidParameter;
    }

    GdipDeleteCustomLineCap((*pen).customstart);
    (*pen).customstart = core::ptr::null_mut();
    (*pen).startcap = cap;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenWidth(mut pen: *mut GpPen, mut width: REAL) -> GpStatus {
    WINE_TRACE!("(%p, %.2f)\n", pen, width as ::core::ffi::c_double);
    if pen.is_null() {
        return InvalidParameter;
    }
    (*pen).width = width;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPenMode(mut pen: *mut GpPen, mut mode: GpPenAlignment) -> GpStatus {
    TRACE!("(%p, %d)\n", pen, mode as u32);
    if pen.is_null() {
        return InvalidParameter;
    }
    (*pen).align = mode;
    return Ok_0;
}
