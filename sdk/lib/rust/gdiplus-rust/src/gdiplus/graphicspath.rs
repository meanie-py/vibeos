use crate::gdiplus::font::GdipCreateFont;
use crate::gdiplus::graphics::GdipCreateFromHDC;
use crate::gdiplus::font::GdipDeleteFont;
use crate::gdiplus::graphics::GdipDeleteGraphics;
use crate::gdiplus::font::GdipGetEmHeight;
use crate::gdiplus::gdiplus::arc2polybezier;
use crate::gdiplus::gdiplus::calc_curve_bezier;
use crate::gdiplus::gdiplus::calc_curve_bezier_endp;
use crate::gdiplus::graphics::gdip_format_string;
use crate::gdiplus::graphics::get_font_hfont;
use crate::gdiplus::graphics::get_graphics_transform;
use crate::gdiplus::graphics::get_log_fontW;
use crate::gdiplus::gdiplus::lengthen_path;
use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn debugstr_matrix(matrix: *mut GpMatrix) -> *const core::ffi::c_char;
}

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(gdiplus); (debug channel macro, no Rust declaration emitted)

pub const SQRT3: f64 = 1.73205080757;

#[repr(C)]
pub struct path_list_node_t {
    pub pt: GpPointF,
    pub type_: u8, // BYTE: PathPointTypeStart or PathPointTypeLine
    pub next: *mut path_list_node_t,
}
pub type Ppath_list_node_t = *mut path_list_node_t;

#[repr(C)]
pub struct flatten_bezier_job {
    pub start: *mut path_list_node_t,
    pub x2: f32, // REAL
    pub y2: f32,
    pub x3: f32,
    pub y3: f32,
    pub end: *mut path_list_node_t,
    pub entry: list,
}

#[repr(C)]
pub struct format_string_args {
    pub path: *mut GpPath,
    pub maxY: f32,
    pub scale: f32,
    pub ascent: f32,
}

// static void widen_open_figure(...);  -- prototype only, no Rust declaration emitted
// static void widen_closed_figure(...); -- prototype only, no Rust declaration emitted

pub const FLAGS_INTPATH: i32 = 0x4000;

#[repr(C)]
pub struct path_header {
    pub version: u32, // DWORD
    pub count: u32,
    pub flags: u32,
}

// __WINE_DBCL_FIXME (value from the Wine debug-class enum)
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0;

pub const PathPointTypePathMarker: u8 = 0x20;

pub const PathPointTypeStart: i32 = 0;
pub const PathPointTypeCloseSubpath: i32 = 0x80;

unsafe extern "C" fn init_path_list(node: *mut *mut path_list_node_t, x: REAL, y: REAL) -> BOOL {
    *node = calloc(
        1,
        core::mem::size_of::<path_list_node_t>() as size_t,
    ) as *mut path_list_node_t;
    if (*node).is_null() {
        return FALSE;
    }

    (**node).pt.X = x;
    (**node).pt.Y = y;
    (**node).type_ = PathPointTypeStart as ::core::ffi::c_int as BYTE;
    (**node).next = core::ptr::null_mut::<path_list_node_t>();

    return TRUE;
}

unsafe extern "C" fn free_path_list(mut node: *mut path_list_node_t) {
    let mut n: *mut path_list_node_t = node;
    while !n.is_null() {
        n = (*n).next;
        free(node as *mut ::core::ffi::c_void);
        node = n;
    }
}

unsafe extern "C" fn add_path_list_node(node: *mut path_list_node_t, x: REAL, y: REAL, type_0: BOOL) -> *mut path_list_node_t {
    let mut new: *mut path_list_node_t = ::core::ptr::null_mut::<path_list_node_t>();
    new = calloc(1, ::core::mem::size_of::<path_list_node_t>() as usize) as *mut path_list_node_t;
    if new.is_null() {
        return ::core::ptr::null_mut::<path_list_node_t>();
    }
    (*new).pt.X = x;
    (*new).pt.Y = y;
    (*new).type_ = type_0 as BYTE;
    (*new).next = (*node).next;
    (*node).next = new;
    return new;
}

unsafe extern "C" fn path_list_count(mut node: *mut path_list_node_t) -> INT {
    let mut count: INT = 0;

    while !node.is_null() {
        count += 1;
        node = (*node).next;
    }

    return count;
}

unsafe extern "C" fn path_list_to_path(mut node: *mut path_list_node_t, mut path: *mut GpPath) -> BOOL {
    let mut i: INT = 0;
    let mut count: INT = path_list_count(node);
    let mut Points: *mut GpPointF = core::ptr::null_mut::<GpPointF>();
    let mut Types: *mut BYTE = core::ptr::null_mut::<BYTE>();

    if count == 0 {
        (*path).pathdata.Count = count;
        return TRUE;
    }

    Points = calloc(count as usize, core::mem::size_of::<GpPointF>() as usize) as *mut GpPointF;
    Types = calloc(1 as usize, count as usize) as *mut BYTE;

    if Points.is_null() || Types.is_null() {
        free(Points as *mut core::ffi::c_void);
        free(Types as *mut core::ffi::c_void);
        return FALSE;
    }

    i = 0;
    while i < count {
        *Points.offset(i as isize) = (*node).pt;
        *Types.offset(i as isize) = (*node).type_;
        node = (*node).next;
        i += 1;
    }

    free((*path).pathdata.Points as *mut core::ffi::c_void);
    free((*path).pathdata.Types as *mut core::ffi::c_void);

    (*path).pathdata.Points = Points as *mut PointF;
    (*path).pathdata.Types = Types;
    (*path).pathdata.Count = count;
    (*path).datalen = count;

    return TRUE;
}

unsafe extern "C" fn flatten_bezier_add(jobs: *mut list, start: *mut path_list_node_t, x2: REAL, y2: REAL, x3: REAL, y3: REAL, end: *mut path_list_node_t) -> BOOL {
    let job: *mut flatten_bezier_job = malloc(core::mem::size_of::<flatten_bezier_job>() as size_t) as *mut flatten_bezier_job;
    if job.is_null() {
        return FALSE;
    }

    (*job).start = start;
    (*job).x2 = x2;
    (*job).y2 = y2;
    (*job).x3 = x3;
    (*job).y3 = y3;
    (*job).end = end;

    list_add_after(jobs, core::ptr::addr_of_mut!((*job).entry));
    return TRUE;
}

unsafe extern "C" fn flatten_bezier(
    mut start: *mut path_list_node_t,
    mut x2: REAL,
    mut y2: REAL,
    mut x3: REAL,
    mut y3: REAL,
    mut end: *mut path_list_node_t,
    mut flatness: REAL,
) -> BOOL {
    let mut mp: [GpPointF; 5] = [GpPointF { X: 0., Y: 0. }; 5];
    let mut pt: GpPointF = GpPointF { X: 0., Y: 0. };
    let mut pt_st: GpPointF = GpPointF { X: 0., Y: 0. };
    let mut node: *mut path_list_node_t = ::core::ptr::null_mut::<path_list_node_t>();
    let mut area_triangle: REAL = 0.;
    let mut distance_start_end: REAL = 0.;
    let mut ret: BOOL = TRUE;
    let mut jobs: list = list {
        next: ::core::ptr::null_mut::<list>(),
        prev: ::core::ptr::null_mut::<list>(),
    };
    let mut current: *mut flatten_bezier_job = ::core::ptr::null_mut::<flatten_bezier_job>();
    let mut next: *mut flatten_bezier_job = ::core::ptr::null_mut::<flatten_bezier_job>();
    list_init(&raw mut jobs);
    flatten_bezier_add(&raw mut jobs, start, x2, y2, x3, y3, end);
    current = (jobs.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(flatten_bezier_job, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut flatten_bezier_job;
    while &raw mut (*current).entry != &raw mut jobs {
        start = (*current).start;
        x2 = (*current).x2;
        y2 = (*current).y2;
        x3 = (*current).x3;
        y3 = (*current).y3;
        end = (*current).end;
        pt.X = ((x2 + x3) as ::core::ffi::c_double / 2.0f64) as REAL;
        pt.Y = ((y2 + y3) as ::core::ffi::c_double / 2.0f64) as REAL;
        mp[0 as usize].X =
            (((*start).pt.X + x2) as ::core::ffi::c_double / 2.0f64) as REAL;
        mp[0 as usize].Y =
            (((*start).pt.Y + y2) as ::core::ffi::c_double / 2.0f64) as REAL;
        mp[1 as usize].X = ((mp[0 as usize].X + pt.X)
            as ::core::ffi::c_double
            / 2.0f64) as REAL;
        mp[1 as usize].Y = ((mp[0 as usize].Y + pt.Y)
            as ::core::ffi::c_double
            / 2.0f64) as REAL;
        mp[4 as usize].X =
            (((*end).pt.X + x3) as ::core::ffi::c_double / 2.0f64) as REAL;
        mp[4 as usize].Y =
            (((*end).pt.Y + y3) as ::core::ffi::c_double / 2.0f64) as REAL;
        mp[3 as usize].X = ((mp[4 as usize].X + pt.X)
            as ::core::ffi::c_double
            / 2.0f64) as REAL;
        mp[3 as usize].Y = ((mp[4 as usize].Y + pt.Y)
            as ::core::ffi::c_double
            / 2.0f64) as REAL;
        mp[2 as usize].X = ((mp[1 as usize].X
            + mp[3 as usize].X)
            as ::core::ffi::c_double
            / 2.0f64) as REAL;
        mp[2 as usize].Y = ((mp[1 as usize].Y
            + mp[3 as usize].Y)
            as ::core::ffi::c_double
            / 2.0f64) as REAL;
        pt = (*end).pt;
        pt_st = (*start).pt;
        if !(fabs((pt.X - mp[2 as usize].X) as ::core::ffi::c_double)
            + fabs((pt.Y - mp[2 as usize].Y) as ::core::ffi::c_double)
            + fabs((pt_st.X - mp[2 as usize].X) as ::core::ffi::c_double)
            + fabs((pt_st.Y - mp[2 as usize].Y) as ::core::ffi::c_double)
            <= flatness as ::core::ffi::c_double * 0.5f64)
        {
            area_triangle = (pt.Y - pt_st.Y) * mp[2 as usize].X
                + (pt_st.X - pt.X) * mp[2 as usize].Y
                + (pt_st.Y * pt.X - pt_st.X * pt.Y);
            distance_start_end = hypotf(
                pt.Y as ::core::ffi::c_float - pt_st.Y as ::core::ffi::c_float,
                pt_st.X as ::core::ffi::c_float - pt.X as ::core::ffi::c_float,
            ) as REAL;
            if !(fabs(area_triangle as ::core::ffi::c_double)
                <= 0.5f64
                    * flatness as ::core::ffi::c_double
                    * distance_start_end as ::core::ffi::c_double)
            {
                node = add_path_list_node(
                    start,
                    mp[2 as usize].X,
                    mp[2 as usize].Y,
                    PathPointTypeLine as ::core::ffi::c_int as BOOL,
                );
                if node.is_null() {
                    ret = FALSE;
                    break;
                } else {
                    if flatten_bezier_add(
                        &raw mut (*current).entry,
                        node,
                        mp[3 as usize].X,
                        mp[3 as usize].Y,
                        mp[4 as usize].X,
                        mp[4 as usize].Y,
                        end,
                    ) == 0
                    {
                        break;
                    }
                    if flatten_bezier_add(
                        &raw mut (*current).entry,
                        start,
                        mp[0 as usize].X,
                        mp[0 as usize].Y,
                        mp[1 as usize].X,
                        mp[1 as usize].Y,
                        node,
                    ) == 0
                    {
                        break;
                    }
                }
            }
        }
        current = ((*current).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(flatten_bezier_job, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut flatten_bezier_job;
    }
    current = (jobs.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(flatten_bezier_job, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut flatten_bezier_job;
    next = ((*current).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(flatten_bezier_job, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut flatten_bezier_job;
    while &raw mut (*current).entry != &raw mut jobs {
        list_remove(&raw mut (*current).entry);
        free(current as *mut ::core::ffi::c_void);
        current = next;
        next = ((*current).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(flatten_bezier_job, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut flatten_bezier_job;
    }
    return ret;
}

unsafe extern "C" fn extend_current_figure(
    mut path: *mut GpPath,
    mut points: *const PointF,
    mut count: INT,
    mut type_0: BYTE,
) -> GpStatus {
    let mut insert_index: INT = (*path).pathdata.Count;
    let mut first_point_type: BYTE = (if (*path).newfigure != 0 {
        PathPointTypeStart as ::core::ffi::c_int
    } else {
        PathPointTypeLine as ::core::ffi::c_int
    }) as BYTE;
    if (*path).newfigure == 0
        && (*(*path)
            .pathdata
            .Points
            .offset((insert_index - 1) as isize))
        .X == (*points.offset(0 as isize)).X
        && (*(*path)
            .pathdata
            .Points
            .offset((insert_index - 1) as isize))
        .Y == (*points.offset(0 as isize)).Y
    {
        points = points.offset(1);
        count -= 1;
        first_point_type = type_0;
    }
    if count == 0 {
        return Ok_0;
    }
    if lengthen_path(path, count) == 0 {
        return OutOfMemory;
    }
    memcpy(
        (*path).pathdata.Points.offset(insert_index as isize) as *mut ::core::ffi::c_void,
        points as *const ::core::ffi::c_void,
        (::core::mem::size_of::<GpPointF>() as size_t).wrapping_mul(count as size_t),
    );
    *(*path).pathdata.Types.offset(insert_index as isize) = first_point_type;
    memset(
        (*path)
            .pathdata
            .Types
            .offset((insert_index + 1) as isize) as *mut ::core::ffi::c_void,
        type_0 as ::core::ffi::c_int,
        (count - 1) as size_t,
    );
    (*path).newfigure = FALSE as BOOL;
    (*path).pathdata.Count += count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathArc(
    path: *mut GpPath,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    let mut points: *mut GpPointF = core::ptr::null_mut::<GpPointF>();
    let mut status: GpStatus = Ok_0;
    let mut count: INT = 0;

    TRACE!(
        "(%p, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f)\n",
        path,
        (x) as f64,
        (y) as f64,
        (width) as f64,
        (height) as f64,
        (startAngle) as f64,
        (sweepAngle) as f64
    );

    if path.is_null() || width <= 0.0f32 || height <= 0.0f32 {
        return InvalidParameter;
    }

    count = arc2polybezier(
        core::ptr::null_mut::<GpPointF>(),
        x,
        y,
        width,
        height,
        startAngle,
        sweepAngle,
    );
    if count == 0 {
        return Ok_0;
    }

    points = malloc(
        (core::mem::size_of::<GpPointF>()).wrapping_mul(count as usize),
    ) as *mut GpPointF;
    if points.is_null() {
        return OutOfMemory;
    }

    arc2polybezier(points, x, y, width, height, startAngle, sweepAngle);

    status = extend_current_figure(
        path,
        points,
        count,
        PathPointTypeBezier as core::ffi::c_int as BYTE,
    );

    free(points as *mut core::ffi::c_void);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathArcI(path: *mut GpPath, x1: INT, y1: INT, x2: INT, y2: INT, startAngle: REAL, sweepAngle: REAL) -> GpStatus {
    return GdipAddPathArc(path, x1 as REAL, y1 as REAL, x2 as REAL, y2 as REAL, startAngle, sweepAngle);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathBezier(
    path: *mut GpPath,
    x1: REAL,
    y1: REAL,
    x2: REAL,
    y2: REAL,
    x3: REAL,
    y3: REAL,
    x4: REAL,
    y4: REAL,
) -> GpStatus {
    let mut points: [PointF; 4] = [PointF { X: 0.0, Y: 0.0 }; 4];
    WINE_TRACE!("(%p, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f)\n", path, x1 as core::ffi::c_double, y1 as core::ffi::c_double, x2 as core::ffi::c_double, y2 as core::ffi::c_double, x3 as core::ffi::c_double, y3 as core::ffi::c_double, x4 as core::ffi::c_double, y4 as core::ffi::c_double);
    if path.is_null() {
        return InvalidParameter;
    }
    points[0 as usize].X = x1;
    points[0 as usize].Y = y1;
    points[1 as usize].X = x2;
    points[1 as usize].Y = y2;
    points[2 as usize].X = x3;
    points[2 as usize].Y = y3;
    points[3 as usize].X = x4;
    points[3 as usize].Y = y4;

    return extend_current_figure(
        path,
        core::ptr::addr_of_mut!(points) as *mut PointF,
        4 as INT,
        PathPointTypeBezier as BYTE,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathBezierI(
    mut path: *mut GpPath,
    mut x1: INT,
    mut y1: INT,
    mut x2: INT,
    mut y2: INT,
    mut x3: INT,
    mut y3: INT,
    mut x4: INT,
    mut y4: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %d, %d, %d, %d, %d, %d, %d, %d)\n", path, x1, y1, x2, y2, x3, y3, x4, y4);
    return GdipAddPathBezier(
        path,
        x1 as REAL,
        y1 as REAL,
        x2 as REAL,
        y2 as REAL,
        x3 as REAL,
        y3 as REAL,
        x4 as REAL,
        y4 as REAL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathBeziers(
    mut path: *mut GpPath,
    mut points: *const GpPointF,
    mut count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %d)\n", path, points, count);
    if path.is_null()
        || points.is_null()
        || (count - 1) % 3 != 0
    {
        return InvalidParameter;
    }
    return extend_current_figure(
        path,
        points as *const PointF,
        count,
        PathPointTypeBezier as BYTE,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathBeziersI(
    mut path: *mut GpPath,
    mut points: *const GpPoint,
    mut count: INT,
) -> GpStatus {
    let mut ptsF: *mut GpPointF = core::ptr::null_mut();
    let mut ret: GpStatus = Ok_0;
    let mut i: INT = 0;

    if points.is_null() || ((count - 1) % 3) != 0 {
        return InvalidParameter;
    }

    ptsF = malloc((core::mem::size_of::<GpPointF>() as size_t).wrapping_mul(count as size_t))
        as *mut GpPointF;
    if ptsF.is_null() {
        return OutOfMemory;
    }

    i = 0 as INT;
    while i < count {
        (*ptsF.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptsF.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipAddPathBeziers(path, ptsF, count);
    free(ptsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathClosedCurve(
    mut path: *mut GpPath,
    mut points: *const GpPointF,
    mut count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %d)\n", path, points, count);
    return GdipAddPathClosedCurve2(path, points, count, 0.5f32);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathClosedCurveI(
    path: *mut GpPath,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    return GdipAddPathClosedCurve2I(path, points, count, 0.5);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathClosedCurve2(
    mut path: *mut GpPath,
    points: *const GpPointF,
    mut count: INT,
    mut tension: REAL,
) -> GpStatus {
    let mut i: INT;
    let mut len_pt: INT = (count + 1) * 3 - 2;
    let mut pt: *mut GpPointF;
    let mut pts: *mut GpPointF;
    let mut x1: REAL = 0.0;
    let mut y1: REAL = 0.0;
    let mut x2: REAL = 0.0;
    let mut y2: REAL = 0.0;
    let mut stat: GpStatus;

    TRACE!("(%p, %p, %d, %.2f)\n", path, points, count, (tension) as f64);

    if path.is_null() || points.is_null() || count <= 1 {
        return InvalidParameter;
    }

    pt = malloc((len_pt as usize) * core::mem::size_of::<GpPointF>()) as *mut GpPointF;
    pts = malloc(((count + 1) as usize) * core::mem::size_of::<GpPointF>()) as *mut GpPointF;
    if pt.is_null() || pts.is_null() {
        free(pt as *mut core::ffi::c_void);
        free(pts as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    /* copy source points to extend with the last one */
    memcpy(
        pts as *mut core::ffi::c_void,
        points as *const core::ffi::c_void,
        core::mem::size_of::<GpPointF>() * (count as usize),
    );
    *pts.offset(count as isize) = *pts.offset(0 as isize);

    tension = (tension as f64 * TENSION_CONST as f64) as REAL;

    i = 0;
    while i < count - 1 {
        calc_curve_bezier(
            pts.offset(i as isize),
            tension,
            core::ptr::addr_of_mut!(x1),
            core::ptr::addr_of_mut!(y1),
            core::ptr::addr_of_mut!(x2),
            core::ptr::addr_of_mut!(y2),
        );

        (*pt.offset((3 * i + 2) as isize)).X = x1;
        (*pt.offset((3 * i + 2) as isize)).Y = y1;
        (*pt.offset((3 * i + 3) as isize)).X =
            (*pts.offset((i + 1) as isize)).X;
        (*pt.offset((3 * i + 3) as isize)).Y =
            (*pts.offset((i + 1) as isize)).Y;
        (*pt.offset((3 * i + 4) as isize)).X = x2;
        (*pt.offset((3 * i + 4) as isize)).Y = y2;

        i += 1;
    }

    /* points [len_pt-2] and [0] are calculated
       separately to connect splines properly */
    *pts.offset(0 as isize) = *points.offset((count - 1) as isize);
    *pts.offset(1 as isize) = *points.offset(0 as isize); /* equals to start and end of a resulting path */
    *pts.offset(2 as isize) = *points.offset(1 as isize);

    calc_curve_bezier(
        pts,
        tension,
        core::ptr::addr_of_mut!(x1),
        core::ptr::addr_of_mut!(y1),
        core::ptr::addr_of_mut!(x2),
        core::ptr::addr_of_mut!(y2),
    );
    (*pt.offset((len_pt - 2) as isize)).X = x1;
    (*pt.offset((len_pt - 2) as isize)).Y = y1;
    (*pt.offset(0 as isize)).X = (*pts.offset(1 as isize)).X;
    (*pt.offset(0 as isize)).Y = (*pts.offset(1 as isize)).Y;
    (*pt.offset(1 as isize)).X = x2;
    (*pt.offset(1 as isize)).Y = y2;
    /* close path */
    (*pt.offset((len_pt - 1) as isize)).X = (*pt.offset(0 as isize)).X;
    (*pt.offset((len_pt - 1) as isize)).Y = (*pt.offset(0 as isize)).Y;

    stat = extend_current_figure(path, pt, len_pt, PathPointTypeBezier as BYTE);

    /* close figure */
    if stat == Ok_0 {
        let idx = ((*path).pathdata.Count - 1) as isize;
        *(*path).pathdata.Types.offset(idx) |= PathPointTypeCloseSubpath as BYTE;
        (*path).newfigure = TRUE as BOOL;
    }

    free(pts as *mut core::ffi::c_void);
    free(pt as *mut core::ffi::c_void);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathClosedCurve2I(
    path: *mut GpPath,
    points: *const GpPoint,
    count: INT,
    tension: REAL,
) -> GpStatus {
    let mut ptf: *mut GpPointF;
    let mut i: INT;
    let mut stat: GpStatus;

    if path.is_null() || points.is_null() || count <= 1 {
        return InvalidParameter;
    }

    ptf = malloc(core::mem::size_of::<GpPointF>().wrapping_mul(count as usize))
        as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*ptf.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptf.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    stat = GdipAddPathClosedCurve2(path, ptf, count, tension);

    free(ptf as *mut core::ffi::c_void);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathCurve(path: *mut GpPath, points: *const GpPointF, count: INT) -> GpStatus {
    return GdipAddPathCurve3(path, points, count, 0, count - 1, 0.5f32);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathCurveI(path: *mut GpPath, points: *const GpPoint, count: INT) -> GpStatus {
    return GdipAddPathCurve3I(path, points, count, 0, count - 1, 0.5f32);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathCurve3(
    path: *mut GpPath,
    points: *const GpPointF,
    count: INT,
    offset: INT,
    nseg: INT,
    mut tension: REAL,
) -> GpStatus {
    let mut i: INT;
    let len_pt: INT = nseg * 3 + 1;
    let pt: *mut GpPointF;
    let mut x1: REAL = 0.0; // C: uninitialised local, written through the out-pointer by calc_curve_bezier(_endp)
    let mut x2: REAL = 0.0;
    let mut y1: REAL = 0.0;
    let mut y2: REAL = 0.0;

    if path.is_null()
        || points.is_null()
        || offset + 1 >= count
        || count - offset < nseg + 1
        || nseg < 1
    {
        return InvalidParameter;
    }

    pt = calloc(len_pt as usize, core::mem::size_of::<GpPointF>()) as *mut GpPointF;
    if pt.is_null() {
        return OutOfMemory;
    }

    tension = (tension as f64 * TENSION_CONST as f64) as REAL;

    (*pt.offset(0 as isize)).X = (*points.offset(offset as isize)).X;
    (*pt.offset(0 as isize)).Y = (*points.offset(offset as isize)).Y;
    if offset > 0 {
        calc_curve_bezier(
            points.offset((offset - 1) as isize),
            tension,
            core::ptr::addr_of_mut!(x1),
            core::ptr::addr_of_mut!(y1),
            core::ptr::addr_of_mut!(x2),
            core::ptr::addr_of_mut!(y2),
        );
        (*pt.offset(1 as isize)).X = x2;
        (*pt.offset(1 as isize)).Y = y2;
    } else {
        calc_curve_bezier_endp(
            (*points.offset(offset as isize)).X,
            (*points.offset(offset as isize)).Y,
            (*points.offset((offset + 1) as isize)).X,
            (*points.offset((offset + 1) as isize)).Y,
            tension,
            core::ptr::addr_of_mut!(x1),
            core::ptr::addr_of_mut!(y1),
        );
        (*pt.offset(1 as isize)).X = x1;
        (*pt.offset(1 as isize)).Y = y1;
    }

    i = 0;
    while i < nseg - 1 {
        calc_curve_bezier(
            points.offset((offset + i) as isize),
            tension,
            core::ptr::addr_of_mut!(x1),
            core::ptr::addr_of_mut!(y1),
            core::ptr::addr_of_mut!(x2),
            core::ptr::addr_of_mut!(y2),
        );

        (*pt.offset((3 * i + 2) as isize)).X = x1;
        (*pt.offset((3 * i + 2) as isize)).Y = y1;
        (*pt.offset((3 * i + 3) as isize)).X =
            (*points.offset((offset + i + 1) as isize)).X;
        (*pt.offset((3 * i + 3) as isize)).Y =
            (*points.offset((offset + i + 1) as isize)).Y;
        (*pt.offset((3 * i + 4) as isize)).X = x2;
        (*pt.offset((3 * i + 4) as isize)).Y = y2;
        i += 1;
    }

    if offset + nseg + 1 < count {
        /* If there are one more point in points table then use it for curve calculation */
        calc_curve_bezier(
            points.offset((offset + nseg - 1) as isize),
            tension,
            core::ptr::addr_of_mut!(x1),
            core::ptr::addr_of_mut!(y1),
            core::ptr::addr_of_mut!(x2),
            core::ptr::addr_of_mut!(y2),
        );
    } else {
        calc_curve_bezier_endp(
            (*points.offset((offset + nseg) as isize)).X,
            (*points.offset((offset + nseg) as isize)).Y,
            (*points.offset((offset + nseg - 1) as isize)).X,
            (*points.offset((offset + nseg - 1) as isize)).Y,
            tension,
            core::ptr::addr_of_mut!(x1),
            core::ptr::addr_of_mut!(y1),
        );
    }

    (*pt.offset((len_pt - 2) as isize)).X = x1;
    (*pt.offset((len_pt - 2) as isize)).Y = y1;
    (*pt.offset((len_pt - 1) as isize)).X =
        (*points.offset((offset + nseg) as isize)).X;
    (*pt.offset((len_pt - 1) as isize)).Y =
        (*points.offset((offset + nseg) as isize)).Y;

    let stat: GpStatus = extend_current_figure(path, pt, len_pt, PathPointTypeBezier as BYTE);

    free(pt as *mut core::ffi::c_void);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathCurve2I(
    path: *mut GpPath,
    points: *const GpPoint,
    count: INT,
    tension: REAL,
) -> GpStatus {
    return GdipAddPathCurve3I(path, points, count, 0, count - 1, tension);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathCurve2(path: *mut GpPath, points: *const GpPointF, count: INT, tension: REAL) -> GpStatus {
    return GdipAddPathCurve3(path, points, count, 0, count - 1, tension);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathCurve3I(
    path: *mut GpPath,
    points: *const GpPoint,
    count: INT,
    offset: INT,
    nseg: INT,
    tension: REAL,
) -> GpStatus {
    let mut ptf: *mut GpPointF;
    let mut i: INT;
    let mut stat: GpStatus;

    if path.is_null() || points.is_null() || offset + 1 >= count || count - offset < nseg + 1 || nseg < 1 {
        return InvalidParameter;
    }

    ptf = malloc((core::mem::size_of::<GpPointF>() as usize).wrapping_mul(count as usize)) as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*ptf.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptf.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    stat = GdipAddPathCurve3(path, ptf, count, offset, nseg, tension);

    free(ptf as *mut core::ffi::c_void);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathEllipse(
    path: *mut GpPath,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut old_count: INT;
    let mut numpts: INT;

    if path.is_null() {
        return InvalidParameter;
    }

    if lengthen_path(path, MAX_ARC_PTS) == 0 {
        return OutOfMemory;
    }

    old_count = (*path).pathdata.Count;
    numpts = arc2polybezier(
        (*path).pathdata.Points.offset(old_count as isize) as *mut GpPointF,
        x,
        y,
        width,
        height,
        0.0,
        360.0,
    );
    if numpts != MAX_ARC_PTS {
        ERR!("expected %d points but got %d\n", MAX_ARC_PTS, numpts);
        return GenericError;
    }

    memset(
        (*path).pathdata.Types.offset((old_count + 1) as isize) as *mut BYTE
            as *mut core::ffi::c_void,
        PathPointTypeBezier as core::ffi::c_int,
        (MAX_ARC_PTS - 1) as usize,
    );

    /* An ellipse is an intrinsic figure (always is its own subpath). */
    *(*path).pathdata.Types.offset(old_count as isize) = PathPointTypeStart as BYTE;
    let p: *mut BYTE = (*path)
        .pathdata
        .Types
        .offset((old_count + MAX_ARC_PTS - 1) as isize);
    *p |= PathPointTypeCloseSubpath as BYTE;
    (*path).newfigure = TRUE;
    (*path).pathdata.Count += MAX_ARC_PTS;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathEllipseI(
    path: *mut GpPath,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
) -> GpStatus {
    return GdipAddPathEllipse(path, x as REAL, y as REAL, width as REAL, height as REAL);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathLine2(path: *mut GpPath, points: *const GpPointF, count: INT) -> GpStatus {
    if path.is_null() || points.is_null() || count < 1 {
        return InvalidParameter;
    }

    return extend_current_figure(path, points as *const PointF, count, PathPointTypeLine as BYTE);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathLine2I(
    path: *mut GpPath,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    let mut pointsF: *mut GpPointF = core::ptr::null_mut::<GpPointF>();
    let mut i: INT = 0;
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("(%p, %p, %d)\n", path, points, count);
    if count <= 0 as INT {
        return InvalidParameter;
    }
    pointsF = malloc(
        (core::mem::size_of::<GpPointF>()).wrapping_mul(count as usize),
    ) as *mut GpPointF;
    if pointsF.is_null() {
        return OutOfMemory;
    }
    i = 0 as INT;
    while i < count {
        (*pointsF.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*pointsF.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }
    stat = GdipAddPathLine2(path, pointsF, count);
    free(pointsF as *mut core::ffi::c_void);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathLine(path: *mut GpPath, x1: REAL, y1: REAL, x2: REAL, y2: REAL) -> GpStatus {
    let mut points: [PointF; 2] = [PointF { X: 0.0, Y: 0.0 }; 2];

    TRACE!("(%p, %.2f, %.2f, %.2f, %.2f)\n", path, (x1) as f64, (y1) as f64, (x2) as f64, (y2) as f64);

    if path.is_null() {
        return InvalidParameter;
    }

    points[0 as usize].X = x1;
    points[0 as usize].Y = y1;
    points[1 as usize].X = x2;
    points[1 as usize].Y = y2;

    return extend_current_figure(
        path,
        points.as_mut_ptr(),
        2 as INT,
        PathPointTypeLine as BYTE,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathLineI(
    mut path: *mut GpPath,
    mut x1: INT,
    mut y1: INT,
    mut x2: INT,
    mut y2: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %d, %d, %d, %d)\n", path, x1, y1, x2, y2);
    return GdipAddPathLine(path, x1 as REAL, y1 as REAL, x2 as REAL, y2 as REAL);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathPath(
    mut path: *mut GpPath,
    mut addingPath: *const GpPath,
    mut connect: BOOL,
) -> GpStatus {
    let mut old_count: INT = 0;
    let mut count: INT = 0;
    WINE_TRACE!("(%p, %p, %d)\n", path, addingPath, connect);
    if path.is_null() || addingPath.is_null() {
        return InvalidParameter;
    }
    old_count = (*path).pathdata.Count;
    count = (*addingPath).pathdata.Count;
    if lengthen_path(path, count) == 0 {
        return OutOfMemory;
    }
    memcpy(
        (*path).pathdata.Points.offset(old_count as isize) as *mut PointF
            as *mut ::core::ffi::c_void,
        (*addingPath).pathdata.Points as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(::core::mem::size_of::<GpPointF>() as size_t),
    );
    memcpy(
        (*path).pathdata.Types.offset(old_count as isize) as *mut BYTE as *mut ::core::ffi::c_void,
        (*addingPath).pathdata.Types as *const ::core::ffi::c_void,
        count as size_t,
    );
    if (*path).newfigure != 0 || connect == 0 {
        *(*path).pathdata.Types.offset(old_count as isize) =
            PathPointTypeStart as ::core::ffi::c_int as BYTE;
    } else {
        *(*path).pathdata.Types.offset(old_count as isize) =
            PathPointTypeLine as ::core::ffi::c_int as BYTE;
    }
    (*path).newfigure = FALSE;
    (*path).pathdata.Count += count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathPie(
    mut path: *mut GpPath,
    mut x: REAL,
    mut y: REAL,
    mut width: REAL,
    mut height: REAL,
    mut startAngle: REAL,
    mut sweepAngle: REAL,
) -> GpStatus {
    let mut ptf: *mut GpPointF = core::ptr::null_mut();
    let mut status: GpStatus = Ok_0;
    let mut i: INT = 0;
    let mut count: INT = 0;

    if path.is_null() {
        return InvalidParameter;
    }

    /* on zero width/height only start point added */
    if (width as f64) <= 1e-7 || (height as f64) <= 1e-7 {
        if lengthen_path(path, 1 as INT) == 0 {
            return OutOfMemory;
        }
        (*(*path).pathdata.Points.offset(0 as isize)).X =
            ((x as f64) + (width as f64) / 2.0) as REAL;
        (*(*path).pathdata.Points.offset(0 as isize)).Y =
            ((y as f64) + (height as f64) / 2.0) as REAL;
        *(*path).pathdata.Types.offset(0 as isize) =
            (PathPointTypeStart as INT | PathPointTypeCloseSubpath as INT) as BYTE;
        (*path).pathdata.Count = 1 as INT;
        return InvalidParameter;
    }

    count = arc2polybezier(
        core::ptr::null_mut(),
        x,
        y,
        width,
        height,
        startAngle,
        sweepAngle,
    );

    if count == 0 as INT {
        return Ok_0;
    }

    ptf = malloc(
        (core::mem::size_of::<GpPointF>()).wrapping_mul(count as usize),
    ) as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }

    arc2polybezier(ptf, x, y, width, height, startAngle, sweepAngle);

    status = GdipAddPathLine(
        path,
        x + width / (2 as REAL),
        y + height / (2 as REAL),
        (*ptf.offset(0 as isize)).X,
        (*ptf.offset(0 as isize)).Y,
    );
    if status != Ok_0 {
        free(ptf as *mut core::ffi::c_void);
        return status;
    }

    /* one spline is already added as a line endpoint */
    if lengthen_path(path, count - 1 as INT) == 0 {
        free(ptf as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    memcpy(
        (*path).pathdata.Points.offset((*path).pathdata.Count as isize) as *mut core::ffi::c_void,
        ptf.offset(1 as isize) as *const core::ffi::c_void,
        (core::mem::size_of::<GpPointF>())
            .wrapping_mul((count - 1 as INT) as usize),
    );

    i = 0 as INT;
    while i < count - 1 as INT {
        *(*path)
            .pathdata
            .Types
            .offset(((*path).pathdata.Count + i) as isize) = PathPointTypeBezier as BYTE;
        i += 1;
    }

    (*path).pathdata.Count += count - 1 as INT;

    GdipClosePathFigure(path);

    free(ptf as *mut core::ffi::c_void);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathPieI(
    path: *mut GpPath,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    WINE_TRACE!("(%p, %d, %d, %d, %d, %.2f, %.2f)\n", path, x, y, width, height, startAngle as f64, sweepAngle as f64);
    return GdipAddPathPie(
        path,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
        startAngle,
        sweepAngle,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathPolygon(path: *mut GpPath, points: *const GpPointF, count: INT) -> GpStatus {
    let mut old_count: INT = 0;
    if path.is_null() || points.is_null() || count < 3 {
        return InvalidParameter;
    }
    if lengthen_path(path, count) == 0 {
        return OutOfMemory;
    }
    old_count = (*path).pathdata.Count;
    memcpy(
        (*path).pathdata.Points.offset(old_count as isize) as *mut core::ffi::c_void,
        points as *const core::ffi::c_void,
        (count as usize) * core::mem::size_of::<GpPointF>(),
    );
    memset(
        (*path).pathdata.Types.offset((old_count + 1) as isize) as *mut core::ffi::c_void,
        PathPointTypeLine as core::ffi::c_int,
        (count - 1) as usize,
    );
    /* A polygon is an intrinsic figure */
    *(*path).pathdata.Types.offset(old_count as isize) = PathPointTypeStart as BYTE;
    *(*path).pathdata.Types.offset((old_count + count - 1) as isize) |= PathPointTypeCloseSubpath as BYTE;
    (*path).newfigure = TRUE as BOOL;
    (*path).pathdata.Count += count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathPolygonI(path: *mut GpPath, points: *const GpPoint, count: INT) -> GpStatus {
    let mut ptf: *mut GpPointF = core::ptr::null_mut();
    let mut status: GpStatus;
    let mut i: INT;

    if points.is_null() || count < 3 {
        return InvalidParameter;
    }

    ptf = malloc(core::mem::size_of::<GpPointF>().wrapping_mul(count as usize)) as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*ptf.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptf.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    status = GdipAddPathPolygon(path, ptf, count);

    free(ptf as *mut core::ffi::c_void);

    return status;
}

unsafe extern "C" fn fromfixedpoint(v: FIXED) -> f32 {
    let mut f: f32 = (v.fract as f32) / ((1 as i32) << (core::mem::size_of::<WORD>() * 8)) as f32;
    f += v.value as i32 as f32;
    return f;
}

unsafe extern "C" fn format_string_callback(info: *mut gdip_format_string_info) -> GpStatus {
    let identity: MAT2 = MAT2 {
        eM11: FIXED {
            fract: 0 as WORD,
            value: 1 as SHORT,
        },
        eM12: FIXED {
            fract: 0 as WORD,
            value: 0 as SHORT,
        },
        eM21: FIXED {
            fract: 0 as WORD,
            value: 0 as SHORT,
        },
        eM22: FIXED {
            fract: 0 as WORD,
            value: 1 as SHORT,
        },
    };
    let args: *mut format_string_args = (*info).user_data as *mut format_string_args;
    let mut section: *mut gdip_font_link_section = LIST_ENTRY!(
        list_head(core::ptr::addr_of_mut!((*info).font_link_info.sections)),
        gdip_font_link_section,
        entry
    );
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut oldhfont: HFONT = core::ptr::null_mut();
    let mut section_start: i32 = -1;
    let path: *mut GpPath = (*args).path;
    let mut status: GpStatus = Ok_0;
    let mut x: f32 = (*(*info).rect).X as f32
        + ((*(*info).bounds).X as f32 - (*(*info).rect).X as f32) * (*args).scale;
    let mut y: f32 = (*(*info).rect).Y as f32
        + ((*(*info).bounds).Y as f32 - (*(*info).rect).Y as f32) * (*args).scale;
    let mut i: i32;

    if (*info).underlined_index_count != 0 {
        FIXME!("hotkey underlines not drawn yet\n");
    }

    if y + (*(*info).bounds).Height as f32 * (*args).scale > (*args).maxY {
        (*args).maxY = y + (*(*info).bounds).Height as f32 * (*args).scale;
    }

    i = (*info).index as i32;
    while i < (*info).length + (*info).index {
        let mut gm: GLYPHMETRICS = core::mem::zeroed();
        let mut ph: *mut TTPOLYGONHEADER = core::ptr::null_mut();
        let mut origph: *mut TTPOLYGONHEADER = core::ptr::null_mut();
        let mut start: *mut i8 = core::ptr::null_mut();
        let mut len: DWORD;
        let mut ofs: DWORD = 0 as DWORD;

        while (i as DWORD) >= (*section).end {
            section = LIST_ENTRY!(
                list_next(
                    core::ptr::addr_of_mut!((*info).font_link_info.sections),
                    core::ptr::addr_of_mut!((*section).entry)
                ),
                gdip_font_link_section,
                entry
            );
        }

        if (section_start as DWORD) != (*section).start {
            if !hfont.is_null() {
                SelectObject((*info).hdc, (oldhfont) as *mut c_void);
                DeleteObject((hfont) as *mut c_void);
            }
            get_font_hfont(
                (*info).graphics,
                (*section).font,
                core::ptr::null(),
                core::ptr::addr_of_mut!(hfont),
                core::ptr::null_mut(),
                core::ptr::null()
            );
            oldhfont = SelectObject((*info).hdc, (hfont) as *mut c_void) as HFONT;
            section_start = (*section).start as i32;
        }

        len = GetGlyphOutlineW(
            (*info).hdc,
            *(*info).string.offset(i as isize) as UINT,
            GGO_BEZIER as UINT,
            core::ptr::addr_of_mut!(gm),
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::addr_of!(identity)
        );
        if len == GDI_ERROR as DWORD {
            status = GenericError;
            break;
        }
        ph = calloc(1 as usize, len as usize) as *mut TTPOLYGONHEADER;
        origph = ph;
        start = ph as *mut i8;
        if ph.is_null()
            || lengthen_path(
                path,
                (len as usize).wrapping_div(core::mem::size_of::<POINTFX>() as usize) as INT
            ) == 0
        {
            free(ph as *mut core::ffi::c_void);
            status = OutOfMemory;
            break;
        }
        GetGlyphOutlineW(
            (*info).hdc,
            *(*info).string.offset(i as isize) as UINT,
            GGO_BEZIER as UINT,
            core::ptr::addr_of_mut!(gm),
            len,
            start as LPVOID,
            core::ptr::addr_of!(identity)
        );

        ofs = 0 as DWORD;
        while ofs < len {
            let ofs_start: DWORD = ofs;
            ph = start.offset(ofs as isize) as *mut i8 as *mut TTPOLYGONHEADER;
            *(*path).pathdata.Types.offset((*path).pathdata.Count as isize) =
                PathPointTypeStart as BYTE;
            (*(*path).pathdata.Points.offset((*path).pathdata.Count as isize)).X =
                (x + fromfixedpoint((*ph).pfxStart.x) * (*args).scale) as REAL;
            let fresh22 = (*path).pathdata.Count;
            (*path).pathdata.Count = (*path).pathdata.Count + 1;
            (*(*path).pathdata.Points.offset(fresh22 as isize)).Y = (y + (*args).ascent
                - fromfixedpoint((*ph).pfxStart.y) * (*args).scale) as REAL;

            ofs = ofs.wrapping_add(core::mem::size_of::<TTPOLYGONHEADER>() as DWORD);
            while ofs.wrapping_sub(ofs_start) < (*ph).cb {
                let curve: *mut TTPOLYCURVE = start.offset(ofs as isize) as *mut TTPOLYCURVE;
                let mut j: i32;
                ofs = ofs.wrapping_add(
                    (core::mem::size_of::<TTPOLYCURVE>()).wrapping_add(
                        (((*curve).cpfx as i32 - 1 as i32) as usize)
                            .wrapping_mul(core::mem::size_of::<POINTFX>() as usize),
                    ) as DWORD,
                );

                match (*curve).wType as i32 {
                    t if t == TT_PRIM_LINE as i32 => {
                        j = 0 as i32;
                        while j < (*curve).cpfx as i32 {
                            *(*path).pathdata.Types.offset((*path).pathdata.Count as isize) =
                                PathPointTypeLine as BYTE;
                            (*(*path).pathdata.Points.offset((*path).pathdata.Count as isize)).X =
                                (x + fromfixedpoint(
                                    (*(core::ptr::addr_of_mut!((*curve).apfx) as *mut POINTFX)
                                        .offset(j as isize))
                                    .x,
                                ) * (*args).scale) as REAL;
                            let fresh23 = (*path).pathdata.Count;
                            (*path).pathdata.Count = (*path).pathdata.Count + 1;
                            (*(*path).pathdata.Points.offset(fresh23 as isize)).Y = (y
                                + (*args).ascent
                                - fromfixedpoint(
                                    (*(core::ptr::addr_of_mut!((*curve).apfx) as *mut POINTFX)
                                        .offset(j as isize))
                                    .y,
                                ) * (*args).scale) as REAL;
                            j += 1;
                        }
                    }
                    t if t == TT_PRIM_CSPLINE as i32 => {
                        j = 0 as i32;
                        while j < (*curve).cpfx as i32 {
                            *(*path).pathdata.Types.offset((*path).pathdata.Count as isize) =
                                PathPointTypeBezier as BYTE;
                            (*(*path).pathdata.Points.offset((*path).pathdata.Count as isize)).X =
                                (x + fromfixedpoint(
                                    (*(core::ptr::addr_of_mut!((*curve).apfx) as *mut POINTFX)
                                        .offset(j as isize))
                                    .x,
                                ) * (*args).scale) as REAL;
                            let fresh24 = (*path).pathdata.Count;
                            (*path).pathdata.Count = (*path).pathdata.Count + 1;
                            (*(*path).pathdata.Points.offset(fresh24 as isize)).Y = (y
                                + (*args).ascent
                                - fromfixedpoint(
                                    (*(core::ptr::addr_of_mut!((*curve).apfx) as *mut POINTFX)
                                        .offset(j as isize))
                                    .y,
                                ) * (*args).scale) as REAL;
                            j += 1;
                        }
                    }
                    _ => {
                        ERR!("Unhandled type: %u\n", (*curve).wType as core::ffi::c_int);
                        status = GenericError;
                    }
                }
            }
            let fresh25 = (*path).pathdata.Types.offset(
                ((*path).pathdata.Count - 1) as isize,
            );
            *fresh25 = (*fresh25 as i32 | PathPointTypeCloseSubpath as i32) as BYTE;
        }
        (*path).newfigure = TRUE as BOOL;
        x += gm.gmCellIncX as f32 * (*args).scale;
        y += gm.gmCellIncY as f32 * (*args).scale;

        free(origph as *mut core::ffi::c_void);
        if status != Ok_0 {
            break;
        }
        i += 1;
    }

    if !hfont.is_null() {
        SelectObject((*info).hdc, (oldhfont) as *mut c_void);
        DeleteObject((hfont) as *mut c_void);
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathString(
    path: *mut GpPath,
    string: *const WCHAR,
    length: INT,
    family: *const GpFontFamily,
    style: INT,
    emSize: REAL,
    layoutRect: *const RectF,
    mut format: *const GpStringFormat,
) -> GpStatus {
    let mut font: *mut GpFont = core::ptr::null_mut();
    let mut status: GpStatus = Ok_0;
    let mut lfw: LOGFONTW = core::mem::zeroed();
    let mut hfont: HANDLE = core::ptr::null_mut();
    let mut dc: HDC = core::ptr::null_mut();
    let mut graphics: *mut GpGraphics = core::ptr::null_mut();
    let mut backup: *mut GpPath = core::ptr::null_mut();
    let mut args: format_string_args = core::mem::zeroed();
    let mut i: INT = 0;
    let mut native_height: UINT16 = 0;
    let mut scaled_layout_rect: RectF = core::mem::zeroed();
    let mut textmetric: TEXTMETRICW = core::mem::zeroed();

    TRACE!(
        "(%p, %s, %d, %p, %d, %f, %p, %p)\n",
        path,
        debugstr_w(string),
        length,
        family,
        style,
        (emSize) as f64,
        layoutRect,
        format
    );

    if path.is_null() || string.is_null() || family.is_null() || emSize == 0.0 || layoutRect.is_null() {
        return InvalidParameter;
    }

    if format.is_null() {
        format = core::ptr::addr_of!(default_drawstring_format) as *const GpStringFormat;
    }

    status = GdipGetEmHeight(family, style, core::ptr::addr_of_mut!(native_height));
    if status != Ok_0 {
        return status;
    }

    scaled_layout_rect.X = (*layoutRect).X;
    scaled_layout_rect.Y = (*layoutRect).Y;
    scaled_layout_rect.Width = (*layoutRect).Width * native_height as INT as REAL / emSize;
    scaled_layout_rect.Height = (*layoutRect).Height * native_height as INT as REAL / emSize;

    status = GdipClonePath(path, core::ptr::addr_of_mut!(backup));
    if status != Ok_0 {
        return status;
    }

    dc = CreateCompatibleDC(core::ptr::null_mut());
    status = GdipCreateFromHDC(dc, core::ptr::addr_of_mut!(graphics));
    if status != Ok_0 {
        DeleteDC(dc);
        GdipDeletePath(backup);
        return status;
    }

    status = GdipCreateFont(
        family,
        native_height as REAL,
        style,
        UnitPixel,
        core::ptr::addr_of_mut!(font),
    );
    if status != Ok_0 {
        GdipDeleteGraphics(graphics);
        DeleteDC(dc);
        GdipDeletePath(backup);
        return status;
    }

    get_log_fontW(font, graphics, core::ptr::addr_of_mut!(lfw));

    hfont = CreateFontIndirectW(core::ptr::addr_of_mut!(lfw)) as HANDLE;
    if hfont.is_null() {
        WARN!("Failed to create font\n");
        DeleteDC(dc);
        GdipDeletePath(backup);
        GdipDeleteFont(font);
        return GenericError;
    }

    SelectObject(dc, hfont as HGDIOBJ);

    GetTextMetricsW(dc, core::ptr::addr_of_mut!(textmetric));

    args.path = path;
    args.maxY = 0.0;
    args.scale = (emSize / native_height as INT as REAL) as f32;
    args.ascent = textmetric.tmAscent as f32 * args.scale;
    status = gdip_format_string(
        graphics,
        dc,
        string,
        length,
        font,
        core::ptr::addr_of_mut!(scaled_layout_rect),
        format,
        TRUE,
        Some(format_string_callback),
        core::ptr::addr_of_mut!(args) as *mut core::ffi::c_void,
    );

    DeleteDC(dc);
    DeleteObject(hfont as HGDIOBJ);
    GdipDeleteFont(font);
    GdipDeleteGraphics(graphics);

    if status != Ok_0 {
        /* free backup */
        free((*path).pathdata.Points as *mut core::ffi::c_void);
        free((*path).pathdata.Types as *mut core::ffi::c_void);
        *path = *backup;
        free(backup as *mut core::ffi::c_void);
        return status;
    }

    if (*format).line_align == StringAlignmentCenter as _
        && ((*layoutRect).Y as f32 + args.maxY) < (*layoutRect).Height
    {
        let mut inc: f32 = (*layoutRect).Height as f32 + (*layoutRect).Y as f32 - args.maxY;
        inc /= 2.0;
        i = (*backup).pathdata.Count as INT;
        while i < (*path).pathdata.Count {
            (*(*path).pathdata.Points.offset(i as isize)).Y += inc;
            i += 1;
        }
    } else if (*format).line_align == StringAlignmentFar as _ {
        let inc_0: f32 = (*layoutRect).Height as f32 + (*layoutRect).Y as f32 - args.maxY;
        i = (*backup).pathdata.Count as INT;
        while i < (*path).pathdata.Count {
            (*(*path).pathdata.Points.offset(i as isize)).Y += inc_0;
            i += 1;
        }
    }

    GdipDeletePath(backup);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathStringI(
    path: *mut GpPath,
    string: *const WCHAR,
    length: INT,
    family: *const GpFontFamily,
    style: INT,
    emSize: REAL,
    layoutRect: *const Rect,
    format: *const GpStringFormat,
) -> GpStatus {
    let mut rect: RectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    if layoutRect.is_null() {
        return InvalidParameter;
    }
    set_rect(
        core::ptr::addr_of_mut!(rect),
        (*layoutRect).X as REAL,
        (*layoutRect).Y as REAL,
        (*layoutRect).Width as REAL,
        (*layoutRect).Height as REAL,
    );
    return GdipAddPathString(
        path,
        string,
        length,
        family,
        style,
        emSize,
        core::ptr::addr_of_mut!(rect),
        format,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipClonePath(path: *mut GpPath, clone: *mut *mut GpPath) -> GpStatus {
    if path.is_null() || clone.is_null() {
        return InvalidParameter;
    }

    if (*path).pathdata.Count != 0 {
        return GdipCreatePath2(
            (*path).pathdata.Points,
            (*path).pathdata.Types,
            (*path).pathdata.Count,
            (*path).fill,
            clone,
        );
    } else {
        *clone = calloc(1 as usize, core::mem::size_of::<GpPath>() as usize) as *mut GpPath;
        if (*clone).is_null() {
            return OutOfMemory;
        }
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipClosePathFigure(path: *mut GpPath) -> GpStatus {
    if path.is_null() {
        return InvalidParameter;
    }

    if (*path).pathdata.Count > 0 {
        let fresh17 = (*path).pathdata.Types.offset(
            ((*path).pathdata.Count - 1) as isize,
        );
        *fresh17 = (*fresh17 as i32 | PathPointTypeCloseSubpath as i32) as BYTE;
        (*path).newfigure = TRUE;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipClosePathFigures(path: *mut GpPath) -> GpStatus {
    let mut i: INT;

    if path.is_null() {
        return InvalidParameter;
    }

    i = 1 as INT;
    while i < (*path).pathdata.Count {
        if *(*path).pathdata.Types.offset(i as isize) as i32 == PathPointTypeStart as i32 {
            let p: *mut BYTE = (*path).pathdata.Types.offset((i - 1 as INT) as isize);
            *p = (*p as i32 | PathPointTypeCloseSubpath as i32) as BYTE;
        }
        i += 1;
    }

    (*path).newfigure = TRUE as BOOL;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePath(fill: GpFillMode, path: *mut *mut GpPath) -> GpStatus {
    if path.is_null() {
        return InvalidParameter;
    }
    *path = calloc(1, core::mem::size_of::<GpPath>()) as *mut GpPath;
    if (*path).is_null() {
        return OutOfMemory;
    }
    (**path).fill = fill;
    (**path).newfigure = TRUE;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePath2(
    points: *const GpPointF,
    types: *const BYTE,
    mut count: INT,
    fill: GpFillMode,
    path: *mut *mut GpPath,
) -> GpStatus {
    let mut i: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p, %p, %d, %d, %p)\n", points, types, count, fill as ::core::ffi::c_uint, path);

    if points.is_null() || types.is_null() || path.is_null() {
        return InvalidParameter;
    }

    if count <= 0 {
        *path = core::ptr::null_mut();
        return OutOfMemory;
    }

    *path = calloc(1 as size_t, core::mem::size_of::<GpPath>() as size_t) as *mut GpPath;
    if (*path).is_null() {
        return OutOfMemory;
    }

    if count > 1
        && (*types.offset((count - 1) as isize) as ::core::ffi::c_int
            & PathPointTypePathTypeMask as ::core::ffi::c_int)
            == PathPointTypeStart as ::core::ffi::c_int
    {
        count = 0 as INT;
    }

    i = 1;
    while i < count {
        if (*types.offset(i as isize) as ::core::ffi::c_int
            & PathPointTypePathTypeMask as ::core::ffi::c_int)
            == PathPointTypeBezier as ::core::ffi::c_int
        {
            if (i + 2) < count
                && (*types.offset((i + 1) as isize) as ::core::ffi::c_int
                    & PathPointTypePathTypeMask as ::core::ffi::c_int)
                    == PathPointTypeBezier as ::core::ffi::c_int
                && (*types.offset((i + 2) as isize) as ::core::ffi::c_int
                    & PathPointTypePathTypeMask as ::core::ffi::c_int)
                    == PathPointTypeBezier as ::core::ffi::c_int
            {
                i += 2;
            } else {
                count = 0 as INT;
                break;
            }
        }
        i += 1;
    }

    (**path).pathdata.Points = malloc(
        (count as size_t).wrapping_mul(core::mem::size_of::<PointF>() as size_t),
    ) as *mut PointF;
    (**path).pathdata.Types = malloc(count as size_t) as *mut BYTE;

    if (**path).pathdata.Points.is_null() || (**path).pathdata.Types.is_null() {
        free((**path).pathdata.Points as *mut ::core::ffi::c_void);
        free((**path).pathdata.Types as *mut ::core::ffi::c_void);
        free(*path as *mut ::core::ffi::c_void);
        return OutOfMemory;
    }

    memcpy(
        (**path).pathdata.Points as *mut ::core::ffi::c_void,
        points as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(core::mem::size_of::<PointF>() as size_t),
    );
    memcpy(
        (**path).pathdata.Types as *mut ::core::ffi::c_void,
        types as *const ::core::ffi::c_void,
        count as size_t,
    );
    if count > 0 {
        *(**path).pathdata.Types.offset(0 as isize) =
            PathPointTypeStart as BYTE;
    }
    (**path).pathdata.Count = count;
    (**path).datalen = count;

    (**path).fill = fill;
    (**path).newfigure = TRUE as BOOL;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePath2I(
    points: *const GpPoint,
    types: *const BYTE,
    count: INT,
    fill: GpFillMode,
    path: *mut *mut GpPath,
) -> GpStatus {
    let mut ptF: *mut GpPointF;
    let mut ret: GpStatus;
    let mut i: INT;

    ptF = malloc(core::mem::size_of::<GpPointF>().wrapping_mul(count as usize)) as *mut GpPointF;

    i = 0;
    while i < count {
        (*ptF.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptF.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipCreatePath2(ptF, types, count, fill, path);

    free(ptF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeletePath(mut path: *mut GpPath) -> GpStatus {
    WINE_TRACE!("(%p)\n", path);
    if path.is_null() {
        return InvalidParameter;
    }
    free((*path).pathdata.Points as *mut ::core::ffi::c_void);
    free((*path).pathdata.Types as *mut ::core::ffi::c_void);
    free(path as *mut ::core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFlattenPath(
    path: *mut GpPath,
    matrix: *mut GpMatrix,
    flatness: REAL,
) -> GpStatus {
    let mut list: *mut path_list_node_t = core::ptr::null_mut::<path_list_node_t>();
    let mut node: *mut path_list_node_t = core::ptr::null_mut::<path_list_node_t>();
    let mut pt: GpPointF = GpPointF { X: 0.0, Y: 0.0 };
    let mut i: INT = 1;
    let mut startidx: INT = 0;
    let mut stat: GpStatus;

    TRACE!("(%p, %p, %.2f)\n", path, matrix, (flatness) as f64);

    if path.is_null() {
        return InvalidParameter;
    }

    if (*path).pathdata.Count == 0 {
        return Ok_0;
    }

    stat = GdipTransformPath(path, matrix);
    if stat != Ok_0 {
        return stat;
    }

    pt = *(*path).pathdata.Points.offset(0 as isize);
    if init_path_list(core::ptr::addr_of_mut!(list), pt.X, pt.Y) == 0 {
        return OutOfMemory;
    }

    node = list;

    'memout: {
        while i < (*path).pathdata.Count {
            let mut type_: BYTE = ((*(*path).pathdata.Types.offset(i as isize)) as INT
                & PathPointTypePathTypeMask as INT) as BYTE;
            let mut start: *mut path_list_node_t = core::ptr::null_mut::<path_list_node_t>();

            pt = *(*path).pathdata.Points.offset(i as isize);

            /* save last start point index */
            if type_ as INT == PathPointTypeStart as INT {
                startidx = i;
            }

            /* always add line points and start points */
            if (type_ as INT == PathPointTypeStart as INT)
                || (type_ as INT == PathPointTypeLine as INT)
            {
                if add_path_list_node(
                    node,
                    pt.X,
                    pt.Y,
                    (*(*path).pathdata.Types.offset(i as isize)) as BOOL,
                ).is_null()
                {
                    break 'memout;
                }

                node = (*node).next;
                i += 1;
                continue;
            }

            /* Bezier curve */

            /* test for closed figure */
            if ((*(*path).pathdata.Types.offset((i + 1) as isize)) as INT
                & PathPointTypeCloseSubpath as INT)
                != 0
            {
                pt = *(*path).pathdata.Points.offset(startidx as isize);
                i += 1;
            } else {
                i += 2;
                pt = *(*path).pathdata.Points.offset(i as isize);
            }

            start = node;
            /* add Bezier end point */
            type_ = (((*(*path).pathdata.Types.offset(i as isize)) as INT
                & !(PathPointTypePathTypeMask as INT))
                | PathPointTypeLine as INT) as BYTE;
            if add_path_list_node(node, pt.X, pt.Y, type_ as BOOL).is_null() {
                break 'memout;
            }
            node = (*node).next;

            /* flatten curve */
            if flatten_bezier(
                start,
                (*(*path).pathdata.Points.offset((i - 2) as isize)).X,
                (*(*path).pathdata.Points.offset((i - 2) as isize)).Y,
                (*(*path).pathdata.Points.offset((i - 1) as isize)).X,
                (*(*path).pathdata.Points.offset((i - 1) as isize)).Y,
                node,
                flatness,
            ) == 0
            {
                break 'memout;
            }

            i += 1;
        }/* while */

        if path_list_to_path(list, path) == 0 {
            break 'memout;
        }
        free_path_list(list);
        return Ok_0;
    }

    free_path_list(list);
    return OutOfMemory;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathData(path: *mut GpPath, pathData: *mut GpPathData) -> GpStatus {
    if path.is_null() || pathData.is_null() {
        return InvalidParameter;
    }
    memcpy(
        (*pathData).Points as *mut core::ffi::c_void,
        (*path).pathdata.Points as *const core::ffi::c_void,
        core::mem::size_of::<PointF>().wrapping_mul((*pathData).Count as usize),
    );
    memcpy(
        (*pathData).Types as *mut core::ffi::c_void,
        (*path).pathdata.Types as *const core::ffi::c_void,
        (*pathData).Count as usize,
    );
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathFillMode(
    mut path: *mut GpPath,
    mut fillmode: *mut GpFillMode,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", path, fillmode);
    if path.is_null() || fillmode.is_null() {
        return InvalidParameter;
    }
    *fillmode = (*path).fill;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathLastPoint(
    mut path: *mut GpPath,
    mut lastPoint: *mut GpPointF,
) -> GpStatus {
    let mut count: INT = 0;

    if path.is_null() || lastPoint.is_null() {
        return InvalidParameter;
    }

    count = (*path).pathdata.Count;
    if count > 0 {
        *lastPoint = *(*path)
            .pathdata
            .Points
            .offset((count - 1) as isize);
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathPoints(
    path: *mut GpPath,
    points: *mut GpPointF,
    count: INT,
) -> GpStatus {
    if path.is_null() {
        return InvalidParameter;
    }

    if count < (*path).pathdata.Count {
        return InsufficientBuffer;
    }

    memcpy(
        points as *mut core::ffi::c_void,
        (*path).pathdata.Points as *const core::ffi::c_void,
        ((*path).pathdata.Count as usize).wrapping_mul(core::mem::size_of::<GpPointF>()),
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathPointsI(
    mut path: *mut GpPath,
    mut points: *mut GpPoint,
    mut count: INT,
) -> GpStatus {
    let mut ret: GpStatus = Ok_0;
    let mut ptf: *mut GpPointF = core::ptr::null_mut::<GpPointF>();
    let mut i: INT = 0;
    WINE_TRACE!("(%p, %p, %d)\n", path, points, count);
    if count <= 0 {
        return InvalidParameter;
    }
    ptf = malloc(
        (core::mem::size_of::<GpPointF>() as usize).wrapping_mul(count as usize),
    ) as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }
    ret = GdipGetPathPoints(path, ptf, count);
    if ret as u32 == Ok_0 as u32 {
        i = 0 as INT;
        while i < count {
            (*points.offset(i as isize)).X = gdip_round((*ptf.offset(i as isize)).X);
            (*points.offset(i as isize)).Y = gdip_round((*ptf.offset(i as isize)).Y);
            i += 1;
        }
    }
    free(ptf as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathTypes(
    mut path: *mut GpPath,
    mut types: *mut BYTE,
    mut count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %d)\n", path, types, count);
    if path.is_null() {
        return InvalidParameter;
    }
    if count < (*path).pathdata.Count {
        return InsufficientBuffer;
    }
    memcpy(
        types as *mut ::core::ffi::c_void,
        (*path).pathdata.Types as *const ::core::ffi::c_void,
        (*path).pathdata.Count as usize,
    );
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathWorldBounds(
    path: *mut GpPath,
    bounds: *mut GpRectF,
    matrix: *const GpMatrix,
    pen: *const GpPen,
) -> GpStatus {
    let mut points: *mut GpPointF = core::ptr::null_mut();
    let mut temp_pts: [GpPointF; 4] = core::mem::zeroed();
    let mut count: INT = 0;
    let mut i: INT = 0;
    let mut path_width: REAL = 1.0;
    let mut width: REAL = 0.0;
    let mut height: REAL = 0.0;
    let mut temp: REAL = 0.0;
    let mut low_x: REAL = 0.0;
    let mut low_y: REAL = 0.0;
    let mut high_x: REAL = 0.0;
    let mut high_y: REAL = 0.0;

    /* Matrix and pen can be null. */
    if path.is_null() || bounds.is_null() {
        return InvalidParameter;
    }

    /* If path is empty just return. */
    count = (*path).pathdata.Count;
    if count == 0 {
        (*bounds).Height = 0.0;
        (*bounds).Width = (*bounds).Height;
        (*bounds).Y = (*bounds).Width;
        (*bounds).X = (*bounds).Y;
        return Ok_0;
    }

    points = (*path).pathdata.Points as *mut GpPointF;

    high_x = (*points.add(0 as usize)).X;
    low_x = high_x;
    high_y = (*points.add(0 as usize)).Y;
    low_y = high_y;

    i = 1;
    while i < count {
        low_x = min!(low_x, (*points.add(i as usize)).X);
        low_y = min!(low_y, (*points.add(i as usize)).Y);
        high_x = max!(high_x, (*points.add(i as usize)).X);
        high_y = max!(high_y, (*points.add(i as usize)).Y);
        i += 1;
    }

    width = high_x - low_x;
    height = high_y - low_y;

    /* This looks unusual but it's the only way I can imitate windows. */
    if !matrix.is_null() {
        temp_pts[0 as usize].X = low_x;
        temp_pts[0 as usize].Y = low_y;
        temp_pts[1 as usize].X = low_x;
        temp_pts[1 as usize].Y = high_y;
        temp_pts[2 as usize].X = high_x;
        temp_pts[2 as usize].Y = high_y;
        temp_pts[3 as usize].X = high_x;
        temp_pts[3 as usize].Y = low_y;

        GdipTransformMatrixPoints(
            matrix as *mut GpMatrix,
            temp_pts.as_mut_ptr(),
            4,
        );
        low_x = temp_pts[0 as usize].X;
        low_y = temp_pts[0 as usize].Y;

        i = 1;
        while i < 4 {
            low_x = min!(low_x, temp_pts[i as usize].X);
            low_y = min!(low_y, temp_pts[i as usize].Y);
            i += 1;
        }

        temp = width;
        width = (height as f64
            * fabs((*matrix).matrix[2 as usize] as f64)
            + width as f64
                * fabs((*matrix).matrix[0 as usize] as f64))
            as REAL;
        height = (height as f64
            * fabs((*matrix).matrix[3 as usize] as f64)
            + temp as f64
                * fabs((*matrix).matrix[1 as usize] as f64))
            as REAL;
    }

    if !pen.is_null() {
        path_width = ((*pen).width as f64 / 2.0) as REAL;

        if count > 2 {
            path_width = max!(
                path_width as f64,
                ((*pen).width as f64 * (*pen).miterlimit as f64 / 2.0),
            ) as REAL;
        }
        /* FIXME: this should probably also check for the startcap */
        if ((*pen).endcap as u32 & (LineCapNoAnchor as u32)) != 0 {
            path_width = max!(path_width as f64, (*pen).width as f64 * 2.2) as REAL;
        }

        low_x -= path_width;
        low_y -= path_width;
        width = (width as f64 + 2.0 * path_width as f64) as REAL;
        height = (height as f64 + 2.0 * path_width as f64) as REAL;
    }

    (*bounds).X = low_x;
    (*bounds).Y = low_y;
    (*bounds).Width = width;
    (*bounds).Height = height;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathWorldBoundsI(
    path: *mut GpPath,
    bounds: *mut GpRect,
    matrix: *const GpMatrix,
    pen: *const GpPen,
) -> GpStatus {
    let mut ret: GpStatus = Ok_0;
    let mut boundsF: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };

    ret = GdipGetPathWorldBounds(path, core::ptr::addr_of_mut!(boundsF), matrix, pen);

    if ret == Ok_0 {
        (*bounds).X = gdip_round(boundsF.X);
        (*bounds).Y = gdip_round(boundsF.Y);
        (*bounds).Width = gdip_round(boundsF.Width);
        (*bounds).Height = gdip_round(boundsF.Height);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPointCount(path: *mut GpPath, count: *mut INT) -> GpStatus {
    TRACE!("(%p, %p)\n", path, count);

    if path.is_null() {
        return InvalidParameter;
    }

    *count = (*path).pathdata.Count;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipReversePath(path: *mut GpPath) -> GpStatus {
    let mut i: INT = 0;
    let mut count: INT = 0;
    let mut start: INT = 0; /* position in reversed path */
    let mut revpath: GpPathData = core::mem::zeroed();

    if path.is_null() {
        return InvalidParameter;
    }

    count = (*path).pathdata.Count;

    if count == 0 {
        return Ok_0;
    }

    revpath.Points = calloc(count as usize, core::mem::size_of::<GpPointF>() as usize) as *mut GpPointF;
    revpath.Types = calloc(count as usize, core::mem::size_of::<BYTE>() as usize) as *mut BYTE;
    revpath.Count = count;
    if revpath.Points.is_null() || revpath.Types.is_null() {
        free(revpath.Points as *mut core::ffi::c_void);
        free(revpath.Types as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        /* find next start point */
        if (*(*path).pathdata.Types.offset((count - i - 1) as isize)) as INT
            == PathPointTypeStart as INT
        {
            let mut j: INT = 0;
            j = start;
            while j <= i {
                *revpath.Points.offset(j as isize) =
                    *(*path).pathdata.Points.offset((count - j - 1) as isize);
                *revpath.Types.offset(j as isize) =
                    *(*path).pathdata.Types.offset((count - j - 1) as isize);
                j += 1;
            }
            /* mark start point */
            *revpath.Types.offset(start as isize) = PathPointTypeStart as BYTE;
            /* set 'figure' endpoint type */
            if i - start > 1 {
                *revpath.Types.offset(i as isize) = (((*(*path).pathdata.Types.offset(
                    (count - start - 1) as isize,
                )) as INT)
                    & !(PathPointTypePathTypeMask as INT)) as BYTE;
                let fresh = &mut *revpath.Types.offset(i as isize);
                *fresh = ((*fresh as INT)
                    | (*revpath.Types.offset((i - 1) as isize)) as INT)
                    as BYTE;
            } else {
                *revpath.Types.offset(i as isize) = *(*path).pathdata.Types.offset(start as isize);
            }

            start = i + 1;
        }
        i += 1;
    }

    memcpy(
        (*path).pathdata.Points as *mut core::ffi::c_void,
        revpath.Points as *const core::ffi::c_void,
        core::mem::size_of::<GpPointF>() * (count as usize),
    );
    memcpy(
        (*path).pathdata.Types as *mut core::ffi::c_void,
        revpath.Types as *const core::ffi::c_void,
        core::mem::size_of::<BYTE>() * (count as usize),
    );

    free(revpath.Points as *mut core::ffi::c_void);
    free(revpath.Types as *mut core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsOutlineVisiblePathPointI(
    path: *mut GpPath,
    x: INT,
    y: INT,
    pen: *mut GpPen,
    graphics: *mut GpGraphics,
    result: *mut BOOL,
) -> GpStatus {
    // TRACE("(%p, %d, %d, %p, %p, %p)\n", path, x, y, pen, graphics, result);
    GdipIsOutlineVisiblePathPoint(path, x as REAL, y as REAL, pen, graphics, result)
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsOutlineVisiblePathPoint(
    path: *mut GpPath,
    x: REAL,
    y: REAL,
    pen: *mut GpPen,
    graphics: *mut GpGraphics,
    result: *mut BOOL,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut wide_path: *mut GpPath = core::ptr::null_mut();
    let mut pt: GpPointF = GpPointF { X: x, Y: y };
    let mut transform: *mut GpMatrix = core::ptr::null_mut();

    if path.is_null() || pen.is_null() {
        return InvalidParameter;
    }

    stat = GdipClonePath(path, core::ptr::addr_of_mut!(wide_path));

    if stat != Ok_0 {
        return stat;
    }

    if (*pen).unit == UnitPixel && !graphics.is_null() {
        stat = GdipCreateMatrix(core::ptr::addr_of_mut!(transform));

        if stat == Ok_0 {
            stat = get_graphics_transform(
                graphics,
                CoordinateSpaceDevice,
                CoordinateSpaceWorld,
                transform,
            );
        }
        if stat == Ok_0 {
            GdipTransformMatrixPoints(transform, core::ptr::addr_of_mut!(pt), 1);
        }
    }

    if stat == Ok_0 {
        stat = GdipWidenPath(wide_path, pen, transform, 0.25f32);
    }

    if stat == Ok_0 {
        stat = GdipIsVisiblePathPoint(wide_path, pt.X, pt.Y, graphics, result);
    }

    GdipDeleteMatrix(transform);

    GdipDeletePath(wide_path);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisiblePathPointI(
    path: *mut GpPath,
    x: INT,
    y: INT,
    graphics: *mut GpGraphics,
    result: *mut BOOL,
) -> GpStatus {
    // TRACE("(%p, %d, %d, %p, %p)\n", path, x, y, graphics, result);
    GdipIsVisiblePathPoint(path, x as REAL, y as REAL, graphics, result)
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisiblePathPoint(path: *mut GpPath, x: REAL, y: REAL, graphics: *mut GpGraphics, result: *mut BOOL) -> GpStatus {
    let mut region: *mut GpRegion = core::ptr::null_mut();
    let mut hrgn: HRGN = core::ptr::null_mut();
    let mut status: GpStatus;

    if path.is_null() || result.is_null() {
        return InvalidParameter;
    }

    status = GdipCreateRegionPath(path, core::ptr::addr_of_mut!(region));
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return status;
    }

    status = GdipGetRegionHRgn(region, core::ptr::null_mut(), core::ptr::addr_of_mut!(hrgn));
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        GdipDeleteRegion(region);
        return status;
    }

    *result = PtInRegion(
        hrgn,
        gdip_round(x) as ::core::ffi::c_int,
        gdip_round(y) as ::core::ffi::c_int,
    );

    DeleteObject(hrgn as HGDIOBJ);
    GdipDeleteRegion(region);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipStartPathFigure(path: *mut GpPath) -> GpStatus {
    if path.is_null() {
        return InvalidParameter;
    }

    (*path).newfigure = TRUE;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetPath(path: *mut GpPath) -> GpStatus {
    if path.is_null() {
        return InvalidParameter;
    }
    (*path).pathdata.Count = 0;
    (*path).newfigure = TRUE;
    (*path).fill = FillModeAlternate;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathFillMode(mut path: *mut GpPath, mut fill: GpFillMode) -> GpStatus {
    TRACE!("(%p, %d)\n", path, fill);
    if path.is_null() {
        return InvalidParameter;
    }
    (*path).fill = fill;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTransformPath(path: *mut GpPath, matrix: *mut GpMatrix) -> GpStatus {
    if path.is_null() {
        return InvalidParameter;
    }

    if (*path).pathdata.Count == 0 || matrix.is_null() {
        return Ok_0;
    }

    return GdipTransformMatrixPoints(
        matrix,
        (*path).pathdata.Points as *mut GpPointF,
        (*path).pathdata.Count,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipWarpPath(
    path: *mut GpPath,
    matrix: *mut GpMatrix,
    points: *const GpPointF,
    count: INT,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    warpmode: WarpMode,
    flatness: REAL,
) -> GpStatus {
    WINE_FIXME!("(%p,%s,%p,%i,%0.2f,%0.2f,%0.2f,%0.2f,%i,%0.2f)\n", path, debugstr_matrix(matrix), points, count, x as core::ffi::c_double, y as core::ffi::c_double, width as core::ffi::c_double, height as core::ffi::c_double, warpmode as core::ffi::c_uint, flatness as core::ffi::c_double);
    return NotImplemented;
}

unsafe extern "C" fn add_bevel_point(endpoint: *const GpPointF, nextpoint: *const GpPointF, pen_width: REAL, right_side: ::core::ffi::c_int, last_point: *mut *mut path_list_node_t) {
    let mut segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
    let mut segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
    let mut segment_length: REAL = hypotf(segment_dy, segment_dx) as REAL;
    let mut distance: REAL = pen_width / 2.0;
    let mut bevel_dx: REAL;
    let mut bevel_dy: REAL;

    if segment_length == 0.0 {
        *last_point = add_path_list_node(*last_point, (*endpoint).X,
            (*endpoint).Y, PathPointTypeLine as ::core::ffi::c_int as BOOL);
        return;
    }

    if right_side != 0 {
        bevel_dx = -distance * segment_dy / segment_length;
        bevel_dy = distance * segment_dx / segment_length;
    } else {
        bevel_dx = distance * segment_dy / segment_length;
        bevel_dy = -distance * segment_dx / segment_length;
    }

    *last_point = add_path_list_node(*last_point, (*endpoint).X + bevel_dx,
        (*endpoint).Y + bevel_dy, PathPointTypeLine as ::core::ffi::c_int as BOOL);
}

unsafe extern "C" fn widen_joint(
    p1: *const GpPointF,
    p2: *const GpPointF,
    p3: *const GpPointF,
    pen: *mut GpPen,
    pen_width: REAL,
    last_point: *mut *mut path_list_node_t,
) {
    let mut fall_to_bevel: bool = true;
    match (*pen).join as ::core::ffi::c_uint {
        0 | 3 => {
            if ((*p2).X - (*p1).X) * ((*p3).Y - (*p1).Y) > ((*p2).Y - (*p1).Y) * ((*p3).X - (*p1).X)
            {
                let distance: f32 = (pen_width as f64 / 2.0f64) as f32;
                let length_0: f32 = hypotf(
                    (*p2).X as f32 - (*p1).X as f32,
                    (*p2).Y as f32 - (*p1).Y as f32,
                );
                let length_1: f32 = hypotf(
                    (*p3).X as f32 - (*p2).X as f32,
                    (*p3).Y as f32 - (*p2).Y as f32,
                );
                let dx0: f32 = distance * ((*p2).X as f32 - (*p1).X as f32) / length_0;
                let dy0: f32 = distance * ((*p2).Y as f32 - (*p1).Y as f32) / length_0;
                let dx1: f32 = distance * ((*p3).X as f32 - (*p2).X as f32) / length_1;
                let dy1: f32 = distance * ((*p3).Y as f32 - (*p2).Y as f32) / length_1;
                let det: f32 = dy0 * dx1 - dx0 * dy1;
                let dx: f32 = (dx0 * dx1 * (dx0 - dx1) + dy0 * dy0 * dx1 - dy1 * dy1 * dx0) / det;
                let dy: f32 = (dy0 * dy1 * (dy0 - dy1) + dx0 * dx0 * dy1 - dx1 * dx1 * dy0) / det;
                if dx * dx + dy * dy
                    < (*pen).miterlimit as f32
                        * (*pen).miterlimit as f32
                        * distance
                        * distance
                {
                    *last_point = add_path_list_node(
                        *last_point,
                        (*p2).X + dx as REAL,
                        (*p2).Y + dy as REAL,
                        PathPointTypeLine as BOOL,
                    );
                    fall_to_bevel = false;
                } else {
                    if (*pen).join as ::core::ffi::c_uint
                        == LineJoinMiter as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        static mut once: ::core::ffi::c_int = 0;
                        let fresh28 = once;
                        once = once + 1;
                        if fresh28 == 0 {
                            FIXME!("should add a clipped corner\n");
                        }
                    }
                }
            }
        }
        1 | _ => {}
    }
    if fall_to_bevel {
        add_bevel_point(p2, p1, pen_width, 1, last_point);
        add_bevel_point(p2, p3, pen_width, 0, last_point);
    }
}

unsafe extern "C" fn widen_cap(endpoint: *const GpPointF, nextpoint: *const GpPointF, pen_width: REAL, cap: GpLineCap, custom_cap: *mut GpCustomLineCap, add_first_points: ::core::ffi::c_int, add_last_point: ::core::ffi::c_int, last_point: *mut *mut path_list_node_t) {
    match cap {
        LineCapSquare | LineCapCustom | LineCapArrowAnchor => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(segment_dy as ::core::ffi::c_float, segment_dx as ::core::ffi::c_float) as REAL;
            let distance: REAL = (pen_width as ::core::ffi::c_double / 2.0f64) as REAL;
            let mut bevel_dx: REAL;
            let mut bevel_dy: REAL;
            let mut extend_dx: REAL;
            let mut extend_dy: REAL;

            extend_dx = distance * segment_dx / segment_length;
            extend_dy = distance * segment_dy / segment_length;

            bevel_dx = -extend_dy;
            bevel_dy = extend_dx;

            if cap == LineCapCustom {
                extend_dx = (-2.0f64 * (*custom_cap).inset as ::core::ffi::c_double * extend_dx as ::core::ffi::c_double) as REAL;
                extend_dy = (-2.0f64 * (*custom_cap).inset as ::core::ffi::c_double * extend_dy as ::core::ffi::c_double) as REAL;
            } else if cap == LineCapArrowAnchor {
                extend_dx = (-3.0f64 * extend_dx as ::core::ffi::c_double) as REAL;
                extend_dy = (-3.0f64 * extend_dy as ::core::ffi::c_double) as REAL;
            }

            if add_first_points != 0 {
                *last_point = add_path_list_node(*last_point, (*endpoint).X - extend_dx + bevel_dx,
                    (*endpoint).Y - extend_dy + bevel_dy, PathPointTypeLine as ::core::ffi::c_int as BOOL);
            }

            if add_last_point != 0 {
                *last_point = add_path_list_node(*last_point, (*endpoint).X - extend_dx - bevel_dx,
                    (*endpoint).Y - extend_dy - bevel_dy, PathPointTypeLine as ::core::ffi::c_int as BOOL);
            }
            // C break: ends the switch arm; a Rust match arm that falls through continues after the match, the same place.
        }
        LineCapRound => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(segment_dy as ::core::ffi::c_float, segment_dx as ::core::ffi::c_float) as REAL;
            let distance: REAL = (pen_width as ::core::ffi::c_double / 2.0f64) as REAL;
            let mut dx: REAL;
            let mut dy: REAL;
            let mut dx2: REAL;
            let mut dy2: REAL;
            let control_point_distance: REAL = 0.5522847498307935;

            if add_first_points != 0 {
                dx = -distance * segment_dx / segment_length;
                dy = -distance * segment_dy / segment_length;

                dx2 = dx * control_point_distance;
                dy2 = dy * control_point_distance;

                /* first 90-degree arc */
                *last_point = add_path_list_node(*last_point, (*endpoint).X + dy,
                    (*endpoint).Y - dx, PathPointTypeLine as ::core::ffi::c_int as BOOL);

                *last_point = add_path_list_node(*last_point, (*endpoint).X + dy + dx2,
                    (*endpoint).Y - dx + dy2, PathPointTypeBezier as ::core::ffi::c_int as BOOL);

                *last_point = add_path_list_node(*last_point, (*endpoint).X + dx + dy2,
                    (*endpoint).Y + dy - dx2, PathPointTypeBezier as ::core::ffi::c_int as BOOL);

                /* midpoint */
                *last_point = add_path_list_node(*last_point, (*endpoint).X + dx,
                    (*endpoint).Y + dy, PathPointTypeBezier as ::core::ffi::c_int as BOOL);

                /* second 90-degree arc */
                *last_point = add_path_list_node(*last_point, (*endpoint).X + dx - dy2,
                    (*endpoint).Y + dy + dx2, PathPointTypeBezier as ::core::ffi::c_int as BOOL);

                *last_point = add_path_list_node(*last_point, (*endpoint).X - dy + dx2,
                    (*endpoint).Y + dx + dy2, PathPointTypeBezier as ::core::ffi::c_int as BOOL);

                *last_point = add_path_list_node(*last_point, (*endpoint).X - dy,
                    (*endpoint).Y + dx, PathPointTypeBezier as ::core::ffi::c_int as BOOL);
            } else if add_last_point != 0 {
                add_bevel_point(endpoint, nextpoint, pen_width, 0, last_point);
            }
            // C break: ends the switch arm; a Rust match arm that falls through continues after the match, the same place.
        }
        LineCapTriangle => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(segment_dy as ::core::ffi::c_float, segment_dx as ::core::ffi::c_float) as REAL;
            let distance: REAL = (pen_width as ::core::ffi::c_double / 2.0f64) as REAL;
            let mut dx: REAL;
            let mut dy: REAL;

            dx = distance * segment_dx / segment_length;
            dy = distance * segment_dy / segment_length;

            if add_first_points != 0 {
                add_bevel_point(endpoint, nextpoint, pen_width, 1, last_point);

                *last_point = add_path_list_node(*last_point, (*endpoint).X - dx,
                    (*endpoint).Y - dy, PathPointTypeLine as ::core::ffi::c_int as BOOL);
            }
            if add_first_points != 0 || add_last_point != 0 {
                add_bevel_point(endpoint, nextpoint, pen_width, 0, last_point);
            }
            // C break: ends the switch arm; a Rust match arm that falls through continues after the match, the same place.
        }
        _ => {
            if add_first_points != 0 {
                add_bevel_point(endpoint, nextpoint, pen_width, 1, last_point);
            }
            if add_last_point != 0 {
                add_bevel_point(endpoint, nextpoint, pen_width, 0, last_point);
            }
            // C break: ends the switch arm; a Rust match arm that falls through continues after the match, the same place.
        }
    }
}

unsafe extern "C" fn add_anchor(
    endpoint: *const GpPointF,
    nextpoint: *const GpPointF,
    pen: *mut GpPen,
    pen_width: REAL,
    cap: GpLineCap,
    custom: *mut GpCustomLineCap,
    last_point: *mut *mut path_list_node_t,
) {
    match cap as ::core::ffi::c_uint {
        17 => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(
                segment_dy as ::core::ffi::c_float,
                segment_dx as ::core::ffi::c_float,
            ) as REAL;
            let distance: REAL = pen_width / sqrtf(2.0f32) as REAL;
            let mut par_dx: REAL = 0.;
            let mut par_dy: REAL = 0.;
            let mut perp_dx: REAL = 0.;
            let mut perp_dy: REAL = 0.;

            par_dx = -distance * segment_dx / segment_length;
            par_dy = -distance * segment_dy / segment_length;

            perp_dx = -distance * segment_dy / segment_length;
            perp_dy = distance * segment_dx / segment_length;

            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - par_dx - perp_dx,
                (*endpoint).Y - par_dy - perp_dy,
                PathPointTypeStart as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - par_dx + perp_dx,
                (*endpoint).Y - par_dy + perp_dy,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + par_dx + perp_dx,
                (*endpoint).Y + par_dy + perp_dy,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + par_dx - perp_dx,
                (*endpoint).Y + par_dy - perp_dy,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
        }
        18 => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(
                segment_dy as ::core::ffi::c_float,
                segment_dx as ::core::ffi::c_float,
            ) as REAL;
            let mut dx: REAL = 0.;
            let mut dy: REAL = 0.;
            let mut dx2: REAL = 0.;
            let mut dy2: REAL = 0.;
            let control_point_distance: REAL = 0.55228475f32;

            dx = -pen_width * segment_dx / segment_length;
            dy = -pen_width * segment_dy / segment_length;

            dx2 = dx * control_point_distance;
            dy2 = dy * control_point_distance;

            /* starting point */
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dy,
                (*endpoint).Y - dx,
                PathPointTypeStart as ::core::ffi::c_int as BOOL,
            );

            /* first 90-degree arc */
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dy + dx2,
                (*endpoint).Y - dx + dy2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dx + dy2,
                (*endpoint).Y + dy - dx2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dx,
                (*endpoint).Y + dy,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );

            /* second 90-degree arc */
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dx - dy2,
                (*endpoint).Y + dy + dx2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - dy + dx2,
                (*endpoint).Y + dx + dy2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - dy,
                (*endpoint).Y + dx,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );

            /* third 90-degree arc */
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - dy - dx2,
                (*endpoint).Y + dx - dy2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - dx - dy2,
                (*endpoint).Y - dy + dx2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - dx,
                (*endpoint).Y - dy,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );

            /* fourth 90-degree arc */
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - dx + dy2,
                (*endpoint).Y - dy - dx2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dy - dx2,
                (*endpoint).Y - dx - dy2,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + dy,
                (*endpoint).Y - dx,
                PathPointTypeBezier as ::core::ffi::c_int as BOOL,
            );
        }
        19 => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(
                segment_dy as ::core::ffi::c_float,
                segment_dx as ::core::ffi::c_float,
            ) as REAL;
            let mut par_dx: REAL = 0.;
            let mut par_dy: REAL = 0.;
            let mut perp_dx: REAL = 0.;
            let mut perp_dy: REAL = 0.;

            par_dx = -pen_width * segment_dx / segment_length;
            par_dy = -pen_width * segment_dy / segment_length;

            perp_dx = -pen_width * segment_dy / segment_length;
            perp_dy = pen_width * segment_dx / segment_length;

            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + par_dx,
                (*endpoint).Y + par_dy,
                PathPointTypeStart as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - perp_dx,
                (*endpoint).Y - perp_dy,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X - par_dx,
                (*endpoint).Y - par_dy,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X + perp_dx,
                (*endpoint).Y + perp_dy,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
        }
        20 => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = hypotf(
                segment_dy as ::core::ffi::c_float,
                segment_dx as ::core::ffi::c_float,
            ) as REAL;
            let par_dx: REAL = pen_width * segment_dx / segment_length;
            let par_dy: REAL = pen_width * segment_dy / segment_length;
            let perp_dx: REAL = -par_dy;
            let perp_dy: REAL = par_dx;

            *last_point = add_path_list_node(
                *last_point,
                (*endpoint).X,
                (*endpoint).Y,
                PathPointTypeStart as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                ((*endpoint).X as ::core::ffi::c_double + SQRT3 * par_dx as ::core::ffi::c_double
                    - perp_dx as ::core::ffi::c_double) as REAL,
                ((*endpoint).Y as ::core::ffi::c_double + SQRT3 * par_dy as ::core::ffi::c_double
                    - perp_dy as ::core::ffi::c_double) as REAL,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
            *last_point = add_path_list_node(
                *last_point,
                ((*endpoint).X as ::core::ffi::c_double
                    + SQRT3 * par_dx as ::core::ffi::c_double
                    + perp_dx as ::core::ffi::c_double) as REAL,
                ((*endpoint).Y as ::core::ffi::c_double
                    + SQRT3 * par_dy as ::core::ffi::c_double
                    + perp_dy as ::core::ffi::c_double) as REAL,
                PathPointTypeLine as ::core::ffi::c_int as BOOL,
            );
        }
        255 => {
            let segment_dy: REAL = (*nextpoint).Y - (*endpoint).Y;
            let segment_dx: REAL = (*nextpoint).X - (*endpoint).X;
            let segment_length: REAL = sqrtf(
                segment_dy as ::core::ffi::c_float * segment_dy as ::core::ffi::c_float
                    + segment_dx as ::core::ffi::c_float * segment_dx as ::core::ffi::c_float,
            ) as REAL;
            let mut posx: REAL = 0.;
            let mut posy: REAL = 0.;
            let mut perp_dx: REAL = 0.;
            let mut perp_dy: REAL = 0.;
            let mut sina: REAL = 0.;
            let mut cosa: REAL = 0.;
            let mut tmp_points: *mut GpPointF = ::core::ptr::null_mut::<GpPointF>();

            if !custom.is_null() {
                if (*custom).type_ as ::core::ffi::c_uint
                    == CustomLineCapTypeAdjustableArrow as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let arrow: *mut GpAdjustableArrowCap = custom as *mut GpAdjustableArrowCap;
                    if (*__wine_dbch___default).flags as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                        != 0
                    {
                        TRACE!(
                            "GpAdjustableArrowCap middle_inset: %f height: %f width: %f\n",
                            ((*arrow).middle_inset) as f64,
                            ((*arrow).height) as f64,
                            ((*arrow).width) as f64
                        );
                    }
                } else {
                    TRACE!(
                        "GpCustomLineCap fill: %d basecap: %d inset: %f join: %d scale: %f pen_width:%f\n",
                        (*custom).fill,
                        (*custom).basecap,
                        ((*custom).inset) as f64,
                        (*custom).join,
                        ((*custom).scale) as f64,
                        (pen_width) as f64
                    );
                }

                sina = pen_width * (*custom).scale * segment_dx / segment_length;
                cosa = -pen_width * (*custom).scale * segment_dy / segment_length;

                /* Coordination where cap needs to be drawn */
                posx = (*endpoint).X;
                posy = (*endpoint).Y;

                if (*custom).fill == 0 {
                    tmp_points = malloc(
                        ((*custom).pathdata.Count as usize)
                            .wrapping_mul(::core::mem::size_of::<GpPointF>()),
                    ) as *mut GpPointF;
                    if tmp_points.is_null() {
                        ERR!("Out of memory\n");
                        return;
                    }

                    let mut i: INT = 0 as INT;
                    while i < (*custom).pathdata.Count {
                        (*tmp_points.offset(i as isize)).X = posx
                            + (*(*custom).pathdata.Points.offset(i as isize)).X * cosa
                            - (*(*custom).pathdata.Points.offset(i as isize)).Y * sina;
                        (*tmp_points.offset(i as isize)).Y = posy
                            + (*(*custom).pathdata.Points.offset(i as isize)).X * sina
                            + (*(*custom).pathdata.Points.offset(i as isize)).Y * cosa;
                        i += 1;
                    }
                    if *(*custom).pathdata.Types.offset(
                        ((*custom).pathdata.Count - 1 as INT) as isize,
                    ) as ::core::ffi::c_int
                        & PathPointTypeCloseSubpath as ::core::ffi::c_int
                        == PathPointTypeCloseSubpath as ::core::ffi::c_int
                    {
                        widen_closed_figure(
                            tmp_points,
                            0 as ::core::ffi::c_int,
                            (*custom).pathdata.Count as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int,
                            pen,
                            pen_width,
                            last_point,
                        );
                    } else {
                        widen_open_figure(
                            tmp_points,
                            0 as ::core::ffi::c_int,
                            (*custom).pathdata.Count as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int,
                            pen,
                            pen_width,
                            (*custom).strokeEndCap,
                            ::core::ptr::null_mut::<GpCustomLineCap>(),
                            (*custom).strokeStartCap,
                            ::core::ptr::null_mut::<GpCustomLineCap>(),
                            last_point,
                        );
                    }
                    free(tmp_points as *mut ::core::ffi::c_void);
                } else {
                    let mut i_0: INT = 0 as INT;
                    while i_0 < (*custom).pathdata.Count {
                        perp_dx = (*(*custom).pathdata.Points.offset(i_0 as isize)).X * cosa
                            - (*(*custom).pathdata.Points.offset(i_0 as isize)).Y * sina;
                        perp_dy = (*(*custom).pathdata.Points.offset(i_0 as isize)).X * sina
                            + (*(*custom).pathdata.Points.offset(i_0 as isize)).Y * cosa;
                        *last_point = add_path_list_node(
                            *last_point,
                            posx + perp_dx,
                            posy + perp_dy,
                            *(*custom).pathdata.Types.offset(i_0 as isize) as BOOL,
                        );
                        i_0 += 1;
                    }
                }
            }
        }
        16 | _ => return,
    }

    (**last_point).type_ = ((**last_point).type_ as ::core::ffi::c_int
        | PathPointTypeCloseSubpath as ::core::ffi::c_int) as BYTE;
}

unsafe extern "C" fn widen_open_figure(
    mut points: *const GpPointF,
    mut start: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
    mut pen: *mut GpPen,
    mut pen_width: REAL,
    mut start_cap: GpLineCap,
    mut custom_start: *mut GpCustomLineCap,
    mut end_cap: GpLineCap,
    mut custom_end: *mut GpCustomLineCap,
    mut last_point: *mut *mut path_list_node_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut prev_point: *mut path_list_node_t = ::core::ptr::null_mut::<path_list_node_t>();
    if end <= start || pen_width == 0.0 {
        return;
    }
    prev_point = *last_point;
    widen_cap(
        points.offset(start as isize) as *const GpPointF,
        points.offset((start + 1) as isize) as *const GpPointF,
        pen_width,
        start_cap,
        custom_start,
        FALSE,
        TRUE,
        last_point,
    );
    i = start + 1;
    while i < end {
        widen_joint(
            points.offset((i - 1) as isize) as *const GpPointF,
            points.offset(i as isize) as *const GpPointF,
            points.offset((i + 1) as isize) as *const GpPointF,
            pen,
            pen_width,
            last_point,
        );
        i += 1;
    }
    widen_cap(
        points.offset(end as isize) as *const GpPointF,
        points.offset((end - 1) as isize) as *const GpPointF,
        pen_width,
        end_cap,
        custom_end,
        TRUE,
        TRUE,
        last_point,
    );
    i = end - 1;
    while i > start {
        widen_joint(
            points.offset((i + 1) as isize) as *const GpPointF,
            points.offset(i as isize) as *const GpPointF,
            points.offset((i - 1) as isize) as *const GpPointF,
            pen,
            pen_width,
            last_point,
        );
        i -= 1;
    }
    widen_cap(
        points.offset(start as isize) as *const GpPointF,
        points.offset((start + 1) as isize) as *const GpPointF,
        pen_width,
        start_cap,
        custom_start,
        TRUE,
        FALSE,
        last_point,
    );
    (*(*prev_point).next).type_ = PathPointTypeStart as ::core::ffi::c_int as BYTE;
    (**last_point).type_ = ((**last_point).type_ as ::core::ffi::c_int
        | PathPointTypeCloseSubpath as ::core::ffi::c_int) as BYTE;
}

unsafe extern "C" fn widen_closed_figure(
    points: *const GpPointF,
    start: i32,
    end: i32,
    pen: *mut GpPen,
    pen_width: REAL,
    last_point: *mut *mut path_list_node_t,
) {
    let mut i: i32 = 0;
    let mut prev_point: *mut path_list_node_t = core::ptr::null_mut();

    if end <= start || pen_width == 0.0 {
        return;
    }

    /* left outline */
    prev_point = *last_point;

    widen_joint(
        points.offset(end as isize) as *const GpPointF,
        points.offset(start as isize) as *const GpPointF,
        points.offset((start + 1) as isize) as *const GpPointF,
        pen,
        pen_width,
        last_point,
    );

    i = start + 1;
    while i < end {
        widen_joint(
            points.offset((i - 1) as isize) as *const GpPointF,
            points.offset(i as isize) as *const GpPointF,
            points.offset((i + 1) as isize) as *const GpPointF,
            pen,
            pen_width,
            last_point,
        );
        i += 1;
    }

    widen_joint(
        points.offset((end - 1) as isize) as *const GpPointF,
        points.offset(end as isize) as *const GpPointF,
        points.offset(start as isize) as *const GpPointF,
        pen,
        pen_width,
        last_point,
    );

    (*(*prev_point).next).type_ = PathPointTypeStart as BYTE;
    (**last_point).type_ = ((**last_point).type_ as i32 | PathPointTypeCloseSubpath) as BYTE;

    /* right outline */
    prev_point = *last_point;

    widen_joint(
        points.offset(start as isize) as *const GpPointF,
        points.offset(end as isize) as *const GpPointF,
        points.offset((end - 1) as isize) as *const GpPointF,
        pen,
        pen_width,
        last_point,
    );

    i = end - 1;
    while i > start {
        widen_joint(
            points.offset((i + 1) as isize) as *const GpPointF,
            points.offset(i as isize) as *const GpPointF,
            points.offset((i - 1) as isize) as *const GpPointF,
            pen,
            pen_width,
            last_point,
        );
        i -= 1;
    }

    widen_joint(
        points.offset((start + 1) as isize) as *const GpPointF,
        points.offset(start as isize) as *const GpPointF,
        points.offset(end as isize) as *const GpPointF,
        pen,
        pen_width,
        last_point,
    );

    (*(*prev_point).next).type_ = PathPointTypeStart as BYTE;
    (**last_point).type_ = ((**last_point).type_ as i32 | PathPointTypeCloseSubpath) as BYTE;
}

unsafe extern "C" fn widen_dashed_figure(
    path: *mut GpPath,
    start: core::ffi::c_int,
    end: core::ffi::c_int,
    closed: core::ffi::c_int,
    pen: *mut GpPen,
    pen_width: REAL,
    last_point: *mut *mut path_list_node_t,
) {
    let mut i: core::ffi::c_int = 0;
    let mut j: core::ffi::c_int = 0;
    let mut dash_pos: REAL = 0.0;
    let mut dash_index: core::ffi::c_int = 0;
    let mut dash_pattern: *const REAL = core::ptr::null();
    let mut dash_pattern_scaled: *mut REAL = core::ptr::null_mut();
    let dash_pattern_scaling: REAL = max!((*pen).width, 1.0);
    let mut dash_count: core::ffi::c_int = 0;
    let mut tmp_points: *mut GpPointF = core::ptr::null_mut();
    let mut segment_dy: REAL = 0.0;
    let mut segment_dx: REAL = 0.0;
    let mut segment_length: REAL = 0.0;
    let mut segment_pos: REAL = 0.0;
    let mut num_tmp_points: core::ffi::c_int = 0;
    let mut draw_start_cap: core::ffi::c_int = 0;
    static mut dash_dot_dot: [REAL; 6] = [
        3.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    ];

    if end <= start || pen_width == 0.0 {
        return;
    }

    match (*pen).dash as core::ffi::c_uint {
        2 => {
            dash_pattern = (core::ptr::addr_of!(dash_dot_dot) as *const REAL)
                .offset(2 as isize);
            dash_count = 2;
        }
        3 => {
            dash_pattern = core::ptr::addr_of!(dash_dot_dot) as *const REAL;
            dash_count = 4;
        }
        4 => {
            dash_pattern = core::ptr::addr_of!(dash_dot_dot) as *const REAL;
            dash_count = 6;
        }
        5 => {
            dash_pattern = (*pen).dashes;
            dash_count = (*pen).numdashes as core::ffi::c_int;
        }
        _ => {
            dash_pattern = core::ptr::addr_of!(dash_dot_dot) as *const REAL;
            dash_count = 2;
        }
    }

    dash_pattern_scaled = malloc(
        (dash_count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
    ) as *mut REAL;
    if dash_pattern_scaled.is_null() {
        return;
    }

    i = 0;
    while i < dash_count {
        *dash_pattern_scaled.offset(i as isize) =
            dash_pattern_scaling * *dash_pattern.offset(i as isize);
        i += 1;
    }

    tmp_points = calloc(
        (end - start + 2) as usize,
        core::mem::size_of::<GpPointF>() as usize,
    ) as *mut GpPointF;
    if tmp_points.is_null() {
        free(dash_pattern_scaled as *mut core::ffi::c_void);
        return; /* FIXME */
    }

    if closed == 0 {
        draw_start_cap = 1;
    }

    j = start;
    while j <= end {
        let mut skip: bool = false;
        if j == start {
            if closed != 0 {
                i = end;
            } else {
                skip = true;
            }
        } else {
            i = j - 1;
        }

        if !skip {
            segment_dy = (*(*path).pathdata.Points.offset(j as isize)).Y
                - (*(*path).pathdata.Points.offset(i as isize)).Y;
            segment_dx = (*(*path).pathdata.Points.offset(j as isize)).X
                - (*(*path).pathdata.Points.offset(i as isize)).X;
            segment_length = hypotf(segment_dy, segment_dx);
            segment_pos = 0.0;

            while 1 != 0 {
                if dash_pos == 0.0 {
                    if (dash_index % 2) == 0 {
                        /* start dash */
                        num_tmp_points = 1;
                        (*tmp_points.offset(0 as isize)).X =
                            (*(*path).pathdata.Points.offset(i as isize)).X
                                + segment_dx * segment_pos / segment_length;
                        (*tmp_points.offset(0 as isize)).Y =
                            (*(*path).pathdata.Points.offset(i as isize)).Y
                                + segment_dy * segment_pos / segment_length;
                    } else {
                        /* end dash */
                        (*tmp_points.offset(num_tmp_points as isize)).X =
                            (*(*path).pathdata.Points.offset(i as isize)).X
                                + segment_dx * segment_pos / segment_length;
                        (*tmp_points.offset(num_tmp_points as isize)).Y =
                            (*(*path).pathdata.Points.offset(i as isize)).Y
                                + segment_dy * segment_pos / segment_length;

                        widen_open_figure(
                            tmp_points,
                            0,
                            num_tmp_points,
                            pen,
                            pen_width,
                            (if draw_start_cap != 0 {
                                (*pen).startcap as core::ffi::c_uint
                            } else {
                                LineCapFlat as core::ffi::c_int as core::ffi::c_uint
                            }) as GpLineCap,
                            (*pen).customstart,
                            LineCapFlat,
                            core::ptr::null_mut::<GpCustomLineCap>(),
                            last_point,
                        );
                        draw_start_cap = 0;
                        num_tmp_points = 0;
                    }
                }

                if *dash_pattern_scaled.offset(dash_index as isize) - dash_pos
                    > segment_length - segment_pos
                {
                    /* advance to next segment */
                    if (dash_index % 2) == 0 {
                        *tmp_points.offset(num_tmp_points as isize) =
                            *(*path).pathdata.Points.offset(j as isize);
                        num_tmp_points += 1;
                    }
                    dash_pos += segment_length - segment_pos;
                    break;
                } else {
                    /* advance to next dash in pattern */
                    segment_pos += *dash_pattern_scaled.offset(dash_index as isize) - dash_pos;
                    dash_pos = 0.0;
                    dash_index += 1;
                    if dash_index == dash_count {
                        dash_index = 0;
                    }
                    continue;
                }
            }
        }

        j += 1;
    }

    if dash_index % 2 == 0
        && num_tmp_points != 0
    {
        /* last dash overflows last segment */
        widen_open_figure(
            tmp_points,
            0,
            num_tmp_points - 1,
            pen,
            pen_width,
            (if draw_start_cap != 0 {
                (*pen).startcap as core::ffi::c_uint
            } else {
                LineCapFlat as core::ffi::c_int as core::ffi::c_uint
            }) as GpLineCap,
            (*pen).customstart,
            (if closed != 0 {
                LineCapFlat as core::ffi::c_int as core::ffi::c_uint
            } else {
                (*pen).endcap as core::ffi::c_uint
            }) as GpLineCap,
            (*pen).customend,
            last_point,
        );
    }

    free(dash_pattern_scaled as *mut core::ffi::c_void);
    free(tmp_points as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn widen_anchors(
    mut flat_path: *mut GpPath,
    mut pen: *mut GpPen,
    mut pen_width: REAL,
    mut last_point: *mut *mut path_list_node_t,
) {
    let mut types: *mut BYTE = (*flat_path).pathdata.Types;
    let mut i: ::core::ffi::c_int = 0;
    let mut subpath_start: ::core::ffi::c_int = 0;
    i = 0;
    while i < (*flat_path).pathdata.Count {
        if !(*types.offset(i as isize) as ::core::ffi::c_int
            & PathPointTypeCloseSubpath as ::core::ffi::c_int
            == PathPointTypeCloseSubpath as ::core::ffi::c_int)
        {
            if *types.offset(i as isize) as ::core::ffi::c_int
                & PathPointTypePathTypeMask as ::core::ffi::c_int
                == PathPointTypeStart as ::core::ffi::c_int
            {
                subpath_start = i;
            }
            if i == (*flat_path).pathdata.Count as ::core::ffi::c_int - 1
                || *types.offset((i + 1) as isize) as ::core::ffi::c_int
                    & PathPointTypePathTypeMask as ::core::ffi::c_int
                    == PathPointTypeStart as ::core::ffi::c_int
            {
                if (*pen).startcap as ::core::ffi::c_uint
                    & LineCapAnchorMask as ::core::ffi::c_int as ::core::ffi::c_uint
                    != 0
                {
                    add_anchor(
                        (*flat_path).pathdata.Points.offset(subpath_start as isize) as *const GpPointF,
                        (*flat_path)
                            .pathdata
                            .Points
                            .offset((subpath_start + 1) as isize)
                            as *const GpPointF,
                        pen,
                        pen_width,
                        (*pen).startcap,
                        (*pen).customstart,
                        last_point,
                    );
                }
                if (*pen).endcap as ::core::ffi::c_uint
                    & LineCapAnchorMask as ::core::ffi::c_int as ::core::ffi::c_uint
                    != 0
                {
                    add_anchor(
                        (*flat_path).pathdata.Points.offset(i as isize) as *const GpPointF,
                        (*flat_path)
                            .pathdata
                            .Points
                            .offset((i - 1) as isize)
                            as *const GpPointF,
                        pen,
                        pen_width,
                        (*pen).endcap,
                        (*pen).customend,
                        last_point,
                    );
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn widen_flat_path_anchors(
    flat_path: *mut GpPath,
    pen: *mut GpPen,
    pen_width: REAL,
    anchors: *mut *mut GpPath,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut points: *mut path_list_node_t = core::ptr::null_mut();
    let mut last_point: *mut path_list_node_t = core::ptr::null_mut();

    if flat_path.is_null() || pen.is_null() {
        return InvalidParameter;
    }

    if init_path_list(core::ptr::addr_of_mut!(points), 314.0, 22.0) != 0 {
        last_point = points;

        stat = GdipCreatePath((*flat_path).fill, anchors);
        if stat == Ok_0 {
            widen_anchors(flat_path, pen, pen_width, core::ptr::addr_of_mut!(last_point));

            if path_list_to_path((*points).next, *anchors) == 0 {
                stat = OutOfMemory;
            }

            if stat != Ok_0 {
                GdipDeletePath(*anchors);
                *anchors = core::ptr::null_mut();
            }
        }
        free_path_list(points);
    } else {
        stat = OutOfMemory;
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipWidenPath(
    path: *mut GpPath,
    pen: *mut GpPen,
    matrix: *mut GpMatrix,
    flatness: REAL,
) -> GpStatus {
    let mut flat_path: *mut GpPath = core::ptr::null_mut();
    let mut status: GpStatus = Ok_0;
    let mut points: *mut path_list_node_t = core::ptr::null_mut();
    let mut last_point: *mut path_list_node_t = core::ptr::null_mut();
    let mut i: core::ffi::c_int = 0;
    let mut subpath_start: core::ffi::c_int = 0;

    TRACE!("(%p,%p,%s,%0.2f)\n", path, pen, debugstr_matrix(matrix), (flatness) as f64);

    if path.is_null() || pen.is_null() {
        return InvalidParameter;
    }

    if (*path).pathdata.Count <= 1 {
        return OutOfMemory;
    }

    status = GdipClonePath(path, core::ptr::addr_of_mut!(flat_path));

    if status == Ok_0 {
        status = GdipFlattenPath(
            flat_path,
            if (*pen).unit == UnitPixel { matrix } else { core::ptr::null_mut() },
            flatness,
        );
    }

    if status == Ok_0 && init_path_list(core::ptr::addr_of_mut!(points), 314.0, 22.0) == 0 {
        status = OutOfMemory;
    }

    if status == Ok_0 {
        let mut pen_width: REAL = if (*pen).unit == UnitWorld {
            max!((*pen).width, 1.0)
        } else {
            (*pen).width
        };
        let mut types: *mut BYTE = (*flat_path).pathdata.Types;

        last_point = points;

        if (*pen).dashcap != DashCapFlat {
            FIXME!("unimplemented dash cap %d\n", (*pen).dashcap);
        }

        if (*pen).join == LineJoinRound {
            FIXME!("unimplemented line join %d\n", (*pen).join);
        }

        if (*pen).align != PenAlignmentCenter {
            FIXME!("unimplemented pen alignment %d\n", (*pen).align);
        }

        if (*pen).compound_array_size != 0 {
            FIXME!(
                "unimplemented pen compoundline. Solid line will be drawn instead: %d\n",
                (*pen).compound_array_size
            );
        }

        i = 0;
        while i < (*flat_path).pathdata.Count {
            if ((*types.offset(i as isize) as core::ffi::c_int)
                & (PathPointTypePathTypeMask as core::ffi::c_int))
                == (PathPointTypeStart as core::ffi::c_int)
            {
                subpath_start = i;
            }

            if ((*types.offset(i as isize) as core::ffi::c_int)
                & (PathPointTypeCloseSubpath as core::ffi::c_int))
                == (PathPointTypeCloseSubpath as core::ffi::c_int)
            {
                if (*pen).dash != DashStyleSolid {
                    widen_dashed_figure(
                        flat_path,
                        subpath_start,
                        i,
                        1,
                        pen,
                        pen_width,
                        core::ptr::addr_of_mut!(last_point),
                    );
                } else {
                    widen_closed_figure(
                        (*flat_path).pathdata.Points,
                        subpath_start,
                        i,
                        pen,
                        pen_width,
                        core::ptr::addr_of_mut!(last_point),
                    );
                }
            } else if i == (*flat_path).pathdata.Count - 1
                || ((*types.offset((i + 1) as isize) as core::ffi::c_int)
                    & (PathPointTypePathTypeMask as core::ffi::c_int))
                    == (PathPointTypeStart as core::ffi::c_int)
            {
                if (*pen).dash != DashStyleSolid {
                    widen_dashed_figure(
                        flat_path,
                        subpath_start,
                        i,
                        0,
                        pen,
                        pen_width,
                        core::ptr::addr_of_mut!(last_point),
                    );
                } else {
                    widen_open_figure(
                        (*flat_path).pathdata.Points,
                        subpath_start,
                        i,
                        pen,
                        pen_width,
                        (*pen).startcap,
                        (*pen).customstart,
                        (*pen).endcap,
                        (*pen).customend,
                        core::ptr::addr_of_mut!(last_point),
                    );
                }
            }
            i += 1;
        }

        widen_anchors(
            flat_path,
            pen,
            fmax((*pen).width as f64, 2.0) as REAL,
            core::ptr::addr_of_mut!(last_point),
        );

        if path_list_to_path((*points).next, path) == 0 {
            status = OutOfMemory;
        }

        (*path).fill = FillModeWinding;
    }

    free_path_list(points);

    GdipDeletePath(flat_path);

    if status == Ok_0 && (*pen).unit != UnitPixel {
        status = GdipTransformPath(path, matrix);
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathRectangle(
    path: *mut GpPath,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut backup: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    let mut ptf: [GpPointF; 2] =
        [GpPointF { X: 0.0, Y: 0.0 }; 2];
    let mut retstat: GpStatus = Ok_0;
    let mut old_new: BOOL = 0;
    WINE_TRACE!("(%p, %.2f, %.2f, %.2f, %.2f)\n", path, x as ::core::ffi::c_double, y as ::core::ffi::c_double, width as ::core::ffi::c_double, height as ::core::ffi::c_double);

    if path.is_null() {
        return InvalidParameter;
    }

    if width as ::core::ffi::c_double <= 0.0f64 || height as ::core::ffi::c_double <= 0.0f64 {
        return Ok_0;
    }

    /* make a backup copy of path data */
    retstat = GdipClonePath(path, core::ptr::addr_of_mut!(backup));
    if retstat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return retstat;
    }

    /* rectangle should start as new path */
    old_new = (*path).newfigure;
    (*path).newfigure = TRUE;

    'fail: {
        retstat = GdipAddPathLine(path, x, y, x + width, y);
        if retstat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
            (*path).newfigure = old_new;
            break 'fail;
        }

        ptf[0 as usize].X = x + width;
        ptf[0 as usize].Y = y + height;
        ptf[1 as usize].X = x;
        ptf[1 as usize].Y = y + height;

        retstat = GdipAddPathLine2(
            path,
            core::ptr::addr_of_mut!(ptf) as *mut GpPointF,
            2,
        );
        if retstat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
            break 'fail;
        }

        let fresh19: *mut BYTE = (*path).pathdata.Types.offset(
            ((*path).pathdata.Count as ::core::ffi::c_int - 1) as isize,
        );
        *fresh19 = (*fresh19 as ::core::ffi::c_int
            | PathPointTypeCloseSubpath as ::core::ffi::c_int) as BYTE;
        (*path).newfigure = TRUE;

        /* free backup */
        GdipDeletePath(backup);
        return Ok_0;
    }

    /* reverting */
    free((*path).pathdata.Points as *mut ::core::ffi::c_void);
    free((*path).pathdata.Types as *mut ::core::ffi::c_void);
    memcpy(
        path as *mut ::core::ffi::c_void,
        backup as *const ::core::ffi::c_void,
        ::core::mem::size_of::<GpPath>() as usize,
    );
    free(backup as *mut ::core::ffi::c_void);

    return retstat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathRectangleI(path: *mut GpPath, x: INT, y: INT, width: INT, height: INT) -> GpStatus {
    return GdipAddPathRectangle(path, x as REAL, y as REAL, width as REAL, height as REAL);
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathRectangles(
    path: *mut GpPath,
    rects: *const GpRectF,
    count: INT,
) -> GpStatus {
    let mut backup: *mut GpPath = core::ptr::null_mut::<GpPath>();
    let mut retstat: GpStatus = Ok_0;
    let mut i: INT = 0;

    WINE_TRACE!("(%p, %p, %d)\n", path, rects, count);

    /* count == 0 - verified condition  */
    if path.is_null() || rects.is_null() || count == 0 {
        return InvalidParameter;
    }

    if count < 0 {
        return OutOfMemory;
    }

    /* make a backup copy */
    retstat = GdipClonePath(path, core::ptr::addr_of_mut!(backup));
    if retstat != Ok_0 {
        return retstat;
    }

    i = 0;
    let failed: bool = 'scan: {
        loop {
            if !(i < count) {
                break 'scan false;
            }
            retstat = GdipAddPathRectangle(
                path,
                (*rects.offset(i as isize)).X,
                (*rects.offset(i as isize)).Y,
                (*rects.offset(i as isize)).Width,
                (*rects.offset(i as isize)).Height,
            );
            if retstat != Ok_0 {
                break 'scan true;
            }
            i += 1;
        }
    };

    if !failed {
        /* free backup */
        GdipDeletePath(backup);
        return Ok_0;
    }

    /* reverting */
    free((*path).pathdata.Points as *mut ::core::ffi::c_void);
    free((*path).pathdata.Types as *mut ::core::ffi::c_void);
    memcpy(
        path as *mut ::core::ffi::c_void,
        backup as *const ::core::ffi::c_void,
        core::mem::size_of::<GpPath>(),
    );
    free(backup as *mut ::core::ffi::c_void);

    retstat
}

#[no_mangle]
pub unsafe extern "system" fn GdipAddPathRectanglesI(
    path: *mut GpPath,
    rects: *const GpRect,
    count: INT,
) -> GpStatus {
    let mut rectsF: *mut GpRectF = core::ptr::null_mut::<GpRectF>();
    let mut retstat: GpStatus;
    let mut i: INT;

    WINE_TRACE!("(%p, %p, %d)\n", path, rects, count);

    if !rects.is_null() || count == 0 {
        return InvalidParameter;
    }

    if count < 0 {
        return OutOfMemory;
    }

    rectsF = malloc(
        (core::mem::size_of::<GpRectF>() as usize).wrapping_mul(count as usize),
    ) as *mut GpRectF;

    i = 0;
    while i < count {
        set_rect(
            rectsF.offset(i as isize) as *mut GpRectF,
            (*rects.offset(i as isize)).X as REAL,
            (*rects.offset(i as isize)).Y as REAL,
            (*rects.offset(i as isize)).Width as REAL,
            (*rects.offset(i as isize)).Height as REAL,
        );
        i += 1;
    }

    retstat = GdipAddPathRectangles(path, rectsF, count);
    free(rectsF as *mut core::ffi::c_void);

    return retstat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathMarker(path: *mut GpPath) -> GpStatus {
    let mut count: INT;
    if path.is_null() {
        return InvalidParameter;
    }
    count = (*path).pathdata.Count;
    if count > 0 {
        *(*path).pathdata.Types.offset((count - 1) as isize) |= PathPointTypePathMarker as BYTE;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipClearPathMarkers(path: *mut GpPath) -> GpStatus {
    let mut count: INT = 0;
    let mut i: INT = 0;
    WINE_TRACE!("(%p)\n", path);
    if path.is_null() {
        return InvalidParameter;
    }
    count = (*path).pathdata.Count;
    i = 0;
    while i < count - 1 {
        let fresh26 = (*path).pathdata.Types.offset(i as isize);
        *fresh26 = (*fresh26 & !PathPointTypePathMarker) as BYTE;
        i += 1;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipWindingModeOutline(
    mut path: *mut GpPath,
    mut matrix: *mut GpMatrix,
    mut flatness: REAL,
) -> GpStatus {
    FIXME!("stub: %p, %p, %.2f\n", path, matrix, flatness as f64);
    return NotImplemented;
}

unsafe extern "C" fn is_integer_path(path: *const GpPath) -> BOOL {
    let mut i: ::core::ffi::c_int;
    if (*path).pathdata.Count == 0 {
        return FALSE;
    }
    i = 0;
    while i < (*path).pathdata.Count {
        let mut x: ::core::ffi::c_short;
        let mut y: ::core::ffi::c_short;
        x = gdip_round((*(*path).pathdata.Points.offset(i as isize)).X) as ::core::ffi::c_short;
        y = gdip_round((*(*path).pathdata.Points.offset(i as isize)).Y) as ::core::ffi::c_short;
        if (*(*path).pathdata.Points.offset(i as isize)).X != x as REAL
            || (*(*path).pathdata.Points.offset(i as isize)).Y != y as REAL
        {
            return FALSE;
        }
        i += 1;
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn write_path_data(mut path: *mut GpPath, mut data: *mut ::core::ffi::c_void) -> DWORD {
    let mut header: *mut path_header = data as *mut path_header;
    let mut integer_path: BOOL = is_integer_path(path);
    let mut i: DWORD = 0;
    let mut size: DWORD = 0;
    let mut types: *mut BYTE = core::ptr::null_mut();

    size = (core::mem::size_of::<path_header>() as DWORD).wrapping_add((*path).pathdata.Count as DWORD);
    if integer_path != 0 {
        size = size.wrapping_add(
            (core::mem::size_of::<[i16; 2]>() as DWORD)
                .wrapping_mul((*path).pathdata.Count as DWORD),
        );
    } else {
        size = size.wrapping_add(
            (core::mem::size_of::<[f32; 2]>() as DWORD)
                .wrapping_mul((*path).pathdata.Count as DWORD),
        );
    }
    size = size.wrapping_add(3 as DWORD) & !(3 as DWORD);

    if data.is_null() {
        return size;
    }

    (*header).version = VERSION_MAGIC2 as DWORD;
    (*header).count = (*path).pathdata.Count as DWORD;
    (*header).flags = (if integer_path != 0 {
        FLAGS_INTPATH as DWORD
    } else {
        0 as DWORD
    });

    if integer_path != 0 {
        let mut points: *mut i16 = header.add(1 as usize) as *mut i16;
        i = 0 as DWORD;
        while i < (*path).pathdata.Count as DWORD {
            *points.add((2 as usize) * (i as usize)) =
                (*(*path).pathdata.Points.add(i as usize)).X as i16;
            *points.add(
                (2 as usize) * (i as usize) + (1 as usize),
            ) = (*(*path).pathdata.Points.add(i as usize)).Y as i16;
            i = i.wrapping_add(1);
        }
        types = points.add((2 as usize) * (i as usize)) as *mut BYTE;
    } else {
        let mut points: *mut f32 = header.add(1 as usize) as *mut f32;
        i = 0 as DWORD;
        while i < (*path).pathdata.Count as DWORD {
            *points.add((2 as usize) * (i as usize)) =
                (*(*path).pathdata.Points.add(i as usize)).X as f32;
            *points.add(
                (2 as usize) * (i as usize) + (1 as usize),
            ) = (*(*path).pathdata.Points.add(i as usize)).Y as f32;
            i = i.wrapping_add(1);
        }
        types = points.add((2 as usize) * (i as usize)) as *mut BYTE;
    }

    i = 0 as DWORD;
    while i < (*path).pathdata.Count as DWORD {
        *types.add(i as usize) = *(*path).pathdata.Types.add(i as usize);
        i = i.wrapping_add(1);
    }

    let _ = memset(
        types.add(i as usize) as *mut c_void,
        0 as c_int,
        ((((*path).pathdata.Count as usize).wrapping_add(3 as usize))
            & !(3 as usize))
            .wrapping_sub((*path).pathdata.Count as usize) as size_t,
    );

    return size;
}
// enforce_import_abi: moved 2 import decl(s) into the extern block their
// exporting DLL's .spec requires: free->C, malloc->C.
// The CRT is cdecl, Win32 is stdcall, and the C source does not say which is which —
// a wrong guess is a silent i386 stack walk on every call. The .spec is the truth.
