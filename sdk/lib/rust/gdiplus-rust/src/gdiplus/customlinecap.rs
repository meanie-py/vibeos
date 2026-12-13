use crate::prelude::*;
use core::ffi::c_void;

const __WINE_DBCL_TRACE: u32 = 3;

#[no_mangle]
pub unsafe extern "system" fn GdipCloneCustomLineCap(
    mut from: *mut GpCustomLineCap,
    mut to: *mut *mut GpCustomLineCap,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", from, to);
    if from.is_null() || to.is_null() {
        return InvalidParameter;
    }
    if (*from).type_ as ::core::ffi::c_uint
        == CustomLineCapTypeDefault as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *to = malloc(::core::mem::size_of::<GpCustomLineCap>() as size_t)
            as *mut GpCustomLineCap;
    } else {
        *to = malloc(::core::mem::size_of::<GpAdjustableArrowCap>() as size_t)
            as *mut GpCustomLineCap;
    }
    if (*to).is_null() {
        return OutOfMemory;
    }
    if (*from).type_ as ::core::ffi::c_uint
        == CustomLineCapTypeDefault as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        **to = *from;
    } else {
        *(*to as *mut GpAdjustableArrowCap) = *(from as *mut GpAdjustableArrowCap);
    }
    (**to).pathdata.Points = malloc(
        ((*from).pathdata.Count as size_t).wrapping_mul(::core::mem::size_of::<PointF>() as size_t),
    ) as *mut PointF;
    (**to).pathdata.Types = malloc((*from).pathdata.Count as size_t) as *mut BYTE;
    if ((**to).pathdata.Types.is_null() || (**to).pathdata.Points.is_null())
        && (**to).pathdata.Count != 0
    {
        free((**to).pathdata.Points as *mut ::core::ffi::c_void);
        free((**to).pathdata.Types as *mut ::core::ffi::c_void);
        free(*to as *mut ::core::ffi::c_void);
        return OutOfMemory;
    }
    memcpy(
        (**to).pathdata.Points as *mut ::core::ffi::c_void,
        (*from).pathdata.Points as *const ::core::ffi::c_void,
        ((*from).pathdata.Count as size_t).wrapping_mul(::core::mem::size_of::<PointF>() as size_t),
    );
    memcpy(
        (**to).pathdata.Types as *mut ::core::ffi::c_void,
        (*from).pathdata.Types as *const ::core::ffi::c_void,
        (*from).pathdata.Count as size_t,
    );
    WINE_TRACE!("<-- %p\n", *to);
    return Ok_0;
}

unsafe extern "C" fn init_custom_linecap(
    cap: *mut GpCustomLineCap,
    pathdata: *mut GpPathData,
    fill: BOOL,
    basecap: GpLineCap,
    base_inset: REAL,
) -> GpStatus {
    (*cap).fill = fill;

    (*cap).pathdata.Points = malloc(((*pathdata).Count as usize).wrapping_mul(core::mem::size_of::<PointF>())) as *mut PointF;
    (*cap).pathdata.Types = malloc((*pathdata).Count as usize) as *mut BYTE;

    if ((*cap).pathdata.Types.is_null() || (*cap).pathdata.Points.is_null()) && (*pathdata).Count != 0
    {
        free((*cap).pathdata.Points as *mut core::ffi::c_void);
        free((*cap).pathdata.Types as *mut core::ffi::c_void);
        (*cap).pathdata.Points = core::ptr::null_mut();
        (*cap).pathdata.Types = core::ptr::null_mut();
        return OutOfMemory;
    }

    if !(*pathdata).Points.is_null() {
        memcpy(
            (*cap).pathdata.Points as *mut core::ffi::c_void,
            (*pathdata).Points as *const core::ffi::c_void,
            ((*pathdata).Count as usize).wrapping_mul(core::mem::size_of::<PointF>()),
        );
    }
    if !(*pathdata).Types.is_null() {
        memcpy(
            (*cap).pathdata.Types as *mut core::ffi::c_void,
            (*pathdata).Types as *const core::ffi::c_void,
            (*pathdata).Count as usize,
        );
    }
    (*cap).pathdata.Count = (*pathdata).Count;

    (*cap).inset = base_inset;
    (*cap).basecap = basecap;
    (*cap).strokeStartCap = LineCapFlat;
    (*cap).strokeEndCap = LineCapFlat;
    (*cap).join = LineJoinMiter;
    (*cap).scale = 1.0;

    Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateCustomLineCap(
    fillPath: *mut GpPath,
    strokePath: *mut GpPath,
    baseCap: GpLineCap,
    baseInset: REAL,
    customCap: *mut *mut GpCustomLineCap,
) -> GpStatus {
    let pathdata: *mut GpPathData;
    let stat: GpStatus;

    TRACE!(
        "%p %p %d %f %p\n",
        fillPath,
        strokePath,
        baseCap,
        (baseInset) as f64,
        customCap
    );

    if customCap.is_null() || !(!fillPath.is_null() || !strokePath.is_null()) {
        return InvalidParameter;
    }

    *customCap = calloc(
        1 as size_t,
        core::mem::size_of::<GpCustomLineCap>() as size_t,
    ) as *mut GpCustomLineCap;
    if (*customCap).is_null() {
        return OutOfMemory;
    }

    if !strokePath.is_null() {
        pathdata = core::ptr::addr_of_mut!((*strokePath).pathdata);
    } else {
        pathdata = core::ptr::addr_of_mut!((*fillPath).pathdata);
    }

    stat = init_custom_linecap(
        *customCap,
        pathdata,
        (fillPath != core::ptr::null_mut()) as i32,
        baseCap,
        baseInset,
    );
    if stat != Ok_0 {
        free(*customCap as *mut core::ffi::c_void);
        return stat;
    }

    TRACE!("<-- %p\n", *customCap);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteCustomLineCap(mut customCap: *mut GpCustomLineCap) -> GpStatus {
    if customCap.is_null() {
        return InvalidParameter;
    }
    free((*customCap).pathdata.Points as *mut core::ffi::c_void);
    free((*customCap).pathdata.Types as *mut core::ffi::c_void);
    free(customCap as *mut core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCustomLineCapStrokeJoin(
    mut customCap: *mut GpCustomLineCap,
    mut lineJoin: *mut GpLineJoin,
) -> GpStatus {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/gdiplus/customlinecap.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"GdipGetCustomLineCapStrokeJoin\0" as *const u8 as *const ::core::ffi::c_char,
            159 as ::core::ffi::c_int,
            b"(%p, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            customCap,
            lineJoin,
        );
    }
    if customCap.is_null() || lineJoin.is_null() {
        return InvalidParameter;
    }
    *lineJoin = (*customCap).join;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCustomLineCapWidthScale(
    mut custom: *mut GpCustomLineCap,
    mut widthScale: *mut REAL,
) -> GpStatus {
    TRACE!("(%p, %p)\n", custom, widthScale);
    if custom.is_null() || widthScale.is_null() {
        return InvalidParameter;
    }
    *widthScale = (*custom).scale;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCustomLineCapStrokeCaps(
    mut custom: *mut GpCustomLineCap,
    mut startcap: GpLineCap,
    mut endcap: GpLineCap,
) -> GpStatus {
    WINE_TRACE!("(%p,%u,%u)\n", custom, startcap as u32, endcap as u32);
    if custom.is_null()
        || startcap as u32 > LineCapTriangle as u32
        || endcap as u32 > LineCapTriangle as u32
    {
        return InvalidParameter;
    }
    (*custom).strokeStartCap = startcap;
    (*custom).strokeEndCap = endcap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCustomLineCapBaseCap(custom: *mut GpCustomLineCap, basecap: GpLineCap) -> GpStatus {
    TRACE!("(%p,%u)\n", custom, basecap as u32);
    if custom.is_null() || basecap as u32 > LineCapTriangle as u32 {
        return InvalidParameter;
    }
    (*custom).basecap = basecap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCustomLineCapBaseInset(
    custom: *mut GpCustomLineCap,
    inset: *mut REAL,
) -> GpStatus {
    TRACE!("(%p, %p)\n", custom, inset);

    if custom.is_null() || inset.is_null() {
        return InvalidParameter;
    }

    *inset = (*custom).inset;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCustomLineCapBaseInset(
    mut custom: *mut GpCustomLineCap,
    mut inset: REAL,
) -> GpStatus {
    TRACE!("(%p,%0.2f)\n", custom, (inset) as f64);
    if custom.is_null() {
        return InvalidParameter;
    }
    (*custom).inset = inset;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCustomLineCapStrokeJoin(
    mut custom: *mut GpCustomLineCap,
    mut join: GpLineJoin,
) -> GpStatus {
    WINE_TRACE!("(%p, %d)\n", custom, join as u32);
    if custom.is_null() {
        return InvalidParameter;
    }
    (*custom).join = join;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCustomLineCapWidthScale(
    mut custom: *mut GpCustomLineCap,
    mut width: REAL,
) -> GpStatus {
    WINE_TRACE!("(%p,%0.2f)\n", custom, width as ::core::ffi::c_double);
    if custom.is_null() {
        return InvalidParameter;
    }
    (*custom).scale = width;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCustomLineCapBaseCap(
    mut customCap: *mut GpCustomLineCap,
    mut baseCap: *mut GpLineCap,
) -> GpStatus {
    TRACE!("(%p, %p)\n", customCap, baseCap);
    if customCap.is_null() || baseCap.is_null() {
        return InvalidParameter;
    }
    *baseCap = (*customCap).basecap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCustomLineCapType(
    customCap: *mut GpCustomLineCap,
    type_0: *mut CustomLineCapType,
) -> GpStatus {
    if customCap.is_null() || type_0.is_null() {
        return InvalidParameter;
    }
    *type_0 = (*customCap).type_;
    return Ok_0;
}

unsafe extern "C" fn arrowcap_update_path(cap: *mut GpAdjustableArrowCap) {
    static types_filled: [BYTE; 4] = [
        PathPointTypeStart as ::core::ffi::c_int as BYTE,
        PathPointTypeLine as ::core::ffi::c_int as BYTE,
        PathPointTypeLine as ::core::ffi::c_int as BYTE,
        (PathPointTypeLine as ::core::ffi::c_int | PathPointTypeCloseSubpath as ::core::ffi::c_int) as BYTE,
    ];
    static types_unfilled: [BYTE; 3] = [
        PathPointTypeStart as ::core::ffi::c_int as BYTE,
        PathPointTypeLine as ::core::ffi::c_int as BYTE,
        PathPointTypeLine as ::core::ffi::c_int as BYTE,
    ];
    let mut points: *mut GpPointF;

    assert!((*cap).cap.pathdata.Count == 3 || (*cap).cap.pathdata.Count == 4);

    points = (*cap).cap.pathdata.Points as *mut GpPointF;
    if (*cap).cap.fill != 0 {
        memcpy(
            (*cap).cap.pathdata.Types as *mut ::core::ffi::c_void,
            core::ptr::addr_of!(types_filled) as *const BYTE as *const ::core::ffi::c_void,
            core::mem::size_of::<[BYTE; 4]>() as usize,
        );
        (*cap).cap.pathdata.Count = 4 as INT;
        (*points.offset(0 as isize)).X = ((*cap).width as f64 / 2.0) as REAL;
        (*points.offset(0 as isize)).Y = -(*cap).height;
        (*points.offset(1 as isize)).X = 0.0 as REAL;
        (*points.offset(1 as isize)).Y = 0.0 as REAL;
        (*points.offset(2 as isize)).X = ((-(*cap).width) as f64 / 2.0) as REAL;
        (*points.offset(2 as isize)).Y = -(*cap).height;
        (*points.offset(3 as isize)).X = 0.0 as REAL;
        (*points.offset(3 as isize)).Y = -(*cap).height + (*cap).middle_inset;
    } else {
        memcpy(
            (*cap).cap.pathdata.Types as *mut ::core::ffi::c_void,
            core::ptr::addr_of!(types_unfilled) as *const BYTE as *const ::core::ffi::c_void,
            core::mem::size_of::<[BYTE; 3]>() as usize,
        );
        (*cap).cap.pathdata.Count = 3 as INT;
        (*points.offset(0 as isize)).X = ((-(*cap).width) as f64 / 2.0) as REAL;
        (*points.offset(0 as isize)).Y = -(*cap).height;
        (*points.offset(1 as isize)).X = 0.0 as REAL;
        (*points.offset(1 as isize)).Y = 0.0 as REAL;
        (*points.offset(2 as isize)).X = ((*cap).width as f64 / 2.0) as REAL;
        (*points.offset(2 as isize)).Y = -(*cap).height;
    }

    if (*cap).width as f64 == 0.0 {
        (*cap).cap.inset = 0.0 as REAL;
    } else {
        (*cap).cap.inset = (*cap).height / (*cap).width;
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateAdjustableArrowCap(
    height: REAL,
    width: REAL,
    fill: BOOL,
    cap: *mut *mut GpAdjustableArrowCap,
) -> GpStatus {
    let mut pathdata: GpPathData = GpPathData {
        Count: 0,
        Points: core::ptr::null_mut::<PointF>(),
        Types: core::ptr::null_mut::<BYTE>(),
    };
    let mut stat: GpStatus;

    TRACE!("(%0.2f,%0.2f,%i,%p)\n", (height) as f64, (width) as f64, fill, cap);

    if cap.is_null() {
        return InvalidParameter;
    }

    *cap = calloc(1, core::mem::size_of::<GpAdjustableArrowCap>() as usize) as *mut GpAdjustableArrowCap;
    if (*cap).is_null() {
        return OutOfMemory;
    }

    /* We'll need 4 points at most. */
    pathdata.Count = 4 as INT;
    pathdata.Points = core::ptr::null_mut::<PointF>();
    pathdata.Types = core::ptr::null_mut::<BYTE>();
    stat = init_custom_linecap(
        core::ptr::addr_of_mut!((**cap).cap),
        core::ptr::addr_of_mut!(pathdata),
        fill,
        LineCapTriangle,
        if width != 0.0 { height / width } else { 0.0 },
    );
    if stat != Ok_0 {
        free(*cap as *mut core::ffi::c_void);
        return stat;
    }

    (**cap).cap.type_ = CustomLineCapTypeAdjustableArrow;
    (**cap).height = height;
    (**cap).width = width;
    (**cap).middle_inset = 0.0;
    arrowcap_update_path(*cap);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetAdjustableArrowCapFillState(
    mut cap: *mut GpAdjustableArrowCap,
    mut fill: *mut BOOL,
) -> GpStatus {
    TRACE!("(%p,%p)\n", cap, fill);
    if cap.is_null() || fill.is_null() {
        return InvalidParameter;
    }
    *fill = (*cap).cap.fill;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetAdjustableArrowCapHeight(
    cap: *mut GpAdjustableArrowCap,
    height: *mut REAL,
) -> GpStatus {
    TRACE!("(%p,%p)\n", cap, height);
    if cap.is_null() || height.is_null() {
        return InvalidParameter;
    }
    *height = (*cap).height;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetAdjustableArrowCapMiddleInset(
    cap: *mut GpAdjustableArrowCap,
    middle: *mut REAL,
) -> GpStatus {
    TRACE!("(%p,%p)\n", cap, middle);
    if cap.is_null() || middle.is_null() {
        return InvalidParameter;
    }
    *middle = (*cap).middle_inset;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetAdjustableArrowCapWidth(
    mut cap: *mut GpAdjustableArrowCap,
    mut width: *mut REAL,
) -> GpStatus {
    WINE_TRACE!("(%p,%p)\n", cap, width);
    if cap.is_null() || width.is_null() {
        return InvalidParameter;
    }
    *width = (*cap).width;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetAdjustableArrowCapFillState(cap: *mut GpAdjustableArrowCap, fill: BOOL) -> GpStatus {
    WINE_TRACE!("(%p,%i)\n", cap, fill);
    if cap.is_null() {
        return InvalidParameter;
    }
    (*cap).cap.fill = fill;
    arrowcap_update_path(cap);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetAdjustableArrowCapHeight(
    mut cap: *mut GpAdjustableArrowCap,
    mut height: REAL,
) -> GpStatus {
    if cap.is_null() {
        return InvalidParameter;
    }
    (*cap).height = height;
    arrowcap_update_path(cap);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetAdjustableArrowCapMiddleInset(
    mut cap: *mut GpAdjustableArrowCap,
    mut middle: REAL,
) -> GpStatus {
    WINE_TRACE!("(%p,%0.2f)\n", cap, middle as core::ffi::c_double);
    if cap.is_null() {
        return InvalidParameter;
    }
    (*cap).middle_inset = middle;
    arrowcap_update_path(cap);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetAdjustableArrowCapWidth(
    mut cap: *mut GpAdjustableArrowCap,
    mut width: REAL,
) -> GpStatus {
    if cap.is_null() {
        return InvalidParameter;
    }
    (*cap).width = width;
    arrowcap_update_path(cap);
    return Ok_0;
}
