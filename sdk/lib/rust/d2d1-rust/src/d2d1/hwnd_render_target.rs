use crate::d2d1::factory::d2d_factory_create_device;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d2d_hwnd_render_target_ops: d2d_device_context_ops = unsafe {
    d2d_device_context_ops {
        device_context_present: Some(
            d2d_hwnd_render_target_present as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        ),
    }
};

const __WINE_DBCL_TRACE: i32 = 3;


unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut d2d_hwnd_render_target {
    return CONTAINING_RECORD!(iface, d2d_hwnd_render_target, ID2D1HwndRenderTarget_iface);
}

unsafe extern "C" fn d2d_hwnd_render_target_present(outer_unknown: *mut IUnknown) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_IUnknown(outer_unknown);
    let mut hr: HRESULT = 0;

    hr = IDXGISwapChain_Present(
        (*render_target).swapchain,
        (*render_target).sync_interval,
        0,
    );
    if hr < 0 {
        WARN!("Present failed, %#lx.\n", hr);
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_ID2D1HwndRenderTarget(
    iface: *mut ID2D1HwndRenderTarget,
) -> *mut d2d_hwnd_render_target {
    return CONTAINING_RECORD!(iface, d2d_hwnd_render_target, ID2D1HwndRenderTarget_iface);
}

unsafe extern "system" fn d2d_hwnd_render_target_QueryInterface(iface: *mut ID2D1HwndRenderTarget, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1HwndRenderTarget)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RenderTarget)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1HwndRenderTarget_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    return IUnknown_QueryInterface((*render_target).dxgi_inner, iid, out);
}
unsafe extern "system" fn d2d_hwnd_render_target_AddRef(iface: *mut ID2D1HwndRenderTarget) -> ULONG {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}
unsafe extern "system" fn d2d_hwnd_render_target_Release(mut iface: *mut ID2D1HwndRenderTarget) -> ULONG {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        IUnknown_Release((*render_target).dxgi_inner);
        IDXGISwapChain_Release((*render_target).swapchain);
        free(render_target as *mut core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn d2d_hwnd_render_target_GetFactory(iface: *mut ID2D1HwndRenderTarget, factory: *mut *mut ID2D1Factory) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    ID2D1RenderTarget_GetFactory((*render_target).dxgi_target, factory);
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateBitmap(
    iface: *mut ID2D1HwndRenderTarget,
    size: D2D1_SIZE_U,
    src_data: *const core::ffi::c_void,
    pitch: UINT32,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    TRACE!(
        "iface %p, size {%u, %u}, src_data %p, pitch %u, desc %p, bitmap %p.\n",
        iface,
        size.width,
        size.height,
        src_data,
        pitch,
        desc,
        bitmap
    );

    return ID2D1RenderTarget_CreateBitmap(
        (*render_target).dxgi_target,
        size,
        src_data,
        pitch,
        desc,
        bitmap,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateBitmapFromWicBitmap(
    iface: *mut ID2D1HwndRenderTarget,
    bitmap_source: *mut IWICBitmapSource,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_CreateBitmapFromWicBitmap(
        (*render_target).dxgi_target,
        bitmap_source,
        desc,
        bitmap,
    );
}
unsafe extern "system" fn d2d_hwnd_render_target_CreateSharedBitmap(
    iface: *mut ID2D1HwndRenderTarget,
    iid: *const IID,
    data: *mut core::ffi::c_void,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, iid %s, data %p, desc %p, bitmap %p.\n", iface, debugstr_guid(iid as *const _GUID), data, desc, bitmap);
    return ID2D1RenderTarget_CreateSharedBitmap(
        (*render_target).dxgi_target,
        iid,
        data,
        desc,
        bitmap,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateBitmapBrush(
    iface: *mut ID2D1HwndRenderTarget,
    bitmap: *mut ID2D1Bitmap,
    bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1BitmapBrush,
) -> HRESULT {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_CreateBitmapBrush(
        (*render_target).dxgi_target,
        bitmap,
        bitmap_brush_desc,
        brush_desc,
        brush,
    );
}
unsafe extern "system" fn d2d_hwnd_render_target_CreateSolidColorBrush(
    iface: *mut ID2D1HwndRenderTarget,
    color: *const D2D1_COLOR_F,
    desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1SolidColorBrush,
) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, color %p, desc %p, brush %p.\n", iface, color, desc, brush);
    return ID2D1RenderTarget_CreateSolidColorBrush((*render_target).dxgi_target, color, desc, brush);
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateGradientStopCollection(
    iface: *mut ID2D1HwndRenderTarget,
    stops: *const D2D1_GRADIENT_STOP,
    stop_count: UINT32,
    gamma: D2D1_GAMMA,
    extend_mode: D2D1_EXTEND_MODE,
    gradient: *mut *mut ID2D1GradientStopCollection,
) -> HRESULT {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    WINE_TRACE!("iface %p, stops %p, stop_count %u, gamma %#x, extend_mode %#x, gradient %p.\n", iface, stops, stop_count, gamma as ::core::ffi::c_uint, extend_mode as ::core::ffi::c_uint, gradient);

    return ID2D1RenderTarget_CreateGradientStopCollection(
        (*render_target).dxgi_target,
        stops,
        stop_count,
        gamma,
        extend_mode,
        gradient,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateLinearGradientBrush(
    iface: *mut ID2D1HwndRenderTarget,
    gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    gradient: *mut ID2D1GradientStopCollection,
    brush: *mut *mut ID2D1LinearGradientBrush,
) -> HRESULT {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        TRACE!(
            "iface %p, gradient_brush_desc %p, brush_desc %p, gradient %p, brush %p.\n",
            iface,
            gradient_brush_desc,
            brush_desc,
            gradient,
            brush
        );
    }
    return ID2D1RenderTarget_CreateLinearGradientBrush(
        (*render_target).dxgi_target,
        gradient_brush_desc,
        brush_desc,
        gradient,
        brush,
    );
}
unsafe extern "system" fn d2d_hwnd_render_target_CreateRadialGradientBrush(
    iface: *mut ID2D1HwndRenderTarget,
    gradient_brush_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    gradient: *mut ID2D1GradientStopCollection,
    brush: *mut *mut ID2D1RadialGradientBrush,
) -> HRESULT {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, gradient_brush_desc %p, brush_desc %p, gradient %p, brush %p.\n", iface, gradient_brush_desc, brush_desc, gradient, brush);
    return ID2D1RenderTarget_CreateRadialGradientBrush(
        (*render_target).dxgi_target,
        gradient_brush_desc,
        brush_desc,
        gradient,
        brush,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateCompatibleRenderTarget(iface: *mut ID2D1HwndRenderTarget, size: *const D2D1_SIZE_F, pixel_size: *const D2D1_SIZE_U, format: *const D2D1_PIXEL_FORMAT, options: D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS, render_target: *mut *mut ID2D1BitmapRenderTarget) -> HRESULT {
    let rt: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_CreateCompatibleRenderTarget((*rt).dxgi_target, size, pixel_size, format, options, render_target);
}
unsafe extern "system" fn d2d_hwnd_render_target_CreateLayer(
    iface: *mut ID2D1HwndRenderTarget,
    size: *const D2D1_SIZE_F,
    layer: *mut *mut ID2D1Layer,
) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_CreateLayer((*render_target).dxgi_target, size, layer);
}

unsafe extern "system" fn d2d_hwnd_render_target_CreateMesh(iface: *mut ID2D1HwndRenderTarget, mesh: *mut *mut ID2D1Mesh) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_CreateMesh((*render_target).dxgi_target, mesh);
}

unsafe extern "system" fn d2d_hwnd_render_target_DrawLine(iface: *mut ID2D1HwndRenderTarget, mut p0: D2D1_POINT_2F, mut p1: D2D1_POINT_2F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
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
unsafe extern "system" fn d2d_hwnd_render_target_DrawRectangle(iface: *mut ID2D1HwndRenderTarget, rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %s, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, debug_d2d_rect_f(rect), brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawRectangle(
        (*render_target).dxgi_target,
        rect,
        brush,
        stroke_width,
        stroke_style,
    );
}
unsafe extern "system" fn d2d_hwnd_render_target_FillRectangle(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut rect: *const D2D1_RECT_F,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %s, brush %p.\n", iface, debug_d2d_rect_f(rect), brush);
    ID2D1RenderTarget_FillRectangle((*render_target).dxgi_target, rect, brush);
}
unsafe extern "system" fn d2d_hwnd_render_target_DrawRoundedRectangle(
    iface: *mut ID2D1HwndRenderTarget,
    rect: *const D2D1_ROUNDED_RECT,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int // __WINE_DBCL_TRACE
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 3 as __wine_debug_class; // __WINE_DBCL_TRACE
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/directx/wine/d2d1/hwnd_render_target.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d2d_hwnd_render_target_DrawRoundedRectangle\0" as *const u8
                as *const ::core::ffi::c_char,
            266 as ::core::ffi::c_int,
            b"iface %p, rect %p, brush %p, stroke_width %.8e, stroke_style %p.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            iface,
            rect,
            brush,
            stroke_width as f64,
            stroke_style,
        );
    }

    ID2D1RenderTarget_DrawRoundedRectangle(
        (*render_target).dxgi_target,
        rect,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_FillRoundedRectangle(iface: *mut ID2D1HwndRenderTarget, rect: *const D2D1_ROUNDED_RECT, brush: *mut ID2D1Brush) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    ID2D1RenderTarget_FillRoundedRectangle((*render_target).dxgi_target, rect, brush);
}
unsafe extern "system" fn d2d_hwnd_render_target_DrawEllipse(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut ellipse: *const D2D1_ELLIPSE,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: f32,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, ellipse %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, ellipse, brush, stroke_width as ::core::ffi::c_double, stroke_style);
    ID2D1RenderTarget_DrawEllipse(
        (*render_target).dxgi_target,
        ellipse,
        brush,
        stroke_width,
        stroke_style,
    );
}
unsafe extern "system" fn d2d_hwnd_render_target_FillEllipse(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut ellipse: *const D2D1_ELLIPSE,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, ellipse %p, brush %p.\n", iface, ellipse, brush);
    ID2D1RenderTarget_FillEllipse((*render_target).dxgi_target, ellipse, brush);
}
unsafe extern "system" fn d2d_hwnd_render_target_DrawGeometry(
    iface: *mut ID2D1HwndRenderTarget,
    geometry: *mut ID2D1Geometry,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, geometry %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, geometry, brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawGeometry(
        (*render_target).dxgi_target,
        geometry,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_FillGeometry(
    iface: *mut ID2D1HwndRenderTarget,
    geometry: *mut ID2D1Geometry,
    brush: *mut ID2D1Brush,
    opacity_brush: *mut ID2D1Brush,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    ID2D1RenderTarget_FillGeometry((*render_target).dxgi_target, geometry, brush, opacity_brush);
}
unsafe extern "system" fn d2d_hwnd_render_target_FillMesh(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut mesh: *mut ID2D1Mesh,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, mesh %p, brush %p.\n", iface, mesh, brush);
    ID2D1RenderTarget_FillMesh((*render_target).dxgi_target, mesh, brush);
}
unsafe extern "system" fn d2d_hwnd_render_target_FillOpacityMask(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut mask: *mut ID2D1Bitmap,
    mut brush: *mut ID2D1Brush,
    mut content: D2D1_OPACITY_MASK_CONTENT,
    mut dst_rect: *const D2D1_RECT_F,
    mut src_rect: *const D2D1_RECT_F,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, mask %p, brush %p, content %#x, dst_rect %s, src_rect %s.\n", iface, mask, brush, content as ::core::ffi::c_uint, debug_d2d_rect_f(dst_rect), debug_d2d_rect_f(src_rect));
    ID2D1RenderTarget_FillOpacityMask(
        (*render_target).dxgi_target,
        mask,
        brush,
        content,
        dst_rect,
        src_rect,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_DrawBitmap(
    iface: *mut ID2D1HwndRenderTarget,
    bitmap: *mut ID2D1Bitmap,
    dst_rect: *const D2D1_RECT_F,
    opacity: f32,
    interpolation_mode: D2D1_BITMAP_INTERPOLATION_MODE,
    src_rect: *const D2D1_RECT_F,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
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
unsafe extern "system" fn d2d_hwnd_render_target_DrawText(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut string: *const WCHAR,
    mut string_len: UINT32,
    mut text_format: *mut IDWriteTextFormat,
    mut layout_rect: *const D2D1_RECT_F,
    mut brush: *mut ID2D1Brush,
    mut options: D2D1_DRAW_TEXT_OPTIONS,
    mut measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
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

unsafe extern "system" fn d2d_hwnd_render_target_DrawTextLayout(
    iface: *mut ID2D1HwndRenderTarget,
    mut origin: D2D1_POINT_2F,
    layout: *mut IDWriteTextLayout,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, origin %s, layout %p, brush %p, options %#x.\n", iface, debug_d2d_point_2f(&raw mut origin), layout, brush, options as ::core::ffi::c_uint);
    ID2D1RenderTarget_DrawTextLayout(
        (*render_target).dxgi_target,
        origin,
        layout,
        brush,
        options,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_DrawGlyphRun(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut baseline_origin: D2D1_POINT_2F,
    mut glyph_run: *const DWRITE_GLYPH_RUN,
    mut brush: *mut ID2D1Brush,
    mut measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, baseline_origin %s, glyph_run %p, brush %p, measuring_mode %#x.\n", iface, debug_d2d_point_2f(&raw mut baseline_origin), glyph_run, brush, measuring_mode as ::core::ffi::c_uint);
    ID2D1RenderTarget_DrawGlyphRun(
        (*render_target).dxgi_target,
        baseline_origin,
        glyph_run,
        brush,
        measuring_mode,
    );
}

unsafe extern "system" fn d2d_hwnd_render_target_SetTransform(iface: *mut ID2D1HwndRenderTarget, transform: *const D2D1_MATRIX_3X2_F) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    TRACE!("iface %p, transform %p.\n", iface, transform);
    ID2D1RenderTarget_SetTransform((*render_target).dxgi_target, transform);
}
unsafe extern "system" fn d2d_hwnd_render_target_GetTransform(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut transform: *mut D2D1_MATRIX_3X2_F,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, transform %p.\n", iface, transform);
    ID2D1RenderTarget_GetTransform((*render_target).dxgi_target, transform);
}

unsafe extern "system" fn d2d_hwnd_render_target_SetAntialiasMode(
    iface: *mut ID2D1HwndRenderTarget,
    antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, antialias_mode %#x.\n", iface, antialias_mode as u32);
    ID2D1RenderTarget_SetAntialiasMode((*render_target).dxgi_target, antialias_mode);
}
unsafe extern "system" fn d2d_hwnd_render_target_GetAntialiasMode(
    iface: *mut ID2D1HwndRenderTarget,
) -> D2D1_ANTIALIAS_MODE {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1RenderTarget_GetAntialiasMode((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_hwnd_render_target_SetTextAntialiasMode(iface: *mut ID2D1HwndRenderTarget, antialias_mode: D2D1_TEXT_ANTIALIAS_MODE) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    TRACE!("iface %p, antialias_mode %#x.\n", iface, antialias_mode as u32);
    ID2D1RenderTarget_SetTextAntialiasMode((*render_target).dxgi_target, antialias_mode);
}

unsafe extern "system" fn d2d_hwnd_render_target_GetTextAntialiasMode(
    mut iface: *mut ID2D1HwndRenderTarget,
) -> D2D1_TEXT_ANTIALIAS_MODE {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1RenderTarget_GetTextAntialiasMode((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_hwnd_render_target_SetTextRenderingParams(
    iface: *mut ID2D1HwndRenderTarget,
    text_rendering_params: *mut IDWriteRenderingParams,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    ID2D1RenderTarget_SetTextRenderingParams((*render_target).dxgi_target, text_rendering_params);
}

unsafe extern "system" fn d2d_hwnd_render_target_GetTextRenderingParams(
    iface: *mut ID2D1HwndRenderTarget,
    text_rendering_params: *mut *mut IDWriteRenderingParams,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    TRACE!(
        "iface %p, text_rendering_params %p.\n",
        iface,
        text_rendering_params
    );

    ID2D1RenderTarget_GetTextRenderingParams((*render_target).dxgi_target, text_rendering_params);
}
unsafe extern "system" fn d2d_hwnd_render_target_SetTags(iface: *mut ID2D1HwndRenderTarget, tag1: D2D1_TAG, tag2: D2D1_TAG) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %s, tag2 %s.\n", iface, wine_dbgstr_longlong(tag1 as ULONGLONG), wine_dbgstr_longlong(tag2 as ULONGLONG));
    ID2D1RenderTarget_SetTags((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_hwnd_render_target_GetTags(
    iface: *mut ID2D1HwndRenderTarget,
    tag1: *mut D2D1_TAG,
    tag2: *mut D2D1_TAG,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    ID2D1RenderTarget_GetTags((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_hwnd_render_target_PushLayer(
    iface: *mut ID2D1HwndRenderTarget,
    layer_parameters: *const D2D1_LAYER_PARAMETERS,
    layer: *mut ID2D1Layer,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, layer_parameters %p, layer %p.\n", iface, layer_parameters, layer);
    ID2D1RenderTarget_PushLayer((*render_target).dxgi_target, layer_parameters, layer);
}

unsafe extern "system" fn d2d_hwnd_render_target_PopLayer(iface: *mut ID2D1HwndRenderTarget) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    ID2D1RenderTarget_PopLayer((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_hwnd_render_target_Flush(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut tag1: *mut D2D1_TAG,
    mut tag2: *mut D2D1_TAG,
) -> HRESULT {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_Flush((*render_target).dxgi_target, tag1, tag2);
}

unsafe extern "system" fn d2d_hwnd_render_target_SaveDrawingState(
    iface: *mut ID2D1HwndRenderTarget,
    state_block: *mut ID2D1DrawingStateBlock,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    TRACE!("iface %p, state_block %p.\n", iface, state_block);
    ID2D1RenderTarget_SaveDrawingState((*render_target).dxgi_target, state_block);
}
unsafe extern "system" fn d2d_hwnd_render_target_RestoreDrawingState(
    iface: *mut ID2D1HwndRenderTarget,
    state_block: *mut ID2D1DrawingStateBlock,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, state_block %p.\n", iface, state_block);
    ID2D1RenderTarget_RestoreDrawingState((*render_target).dxgi_target, state_block);
}
unsafe extern "system" fn d2d_hwnd_render_target_PushAxisAlignedClip(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut clip_rect: *const D2D1_RECT_F,
    mut antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, clip_rect %s, antialias_mode %#x.\n", iface, debug_d2d_rect_f(clip_rect), antialias_mode as ::core::ffi::c_uint);
    ID2D1RenderTarget_PushAxisAlignedClip((*render_target).dxgi_target, clip_rect, antialias_mode);
}
unsafe extern "system" fn d2d_hwnd_render_target_PopAxisAlignedClip(mut iface: *mut ID2D1HwndRenderTarget) {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    ID2D1RenderTarget_PopAxisAlignedClip((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_hwnd_render_target_Clear(
    iface: *mut ID2D1HwndRenderTarget,
    color: *const D2D1_COLOR_F,
) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    if ((*__wine_dbch___default).flags as i32) & ((1i32) << __WINE_DBCL_TRACE) != 0 {
        let __dbch = __wine_dbch___default;
        let __dbcl: i32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            (__dbcl) as u32,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/directx/wine/d2d1/hwnd_render_target.c\0"
                .as_ptr() as *const i8,
            b"d2d_hwnd_render_target_Clear\0".as_ptr() as *const i8,
            568,
            b"iface %p, color %p.\n\0".as_ptr() as *const i8,
            iface,
            color,
        );
    }
    ID2D1RenderTarget_Clear((*render_target).dxgi_target, color);
}

unsafe extern "system" fn d2d_hwnd_render_target_BeginDraw(iface: *mut ID2D1HwndRenderTarget) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    TRACE!("iface %p.\n", iface);
    ID2D1RenderTarget_BeginDraw((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_hwnd_render_target_EndDraw(iface: *mut ID2D1HwndRenderTarget, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return ID2D1RenderTarget_EndDraw((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_hwnd_render_target_GetPixelFormat(
    iface: *mut ID2D1HwndRenderTarget,
    format: *mut D2D1_PIXEL_FORMAT,
) -> *mut D2D1_PIXEL_FORMAT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    *format = ID2D1RenderTarget_GetPixelFormat((*render_target).dxgi_target);
    return format;
}

unsafe extern "system" fn d2d_hwnd_render_target_SetDpi(iface: *mut ID2D1HwndRenderTarget, dpi_x: f32, dpi_y: f32) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, dpi_x %.8e, dpi_y %.8e.\n", iface, dpi_x as core::ffi::c_double, dpi_y as core::ffi::c_double);
    ID2D1RenderTarget_SetDpi((*render_target).dxgi_target, dpi_x, dpi_y);
}
unsafe extern "system" fn d2d_hwnd_render_target_GetDpi(iface: *mut ID2D1HwndRenderTarget, dpi_x: *mut f32, dpi_y: *mut f32) {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    ID2D1RenderTarget_GetDpi((*render_target).dxgi_target, dpi_x, dpi_y);
}
unsafe extern "system" fn d2d_hwnd_render_target_GetSize(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut size: *mut D2D1_SIZE_F,
) -> *mut D2D1_SIZE_F {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, size %p.\n", iface, size);
    *size = ID2D1RenderTarget_GetSize((*render_target).dxgi_target);
    return size;
}
unsafe extern "system" fn d2d_hwnd_render_target_GetPixelSize(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut pixel_size: *mut D2D1_SIZE_U,
) -> *mut D2D1_SIZE_U {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p, pixel_size %p.\n", iface, pixel_size);
    *pixel_size = ID2D1RenderTarget_GetPixelSize((*render_target).dxgi_target);
    return pixel_size;
}
unsafe extern "system" fn d2d_hwnd_render_target_GetMaximumBitmapSize(
    mut iface: *mut ID2D1HwndRenderTarget,
) -> UINT32 {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1RenderTarget_GetMaximumBitmapSize((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_hwnd_render_target_IsSupported(
    mut iface: *mut ID2D1HwndRenderTarget,
    mut desc: *const D2D1_RENDER_TARGET_PROPERTIES,
) -> BOOL {
    let mut render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    let mut target_desc: *const D2D1_RENDER_TARGET_PROPERTIES = &raw mut (*render_target).desc;
    let mut pixel_format: D2D1_PIXEL_FORMAT = core::mem::zeroed();
    WINE_TRACE!("iface %p, desc %p.\n", iface, desc);
    if (*desc).type_ as ::core::ffi::c_uint != D2D1_RENDER_TARGET_TYPE_DEFAULT as ::core::ffi::c_uint
        && (*target_desc).type_ as ::core::ffi::c_uint != (*desc).type_ as ::core::ffi::c_uint
    {
        return (FALSE) as BOOL;
    }
    pixel_format = ID2D1RenderTarget_GetPixelFormat((*render_target).dxgi_target);
    if (*desc).pixelFormat.format as ::core::ffi::c_uint
        != DXGI_FORMAT_UNKNOWN as ::core::ffi::c_uint
        && pixel_format.format as ::core::ffi::c_uint
            != (*desc).pixelFormat.format as ::core::ffi::c_uint
    {
        return (FALSE) as BOOL;
    }
    if (*desc).pixelFormat.alphaMode as ::core::ffi::c_uint
        != D2D1_ALPHA_MODE_UNKNOWN as ::core::ffi::c_uint
        && pixel_format.alphaMode as ::core::ffi::c_uint
            != (*desc).pixelFormat.alphaMode as ::core::ffi::c_uint
    {
        return (FALSE) as BOOL;
    }
    return (((*target_desc).usage as ::core::ffi::c_uint & (*desc).usage as ::core::ffi::c_uint)
        == (*desc).usage as ::core::ffi::c_uint) as BOOL;
}
unsafe extern "system" fn d2d_hwnd_render_target_CheckWindowState(iface: *mut ID2D1HwndRenderTarget) -> D2D1_WINDOW_STATE {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return if IDXGISwapChain_Present((*render_target).swapchain, (*render_target).sync_interval, DXGI_PRESENT_TEST) == DXGI_STATUS_OCCLUDED {
        D2D1_WINDOW_STATE_OCCLUDED
    } else {
        D2D1_WINDOW_STATE_NONE
    };
}
unsafe extern "system" fn d2d_hwnd_render_target_Resize(
    iface: *mut ID2D1HwndRenderTarget,
    size: *const D2D1_SIZE_U,
) -> HRESULT {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);
    let mut dxgi_surface: *mut IDXGISurface1 = core::ptr::null_mut();
    let mut context: *mut ID2D1DeviceContext = core::ptr::null_mut();
    let mut bitmap: *mut ID2D1Bitmap1 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    ID2D1RenderTarget_QueryInterface(
        (*render_target).dxgi_target,
        core::ptr::addr_of!(IID_ID2D1DeviceContext),
        core::ptr::addr_of_mut!(context) as *mut *mut core::ffi::c_void,
    );
    ID2D1DeviceContext_SetTarget(context, core::ptr::null_mut());

    hr = IDXGISwapChain_ResizeBuffers(
        (*render_target).swapchain,
        1,
        (*size).width,
        (*size).height,
        DXGI_FORMAT_UNKNOWN,
        0,
    );
    if hr >= 0 {
        hr = IDXGISwapChain_GetBuffer(
            (*render_target).swapchain,
            0,
            core::ptr::addr_of!(IID_IDXGISurface1),
            core::ptr::addr_of_mut!(dxgi_surface) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            WARN!("Failed to get buffer, hr %#lx.\n", hr);
            ID2D1DeviceContext_Release(context);
            return hr;
        }

        hr = ID2D1DeviceContext_CreateBitmapFromDxgiSurface(
            context,
            dxgi_surface as *mut IDXGISurface,
            core::ptr::null::<D2D1_BITMAP_PROPERTIES1>(),
            core::ptr::addr_of_mut!(bitmap),
        );
        IDXGISurface1_Release(dxgi_surface);
        if hr < 0 {
            WARN!("Failed to create target bitmap, hr %#lx.\n", hr);
            ID2D1DeviceContext_Release(context);
            return hr;
        }

        ID2D1DeviceContext_SetTarget(context, bitmap as *mut ID2D1Image);
        ID2D1Bitmap1_Release(bitmap);
    }

    ID2D1DeviceContext_Release(context);

    return hr;
}
unsafe extern "system" fn d2d_hwnd_render_target_GetHwnd(iface: *mut ID2D1HwndRenderTarget) -> HWND {
    let render_target: *mut d2d_hwnd_render_target = impl_from_ID2D1HwndRenderTarget(iface);

    return (*render_target).hwnd;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_hwnd_render_target_init(
    render_target: *mut d2d_hwnd_render_target,
    factory: *mut ID2D1Factory1,
    d3d_device: *mut ID3D10Device1,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
    hwnd_rt_desc: *const D2D1_HWND_RENDER_TARGET_PROPERTIES,
) -> HRESULT {
    let mut dxgi_rt_desc: D2D1_RENDER_TARGET_PROPERTIES = core::mem::zeroed();
    let mut swapchain_desc: DXGI_SWAP_CHAIN_DESC = core::mem::zeroed();
    let mut dxgi_adapter: *mut IDXGIAdapter = core::ptr::null_mut();
    let mut dxgi_factory: *mut IDXGIFactory = core::ptr::null_mut();
    let mut dxgi_surface: *mut IDXGISurface = core::ptr::null_mut();
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut device: *mut ID2D1Device = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if IsWindow((*hwnd_rt_desc).hwnd) == 0 {
        return HRESULT_FROM_WIN32!(ERROR_INVALID_WINDOW_HANDLE);
    }

    (*render_target).ID2D1HwndRenderTarget_iface.lpVtbl =
        core::ptr::addr_of!(d2d_hwnd_render_target_vtbl) as *const ID2D1HwndRenderTargetVtbl;
    (*render_target).hwnd = (*hwnd_rt_desc).hwnd;
    (*render_target).sync_interval = if (*hwnd_rt_desc).presentOptions & D2D1_PRESENT_OPTIONS_IMMEDIATELY != 0 {
        0
    } else {
        1
    } as UINT;

    hr = ID3D10Device1_QueryInterface(
        d3d_device,
        core::ptr::addr_of!(IID_IDXGIDevice),
        core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get IDXGIDevice interface, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDXGIDevice_GetAdapter(dxgi_device, core::ptr::addr_of_mut!(dxgi_adapter));
    IDXGIDevice_Release(dxgi_device);
    if hr < 0 {
        WARN!("Failed to get IDXGIAdapter interface, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDXGIAdapter_GetParent(
        dxgi_adapter,
        core::ptr::addr_of!(IID_IDXGIFactory),
        core::ptr::addr_of_mut!(dxgi_factory) as *mut *mut core::ffi::c_void,
    );
    IDXGIAdapter_Release(dxgi_adapter);
    if hr < 0 {
        WARN!("Failed to get IDXGIFactory interface, hr %#lx.\n", hr);
        return hr;
    }

    dxgi_rt_desc = *desc;
    if dxgi_rt_desc.dpiX == 0.0f32 && dxgi_rt_desc.dpiY == 0.0f32 {
        ID2D1Factory1_GetDesktopDpi(
            factory,
            core::ptr::addr_of_mut!(dxgi_rt_desc.dpiX),
            core::ptr::addr_of_mut!(dxgi_rt_desc.dpiY),
        );
    }

    if dxgi_rt_desc.pixelFormat.format == DXGI_FORMAT_UNKNOWN {
        dxgi_rt_desc.pixelFormat.format = DXGI_FORMAT_B8G8R8A8_UNORM;
    }

    if dxgi_rt_desc.pixelFormat.alphaMode == D2D1_ALPHA_MODE_UNKNOWN {
        dxgi_rt_desc.pixelFormat.alphaMode = D2D1_ALPHA_MODE_IGNORE;
    }

    if dxgi_rt_desc.pixelFormat.alphaMode == D2D1_ALPHA_MODE_STRAIGHT {
        IDXGIFactory_Release(dxgi_factory);
        WARN!("Alpha mode %u is not supported.\n", dxgi_rt_desc.pixelFormat.alphaMode);
        return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
    }

    (*render_target).desc = dxgi_rt_desc;
    /* FIXME: should be resolved to either HW or SW type. */
    if (*render_target).desc.type_ == D2D1_RENDER_TARGET_TYPE_DEFAULT {
        (*render_target).desc.type_ = D2D1_RENDER_TARGET_TYPE_HARDWARE;
    }

    swapchain_desc.BufferDesc.Width = (*hwnd_rt_desc).pixelSize.width as UINT;
    swapchain_desc.BufferDesc.Height = (*hwnd_rt_desc).pixelSize.height as UINT;
    swapchain_desc.BufferDesc.RefreshRate.Numerator = 60;
    swapchain_desc.BufferDesc.RefreshRate.Denominator = 1;
    swapchain_desc.BufferDesc.Format = dxgi_rt_desc.pixelFormat.format;
    swapchain_desc.BufferDesc.ScanlineOrdering = DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED;
    swapchain_desc.BufferDesc.Scaling = DXGI_MODE_SCALING_UNSPECIFIED;
    swapchain_desc.SampleDesc.Count = 1;
    swapchain_desc.SampleDesc.Quality = 0;
    swapchain_desc.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    swapchain_desc.BufferCount = 1;
    swapchain_desc.OutputWindow = (*hwnd_rt_desc).hwnd;
    swapchain_desc.Windowed = (TRUE as i32);
    swapchain_desc.SwapEffect = if (*hwnd_rt_desc).presentOptions & D2D1_PRESENT_OPTIONS_RETAIN_CONTENTS != 0 {
        DXGI_SWAP_EFFECT_SEQUENTIAL
    } else {
        DXGI_SWAP_EFFECT_DISCARD
    };
    swapchain_desc.Flags = 0;
    if (*desc).usage & D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE != 0 {
        swapchain_desc.Flags = DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE;
    }

    hr = IDXGIFactory_CreateSwapChain(
        dxgi_factory,
        d3d_device as *mut IUnknown,
        core::ptr::addr_of_mut!(swapchain_desc),
        core::ptr::addr_of_mut!((*render_target).swapchain),
    );
    IDXGIFactory_Release(dxgi_factory);
    if hr < 0 {
        WARN!("Failed to create a swapchain, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDXGISwapChain_GetBuffer(
        (*render_target).swapchain,
        0,
        core::ptr::addr_of!(IID_IDXGISurface),
        core::ptr::addr_of_mut!(dxgi_surface) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get buffer, hr %#lx.\n", hr);
        IDXGISwapChain_Release((*render_target).swapchain);
        return hr;
    }

    (*render_target).ID2D1HwndRenderTarget_iface.lpVtbl =
        core::ptr::addr_of!(d2d_hwnd_render_target_vtbl) as *const ID2D1HwndRenderTargetVtbl;

    hr = IDXGISurface_GetDevice(
        dxgi_surface,
        core::ptr::addr_of!(IID_IDXGIDevice),
        core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get DXGI device, hr %#lx.\n", hr);
        IDXGISurface_Release(dxgi_surface);
        IDXGISwapChain_Release((*render_target).swapchain);
        return hr;
    }

    hr = d2d_factory_create_device(
        factory,
        dxgi_device,
        false,
        core::ptr::addr_of!(IID_ID2D1Device),
        core::ptr::addr_of_mut!(device) as *mut *mut core::ffi::c_void,
    );
    IDXGIDevice_Release(dxgi_device);
    if hr < 0 {
        WARN!("Failed to create D2D device, hr %#lx.\n", hr);
        IDXGISurface_Release(dxgi_surface);
        IDXGISwapChain_Release((*render_target).swapchain);
        return hr;
    }

    hr = d2d_d3d_create_render_target(
        unsafe_impl_from_ID2D1Device(device as *mut ID2D1Device1),
        dxgi_surface,
        core::ptr::addr_of_mut!((*render_target).ID2D1HwndRenderTarget_iface) as *mut IUnknown,
        core::ptr::addr_of!(d2d_hwnd_render_target_ops),
        core::ptr::addr_of_mut!(dxgi_rt_desc),
        core::ptr::addr_of_mut!((*render_target).dxgi_inner) as *mut *mut core::ffi::c_void,
    );
    IDXGISurface_Release(dxgi_surface);
    ID2D1Device_Release(device);
    if hr < 0 {
        WARN!("Failed to create DXGI surface render target, hr %#lx.\n", hr);
        IDXGISwapChain_Release((*render_target).swapchain);
        return hr;
    }

    hr = IUnknown_QueryInterface(
        (*render_target).dxgi_inner,
        core::ptr::addr_of!(IID_ID2D1RenderTarget),
        core::ptr::addr_of_mut!((*render_target).dxgi_target) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to retrieve ID2D1RenderTarget interface, hr %#lx.\n", hr);
        IUnknown_Release((*render_target).dxgi_inner);
        IDXGISwapChain_Release((*render_target).swapchain);
        return hr;
    }

    return S_OK;
}

// COM vtable tables — generated from hwnd_render_target.c by vtbl_gen.py
/// hwnd_render_target.c:744 `static const ID2D1HwndRenderTargetVtbl d2d_hwnd_render_target_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_hwnd_render_target_vtbl: ID2D1HwndRenderTargetVtbl = ID2D1HwndRenderTargetVtbl {
    QueryInterface: Some(d2d_hwnd_render_target_QueryInterface),
    AddRef: Some(d2d_hwnd_render_target_AddRef),
    Release: Some(d2d_hwnd_render_target_Release),
    GetFactory: Some(d2d_hwnd_render_target_GetFactory),
    CreateBitmap: Some(d2d_hwnd_render_target_CreateBitmap),
    CreateBitmapFromWicBitmap: Some(d2d_hwnd_render_target_CreateBitmapFromWicBitmap),
    CreateSharedBitmap: Some(d2d_hwnd_render_target_CreateSharedBitmap),
    CreateBitmapBrush: Some(d2d_hwnd_render_target_CreateBitmapBrush),
    CreateSolidColorBrush: Some(d2d_hwnd_render_target_CreateSolidColorBrush),
    CreateGradientStopCollection: Some(d2d_hwnd_render_target_CreateGradientStopCollection),
    CreateLinearGradientBrush: Some(d2d_hwnd_render_target_CreateLinearGradientBrush),
    CreateRadialGradientBrush: Some(d2d_hwnd_render_target_CreateRadialGradientBrush),
    CreateCompatibleRenderTarget: Some(d2d_hwnd_render_target_CreateCompatibleRenderTarget),
    CreateLayer: Some(d2d_hwnd_render_target_CreateLayer),
    CreateMesh: Some(d2d_hwnd_render_target_CreateMesh),
    DrawLine: Some(d2d_hwnd_render_target_DrawLine),
    DrawRectangle: Some(d2d_hwnd_render_target_DrawRectangle),
    FillRectangle: Some(d2d_hwnd_render_target_FillRectangle),
    DrawRoundedRectangle: Some(d2d_hwnd_render_target_DrawRoundedRectangle),
    FillRoundedRectangle: Some(d2d_hwnd_render_target_FillRoundedRectangle),
    DrawEllipse: Some(d2d_hwnd_render_target_DrawEllipse),
    FillEllipse: Some(d2d_hwnd_render_target_FillEllipse),
    DrawGeometry: Some(d2d_hwnd_render_target_DrawGeometry),
    FillGeometry: Some(d2d_hwnd_render_target_FillGeometry),
    FillMesh: Some(d2d_hwnd_render_target_FillMesh),
    FillOpacityMask: Some(d2d_hwnd_render_target_FillOpacityMask),
    DrawBitmap: Some(d2d_hwnd_render_target_DrawBitmap),
    DrawText: Some(d2d_hwnd_render_target_DrawText),
    DrawTextLayout: Some(d2d_hwnd_render_target_DrawTextLayout),
    DrawGlyphRun: Some(d2d_hwnd_render_target_DrawGlyphRun),
    SetTransform: Some(d2d_hwnd_render_target_SetTransform),
    GetTransform: Some(d2d_hwnd_render_target_GetTransform),
    SetAntialiasMode: Some(d2d_hwnd_render_target_SetAntialiasMode),
    GetAntialiasMode: Some(d2d_hwnd_render_target_GetAntialiasMode),
    SetTextAntialiasMode: Some(d2d_hwnd_render_target_SetTextAntialiasMode),
    GetTextAntialiasMode: Some(d2d_hwnd_render_target_GetTextAntialiasMode),
    SetTextRenderingParams: Some(d2d_hwnd_render_target_SetTextRenderingParams),
    GetTextRenderingParams: Some(d2d_hwnd_render_target_GetTextRenderingParams),
    SetTags: Some(d2d_hwnd_render_target_SetTags),
    GetTags: Some(d2d_hwnd_render_target_GetTags),
    PushLayer: Some(d2d_hwnd_render_target_PushLayer),
    PopLayer: Some(d2d_hwnd_render_target_PopLayer),
    Flush: Some(d2d_hwnd_render_target_Flush),
    SaveDrawingState: Some(d2d_hwnd_render_target_SaveDrawingState),
    RestoreDrawingState: Some(d2d_hwnd_render_target_RestoreDrawingState),
    PushAxisAlignedClip: Some(d2d_hwnd_render_target_PushAxisAlignedClip),
    PopAxisAlignedClip: Some(d2d_hwnd_render_target_PopAxisAlignedClip),
    Clear: Some(d2d_hwnd_render_target_Clear),
    BeginDraw: Some(d2d_hwnd_render_target_BeginDraw),
    EndDraw: Some(d2d_hwnd_render_target_EndDraw),
    GetPixelFormat: Some(d2d_hwnd_render_target_GetPixelFormat),
    SetDpi: Some(d2d_hwnd_render_target_SetDpi),
    GetDpi: Some(d2d_hwnd_render_target_GetDpi),
    GetSize: Some(d2d_hwnd_render_target_GetSize),
    GetPixelSize: Some(d2d_hwnd_render_target_GetPixelSize),
    GetMaximumBitmapSize: Some(d2d_hwnd_render_target_GetMaximumBitmapSize),
    IsSupported: Some(d2d_hwnd_render_target_IsSupported),
    CheckWindowState: Some(d2d_hwnd_render_target_CheckWindowState),
    Resize: Some(d2d_hwnd_render_target_Resize),
    GetHwnd: Some(d2d_hwnd_render_target_GetHwnd),
};
