use crate::d2d1::bitmap::unsafe_impl_from_ID2D1Bitmap;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d2d_dc_render_target_ops: d2d_device_context_ops = unsafe {
    d2d_device_context_ops {
        device_context_present: Some(
            d2d_dc_render_target_present as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        ),
    }
};

#[allow(non_snake_case)]


unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut d2d_dc_render_target {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_dc_render_target, ID2D1DCRenderTarget_iface)) as *mut d2d_dc_render_target;
}

unsafe extern "C" fn d2d_dc_render_target_present(mut outer_unknown: *mut IUnknown) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_IUnknown(outer_unknown);
    let mut dst_rect: *const RECT = core::ptr::addr_of!((*render_target).dst_rect);
    let mut empty_rect: RECT = core::mem::zeroed();
    let mut src_hdc: HDC = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*render_target).hdc.is_null() {
        return D2DERR_WRONG_STATE;
    }

    hr = IDXGISurface1_GetDC((*render_target).dxgi_surface, (FALSE) as BOOL, core::ptr::addr_of_mut!(src_hdc));
    if hr < 0 {
        WARN!("GetDC() failed, %#lx.\n", hr);
        return S_OK;
    }

    BitBlt(
        (*render_target).hdc,
        (*dst_rect).left,
        (*dst_rect).top,
        (*dst_rect).right - (*dst_rect).left,
        (*dst_rect).bottom - (*dst_rect).top,
        src_hdc,
        0,
        0,
        SRCCOPY,
    );

    SetRectEmpty(core::ptr::addr_of_mut!(empty_rect));
    IDXGISurface1_ReleaseDC((*render_target).dxgi_surface, core::ptr::addr_of_mut!(empty_rect));

    return S_OK;
}

unsafe extern "C" fn impl_from_ID2D1DCRenderTarget(iface: *mut ID2D1DCRenderTarget) -> *mut d2d_dc_render_target {
    return CONTAINING_RECORD!(iface, d2d_dc_render_target, ID2D1DCRenderTarget_iface);
}
unsafe extern "system" fn d2d_dc_render_target_QueryInterface(iface: *mut ID2D1DCRenderTarget, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DCRenderTarget)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RenderTarget)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1DCRenderTarget_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    return IUnknown_QueryInterface((*render_target).dxgi_inner, iid, out);
}

unsafe extern "system" fn d2d_dc_render_target_AddRef(iface: *mut ID2D1DCRenderTarget) -> ULONG {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut i32,
    ) as ULONG;

    return refcount;
}

unsafe extern "system" fn d2d_dc_render_target_Release(iface: *mut ID2D1DCRenderTarget) -> ULONG {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        IUnknown_Release((*render_target).dxgi_inner);
        if !(*render_target).dxgi_surface.is_null() {
            IDXGISurface1_Release((*render_target).dxgi_surface);
        }
        ID3D10Device1_Release((*render_target).d3d_device);
        free(render_target as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_dc_render_target_GetFactory(iface: *mut ID2D1DCRenderTarget, factory: *mut *mut ID2D1Factory) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    TRACE!("iface %p, factory %p.\n", iface, factory);

    ID2D1RenderTarget_GetFactory((*render_target).dxgi_target, factory);
}

unsafe extern "system" fn d2d_dc_render_target_CreateBitmap(
    iface: *mut ID2D1DCRenderTarget,
    size: D2D1_SIZE_U,
    src_data: *const ::core::ffi::c_void,
    pitch: UINT32,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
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

unsafe extern "system" fn d2d_dc_render_target_CreateBitmapFromWicBitmap(
    iface: *mut ID2D1DCRenderTarget,
    bitmap_source: *mut IWICBitmapSource,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    return ID2D1RenderTarget_CreateBitmapFromWicBitmap(
        (*render_target).dxgi_target,
        bitmap_source,
        desc,
        bitmap,
    );
}

unsafe extern "system" fn d2d_dc_render_target_CreateSharedBitmap(
    mut iface: *mut ID2D1DCRenderTarget,
    iid: *const IID,
    mut data: *mut ::core::ffi::c_void,
    mut desc: *const D2D1_BITMAP_PROPERTIES,
    mut bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, iid %s, data %p, desc %p, bitmap %p.\n", iface, debugstr_guid(iid as *const _GUID), data, desc, bitmap);
    return ID2D1RenderTarget_CreateSharedBitmap(
        (*render_target).dxgi_target,
        iid,
        data,
        desc,
        bitmap,
    );
}

unsafe extern "system" fn d2d_dc_render_target_CreateBitmapBrush(
    iface: *mut ID2D1DCRenderTarget,
    bitmap: *mut ID2D1Bitmap,
    bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1BitmapBrush,
) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, bitmap %p, bitmap_brush_desc %p, brush_desc %p, brush %p.\n", iface, bitmap, bitmap_brush_desc, brush_desc, brush);
    return ID2D1RenderTarget_CreateBitmapBrush(
        (*render_target).dxgi_target,
        bitmap,
        bitmap_brush_desc,
        brush_desc,
        brush,
    );
}
unsafe extern "system" fn d2d_dc_render_target_CreateSolidColorBrush(iface: *mut ID2D1DCRenderTarget, color: *const D2D1_COLOR_F, desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut ID2D1SolidColorBrush) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    return ID2D1RenderTarget_CreateSolidColorBrush((*render_target).dxgi_target, color, desc, brush);
}

unsafe extern "system" fn d2d_dc_render_target_CreateGradientStopCollection(
    iface: *mut ID2D1DCRenderTarget,
    stops: *const D2D1_GRADIENT_STOP,
    stop_count: UINT32,
    gamma: D2D1_GAMMA,
    extend_mode: D2D1_EXTEND_MODE,
    gradient: *mut *mut ID2D1GradientStopCollection,
) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    return ID2D1RenderTarget_CreateGradientStopCollection(
        (*render_target).dxgi_target,
        stops,
        stop_count,
        gamma,
        extend_mode,
        gradient,
    );
}

unsafe extern "system" fn d2d_dc_render_target_CreateLinearGradientBrush(iface: *mut ID2D1DCRenderTarget, gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, gradient: *mut ID2D1GradientStopCollection, brush: *mut *mut ID2D1LinearGradientBrush) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    return ID2D1RenderTarget_CreateLinearGradientBrush((*render_target).dxgi_target, gradient_brush_desc, brush_desc, gradient, brush);
}

unsafe extern "system" fn d2d_dc_render_target_CreateRadialGradientBrush(iface: *mut ID2D1DCRenderTarget, gradient_brush_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, gradient: *mut ID2D1GradientStopCollection, brush: *mut *mut ID2D1RadialGradientBrush) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    return ID2D1RenderTarget_CreateRadialGradientBrush((*render_target).dxgi_target, gradient_brush_desc, brush_desc, gradient, brush);
}
unsafe extern "system" fn d2d_dc_render_target_CreateCompatibleRenderTarget(
    iface: *mut ID2D1DCRenderTarget,
    size: *const D2D1_SIZE_F,
    pixel_size: *const D2D1_SIZE_U,
    format: *const D2D1_PIXEL_FORMAT,
    options: D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS,
    render_target: *mut *mut ID2D1BitmapRenderTarget,
) -> HRESULT {
    let mut rt: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    WINE_TRACE!("iface %p, size %p, pixel_size %p, format %p, options %#x, render_target %p,\n", iface, size, pixel_size, format, options as u32, render_target);

    return ID2D1RenderTarget_CreateCompatibleRenderTarget(
        (*rt).dxgi_target,
        size,
        pixel_size,
        format,
        options,
        render_target,
    );
}

unsafe extern "system" fn d2d_dc_render_target_CreateLayer(iface: *mut ID2D1DCRenderTarget, size: *const D2D1_SIZE_F, layer: *mut *mut ID2D1Layer) -> HRESULT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    TRACE!("iface %p, size %p, layer %p.\n", iface, size, layer);

    return ID2D1RenderTarget_CreateLayer((*render_target).dxgi_target, size, layer);
}
unsafe extern "system" fn d2d_dc_render_target_CreateMesh(iface: *mut ID2D1DCRenderTarget, mesh: *mut *mut ID2D1Mesh) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    TRACE!("iface %p, mesh %p.\n", iface, mesh);

    return ID2D1RenderTarget_CreateMesh((*render_target).dxgi_target, mesh);
}

unsafe extern "system" fn d2d_dc_render_target_DrawLine(
    mut iface: *mut ID2D1DCRenderTarget,
    mut p0: D2D1_POINT_2F,
    mut p1: D2D1_POINT_2F,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: f32,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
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
unsafe extern "system" fn d2d_dc_render_target_DrawRectangle(
    mut iface: *mut ID2D1DCRenderTarget,
    mut rect: *const D2D1_RECT_F,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: f32,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %s, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, debug_d2d_rect_f(rect), brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawRectangle(
        (*render_target).dxgi_target,
        rect,
        brush,
        stroke_width,
        stroke_style,
    );
}
unsafe extern "system" fn d2d_dc_render_target_FillRectangle(
    mut iface: *mut ID2D1DCRenderTarget,
    mut rect: *const D2D1_RECT_F,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %s, brush %p.\n", iface, debug_d2d_rect_f(rect), brush);
    ID2D1RenderTarget_FillRectangle((*render_target).dxgi_target, rect, brush);
}

unsafe extern "system" fn d2d_dc_render_target_DrawRoundedRectangle(
    iface: *mut ID2D1DCRenderTarget,
    rect: *const D2D1_ROUNDED_RECT,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, rect %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, rect, brush, stroke_width as ::core::ffi::c_double, stroke_style);
    ID2D1RenderTarget_DrawRoundedRectangle(
        (*render_target).dxgi_target,
        rect,
        brush,
        stroke_width,
        stroke_style,
    );
}

unsafe extern "system" fn d2d_dc_render_target_FillRoundedRectangle(iface: *mut ID2D1DCRenderTarget, rect: *const D2D1_ROUNDED_RECT, brush: *mut ID2D1Brush) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    ID2D1RenderTarget_FillRoundedRectangle((*render_target).dxgi_target, rect, brush);
}
unsafe extern "system" fn d2d_dc_render_target_DrawEllipse(
    mut iface: *mut ID2D1DCRenderTarget,
    mut ellipse: *const D2D1_ELLIPSE,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: ::core::ffi::c_float,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, ellipse %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, ellipse, brush, stroke_width as ::core::ffi::c_double, stroke_style);
    ID2D1RenderTarget_DrawEllipse(
        (*render_target).dxgi_target,
        ellipse,
        brush,
        stroke_width,
        stroke_style,
    );
}
unsafe extern "system" fn d2d_dc_render_target_FillEllipse(
    mut iface: *mut ID2D1DCRenderTarget,
    mut ellipse: *const D2D1_ELLIPSE,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, ellipse %p, brush %p.\n", iface, ellipse, brush);
    ID2D1RenderTarget_FillEllipse((*render_target).dxgi_target, ellipse, brush);
}

unsafe extern "system" fn d2d_dc_render_target_DrawGeometry(
    iface: *mut ID2D1DCRenderTarget,
    geometry: *mut ID2D1Geometry,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, geometry %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, geometry, brush, stroke_width as f64, stroke_style);
    ID2D1RenderTarget_DrawGeometry(
        (*render_target).dxgi_target,
        geometry,
        brush,
        stroke_width,
        stroke_style,
    );
}
unsafe extern "system" fn d2d_dc_render_target_FillGeometry(
    mut iface: *mut ID2D1DCRenderTarget,
    mut geometry: *mut ID2D1Geometry,
    mut brush: *mut ID2D1Brush,
    mut opacity_brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, geometry %p, brush %p, opacity_brush %p.\n", iface, geometry, brush, opacity_brush);
    ID2D1RenderTarget_FillGeometry((*render_target).dxgi_target, geometry, brush, opacity_brush);
}

unsafe extern "system" fn d2d_dc_render_target_FillMesh(
    mut iface: *mut ID2D1DCRenderTarget,
    mut mesh: *mut ID2D1Mesh,
    mut brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    TRACE!(
        "iface %p, mesh %p, brush %p.\n",
        iface,
        mesh,
        brush
    );
    ID2D1RenderTarget_FillMesh((*render_target).dxgi_target, mesh, brush);
}
unsafe extern "system" fn d2d_dc_render_target_FillOpacityMask(
    mut iface: *mut ID2D1DCRenderTarget,
    mut mask: *mut ID2D1Bitmap,
    mut brush: *mut ID2D1Brush,
    mut content: D2D1_OPACITY_MASK_CONTENT,
    mut dst_rect: *const D2D1_RECT_F,
    mut src_rect: *const D2D1_RECT_F,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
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
unsafe extern "system" fn d2d_dc_render_target_DrawBitmap(
    mut iface: *mut ID2D1DCRenderTarget,
    mut bitmap: *mut ID2D1Bitmap,
    mut dst_rect: *const D2D1_RECT_F,
    mut opacity: f32,
    mut interpolation_mode: D2D1_BITMAP_INTERPOLATION_MODE,
    mut src_rect: *const D2D1_RECT_F,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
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

unsafe extern "system" fn d2d_dc_render_target_DrawText(
    iface: *mut ID2D1DCRenderTarget,
    string: *const WCHAR,
    string_len: UINT32,
    text_format: *mut IDWriteTextFormat,
    layout_rect: *const D2D1_RECT_F,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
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

unsafe extern "system" fn d2d_dc_render_target_DrawTextLayout(
    iface: *mut ID2D1DCRenderTarget,
    origin: D2D1_POINT_2F,
    layout: *mut IDWriteTextLayout,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
) {
    let mut origin = origin;
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, origin %s, layout %p, brush %p, options %#x.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(origin)), layout, brush, options as ::core::ffi::c_uint);
    ID2D1RenderTarget_DrawTextLayout((*render_target).dxgi_target, origin, layout, brush, options);
}
unsafe extern "system" fn d2d_dc_render_target_DrawGlyphRun(
    iface: *mut ID2D1DCRenderTarget,
    baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    brush: *mut ID2D1Brush,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    ID2D1RenderTarget_DrawGlyphRun(
        (*render_target).dxgi_target,
        baseline_origin,
        glyph_run,
        brush,
        measuring_mode,
    );
}
unsafe extern "system" fn d2d_dc_render_target_SetTransform(
    mut iface: *mut ID2D1DCRenderTarget,
    mut transform: *const D2D1_MATRIX_3X2_F,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, transform %p.\n", iface, transform);
    ID2D1RenderTarget_SetTransform((*render_target).dxgi_target, transform);
}

unsafe extern "system" fn d2d_dc_render_target_GetTransform(
    iface: *mut ID2D1DCRenderTarget,
    transform: *mut D2D1_MATRIX_3X2_F,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    ID2D1RenderTarget_GetTransform((*render_target).dxgi_target, transform);
}

unsafe extern "system" fn d2d_dc_render_target_SetAntialiasMode(
    iface: *mut ID2D1DCRenderTarget,
    antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    ID2D1RenderTarget_SetAntialiasMode((*render_target).dxgi_target, antialias_mode);
}
unsafe extern "system" fn d2d_dc_render_target_GetAntialiasMode(
    mut iface: *mut ID2D1DCRenderTarget,
) -> D2D1_ANTIALIAS_MODE {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1RenderTarget_GetAntialiasMode((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_dc_render_target_SetTextAntialiasMode(
    iface: *mut ID2D1DCRenderTarget,
    antialias_mode: D2D1_TEXT_ANTIALIAS_MODE,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, antialias_mode %#x.\n", iface, antialias_mode as u32);
    ID2D1RenderTarget_SetTextAntialiasMode((*render_target).dxgi_target, antialias_mode);
}

unsafe extern "system" fn d2d_dc_render_target_GetTextAntialiasMode(iface: *mut ID2D1DCRenderTarget) -> D2D1_TEXT_ANTIALIAS_MODE {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1RenderTarget_GetTextAntialiasMode((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_dc_render_target_SetTextRenderingParams(
    mut iface: *mut ID2D1DCRenderTarget,
    mut text_rendering_params: *mut IDWriteRenderingParams,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, text_rendering_params %p.\n", iface, text_rendering_params);
    ID2D1RenderTarget_SetTextRenderingParams((*render_target).dxgi_target, text_rendering_params);
}

unsafe extern "system" fn d2d_dc_render_target_GetTextRenderingParams(
    iface: *mut ID2D1DCRenderTarget,
    text_rendering_params: *mut *mut IDWriteRenderingParams,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, text_rendering_params %p.\n", iface, text_rendering_params);
    ID2D1RenderTarget_GetTextRenderingParams((*render_target).dxgi_target, text_rendering_params);
}
unsafe extern "system" fn d2d_dc_render_target_SetTags(
    iface: *mut ID2D1DCRenderTarget,
    tag1: D2D1_TAG,
    tag2: D2D1_TAG,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    WINE_TRACE!("iface %p, tag1 %s, tag2 %s.\n", iface, wine_dbgstr_longlong(tag1 as ULONGLONG), wine_dbgstr_longlong(tag2 as ULONGLONG));

    ID2D1RenderTarget_SetTags((*render_target).dxgi_target, tag1, tag2);
}

unsafe extern "system" fn d2d_dc_render_target_GetTags(
    mut iface: *mut ID2D1DCRenderTarget,
    mut tag1: *mut D2D1_TAG,
    mut tag2: *mut D2D1_TAG,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    ID2D1RenderTarget_GetTags((*render_target).dxgi_target, tag1, tag2);
}

unsafe extern "system" fn d2d_dc_render_target_PushLayer(
    iface: *mut ID2D1DCRenderTarget,
    layer_parameters: *const D2D1_LAYER_PARAMETERS,
    layer: *mut ID2D1Layer,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    TRACE!(
        "iface %p, layer_parameters %p, layer %p.\n",
        iface,
        layer_parameters,
        layer
    );

    ID2D1RenderTarget_PushLayer((*render_target).dxgi_target, layer_parameters, layer);
}

unsafe extern "system" fn d2d_dc_render_target_PopLayer(iface: *mut ID2D1DCRenderTarget) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    ID2D1RenderTarget_PopLayer((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_dc_render_target_Flush(
    iface: *mut ID2D1DCRenderTarget,
    tag1: *mut D2D1_TAG,
    tag2: *mut D2D1_TAG,
) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    return ID2D1RenderTarget_Flush((*render_target).dxgi_target, tag1, tag2);
}

unsafe extern "system" fn d2d_dc_render_target_SaveDrawingState(
    iface: *mut ID2D1DCRenderTarget,
    state_block: *mut ID2D1DrawingStateBlock,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, state_block %p.\n", iface, state_block);
    ID2D1RenderTarget_SaveDrawingState((*render_target).dxgi_target, state_block);
}
unsafe extern "system" fn d2d_dc_render_target_RestoreDrawingState(
    mut iface: *mut ID2D1DCRenderTarget,
    mut state_block: *mut ID2D1DrawingStateBlock,
) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, state_block %p.\n", iface, state_block);
    ID2D1RenderTarget_RestoreDrawingState((*render_target).dxgi_target, state_block);
}

unsafe extern "system" fn d2d_dc_render_target_PushAxisAlignedClip(
    iface: *mut ID2D1DCRenderTarget,
    clip_rect: *const D2D1_RECT_F,
    antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    ID2D1RenderTarget_PushAxisAlignedClip((*render_target).dxgi_target, clip_rect, antialias_mode);
}
unsafe extern "system" fn d2d_dc_render_target_PopAxisAlignedClip(mut iface: *mut ID2D1DCRenderTarget) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p.\n", iface);
    ID2D1RenderTarget_PopAxisAlignedClip((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_dc_render_target_Clear(iface: *mut ID2D1DCRenderTarget, color: *const D2D1_COLOR_F) {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    ID2D1RenderTarget_Clear((*render_target).dxgi_target, color);
}

unsafe extern "system" fn d2d_dc_render_target_BeginDraw(mut iface: *mut ID2D1DCRenderTarget) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    TRACE!("iface %p.\n", iface);
    ID2D1RenderTarget_BeginDraw((*render_target).dxgi_target);
}

unsafe extern "system" fn d2d_dc_render_target_EndDraw(
    iface: *mut ID2D1DCRenderTarget,
    tag1: *mut D2D1_TAG,
    tag2: *mut D2D1_TAG,
) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    return ID2D1RenderTarget_EndDraw((*render_target).dxgi_target, tag1, tag2);
}
unsafe extern "system" fn d2d_dc_render_target_GetPixelFormat(
    mut iface: *mut ID2D1DCRenderTarget,
    mut format: *mut D2D1_PIXEL_FORMAT,
) -> *mut D2D1_PIXEL_FORMAT {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    *format = ID2D1RenderTarget_GetPixelFormat((*render_target).dxgi_target);
    return format;
}
unsafe extern "system" fn d2d_dc_render_target_SetDpi(iface: *mut ID2D1DCRenderTarget, dpi_x: f32, dpi_y: f32) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, dpi_x %.8e, dpi_y %.8e.\n", iface, dpi_x as f64, dpi_y as f64);
    ID2D1RenderTarget_SetDpi((*render_target).dxgi_target, dpi_x, dpi_y);
}

unsafe extern "system" fn d2d_dc_render_target_GetDpi(iface: *mut ID2D1DCRenderTarget, dpi_x: *mut f32, dpi_y: *mut f32) {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    TRACE!("iface %p, dpi_x %p, dpi_y %p.\n", iface, dpi_x, dpi_y);
    ID2D1RenderTarget_GetDpi((*render_target).dxgi_target, dpi_x, dpi_y);
}
unsafe extern "system" fn d2d_dc_render_target_GetSize(
    mut iface: *mut ID2D1DCRenderTarget,
    mut size: *mut D2D1_SIZE_F,
) -> *mut D2D1_SIZE_F {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    TRACE!("iface %p, size %p.\n", iface, size);
    if !(*render_target).hdc.is_null() {
        *size = ID2D1RenderTarget_GetSize((*render_target).dxgi_target);
    } else {
        (*size).height = 0.0f32;
        (*size).width = (*size).height;
    }
    return size;
}
unsafe extern "system" fn d2d_dc_render_target_GetPixelSize(
    mut iface: *mut ID2D1DCRenderTarget,
    mut pixel_size: *mut D2D1_SIZE_U,
) -> *mut D2D1_SIZE_U {
    let mut render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    WINE_TRACE!("iface %p, pixel_size %p.\n", iface, pixel_size);
    if !(*render_target).hdc.is_null() {
        *pixel_size = ID2D1RenderTarget_GetPixelSize((*render_target).dxgi_target);
    } else {
        (*pixel_size).height = 0;
        (*pixel_size).width = (*pixel_size).height;
    }
    return pixel_size;
}
unsafe extern "system" fn d2d_dc_render_target_GetMaximumBitmapSize(iface: *mut ID2D1DCRenderTarget) -> UINT32 {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);

    TRACE!("iface %p.\n", iface);

    return ID2D1RenderTarget_GetMaximumBitmapSize((*render_target).dxgi_target);
}
unsafe extern "system" fn d2d_dc_render_target_IsSupported(iface: *mut ID2D1DCRenderTarget, desc: *const D2D1_RENDER_TARGET_PROPERTIES) -> BOOL {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    let target_desc: *const D2D1_RENDER_TARGET_PROPERTIES = core::ptr::addr_of!((*render_target).desc);
    let mut pixel_format: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT {
        format: DXGI_FORMAT_UNKNOWN,
        alphaMode: D2D1_ALPHA_MODE_UNKNOWN,
    };

    TRACE!("iface %p, desc %p.\n", iface, desc);

    if (*desc).type_ != D2D1_RENDER_TARGET_TYPE_DEFAULT
        && (*target_desc).type_ != (*desc).type_
    {
        return (FALSE) as BOOL;
    }

    pixel_format = ID2D1RenderTarget_GetPixelFormat((*render_target).dxgi_target);

    if (*desc).pixelFormat.format != DXGI_FORMAT_UNKNOWN
        && pixel_format.format != (*desc).pixelFormat.format
    {
        return (FALSE) as BOOL;
    }

    if (*desc).pixelFormat.alphaMode != D2D1_ALPHA_MODE_UNKNOWN
        && pixel_format.alphaMode != (*desc).pixelFormat.alphaMode
    {
        return (FALSE) as BOOL;
    }

    return (((*target_desc).usage & (*desc).usage) == (*desc).usage) as BOOL;
}

unsafe extern "system" fn d2d_dc_render_target_BindDC(iface: *mut ID2D1DCRenderTarget, hdc: HDC, rect: *const RECT) -> HRESULT {
    let render_target: *mut d2d_dc_render_target = impl_from_ID2D1DCRenderTarget(iface);
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed();
    let mut bitmap_impl: *mut d2d_bitmap;
    let mut dxgi_surface: *mut IDXGISurface1;
    let mut context: *mut ID2D1DeviceContext = core::ptr::null_mut();
    let mut bitmap_size: D2D1_SIZE_U = core::mem::zeroed();
    let mut bitmap: *mut ID2D1Bitmap = core::ptr::null_mut();
    let mut obj_type: DWORD;
    let mut hr: HRESULT;

    TRACE!("iface %p, hdc %p, rect %s.\n", iface, hdc, wine_dbgstr_rect(rect));

    obj_type = GetObjectType(hdc as HGDIOBJ);
    if obj_type != OBJ_DC && obj_type != OBJ_ENHMETADC && obj_type != OBJ_MEMDC {
        return E_INVALIDARG;
    }

    /* Switch dxgi target to new surface. */
    ID2D1RenderTarget_QueryInterface((*render_target).dxgi_target, &raw const IID_ID2D1DeviceContext, core::ptr::addr_of_mut!(context) as *mut *mut core::ffi::c_void);

    bitmap_size.width = ((*rect).right - (*rect).left) as UINT32;
    bitmap_size.height = ((*rect).bottom - (*rect).top) as UINT32;

    memset(core::ptr::addr_of_mut!(bitmap_desc) as *mut core::ffi::c_void, 0, core::mem::size_of::<D2D1_BITMAP_PROPERTIES1>());
    bitmap_desc.pixelFormat = (*render_target).desc.pixelFormat;
    bitmap_desc.bitmapOptions = (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW | D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE) as D2D1_BITMAP_OPTIONS;
    hr = ID2D1DeviceContext_CreateBitmap(
        context,
        bitmap_size,
        core::ptr::null(),
        0,
        core::ptr::addr_of_mut!(bitmap_desc),
        (core::ptr::addr_of_mut!(bitmap) as *mut *mut ID2D1Bitmap1).cast(),
    );
    if hr < 0 {
        WARN!("Failed to create target bitmap, hr %#lx.\n", hr);
        ID2D1DeviceContext_Release(context);
        return hr;
    }

    bitmap_impl = unsafe_impl_from_ID2D1Bitmap(bitmap);
    dxgi_surface = core::ptr::null_mut();
    ID3D11Resource_QueryInterface((*bitmap_impl).resource, &raw const IID_IDXGISurface1, core::ptr::addr_of_mut!(dxgi_surface) as *mut *mut core::ffi::c_void);

    ID2D1DeviceContext_SetTarget(context, bitmap as *mut ID2D1Image);
    ID2D1Bitmap_Release(bitmap);
    ID2D1DeviceContext_Release(context);

    if !(*render_target).dxgi_surface.is_null() {
        IDXGISurface1_Release((*render_target).dxgi_surface);
    }
    (*render_target).dxgi_surface = dxgi_surface;

    (*render_target).hdc = hdc;
    (*render_target).dst_rect = *rect;

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_dc_render_target_init(render_target: *mut d2d_dc_render_target, factory: *mut ID2D1Factory1, d3d_device: *mut ID3D10Device1, desc: *const D2D1_RENDER_TARGET_PROPERTIES) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut::<IDXGIDevice>();
    let mut device: *mut ID2D1Device = core::ptr::null_mut::<ID2D1Device>();
    let mut hr: HRESULT;

    (*render_target).ID2D1DCRenderTarget_iface.lpVtbl =
        core::ptr::addr_of!(d2d_dc_render_target_vtbl) as *const ID2D1DCRenderTargetVtbl;

    /* Set with BindDC(). */
    SetRectEmpty(core::ptr::addr_of_mut!((*render_target).dst_rect));
    (*render_target).hdc = core::ptr::null_mut();

    (*render_target).desc = *desc;
    (*render_target).desc.usage |= D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE;

    's_64: {
        match (*desc).pixelFormat.format {
            DXGI_FORMAT_B8G8R8A8_UNORM => {
                if (*desc).pixelFormat.alphaMode == D2D1_ALPHA_MODE_PREMULTIPLIED
                    || (*desc).pixelFormat.alphaMode == D2D1_ALPHA_MODE_IGNORE
                {
                    break 's_64;
                }
            }
            _ => {}
        }
        FIXME!(
            "Unhandled format %#x, alpha mode %u.\n",
            (*desc).pixelFormat.format,
            (*desc).pixelFormat.alphaMode
        );
        return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
    }

    hr = ID3D10Device1_QueryInterface(
        d3d_device,
        core::ptr::addr_of!(IID_IDXGIDevice),
        core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get DXGI device interface, hr %#lx.\n", hr);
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
        return hr;
    }

    hr = d2d_d3d_create_render_target(
        unsafe_impl_from_ID2D1Device(device as *mut ID2D1Device1),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*render_target).ID2D1DCRenderTarget_iface) as *mut IUnknown,
        core::ptr::addr_of!(d2d_dc_render_target_ops),
        desc,
        core::ptr::addr_of_mut!((*render_target).dxgi_inner) as *mut *mut core::ffi::c_void,
    );
    ID2D1Device_Release(device);
    if hr < 0 {
        WARN!("Failed to create DXGI surface render target, hr %#lx.\n", hr);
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
        return hr;
    }

    (*render_target).d3d_device = d3d_device;
    ID3D10Device1_AddRef((*render_target).d3d_device);

    return S_OK;
}

// COM vtable tables — generated from dc_render_target.c by vtbl_gen.py
/// dc_render_target.c:758 `static const ID2D1DCRenderTargetVtbl d2d_dc_render_target_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_dc_render_target_vtbl: ID2D1DCRenderTargetVtbl = ID2D1DCRenderTargetVtbl {
    QueryInterface: Some(d2d_dc_render_target_QueryInterface),
    AddRef: Some(d2d_dc_render_target_AddRef),
    Release: Some(d2d_dc_render_target_Release),
    GetFactory: Some(d2d_dc_render_target_GetFactory),
    CreateBitmap: Some(d2d_dc_render_target_CreateBitmap),
    CreateBitmapFromWicBitmap: Some(d2d_dc_render_target_CreateBitmapFromWicBitmap),
    CreateSharedBitmap: Some(d2d_dc_render_target_CreateSharedBitmap),
    CreateBitmapBrush: Some(d2d_dc_render_target_CreateBitmapBrush),
    CreateSolidColorBrush: Some(d2d_dc_render_target_CreateSolidColorBrush),
    CreateGradientStopCollection: Some(d2d_dc_render_target_CreateGradientStopCollection),
    CreateLinearGradientBrush: Some(d2d_dc_render_target_CreateLinearGradientBrush),
    CreateRadialGradientBrush: Some(d2d_dc_render_target_CreateRadialGradientBrush),
    CreateCompatibleRenderTarget: Some(d2d_dc_render_target_CreateCompatibleRenderTarget),
    CreateLayer: Some(d2d_dc_render_target_CreateLayer),
    CreateMesh: Some(d2d_dc_render_target_CreateMesh),
    DrawLine: Some(d2d_dc_render_target_DrawLine),
    DrawRectangle: Some(d2d_dc_render_target_DrawRectangle),
    FillRectangle: Some(d2d_dc_render_target_FillRectangle),
    DrawRoundedRectangle: Some(d2d_dc_render_target_DrawRoundedRectangle),
    FillRoundedRectangle: Some(d2d_dc_render_target_FillRoundedRectangle),
    DrawEllipse: Some(d2d_dc_render_target_DrawEllipse),
    FillEllipse: Some(d2d_dc_render_target_FillEllipse),
    DrawGeometry: Some(d2d_dc_render_target_DrawGeometry),
    FillGeometry: Some(d2d_dc_render_target_FillGeometry),
    FillMesh: Some(d2d_dc_render_target_FillMesh),
    FillOpacityMask: Some(d2d_dc_render_target_FillOpacityMask),
    DrawBitmap: Some(d2d_dc_render_target_DrawBitmap),
    DrawText: Some(d2d_dc_render_target_DrawText),
    DrawTextLayout: Some(d2d_dc_render_target_DrawTextLayout),
    DrawGlyphRun: Some(d2d_dc_render_target_DrawGlyphRun),
    SetTransform: Some(d2d_dc_render_target_SetTransform),
    GetTransform: Some(d2d_dc_render_target_GetTransform),
    SetAntialiasMode: Some(d2d_dc_render_target_SetAntialiasMode),
    GetAntialiasMode: Some(d2d_dc_render_target_GetAntialiasMode),
    SetTextAntialiasMode: Some(d2d_dc_render_target_SetTextAntialiasMode),
    GetTextAntialiasMode: Some(d2d_dc_render_target_GetTextAntialiasMode),
    SetTextRenderingParams: Some(d2d_dc_render_target_SetTextRenderingParams),
    GetTextRenderingParams: Some(d2d_dc_render_target_GetTextRenderingParams),
    SetTags: Some(d2d_dc_render_target_SetTags),
    GetTags: Some(d2d_dc_render_target_GetTags),
    PushLayer: Some(d2d_dc_render_target_PushLayer),
    PopLayer: Some(d2d_dc_render_target_PopLayer),
    Flush: Some(d2d_dc_render_target_Flush),
    SaveDrawingState: Some(d2d_dc_render_target_SaveDrawingState),
    RestoreDrawingState: Some(d2d_dc_render_target_RestoreDrawingState),
    PushAxisAlignedClip: Some(d2d_dc_render_target_PushAxisAlignedClip),
    PopAxisAlignedClip: Some(d2d_dc_render_target_PopAxisAlignedClip),
    Clear: Some(d2d_dc_render_target_Clear),
    BeginDraw: Some(d2d_dc_render_target_BeginDraw),
    EndDraw: Some(d2d_dc_render_target_EndDraw),
    GetPixelFormat: Some(d2d_dc_render_target_GetPixelFormat),
    SetDpi: Some(d2d_dc_render_target_SetDpi),
    GetDpi: Some(d2d_dc_render_target_GetDpi),
    GetSize: Some(d2d_dc_render_target_GetSize),
    GetPixelSize: Some(d2d_dc_render_target_GetPixelSize),
    GetMaximumBitmapSize: Some(d2d_dc_render_target_GetMaximumBitmapSize),
    IsSupported: Some(d2d_dc_render_target_IsSupported),
    BindDC: Some(d2d_dc_render_target_BindDC),
};
