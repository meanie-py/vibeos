use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d2d_bitmap_render_target_ops: d2d_device_context_ops = d2d_device_context_ops {
    device_context_present: None,
};

// __WINE_DBCL_TRACE
const __WINE_DBCL_TRACE: u32 = 3;

unsafe extern "C" fn impl_from_ID2D1BitmapRenderTarget(
    mut iface: *mut ID2D1BitmapRenderTarget,
) -> *mut d2d_bitmap_render_target {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_bitmap_render_target, ID2D1BitmapRenderTarget_iface),
    ) as *mut d2d_bitmap_render_target;
}

unsafe extern "system" fn d2d_bitmap_render_target_QueryInterface(iface: *mut ID2D1BitmapRenderTarget, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1BitmapRenderTarget)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RenderTarget)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1BitmapRenderTarget_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    return IUnknown_QueryInterface((*render_target).dxgi_inner, iid, out);
}

unsafe extern "system" fn d2d_bitmap_render_target_AddRef(iface: *mut ID2D1BitmapRenderTarget) -> ULONG {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    return refcount;
}

unsafe extern "system" fn d2d_bitmap_render_target_Release(iface: *mut ID2D1BitmapRenderTarget) -> ULONG {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        IUnknown_Release((*render_target).dxgi_inner);
        if !(*render_target).bitmap.is_null() {
            ID2D1Bitmap_Release((*render_target).bitmap);
        }
        free(render_target as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_bitmap_render_target_GetFactory(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut factory: *mut *mut ID2D1Factory,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    ID2D1RenderTarget_GetFactory((*render_target).dxgi_target, factory);
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateBitmap(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut size: D2D1_SIZE_U,
    mut src_data: *const core::ffi::c_void,
    mut pitch: UINT32,
    mut desc: *const D2D1_BITMAP_PROPERTIES,
    mut bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, size {%u, %u}, src_data %p, pitch %u, desc %p, bitmap %p.\n", iface, size.width, size.height, src_data, pitch, desc, bitmap);
    return ID2D1RenderTarget_CreateBitmap(
        (*render_target).dxgi_target,
        size,
        src_data,
        pitch,
        desc,
        bitmap,
    );
}
unsafe extern "system" fn d2d_bitmap_render_target_CreateBitmapFromWicBitmap(
    iface: *mut ID2D1BitmapRenderTarget,
    bitmap_source: *mut IWICBitmapSource,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    return ID2D1RenderTarget_CreateBitmapFromWicBitmap(
        (*render_target).dxgi_target,
        bitmap_source,
        desc,
        bitmap,
    );
}
unsafe extern "system" fn d2d_bitmap_render_target_CreateSharedBitmap(
    mut iface: *mut ID2D1BitmapRenderTarget,
    iid: *const IID,
    mut data: *mut ::core::ffi::c_void,
    mut desc: *const D2D1_BITMAP_PROPERTIES,
    mut bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, iid %s, data %p, desc %p, bitmap %p.\n", iface, debugstr_guid(iid as *const _GUID), data, desc, bitmap);
    return ID2D1RenderTarget_CreateSharedBitmap(
        (*render_target).dxgi_target,
        iid,
        data,
        desc,
        bitmap,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateBitmapBrush(
    iface: *mut ID2D1BitmapRenderTarget,
    bitmap: *mut ID2D1Bitmap,
    bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1BitmapBrush,
) -> HRESULT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, bitmap %p, bitmap_brush_desc %p, brush_desc %p, brush %p.\n", iface, bitmap, bitmap_brush_desc, brush_desc, brush);
    return ID2D1RenderTarget_CreateBitmapBrush(
        (*render_target).dxgi_target,
        bitmap,
        bitmap_brush_desc,
        brush_desc,
        brush,
    );
}
unsafe extern "system" fn d2d_bitmap_render_target_CreateSolidColorBrush(
    iface: *mut ID2D1BitmapRenderTarget,
    color: *const D2D1_COLOR_F,
    desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1SolidColorBrush,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/directx/wine/d2d1/bitmap_render_target.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"d2d_bitmap_render_target_CreateSolidColorBrush\0" as *const u8
                as *const core::ffi::c_char,
            138 as core::ffi::c_int,
            b"iface %p, color %p, desc %p, brush %p.\n\0" as *const u8
                as *const core::ffi::c_char,
            iface,
            color,
            desc,
            brush,
        );
    }
    return ID2D1RenderTarget_CreateSolidColorBrush(
        (*render_target).dxgi_target,
        color,
        desc,
        brush,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateGradientStopCollection(iface: *mut ID2D1BitmapRenderTarget, stops: *const D2D1_GRADIENT_STOP, stop_count: UINT32, gamma: D2D1_GAMMA, extend_mode: D2D1_EXTEND_MODE, gradient: *mut *mut ID2D1GradientStopCollection) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    return ID2D1RenderTarget_CreateGradientStopCollection((*render_target).dxgi_target, stops, stop_count, gamma, extend_mode, gradient);
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateLinearGradientBrush(
    iface: *mut ID2D1BitmapRenderTarget,
    gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    gradient: *mut ID2D1GradientStopCollection,
    brush: *mut *mut ID2D1LinearGradientBrush,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    return ID2D1RenderTarget_CreateLinearGradientBrush(
        (*render_target).dxgi_target,
        gradient_brush_desc,
        brush_desc,
        gradient,
        brush,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateRadialGradientBrush(
    iface: *mut ID2D1BitmapRenderTarget,
    gradient_brush_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    gradient: *mut ID2D1GradientStopCollection,
    brush: *mut *mut ID2D1RadialGradientBrush,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    TRACE!(
        "iface %p, gradient_brush_desc %p, brush_desc %p, gradient %p, brush %p.\n",
        iface,
        gradient_brush_desc,
        brush_desc,
        gradient,
        brush
    );

    return ID2D1RenderTarget_CreateRadialGradientBrush(
        (*render_target).dxgi_target,
        gradient_brush_desc,
        brush_desc,
        gradient,
        brush,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateCompatibleRenderTarget(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut size: *const D2D1_SIZE_F,
    mut pixel_size: *const D2D1_SIZE_U,
    mut format: *const D2D1_PIXEL_FORMAT,
    mut options: D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS,
    mut render_target: *mut *mut ID2D1BitmapRenderTarget,
) -> HRESULT {
    let mut rt: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    return ID2D1RenderTarget_CreateCompatibleRenderTarget(
        (*rt).dxgi_target,
        size,
        pixel_size,
        format,
        options,
        render_target,
    );
}
unsafe extern "system" fn d2d_bitmap_render_target_CreateLayer(
    iface: *mut ID2D1BitmapRenderTarget,
    size: *const D2D1_SIZE_F,
    layer: *mut *mut ID2D1Layer,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, size %p, layer %p.\n", iface, size, layer);
    return ID2D1RenderTarget_CreateLayer((*render_target).dxgi_target, size, layer);
}

unsafe extern "system" fn d2d_bitmap_render_target_CreateMesh(
    iface: *mut ID2D1BitmapRenderTarget,
    mesh: *mut *mut ID2D1Mesh,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, mesh %p.\n", iface, mesh);
    return ID2D1RenderTarget_CreateMesh((*render_target).dxgi_target, mesh);
}
unsafe extern "system" fn d2d_bitmap_render_target_DrawLine(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut p0: D2D1_POINT_2F,
    mut p1: D2D1_POINT_2F,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: f32,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, p0 %s, p1 %s, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(p0)), debug_d2d_point_2f(core::ptr::addr_of_mut!(p1)), brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawLine(
        (*render_target).dxgi_target,
        p0,
        p1,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawRectangle(
    iface: *mut ID2D1BitmapRenderTarget,
    rect: *const D2D1_RECT_F,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %s, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, debug_d2d_rect_f(rect), brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawRectangle(
        (*render_target).dxgi_target,
        rect,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_FillRectangle(iface: *mut ID2D1BitmapRenderTarget, rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    ID2D1RenderTarget_FillRectangle((*render_target).dxgi_target, rect, brush);
}
unsafe extern "system" fn d2d_bitmap_render_target_DrawRoundedRectangle(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut rect: *const D2D1_ROUNDED_RECT,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: ::core::ffi::c_float,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, rect, brush, stroke_width as ::core::ffi::c_double, stroke_style);
    ID2D1RenderTarget_DrawRoundedRectangle(
        (*render_target).dxgi_target,
        rect,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_FillRoundedRectangle(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut rect: *const D2D1_ROUNDED_RECT,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %p, brush %p.\n", iface, rect, brush);
    ID2D1RenderTarget_FillRoundedRectangle((*render_target).dxgi_target, rect, brush);
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawEllipse(
    iface: *mut ID2D1BitmapRenderTarget,
    ellipse: *const D2D1_ELLIPSE,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, ellipse %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, ellipse, brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawEllipse(
        (*render_target).dxgi_target,
        ellipse,
        brush,
        stroke_width,
        stroke_style,
    );
}
unsafe extern "system" fn d2d_bitmap_render_target_FillEllipse(iface: *mut ID2D1BitmapRenderTarget, ellipse: *const D2D1_ELLIPSE, brush: *mut ID2D1Brush) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    ID2D1RenderTarget_FillEllipse((*render_target).dxgi_target, ellipse, brush);
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawGeometry(
    iface: *mut ID2D1BitmapRenderTarget,
    geometry: *mut ID2D1Geometry,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, geometry %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, geometry, brush, stroke_width as ::core::ffi::c_double, stroke_style);
    ID2D1RenderTarget_DrawGeometry(
        (*render_target).dxgi_target,
        geometry,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_FillGeometry(iface: *mut ID2D1BitmapRenderTarget, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, opacity_brush: *mut ID2D1Brush) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    ID2D1RenderTarget_FillGeometry((*render_target).dxgi_target, geometry, brush, opacity_brush);
}
unsafe extern "system" fn d2d_bitmap_render_target_FillMesh(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut mesh: *mut ID2D1Mesh,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, mesh %p, brush %p.\n", iface, mesh, brush);
    ID2D1RenderTarget_FillMesh((*render_target).dxgi_target, mesh, brush);
}
unsafe extern "system" fn d2d_bitmap_render_target_FillOpacityMask(
    iface: *mut ID2D1BitmapRenderTarget,
    mask: *mut ID2D1Bitmap,
    brush: *mut ID2D1Brush,
    content: D2D1_OPACITY_MASK_CONTENT,
    dst_rect: *const D2D1_RECT_F,
    src_rect: *const D2D1_RECT_F,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, mask %p, brush %p, content %#x, dst_rect %s, src_rect %s.\n", iface, mask, brush, content as u32, debug_d2d_rect_f(dst_rect), debug_d2d_rect_f(src_rect));
    ID2D1RenderTarget_FillOpacityMask(
        (*render_target).dxgi_target,
        mask,
        brush,
        content,
        dst_rect,
        src_rect,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawBitmap(
    iface: *mut ID2D1BitmapRenderTarget,
    bitmap: *mut ID2D1Bitmap,
    dst_rect: *const D2D1_RECT_F,
    opacity: f32,
    interpolation_mode: D2D1_BITMAP_INTERPOLATION_MODE,
    src_rect: *const D2D1_RECT_F,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, bitmap %p, dst_rect %s, opacity %.8e, interpolation_mode %#x, src_rect %s.\n", iface, bitmap, debug_d2d_rect_f(dst_rect), opacity as f64, interpolation_mode as u32, debug_d2d_rect_f(src_rect));
    ID2D1RenderTarget_DrawBitmap(
        (*render_target).dxgi_target,
        bitmap,
        dst_rect,
        opacity,
        interpolation_mode,
        src_rect,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawText(
    iface: *mut ID2D1BitmapRenderTarget,
    string: *const WCHAR,
    string_len: UINT32,
    text_format: *mut IDWriteTextFormat,
    layout_rect: *const D2D1_RECT_F,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, string %s, string_len %u, text_format %p, layout_rect %s, brush %p, options %#x, measuring_mode %#x.\n", iface, debugstr_wn(string, string_len as ::core::ffi::c_int), string_len, text_format, debug_d2d_rect_f(layout_rect), brush, options as ::core::ffi::c_uint, measuring_mode as ::core::ffi::c_uint);
    ID2D1RenderTarget_DrawText(
        (*render_target).dxgi_target,
        string,
        string_len,
        text_format,
        layout_rect,
        brush,
        options,
        measuring_mode,
    );
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawTextLayout(
    iface: *mut ID2D1BitmapRenderTarget,
    mut origin: D2D1_POINT_2F,
    layout: *mut IDWriteTextLayout,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
) {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, origin %s, layout %p, brush %p, options %#x.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(origin)), layout, brush, options as u32);
    ID2D1RenderTarget_DrawTextLayout((*render_target).dxgi_target, origin, layout, brush, options);
}

unsafe extern "system" fn d2d_bitmap_render_target_DrawGlyphRun(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut baseline_origin: D2D1_POINT_2F,
    mut glyph_run: *const DWRITE_GLYPH_RUN,
    mut brush: *mut ID2D1Brush,
    mut measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, baseline_origin %s, glyph_run %p, brush %p, measuring_mode %#x.\n", iface, debug_d2d_point_2f(&raw mut baseline_origin), glyph_run, brush, measuring_mode as u32);
    ID2D1RenderTarget_DrawGlyphRun(
        (*render_target).dxgi_target,
        baseline_origin,
        glyph_run,
        brush,
        measuring_mode,
    );
}
unsafe extern "system" fn d2d_bitmap_render_target_SetTransform(iface: *mut ID2D1BitmapRenderTarget, transform: *const D2D1_MATRIX_3X2_F) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, transform %p.\n", iface, transform);
    ID2D1RenderTarget_SetTransform((*render_target).dxgi_target, transform);
}
unsafe extern "system" fn d2d_bitmap_render_target_GetTransform(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut transform: *mut D2D1_MATRIX_3X2_F,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, transform %p.\n", iface, transform);
    ID2D1RenderTarget_GetTransform((*render_target).dxgi_target, transform);
}
unsafe extern "system" fn d2d_bitmap_render_target_SetAntialiasMode(
    iface: *mut ID2D1BitmapRenderTarget,
    antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    WINE_TRACE!("iface %p, antialias_mode %#x.\n", iface, antialias_mode as core::ffi::c_uint);

    ID2D1RenderTarget_SetAntialiasMode((*render_target).dxgi_target, antialias_mode);
}

unsafe extern "system" fn d2d_bitmap_render_target_GetAntialiasMode(iface: *mut ID2D1BitmapRenderTarget) -> D2D1_ANTIALIAS_MODE {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    return ID2D1RenderTarget_GetAntialiasMode((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_bitmap_render_target_SetTextAntialiasMode(
    iface: *mut ID2D1BitmapRenderTarget,
    antialias_mode: D2D1_TEXT_ANTIALIAS_MODE,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    WINE_TRACE!("iface %p, antialias_mode %#x.\n", iface, antialias_mode as u32);

    ID2D1RenderTarget_SetTextAntialiasMode((*render_target).dxgi_target, antialias_mode);
}

unsafe extern "system" fn d2d_bitmap_render_target_GetTextAntialiasMode(
    iface: *mut ID2D1BitmapRenderTarget,
) -> D2D1_TEXT_ANTIALIAS_MODE {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1RenderTarget_GetTextAntialiasMode((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_bitmap_render_target_SetTextRenderingParams(
    iface: *mut ID2D1BitmapRenderTarget,
    text_rendering_params: *mut IDWriteRenderingParams,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    ID2D1RenderTarget_SetTextRenderingParams((*render_target).dxgi_target, text_rendering_params);
}
unsafe extern "system" fn d2d_bitmap_render_target_GetTextRenderingParams(iface: *mut ID2D1BitmapRenderTarget, text_rendering_params: *mut *mut IDWriteRenderingParams) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    TRACE!("iface %p, text_rendering_params %p.\n", iface, text_rendering_params);
    ID2D1RenderTarget_GetTextRenderingParams((*render_target).dxgi_target, text_rendering_params);
}
unsafe extern "system" fn d2d_bitmap_render_target_SetTags(
    iface: *mut ID2D1BitmapRenderTarget,
    tag1: D2D1_TAG,
    tag2: D2D1_TAG,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %s, tag2 %s.\n", iface, wine_dbgstr_longlong(tag1 as ULONGLONG), wine_dbgstr_longlong(tag2 as ULONGLONG));
    ID2D1RenderTarget_SetTags((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_bitmap_render_target_GetTags(iface: *mut ID2D1BitmapRenderTarget, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    ID2D1RenderTarget_GetTags((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_bitmap_render_target_PushLayer(iface: *mut ID2D1BitmapRenderTarget, layer_parameters: *const D2D1_LAYER_PARAMETERS, layer: *mut ID2D1Layer) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    ID2D1RenderTarget_PushLayer((*render_target).dxgi_target, layer_parameters, layer);
}

unsafe extern "system" fn d2d_bitmap_render_target_PopLayer(mut iface: *mut ID2D1BitmapRenderTarget) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    ID2D1RenderTarget_PopLayer((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_bitmap_render_target_Flush(iface: *mut ID2D1BitmapRenderTarget, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) -> HRESULT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    return ID2D1RenderTarget_Flush((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_bitmap_render_target_SaveDrawingState(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut state_block: *mut ID2D1DrawingStateBlock,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, state_block %p.\n", iface, state_block);
    ID2D1RenderTarget_SaveDrawingState((*render_target).dxgi_target, state_block);
}
unsafe extern "system" fn d2d_bitmap_render_target_RestoreDrawingState(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut state_block: *mut ID2D1DrawingStateBlock,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, state_block %p.\n", iface, state_block);
    ID2D1RenderTarget_RestoreDrawingState((*render_target).dxgi_target, state_block);
}

unsafe extern "system" fn d2d_bitmap_render_target_PushAxisAlignedClip(
    iface: *mut ID2D1BitmapRenderTarget,
    clip_rect: *const D2D1_RECT_F,
    antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    ID2D1RenderTarget_PushAxisAlignedClip((*render_target).dxgi_target, clip_rect, antialias_mode);
}

unsafe extern "system" fn d2d_bitmap_render_target_PopAxisAlignedClip(iface: *mut ID2D1BitmapRenderTarget) {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    TRACE!("iface %p.\n", iface);

    ID2D1RenderTarget_PopAxisAlignedClip((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_bitmap_render_target_Clear(iface: *mut ID2D1BitmapRenderTarget, color: *const D2D1_COLOR_F) {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    TRACE!("iface %p, color %p.\n", iface, color);
    ID2D1RenderTarget_Clear((*render_target).dxgi_target, color);
}

unsafe extern "system" fn d2d_bitmap_render_target_BeginDraw(iface: *mut ID2D1BitmapRenderTarget) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    ID2D1RenderTarget_BeginDraw((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_bitmap_render_target_EndDraw(
    iface: *mut ID2D1BitmapRenderTarget,
    tag1: *mut D2D1_TAG,
    tag2: *mut D2D1_TAG,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    return ID2D1RenderTarget_EndDraw((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_bitmap_render_target_GetPixelFormat(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut format: *mut D2D1_PIXEL_FORMAT,
) -> *mut D2D1_PIXEL_FORMAT {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, format %p.\n", iface, format);
    *format = ID2D1RenderTarget_GetPixelFormat((*render_target).dxgi_target);
    return format;
}
unsafe extern "system" fn d2d_bitmap_render_target_SetDpi(iface: *mut ID2D1BitmapRenderTarget, dpi_x: f32, dpi_y: f32) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, dpi_x %.8e, dpi_y %.8e.\n", iface, dpi_x as ::core::ffi::c_double, dpi_y as ::core::ffi::c_double);
    ID2D1RenderTarget_SetDpi((*render_target).dxgi_target, dpi_x, dpi_y);
}
unsafe extern "system" fn d2d_bitmap_render_target_GetDpi(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut dpi_x: *mut f32,
    mut dpi_y: *mut f32,
) {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, dpi_x %p, dpi_y %p.\n", iface, dpi_x, dpi_y);
    ID2D1RenderTarget_GetDpi((*render_target).dxgi_target, dpi_x, dpi_y);
}
unsafe extern "system" fn d2d_bitmap_render_target_GetSize(
    iface: *mut ID2D1BitmapRenderTarget,
    size: *mut D2D1_SIZE_F,
) -> *mut D2D1_SIZE_F {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, size %p.\n", iface, size);
    *size = ID2D1RenderTarget_GetSize((*render_target).dxgi_target);
    return size;
}
unsafe extern "system" fn d2d_bitmap_render_target_GetPixelSize(
    mut iface: *mut ID2D1BitmapRenderTarget,
    mut pixel_size: *mut D2D1_SIZE_U,
) -> *mut D2D1_SIZE_U {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    WINE_TRACE!("iface %p, pixel_size %p.\n", iface, pixel_size);
    *pixel_size = ID2D1RenderTarget_GetPixelSize((*render_target).dxgi_target);
    return pixel_size;
}
unsafe extern "system" fn d2d_bitmap_render_target_GetMaximumBitmapSize(iface: *mut ID2D1BitmapRenderTarget) -> UINT32 {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    return ID2D1RenderTarget_GetMaximumBitmapSize((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_bitmap_render_target_IsSupported(iface: *mut ID2D1BitmapRenderTarget, desc: *const D2D1_RENDER_TARGET_PROPERTIES) -> BOOL {
    let mut render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);
    return ID2D1RenderTarget_IsSupported((*render_target).dxgi_target, desc);
}

unsafe extern "system" fn d2d_bitmap_render_target_GetBitmap(
    iface: *mut ID2D1BitmapRenderTarget,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let render_target: *mut d2d_bitmap_render_target = impl_from_ID2D1BitmapRenderTarget(iface);

    *bitmap = (*render_target).bitmap;
    ID2D1Bitmap_AddRef(*bitmap);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_bitmap_render_target_init(render_target: *mut d2d_bitmap_render_target, parent_target: *const d2d_device_context, size: *const D2D1_SIZE_F, pixel_size: *const D2D1_SIZE_U, pixel_format: *const D2D1_PIXEL_FORMAT, options: D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS) -> HRESULT {
    let mut dxgi_rt_desc: D2D1_RENDER_TARGET_PROPERTIES = core::mem::zeroed();
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed();
    let mut context: *mut ID2D1DeviceContext = core::ptr::null_mut();
    let mut bitmap_size: D2D1_SIZE_U = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if options as u64 != 0 {
        FIXME!("Compatible target options are ignored, %#x.\n", options);
    }

    (*render_target).ID2D1BitmapRenderTarget_iface.lpVtbl =
        &raw const d2d_bitmap_render_target_vtbl as *const ID2D1BitmapRenderTargetVtbl;

    dxgi_rt_desc.type_ = (*parent_target).desc.type_;
    dxgi_rt_desc.usage = (*parent_target).desc.usage;
    dxgi_rt_desc.minLevel = (*parent_target).desc.minLevel;

    if !pixel_size.is_null() {
        bitmap_size.width = (*pixel_size).width;
        bitmap_size.height = (*pixel_size).height;
    } else if !size.is_null() {
        bitmap_size.width =
            ceilf((*size).width * (*parent_target).desc.dpiX / 96.0f32) as UINT32;
        bitmap_size.height =
            ceilf((*size).height * (*parent_target).desc.dpiY / 96.0f32) as UINT32;
    } else {
        bitmap_size.width = (*parent_target).pixel_size.width;
        bitmap_size.height = (*parent_target).pixel_size.height;
    }

    if !size.is_null() && (*size).width != 0.0f32 && (*size).height != 0.0f32 {
        dxgi_rt_desc.dpiX = bitmap_size.width as f32 * 96.0f32 / (*size).width;
        dxgi_rt_desc.dpiY = bitmap_size.height as f32 * 96.0f32 / (*size).height;
    } else {
        dxgi_rt_desc.dpiX = (*parent_target).desc.dpiX;
        dxgi_rt_desc.dpiY = (*parent_target).desc.dpiY;
    }

    if pixel_format.is_null()
        || (*pixel_format).format as u32 == DXGI_FORMAT_UNKNOWN as u32
    {
        dxgi_rt_desc.pixelFormat.format = (*parent_target).desc.pixelFormat.format;
    } else {
        dxgi_rt_desc.pixelFormat.format = (*pixel_format).format;
    }

    if pixel_format.is_null()
        || (*pixel_format).alphaMode as u32 == D2D1_ALPHA_MODE_UNKNOWN as u32
    {
        dxgi_rt_desc.pixelFormat.alphaMode = D2D1_ALPHA_MODE_PREMULTIPLIED;
    } else {
        dxgi_rt_desc.pixelFormat.alphaMode = (*pixel_format).alphaMode;
    }

    hr = d2d_d3d_create_render_target(
        (*parent_target).device as *mut d2d_device,
        core::ptr::null_mut::<IDXGISurface>(),
        &raw mut (*render_target).ID2D1BitmapRenderTarget_iface as *mut IUnknown,
        (if !(*parent_target).ops.is_null() {
            &raw const d2d_bitmap_render_target_ops
        } else {
            core::ptr::null::<d2d_device_context_ops>()
        }),
        &raw mut dxgi_rt_desc,
        &raw mut (*render_target).dxgi_inner as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to create DXGI surface render target, hr %#lx.\n", hr);
        return hr;
    }

    /* Note that we should be a little careful with the "dxgi_target"
     * reference we get here. Because the object is aggregated, releasing the
     * interface in any error paths below would end up calling
     * d2d_bitmap_render_target_Release(). */
    hr = IUnknown_QueryInterface(
        (*render_target).dxgi_inner,
        &raw const IID_ID2D1RenderTarget,
        &raw mut (*render_target).dxgi_target as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to retrieve ID2D1RenderTarget interface, hr %#lx.\n", hr);
        IUnknown_Release((*render_target).dxgi_inner);
        return hr;
    }

    bitmap_desc.pixelFormat = dxgi_rt_desc.pixelFormat;
    bitmap_desc.dpiX = dxgi_rt_desc.dpiX;
    bitmap_desc.dpiY = dxgi_rt_desc.dpiY;
    bitmap_desc.bitmapOptions = D2D1_BITMAP_OPTIONS_TARGET;
    bitmap_desc.colorContext = core::ptr::null_mut::<ID2D1ColorContext>();

    ID2D1RenderTarget_QueryInterface(
        (*render_target).dxgi_target,
        &raw const IID_ID2D1DeviceContext,
        &raw mut context as *mut *mut core::ffi::c_void,
    );
    hr = ID2D1DeviceContext_CreateBitmap(
        context,
        bitmap_size,
        core::ptr::null::<core::ffi::c_void>(),
        0,
        &raw mut bitmap_desc,
        (&raw mut (*render_target).bitmap as *mut *mut ID2D1Bitmap1).cast(),
    );
    ID2D1DeviceContext_SetTarget(context, (*render_target).bitmap as *mut ID2D1Image);
    ID2D1DeviceContext_Release(context);
    if hr < 0 {
        WARN!("Failed to create target bitmap, hr %#lx.\n", hr);
        IUnknown_Release((*render_target).dxgi_inner);
        return hr;
    }

    return S_OK;
}

// COM vtable tables — generated from bitmap_render_target.c by vtbl_gen.py
/// bitmap_render_target.c:661 `static const ID2D1BitmapRenderTargetVtbl d2d_bitmap_render_target_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_bitmap_render_target_vtbl: ID2D1BitmapRenderTargetVtbl = ID2D1BitmapRenderTargetVtbl {
    QueryInterface: Some(d2d_bitmap_render_target_QueryInterface),
    AddRef: Some(d2d_bitmap_render_target_AddRef),
    Release: Some(d2d_bitmap_render_target_Release),
    GetFactory: Some(d2d_bitmap_render_target_GetFactory),
    CreateBitmap: Some(d2d_bitmap_render_target_CreateBitmap),
    CreateBitmapFromWicBitmap: Some(d2d_bitmap_render_target_CreateBitmapFromWicBitmap),
    CreateSharedBitmap: Some(d2d_bitmap_render_target_CreateSharedBitmap),
    CreateBitmapBrush: Some(d2d_bitmap_render_target_CreateBitmapBrush),
    CreateSolidColorBrush: Some(d2d_bitmap_render_target_CreateSolidColorBrush),
    CreateGradientStopCollection: Some(d2d_bitmap_render_target_CreateGradientStopCollection),
    CreateLinearGradientBrush: Some(d2d_bitmap_render_target_CreateLinearGradientBrush),
    CreateRadialGradientBrush: Some(d2d_bitmap_render_target_CreateRadialGradientBrush),
    CreateCompatibleRenderTarget: Some(d2d_bitmap_render_target_CreateCompatibleRenderTarget),
    CreateLayer: Some(d2d_bitmap_render_target_CreateLayer),
    CreateMesh: Some(d2d_bitmap_render_target_CreateMesh),
    DrawLine: Some(d2d_bitmap_render_target_DrawLine),
    DrawRectangle: Some(d2d_bitmap_render_target_DrawRectangle),
    FillRectangle: Some(d2d_bitmap_render_target_FillRectangle),
    DrawRoundedRectangle: Some(d2d_bitmap_render_target_DrawRoundedRectangle),
    FillRoundedRectangle: Some(d2d_bitmap_render_target_FillRoundedRectangle),
    DrawEllipse: Some(d2d_bitmap_render_target_DrawEllipse),
    FillEllipse: Some(d2d_bitmap_render_target_FillEllipse),
    DrawGeometry: Some(d2d_bitmap_render_target_DrawGeometry),
    FillGeometry: Some(d2d_bitmap_render_target_FillGeometry),
    FillMesh: Some(d2d_bitmap_render_target_FillMesh),
    FillOpacityMask: Some(d2d_bitmap_render_target_FillOpacityMask),
    DrawBitmap: Some(d2d_bitmap_render_target_DrawBitmap),
    DrawText: Some(d2d_bitmap_render_target_DrawText),
    DrawTextLayout: Some(d2d_bitmap_render_target_DrawTextLayout),
    DrawGlyphRun: Some(d2d_bitmap_render_target_DrawGlyphRun),
    SetTransform: Some(d2d_bitmap_render_target_SetTransform),
    GetTransform: Some(d2d_bitmap_render_target_GetTransform),
    SetAntialiasMode: Some(d2d_bitmap_render_target_SetAntialiasMode),
    GetAntialiasMode: Some(d2d_bitmap_render_target_GetAntialiasMode),
    SetTextAntialiasMode: Some(d2d_bitmap_render_target_SetTextAntialiasMode),
    GetTextAntialiasMode: Some(d2d_bitmap_render_target_GetTextAntialiasMode),
    SetTextRenderingParams: Some(d2d_bitmap_render_target_SetTextRenderingParams),
    GetTextRenderingParams: Some(d2d_bitmap_render_target_GetTextRenderingParams),
    SetTags: Some(d2d_bitmap_render_target_SetTags),
    GetTags: Some(d2d_bitmap_render_target_GetTags),
    PushLayer: Some(d2d_bitmap_render_target_PushLayer),
    PopLayer: Some(d2d_bitmap_render_target_PopLayer),
    Flush: Some(d2d_bitmap_render_target_Flush),
    SaveDrawingState: Some(d2d_bitmap_render_target_SaveDrawingState),
    RestoreDrawingState: Some(d2d_bitmap_render_target_RestoreDrawingState),
    PushAxisAlignedClip: Some(d2d_bitmap_render_target_PushAxisAlignedClip),
    PopAxisAlignedClip: Some(d2d_bitmap_render_target_PopAxisAlignedClip),
    Clear: Some(d2d_bitmap_render_target_Clear),
    BeginDraw: Some(d2d_bitmap_render_target_BeginDraw),
    EndDraw: Some(d2d_bitmap_render_target_EndDraw),
    GetPixelFormat: Some(d2d_bitmap_render_target_GetPixelFormat),
    SetDpi: Some(d2d_bitmap_render_target_SetDpi),
    GetDpi: Some(d2d_bitmap_render_target_GetDpi),
    GetSize: Some(d2d_bitmap_render_target_GetSize),
    GetPixelSize: Some(d2d_bitmap_render_target_GetPixelSize),
    GetMaximumBitmapSize: Some(d2d_bitmap_render_target_GetMaximumBitmapSize),
    IsSupported: Some(d2d_bitmap_render_target_IsSupported),
    GetBitmap: Some(d2d_bitmap_render_target_GetBitmap),
};
