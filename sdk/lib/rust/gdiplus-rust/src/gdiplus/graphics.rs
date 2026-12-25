use crate::gdiplus::gdiplus::ARGB2BMP;
use crate::gdiplus::gdiplus::ARGB2COLORREF;
use crate::gdiplus::font::GdipCreateFontFromDC;
use crate::gdiplus::brush::GdipCreateSolidFill;
use crate::gdiplus::brush::GdipDeleteBrush;
use crate::gdiplus::font::GdipDeleteFont;
use crate::gdiplus::gdiplus::convert_32bppARGB_to_32bppPARGB;
use crate::gdiplus::gdiplus::debugstr_matrix;
use crate::gdiplus::gdiplus::debugstr_pointf;
use crate::gdiplus::gdiplus::debugstr_rectf;
use crate::gdiplus::gdiplus::delete_element;
use crate::gdiplus::gdiplus::gdiplus_atan2;
use crate::gdiplus::brush::get_hatch_data;
use crate::gdiplus::gdiplus::hresult_to_status;
use crate::gdiplus::gdiplus::units_scale;
use crate::gdiplus::gdiplus::units_to_pixels;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut DC_BACKGROUND_KEY: COLORREF = 0xd0b0c as ::core::ffi::c_int as COLORREF;

pub const ANCHOR_WIDTH: REAL = 2.0;

pub const MAX_ITERS: INT = 50;

pub type GraphicsContainerType = i32;
pub const BEGIN_CONTAINER: GraphicsContainerType = 0;
pub const SAVE_GRAPHICS: GraphicsContainerType = 1;

#[repr(C)]
pub struct _GraphicsContainerItem {
    pub entry: list,
    pub contid: GraphicsContainer,
    pub type_: GraphicsContainerType,

    pub smoothing: SmoothingMode,
    pub compqual: CompositingQuality,
    pub interpolation: InterpolationMode,
    pub compmode: CompositingMode,
    pub texthint: TextRenderingHint,
    pub scale: REAL,
    pub unit: GpUnit,
    pub pixeloffset: PixelOffsetMode,
    pub textcontrast: UINT,
    pub worldtrans: GpMatrix,
    pub clip: *mut GpRegion,
    pub origin_x: INT,
    pub origin_y: INT,
}
pub type GraphicsContainerItem = _GraphicsContainerItem;

#[repr(C)]
pub struct measure_ranges_args {
    pub regions: *mut *mut GpRegion,
    pub rel_width: REAL,
    pub rel_height: REAL,
}

#[repr(C)]
pub struct measure_string_args {
    pub bounds: *mut RectF,
    pub codepointsfitted: *mut INT,
    pub linesfilled: *mut INT,
    pub rel_width: REAL,
    pub rel_height: REAL,
}

#[repr(C)]
pub struct draw_string_args {
    pub brush: *const GpBrush,
    pub x: REAL,
    pub y: REAL,
    pub rel_width: REAL,
    pub rel_height: REAL,
    pub ascent: REAL,
}

const InvalidParameter: GpStatus = 2; // GpStatus InvalidParameter

// Status NotImplemented is 6 (gdiplusgpstubs.h); this read 3, OutOfMemory.
const NotImplemented: GpStatus = Status_NotImplemented;
#[no_mangle]
pub unsafe extern "C" fn gdi_dc_acquire(graphics: *mut GpGraphics, hdc: *mut HDC) -> GpStatus {
    if !(*graphics).hdc.is_null() {
        *hdc = (*graphics).hdc;
        (*graphics).hdc_refs += 1;
        return Ok_0;
    } else if (*graphics).owndc != 0 {
        *hdc = GetDC((*graphics).hwnd);
        (*graphics).hdc = *hdc;
        if (*graphics).hdc.is_null() {
            return OutOfMemory;
        }
        (*graphics).hdc_refs += 1;
        return Ok_0;
    }

    *hdc = core::ptr::null_mut();
    return InvalidParameter;
}
#[no_mangle]
pub unsafe extern "C" fn gdi_dc_release(graphics: *mut GpGraphics, hdc: HDC) {
    assert!((*graphics).hdc_refs > 0);
    (*graphics).hdc_refs -= 1;

    if (*graphics).owndc != 0 && (*graphics).hdc_refs == 0 {
        assert!((*graphics).hdc == hdc);
        (*graphics).hdc = core::ptr::null_mut();
        ReleaseDC((*graphics).hwnd, hdc);
    }
}

unsafe extern "C" fn convert_path_point_type(type_: BYTE) -> BYTE {
    let mut ret: BYTE;
    // PathPointTypePathTypeMask = 0x07; cases are PathPointTypeBezier (3),
    // PathPointTypeLine (1), PathPointTypeStart (0).
    match type_ & 0x07 {
        3 => {
            ret = PT_BEZIERTO as BYTE;
        }
        1 => {
            ret = PT_LINETO as BYTE;
        }
        0 => {
            ret = PT_MOVETO as BYTE;
        }
        _ => {
            ERR!("Bad point type\n");
            return 0;
        }
    }

    // PathPointTypeCloseSubpath = 0x80
    if type_ & 0x80 != 0 {
        ret |= PT_CLOSEFIGURE as BYTE;
    }

    return ret;
}

unsafe extern "C" fn get_gdi_brush_color(brush: *const GpBrush) -> COLORREF {
    let mut argb: ARGB = 0;
    match (*brush).bt as u32 {
        0 => {
            // BrushTypeSolidColor
            let sf: *const GpSolidFill = brush as *const GpSolidFill;
            argb = (*sf).color;
        }
        1 => {
            // BrushTypeHatchFill
            let hatch: *const GpHatch = brush as *const GpHatch;
            argb = (*hatch).forecol;
        }
        4 => {
            // BrushTypeLinearGradient
            let line: *const GpLineGradient = brush as *const GpLineGradient;
            argb = (*line).startcolor;
        }
        3 => {
            // BrushTypePathGradient
            let grad: *const GpPathGradient = brush as *const GpPathGradient;
            argb = (*grad).centercolor;
        }
        _ => {
            FIXME!("unhandled brush type %d\n", (*brush).bt);
            argb = 0;
        }
    }
    return ARGB2COLORREF(argb);
}

unsafe extern "C" fn is_metafile_graphics(graphics: *const GpGraphics) -> BOOL {
    return ((!(*graphics).image.is_null())
        && ((*graphics).image_type as u32 == ImageTypeMetafile as u32)) as BOOL;
}

unsafe extern "C" fn init_hatch_palette(hatch_palette: *mut ARGB, fore_color: ARGB, back_color: ARGB) {
    /* Pass the center of a 45-degree diagonal line with width of one unit through the
     * center of a unit square, and the portion of the square that will be covered will
     * equal sqrt(2) - 1/2.  The covered portion for adjacent squares will be 1/4. */
    *hatch_palette.offset(0 as isize) = back_color;
    *hatch_palette.offset(1 as isize) = blend_colors(back_color, fore_color, 0.25f32);
    *hatch_palette.offset(2 as isize) = blend_colors(back_color, fore_color, (sqrt(2.0f64) - 0.5f64) as REAL);
    *hatch_palette.offset(3 as isize) = fore_color;
}

unsafe extern "C" fn create_hatch_bitmap(hatch: *const GpHatch, origin_x: INT, origin_y: INT) -> HBITMAP {
    let mut hbmp: HBITMAP = core::ptr::null_mut();
    let mut bmih: BITMAPINFOHEADER = core::mem::zeroed();
    let mut bits: *mut DWORD = core::ptr::null_mut();
    let mut x: core::ffi::c_int = 0;
    let mut y: core::ffi::c_int = 0;

    bmih.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bmih.biWidth = 8 as LONG;
    bmih.biHeight = 8 as LONG;
    bmih.biPlanes = 1 as WORD;
    bmih.biBitCount = 32 as WORD;
    bmih.biCompression = BI_RGB as DWORD;
    bmih.biSizeImage = 0 as DWORD;

    hbmp = CreateDIBSection(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(bmih) as *mut BITMAPINFO,
        DIB_RGB_COLORS as UINT,
        core::ptr::addr_of_mut!(bits) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
        0 as DWORD,
    );
    if !hbmp.is_null() {
        let mut hatch_data: *const u8 = core::ptr::null();

        if get_hatch_data((*hatch).hatchstyle, core::ptr::addr_of_mut!(hatch_data)) == Ok_0 {
            let mut hatch_palette: [ARGB; 4] = [0; 4];
            init_hatch_palette(
                core::ptr::addr_of_mut!(hatch_palette) as *mut ARGB,
                (*hatch).forecol,
                (*hatch).backcol,
            );

            /* Anti-aliasing is only specified for diagonal hatch patterns.
             * This implementation repeats the pattern, shifts as needed,
             * then uses bitmask 1 to check the pixel value, and the 0x82
             * bitmask to check the adjacent pixel values, to determine the
             * degree of shading needed. */
            y = 0;
            while y < 8 {
                let hy: core::ffi::c_int = (y + origin_y) & 7;
                let hx: core::ffi::c_int = origin_x & 7;
                let mut row: core::ffi::c_uint =
                    ((0x10101 * (*hatch_data.offset(hy as isize)) as core::ffi::c_int) >> hx)
                        as core::ffi::c_uint;

                x = 0;
                while x < 8 {
                    let mut index: core::ffi::c_int;
                    if *hatch_data.offset(8 as isize) != 0 {
                        index = if (row & 1) != 0 {
                            2
                        } else if (row & 0x82) != 0 {
                            1
                        } else {
                            0
                        };
                    } else {
                        index = if (row & 1) != 0 {
                            3
                        } else {
                            0
                        };
                    }
                    *bits.offset((y * 8 + 7 - x) as isize) =
                        hatch_palette[index as usize];
                    x += 1;
                    row >>= 1;
                }
                y += 1;
            }
        } else {
            FIXME!("Unimplemented hatch style %d\n", (*hatch).hatchstyle);
            y = 0;
            while y < 64 {
                *bits.offset(y as isize) = (*hatch).forecol;
                y += 1;
            }
        }
    }

    return hbmp;
}

unsafe extern "C" fn create_gdi_logbrush(brush: *const GpBrush, lb: *mut LOGBRUSH, origin_x: INT, origin_y: INT) -> GpStatus {
    match (*brush).bt as u32 {
        0 => {
            let sf: *const GpSolidFill = brush as *const GpSolidFill;
            (*lb).lbStyle = BS_SOLID as UINT;
            (*lb).lbColor = ARGB2COLORREF((*sf).color);
            (*lb).lbHatch = 0;
            return Ok_0;
        }
        1 => {
            let hatch: *const GpHatch = brush as *const GpHatch;
            let mut hbmp: HBITMAP = core::ptr::null_mut();
            hbmp = create_hatch_bitmap(hatch, origin_x, origin_y);
            if hbmp.is_null() {
                return OutOfMemory;
            }
            (*lb).lbStyle = BS_PATTERN as UINT;
            (*lb).lbColor = 0;
            (*lb).lbHatch = hbmp as ULONG_PTR;
            return Ok_0;
        }
        _ => {
            FIXME!("unhandled brush type %d\n", (*brush).bt);
            (*lb).lbStyle = BS_SOLID as UINT;
            (*lb).lbColor = get_gdi_brush_color(brush);
            (*lb).lbHatch = 0;
            return Ok_0;
        }
    }
}

unsafe extern "C" fn free_gdi_logbrush(mut lb: *mut LOGBRUSH) -> GpStatus {
    match (*lb).lbStyle as INT {
        BS_PATTERN => {
            DeleteObject((*lb).lbHatch as usize as HGDIOBJ);
        }
        _ => {}
    }
    return Ok_0;
}

unsafe extern "C" fn create_gdi_brush(brush: *const GpBrush, origin_x: INT, origin_y: INT) -> HBRUSH {
    let mut lb: LOGBRUSH = core::mem::zeroed();
    let mut gdibrush: HBRUSH = core::ptr::null_mut();

    if create_gdi_logbrush(brush, core::ptr::addr_of_mut!(lb), origin_x, origin_y) != 0 /* Ok_0 */ {
        return core::ptr::null_mut();
    }

    gdibrush = CreateBrushIndirect(core::ptr::addr_of_mut!(lb));
    free_gdi_logbrush(core::ptr::addr_of_mut!(lb));

    return gdibrush;
}

unsafe extern "C" fn prepare_dc(graphics: *mut GpGraphics, hdc: HDC, pen: *mut GpPen) -> INT {
    let mut lb: LOGBRUSH = core::mem::zeroed();
    let mut gdipen: HPEN = core::ptr::null_mut();
    let mut width: REAL = 0.0;
    let mut save_state: INT = 0;
    let mut i: INT = 0;
    let mut numdashes: INT = 0;
    let mut pt: [GpPointF; 2] = core::mem::zeroed();
    let mut dash_array: [DWORD; MAX_DASHLEN as usize] = core::mem::zeroed();

    save_state = SaveDC(hdc) as INT;

    EndPath(hdc);

    if (*pen).unit as u32 == UnitPixel as u32 {
        width = (*pen).width;
    } else {
        let mut scale_x: REAL = 0.0;
        let mut scale_y: REAL = 0.0;
        /* Get an estimate for the amount the pen width is affected by the world
         * transform. (This is similar to what some of the wine drivers do.) */
        scale_x = (*graphics).worldtrans.matrix[0 as usize]
            + (*graphics).worldtrans.matrix[2 as usize];
        scale_y = (*graphics).worldtrans.matrix[1 as usize]
            + (*graphics).worldtrans.matrix[3 as usize];

        width = (hypotf(scale_x as f32, scale_y as f32) as f64
            / sqrt(2.0f64)) as REAL;

        width *= units_to_pixels(
            (*pen).width,
            (if (*pen).unit as u32 == UnitWorld as u32 {
                (*graphics).unit as u32
            } else {
                (*pen).unit as u32
            }) as GpUnit,
            (*graphics).xres,
            (*graphics).printer_display,
        );
        width *= (*graphics).scale;

        pt[0 as usize].X = 0.0;
        pt[0 as usize].Y = 0.0;
        pt[1 as usize].X = 1.0;
        pt[1 as usize].Y = 1.0;
        gdip_transform_points(
            graphics,
            WineCoordinateSpaceGdiDevice,
            CoordinateSpaceDevice,
            core::ptr::addr_of_mut!(pt) as *mut GpPointF,
            2,
        );
        width *= (hypotf(
            pt[1 as usize].X as f32 - pt[0 as usize].X as f32,
            pt[1 as usize].Y as f32 - pt[0 as usize].Y as f32,
        ) as f64
            / sqrt(2.0f64)) as REAL;
    }

    if (*pen).dash as u32 == DashStyleCustom as u32 {
        numdashes = min!((*pen).numdashes as INT, MAX_DASHLEN) as INT;

        i = 0;
        while i < numdashes {
            dash_array[i as usize] =
                gdip_round(width * *(*pen).dashes.offset(i as isize)) as DWORD;
            i += 1;
        }

        create_gdi_logbrush(
            (*pen).brush,
            core::ptr::addr_of_mut!(lb),
            (*graphics).origin_x,
            (*graphics).origin_y,
        );
        gdipen = ExtCreatePen(
            (*pen).style as DWORD,
            gdip_round(width) as DWORD,
            core::ptr::addr_of_mut!(lb),
            numdashes as DWORD,
            core::ptr::addr_of_mut!(dash_array) as *mut DWORD,
        );
        free_gdi_logbrush(core::ptr::addr_of_mut!(lb));
    } else {
        create_gdi_logbrush(
            (*pen).brush,
            core::ptr::addr_of_mut!(lb),
            (*graphics).origin_x,
            (*graphics).origin_y,
        );
        gdipen = ExtCreatePen(
            (*pen).style as DWORD,
            gdip_round(width) as DWORD,
            core::ptr::addr_of_mut!(lb),
            0 as DWORD,
            core::ptr::null_mut(),
        );
        free_gdi_logbrush(core::ptr::addr_of_mut!(lb));
    }

    SelectObject(hdc, gdipen as HGDIOBJ);

    return save_state;
}

unsafe extern "C" fn restore_dc(graphics: *mut GpGraphics, hdc: HDC, state: INT) {
    DeleteObject(SelectObject(hdc, GetStockObject(NULL_PEN)));
    RestoreDC(hdc, state);
}

unsafe extern "C" fn round_points(pti: *mut POINT, ptf: *mut GpPointF, count: INT) {
    let mut i: INT = 0;
    while i < count {
        if isnan!((*ptf.offset(i as isize)).X) != 0 {
            (*pti.offset(i as isize)).x = 0;
        } else {
            (*pti.offset(i as isize)).x = gdip_round((*ptf.offset(i as isize)).X) as LONG;
        }

        if isnan!((*ptf.offset(i as isize)).Y) != 0 {
            (*pti.offset(i as isize)).y = 0;
        } else {
            (*pti.offset(i as isize)).y = gdip_round((*ptf.offset(i as isize)).Y) as LONG;
        }
        i += 1;
    }
}

unsafe extern "C" fn gdi_alpha_blend(
    mut graphics: *mut GpGraphics,
    mut dst_x: INT,
    mut dst_y: INT,
    mut dst_width: INT,
    mut dst_height: INT,
    mut hdc: HDC,
    mut src_x: INT,
    mut src_y: INT,
    mut src_width: INT,
    mut src_height: INT,
) {
    let mut dst_hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut comp_mode: CompositingMode = CompositingModeSourceOver;
    let mut technology: INT = 0;
    let mut shadeblendcaps: INT = 0;
    gdi_dc_acquire(graphics, &raw mut dst_hdc);
    technology = GetDeviceCaps(dst_hdc, TECHNOLOGY) as INT;
    shadeblendcaps = GetDeviceCaps(dst_hdc, SHADEBLENDCAPS) as INT;
    GdipGetCompositingMode(graphics, &raw mut comp_mode);
    if technology == DT_RASPRINTER && shadeblendcaps == SB_NONE
        || comp_mode as ::core::ffi::c_uint
            == CompositingModeSourceCopy as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_TRACE!("alpha blending not supported by device, fallback to StretchBlt\n");
        StretchBlt(
            dst_hdc,
            dst_x as ::core::ffi::c_int,
            dst_y as ::core::ffi::c_int,
            dst_width as ::core::ffi::c_int,
            dst_height as ::core::ffi::c_int,
            hdc,
            src_x as ::core::ffi::c_int,
            src_y as ::core::ffi::c_int,
            src_width as ::core::ffi::c_int,
            src_height as ::core::ffi::c_int,
            SRCCOPY as DWORD,
        );
    } else {
        let mut bf: BLENDFUNCTION = _BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 0,
            AlphaFormat: 0,
        };
        bf.BlendOp = AC_SRC_OVER as BYTE;
        bf.BlendFlags = 0 as BYTE;
        bf.SourceConstantAlpha = 255 as BYTE;
        bf.AlphaFormat = AC_SRC_ALPHA as BYTE;
        GdiAlphaBlend(
            dst_hdc,
            dst_x as ::core::ffi::c_int,
            dst_y as ::core::ffi::c_int,
            dst_width as ::core::ffi::c_int,
            dst_height as ::core::ffi::c_int,
            hdc,
            src_x as ::core::ffi::c_int,
            src_y as ::core::ffi::c_int,
            src_width as ::core::ffi::c_int,
            src_height as ::core::ffi::c_int,
            bf,
        );
    }
    gdi_dc_release(graphics, dst_hdc);
}

unsafe extern "C" fn get_clip_hrgn(mut graphics: *mut GpGraphics, mut hrgn: *mut HRGN) -> GpStatus {
    let mut rgn: *mut GpRegion = core::ptr::null_mut();
    let mut transform: GpMatrix = core::mem::zeroed();
    let mut stat: GpStatus;
    let mut identity: BOOL = 0;

    stat = get_graphics_transform(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceDevice, core::ptr::addr_of_mut!(transform));

    if stat == Ok_0 {
        stat = GdipIsMatrixIdentity(core::ptr::addr_of_mut!(transform), core::ptr::addr_of_mut!(identity));
    }

    if stat == Ok_0 {
        stat = GdipCloneRegion((*graphics).clip, core::ptr::addr_of_mut!(rgn));
    }

    if stat == Ok_0 {
        if identity == 0 {
            stat = GdipTransformRegion(rgn, core::ptr::addr_of_mut!(transform));
        }

        if stat == Ok_0 {
            stat = GdipGetRegionHRgn(rgn, core::ptr::null_mut(), hrgn);
        }

        GdipDeleteRegion(rgn);
    }

    if stat == Ok_0 && !(*graphics).gdi_clip.is_null() {
        if !(*hrgn).is_null() {
            CombineRgn(*hrgn, *hrgn, (*graphics).gdi_clip, RGN_AND);
        } else {
            *hrgn = CreateRectRgn(0, 0, 0, 0);
            CombineRgn(*hrgn, (*graphics).gdi_clip, (*graphics).gdi_clip, RGN_COPY);
        }
    }

    return stat;
}

unsafe extern "C" fn alpha_blend_bmp_pixels(
    mut graphics: *mut GpGraphics,
    mut dst_x: INT,
    mut dst_y: INT,
    mut src: *const BYTE,
    mut src_width: INT,
    mut src_height: INT,
    mut src_stride: INT,
    fmt: PixelFormat,
) -> GpStatus {
    let mut dst_bitmap: *mut GpBitmap = (*graphics).image as *mut GpBitmap;
    let mut x: INT = 0;
    let mut y: INT = 0;
    let mut comp_mode: CompositingMode = (*graphics).compmode;
    y = 0 as INT;
    while y < src_height {
        x = 0 as INT;
        while x < src_width {
            let mut dst_color: ARGB = 0;
            let mut src_color: ARGB = 0;
            src_color = *(src.offset((src_stride * y) as isize) as *mut ARGB).offset(x as isize);
            if comp_mode as ::core::ffi::c_uint
                == CompositingModeSourceCopy as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if src_color as ::core::ffi::c_uint & 0xff000000 as ::core::ffi::c_uint == 0 {
                    GdipBitmapSetPixel(dst_bitmap, x + dst_x, y + dst_y, 0 as ARGB);
                } else {
                    GdipBitmapSetPixel(dst_bitmap, x + dst_x, y + dst_y, src_color);
                }
            } else if !(src_color as ::core::ffi::c_uint & 0xff000000 as ::core::ffi::c_uint == 0) {
                GdipBitmapGetPixel(dst_bitmap, x + dst_x, y + dst_y, core::ptr::addr_of_mut!(dst_color));
                if fmt as ::core::ffi::c_int & PixelFormatPAlpha != 0 {
                    GdipBitmapSetPixel(
                        dst_bitmap,
                        x + dst_x,
                        y + dst_y,
                        color_over_fgpremult(dst_color, src_color),
                    );
                } else {
                    GdipBitmapSetPixel(
                        dst_bitmap,
                        x + dst_x,
                        y + dst_y,
                        color_over(dst_color, src_color),
                    );
                }
            }
            x += 1;
        }
        y += 1;
    }
    return Ok_0;
}

unsafe extern "C" fn alpha_blend_hdc_pixels(
    mut graphics: *mut GpGraphics,
    mut dst_x: INT,
    mut dst_y: INT,
    mut src: *const BYTE,
    mut src_width: INT,
    mut src_height: INT,
    mut src_stride: INT,
    mut fmt: PixelFormat,
) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut hbitmap: HBITMAP = core::ptr::null_mut();
    let mut bih: BITMAPINFOHEADER = core::mem::zeroed();
    let mut temp_bits: *mut BYTE = core::ptr::null_mut();

    hdc = CreateCompatibleDC(core::ptr::null_mut());

    bih.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bih.biWidth = src_width;
    bih.biHeight = -src_height;
    bih.biPlanes = 1;
    bih.biBitCount = 32;
    bih.biCompression = BI_RGB as DWORD;
    bih.biSizeImage = 0;
    bih.biXPelsPerMeter = 0;
    bih.biYPelsPerMeter = 0;
    bih.biClrUsed = 0;
    bih.biClrImportant = 0;

    hbitmap = CreateDIBSection(
        hdc,
        core::ptr::addr_of_mut!(bih) as *mut BITMAPINFO,
        DIB_RGB_COLORS as UINT,
        core::ptr::addr_of_mut!(temp_bits) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
        0,
    );

    'done: {
        if hbitmap.is_null() || temp_bits.is_null() {
            break 'done;
        }

        if (!(*graphics).hdc.is_null()
            && GetDeviceCaps((*graphics).hdc, TECHNOLOGY) == DT_RASPRINTER
            && GetDeviceCaps((*graphics).hdc, SHADEBLENDCAPS) == SB_NONE)
            || (fmt as ::core::ffi::c_int & PixelFormatPAlpha) != 0
        {
            memcpy(
                temp_bits as *mut core::ffi::c_void,
                src as *const core::ffi::c_void,
                (src_width * src_height * 4) as usize,
            );
        } else {
            convert_32bppARGB_to_32bppPARGB(
                src_width as UINT,
                src_height as UINT,
                temp_bits,
                4 * src_width,
                src,
                src_stride,
            );
        }

        SelectObject(hdc, hbitmap as HGDIOBJ);
        gdi_alpha_blend(
            graphics,
            dst_x,
            dst_y,
            src_width,
            src_height,
            hdc,
            0,
            0,
            src_width,
            src_height,
        );

        DeleteObject(hbitmap as HGDIOBJ);
    }

    DeleteDC(hdc);

    return Ok_0;
}

unsafe extern "C" fn alpha_blend_pixels_hrgn(graphics: *mut GpGraphics, dst_x: INT, dst_y: INT, src: *const BYTE, src_width: INT, src_height: INT, src_stride: INT, hregion: HRGN, fmt: PixelFormat) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    if !(*graphics).image.is_null()
        && (*(*graphics).image).type_ as ::core::ffi::c_uint
            == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut i: DWORD = 0;
        let mut size: ::core::ffi::c_int = 0;
        let mut rgndata: *mut RGNDATA = ::core::ptr::null_mut::<RGNDATA>();
        let mut rects: *mut RECT = ::core::ptr::null_mut::<RECT>();
        let mut hrgn: HRGN = ::core::ptr::null_mut::<HRGN__>();
        let mut visible_rgn: HRGN = ::core::ptr::null_mut::<HRGN__>();
        hrgn = CreateRectRgn(
            dst_x as ::core::ffi::c_int,
            dst_y as ::core::ffi::c_int,
            dst_x as ::core::ffi::c_int + src_width as ::core::ffi::c_int,
            dst_y as ::core::ffi::c_int + src_height as ::core::ffi::c_int,
        );
        if hrgn.is_null() {
            return OutOfMemory;
        }
        stat = get_clip_hrgn(graphics, core::ptr::addr_of_mut!(visible_rgn));
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            DeleteObject(hrgn as HGDIOBJ);
            return stat;
        }
        if !visible_rgn.is_null() {
            CombineRgn(hrgn, hrgn, visible_rgn, RGN_AND);
            DeleteObject(visible_rgn as HGDIOBJ);
        }
        if !hregion.is_null() {
            CombineRgn(hrgn, hrgn, hregion, RGN_AND);
        }
        size = GetRegionData(hrgn, 0 as DWORD, ::core::ptr::null_mut::<_RGNDATA>())
            as ::core::ffi::c_int;
        rgndata = malloc(size as size_t) as *mut RGNDATA;
        if rgndata.is_null() {
            DeleteObject(hrgn as HGDIOBJ);
            return OutOfMemory;
        }
        GetRegionData(hrgn, size as DWORD, rgndata as LPRGNDATA);
        rects = core::ptr::addr_of_mut!((*rgndata).Buffer) as *mut ::core::ffi::c_char as *mut RECT;
        i = 0;
        while stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
            && i < (*rgndata).rdh.nCount
        {
            stat = alpha_blend_bmp_pixels(
                graphics,
                (*rects.offset(i as isize)).left as INT,
                (*rects.offset(i as isize)).top as INT,
                src.offset(
                    (((*rects.offset(i as isize)).left as INT - dst_x) * 4
                        + ((*rects.offset(i as isize)).top as INT - dst_y) * src_stride)
                        as isize,
                ) as *const BYTE,
                (*rects.offset(i as isize)).right as INT - (*rects.offset(i as isize)).left as INT,
                (*rects.offset(i as isize)).bottom as INT - (*rects.offset(i as isize)).top as INT,
                src_stride,
                fmt,
            );
            i = i.wrapping_add(1);
        }
        free(rgndata as *mut ::core::ffi::c_void);
        DeleteObject(hrgn as HGDIOBJ);
        return stat;
    } else if is_metafile_graphics(graphics) != 0 {
        ERR!("This should not be used for metafiles; fix caller\n");
        return NotImplemented;
    } else {
        let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
        let mut hrgn_0: HRGN = ::core::ptr::null_mut::<HRGN__>();
        let mut save: ::core::ffi::c_int = 0;
        stat = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        stat = get_clip_hrgn(graphics, core::ptr::addr_of_mut!(hrgn_0));
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            gdi_dc_release(graphics, hdc);
            return stat;
        }
        save = SaveDC(hdc);
        ExtSelectClipRgn(hdc, hrgn_0, RGN_COPY);
        if !hregion.is_null() {
            ExtSelectClipRgn(hdc, hregion, RGN_AND);
        }
        stat = alpha_blend_hdc_pixels(
            graphics, dst_x, dst_y, src, src_width, src_height, src_stride, fmt,
        );
        RestoreDC(hdc, save);
        DeleteObject(hrgn_0 as HGDIOBJ);
        gdi_dc_release(graphics, hdc);
        return stat;
    }
}

unsafe extern "C" fn alpha_blend_pixels(
    graphics: *mut GpGraphics,
    dst_x: INT,
    dst_y: INT,
    src: *const BYTE,
    src_width: INT,
    src_height: INT,
    src_stride: INT,
    fmt: PixelFormat,
) -> GpStatus {
    return alpha_blend_pixels_hrgn(
        graphics,
        dst_x,
        dst_y,
        src,
        src_width,
        src_height,
        src_stride,
        core::ptr::null_mut(),
        fmt,
    );
}

unsafe extern "C" fn blend_colors(start: ARGB, end: ARGB, position: REAL) -> ARGB {
    let mut start_a: INT;
    let mut end_a: INT;
    let mut final_a: INT;
    let mut pos: INT;

    pos = gdip_round(position * 0xff as REAL);

    start_a = (((start >> 24) & 0xff).wrapping_mul((pos ^ 0xff) as ARGB)) as INT;
    end_a = (((end >> 24) & 0xff).wrapping_mul(pos as ARGB)) as INT;

    final_a = start_a + end_a;

    if final_a < 0xff {
        return 0;
    }

    return (((final_a / 0xff) << 24) as ARGB)
        | (((((start >> 16) & 0xff).wrapping_mul(start_a as ARGB))
            .wrapping_add(((end >> 16) & 0xff).wrapping_mul(end_a as ARGB)))
            .wrapping_div(final_a as ARGB)
            << 16)
        | (((((start >> 8) & 0xff).wrapping_mul(start_a as ARGB))
            .wrapping_add(((end >> 8) & 0xff).wrapping_mul(end_a as ARGB)))
            .wrapping_div(final_a as ARGB)
            << 8)
        | ((start & 0xff).wrapping_mul(start_a as ARGB)
            .wrapping_add((end & 0xff).wrapping_mul(end_a as ARGB)))
            .wrapping_div(final_a as ARGB);
}

unsafe extern "C" fn blend_line_gradient(mut brush: *mut GpLineGradient, mut position: REAL) -> ARGB {
    let mut blendfac: REAL = 0.0;

    /* clamp to between 0.0 and 1.0, using the wrap mode */
    position = (position - (*brush).rect.X) / (*brush).rect.Width;
    if (*brush).wrap as ::core::ffi::c_uint
        == WrapModeTile as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        position = fmodf(position as ::core::ffi::c_float, 1.0f32) as REAL;
        if position < 0.0f32 {
            position += 1.0f32;
        }
    } else {
        position = fmodf(position as ::core::ffi::c_float, 2.0f32) as REAL;
        if position < 0.0f32 {
            position += 2.0f32;
        }
        if position > 1.0f32 {
            position = 2.0f32 - position;
        }
    }

    if (*brush).blendcount == 1 {
        blendfac = position;
    } else {
        let mut i: ::core::ffi::c_int = 1;
        let mut left_blendpos: REAL = 0.0;
        let mut left_blendfac: REAL = 0.0;
        let mut right_blendpos: REAL = 0.0;
        let mut right_blendfac: REAL = 0.0;
        let mut range: REAL = 0.0;

        /* locate the blend positions surrounding this position */
        while position > *(*brush).blendpos.offset(i as isize) {
            i += 1;
        }

        /* interpolate between the blend positions */
        left_blendpos = *(*brush)
            .blendpos
            .offset((i - 1) as isize);
        left_blendfac = *(*brush)
            .blendfac
            .offset((i - 1) as isize);
        right_blendpos = *(*brush).blendpos.offset(i as isize);
        right_blendfac = *(*brush).blendfac.offset(i as isize);
        range = right_blendpos - left_blendpos;
        blendfac = (left_blendfac * (right_blendpos - position)
            + right_blendfac * (position - left_blendpos))
            / range;
    }

    if (*brush).pblendcount == 0 {
        return blend_colors((*brush).startcolor, (*brush).endcolor, blendfac);
    } else {
        let mut i: ::core::ffi::c_int = 1;
        let mut left_blendcolor: ARGB = 0;
        let mut right_blendcolor: ARGB = 0;
        let mut left_blendpos: REAL = 0.0;
        let mut right_blendpos: REAL = 0.0;

        /* locate the blend colors surrounding this position */
        while blendfac > *(*brush).pblendpos.offset(i as isize) {
            i += 1;
        }

        /* interpolate between the blend colors */
        left_blendpos = *(*brush)
            .pblendpos
            .offset((i - 1) as isize);
        left_blendcolor = *(*brush)
            .pblendcolor
            .offset((i - 1) as isize);
        right_blendpos = *(*brush).pblendpos.offset(i as isize);
        right_blendcolor = *(*brush).pblendcolor.offset(i as isize);
        blendfac = (blendfac - left_blendpos) / (right_blendpos - left_blendpos);
        return blend_colors(left_blendcolor, right_blendcolor, blendfac);
    }
}

unsafe extern "C" fn round_color_matrix(
    matrix: *const ColorMatrix,
    values: *mut [::core::ffi::c_int; 5],
) -> BOOL {
    /* Convert floating point color matrix to int[5][5], return TRUE if it's an identity */
    let mut identity: BOOL = TRUE;
    let mut i: ::core::ffi::c_int;
    let mut j: ::core::ffi::c_int;

    i = 0;
    while i < 4 {
        j = 0;
        while j < 5 {
            if (*matrix).m[j as usize][i as usize] as ::core::ffi::c_double
                != (if i == j { 1.0f64 } else { 0.0f64 })
            {
                identity = FALSE;
            }
            (*values.offset(j as isize))[i as usize] =
                gdip_round(
                    ((*matrix).m[j as usize][i as usize] as ::core::ffi::c_double * 256.0f64) as REAL,
                ) as ::core::ffi::c_int;
            j += 1;
        }
        i += 1;
    }

    return identity;
}

unsafe extern "C" fn transform_color(mut color: ARGB, mut matrix: *mut [::core::ffi::c_int; 5]) -> ARGB {
    let mut val: [::core::ffi::c_int; 5] = [0; 5];
    let mut res: [::core::ffi::c_int; 4] = [0; 4];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_uchar = 0;
    let mut r: ::core::ffi::c_uchar = 0;
    let mut g: ::core::ffi::c_uchar = 0;
    let mut b: ::core::ffi::c_uchar = 0;

    val[0 as usize] = (((color >> 16) & 0xff as ARGB) as ::core::ffi::c_int); /* red */
    val[1 as usize] = (((color >> 8) & 0xff as ARGB) as ::core::ffi::c_int); /* green */
    val[2 as usize] = ((color & 0xff as ARGB) as ::core::ffi::c_int); /* blue */
    val[3 as usize] = (((color >> 24) & 0xff as ARGB) as ::core::ffi::c_int); /* alpha */
    val[4 as usize] = 255; /* translation */

    i = 0;
    while i < 4 {
        res[i as usize] = 0;

        j = 0;
        while j < 5 {
            res[i as usize] += (*matrix.offset(j as isize))[i as usize] * val[j as usize];
            j += 1;
        }
        i += 1;
    }

    a = min!(max!(res[3 as usize] / 256, 0), 255) as ::core::ffi::c_uchar;
    r = min!(max!(res[0 as usize] / 256, 0), 255) as ::core::ffi::c_uchar;
    g = min!(max!(res[1 as usize] / 256, 0), 255) as ::core::ffi::c_uchar;
    b = min!(max!(res[2 as usize] / 256, 0), 255) as ::core::ffi::c_uchar;

    return (((a as ARGB) << 24)
        | ((r as ARGB) << 16)
        | ((g as ARGB) << 8)
        | (b as ARGB)) as ARGB;
}

unsafe extern "C" fn color_is_gray(mut color: ARGB) -> BOOL {
    let mut r: ::core::ffi::c_uchar = 0;
    let mut g: ::core::ffi::c_uchar = 0;
    let mut b: ::core::ffi::c_uchar = 0;
    r = ((color >> 16) & 0xff) as ::core::ffi::c_uchar;
    g = ((color >> 8) & 0xff) as ::core::ffi::c_uchar;
    b = (color & 0xff) as ::core::ffi::c_uchar;
    return (r as ::core::ffi::c_int == g as ::core::ffi::c_int
        && g as ::core::ffi::c_int == b as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn apply_image_attributes(attributes: *const GpImageAttributes, data: LPBYTE, width: UINT, height: UINT, stride: INT, type_0: ColorAdjustType, fmt: PixelFormat) -> PixelFormat {
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut i: INT = 0;

    if ((*attributes).noop[type_0 as usize] as u32 == IMAGEATTR_NOOP_UNDEFINED as u32
        && (*attributes).noop[ColorAdjustTypeDefault as usize] as u32 == IMAGEATTR_NOOP_SET as u32)
        || (*attributes).noop[type_0 as usize] as u32 == IMAGEATTR_NOOP_SET as u32
    {
        return fmt;
    }

    if (*attributes).colorkeys[type_0 as usize].enabled != 0
        || (*attributes).colorkeys[ColorAdjustTypeDefault as usize].enabled != 0
    {
        let mut key: *const color_key = core::ptr::null::<color_key>();
        let mut min_blue: BYTE = 0;
        let mut min_green: BYTE = 0;
        let mut min_red: BYTE = 0;
        let mut max_blue: BYTE = 0;
        let mut max_green: BYTE = 0;
        let mut max_red: BYTE = 0;

        if data.is_null() || fmt != PixelFormat32bppARGB {
            return PixelFormat32bppARGB;
        }

        if (*attributes).colorkeys[type_0 as usize].enabled != 0 {
            key = (core::ptr::addr_of!((*attributes).colorkeys) as *const color_key)
                .offset(type_0 as isize) as *const color_key;
        } else {
            key = (core::ptr::addr_of!((*attributes).colorkeys) as *const color_key)
                .offset(ColorAdjustTypeDefault as isize) as *const color_key;
        }

        min_blue = ((*key).low & 0xff as ARGB) as BYTE;
        min_green = (((*key).low >> 8) & 0xff as ARGB) as BYTE;
        min_red = (((*key).low >> 16) & 0xff as ARGB) as BYTE;

        max_blue = ((*key).high & 0xff as ARGB) as BYTE;
        max_green = (((*key).high >> 8) & 0xff as ARGB) as BYTE;
        max_red = (((*key).high >> 16) & 0xff as ARGB) as BYTE;

        y = 0 as UINT;
        while y < height {
            x = 0 as UINT;
            while x < width {
                let mut src_color: *mut ARGB = core::ptr::null_mut::<ARGB>();
                let mut blue: BYTE = 0;
                let mut green: BYTE = 0;
                let mut red: BYTE = 0;
                src_color = data
                    .offset((stride as UINT).wrapping_mul(y) as isize)
                    .offset((core::mem::size_of::<ARGB>() as usize).wrapping_mul(x as usize) as isize)
                    as *mut ARGB;
                blue = ((*src_color & 0xff as ARGB)) as BYTE;
                green = (((*src_color >> 8) & 0xff as ARGB)) as BYTE;
                red = (((*src_color >> 16) & 0xff as ARGB)) as BYTE;
                if blue >= min_blue
                    && green >= min_green
                    && red >= min_red
                    && blue <= max_blue
                    && green <= max_green
                    && red <= max_red
                {
                    *src_color = 0x00000000 as ARGB;
                }
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
    }

    if (*attributes).colorremaptables[type_0 as usize].enabled != 0
        || (*attributes).colorremaptables[ColorAdjustTypeDefault as usize].enabled != 0
    {
        let mut table: *const color_remap_table = core::ptr::null::<color_remap_table>();

        if data.is_null() || fmt != PixelFormat32bppARGB {
            return PixelFormat32bppARGB;
        }

        if (*attributes).colorremaptables[type_0 as usize].enabled != 0 {
            table = (core::ptr::addr_of!((*attributes).colorremaptables) as *const color_remap_table)
                .offset(type_0 as isize) as *const color_remap_table;
        } else {
            table = (core::ptr::addr_of!((*attributes).colorremaptables) as *const color_remap_table)
                .offset(ColorAdjustTypeDefault as isize) as *const color_remap_table;
        }

        y = 0 as UINT;
        while y < height {
            x = 0 as UINT;
            while x < width {
                let mut src_color_0: *mut ARGB = core::ptr::null_mut::<ARGB>();
                src_color_0 = data
                    .offset((stride as UINT).wrapping_mul(y) as isize)
                    .offset((core::mem::size_of::<ARGB>() as usize).wrapping_mul(x as usize) as isize)
                    as *mut ARGB;
                i = 0 as INT;
                while i < (*table).mapsize {
                    if *src_color_0 == (*(*table).colormap.offset(i as isize)).oldColor.Argb {
                        *src_color_0 = (*(*table).colormap.offset(i as isize)).newColor.Argb;
                        break;
                    } else {
                        i += 1;
                    }
                }
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
    }

    if (*attributes).colormatrices[type_0 as usize].enabled != 0
        || (*attributes).colormatrices[ColorAdjustTypeDefault as usize].enabled != 0
    {
        let mut colormatrices: *const color_matrix = core::ptr::null::<color_matrix>();
        let mut color_matrix: [[i32; 5]; 5] =
            [[0; 5]; 5];
        let mut gray_matrix: [[i32; 5]; 5] =
            [[0; 5]; 5];
        let mut identity: BOOL = 0;

        if data.is_null() || fmt != PixelFormat32bppARGB {
            return PixelFormat32bppARGB;
        }

        if (*attributes).colormatrices[type_0 as usize].enabled != 0 {
            colormatrices = (core::ptr::addr_of!((*attributes).colormatrices) as *const color_matrix)
                .offset(type_0 as isize) as *const color_matrix;
        } else {
            colormatrices = (core::ptr::addr_of!((*attributes).colormatrices) as *const color_matrix)
                .offset(ColorAdjustTypeDefault as isize) as *const color_matrix;
        }

        identity = round_color_matrix(
            core::ptr::addr_of!((*colormatrices).colormatrix),
            core::ptr::addr_of_mut!(color_matrix) as *mut [i32; 5],
        );

        if (*colormatrices).flags as u32 == ColorMatrixFlagsAltGray as u32 {
            identity = (round_color_matrix(
                core::ptr::addr_of!((*colormatrices).graymatrix),
                core::ptr::addr_of_mut!(gray_matrix) as *mut [i32; 5],
            ) != 0
                && identity != 0) as i32 as BOOL;
        }

        if identity == 0 {
            y = 0 as UINT;
            while y < height {
                x = 0 as UINT;
                while x < width {
                    let mut src_color_1: *mut ARGB = core::ptr::null_mut::<ARGB>();
                    src_color_1 = data
                        .offset((stride as UINT).wrapping_mul(y) as isize)
                        .offset((core::mem::size_of::<ARGB>() as usize).wrapping_mul(x as usize) as isize)
                        as *mut ARGB;

                    if (*colormatrices).flags as u32 == ColorMatrixFlagsDefault as u32
                        || color_is_gray(*src_color_1) == 0
                    {
                        *src_color_1 = transform_color(
                            *src_color_1,
                            core::ptr::addr_of_mut!(color_matrix) as *mut [i32; 5],
                        );
                    } else if (*colormatrices).flags as u32 == ColorMatrixFlagsAltGray as u32 {
                        *src_color_1 = transform_color(
                            *src_color_1,
                            core::ptr::addr_of_mut!(gray_matrix) as *mut [i32; 5],
                        );
                    }
                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }
        }
    }

    if (*attributes).gamma_enabled[type_0 as usize] != 0
        || (*attributes).gamma_enabled[ColorAdjustTypeDefault as usize] != 0
    {
        let mut gamma: REAL = 0.0;

        if data.is_null() || fmt != PixelFormat32bppARGB {
            return PixelFormat32bppARGB;
        }

        if (*attributes).gamma_enabled[type_0 as usize] != 0 {
            gamma = (*attributes).gamma[type_0 as usize];
        } else {
            gamma = (*attributes).gamma[ColorAdjustTypeDefault as usize];
        }

        y = 0 as UINT;
        while y < height {
            x = 0 as UINT;
            while x < width {
                let mut src_color_2: *mut ARGB = core::ptr::null_mut::<ARGB>();
                let mut blue_0: BYTE = 0;
                let mut green_0: BYTE = 0;
                let mut red_0: BYTE = 0;
                src_color_2 = data
                    .offset((stride as UINT).wrapping_mul(y) as isize)
                    .offset((core::mem::size_of::<ARGB>() as usize).wrapping_mul(x as usize) as isize)
                    as *mut ARGB;

                blue_0 = (*src_color_2 & 0xff as ARGB) as BYTE;
                green_0 = (((*src_color_2 >> 8) & 0xff as ARGB)) as BYTE;
                red_0 = (((*src_color_2 >> 16) & 0xff as ARGB)) as BYTE;

                /* FIXME: We should probably use a table for this. */
                blue_0 = floorf(
                    (powf((blue_0 as f64 / 255.0) as f32, gamma) as f64 * 255.0) as f32,
                ) as BYTE;
                green_0 = floorf(
                    (powf((green_0 as f64 / 255.0) as f32, gamma) as f64 * 255.0) as f32,
                ) as BYTE;
                red_0 = floorf(
                    (powf((red_0 as f64 / 255.0) as f32, gamma) as f64 * 255.0) as f32,
                ) as BYTE;

                *src_color_2 = ((*src_color_2 & 0xff000000 as ARGB)
                    | ((red_0 as ARGB) << 16)
                    | ((green_0 as ARGB) << 8)
                    | blue_0 as ARGB) as ARGB;
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
    }

    return fmt;
}

unsafe extern "C" fn get_bitmap_sample_size(
    mut interpolation: InterpolationMode,
    mut wrap: WrapMode,
    mut bitmap: *mut GpBitmap,
    mut srcx: REAL,
    mut srcy: REAL,
    mut srcwidth: REAL,
    mut srcheight: REAL,
    mut rect: *mut GpRect,
) {
    let mut left: INT = 0;
    let mut top: INT = 0;
    let mut right: INT = 0;
    let mut bottom: INT = 0;

    match interpolation as ::core::ffi::c_int {
        6 | 7 | 4 | 3 => {
            left = floorf(srcx) as INT;
            top = floorf(srcy) as INT;
            right = ceilf(srcx + srcwidth) as INT;
            bottom = ceilf(srcy + srcheight) as INT;
        }
        _ => {
            left = gdip_round(srcx);
            top = gdip_round(srcy);
            right = gdip_round(srcx + srcwidth);
            bottom = gdip_round(srcy + srcheight);
        }
    }

    if (wrap as ::core::ffi::c_int) == (WrapModeClamp as ::core::ffi::c_int) {
        if left < 0 {
            left = 0;
        }
        if top < 0 {
            top = 0;
        }
        if right >= (*bitmap).width {
            right = (*bitmap).width - 1;
        }
        if bottom >= (*bitmap).height {
            bottom = (*bitmap).height - 1;
        }
        if bottom < top || right < left {
            left = 0;
            top = left;
            right = top;
            bottom = right;
        }
    } else {
        if left < 0 || right >= (*bitmap).width {
            left = 0;
            right = (*bitmap).width - 1;
        }

        if top < 0 || bottom >= (*bitmap).height {
            top = 0;
            bottom = (*bitmap).height - 1;
        }
    }

    (*rect).X = left;
    (*rect).Y = top;
    (*rect).Width = right - left + 1;
    (*rect).Height = bottom - top + 1;
}

unsafe extern "C" fn sample_bitmap_pixel(src_rect: *const GpRect, bits: LPBYTE, width: UINT, height: UINT, mut x: INT, mut y: INT, attributes: *const GpImageAttributes) -> ARGB {
    if ((*attributes).wrap as UINT) == (WrapModeClamp as UINT)
    {
        if x < 0 || y < 0 || (x as UINT) >= width || (y as UINT) >= height
        {
            return (*attributes).outside_color;
        }
    }
    else
    {
        /* Tiling. Make sure co-ordinates are positive as it simplifies the math. */
        if x < 0
        {
            x = (width.wrapping_mul(2).wrapping_add((x % ((width.wrapping_mul(2)) as INT)) as UINT)) as INT;
        }
        if y < 0
        {
            y = (height.wrapping_mul(2).wrapping_add((y % ((height.wrapping_mul(2)) as INT)) as UINT)) as INT;
        }

        if ((*attributes).wrap as UINT) & (WrapModeTileFlipX as UINT) != 0
        {
            if ((x as UINT).wrapping_div(width)).wrapping_rem(2) == 0
            {
                x = ((x as UINT).wrapping_rem(width)) as INT;
            }
            else
            {
                x = (width.wrapping_sub(1).wrapping_sub((x as UINT).wrapping_rem(width))) as INT;
            }
        }
        else
        {
            x = ((x as UINT).wrapping_rem(width)) as INT;
        }

        if ((*attributes).wrap as UINT) & (WrapModeTileFlipY as UINT) != 0
        {
            if ((y as UINT).wrapping_div(height)).wrapping_rem(2) == 0
            {
                y = ((y as UINT).wrapping_rem(height)) as INT;
            }
            else
            {
                y = (height.wrapping_sub(1).wrapping_sub((y as UINT).wrapping_rem(height))) as INT;
            }
        }
        else
        {
            y = ((y as UINT).wrapping_rem(height)) as INT;
        }
    }

    if x < (*src_rect).X || y < (*src_rect).Y || x >= (*src_rect).X + (*src_rect).Width || y >= (*src_rect).Y + (*src_rect).Height
    {
        ERR!("out of range pixel requested\n");
        return 0xffcd0084;
    }

    return *(bits as *mut DWORD).offset(((x - (*src_rect).X) + (y - (*src_rect).Y) * (*src_rect).Width) as isize);
}

unsafe extern "C" fn resample_bitmap_pixel(
    src_rect: *const GpRect,
    bits: LPBYTE,
    width: UINT,
    height: UINT,
    point: *mut GpPointF,
    attributes: *const GpImageAttributes,
    interpolation: InterpolationMode,
    offset_mode: PixelOffsetMode,
) -> ARGB {
    static mut fixme: i32 = 0;

    match interpolation as i32 {
        5 => {
            // InterpolationModeNearestNeighbor
            let mut pixel_offset: FLOAT = 0.0;
            match offset_mode as i32 {
                // PixelOffsetModeHalf (4), PixelOffsetModeHighQuality (2)
                4 | 2 => {
                    pixel_offset = 0.0;
                }
                // default, PixelOffsetModeNone (3), PixelOffsetModeHighSpeed (1)
                _ => {
                    pixel_offset = 0.5;
                }
            }
            return sample_bitmap_pixel(
                src_rect,
                bits,
                width,
                height,
                floorf((*point).X + pixel_offset) as INT,
                floorf((*point).Y + pixel_offset) as INT,
                attributes,
            );
        }
        3 => {
            // InterpolationModeBilinear: falls to bilinear block below
        }
        _ => {
            // default: report once, then fall through to bilinear
            let fresh = fixme;
            fixme = fixme + 1;
            if fresh == 0 {
                FIXME!("Unimplemented interpolation %i\n", interpolation as i32);
            }
        }
    }

    let mut leftxf: REAL = 0.0;
    let mut topyf: REAL = 0.0;
    let mut leftx: INT = 0;
    let mut rightx: INT = 0;
    let mut topy: INT = 0;
    let mut bottomy: INT = 0;
    let mut topleft: ARGB = 0;
    let mut topright: ARGB = 0;
    let mut bottomleft: ARGB = 0;
    let mut bottomright: ARGB = 0;
    let mut top: ARGB = 0;
    let mut bottom: ARGB = 0;
    let mut x_offset: f32 = 0.0;

    leftxf = floorf((*point).X);
    leftx = leftxf as INT;
    rightx = ceilf((*point).X) as INT;
    topyf = floorf((*point).Y);
    topy = topyf as INT;
    bottomy = ceilf((*point).Y) as INT;

    if leftx == rightx && topy == bottomy {
        return sample_bitmap_pixel(src_rect, bits, width, height, leftx, topy, attributes);
    }

    topleft = sample_bitmap_pixel(src_rect, bits, width, height, leftx, topy, attributes);
    topright = sample_bitmap_pixel(src_rect, bits, width, height, rightx, topy, attributes);
    bottomleft = sample_bitmap_pixel(src_rect, bits, width, height, leftx, bottomy, attributes);
    bottomright = sample_bitmap_pixel(src_rect, bits, width, height, rightx, bottomy, attributes);

    x_offset = (*point).X - leftxf;
    top = blend_colors(topleft, topright, x_offset as REAL);
    bottom = blend_colors(bottomleft, bottomright, x_offset as REAL);

    return blend_colors(top, bottom, (*point).Y - topyf);
}

unsafe extern "C" fn intersect_line_scanline(p1: *const GpPointF, p2: *const GpPointF, y: REAL) -> REAL {
    return ((*p1).X - (*p2).X) * ((*p2).Y - y) / ((*p2).Y - (*p1).Y) + (*p2).X;
}

unsafe extern "C" fn brush_can_fill_path(mut brush: *mut GpBrush, mut is_fill: BOOL) -> BOOL {
    match (*brush).bt as ::core::ffi::c_uint {
        0 => {
            if is_fill != 0 {
                return TRUE;
            } else {
                /* cannot draw semi-transparent colors */
                return (((*(brush as *mut GpSolidFill)).color as ::core::ffi::c_uint
                    & 0xff000000 as ::core::ffi::c_uint)
                    == 0xff000000 as ::core::ffi::c_uint)
                    as ::core::ffi::c_int;
            }
        }
        1 => {
            let mut hatch: *mut GpHatch = brush as *mut GpHatch;
            return (((*hatch).forecol as ::core::ffi::c_uint
                & 0xff000000 as ::core::ffi::c_uint)
                == 0xff000000 as ::core::ffi::c_uint
                && ((*hatch).backcol as ::core::ffi::c_uint
                    & 0xff000000 as ::core::ffi::c_uint)
                    == 0xff000000 as ::core::ffi::c_uint)
                as ::core::ffi::c_int;
        }
        /* BrushTypeLinearGradient (4) and BrushTypeTextureFill (2) fall through to default */
        _ => return FALSE,
    };
}

unsafe extern "C" fn brush_fill_path(graphics: *mut GpGraphics, brush: *mut GpBrush) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut status: GpStatus;
    status = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
    if status != Ok_0 {
        return status;
    }

    'sw: {
        if (*brush).bt == BrushTypeSolidColor {
            let fill: *mut GpSolidFill = brush as *mut GpSolidFill;
            let bmp: HBITMAP = ARGB2BMP((*fill).color);

            if !bmp.is_null() {
                let mut rc: RECT = core::mem::zeroed();
                /* partially transparent fill */

                if SelectClipPath(hdc, RGN_AND) == 0 {
                    status = GenericError;
                    DeleteObject(bmp as HGDIOBJ);
                    break 'sw;
                }
                if GetClipBox(hdc, core::ptr::addr_of_mut!(rc)) != NULLREGION {
                    let src_hdc: HDC = CreateCompatibleDC(core::ptr::null_mut());

                    if src_hdc.is_null() {
                        status = OutOfMemory;
                        DeleteObject(bmp as HGDIOBJ);
                        break 'sw;
                    }

                    SelectObject(src_hdc, bmp as HGDIOBJ);
                    gdi_alpha_blend(
                        graphics,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        src_hdc,
                        0,
                        0,
                        1,
                        1,
                    );
                    DeleteDC(src_hdc);
                }

                DeleteObject(bmp as HGDIOBJ);
                break 'sw;
            }
            /* else fall through */
        }

        /* default: */
        {
            let gdibrush: HBRUSH;
            let old_brush: HBRUSH;

            gdibrush = create_gdi_brush(brush, (*graphics).origin_x, (*graphics).origin_y);
            if gdibrush.is_null() {
                status = OutOfMemory;
                break 'sw;
            }

            old_brush = SelectObject(hdc, gdibrush as HGDIOBJ) as HBRUSH;
            FillPath(hdc);
            SelectObject(hdc, old_brush as HGDIOBJ);
            DeleteObject(gdibrush as HGDIOBJ);
            break 'sw;
        }
    }

    gdi_dc_release(graphics, hdc);

    return status;
}

unsafe extern "C" fn brush_can_fill_pixels(brush: *mut GpBrush) -> BOOL {
    match (*brush).bt as u32 {
        0 /* BrushTypeSolidColor */
        | 1 /* BrushTypeHatchFill */
        | 4 /* BrushTypeLinearGradient */
        | 2 /* BrushTypeTextureFill */
        | 3 /* BrushTypePathGradient */ => {
            return TRUE;
        }
        _ => {
            return FALSE;
        }
    }
}

unsafe extern "C" fn brush_fill_pixels(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut argb_pixels: *mut DWORD,
    mut fill_area: *mut GpRect,
    mut cdwStride: UINT,
) -> GpStatus {
    match (*brush).bt {
        BrushTypeSolidColor => {
            let mut x: INT = 0;
            let mut y: INT = 0;
            let fill: *mut GpSolidFill = brush as *mut GpSolidFill;
            y = 0;
            while y < (*fill_area).Height {
                x = 0;
                while x < (*fill_area).Width {
                    *argb_pixels.offset(
                        (x as UINT).wrapping_add((y as UINT).wrapping_mul(cdwStride)) as isize,
                    ) = (*fill).color;
                    x += 1;
                }
                y += 1;
            }
            return Ok_0;
        }
        BrushTypeHatchFill => {
            let mut x: INT = 0;
            let mut y: INT = 0;
            let fill: *mut GpHatch = brush as *mut GpHatch;
            let mut hatch_data: *const u8 = core::ptr::null();
            let mut hatch_palette: [ARGB; 4] = [0; 4];

            if get_hatch_data((*fill).hatchstyle, core::ptr::addr_of_mut!(hatch_data)) != Ok_0 {
                return NotImplemented;
            }

            init_hatch_palette(hatch_palette.as_mut_ptr(), (*fill).forecol, (*fill).backcol);

            /* See create_hatch_bitmap for an explanation of how index is derived. */
            y = 0;
            while y < (*fill_area).Height {
                let hy: INT = !(y + (*fill_area).Y - (*graphics).origin_y) & 7;
                let hx: INT = (*graphics).origin_x & 7;
                let row: UINT = ((0x10101 * (*hatch_data.offset(hy as isize)) as INT) >> hx) as UINT;

                x = 0;
                while x < (*fill_area).Width {
                    let srow: UINT = row >> (!(x + (*fill_area).X) & 7);
                    let mut index: INT;
                    if *hatch_data.offset(8 as isize) != 0 {
                        index = if (srow & 1) != 0 {
                            2
                        } else if (srow & 0x82) != 0 {
                            1
                        } else {
                            0
                        };
                    } else {
                        index = if (srow & 1) != 0 {
                            3
                        } else {
                            0
                        };
                    }

                    *argb_pixels.offset(x as isize) = hatch_palette[index as usize] as DWORD;
                    x += 1;
                }
                y += 1;
                argb_pixels = argb_pixels.offset(cdwStride as isize);
            }

            return Ok_0;
        }
        BrushTypeLinearGradient => {
            let fill: *mut GpLineGradient = brush as *mut GpLineGradient;
            let mut draw_points: [GpPointF; 3] =
                [PointF { X: 0., Y: 0. }; 3];
            let mut stat: GpStatus;
            let mut x: INT = 0;
            let mut y: INT = 0;

            draw_points[0 as usize].X = (*fill_area).X as REAL;
            draw_points[0 as usize].Y = (*fill_area).Y as REAL;
            draw_points[1 as usize].X =
                ((*fill_area).X + 1) as REAL;
            draw_points[1 as usize].Y = (*fill_area).Y as REAL;
            draw_points[2 as usize].X = (*fill_area).X as REAL;
            draw_points[2 as usize].Y =
                ((*fill_area).Y + 1) as REAL;

            /* Transform the points to a co-ordinate space where X is the point's
             * position in the gradient, 0.0 being the start point and 1.0 the
             * end point. */
            stat = gdip_transform_points(
                graphics,
                CoordinateSpaceWorld,
                WineCoordinateSpaceGdiDevice,
                draw_points.as_mut_ptr(),
                3,
            );

            if stat == Ok_0 {
                let mut world_to_gradient: GpMatrix = (*fill).transform;

                stat = GdipInvertMatrix(core::ptr::addr_of_mut!(world_to_gradient));
                if stat == Ok_0 {
                    stat = GdipTransformMatrixPoints(
                        core::ptr::addr_of_mut!(world_to_gradient),
                        draw_points.as_mut_ptr(),
                        3,
                    );
                }
            }

            if stat == Ok_0 {
                let x_delta: REAL = draw_points[1 as usize].X
                    - draw_points[0 as usize].X;
                let y_delta: REAL = draw_points[2 as usize].X
                    - draw_points[0 as usize].X;

                y = 0;
                while y < (*fill_area).Height {
                    x = 0;
                    while x < (*fill_area).Width {
                        let pos: REAL = draw_points[0 as usize].X
                            + x as REAL * x_delta
                            + y as REAL * y_delta;

                        *argb_pixels.offset(
                            (x as UINT).wrapping_add((y as UINT).wrapping_mul(cdwStride)) as isize,
                        ) = blend_line_gradient(fill, pos) as DWORD;
                        x += 1;
                    }
                    y += 1;
                }
            }

            return stat;
        }
        BrushTypeTextureFill => {
            let fill: *mut GpTexture = brush as *mut GpTexture;
            let mut draw_points: [GpPointF; 3] =
                [PointF { X: 0., Y: 0. }; 3];
            let mut stat: GpStatus = Ok_0;
            let mut x: INT = 0;
            let mut y: INT = 0;
            let mut bitmap: *mut GpBitmap = core::ptr::null_mut();
            let mut src_stride: INT = 0;
            let mut src_area: GpRect = GpRect {
                X: 0,
                Y: 0,
                Width: 0,
                Height: 0,
            };

            if (*(*fill).image).type_ != ImageTypeBitmap {
                WARN!("metafile texture brushes not implemented\n");
                return NotImplemented;
            }

            bitmap = (*fill).image as *mut GpBitmap;
            src_stride = (core::mem::size_of::<ARGB>() as INT) * (*bitmap).width;

            src_area.Y = 0 as INT;
            src_area.X = src_area.Y;
            src_area.Width = (*bitmap).width;
            src_area.Height = (*bitmap).height;

            draw_points[0 as usize].X = (*fill_area).X as REAL;
            draw_points[0 as usize].Y = (*fill_area).Y as REAL;
            draw_points[1 as usize].X =
                ((*fill_area).X + 1) as REAL;
            draw_points[1 as usize].Y = (*fill_area).Y as REAL;
            draw_points[2 as usize].X = (*fill_area).X as REAL;
            draw_points[2 as usize].Y =
                ((*fill_area).Y + 1) as REAL;

            /* Transform the points to the co-ordinate space of the bitmap. */
            stat = gdip_transform_points(
                graphics,
                CoordinateSpaceWorld,
                WineCoordinateSpaceGdiDevice,
                draw_points.as_mut_ptr(),
                3,
            );

            if stat == Ok_0 {
                let mut world_to_texture: GpMatrix = (*fill).transform;

                stat = GdipInvertMatrix(core::ptr::addr_of_mut!(world_to_texture));
                if stat == Ok_0 {
                    stat = GdipTransformMatrixPoints(
                        core::ptr::addr_of_mut!(world_to_texture),
                        draw_points.as_mut_ptr(),
                        3,
                    );
                }
            }

            if stat == Ok_0 && (*fill).bitmap_bits.is_null() {
                let mut lockeddata: BitmapData = BitmapData {
                    Width: 0,
                    Height: 0,
                    Stride: 0,
                    PixelFormat: 0,
                    Scan0: core::ptr::null_mut(),
                    Reserved: 0,
                };

                (*fill).bitmap_bits = calloc(
                    ((*bitmap).width * (*bitmap).height) as size_t,
                    core::mem::size_of::<ARGB>() as size_t,
                ) as *mut BYTE;
                if (*fill).bitmap_bits.is_null() {
                    stat = OutOfMemory;
                }

                if stat == Ok_0 {
                    lockeddata.Width = (*bitmap).width as UINT;
                    lockeddata.Height = (*bitmap).height as UINT;
                    lockeddata.Stride = src_stride;
                    lockeddata.PixelFormat = PixelFormat32bppARGB;
                    lockeddata.Scan0 = (*fill).bitmap_bits as *mut core::ffi::c_void;

                    stat = GdipBitmapLockBits(
                        bitmap,
                        core::ptr::addr_of_mut!(src_area),
                        (ImageLockModeRead as UINT) | (ImageLockModeUserInputBuf as UINT),
                        PixelFormat32bppARGB,
                        core::ptr::addr_of_mut!(lockeddata),
                    );
                }

                if stat == Ok_0 {
                    stat = GdipBitmapUnlockBits(bitmap, core::ptr::addr_of_mut!(lockeddata));
                }

                if stat == Ok_0 {
                    apply_image_attributes(
                        (*fill).imageattributes,
                        (*fill).bitmap_bits as LPBYTE,
                        (*bitmap).width as UINT,
                        (*bitmap).height as UINT,
                        src_stride as INT,
                        ColorAdjustTypeBitmap,
                        lockeddata.PixelFormat,
                    );
                }

                if stat != Ok_0 {
                    free((*fill).bitmap_bits as *mut core::ffi::c_void);
                    (*fill).bitmap_bits = core::ptr::null_mut();
                }
            }

            if stat == Ok_0 {
                let x_dx: REAL = draw_points[1 as usize].X
                    - draw_points[0 as usize].X;
                let x_dy: REAL = draw_points[1 as usize].Y
                    - draw_points[0 as usize].Y;
                let y_dx: REAL = draw_points[2 as usize].X
                    - draw_points[0 as usize].X;
                let y_dy: REAL = draw_points[2 as usize].Y
                    - draw_points[0 as usize].Y;

                y = 0;
                while y < (*fill_area).Height {
                    x = 0;
                    while x < (*fill_area).Width {
                        let mut point: GpPointF = PointF { X: 0., Y: 0. };
                        point.X = draw_points[0 as usize].X
                            + x as REAL * x_dx
                            + y as REAL * y_dx;
                        point.Y = draw_points[0 as usize].Y
                            + x as REAL * x_dy
                            + y as REAL * y_dy;

                        *argb_pixels.offset(
                            (x as UINT).wrapping_add((y as UINT).wrapping_mul(cdwStride)) as isize,
                        ) = resample_bitmap_pixel(
                            core::ptr::addr_of_mut!(src_area),
                            (*fill).bitmap_bits as LPBYTE,
                            (*bitmap).width as UINT,
                            (*bitmap).height as UINT,
                            core::ptr::addr_of_mut!(point),
                            (*fill).imageattributes,
                            (*graphics).interpolation,
                            (*graphics).pixeloffset,
                        ) as DWORD;
                        x += 1;
                    }
                    y += 1;
                }
            }

            return stat;
        }
        BrushTypePathGradient => {
            let fill: *mut GpPathGradient = brush as *mut GpPathGradient;
            let mut flat_path: *mut GpPath = core::ptr::null_mut();
            let mut world_to_device: GpMatrix = GpMatrix { matrix: [0.; 6] };
            let mut stat: GpStatus = Ok_0;
            let mut i: INT = 0;
            let mut figure_start: INT = 0;
            let mut start_point: GpPointF = PointF { X: 0., Y: 0. };
            let mut end_point: GpPointF = PointF { X: 0., Y: 0. };
            let mut center_point: GpPointF = PointF { X: 0., Y: 0. };
            let mut type_0: BYTE = 0;
            let mut min_yf: REAL = 0.;
            let mut max_yf: REAL = 0.;
            let mut line1_xf: REAL = 0.;
            let mut line2_xf: REAL = 0.;
            let mut min_y: INT = 0;
            let mut max_y: INT = 0;
            let mut min_x: INT = 0;
            let mut max_x: INT = 0;
            let mut x: INT = 0;
            let mut y: INT = 0;
            let mut outer_color: ARGB = 0;
            static mut transform_fixme_once: BOOL = 0;

            if (*fill).focus.X as f64 != 0.0f64 || (*fill).focus.Y as f64 != 0.0f64 {
                static mut once: INT = 0;
                let fresh = once;
                once = once + 1;
                if fresh == 0 {
                    FIXME!("path gradient focus not implemented\n");
                }
            }

            if (*fill).gamma != 0 {
                static mut once: INT = 0;
                let fresh = once;
                once = once + 1;
                if fresh == 0 {
                    FIXME!("path gradient gamma correction not implemented\n");
                }
            }

            if (*fill).blendcount != 0 {
                static mut once: INT = 0;
                let fresh = once;
                once = once + 1;
                if fresh == 0 {
                    FIXME!("path gradient blend not implemented\n");
                }
            }

            if (*fill).pblendcount != 0 {
                static mut once: INT = 0;
                let fresh = once;
                once = once + 1;
                if fresh == 0 {
                    FIXME!("path gradient preset blend not implemented\n");
                }
            }

            if transform_fixme_once == 0 {
                let mut is_identity: BOOL = TRUE;
                GdipIsMatrixIdentity(
                    core::ptr::addr_of_mut!((*fill).transform),
                    core::ptr::addr_of_mut!(is_identity),
                );
                if is_identity == 0 {
                    FIXME!("path gradient transform not implemented\n");
                    transform_fixme_once = TRUE;
                }
            }

            stat = GdipClonePath((*fill).path, core::ptr::addr_of_mut!(flat_path));

            if stat != Ok_0 {
                return stat;
            }

            stat = get_graphics_transform(
                graphics,
                WineCoordinateSpaceGdiDevice,
                CoordinateSpaceWorld,
                core::ptr::addr_of_mut!(world_to_device),
            );
            if stat == Ok_0 {
                stat = GdipTransformPath(flat_path, core::ptr::addr_of_mut!(world_to_device));

                if stat == Ok_0 {
                    center_point = (*fill).center;
                    stat = GdipTransformMatrixPoints(
                        core::ptr::addr_of_mut!(world_to_device),
                        core::ptr::addr_of_mut!(center_point),
                        1,
                    );
                }

                if stat == Ok_0 {
                    stat = GdipFlattenPath(flat_path, core::ptr::null_mut(), 0.5);
                }
            }

            if stat != Ok_0 {
                GdipDeletePath(flat_path);
                return stat;
            }

            i = 0;
            while i < (*flat_path).pathdata.Count {
                'body: {
                    let mut start_center_line: INT = 0;
                    let mut end_center_line: INT = 0;
                    let mut seen_start: BOOL = FALSE;
                    let mut seen_end: BOOL = FALSE;
                    let mut seen_center: BOOL = FALSE;
                    let mut center_distance: REAL = 0.;
                    let mut start_color: ARGB = 0;
                    let mut end_color: ARGB = 0;
                    let mut dy: REAL = 0.;
                    let mut dx: REAL = 0.;

                    type_0 = *(*flat_path).pathdata.Types.offset(i as isize);

                    if (type_0 as INT & PathPointTypePathTypeMask as INT) == PathPointTypeStart as INT {
                        figure_start = i;
                    }

                    start_point = *(*flat_path).pathdata.Points.offset(i as isize);

                    start_color = *(*fill).surroundcolors.offset(
                        min!(i, (*fill).surroundcolorcount as INT - 1) as isize,
                    );

                    if (type_0 as INT & PathPointTypeCloseSubpath as INT) == PathPointTypeCloseSubpath as INT
                        || i + 1 >= (*flat_path).pathdata.Count
                    {
                        end_point = *(*flat_path).pathdata.Points.offset(figure_start as isize);
                        end_color = *(*fill).surroundcolors.offset(
                            min!(figure_start, (*fill).surroundcolorcount as INT - 1) as isize,
                        );
                    } else if ((*(*flat_path).pathdata.Types.offset((i + 1) as isize)) as INT
                        & PathPointTypePathTypeMask as INT)
                        == PathPointTypeLine as INT
                    {
                        end_point = *(*flat_path).pathdata.Points.offset((i + 1) as isize);
                        end_color = *(*fill).surroundcolors.offset(
                            min!(i + 1, (*fill).surroundcolorcount as INT - 1) as isize,
                        );
                    } else {
                        break 'body;
                    }

                    outer_color = start_color;

                    min_yf = center_point.Y;
                    if min_yf > start_point.Y {
                        min_yf = start_point.Y;
                    }
                    if min_yf > end_point.Y {
                        min_yf = end_point.Y;
                    }

                    if min_yf < (*fill_area).Y as REAL {
                        min_y = (*fill_area).Y;
                    } else {
                        min_y = ceil(min_yf as f64) as INT;
                    }

                    max_yf = center_point.Y;
                    if max_yf < start_point.Y {
                        max_yf = start_point.Y;
                    }
                    if max_yf < end_point.Y {
                        max_yf = end_point.Y;
                    }

                    if max_yf > ((*fill_area).Y + (*fill_area).Height) as REAL {
                        max_y = (*fill_area).Y + (*fill_area).Height;
                    } else {
                        max_y = ceil(max_yf as f64) as INT;
                    }

                    dy = end_point.Y - start_point.Y;
                    dx = end_point.X - start_point.X;

                    /* This is proportional to the distance from start-end line to center point. */
                    center_distance = dy * (start_point.X - center_point.X)
                        + dx * (center_point.Y - start_point.Y);

                    y = min_y;
                    while y < max_y {
                        let yf: REAL = y as REAL;

                        if seen_start == 0 && yf >= start_point.Y {
                            seen_start = TRUE as BOOL;
                            start_center_line ^= 1;
                        }
                        if seen_end == 0 && yf >= end_point.Y {
                            seen_end = TRUE as BOOL;
                            end_center_line ^= 1;
                        }
                        if seen_center == 0 && yf >= center_point.Y {
                            seen_center = TRUE as BOOL;
                            start_center_line ^= 1;
                            end_center_line ^= 1;
                        }

                        if start_center_line != 0 {
                            line1_xf = intersect_line_scanline(
                                core::ptr::addr_of!(start_point),
                                core::ptr::addr_of!(center_point),
                                yf,
                            );
                        } else {
                            line1_xf = intersect_line_scanline(
                                core::ptr::addr_of!(start_point),
                                core::ptr::addr_of!(end_point),
                                yf,
                            );
                        }

                        if end_center_line != 0 {
                            line2_xf = intersect_line_scanline(
                                core::ptr::addr_of!(end_point),
                                core::ptr::addr_of!(center_point),
                                yf,
                            );
                        } else {
                            line2_xf = intersect_line_scanline(
                                core::ptr::addr_of!(start_point),
                                core::ptr::addr_of!(end_point),
                                yf,
                            );
                        }

                        if line1_xf < line2_xf {
                            min_x = ceil(line1_xf as f64) as INT;
                            max_x = ceil(line2_xf as f64) as INT;
                        } else {
                            min_x = ceil(line2_xf as f64) as INT;
                            max_x = ceil(line1_xf as f64) as INT;
                        }

                        if min_x < (*fill_area).X {
                            min_x = (*fill_area).X;
                        }
                        if max_x > (*fill_area).X + (*fill_area).Width {
                            max_x = (*fill_area).X + (*fill_area).Width;
                        }

                        x = min_x;
                        while x < max_x {
                            let xf: REAL = x as REAL;
                            let mut distance: REAL = 0.;

                            if start_color != end_color {
                                let mut blend_amount: REAL = 0.;
                                let mut pdy: REAL = 0.;
                                let mut pdx: REAL = 0.;
                                pdy = yf - center_point.Y;
                                pdx = xf - center_point.X;

                                if fabs(pdx as f64) <= 0.001
                                    && fabs(pdy as f64) <= 0.001
                                {
                                    /* Too close to center point, don't try to calculate outer color */
                                    outer_color = start_color;
                                } else {
                                    blend_amount = ((center_point.Y - start_point.Y) * pdx
                                        + (start_point.X - center_point.X) * pdy)
                                        / (dy * pdx - dx * pdy);
                                    outer_color = blend_colors(start_color, end_color, blend_amount);
                                }
                            }

                            distance = (end_point.Y - start_point.Y) * (start_point.X - xf)
                                + (end_point.X - start_point.X) * (yf - start_point.Y);

                            distance = distance / center_distance;

                            *argb_pixels.offset(
                                ((x - (*fill_area).X) as UINT).wrapping_add(
                                    ((y - (*fill_area).Y) as UINT).wrapping_mul(cdwStride),
                                ) as isize,
                            ) = blend_colors(outer_color, (*fill).centercolor, distance) as DWORD;
                            x += 1;
                        }
                        y += 1;
                    }
                }
                i += 1;
            }

            GdipDeletePath(flat_path);
            return stat;
        }
        _ => return NotImplemented,
    };
}

unsafe extern "C" fn draw_cap(
    graphics: *mut GpGraphics,
    color: COLORREF,
    cap: GpLineCap,
    mut size: REAL,
    custom: *const GpCustomLineCap,
    x1: REAL,
    y1: REAL,
    x2: REAL,
    y2: REAL,
) {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut oldbrush: HGDIOBJ = core::ptr::null_mut();
    let mut oldpen: HGDIOBJ = core::ptr::null_mut();
    let mut matrix: GpMatrix = GpMatrix { matrix: [0.0; 6] };
    let mut brush: HBRUSH = core::ptr::null_mut();
    let mut pen: HPEN = core::ptr::null_mut();
    let mut ptf: [PointF; 4] = [PointF { X: 0.0, Y: 0.0 }; 4];
    let mut custptf: *mut PointF = core::ptr::null_mut();
    let mut pt: [POINT; 4] = [POINT { x: 0, y: 0 }; 4];
    let mut custpt: *mut POINT = core::ptr::null_mut();
    let mut tp: *mut BYTE = core::ptr::null_mut();
    let mut theta: REAL = 0.0;
    let mut dsmall: REAL = 0.0;
    let mut dbig: REAL = 0.0;
    let mut dx: REAL = 0.0;
    let mut dy: REAL = 0.0;
    let mut i: INT = 0;
    let mut count: INT = 0;
    let mut lb: LOGBRUSH = LOGBRUSH { lbStyle: 0, lbColor: 0, lbHatch: 0 };
    let mut customstroke: BOOL = 0;

    if (x1 == x2) && (y1 == y2) {
        return;
    }

    gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));

    theta = gdiplus_atan2(y2 - y1, x2 - x1);

    customstroke = ((cap == LineCapCustom) && !custom.is_null() && (*custom).fill == 0) as BOOL;
    if customstroke == 0 {
        brush = CreateSolidBrush(color);
        lb.lbStyle = BS_SOLID as UINT;
        lb.lbColor = color;
        lb.lbHatch = 0 as ULONG_PTR;
        pen = ExtCreatePen(
            (PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_FLAT | PS_JOIN_MITER) as DWORD,
            1 as DWORD,
            core::ptr::addr_of_mut!(lb),
            0 as DWORD,
            core::ptr::null_mut(),
        );
        oldbrush = SelectObject(hdc, brush as HGDIOBJ);
        oldpen = SelectObject(hdc, pen as HGDIOBJ);
    }

    'sw: {
        match cap {
            LineCapFlat => {}
            LineCapSquare | LineCapSquareAnchor | LineCapDiamondAnchor => {
                size = (size as f64 * (if (cap & LineCapNoAnchor) != 0 { ANCHOR_WIDTH as f64 } else { 1.0 }) / 2.0) as REAL;
                if cap == LineCapDiamondAnchor {
                    dsmall = (cos(theta as f64 + M_PI_2 as f64) * size as f64) as REAL;
                    dbig = (sin(theta as f64 + M_PI_2 as f64) * size as f64) as REAL;
                } else {
                    dsmall = (cos(theta as f64 + M_PI_4 as f64) * size as f64) as REAL;
                    dbig = (sin(theta as f64 + M_PI_4 as f64) * size as f64) as REAL;
                }

                ptf[0 as usize].X = x2 - dsmall;
                ptf[1 as usize].X = x2 + dbig;

                ptf[0 as usize].Y = y2 - dbig;
                ptf[3 as usize].Y = y2 + dsmall;

                ptf[1 as usize].Y = y2 - dsmall;
                ptf[2 as usize].Y = y2 + dbig;

                ptf[3 as usize].X = x2 - dbig;
                ptf[2 as usize].X = x2 + dsmall;

                gdip_transform_points(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceWorld, ptf.as_mut_ptr() as *mut GpPointF, 4);

                round_points(pt.as_mut_ptr(), ptf.as_mut_ptr() as *mut GpPointF, 4);

                Polygon(hdc, pt.as_mut_ptr(), 4);
            }
            LineCapArrowAnchor => {
                size = (size as f64 * 4.0 / sqrt(3.0)) as REAL;

                dx = (cos(M_PI as f64 / 6.0 + theta as f64) * size as f64) as REAL;
                dy = (sin(M_PI as f64 / 6.0 + theta as f64) * size as f64) as REAL;

                ptf[0 as usize].X = x2 - dx;
                ptf[0 as usize].Y = y2 - dy;

                dx = (cos(-(M_PI as f64) / 6.0 + theta as f64) * size as f64) as REAL;
                dy = (sin(-(M_PI as f64) / 6.0 + theta as f64) * size as f64) as REAL;

                ptf[1 as usize].X = x2 - dx;
                ptf[1 as usize].Y = y2 - dy;

                ptf[2 as usize].X = x2;
                ptf[2 as usize].Y = y2;

                gdip_transform_points(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceWorld, ptf.as_mut_ptr() as *mut GpPointF, 3);

                round_points(pt.as_mut_ptr(), ptf.as_mut_ptr() as *mut GpPointF, 3);

                Polygon(hdc, pt.as_mut_ptr(), 3);
            }
            LineCapRoundAnchor => {
                dy = (ANCHOR_WIDTH as f64 * (size) as REAL as f64 / 2.0) as REAL;
                dx = dy;

                ptf[0 as usize].X = x2 - dx;
                ptf[0 as usize].Y = y2 - dy;
                ptf[1 as usize].X = x2 + dx;
                ptf[1 as usize].Y = y2 + dy;

                gdip_transform_points(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceWorld, ptf.as_mut_ptr() as *mut GpPointF, 2);

                round_points(pt.as_mut_ptr(), ptf.as_mut_ptr() as *mut GpPointF, 2);

                Ellipse(
                    hdc,
                    pt[0 as usize].x,
                    pt[0 as usize].y,
                    pt[1 as usize].x,
                    pt[1 as usize].y,
                );
            }
            LineCapTriangle => {
                size = (size as f64 / 2.0) as REAL;
                dx = (cos(M_PI_2 as f64 + theta as f64) * size as f64) as REAL;
                dy = (sin(M_PI_2 as f64 + theta as f64) * size as f64) as REAL;

                ptf[0 as usize].X = x2 - dx;
                ptf[0 as usize].Y = y2 - dy;
                ptf[1 as usize].X = x2 + dx;
                ptf[1 as usize].Y = y2 + dy;

                dx = (cos(theta as f64) * size as f64) as REAL;
                dy = (sin(theta as f64) * size as f64) as REAL;

                ptf[2 as usize].X = x2 + dx;
                ptf[2 as usize].Y = y2 + dy;

                gdip_transform_points(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceWorld, ptf.as_mut_ptr() as *mut GpPointF, 3);

                round_points(pt.as_mut_ptr(), ptf.as_mut_ptr() as *mut GpPointF, 3);

                Polygon(hdc, pt.as_mut_ptr(), 3);
            }
            LineCapRound => {
                dy = (size as f64 / 2.0) as REAL;
                dx = dy;

                ptf[0 as usize].X = x2 - dx;
                ptf[0 as usize].Y = y2 - dy;
                ptf[1 as usize].X = x2 + dx;
                ptf[1 as usize].Y = y2 + dy;

                dx = (-cos(M_PI_2 as f64 + theta as f64) * size as f64) as REAL;
                dy = (-sin(M_PI_2 as f64 + theta as f64) * size as f64) as REAL;

                ptf[2 as usize].X = x2 - dx;
                ptf[2 as usize].Y = y2 - dy;
                ptf[3 as usize].X = x2 + dx;
                ptf[3 as usize].Y = y2 + dy;

                gdip_transform_points(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceWorld, ptf.as_mut_ptr() as *mut GpPointF, 4);

                round_points(pt.as_mut_ptr(), ptf.as_mut_ptr() as *mut GpPointF, 4);

                Pie(
                    hdc,
                    pt[0 as usize].x,
                    pt[0 as usize].y,
                    pt[1 as usize].x,
                    pt[1 as usize].y,
                    pt[2 as usize].x,
                    pt[2 as usize].y,
                    pt[3 as usize].x,
                    pt[3 as usize].y,
                );
            }
            LineCapCustom => {
                'custend: {
                    if custom.is_null() {
                        break 'sw;
                    }

                    if (*custom).type_ == CustomLineCapTypeAdjustableArrow {
                        let arrow: *mut GpAdjustableArrowCap = custom as *mut GpAdjustableArrowCap;
                        if (*arrow).cap.fill != 0 && (*arrow).height <= 0.0 {
                            break 'sw;
                        }
                    }

                    count = (*custom).pathdata.Count;
                    custptf = malloc((count as usize).wrapping_mul(core::mem::size_of::<PointF>())) as *mut PointF;
                    custpt = malloc((count as usize).wrapping_mul(core::mem::size_of::<POINT>())) as *mut POINT;
                    tp = malloc(count as usize) as *mut BYTE;

                    if custptf.is_null() || custpt.is_null() || tp.is_null() {
                        break 'custend;
                    }

                    memcpy(
                        custptf as *mut ::core::ffi::c_void,
                        (*custom).pathdata.Points as *const ::core::ffi::c_void,
                        (count as usize).wrapping_mul(core::mem::size_of::<PointF>()),
                    );

                    GdipSetMatrixElements(core::ptr::addr_of_mut!(matrix), 1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
                    GdipScaleMatrix(core::ptr::addr_of_mut!(matrix), size, size, MatrixOrderAppend);
                    GdipRotateMatrix(
                        core::ptr::addr_of_mut!(matrix),
                        ((180.0 / M_PI as f64) * (theta as f64 - M_PI_2 as f64)) as REAL,
                        MatrixOrderAppend,
                    );
                    GdipTranslateMatrix(core::ptr::addr_of_mut!(matrix), x2, y2, MatrixOrderAppend);
                    GdipTransformMatrixPoints(core::ptr::addr_of_mut!(matrix), custptf as *mut GpPointF, count);

                    gdip_transform_points(graphics, WineCoordinateSpaceGdiDevice, CoordinateSpaceWorld, custptf as *mut GpPointF, count);

                    round_points(custpt, custptf as *mut GpPointF, count);

                    i = 0 as INT;
                    while i < count {
                        *tp.offset(i as isize) = convert_path_point_type(*(*custom).pathdata.Types.offset(i as isize));
                        i += 1;
                    }

                    if (*custom).fill != 0 {
                        BeginPath(hdc);
                        PolyDraw(hdc, custpt, tp, count);
                        EndPath(hdc);
                        StrokeAndFillPath(hdc);
                    } else {
                        PolyDraw(hdc, custpt, tp, count);
                    }
                }

                free(custptf as *mut ::core::ffi::c_void);
                free(custpt as *mut ::core::ffi::c_void);
                free(tp as *mut ::core::ffi::c_void);
            }
            _ => {}
        }
    }

    if customstroke == 0 {
        SelectObject(hdc, oldbrush);
        SelectObject(hdc, oldpen);
        DeleteObject(brush as HGDIOBJ);
        DeleteObject(pen as HGDIOBJ);
    }

    gdi_dc_release(graphics, hdc);
}

unsafe extern "C" fn shorten_line_percent(x1: REAL, y1: REAL, x2: *mut REAL, y2: *mut REAL, percent: REAL) {
    let mut dist: REAL;
    let mut theta: REAL;
    let mut dx: REAL;
    let mut dy: REAL;

    if (y1 == *y2) && (x1 == *x2) {
        return;
    }

    dist = hypotf(*x2 - x1, *y2 - y1) * -percent;
    theta = gdiplus_atan2(*y2 - y1, *x2 - x1);
    dx = ((cos((theta) as f64)) * (dist as f64)) as REAL;
    dy = ((sin((theta) as f64)) * (dist as f64)) as REAL;

    *x2 = *x2 + dx;
    *y2 = *y2 + dy;
}

unsafe extern "C" fn shorten_line_amt(x1: REAL, y1: REAL, x2: *mut REAL, y2: *mut REAL, amt: REAL) {
    let mut dx: REAL;
    let mut dy: REAL;
    let mut percent: REAL;

    dx = *x2 - x1;
    dy = *y2 - y1;
    if dx == 0.0 && dy == 0.0 {
        return;
    }

    percent = amt / hypotf(dx, dy);
    if percent >= 1.0 {
        *x2 = x1;
        *y2 = y1;
        return;
    }

    shorten_line_percent(x1, y1, x2, y2, percent);
}

unsafe extern "C" fn shorten_bezier_amt(pt: *mut GpPointF, amt: REAL, rev: BOOL) {
    let mut origpt: [GpPointF; 4] = core::mem::zeroed();
    let mut percent: REAL = 0.00;
    let mut dx: REAL;
    let mut dy: REAL;
    let mut origx: REAL;
    let mut origy: REAL;
    let mut diff: REAL = -1.0;
    let mut i: INT;
    let mut first: INT = 0;
    let mut second: INT = 1;
    let mut third: INT = 2;
    let mut fourth: INT = 3;

    if rev != 0 {
        first = 3;
        second = 2;
        third = 1;
        fourth = 0;
    }

    origx = (*pt.offset(fourth as isize)).X;
    origy = (*pt.offset(fourth as isize)).Y;
    memcpy(
        core::ptr::addr_of_mut!(origpt) as *mut core::ffi::c_void,
        pt as *const core::ffi::c_void,
        (core::mem::size_of::<GpPointF>() * 4) as usize,
    );

    i = 0;
    while i < MAX_ITERS && diff < amt {
        /* reset bezier points to original values */
        memcpy(
            pt as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(origpt) as *const core::ffi::c_void,
            (core::mem::size_of::<GpPointF>() * 4) as usize,
        );
        /* Perform magic on bezier points. Order is important here.*/
        shorten_line_percent(
            (*pt.offset(third as isize)).X,
            (*pt.offset(third as isize)).Y,
            core::ptr::addr_of_mut!((*pt.offset(fourth as isize)).X),
            core::ptr::addr_of_mut!((*pt.offset(fourth as isize)).Y),
            percent,
        );
        shorten_line_percent(
            (*pt.offset(second as isize)).X,
            (*pt.offset(second as isize)).Y,
            core::ptr::addr_of_mut!((*pt.offset(third as isize)).X),
            core::ptr::addr_of_mut!((*pt.offset(third as isize)).Y),
            percent,
        );
        shorten_line_percent(
            (*pt.offset(third as isize)).X,
            (*pt.offset(third as isize)).Y,
            core::ptr::addr_of_mut!((*pt.offset(fourth as isize)).X),
            core::ptr::addr_of_mut!((*pt.offset(fourth as isize)).Y),
            percent,
        );
        shorten_line_percent(
            (*pt.offset(first as isize)).X,
            (*pt.offset(first as isize)).Y,
            core::ptr::addr_of_mut!((*pt.offset(second as isize)).X),
            core::ptr::addr_of_mut!((*pt.offset(second as isize)).Y),
            percent,
        );
        shorten_line_percent(
            (*pt.offset(second as isize)).X,
            (*pt.offset(second as isize)).Y,
            core::ptr::addr_of_mut!((*pt.offset(third as isize)).X),
            core::ptr::addr_of_mut!((*pt.offset(third as isize)).Y),
            percent,
        );
        shorten_line_percent(
            (*pt.offset(third as isize)).X,
            (*pt.offset(third as isize)).Y,
            core::ptr::addr_of_mut!((*pt.offset(fourth as isize)).X),
            core::ptr::addr_of_mut!((*pt.offset(fourth as isize)).Y),
            percent,
        );

        dx = (*pt.offset(fourth as isize)).X - origx;
        dy = (*pt.offset(fourth as isize)).Y - origy;

        diff = hypotf(dx, dy);
        percent = (percent as f64 + 0.0005f64 * (amt as f64)) as REAL;
        i += 1;
    }
}

unsafe extern "C" fn draw_poly(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    pt: *const GpPointF,
    types: *const BYTE,
    count: INT,
    caps: BOOL,
) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let pti: *mut POINT = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<POINT>()),
    ) as *mut POINT;
    let tp: *mut BYTE = malloc(count as usize) as *mut BYTE;
    let ptcopy: *mut GpPointF = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<GpPointF>()),
    ) as *mut GpPointF;
    let mut i: INT;
    let mut j: INT;
    let mut status: GpStatus = GenericError;

    'end: {
        if count == 0 {
            status = Ok_0;
            break 'end;
        }
        if pti.is_null() || tp.is_null() || ptcopy.is_null() {
            status = OutOfMemory;
            break 'end;
        }

        i = 1;
        while i < count {
            if (*types.offset(i as isize) as i32 & PathPointTypePathTypeMask as i32)
                == PathPointTypeBezier as i32
            {
                if (i + 2 >= count)
                    || (*types.offset((i + 1) as isize) as i32
                        & PathPointTypeBezier as i32)
                        == 0
                    || (*types.offset((i + 2) as isize) as i32
                        & PathPointTypeBezier as i32)
                        == 0
                {
                    ERR!("Bad bezier points\n");
                    break 'end;
                }
                i += 2;
            }
            i += 1;
        }

        memcpy(
            ptcopy as *mut core::ffi::c_void,
            pt as *const core::ffi::c_void,
            (count as usize).wrapping_mul(core::mem::size_of::<GpPointF>()),
        );

        /* If we are drawing caps, go through the points and adjust them accordingly,
         * and draw the caps. */
        if caps != 0 {
            let t: i32 = *types.offset((count - 1) as isize) as i32
                & PathPointTypePathTypeMask as i32;
            match t {
                x if x == PathPointTypeBezier as i32 => {
                    if (*pen).endcap == LineCapArrowAnchor {
                        shorten_bezier_amt(
                            ptcopy.offset((count - 4) as isize),
                            (*pen).width,
                            FALSE,
                        );
                    } else if ((*pen).endcap == LineCapCustom) && !(*pen).customend.is_null() {
                        shorten_bezier_amt(
                            ptcopy.offset((count - 4) as isize),
                            (*pen).width * (*(*pen).customend).inset,
                            FALSE,
                        );
                    }

                    draw_cap(
                        graphics,
                        get_gdi_brush_color((*pen).brush),
                        (*pen).endcap,
                        (*pen).width,
                        (*pen).customend,
                        (*pt.offset((count - 1) as isize)).X
                            - ((*ptcopy.offset((count - 1) as isize)).X
                                - (*ptcopy.offset((count - 2) as isize)).X),
                        (*pt.offset((count - 1) as isize)).Y
                            - ((*ptcopy.offset((count - 1) as isize)).Y
                                - (*ptcopy.offset((count - 2) as isize)).Y),
                        (*pt.offset((count - 1) as isize)).X,
                        (*pt.offset((count - 1) as isize)).Y,
                    );
                }
                x if x == PathPointTypeLine as i32 => {
                    if (*pen).endcap == LineCapArrowAnchor {
                        shorten_line_amt(
                            (*ptcopy.offset((count - 2) as isize)).X,
                            (*ptcopy.offset((count - 2) as isize)).Y,
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((count - 1) as isize)).X
                            ),
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((count - 1) as isize)).Y
                            ),
                            (*pen).width,
                        );
                    } else if ((*pen).endcap == LineCapCustom) && !(*pen).customend.is_null() {
                        shorten_line_amt(
                            (*ptcopy.offset((count - 2) as isize)).X,
                            (*ptcopy.offset((count - 2) as isize)).Y,
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((count - 1) as isize)).X
                            ),
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((count - 1) as isize)).Y
                            ),
                            (*(*pen).customend).inset * (*pen).width,
                        );
                    }

                    draw_cap(
                        graphics,
                        get_gdi_brush_color((*pen).brush),
                        (*pen).endcap,
                        (*pen).width,
                        (*pen).customend,
                        (*pt.offset((count - 2) as isize)).X,
                        (*pt.offset((count - 2) as isize)).Y,
                        (*pt.offset((count - 1) as isize)).X,
                        (*pt.offset((count - 1) as isize)).Y,
                    );
                }
                _ => {
                    ERR!("Bad path last point\n");
                    break 'end;
                }
            }

            /* Find start of points */
            j = 1;
            while j < count
                && ((*types.offset(j as isize) as i32 & PathPointTypePathTypeMask as i32)
                    == PathPointTypeStart as i32)
            {
                j += 1;
            }

            let t2: i32 = *types.offset(j as isize) as i32 & PathPointTypePathTypeMask as i32;
            match t2 {
                x if x == PathPointTypeBezier as i32 => {
                    if (*pen).startcap == LineCapArrowAnchor {
                        shorten_bezier_amt(
                            ptcopy.offset((j - 1) as isize),
                            (*pen).width,
                            TRUE,
                        );
                    } else if ((*pen).startcap == LineCapCustom) && !(*pen).customstart.is_null()
                    {
                        shorten_bezier_amt(
                            ptcopy.offset((j - 1) as isize),
                            (*pen).width * (*(*pen).customstart).inset,
                            TRUE,
                        );
                    }

                    draw_cap(
                        graphics,
                        get_gdi_brush_color((*pen).brush),
                        (*pen).startcap,
                        (*pen).width,
                        (*pen).customstart,
                        (*pt.offset((j - 1) as isize)).X
                            - ((*ptcopy.offset((j - 1) as isize)).X
                                - (*ptcopy.offset(j as isize)).X),
                        (*pt.offset((j - 1) as isize)).Y
                            - ((*ptcopy.offset((j - 1) as isize)).Y
                                - (*ptcopy.offset(j as isize)).Y),
                        (*pt.offset((j - 1) as isize)).X,
                        (*pt.offset((j - 1) as isize)).Y,
                    );
                }
                x if x == PathPointTypeLine as i32 => {
                    if (*pen).startcap == LineCapArrowAnchor {
                        shorten_line_amt(
                            (*ptcopy.offset(j as isize)).X,
                            (*ptcopy.offset(j as isize)).Y,
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((j - 1) as isize)).X
                            ),
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((j - 1) as isize)).Y
                            ),
                            (*pen).width,
                        );
                    } else if ((*pen).startcap == LineCapCustom) && !(*pen).customstart.is_null()
                    {
                        shorten_line_amt(
                            (*ptcopy.offset(j as isize)).X,
                            (*ptcopy.offset(j as isize)).Y,
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((j - 1) as isize)).X
                            ),
                            core::ptr::addr_of_mut!(
                                (*ptcopy.offset((j - 1) as isize)).Y
                            ),
                            (*(*pen).customstart).inset * (*pen).width,
                        );
                    }

                    draw_cap(
                        graphics,
                        get_gdi_brush_color((*pen).brush),
                        (*pen).startcap,
                        (*pen).width,
                        (*pen).customstart,
                        (*pt.offset(j as isize)).X,
                        (*pt.offset(j as isize)).Y,
                        (*pt.offset((j - 1) as isize)).X,
                        (*pt.offset((j - 1) as isize)).Y,
                    );
                }
                _ => {
                    ERR!("Bad path points\n");
                    break 'end;
                }
            }
        }

        gdip_transform_points(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            ptcopy,
            count,
        );

        round_points(pti, ptcopy, count);

        i = 0;
        while i < count {
            *tp.offset(i as isize) = convert_path_point_type(*types.offset(i as isize));
            i += 1;
        }

        status = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
        if status != Ok_0 {
            break 'end;
        }

        PolyDraw(hdc, pti, tp, count);

        gdi_dc_release(graphics, hdc);

        status = Ok_0;
    }

    free((pti) as *mut c_void);
    free((ptcopy) as *mut c_void);
    free((tp) as *mut c_void);

    return status;
}
#[no_mangle]
pub unsafe extern "C" fn trace_path(graphics: *mut GpGraphics, path: *mut GpPath) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut result: GpStatus;

    result = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
    if result != Ok_0 {
        return result;
    }

    BeginPath(hdc);
    result = draw_poly(
        graphics,
        core::ptr::null_mut(),
        (*path).pathdata.Points,
        (*path).pathdata.Types,
        (*path).pathdata.Count,
        FALSE,
    );
    EndPath(hdc);

    gdi_dc_release(graphics, hdc);

    return result;
}

unsafe extern "C" fn init_container(
    container: *mut *mut GraphicsContainerItem,
    graphics: *const GpGraphics,
    type_0: GraphicsContainerType,
) -> GpStatus {
    let mut sts: GpStatus = Ok_0;
    *container = calloc(
        1 as size_t,
        core::mem::size_of::<GraphicsContainerItem>() as size_t,
    ) as *mut GraphicsContainerItem;
    if (*container).is_null() {
        return OutOfMemory;
    }
    (**container).contid = (*graphics).contid.wrapping_add(1 as GraphicsContainer);
    (**container).type_ = type_0;
    (**container).smoothing = (*graphics).smoothing;
    (**container).compqual = (*graphics).compqual;
    (**container).interpolation = (*graphics).interpolation;
    (**container).compmode = (*graphics).compmode;
    (**container).texthint = (*graphics).texthint;
    (**container).scale = (*graphics).scale;
    (**container).unit = (*graphics).unit;
    (**container).textcontrast = (*graphics).textcontrast;
    (**container).pixeloffset = (*graphics).pixeloffset;
    (**container).origin_x = (*graphics).origin_x;
    (**container).origin_y = (*graphics).origin_y;
    (**container).worldtrans = (*graphics).worldtrans;
    sts = GdipCloneRegion(
        (*graphics).clip,
        core::ptr::addr_of_mut!((**container).clip),
    );
    if sts as u32 != Ok_0 as u32 {
        free(*container as *mut core::ffi::c_void);
        *container = core::ptr::null_mut::<GraphicsContainerItem>();
        return sts;
    }
    return Ok_0;
}

unsafe extern "C" fn delete_container(container: *mut GraphicsContainerItem) {
    GdipDeleteRegion((*container).clip);
    free(container as *mut core::ffi::c_void);
}

unsafe extern "C" fn restore_container(
    mut graphics: *mut GpGraphics,
    mut container: *const GraphicsContainerItem,
) -> GpStatus {
    let mut sts: GpStatus;
    let mut newClip: *mut GpRegion = core::ptr::null_mut();

    sts = GdipCloneRegion((*container).clip, core::ptr::addr_of_mut!(newClip));
    if sts != Ok_0 {
        return sts;
    }

    (*graphics).worldtrans = (*container).worldtrans;

    GdipDeleteRegion((*graphics).clip);
    (*graphics).clip = newClip;

    (*graphics).contid = (*container).contid.wrapping_sub(1 as GraphicsContainer);

    (*graphics).smoothing = (*container).smoothing;
    (*graphics).compqual = (*container).compqual;
    (*graphics).interpolation = (*container).interpolation;
    (*graphics).compmode = (*container).compmode;
    (*graphics).texthint = (*container).texthint;
    (*graphics).scale = (*container).scale;
    (*graphics).unit = (*container).unit;
    (*graphics).textcontrast = (*container).textcontrast;
    (*graphics).pixeloffset = (*container).pixeloffset;
    (*graphics).origin_x = (*container).origin_x;
    (*graphics).origin_y = (*container).origin_y;

    return Ok_0;
}

unsafe extern "C" fn get_graphics_device_bounds(
    mut graphics: *mut GpGraphics,
    mut rect: *mut GpRectF,
) -> GpStatus {
    let mut wnd_rect: RECT = core::mem::zeroed();
    let mut stat: GpStatus = Ok_0;
    let mut unit: GpUnit = UnitWorld;
    if !(*graphics).hwnd.is_null() {
        if GetClientRect((*graphics).hwnd, &raw mut wnd_rect) == 0 {
            return GenericError;
        }
        (*rect).X = wnd_rect.left as REAL;
        (*rect).Y = wnd_rect.top as REAL;
        (*rect).Width = (wnd_rect.right - wnd_rect.left) as REAL;
        (*rect).Height = (wnd_rect.bottom - wnd_rect.top) as REAL;
    } else if !(*graphics).image.is_null() {
        stat = GdipGetImageBounds((*graphics).image, rect, &raw mut unit);
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
            && unit as ::core::ffi::c_uint != UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            FIXME!("need to convert from unit %i\n", unit);
        }
    } else if GetObjectType((*graphics).hdc as HGDIOBJ) == OBJ_MEMDC as DWORD {
        let mut hbmp: HBITMAP = core::ptr::null_mut();
        let mut bmp: BITMAP = core::mem::zeroed();

        (*rect).X = 0 as REAL;
        (*rect).Y = 0 as REAL;

        hbmp = GetCurrentObject((*graphics).hdc, OBJ_BITMAP as UINT) as HBITMAP;
        if !hbmp.is_null()
            && GetObjectW(
                hbmp as HANDLE,
                core::mem::size_of::<BITMAP>() as ::core::ffi::c_int,
                &raw mut bmp as LPVOID,
            ) != 0
        {
            (*rect).Width = bmp.bmWidth as REAL;
            (*rect).Height = bmp.bmHeight as REAL;
        } else {
            (*rect).Width = 1 as REAL;
            (*rect).Height = 1 as REAL;
        }
    } else {
        (*rect).X = 0 as REAL;
        (*rect).Y = 0 as REAL;
        (*rect).Width = GetDeviceCaps(
            (*graphics).hdc,
            HORZRES as ::core::ffi::c_int,
        ) as REAL;
        (*rect).Height = GetDeviceCaps(
            (*graphics).hdc,
            VERTRES as ::core::ffi::c_int,
        ) as REAL;
    }

    return stat;
}

unsafe extern "C" fn get_graphics_bounds(
    mut graphics: *mut GpGraphics,
    mut rect: *mut GpRectF,
) -> GpStatus {
    let mut stat: GpStatus = get_graphics_device_bounds(graphics, rect);
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_uint
        && has_gdi_dc(graphics) != 0
    {
        let mut points: [GpPointF; 4] =
            [GpPointF { X: 0.0, Y: 0.0 }; 4];
        let mut min_point: GpPointF = GpPointF { X: 0.0, Y: 0.0 };
        let mut max_point: GpPointF = GpPointF { X: 0.0, Y: 0.0 };
        let mut i: ::core::ffi::c_int = 0;
        points[2 as usize].X = (*rect).X;
        points[0 as usize].X = points[2 as usize].X;
        points[1 as usize].Y = (*rect).Y;
        points[0 as usize].Y = points[1 as usize].Y;
        points[3 as usize].X = (*rect).X + (*rect).Width;
        points[1 as usize].X = points[3 as usize].X;
        points[3 as usize].Y = (*rect).Y + (*rect).Height;
        points[2 as usize].Y = points[3 as usize].Y;
        gdip_transform_points(
            graphics,
            CoordinateSpaceDevice,
            4 as GpCoordinateSpace,
            &raw mut points as *mut GpPointF,
            4 as INT,
        );
        max_point = points[0 as usize];
        min_point = max_point;
        i = 1 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            if points[i as usize].X < min_point.X {
                min_point.X = points[i as usize].X;
            }
            if points[i as usize].Y < min_point.Y {
                min_point.Y = points[i as usize].Y;
            }
            if points[i as usize].X > max_point.X {
                max_point.X = points[i as usize].X;
            }
            if points[i as usize].Y > max_point.Y {
                max_point.Y = points[i as usize].Y;
            }
            i += 1;
        }
        (*rect).X = min_point.X;
        (*rect).Y = min_point.Y;
        (*rect).Width = max_point.X - min_point.X;
        (*rect).Height = max_point.Y - min_point.Y;
    }
    return stat;
}

unsafe extern "C" fn get_visible_clip_region(graphics: *mut GpGraphics, rgn: *mut GpRegion) -> GpStatus {
    let mut stat: GpStatus;
    let mut rectf: GpRectF = core::mem::zeroed();
    let mut tmp: *mut GpRegion = core::ptr::null_mut();

    /* Ignore graphics image bounds for metafiles */
    if is_metafile_graphics(graphics) != 0 {
        return GdipCombineRegionRegion(rgn, (*graphics).clip, CombineModeReplace);
    }

    stat = get_graphics_bounds(graphics, core::ptr::addr_of_mut!(rectf));
    if stat != Ok_0 {
        return stat;
    }

    stat = GdipCreateRegion(core::ptr::addr_of_mut!(tmp));
    if stat != Ok_0 {
        return stat;
    }

    'end: {
        stat = GdipCombineRegionRect(tmp, core::ptr::addr_of_mut!(rectf), CombineModeReplace);
        if stat != Ok_0 {
            break 'end;
        }

        stat = GdipCombineRegionRegion(tmp, (*graphics).clip, CombineModeIntersect);
        if stat != Ok_0 {
            break 'end;
        }

        stat = GdipCombineRegionRegion(rgn, tmp, CombineModeReplace);
    }

    GdipDeleteRegion(tmp);
    return stat;
}
#[no_mangle]
pub unsafe extern "C" fn get_log_fontW(font: *const GpFont, graphics: *mut GpGraphics, lf: *mut LOGFONTW) {
    let mut height: REAL = 0.;
    if (*font).unit as ::core::ffi::c_uint == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        height = units_to_pixels(
            (*font).emSize,
            (*graphics).unit,
            (*graphics).yres,
            (*graphics).printer_display,
        );
    } else if (*graphics).unit as ::core::ffi::c_uint
        == UnitDisplay as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*graphics).unit as ::core::ffi::c_uint
            == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        height = units_to_pixels(
            (*font).emSize,
            (*font).unit as GpUnit,
            (*graphics).xres,
            (*graphics).printer_display,
        );
    } else {
        height = units_to_pixels(
            (*font).emSize,
            (*font).unit as GpUnit,
            (*graphics).yres,
            (*graphics).printer_display,
        );
    }
    (*lf).lfHeight = (-(height as ::core::ffi::c_double + 0.5f64)) as LONG;
    (*lf).lfWidth = (0) as LONG;
    (*lf).lfEscapement = (0) as LONG;
    (*lf).lfOrientation = (0) as LONG;
    (*lf).lfWeight = (*font).otm.otmTextMetrics.tmWeight;
    (*lf).lfItalic = (if (*font).otm.otmTextMetrics.tmItalic != 0 {
        (1)
    } else {
        (0)
    }) as BYTE;
    (*lf).lfUnderline = (if (*font).otm.otmTextMetrics.tmUnderlined != 0 {
        (1)
    } else {
        (0)
    }) as BYTE;
    (*lf).lfStrikeOut = (if (*font).otm.otmTextMetrics.tmStruckOut != 0 {
        (1)
    } else {
        (0)
    }) as BYTE;
    (*lf).lfCharSet = (*font).otm.otmTextMetrics.tmCharSet;
    (*lf).lfOutPrecision = (OUT_DEFAULT_PRECIS) as BYTE;
    (*lf).lfClipPrecision = (CLIP_DEFAULT_PRECIS) as BYTE;
    (*lf).lfQuality = (DEFAULT_QUALITY) as BYTE;
    (*lf).lfPitchAndFamily = (0) as BYTE;
    lstrcpyW(
        core::ptr::addr_of_mut!((*lf).lfFaceName) as LPWSTR,
        core::ptr::addr_of_mut!((*(*font).family).FamilyName) as *mut WCHAR as LPCWSTR,
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_font_hfont(graphics: *mut GpGraphics, font: *const GpFont, format: *const GpStringFormat, hfont: *mut HFONT, lfw_return: *mut LOGFONTW, matrix: *const GpMatrix) {
    let mut hdc: HDC = CreateCompatibleDC(core::ptr::null_mut());
    let mut angle: REAL = 0.;
    let mut rel_width: REAL = 0.;
    let mut rel_height: REAL = 0.;
    let mut font_height: REAL = 0.;
    let mut lfw: LOGFONTW = core::mem::zeroed();
    let mut unscaled_font: HFONT = core::ptr::null_mut();
    let mut textmet: TEXTMETRICW = core::mem::zeroed();
    if (*font).unit as ::core::ffi::c_uint == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*font).unit as ::core::ffi::c_uint == UnitWorld as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        font_height = (*font).emSize;
    } else {
        let mut unit_scale: REAL = 0.;
        let mut res: REAL = 0.;
        res = if (*graphics).unit as ::core::ffi::c_uint == UnitDisplay as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*graphics).unit as ::core::ffi::c_uint == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*graphics).xres
        } else {
            (*graphics).yres
        };
        unit_scale = units_scale(
            (*font).unit as GpUnit,
            (*graphics).unit,
            res,
            (*graphics).printer_display,
        );
        font_height = (*font).emSize * unit_scale;
    }
    transform_properties(
        graphics,
        matrix,
        TRUE,
        &raw mut rel_width,
        &raw mut rel_height,
        &raw mut angle,
    );
    /* If the font unit is not pixels scaling should not be applied */
    if (*font).unit as ::core::ffi::c_uint != UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*font).unit as ::core::ffi::c_uint != UnitWorld as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        rel_width /= (*graphics).scale;
        rel_height /= (*graphics).scale;
    }
    get_log_fontW(font, graphics, &raw mut lfw);
    lfw.lfHeight = -gdip_round(font_height * rel_height) as LONG;
    unscaled_font = CreateFontIndirectW(&raw mut lfw);
    SelectObject(hdc, unscaled_font as HGDIOBJ);
    GetTextMetricsW(hdc, &raw mut textmet);
    lfw.lfWidth = gdip_round(textmet.tmAveCharWidth as REAL * rel_width / rel_height) as LONG;
    lfw.lfOrientation = gdip_round(
        (angle as ::core::ffi::c_double / M_PI * 1800.0f64) as REAL,
    ) as LONG;
    lfw.lfEscapement = lfw.lfOrientation;
    *hfont = CreateFontIndirectW(&raw mut lfw);
    if !lfw_return.is_null() {
        *lfw_return = lfw;
    }
    DeleteDC(hdc);
    DeleteObject(unscaled_font as HGDIOBJ);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFromHDC(hdc: HDC, graphics: *mut *mut GpGraphics) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", hdc, graphics);
    return GdipCreateFromHDC2(hdc, core::ptr::null_mut(), graphics);
}

unsafe extern "C" fn get_gdi_transform(mut hdc: HDC, mut matrix: *mut GpMatrix) {
    let mut xform: XFORM = XFORM {
        eM11: 0.0,
        eM12: 0.0,
        eM21: 0.0,
        eM22: 0.0,
        eDx: 0.0,
        eDy: 0.0,
    };
    if hdc.is_null() {
        GdipSetMatrixElements(matrix, 1.0f32, 0.0f32, 0.0f32, 1.0f32, 0.0f32, 0.0f32);
        return;
    }
    GetTransform(hdc, 0x204 as DWORD, &raw mut xform);
    GdipSetMatrixElements(
        matrix,
        xform.eM11 as REAL,
        xform.eM12 as REAL,
        xform.eM21 as REAL,
        xform.eM22 as REAL,
        xform.eDx as REAL,
        xform.eDy as REAL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFromHDC2(
    hdc: HDC,
    hDevice: HANDLE,
    graphics: *mut *mut GpGraphics,
) -> GpStatus {
    let mut retval: GpStatus;
    let mut hbitmap: HBITMAP;
    let mut dib: DIBSECTION = core::mem::zeroed();

    if !hDevice.is_null() {
        FIXME!("Don't know how to handle parameter hDevice\n");
    }

    if hdc.is_null() {
        return OutOfMemory;
    }

    if graphics.is_null() {
        return InvalidParameter;
    }

    *graphics = calloc(1, core::mem::size_of::<GpGraphics>() as size_t) as *mut GpGraphics;
    if (*graphics).is_null() {
        return OutOfMemory;
    }

    GdipSetMatrixElements(&raw mut (**graphics).worldtrans, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0);

    retval = GdipCreateRegion(&raw mut (**graphics).clip);
    if retval != Ok_0 {
        free(*graphics as *mut core::ffi::c_void);
        return retval;
    }

    hbitmap = GetCurrentObject(hdc, OBJ_BITMAP as UINT) as HBITMAP;
    if !hbitmap.is_null()
        && GetObjectW(
            hbitmap as HANDLE,
            core::mem::size_of::<DIBSECTION>() as i32,
            &raw mut dib as LPVOID,
        ) as usize == core::mem::size_of::<DIBSECTION>() as usize
        && dib.dsBmih.biBitCount == 32
        && dib.dsBmih.biCompression == BI_RGB as UINT
    {
        (**graphics).alpha_hdc = 1;
    }

    (**graphics).hdc = hdc;
    (**graphics).hwnd = WindowFromDC(hdc);
    (**graphics).owndc = FALSE;
    (**graphics).smoothing = SmoothingModeDefault;
    (**graphics).compqual = CompositingQualityDefault;
    (**graphics).interpolation = InterpolationModeBilinear;
    (**graphics).pixeloffset = PixelOffsetModeDefault;
    (**graphics).compmode = CompositingModeSourceOver;
    (**graphics).unit = UnitDisplay;
    (**graphics).scale = 1.0;
    (**graphics).xres = GetDeviceCaps(hdc, LOGPIXELSX) as REAL;
    (**graphics).yres = GetDeviceCaps(hdc, LOGPIXELSY) as REAL;
    (**graphics).busy = FALSE;
    (**graphics).textcontrast = 4;
    list_init(&raw mut (**graphics).containers);
    (**graphics).contid = 0;
    (**graphics).printer_display =
        (GetDeviceCaps(hdc, TECHNOLOGY) == DT_RASPRINTER) as i32;
    get_gdi_transform(hdc, &raw mut (**graphics).gdi_transform);

    (**graphics).gdi_clip = CreateRectRgn(
        0,
        0,
        0,
        0,
    );
    if GetClipRgn(hdc, (**graphics).gdi_clip) == 0 {
        DeleteObject((**graphics).gdi_clip as HGDIOBJ);
        (**graphics).gdi_clip = core::ptr::null_mut();
    }

    TRACE!("<-- %p\n", *graphics);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn graphics_from_image(image: *mut GpImage, graphics: *mut *mut GpGraphics) -> GpStatus {
    let mut retval: GpStatus = Ok_0;
    *graphics = calloc(
        1 as size_t,
        core::mem::size_of::<GpGraphics>() as size_t,
    ) as *mut GpGraphics;
    if (*graphics).is_null() {
        return OutOfMemory;
    }

    GdipSetMatrixElements(
        &raw mut (**graphics).worldtrans,
        1.0f32,
        0.0f32,
        0.0f32,
        1.0f32,
        0.0f32,
        0.0f32,
    );
    GdipSetMatrixElements(
        &raw mut (**graphics).gdi_transform,
        1.0f32,
        0.0f32,
        0.0f32,
        1.0f32,
        0.0f32,
        0.0f32,
    );

    retval = GdipCreateRegion(&raw mut (**graphics).clip);
    if retval != Ok_0 {
        free(*graphics as *mut core::ffi::c_void);
        return retval;
    }

    (**graphics).hdc = core::ptr::null_mut();
    (**graphics).hwnd = core::ptr::null_mut();
    (**graphics).owndc = FALSE as BOOL;
    (**graphics).image = image;
    (**graphics).image_type = (*image).type_;
    (**graphics).smoothing = SmoothingModeDefault;
    (**graphics).compqual = CompositingQualityDefault;
    (**graphics).interpolation = InterpolationModeBilinear;
    (**graphics).pixeloffset = PixelOffsetModeDefault;
    (**graphics).compmode = CompositingModeSourceOver;
    (**graphics).unit = UnitDisplay;
    (**graphics).scale = 1.0f32;
    (**graphics).xres = (*image).xres;
    (**graphics).yres = (*image).yres;
    (**graphics).busy = FALSE as BOOL;
    (**graphics).textcontrast = 4 as UINT;
    list_init(&raw mut (**graphics).containers);
    (**graphics).contid = 0 as GraphicsContainer;

    WINE_TRACE!("<-- %p\n", *graphics);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFromHWND(hwnd: HWND, graphics: *mut *mut GpGraphics) -> GpStatus {
    let mut ret: GpStatus = Ok_0;
    let mut hdc: HDC = core::ptr::null_mut::<HDC__>();
    WINE_TRACE!("(%p, %p)\n", hwnd, graphics);
    hdc = GetDC(hwnd);
    ret = GdipCreateFromHDC(hdc, graphics);
    if ret != Ok_0 {
        ReleaseDC(hwnd, hdc);
        return ret;
    }
    (**graphics).hwnd = hwnd;
    (**graphics).owndc = TRUE;
    ReleaseDC(hwnd, hdc);
    (**graphics).hdc = core::ptr::null_mut::<HDC__>();
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFromHWNDICM(
    hwnd: HWND,
    graphics: *mut *mut GpGraphics,
) -> GpStatus {
    // TRACE("(%p, %p)\n", hwnd, graphics);
    GdipCreateFromHWND(hwnd, graphics)
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateStreamOnFile(
    filename: *const WCHAR,
    access: UINT,
    stream: *mut *mut IStream,
) -> GpStatus {
    let mut dwMode: DWORD = 0;
    let mut ret: HRESULT = 0;

    if stream.is_null() || filename.is_null() {
        return InvalidParameter;
    }

    if (access as ::core::ffi::c_ulong & GENERIC_WRITE as ::core::ffi::c_ulong) != 0 {
        dwMode = (STGM_SHARE_DENY_WRITE | STGM_WRITE | STGM_CREATE) as DWORD;
    } else if (access as ::core::ffi::c_ulong & GENERIC_READ as ::core::ffi::c_ulong) != 0 {
        dwMode = (STGM_SHARE_DENY_WRITE | STGM_READ | STGM_FAILIFTHERE) as DWORD;
    } else {
        return InvalidParameter;
    }

    ret = SHCreateStreamOnFileW(filename as LPCWSTR, dwMode, stream as *mut *mut IStream);

    return hresult_to_status(ret);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteGraphics(graphics: *mut GpGraphics) -> GpStatus {
    let mut cont: *mut GraphicsContainerItem = core::ptr::null_mut::<GraphicsContainerItem>();
    let mut next: *mut GraphicsContainerItem = core::ptr::null_mut::<GraphicsContainerItem>();
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    assert!((*graphics).hdc_refs == 0);

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_GraphicsDeleted((*graphics).image as *mut GpMetafile);
        if stat != Ok_0 {
            return stat;
        }
    }

    if !(*graphics).temp_hdc.is_null() {
        if (*graphics).owndc != 0 {
            ReleaseDC((*graphics).hwnd, (*graphics).temp_hdc);
        } else {
            DeleteDC((*graphics).temp_hdc);
        }
        (*graphics).temp_hdc = core::ptr::null_mut::<HDC__>();
    }

    cont = ((*graphics).containers.next as *mut u8)
        .offset(-(core::mem::offset_of!(GraphicsContainerItem, entry) as isize))
        as *mut GraphicsContainerItem;
    next = ((*cont).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(GraphicsContainerItem, entry) as isize))
        as *mut GraphicsContainerItem;
    while core::ptr::addr_of_mut!((*cont).entry) != core::ptr::addr_of_mut!((*graphics).containers) {
        list_remove(core::ptr::addr_of_mut!((*cont).entry));
        delete_container(cont);
        cont = next;
        next = ((*cont).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(GraphicsContainerItem, entry) as isize))
            as *mut GraphicsContainerItem;
    }

    GdipDeleteRegion((*graphics).clip);

    DeleteObject((*graphics).gdi_clip as HGDIOBJ);

    // Native returns ObjectBusy on the second free, instead of crashing as we'd
    // do otherwise, but we can't have that in the test suite because it means
    // accessing freed memory.
    (*graphics).busy = TRUE;

    free(graphics as *mut core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawArc(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    let mut status: GpStatus;
    let mut path: *mut GpPath = core::ptr::null_mut::<GpPath>();
    let mut rect: GpRectF = GpRectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f)\n", graphics, pen, x as ::core::ffi::c_double, y as ::core::ffi::c_double, width as ::core::ffi::c_double, height as ::core::ffi::c_double, startAngle as ::core::ffi::c_double, sweepAngle as ::core::ffi::c_double);
    if graphics.is_null()
        || pen.is_null()
        || width <= 0 as REAL
        || height <= 0 as REAL
    {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        set_rect(&raw mut rect, x, y, width, height);
        return METAFILE_DrawArc(
            (*graphics).image as *mut GpMetafile,
            pen,
            &raw mut rect,
            startAngle,
            sweepAngle,
        );
    }
    status = GdipCreatePath(FillModeAlternate, &raw mut path);
    if status != Ok_0 {
        return status;
    }
    status = GdipAddPathArc(path, x, y, width, height, startAngle, sweepAngle);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }
    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawArcI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %d, %d, %d, %d, %.2f, %.2f)\n", graphics, pen, x, y, width, height, startAngle as f64, sweepAngle as f64);
    return GdipDrawArc(
        graphics,
        pen,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
        startAngle,
        sweepAngle,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawBezier(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x1: REAL,
    y1: REAL,
    x2: REAL,
    y2: REAL,
    x3: REAL,
    y3: REAL,
    x4: REAL,
    y4: REAL,
) -> GpStatus {
    let mut pt: [GpPointF; 4] = core::mem::zeroed();

    if graphics.is_null() || pen.is_null() {
        return 2; // InvalidParameter
    }

    if (*graphics).busy != 0 {
        return 4; // ObjectBusy
    }

    pt[0].X = x1;
    pt[0].Y = y1;
    pt[1].X = x2;
    pt[1].Y = y2;
    pt[2].X = x3;
    pt[2].Y = y3;
    pt[3].X = x4;
    pt[3].Y = y4;
    return GdipDrawBeziers(
        graphics,
        pen,
        core::ptr::addr_of_mut!(pt) as *mut GpPointF,
        4 as INT,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawBezierI(graphics: *mut GpGraphics, pen: *mut GpPen, x1: INT, y1: INT, x2: INT, y2: INT, x3: INT, y3: INT, x4: INT, y4: INT) -> GpStatus {
    return GdipDrawBezier(graphics, pen, x1 as REAL, y1 as REAL, x2 as REAL, y2 as REAL, x3 as REAL, y3 as REAL, x4 as REAL, y4 as REAL);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawBeziers(
    mut graphics: *mut GpGraphics,
    mut pen: *mut GpPen,
    mut points: *const GpPointF,
    mut count: INT,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, pen, points, count);
    if graphics.is_null() || pen.is_null() || points.is_null() || count <= 0 {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    status = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return status;
    }
    status = GdipAddPathBeziers(path, points, count);
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        status = GdipDrawPath(graphics, pen, path);
    }
    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawBeziersI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    let mut pts: *mut GpPointF;
    let mut ret: GpStatus;
    let mut i: INT;

    if graphics.is_null() || pen.is_null() || points.is_null() || count <= 0 {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    pts = malloc(
        (core::mem::size_of::<GpPointF>()).wrapping_mul(count as usize),
    ) as *mut GpPointF;
    if pts.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*pts.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*pts.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipDrawBeziers(graphics, pen, pts, count);

    free(pts as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawClosedCurve(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPointF,
    count: INT,
) -> GpStatus {
    return GdipDrawClosedCurve2(graphics, pen, points, count, 1.0f32);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawClosedCurveI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, pen, points, count);
    return GdipDrawClosedCurve2I(graphics, pen, points, count, 1.0f32);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawClosedCurve2(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPointF,
    count: INT,
    tension: REAL,
) -> GpStatus {
    let mut path: *mut GpPath = core::ptr::null_mut();
    let mut status: GpStatus;

    if graphics.is_null() || pen.is_null() || points.is_null() || count <= 0 {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    status = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if status != Ok_0 {
        return status;
    }

    status = GdipAddPathClosedCurve2(path, points, count, tension);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }

    GdipDeletePath(path);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawClosedCurve2I(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
    tension: REAL,
) -> GpStatus {
    let mut ptf: *mut GpPointF;
    let mut stat: GpStatus;
    let mut i: INT;

    if points.is_null() || count <= 0 {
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

    stat = GdipDrawClosedCurve2(graphics, pen, ptf, count, tension);

    free(ptf as *mut core::ffi::c_void);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCurve(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPointF,
    count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, pen, points, count);
    return GdipDrawCurve2(graphics, pen, points, count, 1.0f32);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCurveI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    let mut pointsF: *mut GpPointF;
    let mut ret: GpStatus;
    let mut i: INT;

    if points.is_null() {
        return InvalidParameter;
    }

    pointsF = malloc(core::mem::size_of::<GpPointF>().wrapping_mul(count as usize)) as *mut GpPointF;
    if pointsF.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*pointsF.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*pointsF.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipDrawCurve(graphics, pen, pointsF, count);
    free(pointsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCurve2(
    mut graphics: *mut GpGraphics,
    mut pen: *mut GpPen,
    mut points: *const GpPointF,
    mut count: INT,
    mut tension: REAL,
) -> GpStatus {
    let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    let mut status: GpStatus = Ok_0;
    WINE_TRACE!("(%p, %p, %p, %d, %.2f)\n", graphics, pen, points, count, tension as ::core::ffi::c_double);
    if graphics.is_null() || pen.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if count < 2 {
        return InvalidParameter;
    }
    status = GdipCreatePath(FillModeAlternate, &raw mut path);
    if status != Ok_0 {
        return status;
    }
    status = GdipAddPathCurve2(path, points, count, tension);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }
    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCurve2I(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
    tension: REAL,
) -> GpStatus {
    let mut pointsF: *mut GpPointF;
    let mut ret: GpStatus;
    let mut i: INT;

    WINE_TRACE!("(%p, %p, %p, %d, %.2f)\n", graphics, pen, points, count, tension as core::ffi::c_double);

    if points.is_null() {
        return InvalidParameter;
    }

    pointsF = malloc(
        (core::mem::size_of::<GpPointF>() as usize).wrapping_mul(count as usize),
    ) as *mut GpPointF;
    if pointsF.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*pointsF.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*pointsF.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipDrawCurve2(graphics, pen, pointsF, count, tension);
    free(pointsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCurve3(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPointF,
    count: INT,
    offset: INT,
    numberOfSegments: INT,
    tension: REAL,
) -> GpStatus {
    if offset >= count
        || numberOfSegments > count - offset - 1
        || numberOfSegments <= 0
    {
        return 2; // InvalidParameter
    }

    return GdipDrawCurve2(
        graphics,
        pen,
        points.offset(offset as isize),
        numberOfSegments + 1,
        tension,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCurve3I(graphics: *mut GpGraphics, pen: *mut GpPen, points: *const GpPoint, count: INT, offset: INT, numberOfSegments: INT, tension: REAL) -> GpStatus {
    if count < 0 {
        return OutOfMemory;
    }

    if offset >= count || numberOfSegments > count - offset - 1 || numberOfSegments <= 0 {
        return InvalidParameter;
    }

    return GdipDrawCurve2I(graphics, pen, points.offset(offset as isize), numberOfSegments + 1, tension);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawEllipse(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut path: *mut GpPath = core::ptr::null_mut::<GpPath>();
    let mut status: GpStatus;
    let mut rect: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };

    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f)\n", graphics, pen, x as core::ffi::c_double, y as core::ffi::c_double, width as core::ffi::c_double, height as core::ffi::c_double);

    if graphics.is_null() || pen.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        set_rect(&raw mut rect, x, y, width, height);
        return METAFILE_DrawEllipse((*graphics).image as *mut GpMetafile, pen, &raw mut rect);
    }

    status = GdipCreatePath(FillModeAlternate, &raw mut path);
    if status != Ok_0 {
        return status;
    }

    status = GdipAddPathEllipse(path, x, y, width, height);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }

    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawEllipseI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
) -> GpStatus {
    return GdipDrawEllipse(
        graphics,
        pen,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImage(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    x: REAL,
    y: REAL,
) -> GpStatus {
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    if graphics.is_null() || image.is_null() {
        return InvalidParameter;
    }
    GdipGetImageWidth(image, core::ptr::addr_of_mut!(width));
    GdipGetImageHeight(image, core::ptr::addr_of_mut!(height));
    return GdipDrawImagePointRect(
        graphics,
        image,
        x,
        y,
        0.0 as REAL,
        0.0 as REAL,
        width as REAL,
        height as REAL,
        UnitPixel,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImageFX(
    mut graphics: *mut GpGraphics,
    mut image: *mut GpImage,
    mut src_rect: *mut GpRectF,
    mut transform: *mut GpMatrix,
    mut effect: *mut CGpEffect,
    mut imageattr: *mut GpImageAttributes,
    mut src_unit: GpUnit,
) -> GpStatus {
    let mut src_rect_buf: GpRectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut points: [GpPointF; 3] =
        [PointF { X: 0.0, Y: 0.0 }; 3];
    let mut status: GpStatus;

    TRACE!(
        "(%p, %p, %p, %p, %p, %p, %d)\n",
        graphics,
        image,
        src_rect,
        transform,
        effect,
        imageattr,
        src_unit as u32
    );

    if graphics.is_null() || image.is_null() {
        return InvalidParameter;
    }

    if !effect.is_null() {
        FIXME!("effect not implemented\n");
    }

    if src_rect.is_null() {
        status = GdipGetImageBounds(
            image,
            core::ptr::addr_of_mut!(src_rect_buf),
            core::ptr::addr_of_mut!(src_unit),
        );
        if status as u32 != Ok_0 as u32 {
            return status;
        }

        /* Metafiles may have different left-top coordinates */
        if src_rect_buf.X as f64 != 0.0f64 || src_rect_buf.Y as f64 != 0.0f64 {
            FIXME!(
                "image bounds %s left-top not at origin\n",
                debugstr_rectf(core::ptr::addr_of_mut!(src_rect_buf))
            );
        }

        src_rect = core::ptr::addr_of_mut!(src_rect_buf);
    }

    points[2 as usize].X = (*src_rect).X;
    points[0 as usize].X = points[2 as usize].X;
    points[1 as usize].Y = (*src_rect).Y;
    points[1 as usize].Y = points[1 as usize].Y;
    points[0 as usize].X = (*src_rect).X + (*src_rect).Width;
    points[2 as usize].Y = (*src_rect).Y + (*src_rect).Height;

    if !transform.is_null() {
        GdipTransformMatrixPoints(
            transform,
            core::ptr::addr_of_mut!(points) as *mut GpPointF,
            3 as INT,
        );
    }

    return GdipDrawImagePointsRect(
        graphics,
        image,
        core::ptr::addr_of_mut!(points) as *mut GpPointF,
        3 as INT,
        (*src_rect).X,
        (*src_rect).Y,
        (*src_rect).Width,
        (*src_rect).Height,
        src_unit,
        imageattr,
        None,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImageI(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    x: INT,
    y: INT,
) -> GpStatus {
    TRACE!("(%p, %p, %d, %d)\n", graphics, image, x, y);

    return GdipDrawImage(graphics, image, x as REAL, y as REAL);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImagePointRect(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    x: REAL,
    y: REAL,
    srcx: REAL,
    srcy: REAL,
    srcwidth: REAL,
    srcheight: REAL,
    srcUnit: GpUnit,
) -> GpStatus {
    let mut points: [GpPointF; 3] = core::mem::zeroed();
    let mut scale_x: REAL = 0.0;
    let mut scale_y: REAL = 0.0;
    let mut width: REAL = 0.0;
    let mut height: REAL = 0.0;

    TRACE!(
        "(%p, %p, %f, %f, %f, %f, %f, %f, %d)\n",
        graphics,
        image,
        x as f64,
        y as f64,
        srcx as f64,
        srcy as f64,
        srcwidth as f64,
        srcheight as f64,
        srcUnit as u32
    );

    if graphics.is_null() || image.is_null() {
        return InvalidParameter;
    }

    scale_x = units_scale(
        srcUnit,
        (*graphics).unit,
        (*graphics).xres,
        (*graphics).printer_display,
    );
    scale_x *= (*graphics).xres / (*image).xres;
    scale_y = units_scale(
        srcUnit,
        (*graphics).unit,
        (*graphics).yres,
        (*graphics).printer_display,
    );
    scale_y *= (*graphics).yres / (*image).yres;
    width = srcwidth * scale_x;
    height = srcheight * scale_y;

    points[2].X = x;
    points[0].X = points[2].X;
    points[1].Y = y;
    points[0].Y = points[1].Y;
    points[1].X = x + width;
    points[2].Y = y + height;

    return GdipDrawImagePointsRect(
        graphics,
        image,
        core::ptr::addr_of_mut!(points) as *mut GpPointF,
        3 as INT,
        srcx,
        srcy,
        srcwidth,
        srcheight,
        srcUnit,
        core::ptr::null::<GpImageAttributes>(),
        None,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImagePointRectI(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    x: INT,
    y: INT,
    srcx: INT,
    srcy: INT,
    srcwidth: INT,
    srcheight: INT,
    srcUnit: GpUnit,
) -> GpStatus {
    GdipDrawImagePointRect(graphics, image, x as REAL, y as REAL, srcx as REAL, srcy as REAL, srcwidth as REAL, srcheight as REAL, srcUnit)
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImagePoints(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    dstpoints: *const GpPointF,
    count: INT,
) -> GpStatus {
    let mut width: UINT = 0;
    let mut height: UINT = 0;

    if image.is_null() {
        return InvalidParameter;
    }

    GdipGetImageWidth(image, core::ptr::addr_of_mut!(width));
    GdipGetImageHeight(image, core::ptr::addr_of_mut!(height));

    return GdipDrawImagePointsRect(
        graphics,
        image,
        dstpoints,
        count,
        0.0,
        0.0,
        width as REAL,
        height as REAL,
        UnitPixel,
        core::ptr::null(),
        None,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImagePointsI(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    dstpoints: *const GpPoint,
    count: INT,
) -> GpStatus {
    let mut ptf: [GpPointF; 3] = core::mem::zeroed();

    if count != 3 || dstpoints.is_null() {
        return InvalidParameter;
    }

    ptf[0 as usize].X = (*dstpoints.offset(0 as isize)).X as REAL;
    ptf[0 as usize].Y = (*dstpoints.offset(0 as isize)).Y as REAL;
    ptf[1 as usize].X = (*dstpoints.offset(1 as isize)).X as REAL;
    ptf[1 as usize].Y = (*dstpoints.offset(1 as isize)).Y as REAL;
    ptf[2 as usize].X = (*dstpoints.offset(2 as isize)).X as REAL;
    ptf[2 as usize].Y = (*dstpoints.offset(2 as isize)).Y as REAL;

    return GdipDrawImagePoints(
        graphics,
        image,
        core::ptr::addr_of_mut!(ptf) as *mut GpPointF,
        count,
    );
}

unsafe extern "system" fn play_metafile_proc(
    record_type: EmfPlusRecordType,
    flags: ::core::ffi::c_uint,
    dataSize: ::core::ffi::c_uint,
    pStr: *const ::core::ffi::c_uchar,
    userdata: *mut ::core::ffi::c_void,
) -> BOOL {
    GdipPlayMetafileRecord(
        userdata as *const GpMetafile,
        record_type,
        flags as UINT,
        dataSize as UINT,
        pStr as *const BYTE,
    );
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImagePointsRect(
    mut graphics: *mut GpGraphics,
    mut image: *mut GpImage,
    mut points: *const GpPointF,
    mut count: INT,
    mut srcx: REAL,
    mut srcy: REAL,
    mut srcwidth: REAL,
    mut srcheight: REAL,
    mut srcUnit: GpUnit,
    mut imageAttributes: *const GpImageAttributes,
    mut callback: DrawImageAbort,
    mut callbackData: *mut core::ffi::c_void,
) -> GpStatus {
    let mut ptf: [GpPointF; 4 as usize] = [GpPointF { X: 0., Y: 0. }; 4 as usize];
    let mut pti: [POINT; 4 as usize] = [POINT { x: 0, y: 0 }; 4 as usize];
    let mut stat: GpStatus = Ok_0;

    TRACE!(
        "(%p, %p, %p, %d, %f, %f, %f, %f, %d, %p, %p, %p)\n",
        graphics,
        image,
        points,
        count,
        srcx as f64,
        srcy as f64,
        srcwidth as f64,
        srcheight as f64,
        srcUnit as u32,
        imageAttributes,
        callback,
        callbackData
    );

    if count == 4 as INT {
        return NotImplemented;
    }

    if graphics.is_null() || image.is_null() || points.is_null() || count != 3 as INT {
        return InvalidParameter;
    }

    TRACE!(
        "%s %s %s\n",
        debugstr_pointf(points.offset(0) as *const GpPointF),
        debugstr_pointf(points.offset(1) as *const GpPointF),
        debugstr_pointf(points.offset(2) as *const GpPointF)
    );

    if is_metafile_graphics(graphics) != 0 {
        return METAFILE_DrawImagePointsRect(
            (*graphics).image as *mut GpMetafile,
            image,
            points,
            count,
            srcx,
            srcy,
            srcwidth,
            srcheight,
            srcUnit,
            imageAttributes,
            callback,
            callbackData,
        );
    }

    memcpy(
        &raw mut ptf as *mut GpPointF as *mut core::ffi::c_void,
        points as *const core::ffi::c_void,
        3 as usize * core::mem::size_of::<GpPointF>(),
    );

    /* Ensure source width/height is positive */
    if srcwidth < 0 as REAL {
        let mut tmp: GpPointF = ptf[1 as usize];
        srcx = srcx + srcwidth;
        srcwidth = -srcwidth;
        ptf[2 as usize].X = ptf[2 as usize].X + ptf[1 as usize].X - ptf[0 as usize].X;
        ptf[2 as usize].Y = ptf[2 as usize].Y + ptf[1 as usize].Y - ptf[0 as usize].Y;
        ptf[1 as usize] = ptf[0 as usize];
        ptf[0 as usize] = tmp;
    }

    if srcheight < 0 as REAL {
        let mut tmp_0: GpPointF = ptf[2 as usize];
        srcy = srcy + srcheight;
        srcheight = -srcheight;
        ptf[1 as usize].X = ptf[1 as usize].X + ptf[2 as usize].X - ptf[0 as usize].X;
        ptf[1 as usize].Y = ptf[1 as usize].Y + ptf[2 as usize].Y - ptf[0 as usize].Y;
        ptf[2 as usize] = ptf[0 as usize];
        ptf[0 as usize] = tmp_0;
    }

    ptf[3 as usize].X = ptf[2 as usize].X + ptf[1 as usize].X - ptf[0 as usize].X;
    ptf[3 as usize].Y = ptf[2 as usize].Y + ptf[1 as usize].Y - ptf[0 as usize].Y;
    if srcwidth == 0. || srcheight == 0. || (ptf[3 as usize].X == ptf[0 as usize].X && ptf[3 as usize].Y == ptf[0 as usize].Y) {
        return Ok_0;
    }
    gdip_transform_points(
        graphics,
        4 as GpCoordinateSpace,
        CoordinateSpaceWorld,
        &raw mut ptf as *mut GpPointF,
        4 as INT,
    );
    round_points(
        &raw mut pti as *mut POINT,
        &raw mut ptf as *mut GpPointF,
        4 as INT,
    );

    TRACE!(
        "%s %s %s %s\n",
        wine_dbgstr_point((&raw mut pti as *mut POINT).offset(0) as *mut POINT),
        wine_dbgstr_point((&raw mut pti as *mut POINT).offset(1) as *mut POINT),
        wine_dbgstr_point((&raw mut pti as *mut POINT).offset(2) as *mut POINT),
        wine_dbgstr_point((&raw mut pti as *mut POINT).offset(3) as *mut POINT)
    );

    srcx = units_to_pixels(srcx, srcUnit, (*image).xres, (*graphics).printer_display);
    srcy = units_to_pixels(srcy, srcUnit, (*image).yres, (*graphics).printer_display);
    srcwidth = units_to_pixels(srcwidth, srcUnit, (*image).xres, (*graphics).printer_display);
    srcheight = units_to_pixels(srcheight, srcUnit, (*image).yres, (*graphics).printer_display);

    TRACE!(
        "src pixels: %f,%f %fx%f\n",
        srcx as f64,
        srcy as f64,
        srcwidth as f64,
        srcheight as f64
    );

    if (*image).type_ as u32 == ImageTypeBitmap as u32 {
        let mut bitmap: *mut GpBitmap = image as *mut GpBitmap;
        let mut do_resampling: BOOL = FALSE as BOOL;
        let mut use_software: BOOL = FALSE as BOOL;

        TRACE!(
            "graphics: %.2fx%.2f dpi, fmt %#x, scale %f, image: %.2fx%.2f dpi, fmt %#x, color %08lx\n",
            (*graphics).xres as f64,
            (*graphics).yres as f64,
            if !(*graphics).image.is_null() && (*(*graphics).image).type_ as u32 == ImageTypeBitmap as u32 {
                (*((*graphics).image as *mut GpBitmap)).format as INT
            } else {
                0 as INT
            },
            (*graphics).scale as f64,
            (*image).xres as f64,
            (*image).yres as f64,
            (*bitmap).format,
            if !imageAttributes.is_null() {
                (*imageAttributes).outside_color
            } else {
                0 as ARGB
            }
        );

        if ptf[1 as usize].Y != ptf[0 as usize].Y
            || ptf[2 as usize].X != ptf[0 as usize].X
            || ptf[1 as usize].X - ptf[0 as usize].X != srcwidth
            || ptf[2 as usize].Y - ptf[0 as usize].Y != srcheight
            || srcx < 0 as REAL
            || srcy < 0 as REAL
            || srcx + srcwidth > (*bitmap).width as REAL
            || srcy + srcheight > (*bitmap).height as REAL
        {
            do_resampling = TRUE as BOOL;
        }

        if !imageAttributes.is_null()
            || (*graphics).alpha_hdc != 0
            || do_resampling != 0
            || (!(*graphics).image.is_null() && (*(*graphics).image).type_ as u32 == ImageTypeBitmap as u32)
        {
            use_software = TRUE as BOOL;
        }

        if use_software != 0 {
            let mut dst_area: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            let mut graphics_bounds: GpRectF = RectF { X: 0., Y: 0., Width: 0., Height: 0. };
            let mut src_area: GpRect = Rect { X: 0, Y: 0, Width: 0, Height: 0 };
            let mut i: INT = 0;
            let mut x: INT = 0;
            let mut y: INT = 0;
            let mut src_stride: INT = 0;
            let mut dst_stride: INT = 0;
            let mut src_data: LPBYTE = core::ptr::null_mut();
            let mut dst_data: LPBYTE = core::ptr::null_mut();
            let mut dst_dyn_data: LPBYTE = core::ptr::null_mut();
            let mut lockeddata: BitmapData = BitmapData {
                Width: 0,
                Height: 0,
                Stride: 0,
                PixelFormat: 0,
                Scan0: core::ptr::null_mut(),
                Reserved: 0,
            };
            let mut interpolation: InterpolationMode = (*graphics).interpolation;
            let mut offset_mode: PixelOffsetMode = (*graphics).pixeloffset;
            let mut defaultImageAttributes: GpImageAttributes = GpImageAttributes {
                wrap: WrapModeClamp,
                outside_color: 0 as ARGB,
                clamp: FALSE as BOOL,
                ..core::mem::zeroed()
            };

            if imageAttributes.is_null() {
                imageAttributes = &raw const defaultImageAttributes;
            }

            dst_area.right = pti[0 as usize].x;
            dst_area.left = dst_area.right;
            dst_area.bottom = pti[0 as usize].y;
            dst_area.top = dst_area.bottom;
            i = 1 as INT;
            while i < 4 as INT {
                if dst_area.left > pti[i as usize].x {
                    dst_area.left = pti[i as usize].x;
                }
                if dst_area.right < pti[i as usize].x {
                    dst_area.right = pti[i as usize].x;
                }
                if dst_area.top > pti[i as usize].y {
                    dst_area.top = pti[i as usize].y;
                }
                if dst_area.bottom < pti[i as usize].y {
                    dst_area.bottom = pti[i as usize].y;
                }
                i += 1;
            }

            stat = get_graphics_device_bounds(graphics, &raw mut graphics_bounds);
            if stat != Ok_0 {
                return stat;
            }

            if graphics_bounds.X > dst_area.left as REAL {
                dst_area.left = floorf(graphics_bounds.X as f32) as LONG;
            }
            if graphics_bounds.Y > dst_area.top as REAL {
                dst_area.top = floorf(graphics_bounds.Y as f32) as LONG;
            }
            if graphics_bounds.X + graphics_bounds.Width < dst_area.right as REAL {
                dst_area.right = ceilf(graphics_bounds.X as f32 + graphics_bounds.Width as f32) as LONG;
            }
            if graphics_bounds.Y + graphics_bounds.Height < dst_area.bottom as REAL {
                dst_area.bottom = ceilf(graphics_bounds.Y as f32 + graphics_bounds.Height as f32) as LONG;
            }

            TRACE!("dst_area: %s\n", wine_dbgstr_rect(&raw mut dst_area));

            if IsRectEmpty(&raw mut dst_area as LPCRECT) != 0 {
                return Ok_0;
            }

            if do_resampling != 0 {
                get_bitmap_sample_size(
                    interpolation,
                    (*imageAttributes).wrap,
                    bitmap,
                    srcx,
                    srcy,
                    srcwidth,
                    srcheight,
                    &raw mut src_area,
                );
            } else {
                /* Make sure src_area is equal in size to dst_area. */
                src_area.X = (srcx + dst_area.left as REAL - pti[0 as usize].x as REAL) as INT;
                src_area.Y = (srcy + dst_area.top as REAL - pti[0 as usize].y as REAL) as INT;
                src_area.Width = (dst_area.right - dst_area.left) as INT;
                src_area.Height = (dst_area.bottom - dst_area.top) as INT;
            }

            TRACE!("src_area: %d x %d\n", src_area.Width, src_area.Height);

            src_data = calloc(
                (src_area.Width * src_area.Height) as usize,
                core::mem::size_of::<ARGB>() as usize,
            ) as LPBYTE;
            if src_data.is_null() {
                return OutOfMemory;
            }
            src_stride = (core::mem::size_of::<ARGB>() as usize).wrapping_mul(src_area.Width as usize) as INT;

            /* Read the bits we need from the source bitmap into a compatible buffer. */
            lockeddata.Width = src_area.Width as UINT;
            lockeddata.Height = src_area.Height as UINT;
            lockeddata.Stride = src_stride as INT;
            lockeddata.Scan0 = src_data as *mut core::ffi::c_void;
            if do_resampling == 0 && (*bitmap).format == PixelFormat32bppPARGB {
                lockeddata.PixelFormat = apply_image_attributes(
                    imageAttributes,
                    core::ptr::null_mut::<BYTE>(),
                    0 as UINT,
                    0 as UINT,
                    0 as INT,
                    ColorAdjustTypeBitmap,
                    (*bitmap).format,
                );
            } else {
                lockeddata.PixelFormat = PixelFormat32bppARGB as PixelFormat;
            }

            stat = GdipBitmapLockBits(
                bitmap,
                &raw mut src_area,
                (ImageLockModeRead as INT | ImageLockModeUserInputBuf as INT) as UINT,
                lockeddata.PixelFormat,
                &raw mut lockeddata,
            );

            if stat == Ok_0 {
                stat = GdipBitmapUnlockBits(bitmap, &raw mut lockeddata);
            }

            if stat != Ok_0 {
                free(src_data as *mut core::ffi::c_void);
                return stat;
            }

            apply_image_attributes(
                imageAttributes,
                src_data,
                src_area.Width as UINT,
                src_area.Height as UINT,
                src_stride as INT,
                ColorAdjustTypeBitmap,
                lockeddata.PixelFormat,
            );

            if do_resampling != 0 {
                let mut dst_to_src: GpMatrix = GpMatrix { matrix: [0.; 6] };
                let mut m11: REAL = 0.;
                let mut m12: REAL = 0.;
                let mut m21: REAL = 0.;
                let mut m22: REAL = 0.;
                let mut mdx: REAL = 0.;
                let mut mdy: REAL = 0.;
                let mut x_dx: REAL = 0.;
                let mut x_dy: REAL = 0.;
                let mut y_dx: REAL = 0.;
                let mut y_dy: REAL = 0.;
                let mut dst_color: *mut ARGB = core::ptr::null_mut::<ARGB>();
                let mut src_pointf_row: GpPointF = GpPointF { X: 0., Y: 0. };
                let mut src_pointf: GpPointF = GpPointF { X: 0., Y: 0. };

                m11 = (ptf[1 as usize].X - ptf[0 as usize].X) / srcwidth;
                m12 = (ptf[1 as usize].Y - ptf[0 as usize].Y) / srcwidth;
                m21 = (ptf[2 as usize].X - ptf[0 as usize].X) / srcheight;
                m22 = (ptf[2 as usize].Y - ptf[0 as usize].Y) / srcheight;
                mdx = ptf[0 as usize].X - m11 * srcx - m21 * srcy;
                mdy = ptf[0 as usize].Y - m12 * srcx - m22 * srcy;

                GdipSetMatrixElements(&raw mut dst_to_src, m11, m12, m21, m22, mdx, mdy);

                stat = GdipInvertMatrix(&raw mut dst_to_src);
                if stat != Ok_0 {
                    return stat;
                }

                dst_stride = (core::mem::size_of::<ARGB>() as usize)
                    .wrapping_mul((dst_area.right - dst_area.left) as usize) as INT;
                x_dx = dst_to_src.matrix[0 as usize];
                x_dy = dst_to_src.matrix[1 as usize];
                y_dx = dst_to_src.matrix[2 as usize];
                y_dy = dst_to_src.matrix[3 as usize];

                /* Transform the bits as needed to the destination. */
                dst_dyn_data = calloc(
                    ((dst_area.right - dst_area.left) * (dst_area.bottom - dst_area.top)) as usize,
                    core::mem::size_of::<ARGB>() as usize,
                ) as LPBYTE;
                dst_data = dst_dyn_data;
                if dst_data.is_null() {
                    free(src_data as *mut core::ffi::c_void);
                    return OutOfMemory;
                }
                dst_color = dst_data as *mut ARGB;

                /* Calculate top left point of transformed image.
                   It would be used as reference point for adding */
                src_pointf_row.X = dst_to_src.matrix[4 as usize]
                    + dst_area.left as REAL * x_dx
                    + dst_area.top as REAL * y_dx;
                src_pointf_row.Y = dst_to_src.matrix[5 as usize]
                    + dst_area.left as REAL * x_dy
                    + dst_area.top as REAL * y_dy;

                y = dst_area.top as INT;
                while y < dst_area.bottom {
                    x = dst_area.left as INT;
                    src_pointf = src_pointf_row;
                    while x < dst_area.right {
                        if src_pointf.X >= srcx
                            && src_pointf.X < srcx + srcwidth
                            && src_pointf.Y >= srcy
                            && src_pointf.Y < srcy + srcheight
                        {
                            *dst_color = resample_bitmap_pixel(
                                &raw mut src_area,
                                src_data,
                                (*bitmap).width as UINT,
                                (*bitmap).height as UINT,
                                &raw mut src_pointf,
                                imageAttributes,
                                interpolation,
                                offset_mode,
                            );
                        }
                        dst_color = dst_color.offset(1);
                        x += 1;
                        src_pointf.X += x_dx;
                        src_pointf.Y += x_dy;
                    }
                    y += 1;
                    src_pointf_row.X += y_dx;
                    src_pointf_row.Y += y_dy;
                }
            } else {
                dst_data = src_data;
                dst_stride = src_stride;
            }

            gdi_transform_acquire(graphics);

            stat = alpha_blend_pixels(
                graphics,
                dst_area.left as INT,
                dst_area.top as INT,
                dst_data as *const BYTE,
                (dst_area.right - dst_area.left) as INT,
                (dst_area.bottom - dst_area.top) as INT,
                dst_stride as INT,
                lockeddata.PixelFormat,
            );

            gdi_transform_release(graphics);

            free(src_data as *mut core::ffi::c_void);

            free(dst_dyn_data as *mut core::ffi::c_void);

            return stat;
        } else {
            let mut src_hdc: HDC = core::ptr::null_mut::<HDC__>();
            let mut dst_hdc: HDC = core::ptr::null_mut::<HDC__>();
            let mut hbitmap: HBITMAP = core::ptr::null_mut::<HBITMAP__>();
            let mut old_hbm: HBITMAP = core::ptr::null_mut::<HBITMAP__>();
            let mut hrgn: HRGN = core::ptr::null_mut::<HRGN__>();
            let mut save_state: INT = 0;
            let mut bih: BITMAPINFOHEADER = BITMAPINFOHEADER {
                biSize: 0,
                biWidth: 0,
                biHeight: 0,
                biPlanes: 0,
                biBitCount: 0,
                biCompression: 0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };
            let mut temp_bits: *mut BYTE = core::ptr::null_mut::<BYTE>();
            let mut dst_format: PixelFormat = 0;
            let mut dib_stride: INT = 0;

            src_hdc = CreateCompatibleDC((0 as usize) as HDC);

            if (*bitmap).format == PixelFormat16bppRGB555 || (*bitmap).format == PixelFormat24bppRGB {
                dst_format = (*bitmap).format;
            } else if ((*bitmap).format as INT & (PixelFormatAlpha as INT | PixelFormatPAlpha as INT)) != 0 {
                dst_format = PixelFormat32bppPARGB as PixelFormat;
            } else {
                dst_format = PixelFormat32bppRGB as PixelFormat;
            }

            bih.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
            bih.biWidth = (*bitmap).width as LONG;
            bih.biHeight = -((*bitmap).height as LONG);
            bih.biPlanes = 1 as WORD;
            bih.biBitCount = PIXELFORMATBPP!(dst_format) as WORD;
            bih.biCompression = BI_RGB as DWORD;
            bih.biSizeImage = 0 as DWORD;
            bih.biXPelsPerMeter = 0 as LONG;
            bih.biYPelsPerMeter = 0 as LONG;
            bih.biClrUsed = 0 as DWORD;
            bih.biClrImportant = 0 as DWORD;

            hbitmap = CreateDIBSection(
                src_hdc,
                &raw mut bih as *mut BITMAPINFO,
                DIB_RGB_COLORS as UINT,
                &raw mut temp_bits as *mut *mut core::ffi::c_void,
                core::ptr::null_mut(),
                0 as DWORD,
            );

            dib_stride = (((((*bitmap).width as INT) * (PIXELFORMATBPP!(dst_format) as INT)) + 31 as INT)
                / 8 as INT)
                & !(3 as INT);

            convert_pixels(
                (*bitmap).width,
                (*bitmap).height,
                dib_stride,
                temp_bits,
                dst_format,
                (*bitmap).image.palette,
                (*bitmap).stride,
                (*bitmap).bits,
                (*bitmap).format,
                (*bitmap).image.palette,
            );

            old_hbm = SelectObject(src_hdc, hbitmap as HGDIOBJ) as HBITMAP;

            gdi_dc_acquire(graphics, &raw mut dst_hdc);

            save_state = SaveDC(dst_hdc) as INT;

            stat = get_clip_hrgn(graphics, &raw mut hrgn);

            if stat == Ok_0 {
                ExtSelectClipRgn(dst_hdc, hrgn, RGN_COPY as INT);
                DeleteObject(hrgn as HGDIOBJ);
            }

            gdi_transform_acquire(graphics);

            if ((*bitmap).format as INT & (PixelFormatAlpha as INT | PixelFormatPAlpha as INT)) != 0 {
                gdi_alpha_blend(
                    graphics,
                    pti[0 as usize].x as INT,
                    pti[0 as usize].y as INT,
                    (pti[1 as usize].x - pti[0 as usize].x) as INT,
                    (pti[2 as usize].y - pti[0 as usize].y) as INT,
                    src_hdc,
                    srcx as INT,
                    srcy as INT,
                    srcwidth as INT,
                    srcheight as INT,
                );
            } else {
                StretchBlt(
                    dst_hdc,
                    pti[0 as usize].x as INT,
                    pti[0 as usize].y as INT,
                    (pti[1 as usize].x - pti[0 as usize].x) as INT,
                    (pti[2 as usize].y - pti[0 as usize].y) as INT,
                    src_hdc,
                    srcx as INT,
                    srcy as INT,
                    srcwidth as INT,
                    srcheight as INT,
                    SRCCOPY as DWORD,
                );
            }

            gdi_transform_release(graphics);

            RestoreDC(dst_hdc, save_state);

            gdi_dc_release(graphics, dst_hdc);

            SelectObject(src_hdc, old_hbm as HGDIOBJ);
            DeleteDC(src_hdc);
            DeleteObject(hbitmap as HGDIOBJ);
        }
    } else if (*image).type_ as u32 == ImageTypeMetafile as u32 && !(*(image as *mut GpMetafile)).hemf.is_null() {
        let mut rc: GpRectF = RectF { X: 0., Y: 0., Width: 0., Height: 0. };

        set_rect(&raw mut rc, srcx, srcy, srcwidth, srcheight);
        return GdipEnumerateMetafileSrcRectDestPoints(
            graphics,
            image as *mut GpMetafile,
            points,
            count,
            &raw mut rc,
            srcUnit as Unit,
            Some(
                play_metafile_proc
                    as unsafe extern "system" fn(
                        EmfPlusRecordType,
                        core::ffi::c_uint,
                        core::ffi::c_uint,
                        *const core::ffi::c_uchar,
                        *mut core::ffi::c_void,
                    ) -> BOOL,
            ),
            image as *mut core::ffi::c_void,
            imageAttributes,
        );
    } else {
        WARN!("GpImage with nothing we can draw (metafile in wrong state?)\n");
        return InvalidParameter;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImagePointsRectI(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    points: *const GpPoint,
    count: INT,
    srcx: INT,
    srcy: INT,
    srcwidth: INT,
    srcheight: INT,
    srcUnit: GpUnit,
    imageAttributes: *const GpImageAttributes,
    callback: DrawImageAbort,
    callbackData: *mut core::ffi::c_void,
) -> GpStatus {
    let mut pointsF: [GpPointF; 3] = core::mem::zeroed();
    let mut i: INT;

    if count == 4 {
        return NotImplemented;
    }

    if points.is_null() || count != 3 {
        return InvalidParameter;
    }

    i = 0;
    while i < count {
        pointsF[i as usize].X = (*points.offset(i as isize)).X as REAL;
        pointsF[i as usize].Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    return GdipDrawImagePointsRect(
        graphics,
        image,
        core::ptr::addr_of_mut!(pointsF) as *mut GpPointF,
        count,
        srcx as REAL,
        srcy as REAL,
        srcwidth as REAL,
        srcheight as REAL,
        srcUnit,
        imageAttributes,
        callback,
        callbackData,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImageRectRect(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    dstx: REAL,
    dsty: REAL,
    dstwidth: REAL,
    dstheight: REAL,
    srcx: REAL,
    srcy: REAL,
    srcwidth: REAL,
    srcheight: REAL,
    srcUnit: GpUnit,
    imageattr: *const GpImageAttributes,
    callback: DrawImageAbort,
    callbackData: *mut core::ffi::c_void,
) -> GpStatus {
    let mut points: [GpPointF; 3] = core::mem::zeroed();
    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f, %d, %p, %p, %p)\n", graphics, image, dstx as core::ffi::c_double, dsty as core::ffi::c_double, dstwidth as core::ffi::c_double, dstheight as core::ffi::c_double, srcx as core::ffi::c_double, srcy as core::ffi::c_double, srcwidth as core::ffi::c_double, srcheight as core::ffi::c_double, srcUnit as core::ffi::c_uint, imageattr, callback, callbackData);
    points[0 as usize].X = dstx;
    points[0 as usize].Y = dsty;
    points[1 as usize].X = dstx + dstwidth;
    points[1 as usize].Y = dsty;
    points[2 as usize].X = dstx;
    points[2 as usize].Y = dsty + dstheight;
    return GdipDrawImagePointsRect(
        graphics,
        image,
        core::ptr::addr_of_mut!(points) as *mut GpPointF,
        3 as INT,
        srcx,
        srcy,
        srcwidth,
        srcheight,
        srcUnit,
        imageattr,
        callback,
        callbackData,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImageRectRectI(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    dstx: INT,
    dsty: INT,
    dstwidth: INT,
    dstheight: INT,
    srcx: INT,
    srcy: INT,
    srcwidth: INT,
    srcheight: INT,
    srcUnit: GpUnit,
    imageAttributes: *const GpImageAttributes,
    callback: DrawImageAbort,
    callbackData: *mut core::ffi::c_void,
) -> GpStatus {
    let mut points: [GpPointF; 3] = core::mem::zeroed();

    points[0].X = dstx as REAL;
    points[0].Y = dsty as REAL;
    points[1].X = dstx.wrapping_add(dstwidth) as REAL;
    points[1].Y = dsty as REAL;
    points[2].X = dstx as REAL;
    points[2].Y = dsty.wrapping_add(dstheight) as REAL;

    return GdipDrawImagePointsRect(
        graphics,
        image,
        core::ptr::addr_of_mut!(points) as *const GpPointF,
        3,
        srcx as REAL,
        srcy as REAL,
        srcwidth as REAL,
        srcheight as REAL,
        srcUnit,
        imageAttributes,
        callback,
        callbackData,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImageRect(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut bounds: RectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut unit: GpUnit = UnitWorld;
    let mut ret: GpStatus = Ok_0;

    if graphics.is_null() || image.is_null() {
        return InvalidParameter;
    }

    ret = GdipGetImageBounds(
        image,
        core::ptr::addr_of_mut!(bounds),
        core::ptr::addr_of_mut!(unit),
    );
    if ret != Ok_0 {
        return ret;
    }

    return GdipDrawImageRectRect(
        graphics,
        image,
        x,
        y,
        width,
        height,
        bounds.X,
        bounds.Y,
        bounds.Width,
        bounds.Height,
        unit,
        core::ptr::null(),
        None,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawImageRectI(
    graphics: *mut GpGraphics,
    image: *mut GpImage,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
) -> GpStatus {
    return GdipDrawImageRect(graphics, image, x as REAL, y as REAL, width as REAL, height as REAL);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawLine(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x1: REAL,
    y1: REAL,
    x2: REAL,
    y2: REAL,
) -> GpStatus {
    let mut pt: [GpPointF; 2] = [PointF { X: 0.0, Y: 0.0 }; 2];

    if pen.is_null() {
        return InvalidParameter;
    }

    if (*pen).unit as u32 == UnitPixel as u32 && (*pen).width <= 0.0 {
        return Ok_0;
    }

    pt[0].X = x1;
    pt[0].Y = y1;
    pt[1].X = x2;
    pt[1].Y = y2;
    return GdipDrawLines(graphics, pen, pt.as_mut_ptr(), 2);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawLineI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x1: INT,
    y1: INT,
    x2: INT,
    y2: INT,
) -> GpStatus {
    // __WINE_DBCL_TRACE = 3 (FIXME=0, ERR=1, WARN=2, TRACE=3)
    const __WINE_DBCL_TRACE: core::ffi::c_int = 3;

    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/gdiplus/graphics.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"GdipDrawLineI\0" as *const u8 as *const core::ffi::c_char,
            3645 as core::ffi::c_int,
            b"(%p, %p, %d, %d, %d, %d)\n\0" as *const u8 as *const core::ffi::c_char,
            graphics,
            pen,
            x1,
            y1,
            x2,
            y2,
        );
    }

    return GdipDrawLine(
        graphics, pen, x1 as REAL, y1 as REAL, x2 as REAL, y2 as REAL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawLines(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPointF,
    count: INT,
) -> GpStatus {
    let mut status: GpStatus;
    let mut path: *mut GpPath = core::ptr::null_mut();
    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, pen, points, count);
    if pen.is_null() || graphics.is_null() || count < 2 {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    status = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if status != Ok_0 {
        return status;
    }
    status = GdipAddPathLine2(path, points, count);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }
    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawLinesI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    let mut retval: GpStatus;
    let mut ptf: *mut GpPointF;
    let mut i: ::core::ffi::c_int;

    ptf = malloc((count as usize).wrapping_mul(core::mem::size_of::<GpPointF>()))
        as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }

    i = 0 as ::core::ffi::c_int;
    while i < count {
        (*ptf.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptf.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    retval = GdipDrawLines(graphics, pen, ptf, count);

    free(ptf as *mut ::core::ffi::c_void);
    return retval;
}

unsafe extern "C" fn GDI32_GdipDrawPath(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    path: *mut GpPath,
) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut save_state: INT = 0;
    let mut retval: GpStatus = Ok_0;
    let mut hrgn: HRGN = core::ptr::null_mut();

    retval = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
    if retval != Ok_0 {
        return retval;
    }

    save_state = prepare_dc(graphics, hdc, pen);

    retval = get_clip_hrgn(graphics, core::ptr::addr_of_mut!(hrgn));

    'end: {
        if retval != Ok_0 {
            break 'end;
        }

        ExtSelectClipRgn((*graphics).hdc, hrgn, RGN_COPY);

        gdi_transform_acquire(graphics);

        retval = draw_poly(
            graphics,
            pen,
            (*path).pathdata.Points,
            (*path).pathdata.Types,
            (*path).pathdata.Count,
            TRUE,
        );

        gdi_transform_release(graphics);
    }

    restore_dc(graphics, hdc, save_state);
    DeleteObject(hrgn as HGDIOBJ);
    gdi_dc_release(graphics, hdc);

    return retval;
}

unsafe extern "C" fn SOFTWARE_GdipDrawThinPath(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    path: *mut GpPath,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut flat_path: *mut GpPath = core::ptr::null_mut();
    let mut anchor_path: *mut GpPath = core::ptr::null_mut();
    let mut anchor_region: *mut GpRegion = core::ptr::null_mut();
    let mut transform: *mut GpMatrix = core::ptr::null_mut();
    let mut gp_bound_rect: GpRectF = core::mem::zeroed();
    let mut gp_output_area: GpRect = core::mem::zeroed();
    let mut output_area: RECT = core::mem::zeroed();
    let mut output_height: INT = 0;
    let mut output_width: INT = 0;
    let mut output_bits: *mut DWORD = core::ptr::null_mut();
    let mut brush_bits: *mut DWORD = core::ptr::null_mut();
    let mut i: INT = 0;
    static static_dash_pattern: [BYTE; 8] = [
        1 as BYTE,
        1 as BYTE,
        1 as BYTE,
        0 as BYTE,
        1 as BYTE,
        0 as BYTE,
        1 as BYTE,
        0 as BYTE,
    ];
    let mut dash_pattern: *const BYTE = core::ptr::null();
    let mut dash_pattern_size: INT = 0;
    let mut dyn_dash_pattern: *mut BYTE = core::ptr::null_mut();

    stat = GdipClonePath(path, core::ptr::addr_of_mut!(flat_path));

    if stat != Ok_0 {
        return stat;
    }

    stat = GdipCreateMatrix(core::ptr::addr_of_mut!(transform));

    if stat == Ok_0 {
        stat = get_graphics_transform(
            graphics,
            4 as GpCoordinateSpace,
            CoordinateSpaceWorld,
            transform,
        );

        if stat == Ok_0 {
            stat = GdipFlattenPath(flat_path, transform, 1.0);
        }

        if stat == Ok_0 {
            stat = widen_flat_path_anchors(flat_path, pen, 1.0, core::ptr::addr_of_mut!(anchor_path));
        }

        GdipDeleteMatrix(transform);
    }

    /* estimate the output size in pixels, can be larger than necessary */
    if stat == Ok_0 {
        output_area.left = floorf(
            (*(*flat_path).pathdata.Points.offset(0 as isize)).X,
        ) as LONG;
        output_area.right = ceilf(
            (*(*flat_path).pathdata.Points.offset(0 as isize)).X,
        ) as LONG;
        output_area.top = floorf(
            (*(*flat_path).pathdata.Points.offset(0 as isize)).Y,
        ) as LONG;
        output_area.bottom = ceilf(
            (*(*flat_path).pathdata.Points.offset(0 as isize)).Y,
        ) as LONG;

        i = 1;
        while i < (*flat_path).pathdata.Count {
            let mut x: REAL = 0.0;
            let mut y: REAL = 0.0;
            x = (*(*flat_path).pathdata.Points.offset(i as isize)).X;
            y = (*(*flat_path).pathdata.Points.offset(i as isize)).Y;

            if (floorf(x) as REAL) < output_area.left as REAL {
                output_area.left = floorf(x) as LONG;
            }
            if (floorf(y) as REAL) < output_area.top as REAL {
                output_area.top = floorf(y) as LONG;
            }
            if (ceilf(x) as REAL) > output_area.right as REAL {
                output_area.right = ceilf(x) as LONG;
            }
            if (ceilf(y) as REAL) > output_area.bottom as REAL {
                output_area.bottom = ceilf(y) as LONG;
            }
            i += 1;
        }

        i = 0;
        while i < (*anchor_path).pathdata.Count {
            let mut x: REAL = 0.0;
            let mut y: REAL = 0.0;
            x = (*(*anchor_path).pathdata.Points.offset(i as isize)).X;
            y = (*(*anchor_path).pathdata.Points.offset(i as isize)).Y;

            if (floorf(x) as REAL) < output_area.left as REAL {
                output_area.left = floorf(x) as LONG;
            }
            if (floorf(y) as REAL) < output_area.top as REAL {
                output_area.top = floorf(y) as LONG;
            }
            if (ceilf(x) as REAL) > output_area.right as REAL {
                output_area.right = ceilf(x) as LONG;
            }
            if (ceilf(y) as REAL) > output_area.bottom as REAL {
                output_area.bottom = ceilf(y) as LONG;
            }
            i += 1;
        }

        stat = get_graphics_device_bounds(graphics, core::ptr::addr_of_mut!(gp_bound_rect));
    }

    if stat == Ok_0 {
        output_area.left = max!(
            output_area.left as REAL,
            floorf(gp_bound_rect.X),
        ) as LONG;
        output_area.top = max!(
            output_area.top as REAL,
            floorf(gp_bound_rect.Y),
        ) as LONG;
        output_area.right = min!(
            output_area.right as REAL,
            ceilf(gp_bound_rect.X + gp_bound_rect.Width),
        ) as LONG;
        output_area.bottom = min!(
            output_area.bottom as REAL,
            ceilf(gp_bound_rect.Y + gp_bound_rect.Height),
        ) as LONG;

        output_width = (output_area.right - output_area.left + 1) as INT;
        output_height = (output_area.bottom - output_area.top + 1) as INT;

        if output_width <= 0 || output_height <= 0 {
            GdipDeletePath(flat_path);
            GdipDeletePath(anchor_path);
            return Ok_0;
        }

        gp_output_area.X = output_area.left as INT;
        gp_output_area.Y = output_area.top as INT;
        gp_output_area.Width = output_width;
        gp_output_area.Height = output_height;

        output_bits = calloc(
            (output_width * output_height) as usize,
            core::mem::size_of::<DWORD>() as usize,
        ) as *mut DWORD;
        if output_bits.is_null() {
            stat = OutOfMemory;
        }
    }

    if stat == Ok_0 {
        if (*(*pen).brush).bt != BrushTypeSolidColor {
            /* allocate and draw brush output */
            brush_bits = calloc(
                (output_width * output_height) as usize,
                core::mem::size_of::<DWORD>() as usize,
            ) as *mut DWORD;

            if !brush_bits.is_null() {
                stat = brush_fill_pixels(
                    graphics,
                    (*pen).brush,
                    brush_bits,
                    core::ptr::addr_of_mut!(gp_output_area),
                    output_width as UINT,
                );
            } else {
                stat = OutOfMemory;
            }
        }

        if stat == Ok_0 {
            /* convert dash pattern to bool array */
            match (*pen).dash as u32 {
                5 => {
                    dash_pattern_size = 0;
                    i = 0;
                    while i < (*pen).numdashes {
                        dash_pattern_size +=
                            gdip_round(*(*pen).dashes.offset(i as isize));
                        i += 1;
                    }

                    if dash_pattern_size != 0 {
                        dyn_dash_pattern =
                            malloc(dash_pattern_size as usize) as *mut BYTE;
                        dash_pattern = dyn_dash_pattern;

                        if !dyn_dash_pattern.is_null() {
                            let mut j: INT = 0;
                            i = 0;
                            while i < (*pen).numdashes {
                                let mut k: INT = 0;
                                k = 0;
                                while k < gdip_round(*(*pen).dashes.offset(i as isize)) {
                                    *dyn_dash_pattern.offset(j as isize) =
                                        ((i & 1) ^ 1)
                                            as BYTE;
                                    j += 1;
                                    k += 1;
                                }
                                i += 1;
                            }
                        } else {
                            stat = OutOfMemory;
                        }
                    } else {
                        /* else fall through */
                        dash_pattern = core::ptr::addr_of!(static_dash_pattern) as *const BYTE;
                        dash_pattern_size = 1;
                    }
                }
                1 => {
                    dash_pattern = core::ptr::addr_of!(static_dash_pattern) as *const BYTE;
                    dash_pattern_size = 4;
                }
                2 => {
                    dash_pattern = (core::ptr::addr_of!(static_dash_pattern) as *const BYTE)
                        .offset(4 as isize);
                    dash_pattern_size = 2;
                }
                3 => {
                    dash_pattern = core::ptr::addr_of!(static_dash_pattern) as *const BYTE;
                    dash_pattern_size = 6;
                }
                4 => {
                    dash_pattern = core::ptr::addr_of!(static_dash_pattern) as *const BYTE;
                    dash_pattern_size = 8;
                }
                _ => {
                    /* DashStyleSolid and default */
                    dash_pattern = core::ptr::addr_of!(static_dash_pattern) as *const BYTE;
                    dash_pattern_size = 1;
                }
            }
        }

        if stat == Ok_0 {
            /* trace path */
            let mut subpath_start: GpPointF =
                *(*flat_path).pathdata.Points.offset(0 as isize);
            let mut prev_x: INT = INT_MAX as INT;
            let mut prev_y: INT = INT_MAX as INT;
            let mut dash_pos: INT = dash_pattern_size - 1;

            i = 0;
            while i < (*flat_path).pathdata.Count {
                let mut type_: BYTE = 0;
                let mut type2: BYTE = 0;
                let mut start_point: GpPointF = core::mem::zeroed();
                let mut end_point: GpPointF = core::mem::zeroed();
                let mut start_pointi: GpPoint = core::mem::zeroed();
                let mut end_pointi: GpPoint = core::mem::zeroed();

                'pt: {
                    type_ = *(*flat_path).pathdata.Types.offset(i as isize);
                    if i + 1 < (*flat_path).pathdata.Count {
                        type2 = *(*flat_path)
                            .pathdata
                            .Types
                            .offset((i + 1) as isize);
                    } else {
                        type2 = PathPointTypeStart as BYTE;
                    }

                    start_point = *(*flat_path).pathdata.Points.offset(i as isize);

                    if (type_ as INT & PathPointTypePathTypeMask as INT)
                        == PathPointTypeStart as INT
                    {
                        subpath_start = start_point;
                    }

                    if (type_ as INT & PathPointTypeCloseSubpath as INT)
                        == PathPointTypeCloseSubpath as INT
                    {
                        end_point = subpath_start;
                    } else if (type2 as INT & PathPointTypePathTypeMask as INT)
                        == PathPointTypeStart as INT
                    {
                        break 'pt;
                    } else {
                        end_point = *(*flat_path)
                            .pathdata
                            .Points
                            .offset((i + 1) as isize);
                    }

                    start_pointi.X = floorf(start_point.X) as INT;
                    start_pointi.Y = floorf(start_point.Y) as INT;
                    end_pointi.X = floorf(end_point.X) as INT;
                    end_pointi.Y = floorf(end_point.Y) as INT;

                    if start_pointi.X == end_pointi.X && start_pointi.Y == end_pointi.Y {
                        break 'pt;
                    }

                    /* draw line segment */
                    if abs(start_pointi.Y - end_pointi.Y)
                        > abs(start_pointi.X - end_pointi.X)
                    {
                        let mut x: INT = 0;
                        let mut y: INT = 0;
                        let mut start_y: INT = 0;
                        let mut end_y: INT = 0;
                        let mut step: INT = 0;

                        if start_pointi.Y < end_pointi.Y {
                            step = 1;
                            start_y = (ceilf(start_point.Y)
                                - output_area.top as REAL) as INT;
                            end_y = (end_pointi.Y as LONG - output_area.top) as INT;
                        } else {
                            step = -1;
                            start_y = (start_point.Y - output_area.top as REAL) as INT;
                            end_y = (ceilf(end_point.Y)
                                - output_area.top as REAL) as INT;
                        }

                        y = start_y;
                        while y != end_y + step {
                            'px: {
                                x = (gdip_round(
                                    start_point.X
                                        + (end_point.X - start_point.X)
                                            * ((y as LONG + output_area.top) as REAL
                                                - start_point.Y)
                                            / (end_point.Y - start_point.Y),
                                ) as LONG
                                    - output_area.left) as INT;

                                if x == prev_x && y == prev_y {
                                    break 'px;
                                }

                                prev_x = x;
                                prev_y = y;
                                dash_pos = if dash_pos + 1 == dash_pattern_size {
                                    0
                                } else {
                                    dash_pos + 1
                                };

                                if *dash_pattern.offset(dash_pos as isize) == 0 {
                                    break 'px;
                                }

                                if x < 0
                                    || x >= output_width
                                    || y < 0
                                    || y >= output_height
                                {
                                    break 'px;
                                }

                                if !brush_bits.is_null() {
                                    *output_bits.offset((x + y * output_width) as isize) =
                                        *brush_bits.offset((x + y * output_width) as isize);
                                } else {
                                    *output_bits.offset((x + y * output_width) as isize) =
                                        (*((*pen).brush as *mut GpSolidFill)).color as DWORD;
                                }
                            }
                            y += step;
                        }
                    } else {
                        let mut x: INT = 0;
                        let mut y: INT = 0;
                        let mut start_x: INT = 0;
                        let mut end_x: INT = 0;
                        let mut step: INT = 0;

                        if start_pointi.X < end_pointi.X {
                            step = 1;
                            start_x = (ceilf(start_point.X)
                                - output_area.left as REAL) as INT;
                            end_x = (end_pointi.X as LONG - output_area.left) as INT;
                        } else {
                            step = -1;
                            start_x = (start_point.X - output_area.left as REAL) as INT;
                            end_x = (ceilf(end_point.X)
                                - output_area.left as REAL) as INT;
                        }

                        x = start_x;
                        while x != end_x + step {
                            'px: {
                                y = (gdip_round(
                                    start_point.Y
                                        + (end_point.Y - start_point.Y)
                                            * ((x as LONG + output_area.left) as REAL
                                                - start_point.X)
                                            / (end_point.X - start_point.X),
                                ) as LONG
                                    - output_area.top) as INT;

                                if x == prev_x && y == prev_y {
                                    break 'px;
                                }

                                prev_x = x;
                                prev_y = y;
                                dash_pos = if dash_pos + 1 == dash_pattern_size {
                                    0
                                } else {
                                    dash_pos + 1
                                };

                                if *dash_pattern.offset(dash_pos as isize) == 0 {
                                    break 'px;
                                }

                                if x < 0
                                    || x >= output_width
                                    || y < 0
                                    || y >= output_height
                                {
                                    break 'px;
                                }

                                if !brush_bits.is_null() {
                                    *output_bits.offset((x + y * output_width) as isize) =
                                        *brush_bits.offset((x + y * output_width) as isize);
                                } else {
                                    *output_bits.offset((x + y * output_width) as isize) =
                                        (*((*pen).brush as *mut GpSolidFill)).color as DWORD;
                                }
                            }
                            x += step;
                        }
                    }
                }
                i += 1;
            }

            /* draw anchors */
            stat = GdipCreateRegionPath(anchor_path, core::ptr::addr_of_mut!(anchor_region));
            if stat == Ok_0 {
                let mut hrgn: HRGN = core::ptr::null_mut();
                let mut rgn_data_size: DWORD = 0;
                let mut rgn_data: *mut RGNDATA = core::ptr::null_mut();
                let mut rects: *mut RECT = core::ptr::null_mut();
                let mut x_3: INT = 0;
                let mut y_3: INT = 0;

                stat = GdipCombineRegionRectI(
                    anchor_region,
                    core::ptr::addr_of_mut!(gp_output_area),
                    CombineModeIntersect,
                );

                if stat == Ok_0 {
                    stat = GdipGetRegionHRgn(
                        anchor_region,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(hrgn),
                    );
                }

                if stat == Ok_0 {
                    rgn_data_size = GetRegionData(
                        hrgn,
                        0 as DWORD,
                        core::ptr::null_mut(),
                    );

                    if rgn_data_size != 0 {
                        rgn_data =
                            malloc(rgn_data_size as usize) as *mut RGNDATA;

                        if !rgn_data.is_null() {
                            GetRegionData(hrgn, rgn_data_size, rgn_data as LPRGNDATA);

                            rects = core::ptr::addr_of_mut!((*rgn_data).Buffer) as *mut RECT;

                            i = 0;
                            while (i as DWORD) < (*rgn_data).rdh.nCount {
                                let mut rc: RECT = core::mem::zeroed();
                                rc = *rects.offset(i as isize);

                                OffsetRect(
                                    core::ptr::addr_of_mut!(rc),
                                    -(output_area.left as INT),
                                    -(output_area.top as INT),
                                );

                                y_3 = rc.top as INT;
                                while y_3 < rc.bottom as INT {
                                    x_3 = rc.left as INT;
                                    while x_3 < rc.right as INT {
                                        if !brush_bits.is_null() {
                                            *output_bits
                                                .offset((x_3 + y_3 * output_width) as isize) =
                                                *brush_bits
                                                    .offset((x_3 + y_3 * output_width) as isize);
                                        } else {
                                            *output_bits
                                                .offset((x_3 + y_3 * output_width) as isize) =
                                                (*((*pen).brush as *mut GpSolidFill)).color
                                                    as DWORD;
                                        }
                                        x_3 += 1;
                                    }
                                    y_3 += 1;
                                }
                                i += 1;
                            }

                            free(rgn_data as *mut core::ffi::c_void);
                        } else {
                            stat = OutOfMemory;
                        }
                    }

                    DeleteObject(hrgn as HGDIOBJ);
                }

                GdipDeleteRegion(anchor_region);
            }
        }

        /* draw output image */
        if stat == Ok_0 {
            gdi_transform_acquire(graphics);

            stat = alpha_blend_pixels(
                graphics,
                output_area.left as INT,
                output_area.top as INT,
                output_bits as *mut BYTE,
                output_width,
                output_height,
                output_width * 4,
                PixelFormat32bppARGB,
            );

            gdi_transform_release(graphics);
        }

        free(brush_bits as *mut core::ffi::c_void);
        free(dyn_dash_pattern as *mut core::ffi::c_void);
        free(output_bits as *mut core::ffi::c_void);
    }

    GdipDeletePath(flat_path);
    GdipDeletePath(anchor_path);

    return stat;
}

unsafe extern "C" fn SOFTWARE_GdipDrawPath(
    mut graphics: *mut GpGraphics,
    mut pen: *mut GpPen,
    mut path: *mut GpPath,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut wide_path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    let mut transform: *mut GpMatrix = ::core::ptr::null_mut::<GpMatrix>();
    let mut flatness: REAL = 1.0f32;
    if (*pen).unit as ::core::ffi::c_uint == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if ((*pen).width as ::core::ffi::c_double) < 1.415f64 {
            return SOFTWARE_GdipDrawThinPath(graphics, pen, path);
        }
    } else {
        let mut points: [GpPointF; 3] = [
            PointF {
                X: 0 as REAL,
                Y: 0 as REAL,
            },
            PointF {
                X: 1 as REAL,
                Y: 0 as REAL,
            },
            PointF {
                X: 0 as REAL,
                Y: 1 as REAL,
            },
        ];
        points[1 as usize].X = (*pen).width;
        points[2 as usize].Y = (*pen).width;
        stat = gdip_transform_points(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            &raw mut points as *mut GpPointF,
            3 as INT,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        if (((points[1 as usize].X
            - points[0 as usize].X)
            * (points[1 as usize].X
                - points[0 as usize].X)
            + (points[1 as usize].Y
                - points[0 as usize].Y)
                * (points[1 as usize].Y
                    - points[0 as usize].Y))
            as ::core::ffi::c_double)
            < 2.0001f64
            && (((points[2 as usize].X
                - points[0 as usize].X)
                * (points[2 as usize].X
                    - points[0 as usize].X)
                + (points[2 as usize].Y
                    - points[0 as usize].Y)
                    * (points[2 as usize].Y
                        - points[0 as usize].Y))
                as ::core::ffi::c_double)
                < 2.0001f64
        {
            return SOFTWARE_GdipDrawThinPath(graphics, pen, path);
        }
    }
    stat = GdipClonePath(path, &raw mut wide_path);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    if (*pen).unit as ::core::ffi::c_uint == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        stat = GdipCreateMatrix(&raw mut transform);
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = get_graphics_transform(
                graphics,
                4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
                CoordinateSpaceWorld,
                transform,
            );
        }
    } else {
        let mut t: GpMatrix = GpMatrix { matrix: [0.; 6] };
        stat = get_graphics_transform(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            &raw mut t,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        flatness = (1.0f64
            / sqrt(fmax(
                (t.matrix[0 as usize] * t.matrix[0 as usize]
                    + t.matrix[1 as usize]
                        * t.matrix[1 as usize])
                    as ::core::ffi::c_double,
                (t.matrix[2 as usize] * t.matrix[2 as usize]
                    + t.matrix[3 as usize]
                        * t.matrix[3 as usize])
                    as ::core::ffi::c_double,
            ))) as REAL;
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = GdipWidenPath(wide_path, pen, transform, flatness);
    }
    if (*pen).unit as ::core::ffi::c_uint == UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = GdipInvertMatrix(transform);
        }
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = GdipTransformPath(wide_path, transform);
        }
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = GdipFillPath(graphics, (*pen).brush, wide_path);
    }
    GdipDeleteMatrix(transform);
    GdipDeletePath(wide_path);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawPath(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    path: *mut GpPath,
) -> GpStatus {
    let mut retval: GpStatus = Ok_0;
    WINE_TRACE!("(%p, %p, %p)\n", graphics, pen, path);
    if pen.is_null() || graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if (*path).pathdata.Count == 0 {
        return Ok_0;
    }
    if is_metafile_graphics(graphics) != 0 {
        retval = METAFILE_DrawPath((*graphics).image as *mut GpMetafile, pen, path);
    } else if has_gdi_dc(graphics) == 0
        || (*graphics).alpha_hdc != 0
        || brush_can_fill_path((*pen).brush, FALSE) == 0
    {
        retval = SOFTWARE_GdipDrawPath(graphics, pen, path);
    } else {
        retval = GDI32_GdipDrawPath(graphics, pen, path);
    }
    return retval;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawPie(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    let mut status: GpStatus;
    let mut path: *mut GpPath = core::ptr::null_mut();

    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f)\n", graphics, pen, x as ::core::ffi::c_double, y as ::core::ffi::c_double, width as ::core::ffi::c_double, height as ::core::ffi::c_double, startAngle as ::core::ffi::c_double, sweepAngle as ::core::ffi::c_double);

    if graphics.is_null() || pen.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    status = GdipCreatePath(FillModeAlternate, &raw mut path);
    if status != Ok_0 {
        return status;
    }

    status = GdipAddPathPie(path, x, y, width, height, startAngle, sweepAngle);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }

    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawPieI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    return GdipDrawPie(
        graphics,
        pen,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
        startAngle,
        sweepAngle,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawRectangle(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut rect: GpRectF = GpRectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };

    set_rect(core::ptr::addr_of_mut!(rect), x, y, width, height);
    return GdipDrawRectangles(graphics, pen, core::ptr::addr_of_mut!(rect), 1);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawRectangleI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
) -> GpStatus {
    return GdipDrawRectangle(
        graphics,
        pen,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawRectangles(
    mut graphics: *mut GpGraphics,
    mut pen: *mut GpPen,
    mut rects: *const GpRectF,
    mut count: INT,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, pen, rects, count);
    if graphics.is_null() || pen.is_null() || rects.is_null() || count < 1 {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        return METAFILE_DrawRectangles((*graphics).image as *mut GpMetafile, pen, rects, count);
    }
    status = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if status != Ok_0 {
        return status;
    }
    status = GdipAddPathRectangles(path, rects, count);
    if status == Ok_0 {
        status = GdipDrawPath(graphics, pen, path);
    }
    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawRectanglesI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    rects: *const GpRect,
    count: INT,
) -> GpStatus {
    let mut rectsF: *mut GpRectF;
    let mut ret: GpStatus;
    let mut i: INT;

    if rects.is_null() || count <= 0 {
        return InvalidParameter;
    }

    rectsF = malloc(
        (core::mem::size_of::<GpRectF>()).wrapping_mul(count as usize),
    ) as *mut GpRectF;
    if rectsF.is_null() {
        return OutOfMemory;
    }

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

    ret = GdipDrawRectangles(graphics, pen, rectsF, count);
    free(rectsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillClosedCurve2(graphics: *mut GpGraphics, brush: *mut GpBrush, points: *const GpPointF, count: INT, tension: REAL, fill: GpFillMode) -> GpStatus {
    let mut path: *mut GpPath = core::ptr::null_mut();
    let mut status: GpStatus;

    if graphics.is_null() || brush.is_null() || points.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if count == 1 {
        /* Do nothing */
        return Ok_0;
    }

    status = GdipCreatePath(fill, core::ptr::addr_of_mut!(path));
    if status != Ok_0 {
        return status;
    }

    status = GdipAddPathClosedCurve2(path, points, count, tension);
    if status == Ok_0 {
        status = GdipFillPath(graphics, brush, path);
    }

    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillClosedCurve2I(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut points: *const GpPoint,
    mut count: INT,
    mut tension: REAL,
    mut fill: GpFillMode,
) -> GpStatus {
    let mut ptf: *mut GpPointF = core::ptr::null_mut();
    let mut stat: GpStatus;
    let mut i: INT;
    TRACE!(
        "(%p, %p, %p, %d, %.2f, %d)\n",
        graphics,
        brush,
        points,
        count,
        tension as core::ffi::c_double,
        fill as core::ffi::c_uint
    );
    if points.is_null() || count == 0 {
        return InvalidParameter;
    }
    if count == 1 {
        return Ok_0;
    }
    ptf = malloc(
        (core::mem::size_of::<GpPointF>() as size_t).wrapping_mul(count as size_t),
    ) as *mut GpPointF;
    if ptf.is_null() {
        return OutOfMemory;
    }
    i = 0;
    while i < count {
        (*ptf.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*ptf.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }
    stat = GdipFillClosedCurve2(graphics, brush, ptf, count, tension, fill);
    free(ptf as *mut core::ffi::c_void);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillClosedCurve(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    points: *const GpPointF,
    count: INT,
) -> GpStatus {
    return GdipFillClosedCurve2(graphics, brush, points, count, 0.5f32, FillModeAlternate);
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillClosedCurveI(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    TRACE!(
        "(%p, %p, %p, %d)\n",
        graphics,
        brush,
        points,
        count
    );
    return GdipFillClosedCurve2I(graphics, brush, points, count, 0.5f32, FillModeAlternate);
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillEllipse(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut path: *mut GpPath = core::ptr::null_mut();
    let mut rect: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };

    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f)\n", graphics, brush, x as core::ffi::c_double, y as core::ffi::c_double, width as core::ffi::c_double, height as core::ffi::c_double);

    if graphics.is_null() || brush.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        set_rect(core::ptr::addr_of_mut!(rect), x, y, width, height);
        return METAFILE_FillEllipse((*graphics).image as *mut GpMetafile, brush, core::ptr::addr_of_mut!(rect));
    }

    stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));

    if stat == Ok_0 {
        stat = GdipAddPathEllipse(path, x, y, width, height);

        if stat == Ok_0 {
            stat = GdipFillPath(graphics, brush, path);
        }

        GdipDeletePath(path);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillEllipseI(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
) -> GpStatus {
    return GdipFillEllipse(
        graphics,
        brush,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
    );
}

unsafe extern "C" fn GDI32_GdipFillPath(graphics: *mut GpGraphics, brush: *mut GpBrush, path: *mut GpPath) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut save_state: INT;
    let mut retval: GpStatus;
    let mut hrgn: HRGN = core::ptr::null_mut();

    if brush_can_fill_path(brush, TRUE) == 0 {
        return NotImplemented;
    }

    retval = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
    if retval as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return retval;
    }

    save_state = SaveDC(hdc) as INT;
    EndPath(hdc);
    SetPolyFillMode(
        hdc,
        if (*path).fill as ::core::ffi::c_uint
            == FillModeAlternate as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            ALTERNATE
        } else {
            WINDING
        },
    );

    retval = get_clip_hrgn(graphics, core::ptr::addr_of_mut!(hrgn));

    'end: {
        if retval as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            break 'end;
        }

        ExtSelectClipRgn(hdc, hrgn, RGN_COPY);

        gdi_transform_acquire(graphics);

        BeginPath(hdc);
        retval = draw_poly(
            graphics,
            core::ptr::null_mut(),
            (*path).pathdata.Points,
            (*path).pathdata.Types,
            (*path).pathdata.Count,
            FALSE,
        );

        if retval as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            EndPath(hdc);
            retval = brush_fill_path(graphics, brush);
        }

        gdi_transform_release(graphics);
    }

    RestoreDC(hdc, save_state);
    DeleteObject(hrgn as HGDIOBJ);
    gdi_dc_release(graphics, hdc);

    return retval;
}

unsafe extern "C" fn SOFTWARE_GdipFillPath(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut path: *mut GpPath,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut rgn: *mut GpRegion = core::ptr::null_mut();

    if brush_can_fill_pixels(brush) == 0 {
        return NotImplemented;
    }

    stat = GdipCreateRegionPath(path, core::ptr::addr_of_mut!(rgn));

    if stat == Ok_0 {
        stat = GdipFillRegion(graphics, brush, rgn);

        GdipDeleteRegion(rgn);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillPath(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    path: *mut GpPath,
) -> GpStatus {
    let mut stat: GpStatus = NotImplemented;
    WINE_TRACE!("(%p, %p, %p)\n", graphics, brush, path);
    if brush.is_null() || graphics.is_null() || path.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if (*path).pathdata.Count == 0 {
        return Ok_0;
    }
    if is_metafile_graphics(graphics) != 0 {
        return METAFILE_FillPath((*graphics).image as *mut GpMetafile, brush, path);
    }
    if (*graphics).image.is_null() && (*graphics).alpha_hdc == 0 {
        stat = GDI32_GdipFillPath(graphics, brush, path);
    }
    if stat as ::core::ffi::c_uint == NotImplemented as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = SOFTWARE_GdipFillPath(graphics, brush, path);
    }
    if stat as ::core::ffi::c_uint == NotImplemented as ::core::ffi::c_int as ::core::ffi::c_uint {
        WINE_FIXME!("Not implemented for brushtype %i\n", (*brush).bt as ::core::ffi::c_uint);
        stat = Ok_0;
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillPie(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut path: *mut GpPath = core::ptr::null_mut::<GpPath>();
    let mut rect: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f)\n", graphics, brush, x as ::core::ffi::c_double, y as ::core::ffi::c_double, width as ::core::ffi::c_double, height as ::core::ffi::c_double, startAngle as ::core::ffi::c_double, sweepAngle as ::core::ffi::c_double);
    if graphics.is_null() || brush.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        set_rect(core::ptr::addr_of_mut!(rect), x, y, width, height);
        return METAFILE_FillPie(
            (*graphics).image as *mut GpMetafile,
            brush,
            core::ptr::addr_of_mut!(rect),
            startAngle,
            sweepAngle,
        );
    }
    stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = GdipAddPathPie(path, x, y, width, height, startAngle, sweepAngle);
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = GdipFillPath(graphics, brush, path);
        }
        GdipDeletePath(path);
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillPieI(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut x: INT,
    mut y: INT,
    mut width: INT,
    mut height: INT,
    mut startAngle: REAL,
    mut sweepAngle: REAL,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %d, %d, %d, %d, %.2f, %.2f)\n", graphics, brush, x, y, width, height, startAngle as ::core::ffi::c_double, sweepAngle as ::core::ffi::c_double);
    return GdipFillPie(
        graphics,
        brush,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
        startAngle,
        sweepAngle,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillPolygon(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    points: *const GpPointF,
    count: INT,
    fillMode: GpFillMode,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut path: *mut GpPath = core::ptr::null_mut();
    if graphics.is_null() || brush.is_null() || points.is_null() || count == 0 {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    stat = GdipCreatePath(fillMode, core::ptr::addr_of_mut!(path));
    if stat == Ok_0 {
        stat = GdipAddPathPolygon(path, points, count);
        if stat == Ok_0 {
            stat = GdipFillPath(graphics, brush, path);
        }
        GdipDeletePath(path);
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillPolygonI(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    points: *const GpPoint,
    count: INT,
    fillMode: GpFillMode,
) -> GpStatus {
    // WINE_TRACE("(%p, %p, %p, %d, %d)\n", graphics, brush, points, count, fillMode) elided: trace-only, no behavior.
    let mut stat: GpStatus = Ok_0;
    let mut path: *mut GpPath = core::ptr::null_mut();

    if graphics.is_null() || brush.is_null() || points.is_null() || count == 0 {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    stat = GdipCreatePath(fillMode, core::ptr::addr_of_mut!(path));

    if stat == Ok_0 {
        stat = GdipAddPathPolygonI(path, points, count);

        if stat == Ok_0 {
            stat = GdipFillPath(graphics, brush, path);
        }

        GdipDeletePath(path);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillPolygon2(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut points: *const GpPointF,
    mut count: INT,
) -> GpStatus {
    TRACE!("(%p, %p, %p, %d)\n", graphics, brush, points, count);

    return GdipFillPolygon(graphics, brush, points, count, 0 /* FillModeAlternate */);
}
#[no_mangle]
pub unsafe extern "system" fn GdipFillPolygon2I(graphics: *mut GpGraphics, brush: *mut GpBrush, points: *const GpPoint, count: INT) -> GpStatus {
    return GdipFillPolygonI(graphics, brush, points, count, 0 /* FillModeAlternate */);
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillRectangle(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
) -> GpStatus {
    let mut rect: GpRectF = core::mem::zeroed();

    set_rect(core::ptr::addr_of_mut!(rect), x, y, width, height);
    return GdipFillRectangles(graphics, brush, core::ptr::addr_of_mut!(rect), 1);
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillRectangleI(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
) -> GpStatus {
    let mut rect: GpRectF = core::mem::zeroed();

    set_rect(
        core::ptr::addr_of_mut!(rect),
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
    );
    return GdipFillRectangles(
        graphics,
        brush,
        core::ptr::addr_of_mut!(rect),
        1,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillRectangles(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut rects: *const GpRectF,
    mut count: INT,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut path: *mut GpPath = core::ptr::null_mut::<GpPath>();
    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, brush, rects, count);
    if graphics.is_null() || brush.is_null() || rects.is_null() || count <= 0 {
        return InvalidParameter;
    }
    if is_metafile_graphics(graphics) != 0 {
        status = METAFILE_FillRectangles((*graphics).image as *mut GpMetafile, brush, rects, count);
        /* FIXME: Add gdi32 drawing. */
        return status;
    }

    status = GdipCreatePath(FillModeAlternate, &raw mut path);
    if status != Ok_0 {
        return status;
    }

    status = GdipAddPathRectangles(path, rects, count);
    if status == Ok_0 {
        status = GdipFillPath(graphics, brush, path);
    }

    GdipDeletePath(path);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillRectanglesI(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    rects: *const GpRect,
    count: INT,
) -> GpStatus {
    let mut rectsF: *mut GpRectF = core::ptr::null_mut();
    let mut ret: GpStatus;
    let mut i: INT;

    WINE_TRACE!("(%p, %p, %p, %d)\n", graphics, brush, rects, count);

    if rects.is_null() || count <= 0 {
        return InvalidParameter;
    }

    rectsF = malloc(
        (core::mem::size_of::<GpRectF>() as usize).wrapping_mul(count as usize),
    ) as *mut GpRectF;
    if rectsF.is_null() {
        return OutOfMemory;
    }

    i = 0 as INT;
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

    ret = GdipFillRectangles(graphics, brush, rectsF, count);
    free(rectsF as *mut core::ffi::c_void);

    return ret;
}

unsafe extern "C" fn GDI32_GdipFillRegion(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    region: *mut GpRegion,
) -> GpStatus {
    let mut save_state: INT = 0;
    let mut status: GpStatus = Ok_0;
    let mut hdc: HDC = core::ptr::null_mut();
    let mut hrgn: HRGN = core::ptr::null_mut();
    let mut rc: RECT = core::mem::zeroed();

    if brush_can_fill_path(brush, TRUE) == 0 {
        return NotImplemented;
    }

    status = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
    if status != Ok_0 {
        return status;
    }

    save_state = SaveDC(hdc) as INT;
    EndPath(hdc);

    'end: {
        hrgn = core::ptr::null_mut();
        status = get_clip_hrgn(graphics, core::ptr::addr_of_mut!(hrgn));
        if status != Ok_0 {
            break 'end;
        }

        ExtSelectClipRgn(hdc, hrgn, RGN_COPY);
        DeleteObject(hrgn as HGDIOBJ);

        status = GdipGetRegionHRgn(region, graphics, core::ptr::addr_of_mut!(hrgn));
        if status != Ok_0 {
            break 'end;
        }

        ExtSelectClipRgn(hdc, hrgn, RGN_AND);
        DeleteObject(hrgn as HGDIOBJ);

        if GetClipBox(hdc, core::ptr::addr_of_mut!(rc)) != NULLREGION {
            BeginPath(hdc);
            Rectangle(
                hdc,
                rc.left as ::core::ffi::c_int,
                rc.top as ::core::ffi::c_int,
                rc.right as ::core::ffi::c_int,
                rc.bottom as ::core::ffi::c_int,
            );
            EndPath(hdc);

            status = brush_fill_path(graphics, brush);
        }
    }

    RestoreDC(hdc, save_state as ::core::ffi::c_int);
    gdi_dc_release(graphics, hdc);

    return status;
}

unsafe extern "C" fn SOFTWARE_GdipFillRegion(
    mut graphics: *mut GpGraphics,
    mut brush: *mut GpBrush,
    mut region: *mut GpRegion,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut temp_region: *mut GpRegion = ::core::ptr::null_mut::<GpRegion>();
    let mut world_to_device: GpMatrix = GpMatrix { matrix: [0.; 6] };
    let mut graphics_bounds: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut pixel_data: *mut DWORD = ::core::ptr::null_mut::<DWORD>();
    let mut hregion: HRGN = ::core::ptr::null_mut::<HRGN__>();
    let mut bound_rect: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut gp_bound_rect: GpRect = Rect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    if brush_can_fill_pixels(brush) == 0 {
        return NotImplemented;
    }
    stat = gdi_transform_acquire(graphics);
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = get_graphics_device_bounds(graphics, &raw mut graphics_bounds);
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = GdipCloneRegion(region, &raw mut temp_region);
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = get_graphics_transform(
            graphics,
            4 as GpCoordinateSpace,
            CoordinateSpaceWorld,
            &raw mut world_to_device,
        );
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = GdipTransformRegion(temp_region, &raw mut world_to_device);
        }
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = GdipCombineRegionRect(
                temp_region,
                &raw mut graphics_bounds,
                CombineModeIntersect,
            );
        }
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = GdipGetRegionHRgn(
                temp_region,
                ::core::ptr::null_mut::<GpGraphics>(),
                &raw mut hregion,
            );
        }
        GdipDeleteRegion(temp_region);
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
        && GetRgnBox(hregion, &raw mut bound_rect) == NULLREGION
    {
        DeleteObject(hregion as HGDIOBJ);
        gdi_transform_release(graphics);
        return Ok_0;
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        gp_bound_rect.X = bound_rect.left as INT;
        gp_bound_rect.Y = bound_rect.top as INT;
        gp_bound_rect.Width = (bound_rect.right - bound_rect.left) as INT;
        gp_bound_rect.Height = (bound_rect.bottom - bound_rect.top) as INT;
        pixel_data = calloc(
            (gp_bound_rect.Width * gp_bound_rect.Height) as size_t,
            ::core::mem::size_of::<DWORD>() as size_t,
        ) as *mut DWORD;
        if pixel_data.is_null() {
            stat = OutOfMemory;
        }
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = brush_fill_pixels(
                graphics,
                brush,
                pixel_data,
                &raw mut gp_bound_rect,
                gp_bound_rect.Width as UINT,
            );
            if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                stat = alpha_blend_pixels_hrgn(
                    graphics,
                    gp_bound_rect.X,
                    gp_bound_rect.Y,
                    pixel_data as *mut BYTE,
                    gp_bound_rect.Width,
                    gp_bound_rect.Height,
                    gp_bound_rect.Width * 4,
                    hregion,
                    PixelFormat32bppARGB,
                );
            }
            free(pixel_data as *mut ::core::ffi::c_void);
        }
        DeleteObject(hregion as HGDIOBJ);
    }
    gdi_transform_release(graphics);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFillRegion(
    graphics: *mut GpGraphics,
    brush: *mut GpBrush,
    region: *mut GpRegion,
) -> GpStatus {
    let mut stat: GpStatus = NotImplemented;

    if !(!graphics.is_null() && !brush.is_null() && !region.is_null()) {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_FillRegion((*graphics).image as *mut GpMetafile, brush, region);
    } else {
        if (*graphics).image.is_null() && (*graphics).alpha_hdc == 0 {
            stat = GDI32_GdipFillRegion(graphics, brush, region);
        }

        if stat as ::core::ffi::c_uint == NotImplemented as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = SOFTWARE_GdipFillRegion(graphics, brush, region);
        }
    }

    if stat as ::core::ffi::c_uint == NotImplemented as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = Ok_0;
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFlush(graphics: *mut GpGraphics, intention: GpFlushIntention) -> GpStatus {
    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    /* We have no internal operation queue, so there's no need to clear it. */

    if has_gdi_dc(graphics) != 0 {
        GdiFlush();
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetClipBounds(graphics: *mut GpGraphics, rect: *mut GpRectF) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut clip: *mut GpRegion = core::ptr::null_mut();
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    status = GdipCreateRegion(core::ptr::addr_of_mut!(clip));
    if status != Ok_0 {
        return status;
    }
    status = GdipGetClip(graphics, clip);
    if status == Ok_0 {
        status = GdipGetRegionBounds(clip, graphics, rect);
    }
    GdipDeleteRegion(clip);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetClipBoundsI(graphics: *mut GpGraphics, rect: *mut GpRect) -> GpStatus {
    let mut rectf: GpRectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut stat: GpStatus = Ok_0;

    if rect.is_null() {
        return InvalidParameter;
    }

    stat = GdipGetClipBounds(graphics, core::ptr::addr_of_mut!(rectf));
    if stat == Ok_0 {
        (*rect).X = gdip_round(rectf.X);
        (*rect).Y = gdip_round(rectf.Y);
        (*rect).Width = gdip_round(rectf.Width);
        (*rect).Height = gdip_round(rectf.Height);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCompositingMode(
    graphics: *mut GpGraphics,
    mode: *mut CompositingMode,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, mode);
    if graphics.is_null() || mode.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *mode = (*graphics).compmode;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCompositingQuality(
    mut graphics: *mut GpGraphics,
    mut quality: *mut CompositingQuality,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, quality);
    if graphics.is_null() || quality.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *quality = (*graphics).compqual;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetInterpolationMode(
    mut graphics: *mut GpGraphics,
    mut mode: *mut InterpolationMode,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, mode);
    if graphics.is_null() || mode.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *mode = (*graphics).interpolation;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetNearestColor(graphics: *mut GpGraphics, argb: *mut ARGB) -> GpStatus {
    if graphics.is_null() || argb.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if !(*graphics).image.is_null()
        && (*(*graphics).image).type_ as ::core::ffi::c_uint
            == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        static mut once: ::core::ffi::c_int = 0;
        let mut bitmap: *mut GpBitmap = (*graphics).image as *mut GpBitmap;
        if IsIndexedPixelFormat((*bitmap).format) != 0 && {
            let fresh23 = once;
            once = once + 1;
            fresh23 == 0
        } {
            FIXME!("(%p, %p): Passing color unmodified\n", graphics, argb);
        }
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPageScale(
    mut graphics: *mut GpGraphics,
    mut scale: *mut REAL,
) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, scale);

    if graphics.is_null() || scale.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    *scale = (*graphics).scale;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPageUnit(graphics: *mut GpGraphics, unit: *mut GpUnit) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, unit);
    if graphics.is_null() || unit.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *unit = (*graphics).unit;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPixelOffsetMode(
    mut graphics: *mut GpGraphics,
    mut mode: *mut PixelOffsetMode,
) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, mode);
    if graphics.is_null() || mode.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *mode = (*graphics).pixeloffset;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetSmoothingMode(
    graphics: *mut GpGraphics,
    mode: *mut SmoothingMode,
) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, mode);

    if graphics.is_null() || mode.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    *mode = (*graphics).smoothing;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetTextContrast(
    mut graphics: *mut GpGraphics,
    mut contrast: *mut UINT,
) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, contrast);

    if graphics.is_null() || contrast.is_null() {
        return InvalidParameter;
    }

    *contrast = (*graphics).textcontrast;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetTextRenderingHint(
    mut graphics: *mut GpGraphics,
    mut hint: *mut TextRenderingHint,
) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, hint);
    if graphics.is_null() || hint.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *hint = (*graphics).texthint;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetVisibleClipBounds(graphics: *mut GpGraphics, rect: *mut GpRectF) -> GpStatus {
    let mut clip_rgn: *mut GpRegion = core::ptr::null_mut();
    let mut stat: GpStatus;
    let mut device_to_world: GpMatrix = GpMatrix { matrix: [0.0; 6] };

    if graphics.is_null() || rect.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    /* intersect window and graphics clipping regions */
    stat = GdipCreateRegion(core::ptr::addr_of_mut!(clip_rgn));
    if stat != Ok_0 {
        return stat;
    }

    'cleanup: {
        stat = get_visible_clip_region(graphics, clip_rgn);
        if stat != Ok_0 {
            break 'cleanup;
        }

        /* transform to world coordinates */
        stat = get_graphics_transform(
            graphics,
            CoordinateSpaceWorld,
            CoordinateSpaceDevice,
            core::ptr::addr_of_mut!(device_to_world),
        );
        if stat != Ok_0 {
            break 'cleanup;
        }

        stat = GdipTransformRegion(clip_rgn, core::ptr::addr_of_mut!(device_to_world));
        if stat != Ok_0 {
            break 'cleanup;
        }

        /* get bounds of the region */
        stat = GdipGetRegionBounds(clip_rgn, graphics, rect);
    }

    GdipDeleteRegion(clip_rgn);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetVisibleClipBoundsI(graphics: *mut GpGraphics, rect: *mut GpRect) -> GpStatus {
    let mut rectf: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut stat: GpStatus;

    if graphics.is_null() || rect.is_null() {
        return InvalidParameter;
    }

    stat = GdipGetVisibleClipBounds(graphics, core::ptr::addr_of_mut!(rectf));
    if stat == Ok_0 {
        (*rect).X = gdip_round(rectf.X);
        (*rect).Y = gdip_round(rectf.Y);
        (*rect).Width = gdip_round(rectf.Width);
        (*rect).Height = gdip_round(rectf.Height);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetWorldTransform(
    graphics: *mut GpGraphics,
    matrix: *mut GpMatrix,
) -> GpStatus {
    TRACE!("(%p, %s)\n", graphics, debugstr_matrix(matrix));

    if graphics.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    *matrix = (*graphics).worldtrans;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGraphicsClear(graphics: *mut GpGraphics, color: ARGB) -> GpStatus {
    let mut brush: *mut GpSolidFill = core::ptr::null_mut();
    let mut stat: GpStatus;
    let mut wnd_rect: GpRectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut prev_comp_mode: CompositingMode = CompositingModeSourceOver; // C: uninitialised local, set by GdipGetCompositingMode

    TRACE!("(%p, %lx)\n", graphics, color);

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        return METAFILE_GraphicsClear((*graphics).image as *mut GpMetafile, color);
    }

    stat = GdipCreateSolidFill(color, core::ptr::addr_of_mut!(brush));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_uint {
        return stat;
    }

    stat = GdipGetVisibleClipBounds(graphics, core::ptr::addr_of_mut!(wnd_rect));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_uint {
        GdipDeleteBrush(brush as *mut GpBrush);
        return stat;
    }

    GdipGetCompositingMode(graphics, core::ptr::addr_of_mut!(prev_comp_mode));
    GdipSetCompositingMode(graphics, CompositingModeSourceCopy);
    GdipFillRectangle(
        graphics,
        brush as *mut GpBrush,
        wnd_rect.X,
        wnd_rect.Y,
        wnd_rect.Width,
        wnd_rect.Height,
    );
    GdipSetCompositingMode(graphics, prev_comp_mode);

    GdipDeleteBrush(brush as *mut GpBrush);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsClipEmpty(
    mut graphics: *mut GpGraphics,
    mut res: *mut BOOL,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, res);
    if graphics.is_null() || res.is_null() {
        return InvalidParameter;
    }
    return GdipIsEmptyRegion((*graphics).clip, graphics, res);
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisiblePoint(
    graphics: *mut GpGraphics,
    x: REAL,
    y: REAL,
    result: *mut BOOL,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut rgn: *mut GpRegion = core::ptr::null_mut::<GpRegion>();
    let mut pt: GpPointF = PointF { X: 0., Y: 0. };
    WINE_TRACE!("(%p, %.2f, %.2f, %p)\n", graphics, x as ::core::ffi::c_double, y as ::core::ffi::c_double, result);
    if graphics.is_null() || result.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    pt.X = x;
    pt.Y = y;
    stat = GdipTransformPoints(
        graphics,
        CoordinateSpaceDevice,
        CoordinateSpaceWorld,
        core::ptr::addr_of_mut!(pt),
        1,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    stat = GdipCreateRegion(core::ptr::addr_of_mut!(rgn));
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    stat = get_visible_clip_region(graphics, rgn);
    if !(stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint) {
        stat = GdipIsVisibleRegionPoint(rgn, pt.X, pt.Y, graphics, result);
    }
    GdipDeleteRegion(rgn);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisiblePointI(graphics: *mut GpGraphics, x: INT, y: INT, result: *mut BOOL) -> GpStatus {
    return GdipIsVisiblePoint(graphics, x as REAL, y as REAL, result);
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleRect(
    graphics: *mut GpGraphics,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    result: *mut BOOL,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut rgn: *mut GpRegion = core::ptr::null_mut();
    let mut pts: [GpPointF; 2 as usize] =
        [PointF { X: 0., Y: 0. }; 2 as usize];

    WINE_TRACE!("(%p %.2f %.2f %.2f %.2f %p)\n", graphics, x as f64, y as f64, width as f64, height as f64, result);

    if graphics.is_null() || result.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    pts[0 as usize].X = x;
    pts[0 as usize].Y = y;
    pts[1 as usize].X = x + width;
    pts[1 as usize].Y = y + height;

    stat = GdipTransformPoints(
        graphics,
        CoordinateSpaceDevice,
        CoordinateSpaceWorld,
        core::ptr::addr_of_mut!(pts) as *mut GpPointF,
        2 as INT,
    );
    if stat != Ok_0 {
        return stat;
    }

    pts[1 as usize].X -= pts[0 as usize].X;
    pts[1 as usize].Y -= pts[0 as usize].Y;

    stat = GdipCreateRegion(core::ptr::addr_of_mut!(rgn));
    if stat != Ok_0 {
        return stat;
    }

    stat = get_visible_clip_region(graphics, rgn);
    if stat == Ok_0 {
        stat = GdipIsVisibleRegionRect(
            rgn,
            pts[0 as usize].X,
            pts[0 as usize].Y,
            pts[1 as usize].X,
            pts[1 as usize].Y,
            graphics,
            result,
        );
    }

    GdipDeleteRegion(rgn);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleRectI(graphics: *mut GpGraphics, x: INT, y: INT, width: INT, height: INT, result: *mut BOOL) -> GpStatus {
    return GdipIsVisibleRect(graphics, x as REAL, y as REAL, width as REAL, height as REAL, result);
}

unsafe extern "C" fn generate_font_link_info(
    info: *mut gdip_format_string_info,
    length: DWORD,
    base_font: *const GpFont,
) {
    let mut iMLFL: *mut IMLangFontLink = core::ptr::null_mut::<IMLangFontLink>();
    let mut gpfont: *mut GpFont = core::ptr::null_mut::<GpFont>();
    let mut map_hfont: HFONT = core::ptr::null_mut::<HFONT__>();
    let mut hfont: HFONT = core::ptr::null_mut::<HFONT__>();
    let mut old_font: HFONT = core::ptr::null_mut::<HFONT__>();
    let mut processed: LONG = 0;
    let mut progress: LONG = 0;
    let mut section: *mut gdip_font_link_section = core::ptr::null_mut::<gdip_font_link_section>();
    let mut string_codepages: DWORD = 0;
    let mut glyph_indices: *mut WORD = core::ptr::null_mut::<WORD>();
    let mut hr: HRESULT = 0;

    list_init(core::ptr::addr_of_mut!((*info).font_link_info.sections));
    (*info).font_link_info.base_font = base_font;

    glyph_indices = calloc(length as size_t, core::mem::size_of::<WORD>() as size_t) as *mut WORD;
    GetGlyphIndicesW(
        (*info).hdc,
        (*info).string as LPCWSTR,
        length as ::core::ffi::c_int,
        glyph_indices as LPWORD,
        GGI_MARK_NONEXISTING_GLYPHS as DWORD,
    );

    /* Newlines won't have a glyph but don't need a fallback */
    progress = 0;
    while (progress as DWORD) < length {
        if *(*info).string.offset(progress as isize) as ::core::ffi::c_int == '\r' as i32
            || *(*info).string.offset(progress as isize) as ::core::ffi::c_int == '\n' as i32
        {
            *glyph_indices.offset(progress as isize) = 0 as WORD;
        }
        progress += 1;
    }

    GetGlobalFontLinkObject(core::ptr::addr_of_mut!(iMLFL) as *mut *mut c_void);

    get_font_hfont(
        (*info).graphics,
        base_font,
        core::ptr::null::<GpStringFormat>(),
        core::ptr::addr_of_mut!(hfont),
        core::ptr::null_mut::<LOGFONTW>(),
        core::ptr::null::<GpMatrix>(),
    );

    progress = 0;
    while (progress as DWORD) < length {
        section = calloc(
            1 as size_t,
            core::mem::size_of::<gdip_font_link_section>() as size_t,
        ) as *mut gdip_font_link_section;
        (*section).start = progress as DWORD;

        if *glyph_indices.offset(progress as isize) as ::core::ffi::c_int
            != 0xffff as ::core::ffi::c_int
        {
            (*section).font = base_font as *mut GpFont;

            processed = 0;
            while ((progress + processed) as DWORD) < length
                && *glyph_indices.offset((progress + processed) as isize) as ::core::ffi::c_int
                    != 0xffff as ::core::ffi::c_int
            {
                processed += 1;
            }
        } else {
            IMLangFontLink_GetStrCodePages(
                iMLFL,
                (*info).string.offset(progress as isize) as *const WCHAR,
                length.wrapping_sub(progress as DWORD) as LONG,
                0 as DWORD,
                core::ptr::addr_of_mut!(string_codepages),
                core::ptr::addr_of_mut!(processed),
            );
            hr = IMLangFontLink_MapFont(
                iMLFL,
                (*info).hdc,
                string_codepages,
                hfont,
                core::ptr::addr_of_mut!(map_hfont),
            );
            if hr >= 0 {
                old_font = SelectObject((*info).hdc, map_hfont as HGDIOBJ) as HFONT;
                GdipCreateFontFromDC((*info).hdc, core::ptr::addr_of_mut!(gpfont));
                SelectObject((*info).hdc, old_font as HGDIOBJ);
                IMLangFontLink_ReleaseFont(iMLFL, map_hfont);
                (*section).font = gpfont;
            } else {
                (*section).font = base_font as *mut GpFont;
            }
        }

        (*section).end = (*section).start.wrapping_add(processed as DWORD);
        list_add_tail(
            core::ptr::addr_of_mut!((*info).font_link_info.sections),
            core::ptr::addr_of_mut!((*section).entry),
        );
        progress += processed;
    }

    DeleteObject(hfont as HGDIOBJ);
    IMLangFontLink_Release(iMLFL);
    free(glyph_indices as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn font_link_get_text_extent_point(
    info: *mut gdip_format_string_info,
    index: INT,
    length: ::core::ffi::c_int,
    max_ext: ::core::ffi::c_int,
    fit: LPINT,
    size: *mut SIZE,
) {
    let mut to_measure_length: DWORD = 0;
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut oldhfont: HFONT = core::ptr::null_mut();
    let mut sizeaux: SIZE = SIZE { cx: 0, cy: 0 };
    let mut i: ::core::ffi::c_int = index as ::core::ffi::c_int;
    let mut fitaux: ::core::ffi::c_int = 0;
    let mut section: *mut gdip_font_link_section = core::ptr::null_mut();
    let mut max_ext = max_ext;

    (*size).cx = 0;
    (*size).cy = 0;

    if !fit.is_null() {
        *fit = 0;
    }

    section = ((*info).font_link_info.sections.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(gdip_font_link_section, entry) as isize),
    ) as *mut gdip_font_link_section;
    while core::ptr::addr_of_mut!((*section).entry)
        != core::ptr::addr_of_mut!((*info).font_link_info.sections)
    {
        if !(i as DWORD >= (*section).end) {
            to_measure_length = min!(
                (length - (i - index)) as DWORD,
                (*section).end.wrapping_sub(i as DWORD),
            );

            get_font_hfont(
                (*info).graphics,
                (*section).font,
                core::ptr::null::<GpStringFormat>(),
                core::ptr::addr_of_mut!(hfont),
                core::ptr::null_mut::<LOGFONTW>(),
                core::ptr::null::<GpMatrix>(),
            );
            oldhfont = SelectObject((*info).hdc, hfont as HGDIOBJ) as HFONT;
            GetTextExtentExPointW(
                (*info).hdc,
                (*info).string.offset(i as isize) as LPCWSTR,
                to_measure_length as ::core::ffi::c_int,
                max_ext,
                core::ptr::addr_of_mut!(fitaux),
                core::ptr::null_mut::<::core::ffi::c_int>(),
                core::ptr::addr_of_mut!(sizeaux),
            );
            SelectObject((*info).hdc, oldhfont as HGDIOBJ);
            DeleteObject(hfont as HGDIOBJ);

            max_ext -= sizeaux.cx as ::core::ffi::c_int;
            if !fit.is_null() {
                *fit += fitaux;
            }
            (*size).cx += sizeaux.cx;
            (*size).cy = max!((*size).cy, sizeaux.cy);

            i = (i as DWORD).wrapping_add(to_measure_length) as ::core::ffi::c_int;
            if (i - index) >= length || (fitaux as DWORD) < to_measure_length {
                break;
            }
        }
        section = ((*section).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(gdip_font_link_section, entry) as isize),
        ) as *mut gdip_font_link_section;
    }
}

unsafe extern "C" fn release_font_link_info(mut font_link_info: *mut gdip_font_link_info) {
    let mut entry: *mut list = core::ptr::null_mut::<list>();
    loop {
        entry = list_head(core::ptr::addr_of_mut!((*font_link_info).sections));
        if entry.is_null() {
            break;
        }
        let mut section: *mut gdip_font_link_section = (entry as *mut i8).offset(
            -(core::mem::offset_of!(gdip_font_link_section, entry) as isize),
        ) as *mut gdip_font_link_section;
        list_remove(entry);
        if (*section).font != (*font_link_info).base_font as *mut GpFont {
            GdipDeleteFont((*section).font);
        }
        free(section as *mut core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn gdip_format_string(graphics: *mut GpGraphics, hdc: HDC, string: *const WCHAR, mut length: INT, font: *const GpFont, rect: *const RectF, mut format: *const GpStringFormat, ignore_empty_clip: ::core::ffi::c_int, callback: gdip_format_string_callback, user_data: *mut ::core::ffi::c_void) -> GpStatus {
    let mut stringdup: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut sum: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    let mut fit: ::core::ffi::c_int = 0;
    let mut fitcpy: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut lret: ::core::ffi::c_int = 0;
    let mut nwidth: ::core::ffi::c_int = 0;
    let mut nheight: ::core::ffi::c_int = 0;
    let mut lineend: ::core::ffi::c_int = 0;
    let mut lineno: ::core::ffi::c_int = 0;
    let mut bounds: RectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut halign: StringAlignment = StringAlignmentNear;
    let mut stat: GpStatus = Ok_0;
    let mut size: SIZE = SIZE { cx: 0, cy: 0 };
    let mut hkprefix: HotkeyPrefix = HotkeyPrefixNone;
    let mut hotkeyprefix_offsets: *mut INT = ::core::ptr::null_mut::<INT>();
    let mut hotkeyprefix_count: INT = 0;
    let mut hotkeyprefix_pos: INT = 0;
    let mut hotkeyprefix_end_pos: INT = 0;
    let mut seen_prefix: BOOL = FALSE;
    let mut unixstyle_newline: BOOL = TRUE;
    let mut info: gdip_format_string_info = core::mem::zeroed();

    info.graphics = graphics;
    info.hdc = hdc;
    info.rect = rect;
    info.bounds = &raw mut bounds;
    info.user_data = user_data;

    if length == -1 {
        length = lstrlenW(string as LPCWSTR) as INT;
    }

    stringdup = calloc(
        (length + 1) as size_t,
        ::core::mem::size_of::<WCHAR>() as size_t,
    ) as *mut WCHAR;
    if stringdup.is_null() {
        return OutOfMemory;
    }

    info.string = stringdup;

    if format.is_null() {
        format = &raw const default_drawstring_format as *const GpStringFormat;
    }

    info.format = format;

    nwidth = ((*rect).Width + 0.005f32) as ::core::ffi::c_int;
    nheight = ((*rect).Height + 0.005f32) as ::core::ffi::c_int;
    if ignore_empty_clip != 0 {
        if nwidth == 0 {
            nwidth = INT_MAX as INT;
        }
        if nheight == 0 {
            nheight = INT_MAX as INT;
        }
    }

    hkprefix = (*format).hkprefix;

    if hkprefix as ::core::ffi::c_uint == HotkeyPrefixShow as ::core::ffi::c_int as ::core::ffi::c_uint {
        i = 0;
        while i < length {
            if *string.offset(i as isize) as ::core::ffi::c_int == '&' as i32 {
                hotkeyprefix_count += 1;
            }
            i += 1;
        }
    }

    if hotkeyprefix_count != 0 {
        hotkeyprefix_offsets = calloc(
            hotkeyprefix_count as size_t,
            ::core::mem::size_of::<INT>() as size_t,
        ) as *mut INT;
        if hotkeyprefix_offsets.is_null() {
            free(stringdup as *mut ::core::ffi::c_void);
            return OutOfMemory;
        }
    }

    hotkeyprefix_count = 0;

    i = 0;
    j = 0;
    while i < length {
        'body: {
            /* FIXME: tabs should be handled using tabstops from stringformat */
            if *string.offset(i as isize) as ::core::ffi::c_int == '\t' as i32 {
                break 'body;
            }

            if seen_prefix != 0
                && hkprefix as ::core::ffi::c_uint == HotkeyPrefixShow as ::core::ffi::c_int as ::core::ffi::c_uint
                && *string.offset(i as isize) as ::core::ffi::c_int != '&' as i32
            {
                let fresh = hotkeyprefix_count;
                hotkeyprefix_count += 1;
                *hotkeyprefix_offsets.offset(fresh as isize) = j as INT;
            } else if seen_prefix == 0
                && hkprefix as ::core::ffi::c_uint != HotkeyPrefixNone as ::core::ffi::c_int as ::core::ffi::c_uint
                && *string.offset(i as isize) as ::core::ffi::c_int == '&' as i32
            {
                seen_prefix = TRUE;
                break 'body;
            }

            seen_prefix = FALSE;

            *stringdup.offset(j as isize) = *string.offset(i as isize);
            j += 1;
        }
        i += 1;
    }

    length = j as INT;

    halign = (*format).align;

    generate_font_link_info(&raw mut info, length as DWORD, font);

    while sum < length {
        font_link_get_text_extent_point(
            &raw mut info,
            sum as INT,
            length as ::core::ffi::c_int - sum,
            nwidth,
            &raw mut fit,
            &raw mut size,
        );
        fitcpy = fit;

        if fit == 0 {
            break;
        }

        lret = 0;
        while lret < fit {
            if *stringdup.offset(sum as isize).offset(lret as isize) as ::core::ffi::c_int == '\n' as i32 {
                unixstyle_newline = TRUE;
                break;
            }

            if *stringdup.offset(sum as isize).offset(lret as isize) as ::core::ffi::c_int == '\r' as i32
                && (lret + 1) < fit
                && *stringdup
                    .offset(sum as isize)
                    .offset(lret as isize)
                    .offset(1 as isize) as ::core::ffi::c_int
                    == '\n' as i32
            {
                unixstyle_newline = FALSE;
                break;
            }
            lret += 1;
        }

        /* Line break code (may look strange, but it imitates windows). */
        if lret < fit {
            fit = lret;
            lineend = fit; /* this is not an off-by-one error */
        } else if fit < length - sum {
            if *stringdup.offset(sum as isize).offset(fit as isize) as ::core::ffi::c_int == ' ' as i32 {
                while *stringdup.offset(sum as isize).offset(fit as isize) as ::core::ffi::c_int == ' ' as i32 {
                    fit += 1;
                }
            } else if ((*format).attr as ::core::ffi::c_int & StringFormatFlagsNoWrap as ::core::ffi::c_int) == 0 {
                while *stringdup
                    .offset(sum as isize)
                    .offset(fit as isize)
                    .offset(-(1 as isize))
                    as ::core::ffi::c_int
                    != ' ' as i32
                {
                    fit -= 1;

                    if *stringdup.offset(sum as isize).offset(fit as isize) as ::core::ffi::c_int == '\t' as i32 {
                        break;
                    }

                    if fit == 0 {
                        fit = fitcpy;
                        break;
                    }
                }
            }
            lineend = fit;
            while *stringdup
                .offset(sum as isize)
                .offset(lineend as isize)
                .offset(-(1 as isize)) as ::core::ffi::c_int
                == ' ' as i32
                || *stringdup
                    .offset(sum as isize)
                    .offset(lineend as isize)
                    .offset(-(1 as isize)) as ::core::ffi::c_int
                    == '\t' as i32
            {
                lineend -= 1;
            }
        } else {
            lineend = fit;
        }

        font_link_get_text_extent_point(
            &raw mut info,
            sum as INT,
            lineend,
            nwidth,
            &raw mut j,
            &raw mut size,
        );

        bounds.Width = size.cx as REAL;

        if height + size.cy > nheight {
            if (*format).attr as ::core::ffi::c_int & StringFormatFlagsLineLimit as ::core::ffi::c_int != 0 {
                break;
            }
            bounds.Height = (nheight - height) as REAL;
        } else {
            bounds.Height = size.cy as REAL;
        }

        bounds.Y = (*rect).Y + height as REAL;

        match halign as ::core::ffi::c_uint {
            1 => {
                bounds.X = (*rect).X
                    + ((*rect).Width / (2 as REAL))
                    - (bounds.Width / (2 as REAL));
            }
            2 => {
                bounds.X = (*rect).X + (*rect).Width - bounds.Width;
            }
            _ => {
                bounds.X = (*rect).X;
            }
        }

        hotkeyprefix_end_pos = hotkeyprefix_pos;
        while hotkeyprefix_end_pos < hotkeyprefix_count {
            if *hotkeyprefix_offsets.offset(hotkeyprefix_end_pos as isize) >= sum + lineend {
                break;
            }
            hotkeyprefix_end_pos += 1;
        }

        info.index = sum as INT;
        info.length = lineend as INT;
        info.lineno = lineno as INT;
        info.underlined_indexes = hotkeyprefix_offsets.offset(hotkeyprefix_pos as isize) as *mut INT;
        info.underlined_index_count = hotkeyprefix_end_pos - hotkeyprefix_pos;

        stat = (callback.unwrap_unchecked())(&raw mut info);

        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            break;
        }

        if unixstyle_newline != 0 {
            height += size.cy as ::core::ffi::c_int;
            lineno += 1;
            sum += fit
                + (if lret < fitcpy {
                    1
                } else {
                    0
                });
        } else {
            height += size.cy as ::core::ffi::c_int;
            lineno += 1;
            sum += fit
                + (if lret < fitcpy {
                    2
                } else {
                    0
                });
        }

        hotkeyprefix_pos = hotkeyprefix_end_pos;

        if height > nheight {
            break;
        }

        /* Stop if this was a linewrap (but not if it was a linebreak). */
        if lret == fitcpy
            && ((*format).attr as ::core::ffi::c_int & StringFormatFlagsNoWrap as ::core::ffi::c_int) != 0
        {
            break;
        }
    }

    release_font_link_info(&raw mut info.font_link_info);
    free(stringdup as *mut ::core::ffi::c_void);
    free(hotkeyprefix_offsets as *mut ::core::ffi::c_void);

    return stat;
}
#[no_mangle]
pub unsafe extern "C" fn transform_properties(
    graphics: *mut GpGraphics,
    matrix: *const GpMatrix,
    graphics_transform: BOOL,
    rel_width: *mut REAL,
    rel_height: *mut REAL,
    angle: *mut REAL,
) {
    let mut pt: [GpPointF; 3] = [
        GpPointF { X: 0.0f32, Y: 0.0f32 },
        GpPointF { X: 1.0f32, Y: 0.0f32 },
        GpPointF { X: 0.0f32, Y: 1.0f32 },
    ];
    let mut xform: GpMatrix = GpMatrix { matrix: [0.; 6] };

    if !matrix.is_null() {
        xform = *matrix;
        GdipTransformMatrixPoints(
            core::ptr::addr_of_mut!(xform),
            core::ptr::addr_of_mut!(pt) as *mut GpPointF,
            3 as INT,
        );
    }

    if graphics_transform != 0 {
        gdip_transform_points(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            core::ptr::addr_of_mut!(pt) as *mut GpPointF,
            3 as INT,
        );
    }

    if !rel_width.is_null() {
        *rel_width = hypotf(
            pt[1 as usize].Y - pt[0 as usize].Y,
            pt[1 as usize].X - pt[0 as usize].X,
        ) as REAL;
    }
    if !rel_height.is_null() {
        *rel_height = hypotf(
            pt[2 as usize].Y - pt[0 as usize].Y,
            pt[2 as usize].X - pt[0 as usize].X,
        ) as REAL;
    }
    if !angle.is_null() {
        *angle = -gdiplus_atan2(
            pt[1 as usize].Y - pt[0 as usize].Y,
            pt[1 as usize].X - pt[0 as usize].X,
        );
    }
}

unsafe extern "C" fn measure_ranges_callback(info: *mut gdip_format_string_info) -> GpStatus {
    let mut i: INT = 0;
    let mut stat: GpStatus = Ok_0;
    let args: *mut measure_ranges_args = (*info).user_data as *mut measure_ranges_args;
    let ranges: *mut CharacterRange = (*(*info).format).character_ranges;

    while i < (*(*info).format).range_count {
        let range_start: INT = max!((*info).index, (*ranges.offset(i as isize)).First);
        let range_end: INT = min!(
            (*info).index + (*info).length,
            (*ranges.offset(i as isize)).First + (*ranges.offset(i as isize)).Length,
        );
        if range_start < range_end {
            let mut range_rect: GpRectF = core::mem::zeroed();
            let mut range_size: SIZE = core::mem::zeroed();

            range_rect.Y = (*(*info).bounds).Y / (*args).rel_height;
            range_rect.Height = (*(*info).bounds).Height / (*args).rel_height;

            font_link_get_text_extent_point(
                info,
                (*info).index,
                range_start - (*info).index,
                INT_MAX as INT,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(range_size),
            );
            range_rect.X = ((*(*info).bounds).X + range_size.cx as REAL) / (*args).rel_width;

            font_link_get_text_extent_point(
                info,
                (*info).index,
                range_end - (*info).index,
                INT_MAX as INT,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(range_size),
            );
            range_rect.Width =
                ((*(*info).bounds).X + range_size.cx as REAL) / (*args).rel_width - range_rect.X;

            stat = GdipCombineRegionRect(
                *(*args).regions.offset(i as isize),
                core::ptr::addr_of_mut!(range_rect),
                CombineModeUnion,
            );
            if stat != Ok_0 {
                break;
            }
        }
        i += 1;
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipMeasureCharacterRanges(
    mut graphics: *mut GpGraphics,
    mut string: *const WCHAR,
    mut length: INT,
    mut font: *const GpFont,
    mut layoutRect: *const RectF,
    mut stringFormat: *const GpStringFormat,
    mut regionCount: INT,
    mut regions: *mut *mut GpRegion,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut i: ::core::ffi::c_int = 0;
    let mut gdifont: HFONT = ::core::ptr::null_mut();
    let mut oldfont: HFONT = ::core::ptr::null_mut();
    let mut args: measure_ranges_args = measure_ranges_args {
        regions: ::core::ptr::null_mut(),
        rel_width: 0.0,
        rel_height: 0.0,
    };
    let mut hdc: HDC = ::core::ptr::null_mut();
    let mut temp_hdc: HDC = ::core::ptr::null_mut();
    let mut scaled_rect: RectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut margin_x: REAL = 0.0;

    TRACE!(
        "(%p %s %d %p %s %p %d %p)\n",
        graphics,
        debugstr_wn(string, length),
        length,
        font,
        debugstr_rectf(layoutRect),
        stringFormat,
        regionCount,
        regions
    );

    if !(!graphics.is_null()
        && !string.is_null()
        && !font.is_null()
        && !layoutRect.is_null()
        && !stringFormat.is_null()
        && !regions.is_null())
    {
        return InvalidParameter;
    }

    if regionCount < (*stringFormat).range_count {
        return InvalidParameter;
    }

    if has_gdi_dc(graphics) == 0 {
        temp_hdc = CreateCompatibleDC(core::ptr::null_mut());
        hdc = temp_hdc;
        if temp_hdc.is_null() {
            return OutOfMemory;
        }
    } else {
        stat = gdi_dc_acquire(graphics, &raw mut hdc);
        if stat != Ok_0 {
            return stat;
        }
    }

    if (*stringFormat).attr != 0 {
        TRACE!(
            "may be ignoring some format flags: attr %x\n",
            (*stringFormat).attr
        );
    }

    margin_x = (if (*stringFormat).generic_typographic != 0 {
        0.0f64
    } else {
        (*font).emSize as f64 / 6.0f64
    }) as REAL;
    margin_x *= units_scale(
        (*font).unit as GpUnit,
        (*graphics).unit,
        (*graphics).xres,
        (*graphics).printer_display,
    );
    transform_properties(
        graphics,
        ::core::ptr::null::<GpMatrix>(),
        TRUE,
        &raw mut args.rel_width,
        &raw mut args.rel_height,
        ::core::ptr::null_mut::<REAL>(),
    );
    scaled_rect.X = ((*layoutRect).X + margin_x) * args.rel_width;
    scaled_rect.Y = (*layoutRect).Y * args.rel_height;
    scaled_rect.Width = (*layoutRect).Width * args.rel_width;
    scaled_rect.Height = (*layoutRect).Height * args.rel_height;

    if scaled_rect.Width >= (1 << 23) as REAL {
        scaled_rect.Width = (1 << 23) as REAL;
    }
    if scaled_rect.Height >= (1 << 23) as REAL {
        scaled_rect.Height = (1 << 23) as REAL;
    }

    get_font_hfont(
        graphics,
        font,
        stringFormat,
        &raw mut gdifont,
        ::core::ptr::null_mut::<LOGFONTW>(),
        ::core::ptr::null::<GpMatrix>(),
    );
    oldfont = SelectObject(hdc, gdifont as HGDIOBJ) as HFONT;

    i = 0;
    while i < (*stringFormat).range_count {
        stat = GdipSetEmpty(*regions.offset(i as isize));
        if stat != Ok_0 {
            SelectObject(hdc, oldfont as HGDIOBJ);
            DeleteObject(gdifont as HGDIOBJ);
            if !temp_hdc.is_null() {
                DeleteDC(temp_hdc);
            }
            return stat;
        }
        i += 1;
    }

    args.regions = regions;

    gdi_transform_acquire(graphics);

    stat = gdip_format_string(
        graphics,
        hdc,
        string,
        length,
        font,
        &raw mut scaled_rect,
        stringFormat,
        ((((*stringFormat).attr & StringFormatFlagsNoClip as INT) != 0) as ::core::ffi::c_int),
        Some(
            measure_ranges_callback
                as unsafe extern "C" fn(*mut gdip_format_string_info) -> GpStatus,
        ),
        &raw mut args as *mut ::core::ffi::c_void,
    );

    gdi_transform_release(graphics);

    SelectObject(hdc, oldfont as HGDIOBJ);
    DeleteObject(gdifont as HGDIOBJ);

    if !temp_hdc.is_null() {
        DeleteDC(temp_hdc);
    } else {
        gdi_dc_release(graphics, hdc);
    }

    return stat;
}

unsafe extern "C" fn measure_string_callback(info: *mut gdip_format_string_info) -> GpStatus {
    let args: *mut measure_string_args = (*info).user_data as *mut measure_string_args;
    let bounds: *mut RectF = (*args).bounds;
    let mut new_width: REAL = 0.0;
    let mut new_height: REAL = 0.0;

    new_width = (*(*info).bounds).Width / (*args).rel_width;
    new_height = ((*(*info).bounds).Height + (*(*info).bounds).Y) / (*args).rel_height - (*bounds).Y;

    if new_width > (*bounds).Width {
        (*bounds).Width = new_width;
    }

    if new_height > (*bounds).Height {
        (*bounds).Height = new_height;
    }

    if !(*args).codepointsfitted.is_null() {
        *(*args).codepointsfitted = (*info).index + (*info).length;
    }

    if !(*args).linesfilled.is_null() {
        *(*args).linesfilled += 1;
    }

    match if !(*info).format.is_null() {
        (*(*info).format).align as i32
    } else {
        0 // StringAlignmentNear
    } {
        1 => {
            // StringAlignmentCenter
            (*bounds).X = (*bounds).X + (*(*info).rect).Width / 2 as REAL
                - (*bounds).Width / 2 as REAL;
        }
        2 => {
            // StringAlignmentFar
            (*bounds).X = (*bounds).X + (*(*info).rect).Width - (*bounds).Width;
        }
        _ => {}
    }

    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipMeasureString(
    graphics: *mut GpGraphics,
    string: *const WCHAR,
    length: INT,
    font: *const GpFont,
    rect: *const RectF,
    format: *const GpStringFormat,
    bounds: *mut RectF,
    codepointsfitted: *mut INT,
    linesfilled: *mut INT,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut oldfont: HFONT = core::ptr::null_mut();
    let mut gdifont: HFONT = core::ptr::null_mut();
    let mut args: measure_string_args = measure_string_args {
        bounds: core::ptr::null_mut(),
        codepointsfitted: core::ptr::null_mut(),
        linesfilled: core::ptr::null_mut(),
        rel_width: 0.0,
        rel_height: 0.0,
    };
    let mut temp_hdc: HDC = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut scaled_rect: RectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut margin_x: REAL = 0.0;
    let mut lines: INT = 0;
    let mut glyphs: INT = 0;

    TRACE!(
        "(%p, %s, %i, %p, %s, %p, %p, %p, %p)\n",
        graphics,
        debugstr_wn(string, length),
        length,
        font,
        debugstr_rectf(rect),
        format,
        bounds,
        codepointsfitted,
        linesfilled
    );

    if graphics.is_null() || string.is_null() || font.is_null() || rect.is_null() || bounds.is_null()
    {
        return InvalidParameter;
    }

    if has_gdi_dc(graphics) == 0 {
        temp_hdc = CreateCompatibleDC(core::ptr::null_mut());
        hdc = temp_hdc;
        if temp_hdc.is_null() {
            return OutOfMemory;
        }
    } else {
        status = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
        if status != Ok_0 {
            return status;
        }
    }

    if !linesfilled.is_null() {
        *linesfilled = 0;
    }
    if !codepointsfitted.is_null() {
        *codepointsfitted = 0;
    }

    if !format.is_null() {
        TRACE!(
            "may be ignoring some format flags: attr %x\n",
            (*format).attr
        );
    }

    transform_properties(
        graphics,
        core::ptr::null::<GpMatrix>(),
        TRUE,
        core::ptr::addr_of_mut!(args.rel_width),
        core::ptr::addr_of_mut!(args.rel_height),
        core::ptr::null_mut::<REAL>(),
    );

    margin_x = (if !format.is_null() && (*format).generic_typographic != 0 {
        0.0f64
    } else {
        (*font).emSize as f64 / 6.0f64
    }) as REAL;
    margin_x *= units_scale(
        (*font).unit as GpUnit,
        (*graphics).unit,
        (*graphics).xres,
        (*graphics).printer_display,
    );

    scaled_rect.X = ((*rect).X + margin_x) * args.rel_width;
    scaled_rect.Y = (*rect).Y * args.rel_height;
    scaled_rect.Width = (*rect).Width * args.rel_width;
    scaled_rect.Height = (*rect).Height * args.rel_height;

    'end: {
        if scaled_rect.Width as f64 >= 0.5f64 {
            scaled_rect.Width = (scaled_rect.Width as f64
                - margin_x as f64 * 2.0f64 * args.rel_width as f64) as REAL;
            if (scaled_rect.Width as f64) < 0.5f64 {
                /* doesn't fit */
                break 'end;
            }
        }

        if scaled_rect.Width >= (1 << 23) as REAL {
            scaled_rect.Width = (1 << 23) as REAL;
        }
        if scaled_rect.Height >= (1 << 23) as REAL {
            scaled_rect.Height = (1 << 23) as REAL;
        }

        get_font_hfont(
            graphics,
            font,
            format,
            core::ptr::addr_of_mut!(gdifont),
            core::ptr::null_mut::<LOGFONTW>(),
            core::ptr::null::<GpMatrix>(),
        );
        oldfont = SelectObject(hdc, gdifont as HGDIOBJ) as HFONT;

        set_rect(bounds as *mut GpRectF, (*rect).X, (*rect).Y, 0.0f32, 0.0f32);

        args.bounds = bounds;
        args.codepointsfitted = core::ptr::addr_of_mut!(glyphs);
        args.linesfilled = core::ptr::addr_of_mut!(lines);
        lines = 0;
        glyphs = lines;

        gdi_transform_acquire(graphics);

        gdip_format_string(
            graphics,
            hdc,
            string,
            length,
            font,
            core::ptr::addr_of_mut!(scaled_rect),
            format,
            TRUE,
            Some(
                measure_string_callback
                    as unsafe extern "C" fn(*mut gdip_format_string_info) -> GpStatus,
            ),
            core::ptr::addr_of_mut!(args) as *mut core::ffi::c_void,
        );

        gdi_transform_release(graphics);

        if !linesfilled.is_null() {
            *linesfilled = lines;
        }
        if !codepointsfitted.is_null() {
            *codepointsfitted = glyphs;
        }

        if lines != 0 {
            (*bounds).Width = ((*bounds).Width as f64 + margin_x as f64 * 2.0f64) as REAL;
        }

        SelectObject(hdc, oldfont as HGDIOBJ);
        DeleteObject(gdifont as HGDIOBJ);
    }

    if !temp_hdc.is_null() {
        DeleteDC(temp_hdc);
    } else {
        gdi_dc_release(graphics, hdc);
    }

    return Ok_0;
}

unsafe extern "C" fn draw_string_callback(info: *mut gdip_format_string_info) -> GpStatus {
    let args: *mut draw_string_args = (*info).user_data as *mut draw_string_args;
    let mut i: INT = (*info).index;
    let mut position: PointF = PointF { X: 0.0, Y: 0.0 };
    let mut size: SIZE = core::mem::zeroed();
    let mut to_draw_length: DWORD = 0;
    let mut section: *mut gdip_font_link_section = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0;

    position.X = (*args).x + (*(*info).bounds).X / (*args).rel_width;
    position.Y = (*args).y + (*(*info).bounds).Y / (*args).rel_height + (*args).ascent;

    section = ((*info).font_link_info.sections.next as *mut u8)
        .sub(core::mem::offset_of!(gdip_font_link_section, entry))
        as *mut gdip_font_link_section;
    while core::ptr::addr_of_mut!((*section).entry)
        != core::ptr::addr_of_mut!((*info).font_link_info.sections)
    {
        if !(i as DWORD >= (*section).end) {
            to_draw_length = min!(
                ((*info).length - (i - (*info).index)) as DWORD,
                (*section).end.wrapping_sub(i as DWORD),
            );
            WINE_TRACE!("index %d, todraw %ld, used %s\n", i, to_draw_length, if (*section).font == (*info).font_link_info.base_font as *mut GpFont { b"base font\0" as *const u8 as *const core::ffi::c_char } else { b"map\0" as *const u8 as *const core::ffi::c_char });
            font_link_get_text_extent_point(
                info,
                i as INT,
                to_draw_length as INT,
                0,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size),
            );
            stat = draw_driver_string(
                (*info).graphics,
                (*info).string.offset(i as isize) as *const UINT16,
                to_draw_length as INT,
                (*section).font,
                (*info).format,
                (*args).brush,
                core::ptr::addr_of_mut!(position),
                DriverStringOptionsCmapLookup as INT | DriverStringOptionsRealizedAdvance as INT,
                core::ptr::null(),
            );
            position.X += size.cx as REAL / (*args).rel_width;
            i = (i as DWORD).wrapping_add(to_draw_length) as INT;
            if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_uint
                || (i - (*info).index) >= (*info).length
            {
                break;
            }
        }
        section = ((*section).entry.next as *mut u8)
            .sub(core::mem::offset_of!(gdip_font_link_section, entry))
            as *mut gdip_font_link_section;
    }

    if stat as core::ffi::c_uint == Ok_0 as core::ffi::c_uint
        && (*info).underlined_index_count != 0
    {
        let mut otm: OUTLINETEXTMETRICW = core::mem::zeroed();
        let mut underline_y: REAL = 0.0;
        let mut underline_height: REAL = 0.0;
        let mut i: INT = 0;

        GetOutlineTextMetricsW(
            (*info).hdc,
            core::mem::size_of::<OUTLINETEXTMETRICW>() as UINT,
            core::ptr::addr_of_mut!(otm),
        );

        underline_height = otm.otmsUnderscoreSize as REAL / (*args).rel_height;
        underline_y = position.Y
            - otm.otmsUnderscorePosition as REAL / (*args).rel_height
            - underline_height / 2 as REAL;

        i = 0;
        while i < (*info).underlined_index_count {
            let mut start_x: REAL = 0.0;
            let mut end_x: REAL = 0.0;
            let mut text_size: SIZE = core::mem::zeroed();
            let ofs: INT = *(*info).underlined_indexes.offset(i as isize) - (*info).index;

            font_link_get_text_extent_point(
                info,
                (*info).index,
                ofs as INT,
                INT_MAX as INT,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(text_size),
            );
            start_x = text_size.cx as REAL / (*args).rel_width;

            font_link_get_text_extent_point(
                info,
                (*info).index,
                ofs + 1,
                INT_MAX as INT,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(text_size),
            );
            end_x = text_size.cx as REAL / (*args).rel_width;

            GdipFillRectangle(
                (*info).graphics,
                (*args).brush as *mut GpBrush,
                position.X + start_x,
                underline_y,
                end_x - start_x,
                underline_height,
            );
            i += 1;
        }
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawString(
    graphics: *mut GpGraphics,
    string: *const WCHAR,
    length: INT,
    font: *const GpFont,
    rect: *const RectF,
    format: *const GpStringFormat,
    brush: *const GpBrush,
) -> GpStatus {
    let mut status: GpStatus;
    let mut rgn: HRGN = core::ptr::null_mut();
    let mut gdifont: HFONT = core::ptr::null_mut();
    let mut rectcpy: [GpPointF; 4] = core::mem::zeroed();
    let mut corners: [POINT; 4] = core::mem::zeroed();
    let mut rel_width: REAL = 0.0;
    let mut rel_height: REAL = 0.0;
    let mut margin_x: REAL;
    let mut save_state: INT;
    let mut format_flags: INT = 0;
    let mut offsety: REAL = 0.0;
    let mut args: draw_string_args = draw_string_args {
        brush: core::ptr::null(),
        x: 0.0,
        y: 0.0,
        rel_width: 0.0,
        rel_height: 0.0,
        ascent: 0.0,
    };
    let mut scaled_rect: RectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut hdc: HDC = core::ptr::null_mut();
    let mut temp_hdc: HDC = core::ptr::null_mut();
    let mut textmetric: TEXTMETRICW = core::mem::zeroed();

    WINE_TRACE!("(%p, %s, %i, %p, %s, %p, %p)\n", graphics, debugstr_wn(string, length as ::core::ffi::c_int), length, font, debugstr_rectf(rect), format, brush);

    if graphics.is_null() || string.is_null() || font.is_null() || brush.is_null() || rect.is_null()
    {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if has_gdi_dc(graphics) != 0 {
        status = gdi_dc_acquire(graphics, &raw mut hdc);
        if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return status;
        }
    } else {
        temp_hdc = CreateCompatibleDC(core::ptr::null_mut());
        hdc = temp_hdc;
    }

    if !format.is_null() {
        WINE_TRACE!("may be ignoring some format flags: attr %x\n", (*format).attr);

        format_flags = (*format).attr;

        if (*format).line_align as ::core::ffi::c_uint
            != StringAlignmentNear as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut bounds: RectF = RectF {
                X: 0.0,
                Y: 0.0,
                Width: 0.0,
                Height: 0.0,
            };
            let mut in_rect: RectF = *rect;
            in_rect.Height = 0.0;
            GdipMeasureString(
                graphics,
                string,
                length,
                font,
                &raw mut in_rect,
                format,
                &raw mut bounds,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );

            WINE_TRACE!("bounds %s\n", debugstr_rectf(&raw mut bounds));

            if (*format).line_align as ::core::ffi::c_uint
                == StringAlignmentCenter as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                offsety = ((*rect).Height - bounds.Height) / 2 as REAL;
            } else if (*format).line_align as ::core::ffi::c_uint
                == StringAlignmentFar as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                offsety = (*rect).Height - bounds.Height;
            }
        }

        WINE_TRACE!("line align %d, offsety %f\n", (*format).line_align as ::core::ffi::c_uint, offsety as ::core::ffi::c_double);
    }

    save_state = SaveDC(hdc);

    transform_properties(
        graphics,
        core::ptr::null::<GpMatrix>(),
        TRUE,
        &raw mut rel_width,
        &raw mut rel_height,
        core::ptr::null_mut::<REAL>(),
    );

    rectcpy[3 as usize].X = (*rect).X;
    rectcpy[0 as usize].X = rectcpy[3 as usize].X;
    rectcpy[1 as usize].Y = (*rect).Y;
    rectcpy[0 as usize].Y = rectcpy[1 as usize].Y;
    rectcpy[2 as usize].X = (*rect).X + (*rect).Width;
    rectcpy[1 as usize].X = rectcpy[2 as usize].X;
    rectcpy[3 as usize].Y = (*rect).Y + (*rect).Height;
    rectcpy[2 as usize].Y = rectcpy[3 as usize].Y;

    gdip_transform_points(
        graphics,
        4 as GpCoordinateSpace,
        CoordinateSpaceWorld,
        &raw mut rectcpy as *mut GpPointF,
        4,
    );
    round_points(
        &raw mut corners as *mut POINT,
        &raw mut rectcpy as *mut GpPointF,
        4,
    );

    margin_x = (if !format.is_null() && (*format).generic_typographic != 0 {
        0.0f64
    } else {
        (*font).emSize as ::core::ffi::c_double / 6.0f64
    }) as REAL;
    margin_x *= units_scale(
        (*font).unit as GpUnit,
        (*graphics).unit,
        (*graphics).xres,
        (*graphics).printer_display,
    );

    scaled_rect.X = margin_x * rel_width;
    scaled_rect.Y = 0.0;
    scaled_rect.Width = rel_width * (*rect).Width;
    scaled_rect.Height = rel_height * (*rect).Height;

    'end: {
        if scaled_rect.Width >= 0.5 {
            scaled_rect.Width -= margin_x * 2.0 * rel_width;
            if scaled_rect.Width < 0.5 {
                /* doesn't fit */
                break 'end;
            }
        }

        if scaled_rect.Width >= ((1 as i32) << 23) as REAL
        {
            scaled_rect.Width = ((1 as i32) << 23) as REAL;
        }
        if scaled_rect.Height >= ((1 as i32) << 23) as REAL
        {
            scaled_rect.Height =
                ((1 as i32) << 23) as REAL;
        }

        if (format_flags & StringFormatFlagsNoClip as INT) == 0
            && scaled_rect.Width
                != ((1 as i32) << 23) as REAL
            && scaled_rect.Height
                != ((1 as i32) << 23) as REAL
            && (*rect).Width > 0.0
            && (*rect).Height > 0.0
        {
            /* FIXME: If only the width or only the height is 0, we should probably still clip */
            rgn = CreatePolygonRgn(
                &raw mut corners as *mut POINT,
                4,
                ALTERNATE,
            );
            SelectClipRgn(hdc, rgn);
        }

        get_font_hfont(
            graphics,
            font,
            format,
            &raw mut gdifont,
            core::ptr::null_mut::<LOGFONTW>(),
            core::ptr::null::<GpMatrix>(),
        );
        SelectObject(hdc, gdifont as HGDIOBJ);

        args.brush = brush;

        args.x = (*rect).X;
        args.y = (*rect).Y + offsety;

        args.rel_width = rel_width;
        args.rel_height = rel_height;

        gdi_transform_acquire(graphics);

        GetTextMetricsW(hdc, &raw mut textmetric);
        args.ascent = textmetric.tmAscent as REAL / rel_height;

        gdip_format_string(
            graphics,
            hdc,
            string,
            length,
            font,
            &raw mut scaled_rect,
            format,
            TRUE,
            Some(
                draw_string_callback
                    as unsafe extern "C" fn(*mut gdip_format_string_info) -> GpStatus,
            ),
            &raw mut args as *mut ::core::ffi::c_void,
        );

        gdi_transform_release(graphics);

        DeleteObject(rgn as HGDIOBJ);
        DeleteObject(gdifont as HGDIOBJ);
    }

    RestoreDC(hdc, save_state as ::core::ffi::c_int);

    if !temp_hdc.is_null() {
        DeleteDC(temp_hdc);
    } else {
        gdi_dc_release(graphics, hdc);
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetClip(graphics: *mut GpGraphics) -> GpStatus {
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_ResetClip((*graphics).image as *mut GpMetafile);
        if stat != Ok_0 {
            return stat;
        }
    }

    return GdipSetInfinite((*graphics).clip);
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetWorldTransform(graphics: *mut GpGraphics) -> GpStatus {
    let mut stat: GpStatus = Ok_0;

    TRACE!("(%p)\n", graphics);

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_ResetWorldTransform((*graphics).image as *mut GpMetafile);

        if stat != Ok_0 {
            return stat;
        }
    }

    return GdipSetMatrixElements(
        core::ptr::addr_of_mut!((*graphics).worldtrans),
        1.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipRotateWorldTransform(
    graphics: *mut GpGraphics,
    angle: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_RotateWorldTransform((*graphics).image as *mut GpMetafile, angle, order);

        if stat != Ok_0 {
            return stat;
        }
    }

    return GdipRotateMatrix(core::ptr::addr_of_mut!((*graphics).worldtrans), angle, order);
}

unsafe extern "C" fn begin_container(
    graphics: *mut GpGraphics,
    type_: GraphicsContainerType,
    state: *mut GraphicsContainer,
) -> GpStatus {
    let mut container: *mut GraphicsContainerItem = core::ptr::null_mut::<GraphicsContainerItem>();
    let mut sts: GpStatus = Ok_0;
    if graphics.is_null() || state.is_null() {
        return InvalidParameter;
    }
    sts = init_container(core::ptr::addr_of_mut!(container), graphics, type_);
    if sts as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return sts;
    }
    list_add_head(
        core::ptr::addr_of_mut!((*graphics).containers),
        core::ptr::addr_of_mut!((*container).entry),
    );
    (*graphics).contid = (*container).contid;
    *state = (*graphics).contid;
    if is_metafile_graphics(graphics) != 0 {
        if (type_ as ::core::ffi::c_uint) == BEGIN_CONTAINER as UINT {
            METAFILE_BeginContainerNoParams(
                (*graphics).image as *mut GpMetafile,
                (*container).contid as DWORD,
            );
        } else {
            METAFILE_SaveGraphics(
                (*graphics).image as *mut GpMetafile,
                (*container).contid as DWORD,
            );
        }
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSaveGraphics(
    mut graphics: *mut GpGraphics,
    mut state: *mut GraphicsState,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, state);
    return begin_container(
        graphics,
        SAVE_GRAPHICS,
        state as *mut GraphicsContainer,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipBeginContainer2(
    graphics: *mut GpGraphics,
    state: *mut GraphicsContainer,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, state);
    return begin_container(graphics, BEGIN_CONTAINER, state);
}

#[no_mangle]
pub unsafe extern "system" fn GdipBeginContainer(
    mut graphics: *mut GpGraphics,
    mut dstrect: *const GpRectF,
    mut srcrect: *const GpRectF,
    mut unit: GpUnit,
    mut state: *mut GraphicsContainer,
) -> GpStatus {
    let mut container: *mut GraphicsContainerItem = core::ptr::null_mut::<GraphicsContainerItem>();
    let mut transform: GpMatrix = GpMatrix { matrix: [0.; 6] };
    let mut stat: GpStatus = Ok_0;
    let mut scaled_srcrect: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut scale_x: REAL = 0.;
    let mut scale_y: REAL = 0.;
    if graphics.is_null()
        || dstrect.is_null()
        || srcrect.is_null()
        || (unit as ::core::ffi::c_uint) < UnitPixel as ::core::ffi::c_int as ::core::ffi::c_uint
        || unit as ::core::ffi::c_uint > UnitMillimeter as ::core::ffi::c_int as ::core::ffi::c_uint
        || state.is_null()
    {
        return InvalidParameter;
    }
    stat = init_container(&raw mut container, graphics, BEGIN_CONTAINER);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    list_add_head(&raw mut (*graphics).containers, &raw mut (*container).entry);
    (*graphics).contid = (*container).contid;
    *state = (*graphics).contid;
    scale_x = units_to_pixels(
        1.0f32,
        unit,
        (*graphics).xres,
        (*graphics).printer_display,
    );
    scale_y = units_to_pixels(
        1.0f32,
        unit,
        (*graphics).yres,
        (*graphics).printer_display,
    );
    scaled_srcrect.X = scale_x * (*srcrect).X;
    scaled_srcrect.Y = scale_y * (*srcrect).Y;
    scaled_srcrect.Width = scale_x * (*srcrect).Width;
    scaled_srcrect.Height = scale_y * (*srcrect).Height;
    transform.matrix[0 as usize] = (*dstrect).Width / scaled_srcrect.Width;
    transform.matrix[1 as usize] = 0.0f32;
    transform.matrix[2 as usize] = 0.0f32;
    transform.matrix[3 as usize] = (*dstrect).Height / scaled_srcrect.Height;
    transform.matrix[4 as usize] = (*dstrect).X - scaled_srcrect.X;
    transform.matrix[5 as usize] = (*dstrect).Y - scaled_srcrect.Y;
    GdipMultiplyMatrix(
        &raw mut (*graphics).worldtrans,
        &raw mut transform,
        MatrixOrderPrepend,
    );
    if is_metafile_graphics(graphics) != 0 {
        METAFILE_BeginContainer(
            (*graphics).image as *mut GpMetafile,
            dstrect,
            srcrect,
            unit,
            (*container).contid as DWORD,
        );
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBeginContainerI(
    graphics: *mut GpGraphics,
    dstrect: *const GpRect,
    srcrect: *const GpRect,
    unit: GpUnit,
    state: *mut GraphicsContainer,
) -> GpStatus {
    let mut dstrectf: GpRectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut srcrectf: GpRectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };

    if dstrect.is_null() || srcrect.is_null() {
        return InvalidParameter;
    }

    dstrectf.X = (*dstrect).X as REAL;
    dstrectf.Y = (*dstrect).Y as REAL;
    dstrectf.Width = (*dstrect).Width as REAL;
    dstrectf.Height = (*dstrect).Height as REAL;

    srcrectf.X = (*srcrect).X as REAL;
    srcrectf.Y = (*srcrect).Y as REAL;
    srcrectf.Width = (*srcrect).Width as REAL;
    srcrectf.Height = (*srcrect).Height as REAL;

    GdipBeginContainer(graphics, &raw mut dstrectf, &raw mut srcrectf, unit, state)
}

#[no_mangle]
pub unsafe extern "system" fn GdipComment(
    graphics: *mut GpGraphics,
    sizeData: UINT,
    data: *const BYTE,
) -> GpStatus {
    FIXME!(
        "(%p, %d, %p): stub\n",
        graphics,
        sizeData,
        data
    );
    return NotImplemented;
}

unsafe extern "C" fn end_container(
    mut graphics: *mut GpGraphics,
    mut type_0: GraphicsContainerType,
    mut state: GraphicsContainer,
) -> GpStatus {
    let mut sts: GpStatus = Ok_0;
    let mut container: *mut GraphicsContainerItem =
        ::core::ptr::null_mut::<GraphicsContainerItem>();
    let mut container2: *mut GraphicsContainerItem =
        ::core::ptr::null_mut::<GraphicsContainerItem>();
    if graphics.is_null() {
        return InvalidParameter;
    }
    container = ((*graphics).containers.next as *mut u8)
        .sub(core::mem::offset_of!(GraphicsContainerItem, entry))
        as *mut GraphicsContainerItem;
    while core::ptr::addr_of_mut!((*container).entry)
        != core::ptr::addr_of_mut!((*graphics).containers)
    {
        if (*container).contid == state
            && (*container).type_ as ::core::ffi::c_uint == type_0 as ::core::ffi::c_uint
        {
            break;
        }
        container = ((*container).entry.next as *mut u8)
            .sub(core::mem::offset_of!(GraphicsContainerItem, entry))
            as *mut GraphicsContainerItem;
    }
    if core::ptr::addr_of_mut!((*container).entry)
        == core::ptr::addr_of_mut!((*graphics).containers)
    {
        return Ok_0;
    }
    sts = restore_container(graphics, container);
    if sts != Ok_0 {
        return sts;
    }
    container = ((*graphics).containers.next as *mut u8)
        .sub(core::mem::offset_of!(GraphicsContainerItem, entry))
        as *mut GraphicsContainerItem;
    container2 = ((*container).entry.next as *mut u8)
        .sub(core::mem::offset_of!(GraphicsContainerItem, entry))
        as *mut GraphicsContainerItem;
    while core::ptr::addr_of_mut!((*container).entry)
        != core::ptr::addr_of_mut!((*graphics).containers)
    {
        if (*container).contid == state {
            break;
        }
        list_remove(core::ptr::addr_of_mut!((*container).entry));
        delete_container(container);
        container = container2;
        container2 = ((*container).entry.next as *mut u8)
            .sub(core::mem::offset_of!(GraphicsContainerItem, entry))
            as *mut GraphicsContainerItem;
    }
    list_remove(core::ptr::addr_of_mut!((*container).entry));
    delete_container(container);
    if is_metafile_graphics(graphics) != 0 {
        if type_0 as ::core::ffi::c_uint == BEGIN_CONTAINER as ::core::ffi::c_uint {
            METAFILE_EndContainer((*graphics).image as *mut GpMetafile, state as DWORD);
        } else {
            METAFILE_RestoreGraphics((*graphics).image as *mut GpMetafile, state as DWORD);
        }
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipEndContainer(graphics: *mut GpGraphics, state: GraphicsContainer) -> GpStatus {
    return end_container(graphics, BEGIN_CONTAINER, state);
}

#[no_mangle]
pub unsafe extern "system" fn GdipRestoreGraphics(graphics: *mut GpGraphics, state: GraphicsState) -> GpStatus {
    TRACE!("(%p, %x)\n", graphics, state);
    return end_container(graphics, SAVE_GRAPHICS, state as GraphicsContainer);
}

#[no_mangle]
pub unsafe extern "system" fn GdipScaleWorldTransform(graphics: *mut GpGraphics, sx: REAL, sy: REAL, order: GpMatrixOrder) -> GpStatus {
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_ScaleWorldTransform((*graphics).image as *mut GpMetafile, sx, sy, order as MatrixOrder);

        if stat != Ok_0 {
            return stat;
        }
    }

    return GdipScaleMatrix(&raw mut (*graphics).worldtrans, sx, sy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetClipGraphics(
    graphics: *mut GpGraphics,
    srcgraphics: *mut GpGraphics,
    mode: CombineMode,
) -> GpStatus {
    if graphics.is_null() || srcgraphics.is_null() {
        return InvalidParameter;
    }
    return GdipCombineRegionRegion((*graphics).clip, (*srcgraphics).clip, mode);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCompositingMode(
    graphics: *mut GpGraphics,
    mode: CompositingMode,
) -> GpStatus {
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if (*graphics).compmode as u32 == mode as u32 {
        return Ok_0;
    }
    if is_metafile_graphics(graphics) != 0 {
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AddSimpleProperty(
            (*graphics).image as *mut GpMetafile,
            EmfPlusRecordTypeSetCompositingMode as i32 as SHORT,
            mode as SHORT,
        );
        if stat as u32 != Ok_0 as i32 as u32 {
            return stat;
        }
    }
    (*graphics).compmode = mode;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetCompositingQuality(
    graphics: *mut GpGraphics,
    quality: CompositingQuality,
) -> GpStatus {
    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if (*graphics).compqual == quality {
        return Ok_0;
    }

    if is_metafile_graphics(graphics) != 0 {
        let mut stat: GpStatus;

        stat = METAFILE_AddSimpleProperty(
            (*graphics).image as *mut GpMetafile,
            EmfPlusRecordTypeSetCompositingQuality as SHORT,
            quality as SHORT,
        );
        if stat != Ok_0 {
            return stat;
        }
    }

    (*graphics).compqual = quality;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetInterpolationMode(
    mut graphics: *mut GpGraphics,
    mut mode: InterpolationMode,
) -> GpStatus {
    if graphics.is_null()
        || mode as i32 == InterpolationModeInvalid as i32
        || mode as i32 > InterpolationModeHighQualityBicubic as i32
    {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if mode as i32 == InterpolationModeDefault as i32
        || mode as i32 == InterpolationModeLowQuality as i32
    {
        mode = InterpolationModeBilinear;
    }
    if mode as i32 == InterpolationModeHighQuality as i32 {
        mode = InterpolationModeHighQualityBicubic;
    }
    if mode as i32 == (*graphics).interpolation as i32 {
        return Ok_0;
    }
    if is_metafile_graphics(graphics) != 0 {
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AddSimpleProperty(
            (*graphics).image as *mut GpMetafile,
            EmfPlusRecordTypeSetInterpolationMode as i32 as SHORT,
            mode as i32 as SHORT,
        );
        if stat as u32 != Ok_0 as i32 as u32 {
            return stat;
        }
    }
    (*graphics).interpolation = mode;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPageScale(graphics: *mut GpGraphics, scale: REAL) -> GpStatus {
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if scale <= 0.0 {
        return InvalidParameter;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_SetPageTransform((*graphics).image as *mut GpMetafile, (*graphics).unit, scale);
        if stat != Ok_0 {
            return stat;
        }
    }

    (*graphics).scale = scale;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPageUnit(graphics: *mut GpGraphics, unit: GpUnit) -> GpStatus {
    let mut stat: GpStatus;

    TRACE!("(%p, %d)\n", graphics, unit as u32);

    if graphics.is_null() {
        return InvalidParameter as GpStatus;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy as GpStatus;
    }

    if unit as u32 == UnitWorld as u32 || unit as u32 > UnitMillimeter as u32 {
        return InvalidParameter as GpStatus;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_SetPageTransform(
            (*graphics).image as *mut GpMetafile,
            unit,
            (*graphics).scale,
        );
        if stat as u32 != Ok_0 as u32 {
            return stat;
        }
    }

    (*graphics).unit = unit;

    return Ok_0 as GpStatus;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPixelOffsetMode(
    graphics: *mut GpGraphics,
    mode: PixelOffsetMode,
) -> GpStatus {
    TRACE!("(%p, %d)\n", graphics, mode as i32);
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if (*graphics).pixeloffset as i32 == mode as i32 {
        return Ok_0;
    }
    if is_metafile_graphics(graphics) != 0 {
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AddSimpleProperty(
            (*graphics).image as *mut GpMetafile,
            EmfPlusRecordTypeSetPixelOffsetMode as i32 as SHORT,
            mode as SHORT,
        );
        if stat as u32 != Ok_0 as u32 {
            return stat;
        }
    }
    (*graphics).pixeloffset = mode;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetRenderingOrigin(
    graphics: *mut GpGraphics,
    x: INT,
    y: INT,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).origin_x == x && (*graphics).origin_y == y {
        return Ok_0;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_SetRenderingOrigin((*graphics).image as *mut GpMetafile, x, y);
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
    }

    (*graphics).origin_x = x;
    (*graphics).origin_y = y;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRenderingOrigin(
    mut graphics: *mut GpGraphics,
    mut x: *mut INT,
    mut y: *mut INT,
) -> GpStatus {
    TRACE!("(%p,%p,%p)\n", graphics, x, y);
    if graphics.is_null() || x.is_null() || y.is_null() {
        return InvalidParameter;
    }
    *x = (*graphics).origin_x;
    *y = (*graphics).origin_y;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetSmoothingMode(graphics: *mut GpGraphics, mode: SmoothingMode) -> GpStatus {
    if graphics.is_null() {
        return 2; // InvalidParameter
    }

    if (*graphics).busy != 0 {
        return 4; // ObjectBusy
    }

    if (*graphics).smoothing as i32 == mode as i32 {
        return 0; // Ok_0
    }

    if is_metafile_graphics(graphics) != 0 {
        let mut stat: GpStatus;
        let antialias: BOOL = (mode as i32 != 0 // SmoothingModeDefault
            && mode as i32 != 3 // SmoothingModeNone
            && mode as i32 != 1) as BOOL; // SmoothingModeHighSpeed

        stat = METAFILE_AddSimpleProperty(
            (*graphics).image as *mut GpMetafile,
            0x401e as SHORT, // EmfPlusRecordTypeSetAntiAliasMode
            (((mode as BOOL) << 1) + antialias) as SHORT,
        );
        if stat != 0 {
            return stat;
        }
    }

    (*graphics).smoothing = mode;

    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetTextContrast(graphics: *mut GpGraphics, contrast: UINT) -> GpStatus {
    TRACE!("(%p, %d)\n", graphics, contrast);
    if graphics.is_null() {
        return InvalidParameter;
    }
    (*graphics).textcontrast = contrast;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetTextRenderingHint(
    graphics: *mut GpGraphics,
    hint: TextRenderingHint,
) -> GpStatus {
    if graphics.is_null() || hint as u32 > TextRenderingHintClearTypeGridFit as u32 {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if (*graphics).texthint as u32 == hint as u32 {
        return Ok_0;
    }
    if is_metafile_graphics(graphics) != 0 {
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AddSimpleProperty(
            (*graphics).image as *mut GpMetafile,
            EmfPlusRecordTypeSetTextRenderingHint as SHORT,
            hint as SHORT,
        );
        if stat as u32 != Ok_0 as u32 {
            return stat;
        }
    }
    (*graphics).texthint = hint;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetWorldTransform(
    mut graphics: *mut GpGraphics,
    mut matrix: *mut GpMatrix,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("(%p, %s)\n", graphics, debugstr_matrix(matrix));
    if graphics.is_null() || matrix.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_SetWorldTransform((*graphics).image as *mut GpMetafile, matrix);

        if stat != Ok_0 {
            return stat;
        }
    }
    (*graphics).worldtrans = *matrix;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateWorldTransform(
    graphics: *mut GpGraphics,
    dx: REAL,
    dy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_TranslateWorldTransform((*graphics).image as *mut GpMetafile, dx, dy, order);

        if stat != Ok_0 {
            return stat;
        }
    }

    return GdipTranslateMatrix(&raw mut (*graphics).worldtrans, dx, dy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetClipHrgn(
    graphics: *mut GpGraphics,
    hrgn: HRGN,
    mode: CombineMode,
) -> GpStatus {
    let mut region: *mut GpRegion = ::core::ptr::null_mut::<GpRegion>();
    let mut status: GpStatus = Ok_0;
    let mut transform: GpMatrix = GpMatrix { matrix: [0.; 6] };
    WINE_TRACE!("(%p, %p, %d)\n", graphics, hrgn, mode as ::core::ffi::c_uint);
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    status = GdipCreateRegionHrgn(hrgn, &raw mut region);
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        status = get_graphics_transform(
            graphics,
            CoordinateSpaceDevice,
            4 as GpCoordinateSpace,
            &raw mut transform,
        );
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            status = GdipTransformRegion(region, &raw mut transform);
        }
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            status = GdipCombineRegionRegion((*graphics).clip, region, mode);
        }
        GdipDeleteRegion(region);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetClipPath(
    mut graphics: *mut GpGraphics,
    mut path: *mut GpPath,
    mut mode: CombineMode,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut clip_path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    WINE_TRACE!("(%p, %p, %d)\n", graphics, path, mode as ::core::ffi::c_uint);
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        status = METAFILE_SetClipPath((*graphics).image as *mut GpMetafile, path, mode);
        if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return status;
        }
    }
    status = GdipClonePath(path, &raw mut clip_path);
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut world_to_device: GpMatrix = GpMatrix { matrix: [0.; 6] };
        get_graphics_transform(
            graphics,
            CoordinateSpaceDevice,
            CoordinateSpaceWorld,
            &raw mut world_to_device,
        );
        status = GdipTransformPath(clip_path, &raw mut world_to_device);
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            GdipCombineRegionPath((*graphics).clip, clip_path, mode);
        }
        GdipDeletePath(clip_path);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetClipRect(
    mut graphics: *mut GpGraphics,
    mut x: REAL,
    mut y: REAL,
    mut width: REAL,
    mut height: REAL,
    mut mode: CombineMode,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut rect: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut region: *mut GpRegion = core::ptr::null_mut::<GpRegion>();
    WINE_TRACE!("(%p, %.2f, %.2f, %.2f, %.2f, %d)\n", graphics, x as ::core::ffi::c_double, y as ::core::ffi::c_double, width as ::core::ffi::c_double, height as ::core::ffi::c_double, mode as ::core::ffi::c_uint);
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        status = METAFILE_SetClipRect(
            (*graphics).image as *mut GpMetafile,
            x,
            y,
            width,
            height,
            mode,
        );
        if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return status;
        }
    }
    set_rect(
        core::ptr::addr_of_mut!(rect),
        x,
        y,
        width,
        height,
    );
    status = GdipCreateRegionRect(
        core::ptr::addr_of_mut!(rect),
        core::ptr::addr_of_mut!(region),
    );
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut world_to_device: GpMatrix = GpMatrix { matrix: [0.; 6] };
        let mut identity: BOOL = 0;
        get_graphics_transform(
            graphics,
            CoordinateSpaceDevice,
            CoordinateSpaceWorld,
            core::ptr::addr_of_mut!(world_to_device),
        );
        status = GdipIsMatrixIdentity(
            core::ptr::addr_of_mut!(world_to_device),
            core::ptr::addr_of_mut!(identity),
        );
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
            && identity == 0
        {
            status = GdipTransformRegion(
                region,
                core::ptr::addr_of_mut!(world_to_device),
            );
        }
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            status = GdipCombineRegionRegion(
                (*graphics).clip,
                region,
                mode,
            );
        }
        GdipDeleteRegion(region);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetClipRectI(
    graphics: *mut GpGraphics,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    mode: CombineMode,
) -> GpStatus {
    WINE_TRACE!("(%p, %d, %d, %d, %d, %d)\n", graphics, x, y, width, height, mode as ::core::ffi::c_uint);
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    return GdipSetClipRect(
        graphics,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
        mode,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetClipRegion(
    mut graphics: *mut GpGraphics,
    mut region: *mut GpRegion,
    mut mode: CombineMode,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut clip: *mut GpRegion = core::ptr::null_mut::<GpRegion>();
    WINE_TRACE!("(%p, %p, %d)\n", graphics, region, mode as ::core::ffi::c_uint);
    if graphics.is_null() || region.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        status = METAFILE_SetClipRegion((*graphics).image as *mut GpMetafile, region, mode);
        if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return status;
        }
    }
    status = GdipCloneRegion(region, core::ptr::addr_of_mut!(clip));
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut world_to_device: GpMatrix = GpMatrix { matrix: [0.; 6] };
        let mut identity: BOOL = 0;
        get_graphics_transform(
            graphics,
            CoordinateSpaceDevice,
            CoordinateSpaceWorld,
            core::ptr::addr_of_mut!(world_to_device),
        );
        status = GdipIsMatrixIdentity(
            core::ptr::addr_of_mut!(world_to_device),
            core::ptr::addr_of_mut!(identity),
        );
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
            && identity == 0
        {
            status = GdipTransformRegion(clip, core::ptr::addr_of_mut!(world_to_device));
        }
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            status = GdipCombineRegionRegion((*graphics).clip, clip, mode);
        }
        GdipDeleteRegion(clip);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawPolygon(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPointF,
    count: INT,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut path: *mut GpPath = core::ptr::null_mut();

    TRACE!("(%p, %p, %d)\n", graphics, points, count);

    if graphics.is_null() || pen.is_null() || count <= 0 {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    status = GdipCreatePath(FillModeAlternate, &raw mut path);
    if status as u32 != Ok_0 as u32 {
        return status;
    }

    status = GdipAddPathPolygon(path, points, count);
    if status as u32 == Ok_0 as u32 {
        status = GdipDrawPath(graphics, pen, path);
    }

    GdipDeletePath(path);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawPolygonI(
    graphics: *mut GpGraphics,
    pen: *mut GpPen,
    points: *const GpPoint,
    count: INT,
) -> GpStatus {
    let mut ret: GpStatus;
    let mut ptf: *mut GpPointF;
    let mut i: INT;

    if count <= 0 {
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

    ret = GdipDrawPolygon(graphics, pen, ptf, count);
    free(ptf as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetDpiX(graphics: *mut GpGraphics, dpi: *mut REAL) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, dpi);

    if graphics.is_null() || dpi.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    *dpi = (*graphics).xres;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetDpiY(
    mut graphics: *mut GpGraphics,
    mut dpi: *mut REAL,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", graphics, dpi);
    if graphics.is_null() || dpi.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    *dpi = (*graphics).yres;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipMultiplyWorldTransform(
    graphics: *mut GpGraphics,
    matrix: *const GpMatrix,
    order: GpMatrixOrder,
) -> GpStatus {
    let mut m: GpMatrix = core::mem::zeroed();
    let mut ret: GpStatus = Ok_0;

    if graphics.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        ret = METAFILE_MultiplyWorldTransform(
            (*graphics).image as *mut GpMetafile,
            matrix,
            order as MatrixOrder,
        );

        if ret as core::ffi::c_uint != Ok_0 as core::ffi::c_uint {
            return ret;
        }
    }

    m = (*graphics).worldtrans;

    ret = GdipMultiplyMatrix(core::ptr::addr_of_mut!(m), matrix, order);
    if ret as core::ffi::c_uint == Ok_0 as core::ffi::c_uint {
        (*graphics).worldtrans = m;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetDC(graphics: *mut GpGraphics, hdc: *mut HDC) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    TRACE!("(%p, %p)\n", graphics, hdc);
    if graphics.is_null() || hdc.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_GetDC((*graphics).image as *mut GpMetafile, hdc);
    } else if (*graphics).owndc != 0 {
        (*graphics).temp_hdc = GetDC((*graphics).hwnd);
        if (*graphics).temp_hdc.is_null() {
            return OutOfMemory;
        }
        *hdc = (*graphics).temp_hdc;
    } else if (*graphics).hdc.is_null()
        || (!(*graphics).image.is_null()
            && (*(*graphics).image).type_ as u32 == ImageTypeBitmap as u32)
    {
        /* Create a fake HDC and fill it with a constant color. */
        let mut temp_hdc: HDC = core::ptr::null_mut();
        let mut hbitmap: HBITMAP = core::ptr::null_mut();
        let mut bounds: GpRectF = core::mem::zeroed();
        let mut bmih: BITMAPINFOHEADER = core::mem::zeroed();
        let mut i: core::ffi::c_int;

        stat = get_graphics_bounds(graphics, core::ptr::addr_of_mut!(bounds));
        if stat != Ok_0 {
            return stat;
        }

        (*graphics).temp_hbitmap_width = bounds.Width as core::ffi::c_int;
        (*graphics).temp_hbitmap_height = bounds.Height as core::ffi::c_int;

        bmih.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        bmih.biWidth = (*graphics).temp_hbitmap_width as LONG;
        bmih.biHeight = -((*graphics).temp_hbitmap_height as LONG);
        bmih.biPlanes = 1;
        bmih.biBitCount = 32;
        bmih.biCompression = BI_RGB as DWORD;
        bmih.biSizeImage = 0;
        bmih.biXPelsPerMeter = 0;
        bmih.biYPelsPerMeter = 0;
        bmih.biClrUsed = 0;
        bmih.biClrImportant = 0;

        hbitmap = CreateDIBSection(
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(bmih) as *mut BITMAPINFO,
            DIB_RGB_COLORS as UINT,
            core::ptr::addr_of_mut!((*graphics).temp_bits) as *mut *mut core::ffi::c_void,
            core::ptr::null_mut(),
            0,
        );
        if hbitmap.is_null() {
            return GenericError;
        }

        if (*graphics).temp_hdc.is_null() {
            temp_hdc = CreateCompatibleDC(core::ptr::null_mut());
        } else {
            temp_hdc = (*graphics).temp_hdc;
        }

        if temp_hdc.is_null() {
            DeleteObject(hbitmap as HGDIOBJ);
            return GenericError;
        }

        i = 0;
        while i < (*graphics).temp_hbitmap_width * (*graphics).temp_hbitmap_height {
            *((*graphics).temp_bits as *mut DWORD).offset(i as isize) = DC_BACKGROUND_KEY;
            i += 1;
        }

        SelectObject(temp_hdc, hbitmap as HGDIOBJ);

        (*graphics).temp_hbitmap = hbitmap;
        (*graphics).temp_hdc = temp_hdc;
        *hdc = (*graphics).temp_hdc;
    } else {
        *hdc = (*graphics).hdc;
    }

    if stat == Ok_0 {
        (*graphics).busy = TRUE;
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipReleaseDC(mut graphics: *mut GpGraphics, mut hdc: HDC) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("(%p, %p)\n", graphics, hdc);
    if graphics.is_null() || hdc.is_null() || (*graphics).busy == 0 {
        return InvalidParameter;
    }
    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_ReleaseDC((*graphics).image as *mut GpMetafile, hdc);
    } else if (*graphics).owndc != 0 {
        ReleaseDC((*graphics).hwnd, (*graphics).temp_hdc);
        (*graphics).temp_hdc = ::core::ptr::null_mut::<HDC__>();
    } else if (*graphics).temp_hdc == hdc {
        let mut pos: *mut DWORD = ::core::ptr::null_mut::<DWORD>();
        let mut i: ::core::ffi::c_int = 0;
        /* Find the pixels that have changed, and mark them as opaque. */
        pos = (*graphics).temp_bits as *mut DWORD;
        i = 0 as ::core::ffi::c_int;
        while i < (*graphics).temp_hbitmap_width * (*graphics).temp_hbitmap_height {
            if *pos != DC_BACKGROUND_KEY {
                *pos |= 0xff000000 as ::core::ffi::c_uint;
            }
            pos = pos.offset(1);
            i += 1;
        }
        /* Write the changed pixels to the real target. */
        alpha_blend_pixels(
            graphics,
            0 as INT,
            0 as INT,
            (*graphics).temp_bits,
            (*graphics).temp_hbitmap_width as INT,
            (*graphics).temp_hbitmap_height as INT,
            (*graphics).temp_hbitmap_width as INT * 4 as INT,
            PixelFormat32bppARGB,
        );
        /* Clean up. */
        DeleteObject((*graphics).temp_hbitmap as HGDIOBJ);
        (*graphics).temp_hbitmap = ::core::ptr::null_mut::<HBITMAP__>();
    } else if hdc != (*graphics).hdc {
        stat = InvalidParameter;
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*graphics).busy = FALSE as BOOL;
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetClip(
    graphics: *mut GpGraphics,
    region: *mut GpRegion,
) -> GpStatus {
    let mut clip: *mut GpRegion = core::ptr::null_mut();
    let mut status: GpStatus;
    let mut device_to_world: GpMatrix = GpMatrix { matrix: [0.0; 6] };

    if graphics.is_null() || region.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    status = GdipCloneRegion((*graphics).clip, &mut clip);
    if status != Ok_0 {
        return status;
    }

    get_graphics_transform(graphics, CoordinateSpaceWorld, CoordinateSpaceDevice, &mut device_to_world);
    status = GdipTransformRegion(clip, &mut device_to_world);
    if status != Ok_0 {
        GdipDeleteRegion(clip);
        return status;
    }

    /* free everything except root node and header */
    delete_element(&mut (*region).node);
    memcpy(region as *mut core::ffi::c_void, clip as *const core::ffi::c_void, core::mem::size_of::<GpRegion>());
    free(clip as *mut core::ffi::c_void);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn gdi_transform_acquire(graphics: *mut GpGraphics) -> GpStatus {
    if (*graphics).gdi_transform_acquire_count == 0 && has_gdi_dc(graphics) != 0 {
        let mut hdc: HDC = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
        if stat != Ok_0 {
            return stat;
        }

        (*graphics).gdi_transform_save = SaveDC(hdc) as INT;
        ModifyWorldTransform(hdc, core::ptr::null_mut(), MWT_IDENTITY as UINT);
        SetGraphicsMode(hdc, GM_COMPATIBLE);
        SetMapMode(hdc, MM_TEXT);
        SetWindowOrgEx(hdc, 0, 0, core::ptr::null_mut());
        SetViewportOrgEx(hdc, 0, 0, core::ptr::null_mut());
    }
    (*graphics).gdi_transform_acquire_count += 1;
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn gdi_transform_release(mut graphics: *mut GpGraphics) -> GpStatus {
    if (*graphics).gdi_transform_acquire_count <= 0 {
        ERR!("called without matching gdi_transform_acquire\n");
        return GenericError;
    }
    if (*graphics).gdi_transform_acquire_count == 1
        && !(*graphics).hdc.is_null()
    {
        RestoreDC(
            (*graphics).hdc,
            (*graphics).gdi_transform_save as ::core::ffi::c_int,
        );
        gdi_dc_release(graphics, (*graphics).hdc);
    }
    (*graphics).gdi_transform_acquire_count -= 1;
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn get_graphics_transform(graphics: *mut GpGraphics, dst_space: GpCoordinateSpace, src_space: GpCoordinateSpace, matrix: *mut GpMatrix) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut scale_x: REAL;
    let mut scale_y: REAL;

    GdipSetMatrixElements(matrix, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0);

    if (dst_space as u32) != (src_space as u32) {
        if ((*graphics).unit as u32) != (UnitDisplay as u32) {
            scale_x = units_to_pixels((*graphics).scale, (*graphics).unit, (*graphics).xres, (*graphics).printer_display);
            scale_y = units_to_pixels((*graphics).scale, (*graphics).unit, (*graphics).yres, (*graphics).printer_display);
        } else {
            scale_x = units_to_pixels(1.0, (*graphics).unit, (*graphics).xres, (*graphics).printer_display);
            scale_y = units_to_pixels(1.0, (*graphics).unit, (*graphics).yres, (*graphics).printer_display);
        }

        if (dst_space as u32) < (src_space as u32) {
            // transform towards world space
            // case labels: 4 = WineCoordinateSpaceGdiDevice, 2 = CoordinateSpaceDevice, 1 = CoordinateSpacePage
            let mut at: u8 = match src_space as i32 {
                4 => 0,
                2 => 1,
                1 => 2,
                _ => 3,
            };
            'sw: loop {
                match at {
                    0 => {
                        let mut gdixform: GpMatrix = (*graphics).gdi_transform;
                        stat = GdipInvertMatrix(core::ptr::addr_of_mut!(gdixform));
                        if (stat as u32) != (Ok_0 as u32) {
                            break 'sw;
                        }
                        memcpy(
                            core::ptr::addr_of_mut!((*matrix).matrix) as *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!(gdixform.matrix) as *const core::ffi::c_void,
                            core::mem::size_of::<[REAL; 6]>() as usize,
                        );
                        if (dst_space as u32) == (CoordinateSpaceDevice as u32) {
                            break 'sw;
                        }
                        // else fall-through
                        at = 1;
                        continue;
                    }
                    1 => {
                        GdipScaleMatrix(
                            matrix,
                            (1.0f64 / scale_x as f64) as REAL,
                            (1.0f64 / scale_y as f64) as REAL,
                            MatrixOrderAppend,
                        );
                        if (dst_space as u32) == (CoordinateSpacePage as u32) {
                            break 'sw;
                        }
                        // else fall-through
                        at = 2;
                        continue;
                    }
                    2 => {
                        let mut inverted_transform: GpMatrix = (*graphics).worldtrans;
                        stat = GdipInvertMatrix(core::ptr::addr_of_mut!(inverted_transform));
                        if (stat as u32) == (Ok_0 as u32) {
                            GdipMultiplyMatrix(matrix, core::ptr::addr_of_mut!(inverted_transform), MatrixOrderAppend);
                        }
                        break 'sw;
                    }
                    _ => break 'sw,
                }
            }
        } else {
            // transform towards device space
            // case labels: 0 = CoordinateSpaceWorld, 1 = CoordinateSpacePage, 2 = CoordinateSpaceDevice
            let mut at: u8 = match src_space as i32 {
                0 => 0,
                1 => 1,
                2 => 2,
                _ => 3,
            };
            'sw2: loop {
                match at {
                    0 => {
                        memcpy(
                            core::ptr::addr_of_mut!((*matrix).matrix) as *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!((*graphics).worldtrans) as *const core::ffi::c_void,
                            core::mem::size_of::<[REAL; 6]>() as usize,
                        );
                        if (dst_space as u32) == (CoordinateSpacePage as u32) {
                            break 'sw2;
                        }
                        // else fall-through
                        at = 1;
                        continue;
                    }
                    1 => {
                        GdipScaleMatrix(matrix, scale_x, scale_y, MatrixOrderAppend);
                        if (dst_space as u32) == (CoordinateSpaceDevice as u32) {
                            break 'sw2;
                        }
                        // else fall-through
                        at = 2;
                        continue;
                    }
                    2 => {
                        GdipMultiplyMatrix(matrix, core::ptr::addr_of_mut!((*graphics).gdi_transform), MatrixOrderAppend);
                        break 'sw2;
                    }
                    _ => break 'sw2,
                }
            }
        }
    }
    return stat;
}
#[no_mangle]
pub unsafe extern "C" fn gdip_transform_points(graphics: *mut GpGraphics, dst_space: GpCoordinateSpace, src_space: GpCoordinateSpace, points: *mut GpPointF, count: INT) -> GpStatus {
    let mut matrix: GpMatrix = GpMatrix { matrix: [0.; 6] };
    let mut stat: GpStatus = Ok_0;
    stat = get_graphics_transform(graphics, dst_space, src_space, &raw mut matrix);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return stat;
    }
    return GdipTransformMatrixPoints(&raw mut matrix, points, count);
}

#[no_mangle]
pub unsafe extern "system" fn GdipTransformPoints(
    graphics: *mut GpGraphics,
    dst_space: GpCoordinateSpace,
    src_space: GpCoordinateSpace,
    points: *mut GpPointF,
    count: INT,
) -> GpStatus {
    if graphics.is_null()
        || points.is_null()
        || count <= 0
        || dst_space as UINT > CoordinateSpaceDevice as UINT
        || src_space as UINT > CoordinateSpaceDevice as UINT
    {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if src_space as UINT == dst_space as UINT {
        return Ok_0;
    }

    return gdip_transform_points(graphics, dst_space, src_space, points, count);
}

#[no_mangle]
pub unsafe extern "system" fn GdipTransformPointsI(
    graphics: *mut GpGraphics,
    dst_space: GpCoordinateSpace,
    src_space: GpCoordinateSpace,
    points: *mut GpPoint,
    count: INT,
) -> GpStatus {
    let mut pointsF: *mut GpPointF = core::ptr::null_mut();
    let mut ret: GpStatus;
    let mut i: INT;

    if count <= 0 {
        return InvalidParameter;
    }

    pointsF = malloc(core::mem::size_of::<GpPointF>() * count as usize) as *mut GpPointF;
    if pointsF.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*pointsF.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
        (*pointsF.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipTransformPoints(graphics, dst_space, src_space, pointsF, count);

    if ret == Ok_0 {
        i = 0;
        while i < count {
            (*points.offset(i as isize)).X = gdip_round((*pointsF.offset(i as isize)).X);
            (*points.offset(i as isize)).Y = gdip_round((*pointsF.offset(i as isize)).Y);
            i += 1;
        }
    }
    free(pointsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateHalftonePalette() -> HPALETTE {
    static mut calls: i32 = 0;

    let fresh = calls;
    calls += 1;
    if fresh == 0 {
        FIXME!("stub\n");
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateClip(graphics: *mut GpGraphics, dx: REAL, dy: REAL) -> GpStatus {
    let mut stat: GpStatus;

    if graphics.is_null() {
        return InvalidParameter;
    }

    if (*graphics).busy != 0 {
        return ObjectBusy;
    }

    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_OffsetClip((*graphics).image as *mut GpMetafile, dx, dy);
        if stat != Ok_0 {
            return stat;
        }
    }

    return GdipTranslateRegion((*graphics).clip, dx, dy);
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateClipI(
    graphics: *mut GpGraphics,
    dx: INT,
    dy: INT,
) -> GpStatus {
    // TRACE("(%p, %d, %d)\n", graphics, dx, dy);
    GdipTranslateClip(graphics, dx as REAL, dy as REAL)
}

#[no_mangle]
pub unsafe extern "system" fn GdipMeasureDriverString(
    graphics: *mut GpGraphics,
    text: *const UINT16,
    mut length: INT,
    font: *const GpFont,
    positions: *const GpPointF,
    flags: INT,
    matrix: *const GpMatrix,
    boundingBox: *mut RectF,
) -> GpStatus {
    static unsupported_flags: INT =
        !(DriverStringOptionsCmapLookup as INT | DriverStringOptionsRealizedAdvance as INT);
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut min_x: REAL = 0.0;
    let mut min_y: REAL = 0.0;
    let mut max_x: REAL = 0.0;
    let mut max_y: REAL = 0.0;
    let mut x: REAL = 0.0;
    let mut y: REAL = 0.0;
    let mut i: INT = 0;
    let mut textmetric: TEXTMETRICW = core::mem::zeroed();
    let mut glyph_indices: *const WORD = core::ptr::null();
    let mut dynamic_glyph_indices: *mut WORD = core::ptr::null_mut();
    let mut rel_width: REAL = 0.0;
    let mut rel_height: REAL = 0.0;
    let mut ascent: REAL = 0.0;
    let mut descent: REAL = 0.0;
    let mut pt: [GpPointF; 3 as usize] = core::mem::zeroed();

    if graphics.is_null()
        || text.is_null()
        || font.is_null()
        || positions.is_null()
        || boundingBox.is_null()
    {
        return InvalidParameter;
    }

    if length == -1 {
        length = lstrlenW(text as LPCWSTR) as INT;
    }

    if length == 0 {
        set_rect(boundingBox as *mut GpRectF, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    }

    if (flags & unsupported_flags) != 0 {
        FIXME!("Ignoring flags %x\n", flags & unsupported_flags);
    }

    get_font_hfont(
        graphics,
        font,
        core::ptr::null::<GpStringFormat>(),
        core::ptr::addr_of_mut!(hfont),
        core::ptr::null_mut::<LOGFONTW>(),
        matrix,
    );

    hdc = CreateCompatibleDC(0 as usize as HDC);
    SelectObject(hdc, hfont as HGDIOBJ);

    GetTextMetricsW(hdc, core::ptr::addr_of_mut!(textmetric));

    pt[0 as usize].X = 0.0;
    pt[0 as usize].Y = 0.0;
    pt[1 as usize].X = 1.0;
    pt[1 as usize].Y = 0.0;
    pt[2 as usize].X = 0.0;
    pt[2 as usize].Y = 1.0;
    if !matrix.is_null() {
        let mut xform: GpMatrix = *matrix;
        GdipTransformMatrixPoints(
            core::ptr::addr_of_mut!(xform),
            core::ptr::addr_of_mut!(pt) as *mut GpPointF,
            3 as INT,
        );
    }
    // WineCoordinateSpaceGdiDevice = 4
    gdip_transform_points(
        graphics,
        4 as GpCoordinateSpace,
        CoordinateSpaceWorld,
        core::ptr::addr_of_mut!(pt) as *mut GpPointF,
        3 as INT,
    );
    rel_width = hypotf(
        pt[1 as usize].Y - pt[0 as usize].Y,
        pt[1 as usize].X - pt[0 as usize].X,
    ) as REAL;
    rel_height = hypotf(
        pt[2 as usize].Y - pt[0 as usize].Y,
        pt[2 as usize].X - pt[0 as usize].X,
    ) as REAL;

    if (flags & DriverStringOptionsCmapLookup as INT) != 0 {
        dynamic_glyph_indices = malloc(
            (core::mem::size_of::<WORD>() as usize).wrapping_mul(length as usize),
        ) as *mut WORD;
        glyph_indices = dynamic_glyph_indices;
        if glyph_indices.is_null() {
            DeleteDC(hdc);
            DeleteObject(hfont as HGDIOBJ);
            return OutOfMemory;
        }

        GetGlyphIndicesW(
            hdc,
            text as LPCWSTR,
            length as INT,
            dynamic_glyph_indices as LPWORD,
            0 as usize as DWORD,
        );
    } else {
        glyph_indices = text as *const WORD;
    }

    x = (*positions.offset(0 as isize)).X;
    max_x = x;
    min_x = max_x;
    y = (*positions.offset(0 as isize)).Y;
    max_y = y;
    min_y = max_y;

    ascent = textmetric.tmAscent as REAL / rel_height;
    descent = textmetric.tmDescent as REAL / rel_height;

    i = 0 as INT;
    while i < length {
        let mut char_width: INT = 0;
        let mut abc: ABC = core::mem::zeroed();

        if (flags & DriverStringOptionsRealizedAdvance as INT) == 0 {
            x = (*positions.offset(i as isize)).X;
            y = (*positions.offset(i as isize)).Y;
        }

        GetCharABCWidthsW(
            hdc,
            *glyph_indices.offset(i as isize) as UINT,
            *glyph_indices.offset(i as isize) as UINT,
            core::ptr::addr_of_mut!(abc),
        );
        char_width = (abc.abcA as UINT)
            .wrapping_add(abc.abcB as UINT)
            .wrapping_add(abc.abcC as UINT) as INT;

        if min_y > y - ascent {
            min_y = y - ascent;
        }
        if max_y < y + descent {
            max_y = y + descent;
        }
        if min_x > x {
            min_x = x;
        }

        x += char_width as REAL / rel_width;

        if max_x < x {
            max_x = x;
        }

        i += 1;
    }

    free(dynamic_glyph_indices as *mut core::ffi::c_void);
    DeleteDC(hdc);
    DeleteObject(hfont as HGDIOBJ);

    (*boundingBox).X = min_x;
    (*boundingBox).Y = min_y;
    (*boundingBox).Width = max_x - min_x;
    (*boundingBox).Height = max_y - min_y;

    return Ok_0;
}

unsafe extern "C" fn GDI32_GdipDrawDriverString(
    graphics: *mut GpGraphics,
    text: *const UINT16,
    length: INT,
    font: *const GpFont,
    format: *const GpStringFormat,
    brush: *const GpBrush,
    positions: *const PointF,
    flags: INT,
    matrix: *const GpMatrix,
) -> GpStatus {
    let mut save_state: INT = 0;
    let mut pt: GpPointF = PointF { X: 0., Y: 0. };
    let mut real_positions: *mut GpPointF = core::ptr::null_mut();
    let mut eto_positions: *mut INT = core::ptr::null_mut();
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut lfw: LOGFONTW = tagLOGFONTW {
        lfHeight: 0,
        lfWidth: 0,
        lfEscapement: 0,
        lfOrientation: 0,
        lfWeight: 0,
        lfItalic: 0,
        lfUnderline: 0,
        lfStrikeOut: 0,
        lfCharSet: 0,
        lfOutPrecision: 0,
        lfClipPrecision: 0,
        lfQuality: 0,
        lfPitchAndFamily: 0,
        lfFaceName: [0; 32],
    };
    let mut eto_flags: UINT = 0;
    let mut status: GpStatus;
    let mut hdc: HDC = core::ptr::null_mut();
    let mut hrgn: HRGN = core::ptr::null_mut();

    if (flags & DriverStringOptionsCmapLookup as INT) == 0 {
        eto_flags |= ETO_GLYPH_INDEX as UINT;
    }

    if (flags & DriverStringOptionsRealizedAdvance as INT) == 0 && length > 1 {
        real_positions = malloc(
            core::mem::size_of::<GpPointF>() * (length as usize),
        ) as *mut GpPointF;
        eto_positions = malloc(
            core::mem::size_of::<INT>()
                * (2 as usize)
                * ((length - 1) as usize),
        ) as *mut INT;
        if real_positions.is_null() || eto_positions.is_null() {
            free(real_positions as *mut core::ffi::c_void);
            free(eto_positions as *mut core::ffi::c_void);
            return OutOfMemory;
        }
    }

    status = gdi_dc_acquire(graphics, core::ptr::addr_of_mut!(hdc));
    if status != Ok_0 {
        free(real_positions as *mut core::ffi::c_void);
        free(eto_positions as *mut core::ffi::c_void);
        return status;
    }

    save_state = SaveDC(hdc) as INT;
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, get_gdi_brush_color(brush));

    status = get_clip_hrgn(graphics, core::ptr::addr_of_mut!(hrgn));

    if status == Ok_0 {
        ExtSelectClipRgn(hdc, hrgn, RGN_COPY);
        DeleteObject(hrgn as HGDIOBJ);
    }

    pt = *positions.offset(0 as isize);
    gdip_transform_points(
        graphics,
        4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
        CoordinateSpaceWorld,
        core::ptr::addr_of_mut!(pt),
        1,
    );

    get_font_hfont(
        graphics,
        font,
        format,
        core::ptr::addr_of_mut!(hfont),
        core::ptr::addr_of_mut!(lfw),
        matrix,
    );

    if (flags & DriverStringOptionsRealizedAdvance as INT) == 0 && length > 1 {
        let mut rotation: GpMatrix = GpMatrix { matrix: [0.; 6] };
        let mut i: INT;

        eto_flags |= ETO_PDY as UINT;

        memcpy(
            real_positions as *mut core::ffi::c_void,
            positions as *const core::ffi::c_void,
            core::mem::size_of::<PointF>() * (length as usize),
        );

        gdip_transform_points(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            real_positions,
            length,
        );

        GdipSetMatrixElements(
            core::ptr::addr_of_mut!(rotation),
            1.0f32,
            0.0f32,
            0.0f32,
            1.0f32,
            0.0f32,
            0.0f32,
        );
        GdipRotateMatrix(
            core::ptr::addr_of_mut!(rotation),
            (lfw.lfEscapement as f64 / 10.0f64) as REAL,
            MatrixOrderAppend,
        );
        GdipTransformMatrixPoints(core::ptr::addr_of_mut!(rotation), real_positions, length);

        i = 0 as INT;
        while i < (length - 1) {
            *eto_positions.offset((i * 2 as INT) as isize) =
                gdip_round(
                    (*real_positions.offset((i + 1 as INT) as isize)).X,
                ) as INT
                    - gdip_round((*real_positions.offset(i as isize)).X) as INT;
            *eto_positions.offset(
                (i * 2 as INT + 1 as INT) as isize,
            ) = gdip_round((*real_positions.offset(i as isize)).Y) as INT
                - gdip_round(
                    (*real_positions.offset((i + 1 as INT) as isize)).Y,
                ) as INT;
            i += 1;
        }
    }

    SelectObject(hdc, hfont as HGDIOBJ);

    SetTextAlign(
        hdc,
        (TA_BASELINE | TA_LEFT) as UINT,
    );

    gdi_transform_acquire(graphics);

    ExtTextOutW(
        hdc,
        gdip_round(pt.X) as ::core::ffi::c_int,
        gdip_round(pt.Y) as ::core::ffi::c_int,
        eto_flags,
        core::ptr::null::<RECT>(),
        text as LPCWSTR,
        length as UINT,
        eto_positions,
    );

    gdi_transform_release(graphics);

    RestoreDC(hdc, save_state as ::core::ffi::c_int);

    DeleteObject(hfont as HGDIOBJ);

    free(real_positions as *mut core::ffi::c_void);
    free(eto_positions as *mut core::ffi::c_void);

    gdi_dc_release(graphics, hdc);

    return Ok_0;
}

unsafe extern "C" fn SOFTWARE_GdipDrawDriverString(
    graphics: *mut GpGraphics,
    text: *const UINT16,
    length: INT,
    font: *const GpFont,
    format: *const GpStringFormat,
    brush: *const GpBrush,
    positions: *const PointF,
    flags: INT,
    matrix: *const GpMatrix,
) -> GpStatus {
    const unsupported_flags: INT = !((DriverStringOptionsCmapLookup | DriverStringOptionsRealizedAdvance) as INT);
    let mut stat: GpStatus = Ok_0;
    let mut real_positions: *mut PointF = core::ptr::null_mut();
    let mut real_position: PointF = PointF { X: 0.0, Y: 0.0 };
    let mut pti: *mut POINT = core::ptr::null_mut();
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut min_x: core::ffi::c_int = INT_MAX as INT;
    let mut min_y: core::ffi::c_int = INT_MAX as INT;
    let mut max_x: core::ffi::c_int = INT_MIN;
    let mut max_y: core::ffi::c_int = INT_MIN;
    let mut i: core::ffi::c_int = 0;
    let mut x: core::ffi::c_int = 0;
    let mut y: core::ffi::c_int = 0;
    let mut max_glyphsize: DWORD = 0;
    let mut glyphmetrics: GLYPHMETRICS = core::mem::zeroed();
    static identity: MAT2 = MAT2 {
        eM11: FIXED { fract: 0 as WORD, value: 1 as core::ffi::c_short },
        eM12: FIXED { fract: 0 as WORD, value: 0 as core::ffi::c_short },
        eM21: FIXED { fract: 0 as WORD, value: 0 as core::ffi::c_short },
        eM22: FIXED { fract: 0 as WORD, value: 1 as core::ffi::c_short },
    };
    let mut glyph_mask: *mut BYTE = core::ptr::null_mut();
    let mut text_mask: *mut BYTE = core::ptr::null_mut();
    let mut text_mask_stride: core::ffi::c_int = 0;
    let mut pixel_data: *mut BYTE = core::ptr::null_mut();
    let mut pixel_data_stride: core::ffi::c_int = 0;
    let mut pixel_area: GpRect = GpRect { X: 0, Y: 0, Width: 0, Height: 0 };
    let mut ggo_flags: UINT = GGO_GRAY8_BITMAP as UINT;

    if length <= 0 {
        return Ok_0;
    }

    if (flags & DriverStringOptionsCmapLookup as INT) == 0 {
        ggo_flags |= GGO_GLYPH_INDEX as UINT;
    }

    if (flags & unsupported_flags) != 0 {
        FIXME!("Ignoring flags %x\n", flags & unsupported_flags);
    }

    pti = malloc(core::mem::size_of::<POINT>().wrapping_mul(length as usize)) as *mut POINT;
    if pti.is_null() {
        return OutOfMemory;
    }

    if (flags & DriverStringOptionsRealizedAdvance as INT) != 0 {
        real_position = *positions.offset(0 as isize);

        gdip_transform_points(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            core::ptr::addr_of_mut!(real_position),
            1,
        );
        round_points(pti, core::ptr::addr_of_mut!(real_position), 1);
    } else {
        real_positions = malloc(
            core::mem::size_of::<PointF>().wrapping_mul(length as usize),
        ) as *mut PointF;
        if real_positions.is_null() {
            free(pti as *mut core::ffi::c_void);
            return OutOfMemory;
        }

        memcpy(
            real_positions as *mut core::ffi::c_void,
            positions as *const core::ffi::c_void,
            core::mem::size_of::<PointF>().wrapping_mul(length as usize),
        );

        gdip_transform_points(
            graphics,
            4 as GpCoordinateSpace, // WineCoordinateSpaceGdiDevice
            CoordinateSpaceWorld,
            real_positions as *mut GpPointF,
            length,
        );
        round_points(pti, real_positions as *mut GpPointF, length);

        free(real_positions as *mut core::ffi::c_void);
    }

    get_font_hfont(
        graphics,
        font,
        format,
        core::ptr::addr_of_mut!(hfont),
        core::ptr::null_mut::<LOGFONTW>(),
        matrix,
    );

    hdc = CreateCompatibleDC(0 as *mut HDC__);
    SelectObject(hdc, hfont as HGDIOBJ);

    /* Get the boundaries of the text to be drawn */
    i = 0;
    while i < length {
        let mut glyphsize: DWORD = 0;
        let mut left: core::ffi::c_int = 0;
        let mut top: core::ffi::c_int = 0;
        let mut right: core::ffi::c_int = 0;
        let mut bottom: core::ffi::c_int = 0;

        glyphsize = GetGlyphOutlineW(
            hdc,
            *text.offset(i as isize) as UINT,
            ggo_flags,
            core::ptr::addr_of_mut!(glyphmetrics),
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of!(identity),
        );

        if glyphsize == GDI_ERROR as DWORD {
            ERR!("GetGlyphOutlineW failed\n");
            free(pti as *mut core::ffi::c_void);
            DeleteDC(hdc);
            DeleteObject(hfont as HGDIOBJ);
            return GenericError;
        }

        if glyphsize > max_glyphsize {
            max_glyphsize = glyphsize;
        }

        if glyphsize != 0 {
            left = ((*pti.offset(i as isize)).x + glyphmetrics.gmptGlyphOrigin.x) as core::ffi::c_int;
            top = ((*pti.offset(i as isize)).y - glyphmetrics.gmptGlyphOrigin.y) as core::ffi::c_int;
            right = (((*pti.offset(i as isize)).x + glyphmetrics.gmptGlyphOrigin.x) as UINT)
                .wrapping_add(glyphmetrics.gmBlackBoxX) as core::ffi::c_int;
            bottom = (((*pti.offset(i as isize)).y - glyphmetrics.gmptGlyphOrigin.y) as UINT)
                .wrapping_add(glyphmetrics.gmBlackBoxY) as core::ffi::c_int;

            if left < min_x {
                min_x = left;
            }
            if top < min_y {
                min_y = top;
            }
            if right > max_x {
                max_x = right;
            }
            if bottom > max_y {
                max_y = bottom;
            }
        }

        if (i + 1) < length
            && (flags & DriverStringOptionsRealizedAdvance as INT) == DriverStringOptionsRealizedAdvance as INT
        {
            (*pti.offset((i + 1) as isize)).x =
                ((*pti.offset(i as isize)).x as core::ffi::c_int
                    + glyphmetrics.gmCellIncX as core::ffi::c_int) as LONG;
            (*pti.offset((i + 1) as isize)).y =
                ((*pti.offset(i as isize)).y as core::ffi::c_int
                    + glyphmetrics.gmCellIncY as core::ffi::c_int) as LONG;
        }

        i += 1;
    }

    if max_glyphsize == 0 {
        /* Nothing to draw. */
        free(pti as *mut core::ffi::c_void);
        DeleteDC(hdc);
        DeleteObject(hfont as HGDIOBJ);
        return Ok_0;
    }

    glyph_mask = calloc(1 as usize, max_glyphsize as usize) as *mut BYTE;
    text_mask = calloc(
        1 as usize,
        ((max_x - min_x) * (max_y - min_y)) as usize,
    ) as *mut BYTE;
    text_mask_stride = max_x - min_x;

    if !(!glyph_mask.is_null() && !text_mask.is_null()) {
        free(glyph_mask as *mut core::ffi::c_void);
        free(text_mask as *mut core::ffi::c_void);
        free(pti as *mut core::ffi::c_void);
        DeleteDC(hdc);
        DeleteObject(hfont as HGDIOBJ);
        return OutOfMemory;
    }

    /* Generate a mask for the text */
    i = 0;
    while i < length {
        let mut ret: DWORD = 0;
        let mut left_0: core::ffi::c_int = 0;
        let mut top_0: core::ffi::c_int = 0;
        let mut stride: core::ffi::c_int = 0;

        ret = GetGlyphOutlineW(
            hdc,
            *text.offset(i as isize) as UINT,
            ggo_flags,
            core::ptr::addr_of_mut!(glyphmetrics),
            max_glyphsize,
            glyph_mask as LPVOID,
            core::ptr::addr_of!(identity),
        );

        /* empty glyph: skip */
        if !(ret == GDI_ERROR as DWORD || ret == 0) {
            left_0 = ((*pti.offset(i as isize)).x + glyphmetrics.gmptGlyphOrigin.x) as core::ffi::c_int;
            top_0 = ((*pti.offset(i as isize)).y - glyphmetrics.gmptGlyphOrigin.y) as core::ffi::c_int;
            stride = (glyphmetrics.gmBlackBoxX.wrapping_add(3 as UINT)
                & !(3 as UINT)) as core::ffi::c_int;

            y = 0;
            while (y as UINT) < glyphmetrics.gmBlackBoxY {
                let mut glyph_val: *mut BYTE = glyph_mask.offset((y * stride) as isize);
                let mut text_val: *mut BYTE = text_mask
                    .offset((left_0 - min_x) as isize)
                    .offset(((top_0 - min_y + y) * text_mask_stride) as isize);
                x = 0;
                while (x as UINT) < glyphmetrics.gmBlackBoxX {
                    *text_val = min!(
                        64,
                        *text_val as core::ffi::c_int + *glyph_val as core::ffi::c_int,
                    ) as BYTE;
                    glyph_val = glyph_val.offset(1);
                    text_val = text_val.offset(1);
                    x += 1;
                }
                y += 1;
            }
        }

        i += 1;
    }

    free(pti as *mut core::ffi::c_void);
    DeleteDC(hdc);
    DeleteObject(hfont as HGDIOBJ);
    free(glyph_mask as *mut core::ffi::c_void);

    /* get the brush data */
    pixel_data = calloc(
        ((max_x - min_x) * (max_y - min_y)) as usize,
        4 as usize,
    ) as *mut BYTE;
    if pixel_data.is_null() {
        free(text_mask as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    pixel_area.X = min_x as INT;
    pixel_area.Y = min_y as INT;
    pixel_area.Width = (max_x - min_x) as INT;
    pixel_area.Height = (max_y - min_y) as INT;
    pixel_data_stride = pixel_area.Width as core::ffi::c_int * 4;

    stat = brush_fill_pixels(
        graphics,
        brush as *mut GpBrush,
        pixel_data as *mut DWORD,
        core::ptr::addr_of_mut!(pixel_area),
        pixel_area.Width as UINT,
    );
    if stat != Ok_0 {
        free(text_mask as *mut core::ffi::c_void);
        free(pixel_data as *mut core::ffi::c_void);
        return stat;
    }

    /* multiply the brush data by the mask */
    y = 0;
    while y < pixel_area.Height {
        let mut text_val_0: *mut BYTE = text_mask.offset((text_mask_stride * y) as isize);
        let mut pixel_val: *mut BYTE = pixel_data
            .offset((pixel_data_stride * y) as isize)
            .offset(3 as isize);
        x = 0;
        while x < pixel_area.Width {
            *pixel_val = (*pixel_val as core::ffi::c_int * *text_val_0 as core::ffi::c_int
                / 64) as BYTE;
            text_val_0 = text_val_0.offset(1);
            pixel_val = pixel_val.offset(4 as isize);
            x += 1;
        }
        y += 1;
    }

    free(text_mask as *mut core::ffi::c_void);

    gdi_transform_acquire(graphics);

    /* draw the result */
    stat = alpha_blend_pixels(
        graphics,
        min_x as INT,
        min_y as INT,
        pixel_data,
        pixel_area.Width,
        pixel_area.Height,
        pixel_data_stride as INT,
        PixelFormat32bppARGB,
    );

    gdi_transform_release(graphics);

    free(pixel_data as *mut core::ffi::c_void);

    return stat;
}

unsafe extern "C" fn draw_driver_string(graphics: *mut GpGraphics, text: *const UINT16, length: INT, font: *const GpFont, format: *const GpStringFormat, brush: *const GpBrush, positions: *const PointF, flags: INT, matrix: *const GpMatrix) -> GpStatus {
    let mut length = length;
    let mut stat: GpStatus = NotImplemented;

    if length == -1 {
        length = lstrlenW(text as LPCWSTR) as INT;
    }

    if is_metafile_graphics(graphics) != 0 {
        return METAFILE_DrawDriverString(
            (*graphics).image as *mut GpMetafile,
            text,
            length,
            font,
            format,
            brush,
            positions,
            flags,
            matrix,
        );
    }

    if has_gdi_dc(graphics) != 0
        && (*graphics).alpha_hdc == 0
        && ((*brush).bt as u32 == BrushTypeSolidColor as u32)
        && ((((*(brush as *mut GpSolidFill)).color as u32) & 0xff000000) == 0xff000000)
    {
        stat = GDI32_GdipDrawDriverString(
            graphics, text, length, font, format,
            brush, positions, flags, matrix,
        );
    }

    if (stat as u32) == (NotImplemented as u32) {
        stat = SOFTWARE_GdipDrawDriverString(
            graphics, text, length, font, format,
            brush, positions, flags, matrix,
        );
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawDriverString(
    graphics: *mut GpGraphics,
    text: *const UINT16,
    length: INT,
    font: *const GpFont,
    brush: *const GpBrush,
    positions: *const PointF,
    flags: INT,
    matrix: *const GpMatrix,
) -> GpStatus {
    WINE_TRACE!("(%p %s %p %p %p %d %s)\n", graphics, debugstr_wn(text as *const WCHAR, length as ::core::ffi::c_int), font, brush, positions, flags, debugstr_matrix(matrix));
    if graphics.is_null()
        || text.is_null()
        || font.is_null()
        || brush.is_null()
        || positions.is_null()
    {
        return InvalidParameter;
    }
    return draw_driver_string(
        graphics,
        text,
        length,
        font,
        ::core::ptr::null::<GpStringFormat>(),
        brush,
        positions,
        flags,
        matrix,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleClipEmpty(graphics: *mut GpGraphics, res: *mut BOOL) -> GpStatus {
    let mut stat: GpStatus;
    let mut rgn: *mut GpRegion = core::ptr::null_mut();

    stat = GdipCreateRegion(core::ptr::addr_of_mut!(rgn));
    if stat != Ok_0 {
        return stat;
    }

    'cleanup: {
        stat = get_visible_clip_region(graphics, rgn);
        if stat != Ok_0 {
            break 'cleanup;
        }

        stat = GdipIsEmptyRegion(rgn, graphics, res);
    }

    GdipDeleteRegion(rgn);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetPageTransform(graphics: *mut GpGraphics) -> GpStatus {
    let stat: GpStatus;
    if graphics.is_null() {
        return InvalidParameter;
    }
    if (*graphics).busy != 0 {
        return ObjectBusy;
    }
    if is_metafile_graphics(graphics) != 0 {
        stat = METAFILE_SetPageTransform((*graphics).image as *mut GpMetafile, UnitDisplay, 1.0f32);
        if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
            return stat;
        }
    }
    (*graphics).scale = 1.0f32;
    (*graphics).unit = UnitDisplay;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGraphicsSetAbort(
    graphics: *mut GpGraphics,
    pabort: *mut GdiplusAbort,
) -> GpStatus {
    TRACE!("(%p, %p)\n", graphics, pabort);

    if graphics.is_null() {
        return InvalidParameter;
    }

    if !pabort.is_null() {
        FIXME!("Abort callback is not supported.\n");
    }

    return Ok_0;
}
