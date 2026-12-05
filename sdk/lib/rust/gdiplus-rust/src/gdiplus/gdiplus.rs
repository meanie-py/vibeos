use crate::gdiplus::font::free_installed_fonts;
use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn wine_dbg_sprintf(fmt: *const i8, ...) -> *const i8;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut mm_per_inch: REAL = 25.4f32;

static mut inch_per_mm: REAL = (1.0f64 / 25.4f64) as REAL;

static mut point_per_inch: REAL = 72.0f32;

static mut inch_per_point: REAL = (1.0f64 / 72.0f64) as REAL;

unsafe extern "system" fn NotificationHook(token: *mut ULONG_PTR) -> Status {
    TRACE!("%p\n", token);
    if token.is_null() {
        return InvalidParameter;
    }
    return Ok_0; // Ok_0
}
unsafe extern "system" fn NotificationUnhook(token: ULONG_PTR) {
    // TRACE("%Id\n", token);
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinst);
            init_generic_string_formats();
        }
        DLL_PROCESS_DETACH => {
            if reserved.is_null() {
                free_installed_fonts();
                free_generic_string_formats();
            }
        }
        _ => {}
    }
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn GdiplusStartup(
    token: *mut ULONG_PTR,
    input: *const GdiplusStartupInput,
    output: *mut GdiplusStartupOutput,
) -> Status {
    if token.is_null() || input.is_null() {
        return InvalidParameter;
    }

    if (*input).GdiplusVersion < 1 || (*input).GdiplusVersion > 2 {
        return UnsupportedGdiplusVersion;
    }

    if (*input).SuppressBackgroundThread != 0 {
        if output.is_null() {
            return InvalidParameter;
        }

        (*output).NotificationHook =
            Some(NotificationHook as unsafe extern "system" fn(*mut ULONG_PTR) -> Status)
                as NotificationHookProc;
        (*output).NotificationUnhook =
            Some(NotificationUnhook as unsafe extern "system" fn(ULONG_PTR) -> ())
                as NotificationUnhookProc;
    }

    *token = 0xdeadbeef;

    /* FIXME: DebugEventCallback ignored */

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdiplusNotificationHook(token: *mut ULONG_PTR) -> GpStatus {
    // FIXME("%p\n", token);
    NotificationHook(token)
}

#[no_mangle]
pub unsafe extern "system" fn GdiplusNotificationUnhook(token: ULONG_PTR) {
    // FIXME("%Id\n", token);
    NotificationUnhook(token);
}

#[no_mangle]
pub unsafe extern "system" fn GdiplusShutdown_wrapper(token: ULONG_PTR) -> ULONG {
    0
}

#[no_mangle]
pub unsafe extern "system" fn GdipAlloc(size: SIZE_T) -> LPVOID {
    return calloc(1 as size_t, size as size_t);
}

#[no_mangle]
pub unsafe extern "system" fn GdipFree(ptr: *mut core::ffi::c_void) {
    free(ptr);
}

unsafe extern "C" fn add_arc_part(
    pt: *mut GpPointF,
    x1: REAL,
    y1: REAL,
    x2: REAL,
    y2: REAL,
    start: REAL,
    end: REAL,
    write_first: BOOL,
) {
    let mut center_x: REAL = 0.0;
    let mut center_y: REAL = 0.0;
    let mut rad_x: REAL = 0.0;
    let mut rad_y: REAL = 0.0;
    let mut cos_start: REAL = 0.0;
    let mut cos_end: REAL = 0.0;
    let mut sin_start: REAL = 0.0;
    let mut sin_end: REAL = 0.0;
    let mut a: REAL = 0.0;
    let mut half: REAL = 0.0;
    let mut i: INT = 0;

    rad_x = x2 / 2.0;
    rad_y = y2 / 2.0;
    center_x = x1 + rad_x;
    center_y = y1 + rad_y;

    cos_start = (cos((start) as f64)) as REAL;
    cos_end = (cos((end) as f64)) as REAL;
    sin_start = (sin((start) as f64)) as REAL;
    sin_end = (sin((end) as f64)) as REAL;

    half = (end - start) / 2.0;
    a = 4.0 / 3.0 * (1 as REAL - (cos((half) as f64)) as REAL) / (sin((half) as f64)) as REAL;

    if write_first != 0 {
        (*pt.offset(0 as isize)).X = cos_start;
        (*pt.offset(0 as isize)).Y = sin_start;
    }
    (*pt.offset(1 as isize)).X = cos_start - a * sin_start;
    (*pt.offset(1 as isize)).Y = sin_start + a * cos_start;

    (*pt.offset(3 as isize)).X = cos_end;
    (*pt.offset(3 as isize)).Y = sin_end;
    (*pt.offset(2 as isize)).X = cos_end + a * sin_end;
    (*pt.offset(2 as isize)).Y = sin_end - a * cos_end;

    /* expand the points back from the unit circle to the ellipse */
    i = if write_first != 0 {
        0
    } else {
        1
    } as INT;
    while i < 4 {
        (*pt.offset(i as isize)).X = (*pt.offset(i as isize)).X * rad_x + center_x;
        (*pt.offset(i as isize)).Y = (*pt.offset(i as isize)).Y * rad_y + center_y;
        i += 1;
    }
}

unsafe extern "C" fn unstretch_angle(mut angle: REAL, mut dia_x: REAL, mut dia_y: REAL) -> REAL {
    let mut stretched: REAL = 0.0;
    let mut revs_off: INT = 0;
    if fabs(cos(angle as f64)) < 0.00001f64 || fabs(sin(angle as f64)) < 0.00001f64 {
        return angle;
    }
    stretched = gdiplus_atan2(
        (sin(angle as f64) / fabs(dia_y as f64)) as REAL,
        (cos(angle as f64) / fabs(dia_x as f64)) as REAL,
    );
    revs_off = gdip_round((angle as f64 / (2.0f64 * M_PI)) as REAL)
        - gdip_round((stretched as f64 / (2.0f64 * M_PI)) as REAL);
    stretched = (stretched as f64 + revs_off as REAL as f64 * M_PI * 2.0f64) as REAL;
    return stretched;
}
#[no_mangle]
pub unsafe extern "C" fn arc2polybezier(mut points: *mut GpPointF, mut left: REAL, mut top: REAL, mut width: REAL, mut height: REAL, mut start_angle: REAL, mut sweep_angle: REAL) -> INT {
    let mut i: INT;
    let mut partial_end_angle: REAL = 0.0;
    let mut end_angle: REAL;

    end_angle = deg2rad(start_angle + sweep_angle);
    start_angle = deg2rad(start_angle);

    if width != height {
        start_angle = unstretch_angle(start_angle, width, height);
        end_angle = unstretch_angle(end_angle, width, height);
    }

    i = 0;
    while i < MAX_ARC_PTS - 1 {
        /* check if we've overshot the end angle */
        if sweep_angle > 0.0 {
            if start_angle >= end_angle {
                break;
            }
            partial_end_angle = min!(start_angle + (M_PI_2) as REAL, end_angle);
        } else {
            if start_angle <= end_angle {
                break;
            }
            partial_end_angle = max!(start_angle - (M_PI_2) as REAL, end_angle);
        }

        if !points.is_null() {
            add_arc_part(
                points.offset(i as isize),
                left,
                top,
                width,
                height,
                start_angle,
                partial_end_angle,
                (i == 0) as i32,
            );
        }

        start_angle = partial_end_angle;
        i += 3;
    }

    if i == 0 {
        return 0;
    } else {
        return i + 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ARGB2COLORREF(mut color: ARGB) -> COLORREF {
    /*
    Packing of these color structures:
    COLORREF:   00bbggrr
    ARGB:       aarrggbb
    FIXME:doesn't handle alpha channel
    */
    return ((color & 0x0000ff) << 16)
        .wrapping_add(color & 0x00ff00)
        .wrapping_add((color & 0xff0000) >> 16);
}
#[no_mangle]
pub unsafe extern "C" fn ARGB2BMP(color: ARGB) -> HBITMAP {
    let mut bi: BITMAPINFO = core::mem::zeroed();
    let mut result: HBITMAP = core::ptr::null_mut();
    let mut bits: *mut RGBQUAD = core::ptr::null_mut();
    let mut alpha: core::ffi::c_int;

    if (color & 0xff000000) == 0xff000000 {
        return core::ptr::null_mut();
    }

    bi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bi.bmiHeader.biWidth = 1 as LONG;
    bi.bmiHeader.biHeight = 1 as LONG;
    bi.bmiHeader.biPlanes = 1 as WORD;
    bi.bmiHeader.biBitCount = 32 as WORD;
    bi.bmiHeader.biCompression = BI_RGB as DWORD;
    bi.bmiHeader.biSizeImage = 0 as DWORD;
    bi.bmiHeader.biXPelsPerMeter = 0 as LONG;
    bi.bmiHeader.biYPelsPerMeter = 0 as LONG;
    bi.bmiHeader.biClrUsed = 0 as DWORD;
    bi.bmiHeader.biClrImportant = 0 as DWORD;

    result = CreateDIBSection(
        0 as HDC,
        core::ptr::addr_of_mut!(bi),
        DIB_RGB_COLORS as UINT,
        core::ptr::addr_of_mut!(bits) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
        0 as DWORD,
    );

    alpha = ((color >> 24) & 0xff) as core::ffi::c_int;
    (*bits.offset(0 as isize)).rgbReserved = alpha as BYTE;

    (*bits.offset(0 as isize)).rgbRed =
        ((((color >> 16) & 0xff) as ARGB)
            .wrapping_mul(alpha as ARGB))
            .wrapping_div(255 as ARGB) as BYTE;

    (*bits.offset(0 as isize)).rgbGreen =
        ((((color >> 8) & 0xff) as ARGB)
            .wrapping_mul(alpha as ARGB))
            .wrapping_div(255 as ARGB) as BYTE;

    (*bits.offset(0 as isize)).rgbBlue =
        (((color & 0xff) as ARGB)
            .wrapping_mul(alpha as ARGB))
            .wrapping_div(255 as ARGB) as BYTE;

    return result;
}
#[no_mangle]
pub unsafe extern "C" fn gdiplus_atan2(mut dy: REAL, mut dx: REAL) -> REAL {
    if dx == 0.0 && dy != 0.0 {
        return if dy > 0.0 { (M_PI_2) as REAL } else { -M_PI_2 as REAL };
    }

    return atan2(dy as f64, dx as f64) as REAL;
}
#[no_mangle]
pub unsafe extern "C" fn hresult_to_status(mut res: HRESULT) -> GpStatus {
    match res {
        S_OK => {
            return Ok_0;
        }
        E_OUTOFMEMORY => {
            return OutOfMemory;
        }
        E_INVALIDARG => {
            return InvalidParameter;
        }
        _ => {
            return GenericError;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn units_to_pixels(mut units: REAL, mut unit: GpUnit, mut dpi: REAL, mut printer_display: BOOL) -> REAL {
    match unit as ::core::ffi::c_uint {
        // UnitPixel (2) | UnitWorld (0)
        2 | 0 => return units,
        // UnitDisplay
        1 => {
            if printer_display != 0 {
                return units * dpi * 0.01f32;
            } else {
                return units;
            }
        }
        // UnitPoint
        3 => return units * dpi * inch_per_point,
        // UnitInch
        4 => return units * dpi,
        // UnitDocument
        5 => return units * dpi * (1.0f32 / 300.0f32),
        // UnitMillimeter
        6 => return units * dpi * inch_per_mm,
        _ => {
            FIXME!("Unhandled unit type: %d\n", unit);
            return 0.0;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn pixels_to_units(
    mut pixels: REAL,
    mut unit: GpUnit,
    mut dpi: REAL,
    mut printer_display: BOOL,
) -> REAL {
    match unit as ::core::ffi::c_uint {
        2 | 0 => return pixels,
        1 => {
            if printer_display != 0 {
                return (pixels as ::core::ffi::c_double * 100.0f64 / dpi as ::core::ffi::c_double)
                    as REAL;
            } else {
                return pixels;
            }
        }
        3 => return pixels * point_per_inch / dpi,
        4 => return pixels / dpi,
        5 => {
            return (pixels as ::core::ffi::c_double * 300.0f64 / dpi as ::core::ffi::c_double)
                as REAL;
        }
        6 => return pixels * mm_per_inch / dpi,
        _ => {
            FIXME!("Unhandled unit type: %d\n", unit as ::core::ffi::c_uint);
            return 0.0;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn units_scale(from: GpUnit, to: GpUnit, dpi: REAL, printer_display: BOOL) -> REAL {
    let mut pixels: REAL = units_to_pixels(1.0f32, from, dpi, printer_display);
    return pixels_to_units(pixels, to, dpi, printer_display);
}
#[no_mangle]
pub unsafe extern "C" fn calc_curve_bezier(pts: *const GpPointF, tension: REAL, x1: *mut REAL, y1: *mut REAL, x2: *mut REAL, y2: *mut REAL) {
    let mut xdiff: REAL = 0.0;
    let mut ydiff: REAL = 0.0;

    /* calculate tangent */
    xdiff = (*pts.offset(2 as isize)).X
        - (*pts.offset(0 as isize)).X;
    ydiff = (*pts.offset(2 as isize)).Y
        - (*pts.offset(0 as isize)).Y;

    /* apply tangent to get control points */
    *x1 = (*pts.offset(1 as isize)).X - tension * xdiff;
    *y1 = (*pts.offset(1 as isize)).Y - tension * ydiff;
    *x2 = (*pts.offset(1 as isize)).X + tension * xdiff;
    *y2 = (*pts.offset(1 as isize)).Y + tension * ydiff;
}
#[no_mangle]
pub unsafe extern "C" fn calc_curve_bezier_endp(mut xend: REAL, mut yend: REAL, mut xadj: REAL, mut yadj: REAL, mut tension: REAL, mut x: *mut REAL, mut y: *mut REAL) {
    *x = gdip_round(tension * (xadj - xend) + xend) as REAL;
    *y = gdip_round(tension * (yadj - yend) + yend) as REAL;
}
#[no_mangle]
pub unsafe extern "C" fn lengthen_path(path: *mut GpPath, len: INT) -> BOOL {
    /* initial allocation */
    if (*path).datalen == 0 {
        (*path).datalen = len * 2;

        (*path).pathdata.Points = calloc(
            (*path).datalen as usize,
            core::mem::size_of::<PointF>(),
        ) as *mut PointF;
        if (*path).pathdata.Points.is_null() {
            return FALSE;
        }

        (*path).pathdata.Types = calloc(
            1 as usize,
            (*path).datalen as usize,
        ) as *mut BYTE;
        if (*path).pathdata.Types.is_null() {
            free((*path).pathdata.Points as *mut core::ffi::c_void);
            return FALSE;
        }
    }
    /* reallocation, double size of arrays */
    else if (*path).datalen - (*path).pathdata.Count < len {
        while (*path).datalen - (*path).pathdata.Count < len {
            (*path).datalen *= 2;
        }

        (*path).pathdata.Points = realloc(
            (*path).pathdata.Points as *mut core::ffi::c_void,
            (*path).datalen as usize * core::mem::size_of::<PointF>(),
        ) as *mut PointF;
        if (*path).pathdata.Points.is_null() {
            return FALSE;
        }

        (*path).pathdata.Types = realloc(
            (*path).pathdata.Types as *mut core::ffi::c_void,
            (*path).datalen as usize,
        ) as *mut BYTE;
        if (*path).pathdata.Types.is_null() {
            return FALSE;
        }
    }

    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn convert_32bppARGB_to_32bppPARGB(mut width: UINT, mut height: UINT, mut dst_bits: *mut BYTE, mut dst_stride: INT, mut src_bits: *const BYTE, mut src_stride: INT) {
    let mut x: INT = 0;
    let mut y: INT = 0;
    y = 0 as INT;
    while (y as UINT) < height {
        let mut src: *const BYTE = src_bits.offset((y * src_stride) as isize);
        let mut dst: *mut BYTE = dst_bits.offset((y * dst_stride) as isize);
        x = 0 as INT;
        while (x as UINT) < width {
            let mut alpha: BYTE = *src.offset(3 as isize);
            let fresh15 = src;
            src = src.offset(1);
            let fresh16 = dst;
            dst = dst.offset(1);
            *fresh16 = ((*fresh15 as INT * alpha as INT + 127 as INT)
                / 255 as INT) as BYTE;
            let fresh17 = src;
            src = src.offset(1);
            let fresh18 = dst;
            dst = dst.offset(1);
            *fresh18 = ((*fresh17 as INT * alpha as INT + 127 as INT)
                / 255 as INT) as BYTE;
            let fresh19 = src;
            src = src.offset(1);
            let fresh20 = dst;
            dst = dst.offset(1);
            *fresh20 = ((*fresh19 as INT * alpha as INT + 127 as INT)
                / 255 as INT) as BYTE;
            let fresh21 = src;
            src = src.offset(1);
            let fresh22 = dst;
            dst = dst.offset(1);
            *fresh22 = *fresh21;
            x += 1;
        }
        y += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn delete_element(element: *mut region_element) {
    match (*element).type_ {
        0x10000001 => { // RegionDataPath
            GdipDeletePath((*element).elementdata.path);
        }
        0x10000000 | 0x10000002 | 0x10000003 => { // RegionDataRect, RegionDataEmptyRect, RegionDataInfiniteRect
        }
        _ => {
            delete_element((*element).elementdata.combine.left as *mut region_element);
            delete_element((*element).elementdata.combine.right as *mut region_element);
            free((*element).elementdata.combine.left as *mut ::core::ffi::c_void);
            free((*element).elementdata.combine.right as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_rectf(rc: *const RectF) -> *const ::core::ffi::c_char {
    if rc.is_null() {
        return b"(null)\0".as_ptr() as *const i8;
    }
    return wine_dbg_sprintf(
        b"(%0.2f,%0.2f,%0.2f,%0.2f)\0".as_ptr() as *const i8,
        (*rc).X as f64,
        (*rc).Y as f64,
        (*rc).Width as f64,
        (*rc).Height as f64,
    );
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_pointf(pt: *const PointF) -> *const ::core::ffi::c_char {
    if pt.is_null() {
        return b"(null)\0".as_ptr() as *const i8;
    }
    return wine_dbg_sprintf(
        b"(%0.2f,%0.2f)\0".as_ptr() as *const i8,
        (*pt).X as f64,
        (*pt).Y as f64,
    );
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_matrix(matrix: *const GpMatrix) -> *const ::core::ffi::c_char {
    if matrix.is_null() {
        return b"(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    return wine_dbg_sprintf(
        b"%p(%0.2f,%0.2f,%0.2f,%0.2f,%0.2f,%0.2f)\0".as_ptr() as *const core::ffi::c_char,
        matrix,
        (*matrix).matrix[0 as usize] as f64,
        (*matrix).matrix[1 as usize] as f64,
        (*matrix).matrix[2 as usize] as f64,
        (*matrix).matrix[3 as usize] as f64,
        (*matrix).matrix[4 as usize] as f64,
        (*matrix).matrix[5 as usize] as f64,
    );
}
