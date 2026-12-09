use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut identity_2x2: MATRIX_2X2 = MATRIX_2X2 {
    m11: 1.0f32,
    m12: 0.0f32,
    m21: 0.0f32,
    m22: 1.0f32,
};

static mut library: FT_Library = ::core::ptr::null::<FT_LibraryRec_>() as *mut FT_LibraryRec_;

#[no_mangle]
pub static mut __wine_unix_call_funcs: [unixlib_entry_t; 10] = unsafe {
    [
        Some(process_attach as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(process_detach as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(create_font_object as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(release_font_object as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(get_glyph_outline as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(get_glyph_count as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(get_glyph_advance as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(get_glyph_bbox as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(get_glyph_bitmap as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(
            get_design_glyph_metrics as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS,
        ),
    ]
};

#[no_mangle]
pub static mut __wine_unix_call_wow64_funcs: [unixlib_entry_t; 10] = unsafe {
    [
        Some(process_attach as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(process_detach as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(
            wow64_create_font_object as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS,
        ),
        Some(
            wow64_release_font_object as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS,
        ),
        Some(wow64_get_glyph_outline as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(wow64_get_glyph_count as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(wow64_get_glyph_advance as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(wow64_get_glyph_bbox as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(wow64_get_glyph_bitmap as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS),
        Some(
            wow64_get_design_glyph_metrics
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> NTSTATUS,
        ),
    ]
};

// WINE_DEFAULT_DEBUG_CHANNEL(dwrite)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Version_t {
    pub major: FT_Int,
    pub minor: FT_Int,
    pub patch: FT_Int,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct decompose_context {
    pub outline: *mut dwrite_outline,
    pub figure_started: BOOL,
    pub move_to: BOOL,
    pub origin: FT_Vector,
}

pub type PTR32 = ULONG;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_outline32_tags {
    pub values: PTR32,
    pub count: ULONG,
    pub size: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_outline32_points {
    pub values: PTR32,
    pub count: ULONG,
    pub size: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_outline32 {
    pub tags: dwrite_outline32_tags,
    pub points: dwrite_outline32_points,
}

unsafe extern "C" fn freetype_set_face_size(face: FT_Face, emsize: FT_UInt) -> FT_Size {
    let mut size: FT_Size = core::ptr::null_mut();
    if pFT_New_Size!(face, core::ptr::addr_of_mut!(size)) != 0 {
        return core::ptr::null_mut();
    }
    pFT_Activate_Size!(size);
    if pFT_Set_Pixel_Sizes!(face, emsize, emsize) != 0 {
        pFT_Done_Size!(size);
        return core::ptr::null_mut();
    }
    return size;
}

unsafe extern "C" fn freetype_glyph_has_contours(face: FT_Face) -> BOOL {
    return ((*(*face).glyph).format as ::core::ffi::c_uint == FT_GLYPH_FORMAT_OUTLINE as ::core::ffi::c_uint
        && (*(*face).glyph).outline.n_contours as ::core::ffi::c_int != 0) as BOOL;
}

unsafe extern "C" fn process_attach(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    let mut FT_Version: FT_Version_t = FT_Version_t {
        major: 0,
        minor: 0,
        patch: 0,
    };
    if pFT_Init_FreeType!(&raw mut library) != 0 {
        ERR!("Can't init FreeType library\n");
        return STATUS_UNSUCCESSFUL;
    }
    pFT_Library_Version!(
        library,
        &raw mut FT_Version.major,
        &raw mut FT_Version.minor,
        &raw mut FT_Version.patch,
    );
    TRACE!(
        "FreeType version is %d.%d.%d\n",
        FT_Version.major,
        FT_Version.minor,
        FT_Version.patch
    );
    return STATUS_SUCCESS;
}

unsafe extern "C" fn process_detach(args: *mut core::ffi::c_void) -> NTSTATUS {
    pFT_Done_FreeType!(library);
    return STATUS_SUCCESS;
}

pub unsafe extern "C" fn create_font_object(args: *mut core::ffi::c_void) -> NTSTATUS {
    let params: *mut create_font_object_params = args as *mut create_font_object_params;
    let mut face: FT_Face = core::ptr::null_mut();
    let mut fterror: FT_Error;

    fterror = pFT_New_Memory_Face!(
        library,
        (*params).data as *const FT_Byte,
        (*params).size as FT_Long,
        (*params).index as FT_Long,
        core::ptr::addr_of_mut!(face),
    );
    if fterror != (FT_Err_Ok as FT_Error) {
        WARN!("Failed to create a face object, error %d.\n", fterror);
        return STATUS_UNSUCCESSFUL;
    }

    *(*params).object = face as ULONG_PTR as UINT64;

    return STATUS_SUCCESS;
}

pub unsafe extern "C" fn release_font_object(args: *mut core::ffi::c_void) -> NTSTATUS {
    let params: *mut release_font_object_params = args as *mut release_font_object_params;
    pFT_Done_Face!(FaceFromObject!((*params).object));
    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_design_glyph_metrics(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    let params: *mut get_design_glyph_metrics_params = args as *mut get_design_glyph_metrics_params;
    let face: FT_Face = FaceFromObject!((*params).object);
    let mut size: FT_Size = ::core::ptr::null_mut::<FT_SizeRec_>();

    size = freetype_set_face_size(face, (*params).upem as FT_UInt);
    if size.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    if pFT_Load_Glyph!(
        face,
        (*params).glyph as FT_UInt,
        FT_LOAD_NO_SCALE as FT_Int32,
    ) == 0
    {
        let metrics: *mut FT_Glyph_Metrics = core::ptr::addr_of_mut!((*(*face).glyph).metrics);

        (*(*params).metrics).leftSideBearing = (*metrics).horiBearingX as INT32;
        (*(*params).metrics).advanceWidth = (*metrics).horiAdvance as UINT32;
        (*(*params).metrics).rightSideBearing =
            ((*metrics).horiAdvance - (*metrics).horiBearingX - (*metrics).width) as INT32;

        (*(*params).metrics).advanceHeight = (*metrics).vertAdvance as UINT32;
        (*(*params).metrics).verticalOriginY = (*params).ascent as INT32;
        (*(*params).metrics).topSideBearing = ((*params).ascent as ::core::ffi::c_ulong)
            .wrapping_sub((*metrics).horiBearingY as ::core::ffi::c_ulong)
            as INT32;
        (*(*params).metrics).bottomSideBearing = ((*metrics).vertAdvance
            - (*metrics).height
            - (*(*params).metrics).topSideBearing as FT_Pos)
            as INT32;

        /* Adjust in case of bold simulation, glyphs without contours are ignored. */
        if (*params).simulations & DWRITE_FONT_SIMULATIONS_BOLD as ::core::ffi::c_uint != 0
            && freetype_glyph_has_contours(face) != 0
        {
            if (*(*params).metrics).advanceWidth != 0 {
                (*(*params).metrics).advanceWidth =
                    ((*(*params).metrics).advanceWidth as ::core::ffi::c_uint).wrapping_add(
                        (*params)
                            .upem
                            .wrapping_add(49 as ::core::ffi::c_uint)
                            .wrapping_div(50 as ::core::ffi::c_uint),
                    ) as UINT32;
            }
        }
    }

    pFT_Done_Size!(size);

    return STATUS_SUCCESS;
}

unsafe extern "C" fn ft_vector_to_d2d_point(v: *const FT_Vector, p: *mut D2D1_POINT_2F) {
    (*p).x = (*v).x as f32 / 64.0f32;
    (*p).y = (*v).y as f32 / 64.0f32;
}

unsafe extern "C" fn dwrite_outline_push_tag(
    mut outline: *mut dwrite_outline,
    mut tag: ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    if (*outline).tags.size < (*outline).tags.count.wrapping_add(1 as size_t) {
        return 1 as ::core::ffi::c_int;
    }
    let fresh17 = (*outline).tags.count;
    (*outline).tags.count = (*outline).tags.count.wrapping_add(1);
    *(*outline).tags.values.offset(fresh17 as isize) = tag;
    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn dwrite_outline_push_points(
    outline: *mut dwrite_outline,
    points: *const D2D1_POINT_2F,
    count: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if (*outline).points.size < (*outline).points.count.wrapping_add(count as _) {
        return 1 as ::core::ffi::c_int;
    }
    memcpy(
        (*outline)
            .points
            .values
            .offset((*outline).points.count as isize) as *mut D2D1_POINT_2F
            as *mut ::core::ffi::c_void,
        points as *const ::core::ffi::c_void,
        (::core::mem::size_of::<D2D1_POINT_2F>()).wrapping_mul(count as usize),
    );
    (*outline).points.count = (*outline).points.count.wrapping_add(count as _);
    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn decompose_beginfigure(ctxt: *mut decompose_context) -> ::core::ffi::c_int {
    let mut point: D2D1_POINT_2F = core::mem::zeroed();
    let mut ret: ::core::ffi::c_int = 0;

    if (*ctxt).move_to == 0 {
        return 0;
    }

    ft_vector_to_d2d_point(core::ptr::addr_of_mut!((*ctxt).origin), core::ptr::addr_of_mut!(point));
    ret = dwrite_outline_push_tag((*ctxt).outline, (OUTLINE_BEGIN_FIGURE) as u8);
    if ret != 0 {
        return ret;
    }
    ret = dwrite_outline_push_points((*ctxt).outline, core::ptr::addr_of_mut!(point), 1);
    if ret != 0 {
        return ret;
    }

    (*ctxt).figure_started = (TRUE as i32);
    (*ctxt).move_to = (FALSE as i32);

    return 0;
}

unsafe extern "C" fn decompose_move_to(to: *const FT_Vector, user: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let ctxt: *mut decompose_context = user as *mut decompose_context;
    let mut ret: ::core::ffi::c_int = 0;

    if (*ctxt).figure_started != 0 {
        ret = dwrite_outline_push_tag((*ctxt).outline, OUTLINE_END_FIGURE as ::core::ffi::c_uchar);
        if ret != 0 {
            return ret;
        }
        (*ctxt).figure_started = FALSE as BOOL;
    }

    (*ctxt).move_to = TRUE as BOOL;
    (*ctxt).origin = *to;
    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn decompose_line_to(to: *const FT_Vector, user: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let ctxt: *mut decompose_context = user as *mut decompose_context;
    let mut point: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut ret: ::core::ffi::c_int = 0;

    /* Special case for empty contours, in a way freetype returns them. */
    if (*ctxt).move_to != 0
        && memcmp(
            to as *const ::core::ffi::c_void,
            core::ptr::addr_of!((*ctxt).origin) as *const ::core::ffi::c_void,
            core::mem::size_of::<FT_Vector>(),
        ) == 0
    {
        return 0;
    }

    ft_vector_to_d2d_point(to, core::ptr::addr_of_mut!(point));

    ret = decompose_beginfigure(ctxt);
    if ret != 0 {
        return ret;
    }
    ret = dwrite_outline_push_points((*ctxt).outline, core::ptr::addr_of_mut!(point), 1);
    if ret != 0 {
        return ret;
    }
    ret = dwrite_outline_push_tag((*ctxt).outline, (OUTLINE_LINE) as u8);
    if ret != 0 {
        return ret;
    }

    (*ctxt).origin = *to;
    return 0;
}

unsafe extern "C" fn decompose_conic_to(control: *const FT_Vector, to: *const FT_Vector, user: *mut core::ffi::c_void) -> core::ffi::c_int {
    let ctxt: *mut decompose_context = user as *mut decompose_context;
    let mut points: [D2D1_POINT_2F; 3] = core::mem::zeroed();
    let mut cubic: [FT_Vector; 3] = core::mem::zeroed();
    let mut ret: core::ffi::c_int = 0;

    ret = decompose_beginfigure(ctxt);
    if ret != 0 {
        return ret;
    }

    /* convert from quadratic to cubic */

    /*
       The parametric eqn for a cubic Bezier is, from PLRM:
       r(t) = at^3 + bt^2 + ct + r0
       with the control points:
       r1 = r0 + c/3
       r2 = r1 + (c + b)/3
       r3 = r0 + c + b + a

       A quadratic Bezier has the form:
       p(t) = (1-t)^2 p0 + 2(1-t)t p1 + t^2 p2

       So equating powers of t leads to:
       r1 = 2/3 p1 + 1/3 p0
       r2 = 2/3 p1 + 1/3 p2
       and of course r0 = p0, r3 = p2
    */

    /* r1 = 1/3 p0 + 2/3 p1
       r2 = 1/3 p2 + 2/3 p1 */
    cubic[0 as usize].x = (2 * (*control).x + 1) / 3;
    cubic[0 as usize].y = (2 * (*control).y + 1) / 3;
    cubic[1 as usize] = cubic[0 as usize];
    cubic[0 as usize].x += ((*ctxt).origin.x + 1) / 3;
    cubic[0 as usize].y += ((*ctxt).origin.y + 1) / 3;
    cubic[1 as usize].x += ((*to).x + 1) / 3;
    cubic[1 as usize].y += ((*to).y + 1) / 3;
    cubic[2 as usize] = *to;

    ft_vector_to_d2d_point(
        core::ptr::addr_of_mut!(cubic) as *mut FT_Vector,
        core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F,
    );
    ft_vector_to_d2d_point(
        (core::ptr::addr_of_mut!(cubic) as *mut FT_Vector).add(1 as usize),
        (core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F).add(1 as usize),
    );
    ft_vector_to_d2d_point(
        (core::ptr::addr_of_mut!(cubic) as *mut FT_Vector).add(2 as usize),
        (core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F).add(2 as usize),
    );
    ret = dwrite_outline_push_points(
        (*ctxt).outline,
        core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F,
        3,
    );
    if ret != 0 {
        return ret;
    }
    ret = dwrite_outline_push_tag(
        (*ctxt).outline,
        (OUTLINE_BEZIER) as u8,
    );
    if ret != 0 {
        return ret;
    }
    (*ctxt).origin = *to;
    return 0;
}

unsafe extern "C" fn decompose_cubic_to(
    control1: *const FT_Vector,
    control2: *const FT_Vector,
    to: *const FT_Vector,
    user: *mut core::ffi::c_void,
) -> core::ffi::c_int {
    let ctxt: *mut decompose_context = user as *mut decompose_context;
    let mut points: [D2D1_POINT_2F; 3] = core::mem::zeroed();
    let mut ret: core::ffi::c_int;

    ret = decompose_beginfigure(ctxt);
    if ret != 0 {
        return ret;
    }

    ft_vector_to_d2d_point(control1, core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F);
    ft_vector_to_d2d_point(control2, (core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F).add(1));
    ft_vector_to_d2d_point(to, (core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F).add(2));
    (*ctxt).origin = *to;

    ret = dwrite_outline_push_points((*ctxt).outline, core::ptr::addr_of_mut!(points) as *mut D2D1_POINT_2F, 3);
    if ret != 0 {
        return ret;
    }
    ret = dwrite_outline_push_tag((*ctxt).outline, OUTLINE_BEZIER as core::ffi::c_uchar);
    if ret != 0 {
        return ret;
    }

    return 0;
}

unsafe extern "C" fn decompose_outline(ft_outline: *mut FT_Outline, outline: *mut dwrite_outline) -> ::core::ffi::c_int {
    static decompose_funcs: FT_Outline_Funcs = FT_Outline_Funcs {
        move_to: Some(decompose_move_to),
        line_to: Some(decompose_line_to),
        conic_to: Some(decompose_conic_to),
        cubic_to: Some(decompose_cubic_to),
        shift: 0,
        delta: 0,
    };
    let mut context: decompose_context = decompose_context {
        outline: core::ptr::null_mut::<dwrite_outline>(),
        figure_started: 0,
        move_to: 0,
        origin: FT_Vector { x: 0, y: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0;

    context.outline = outline;

    ret = pFT_Outline_Decompose!(ft_outline, &decompose_funcs, &mut context as *mut decompose_context as *mut ::core::ffi::c_void);

    if ret == 0 && context.figure_started != 0 {
        ret = dwrite_outline_push_tag(outline, (OUTLINE_END_FIGURE) as u8);
    }

    return ret;
}

unsafe extern "C" fn embolden_glyph_outline(outline: *mut FT_Outline, emsize: FLOAT) {
    let strength: FT_Pos;
    strength = pFT_MulDiv!(
        emsize as FT_Long,
        (1 << 6) as FT_Long,
        24 as FT_Long,
    ) as FT_Pos;
    pFT_Outline_EmboldenXY!(outline, strength, 0 as FT_Pos);
}

unsafe extern "C" fn embolden_glyph(mut glyph: FT_Glyph, mut emsize: FLOAT) {
    let mut outline_glyph: FT_OutlineGlyph = glyph as FT_OutlineGlyph;
    if (*glyph).format as ::core::ffi::c_uint
        != FT_GLYPH_FORMAT_OUTLINE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    embolden_glyph_outline(core::ptr::addr_of_mut!((*outline_glyph).outline), emsize);
}

pub unsafe extern "C" fn get_glyph_outline(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    let params: *mut get_glyph_outline_params = args as *mut get_glyph_outline_params;
    let face: FT_Face = (*params).object as FT_Face;
    let mut size: FT_Size = core::ptr::null_mut();

    size = freetype_set_face_size(face, (*params).emsize as FT_UInt);
    if size.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    if pFT_Load_Glyph!(
        face,
        (*params).glyph as FT_UInt,
        FT_LOAD_NO_BITMAP as FT_Int32,
    ) == 0
    {
        let ft_outline: *mut FT_Outline = core::ptr::addr_of_mut!((*(*face).glyph).outline);
        let mut m: FT_Matrix = FT_Matrix {
            xx: 0,
            xy: 0,
            yx: 0,
            yy: 0,
        };

        if !(*(*params).outline).points.values.is_null() {
            if ((*params).simulations & (DWRITE_FONT_SIMULATIONS_BOLD as ::core::ffi::c_uint)) != 0 {
                embolden_glyph_outline(ft_outline, (*params).emsize as FLOAT);
            }

            m.xx = ((1 as ::core::ffi::c_int)
                << (16 as ::core::ffi::c_int)) as FT_Fixed;
            m.xy = (if ((*params).simulations
                & (DWRITE_FONT_SIMULATIONS_OBLIQUE as ::core::ffi::c_uint))
                != 0
            {
                (((1 as ::core::ffi::c_int)
                    << (16 as ::core::ffi::c_int))
                    / (3 as ::core::ffi::c_int))
            } else {
                0 as ::core::ffi::c_int
            }) as FT_Fixed;
            m.yx = 0 as FT_Fixed;
            m.yy = -((1 as ::core::ffi::c_int)
                << (16 as ::core::ffi::c_int)) as FT_Fixed; /* flip Y axis */

            pFT_Outline_Transform!(ft_outline, core::ptr::addr_of_mut!(m));

            decompose_outline(ft_outline, (*params).outline);
        } else {
            /* Intentionally overestimate numbers to keep it simple. */
            (*(*params).outline).points.count = (((*ft_outline).n_points as ::core::ffi::c_int)
                * (3 as ::core::ffi::c_int))
                as size_t;
            (*(*params).outline).tags.count = (((*ft_outline).n_points as ::core::ffi::c_int)
                + ((*ft_outline).n_contours as ::core::ffi::c_int
                    * (2 as ::core::ffi::c_int)))
                as size_t;
        }
    }

    pFT_Done_Size!(size);

    return STATUS_SUCCESS;
}

pub unsafe extern "C" fn get_glyph_count(args: *mut core::ffi::c_void) -> NTSTATUS {
    let params: *mut get_glyph_count_params = args as *mut get_glyph_count_params;
    let face: FT_Face = FaceFromObject!((*params).object);

    *(*params).count = if !face.is_null() {
        (*face).num_glyphs as u32
    } else {
        0
    };

    return STATUS_SUCCESS;
}

unsafe extern "C" fn ft_matrix_from_matrix_2x2(m: *const MATRIX_2X2, ft_matrix: *mut FT_Matrix) {
    (*ft_matrix).xx = ((*m).m11 * 0x10000 as f32) as FT_Fixed;
    (*ft_matrix).xy = ((-(*m).m21) * 0x10000 as f32) as FT_Fixed;
    (*ft_matrix).yx = ((-(*m).m12) * 0x10000 as f32) as FT_Fixed;
    (*ft_matrix).yy = ((*m).m22 * 0x10000 as f32) as FT_Fixed;
}

unsafe extern "C" fn get_glyph_transform(simulations: u32, m: *const MATRIX_2X2, ret: *mut FT_Matrix) -> BOOL {
    let mut ftm: FT_Matrix = FT_Matrix { xx: 0, xy: 0, yx: 0, yy: 0 };

    (*ret).xx = (1 << 16) as FT_Fixed;
    (*ret).xy = 0 as FT_Fixed;
    (*ret).yx = 0 as FT_Fixed;
    (*ret).yy = (1 << 16) as FT_Fixed;

    /* Some fonts provide mostly bitmaps and very few outlines, for example for .notdef.
       Disable transform if that's the case. */
    if memcmp(
        m as *const ::core::ffi::c_void,
        core::ptr::addr_of!(identity_2x2) as *const ::core::ffi::c_void,
        core::mem::size_of::<MATRIX_2X2>() as size_t,
    ) == 0
        && simulations == 0
    {
        return (FALSE) as BOOL;
    }

    if (simulations & (DWRITE_FONT_SIMULATIONS_OBLIQUE as u32)) != 0 {
        ftm.xx = (1 << 16) as FT_Fixed;
        ftm.xy = ((1 << 16) / 3) as FT_Fixed;
        ftm.yx = 0 as FT_Fixed;
        ftm.yy = (1 << 16) as FT_Fixed;
        pFT_Matrix_Multiply!(core::ptr::addr_of_mut!(ftm), ret);
    }

    ft_matrix_from_matrix_2x2(m, core::ptr::addr_of_mut!(ftm));
    pFT_Matrix_Multiply!(core::ptr::addr_of_mut!(ftm), ret);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_glyph_bbox(args: *mut core::ffi::c_void) -> NTSTATUS {
    let params: *mut get_glyph_bbox_params = args as *mut get_glyph_bbox_params;
    let face: FT_Face = FaceFromObject!((*params).object) as FT_Face;
    let mut glyph: FT_Glyph = core::ptr::null_mut();
    let mut bbox: FT_BBox = FT_BBox_ {
        xMin: 0,
        yMin: 0,
        xMax: 0,
        yMax: 0,
    };
    let mut needs_transform: BOOL = 0;
    let mut m: FT_Matrix = FT_Matrix_ {
        xx: 0,
        xy: 0,
        yx: 0,
        yy: 0,
    };
    let mut size: FT_Size = core::ptr::null_mut();

    SetRectEmpty((*params).bbox as LPRECT);

    size = freetype_set_face_size(face, (*params).emsize as FT_UInt);
    if size.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    needs_transform = (((FT_IS_SCALABLE!(face) != 0)
        && get_glyph_transform((*params).simulations, &raw mut (*params).m, &raw mut m) != 0)
        as core::ffi::c_int) as BOOL;

    if pFT_Load_Glyph!(
        face,
        (*params).glyph as FT_UInt,
        (if needs_transform != 0 {
            FT_LOAD_NO_BITMAP
        } else {
            0
        }) as FT_Int32,
    ) != 0
    {
        WARN!("Failed to load glyph %u.\n", (*params).glyph);
        pFT_Done_Size!(size);
        return STATUS_UNSUCCESSFUL;
    }

    pFT_Get_Glyph!((*face).glyph, &raw mut glyph);
    if needs_transform != 0 {
        if (*params).simulations & (DWRITE_FONT_SIMULATIONS_BOLD as core::ffi::c_uint) != 0 {
            embolden_glyph(glyph, (*params).emsize as FLOAT);
        }

        /* Includes oblique and user transform. */
        pFT_Glyph_Transform!(glyph, &raw mut m, core::ptr::null_mut());
    }

    pFT_Glyph_Get_CBox!(glyph, FT_GLYPH_BBOX_PIXELS as FT_UInt, &raw mut bbox);
    pFT_Done_Glyph!(glyph);
    pFT_Done_Size!(size);

    /* flip Y axis */
    SetRect(
        (*params).bbox as LPRECT,
        bbox.xMin as core::ffi::c_int,
        -bbox.yMax as core::ffi::c_int,
        bbox.xMax as core::ffi::c_int,
        -bbox.yMin as core::ffi::c_int,
    );

    return STATUS_SUCCESS;
}

unsafe extern "C" fn freetype_get_aliased_glyph_bitmap(
    params: *mut get_glyph_bitmap_params,
    glyph: FT_Glyph,
) -> NTSTATUS {
    let bbox: *const RECT = core::ptr::addr_of_mut!((*params).bbox);
    let width: core::ffi::c_int = ((*bbox).right - (*bbox).left) as core::ffi::c_int;
    let height: core::ffi::c_int = ((*bbox).bottom - (*bbox).top) as core::ffi::c_int;

    *(*params).is_1bpp = 1 as core::ffi::c_uint;

    if (*glyph).format as core::ffi::c_uint == FT_GLYPH_FORMAT_OUTLINE as core::ffi::c_uint {
        let outline: FT_OutlineGlyph = glyph as FT_OutlineGlyph;
        let src: *const FT_Outline = core::ptr::addr_of_mut!((*outline).outline);
        let mut ft_bitmap: FT_Bitmap = FT_Bitmap_ {
            rows: 0,
            width: 0,
            pitch: 0,
            buffer: core::ptr::null_mut::<core::ffi::c_uchar>(),
            num_grays: 0,
            pixel_mode: 0,
            palette_mode: 0,
            palette: core::ptr::null_mut::<core::ffi::c_void>(),
        };
        let mut copy: FT_Outline = FT_Outline_ {
            n_contours: 0,
            n_points: 0,
            points: core::ptr::null_mut::<FT_Vector>(),
            tags: core::ptr::null_mut::<core::ffi::c_uchar>(),
            contours: core::ptr::null_mut::<core::ffi::c_ushort>(),
            flags: 0,
        };

        ft_bitmap.width = width as core::ffi::c_uint;
        ft_bitmap.rows = height as core::ffi::c_uint;
        ft_bitmap.pitch = (*params).pitch;
        ft_bitmap.pixel_mode = FT_PIXEL_MODE_MONO as core::ffi::c_uchar;
        ft_bitmap.buffer = (*params).bitmap as *mut core::ffi::c_uchar;

        /* Note: FreeType will only set 'black' bits for us. */
        if pFT_Outline_New!(
            library,
            (*src).n_points as FT_UInt,
            (*src).n_contours as FT_Int,
            core::ptr::addr_of_mut!(copy),
        ) == 0 as core::ffi::c_int
        {
            pFT_Outline_Copy!(src, core::ptr::addr_of_mut!(copy));
            pFT_Outline_Translate!(
                core::ptr::addr_of_mut!(copy),
                -((*bbox).left as FT_Pos) << 6 as core::ffi::c_int,
                ((*bbox).bottom as FT_Pos) << 6 as core::ffi::c_int,
            );
            pFT_Outline_Get_Bitmap!(
                library,
                core::ptr::addr_of_mut!(copy),
                core::ptr::addr_of_mut!(ft_bitmap),
            );
            pFT_Outline_Done!(library, core::ptr::addr_of_mut!(copy));
        }
    } else if (*glyph).format as core::ffi::c_uint == FT_GLYPH_FORMAT_BITMAP as core::ffi::c_uint {
        let ft_bitmap_0: *mut FT_Bitmap = core::ptr::addr_of_mut!((*(glyph as FT_BitmapGlyph)).bitmap);
        let mut src_0: *mut BYTE = (*ft_bitmap_0).buffer as *mut BYTE;
        let mut dst: *mut BYTE = (*params).bitmap;
        let mut w: core::ffi::c_int = min!(
            (*params).pitch as core::ffi::c_int,
            ((*ft_bitmap_0).width.wrapping_add(7 as core::ffi::c_uint)
                >> 3 as core::ffi::c_int) as core::ffi::c_int,
        );
        let mut h: core::ffi::c_int = min!(
            height,
            (*ft_bitmap_0).rows as core::ffi::c_int,
        );

        while h != 0 {
            h = h - 1;
            memcpy(
                dst as *mut core::ffi::c_void,
                src_0 as *const core::ffi::c_void,
                w as usize,
            );
            src_0 = src_0.offset((*ft_bitmap_0).pitch as isize);
            dst = dst.offset((*params).pitch as isize);
        }
    } else {
        FIXME!("format %x not handled\n", (*glyph).format);
    }

    return STATUS_SUCCESS;
}

unsafe extern "C" fn freetype_get_aa_glyph_bitmap(params: *mut get_glyph_bitmap_params, glyph: FT_Glyph) -> NTSTATUS {
    let bbox: *const RECT = &raw mut (*params).bbox;
    let width: ::core::ffi::c_int = ((*bbox).right - (*bbox).left) as ::core::ffi::c_int;
    let height: ::core::ffi::c_int = ((*bbox).bottom - (*bbox).top) as ::core::ffi::c_int;

    *(*params).is_1bpp = 0;

    if (*glyph).format as ::core::ffi::c_uint == FT_GLYPH_FORMAT_OUTLINE as ::core::ffi::c_uint {
        let outline: FT_OutlineGlyph = glyph as FT_OutlineGlyph;
        let src: *const FT_Outline = &raw mut (*outline).outline;
        let mut ft_bitmap: FT_Bitmap = core::mem::zeroed();
        let mut copy: FT_Outline = core::mem::zeroed();

        ft_bitmap.width = width as ::core::ffi::c_uint;
        ft_bitmap.rows = height as ::core::ffi::c_uint;
        ft_bitmap.pitch = (*params).pitch;
        ft_bitmap.pixel_mode = FT_PIXEL_MODE_GRAY as ::core::ffi::c_uchar;
        ft_bitmap.buffer = (*params).bitmap as *mut ::core::ffi::c_uchar;

        /* Note: FreeType will only set 'black' bits for us. */
        if pFT_Outline_New!(
            library,
            (*src).n_points as FT_UInt,
            (*src).n_contours as FT_Int,
            &raw mut copy,
        ) == 0 as ::core::ffi::c_int
        {
            pFT_Outline_Copy!(src, &raw mut copy);
            pFT_Outline_Translate!(
                &raw mut copy,
                -((*bbox).left as FT_Pos) << 6,
                ((*bbox).bottom as FT_Pos) << 6,
            );
            pFT_Outline_Get_Bitmap!(library, &raw mut copy, &raw mut ft_bitmap);
            pFT_Outline_Done!(library, &raw mut copy);
        }
    } else if (*glyph).format as ::core::ffi::c_uint == FT_GLYPH_FORMAT_BITMAP as ::core::ffi::c_uint {
        let ft_bitmap: *mut FT_Bitmap = &raw mut (*(glyph as FT_BitmapGlyph)).bitmap;
        let mut src: *mut BYTE = (*ft_bitmap).buffer as *mut BYTE;
        let mut dst: *mut BYTE = (*params).bitmap;
        let w: ::core::ffi::c_int = min!(
            (*params).pitch as ::core::ffi::c_uint,
            ((*ft_bitmap).width.wrapping_add(7 as ::core::ffi::c_uint))
                >> 3 as ::core::ffi::c_uint,
        ) as ::core::ffi::c_int;
        let h: ::core::ffi::c_int = min!(height as ::core::ffi::c_uint, (*ft_bitmap).rows) as ::core::ffi::c_int;

        let mut h = h;
        loop {
            let fresh = h;
            h = h - 1;
            if !(fresh != 0) {
                break;
            }
            memcpy(
                dst as *mut ::core::ffi::c_void,
                src as *const ::core::ffi::c_void,
                w as usize,
            );
            src = src.offset((*ft_bitmap).pitch as isize);
            dst = dst.offset((*params).pitch as isize);
        }

        *(*params).is_1bpp = 1;
    } else {
        FIXME!("format %x not handled\n", (*glyph).format);
        return STATUS_NOT_IMPLEMENTED;
    }

    return STATUS_SUCCESS;
}

pub unsafe extern "C" fn get_glyph_bitmap(args: *mut core::ffi::c_void) -> NTSTATUS {
    let params: *mut get_glyph_bitmap_params = args as *mut get_glyph_bitmap_params;
    let face: FT_Face = FaceFromObject!((*params).object) as FT_Face;
    let mut needs_transform: BOOL;
    let mut ret: BOOL = FALSE as BOOL;
    let mut glyph: FT_Glyph = core::ptr::null_mut();
    let mut size: FT_Size;
    let mut m: FT_Matrix = core::mem::zeroed();

    *(*params).is_1bpp = 0 as _;

    size = freetype_set_face_size(face, (*params).emsize as FT_UInt);
    if size.is_null() {
        return STATUS_UNSUCCESSFUL as NTSTATUS;
    }

    needs_transform = (FT_IS_SCALABLE!(face) != 0
        && get_glyph_transform(
            (*params).simulations,
            core::ptr::addr_of_mut!((*params).m),
            core::ptr::addr_of_mut!(m),
        ) != 0) as BOOL;

    if pFT_Load_Glyph!(
        face,
        (*params).glyph as FT_UInt,
        (if needs_transform != 0 {
            FT_LOAD_NO_BITMAP
        } else {
            0
        }) as FT_Int32,
    ) == 0
    {
        pFT_Get_Glyph!((*face).glyph, core::ptr::addr_of_mut!(glyph));

        if needs_transform != 0 {
            if ((*params).simulations & (DWRITE_FONT_SIMULATIONS_BOLD as ::core::ffi::c_uint)) != 0 {
                embolden_glyph(glyph, (*params).emsize as FLOAT);
            }

            /* Includes oblique and user transform. */
            pFT_Glyph_Transform!(glyph, core::ptr::addr_of_mut!(m), core::ptr::null::<FT_Vector>() as *mut FT_Vector);
        }

        if (*params).mode == (DWRITE_RENDERING_MODE1_ALIASED as ::core::ffi::c_uint) {
            ret = freetype_get_aliased_glyph_bitmap(params, glyph) as BOOL;
        } else {
            ret = freetype_get_aa_glyph_bitmap(params, glyph) as BOOL;
        }

        pFT_Done_Glyph!(glyph);
    }

    pFT_Done_Size!(size);

    return ret as NTSTATUS;
}

unsafe extern "C" fn get_glyph_advance(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    let params: *mut get_glyph_advance_params = args as *mut get_glyph_advance_params;
    let face: FT_Face = FaceFromObject!((*params).object);
    let mut size: FT_Size = core::ptr::null_mut();

    *(*params).advance = 0;
    *(*params).has_contours = FALSE;

    size = freetype_set_face_size(face, (*params).emsize as FT_UInt);
    if size.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    if pFT_Load_Glyph!(
        face,
        (*params).glyph,
        if (*params).mode == DWRITE_MEASURING_MODE_NATURAL {
            (FT_LOAD_NO_HINTING as i32)
        } else {
            0
        },
    ) == 0
    {
        *(*params).advance = (*(*face).glyph).advance.x >> 6;
        *(*params).has_contours = (freetype_glyph_has_contours(face)) as u32;
    }

    pFT_Done_Size!(size);

    return STATUS_SUCCESS;
}

unsafe extern "C" fn wow64_create_font_object(args: *mut core::ffi::c_void) -> NTSTATUS {
    #[repr(C)]
    struct C2RustUnnamed_28 {
        data: u32,
        size: UINT64,
        index: u32,
        object: u32,
    }
    let params32: *const C2RustUnnamed_28 = args as *const C2RustUnnamed_28;
    let mut params: create_font_object_params = create_font_object_params {
        data: ULongToPtr!((*params32).data as ::core::ffi::c_ulong),
        size: (*params32).size,
        index: (*params32).index as ::core::ffi::c_uint,
        object: ULongToPtr!((*params32).object as ::core::ffi::c_ulong) as *mut UINT64,
    };
    return create_font_object(core::ptr::addr_of_mut!(params) as *mut core::ffi::c_void);
}

unsafe extern "C" fn wow64_release_font_object(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    let params32: *const UINT64 = args as *const UINT64;
    let mut params: release_font_object_params = release_font_object_params {
        object: (*params32),
    };
    return release_font_object(core::ptr::addr_of_mut!(params) as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn wow64_get_glyph_outline(args: *mut core::ffi::c_void) -> NTSTATUS {
    // freetype.c wow64_get_glyph_outline: the anonymous 32-bit parameter block.
    #[repr(C)]
    struct C2RustUnnamed_26 {
        object: UINT64,
        simulations: ULONG,
        glyph: ULONG,
        emsize: f32,
        outline: ULONG, // PTR32
    }
    let params32: *const C2RustUnnamed_26 = args as *const C2RustUnnamed_26;
    let outline32: *mut dwrite_outline32 =
        ULongToPtr!((*params32).outline) as *mut dwrite_outline32;
    let mut outline: dwrite_outline = dwrite_outline {
        tags: dwrite_outline__bindgen_ty_1 { values: ULongToPtr!((*outline32).tags.values) as *mut core::ffi::c_uchar,
            count: (*outline32).tags.count as size_t,
            size: (*outline32).tags.size as size_t,
        },
        points: dwrite_outline__bindgen_ty_2 { values: ULongToPtr!((*outline32).points.values) as *mut D2D1_POINT_2F,
            count: (*outline32).points.count as size_t,
            size: (*outline32).points.size as size_t,
        },
    };
    let mut params: get_glyph_outline_params = get_glyph_outline_params {
        object: (*params32).object,
        simulations: (*params32).simulations as core::ffi::c_uint,
        glyph: (*params32).glyph as core::ffi::c_uint,
        emsize: (*params32).emsize,
        outline: core::ptr::addr_of_mut!(outline),
    };
    let mut status: NTSTATUS = 0;
    status = get_glyph_outline(core::ptr::addr_of_mut!(params) as *mut core::ffi::c_void);
    (*outline32).points.count = outline.points.count as ULONG;
    (*outline32).tags.count = outline.tags.count as ULONG;
    return status;
}

unsafe extern "C" fn wow64_get_glyph_count(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    // freetype.c wow64_get_glyph_count: the anonymous 32-bit parameter block.
    #[repr(C)]
    struct C2RustUnnamed_23 {
        object: UINT64,
        count: ULONG, // PTR32
    }
    let params32: *const C2RustUnnamed_23 = args as *const C2RustUnnamed_23;
    let mut params: get_glyph_count_params = get_glyph_count_params {
        object: (*params32).object,
        count: ULongToPtr!((*params32).count as ::core::ffi::c_ulong) as *mut ::core::ffi::c_uint,
    };
    return get_glyph_count(core::ptr::addr_of_mut!(params) as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn wow64_get_glyph_advance(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    #[repr(C)]
    struct Params32 {
        object: u64,
        glyph: u32,
        mode: u32,
        emsize: f32,
        advance: u32,
        has_contours: u32,
    }
    let params32: *const Params32 = args as *const Params32;
    let mut params: get_glyph_advance_params = get_glyph_advance_params {
        object: (*params32).object,
        glyph: (*params32).glyph as ::core::ffi::c_uint,
        mode: (*params32).mode as ::core::ffi::c_uint,
        emsize: (*params32).emsize,
        advance: ULongToPtr!((*params32).advance as ::core::ffi::c_ulong) as *mut ::core::ffi::c_int,
        has_contours: ULongToPtr!((*params32).has_contours as ::core::ffi::c_ulong)
            as *mut ::core::ffi::c_uint,
    };
    return get_glyph_advance(core::ptr::addr_of_mut!(params) as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn wow64_get_glyph_bbox(args: *mut ::core::ffi::c_void) -> NTSTATUS {
    // freetype.c wow64_get_glyph_bbox: the anonymous 32-bit parameter block.
    #[repr(C)]
    struct C2RustUnnamed_21 {
        object: UINT64,
        simulations: ULONG,
        glyph: ULONG,
        emsize: f32,
        m: MATRIX_2X2,
        bbox: ULONG, // PTR32
    }
    let params32: *const C2RustUnnamed_21 = args as *const C2RustUnnamed_21;
    let mut params: get_glyph_bbox_params = get_glyph_bbox_params {
        object: (*params32).object,
        simulations: (*params32).simulations as ::core::ffi::c_uint,
        glyph: (*params32).glyph as ::core::ffi::c_uint,
        emsize: (*params32).emsize,
        m: (*params32).m,
        bbox: ULongToPtr!((*params32).bbox as ::core::ffi::c_ulong) as *mut RECT,
    };
    return get_glyph_bbox(core::ptr::addr_of_mut!(params) as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn wow64_get_glyph_bitmap(args: *mut core::ffi::c_void) -> NTSTATUS {
    #[repr(C)]
    struct Params32 {
        object: UINT64,
        simulations: ULONG,
        glyph: ULONG,
        mode: ULONG,
        emsize: f32,
        m: MATRIX_2X2,
        bbox: RECT,
        pitch: i32,
        bitmap: PTR32,
        is_1bpp: PTR32,
    }
    let params32: *const Params32 = args as *const Params32;
    let mut params: get_glyph_bitmap_params = get_glyph_bitmap_params {
        object: (*params32).object,
        simulations: (*params32).simulations,
        glyph: (*params32).glyph,
        mode: (*params32).mode,
        emsize: (*params32).emsize,
        m: (*params32).m,
        bbox: (*params32).bbox,
        pitch: (*params32).pitch,
        bitmap: ULongToPtr!((*params32).bitmap) as *mut BYTE,
        is_1bpp: ULongToPtr!((*params32).is_1bpp) as *mut ULONG,
    };
    return get_glyph_bitmap(&mut params as *mut get_glyph_bitmap_params as *mut core::ffi::c_void);
}

unsafe extern "C" fn wow64_get_design_glyph_metrics(args: *mut core::ffi::c_void) -> NTSTATUS {
    #[repr(C)]
    struct Params32 {
        object: UINT64,
        simulations: u32,
        glyph: u32,
        upem: u32,
        ascent: u32,
        metrics: u32,
    }
    let params32: *const Params32 = args as *const Params32;
    let mut params: get_design_glyph_metrics_params = get_design_glyph_metrics_params {
        object: (*params32).object,
        simulations: (*params32).simulations as core::ffi::c_uint,
        glyph: (*params32).glyph as core::ffi::c_uint,
        upem: (*params32).upem as core::ffi::c_uint,
        ascent: (*params32).ascent as core::ffi::c_uint,
        metrics: ULongToPtr!((*params32).metrics as core::ffi::c_ulong) as *mut DWRITE_GLYPH_METRICS,
    };
    return get_design_glyph_metrics(core::ptr::addr_of_mut!(params) as *mut core::ffi::c_void);
}
