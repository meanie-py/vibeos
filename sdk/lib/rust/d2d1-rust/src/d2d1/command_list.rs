use crate::d2d1::brush::unsafe_impl_from_ID2D1Brush;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(d2d);

pub const D2D_COMMAND_LIST_HAS_NULL_TEXT_RENDERING_PARAMS: i32 = 0x1;

pub type d2d_command_list_flags = i32;

pub type d2d_command_type = i32;
pub const D2D_COMMAND_SET_ANTIALIAS_MODE: i32 = 0;
pub const D2D_COMMAND_SET_TAGS: i32 = 1;
pub const D2D_COMMAND_SET_TEXT_ANTIALIAS_MODE: i32 = 2;
pub const D2D_COMMAND_SET_TEXT_RENDERING_PARAMS: i32 = 3;
pub const D2D_COMMAND_SET_TRANSFORM: i32 = 4;
pub const D2D_COMMAND_SET_PRIMITIVE_BLEND: i32 = 5;
pub const D2D_COMMAND_SET_UNIT_MODE: i32 = 6;
pub const D2D_COMMAND_CLEAR: i32 = 7;
pub const D2D_COMMAND_DRAW_GLYPH_RUN: i32 = 8;
pub const D2D_COMMAND_DRAW_LINE: i32 = 9;
pub const D2D_COMMAND_DRAW_GEOMETRY: i32 = 10;
pub const D2D_COMMAND_DRAW_RECTANGLE: i32 = 11;
pub const D2D_COMMAND_DRAW_BITMAP: i32 = 12;
pub const D2D_COMMAND_DRAW_IMAGE: i32 = 13;
pub const D2D_COMMAND_FILL_MESH: i32 = 14;
pub const D2D_COMMAND_FILL_OPACITY_MASK: i32 = 15;
pub const D2D_COMMAND_FILL_GEOMETRY: i32 = 16;
pub const D2D_COMMAND_FILL_RECTANGLE: i32 = 17;
pub const D2D_COMMAND_PUSH_CLIP: i32 = 18;
pub const D2D_COMMAND_PUSH_LAYER: i32 = 19;
pub const D2D_COMMAND_POP_CLIP: i32 = 20;
pub const D2D_COMMAND_POP_LAYER: i32 = 21;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command {
    pub op: d2d_command_type,
    pub size: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_set_antialias_mode {
    pub c: d2d_command,
    pub mode: D2D1_ANTIALIAS_MODE,
}

#[repr(C)]
pub struct d2d_command_set_tags {
    pub c: d2d_command,
    pub tag1: D2D1_TAG,
    pub tag2: D2D1_TAG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_set_text_antialias_mode {
    pub c: d2d_command,
    pub mode: D2D1_TEXT_ANTIALIAS_MODE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_set_text_rendering_params {
    pub c: d2d_command,
    pub params: *mut IDWriteRenderingParams,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_set_transform {
    pub c: d2d_command,
    pub transform: D2D1_MATRIX_3X2_F,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_set_primitive_blend {
    pub c: d2d_command,
    pub primitive_blend: D2D1_PRIMITIVE_BLEND,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_set_unit_mode {
    pub c: d2d_command,
    pub mode: D2D1_UNIT_MODE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_clear {
    pub c: d2d_command,
    pub color: D2D1_COLOR_F,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_push_clip {
    pub c: d2d_command,
    pub rect: D2D1_RECT_F,
    pub mode: D2D1_ANTIALIAS_MODE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_push_layer {
    pub c: d2d_command,
    pub params: D2D1_LAYER_PARAMETERS1,
    pub layer: *mut ID2D1Layer,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_draw_line {
    pub c: d2d_command,
    pub p0: D2D1_POINT_2F,
    pub p1: D2D1_POINT_2F,
    pub brush: *mut ID2D1Brush,
    pub stroke_width: f32,
    pub stroke_style: *mut ID2D1StrokeStyle,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_draw_geometry {
    pub c: d2d_command,
    pub geometry: *mut ID2D1Geometry,
    pub brush: *mut ID2D1Brush,
    pub stroke_width: f32,
    pub stroke_style: *mut ID2D1StrokeStyle,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_draw_rectangle {
    pub c: d2d_command,
    pub rect: D2D1_RECT_F,
    pub brush: *mut ID2D1Brush,
    pub stroke_width: f32,
    pub stroke_style: *mut ID2D1StrokeStyle,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_fill_mesh {
    pub c: d2d_command,
    pub mesh: *mut ID2D1Mesh,
    pub brush: *mut ID2D1Brush,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_fill_opacity_mask {
    pub c: d2d_command,
    pub bitmap: *mut ID2D1Bitmap,
    pub brush: *mut ID2D1Brush,
    pub dst_rect: *mut D2D1_RECT_F,
    pub src_rect: *mut D2D1_RECT_F,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_fill_geometry {
    pub c: d2d_command,
    pub geometry: *mut ID2D1Geometry,
    pub brush: *mut ID2D1Brush,
    pub opacity_brush: *mut ID2D1Brush,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_fill_rectangle {
    pub c: d2d_command,
    pub rect: D2D1_RECT_F,
    pub brush: *mut ID2D1Brush,
}

#[repr(C)]
pub struct d2d_command_draw_glyph_run {
    pub c: d2d_command,
    pub origin: D2D1_POINT_2F,
    pub measuring_mode: DWRITE_MEASURING_MODE,
    pub brush: *mut ID2D1Brush,
    pub run: DWRITE_GLYPH_RUN,
    pub run_desc: *mut DWRITE_GLYPH_RUN_DESCRIPTION,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_draw_bitmap {
    pub c: d2d_command,
    pub opacity: f32,
    pub interpolation_mode: D2D1_INTERPOLATION_MODE,
    pub bitmap: *mut ID2D1Bitmap,
    pub dst_rect: *mut D2D1_RECT_F,
    pub src_rect: *mut D2D1_RECT_F,
    pub perspective_transform: *mut D2D1_MATRIX_4X4_F,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_command_draw_image {
    pub c: d2d_command,
    pub image: *mut ID2D1Image,
    pub interpolation_mode: D2D1_INTERPOLATION_MODE,
    pub composite_mode: D2D1_COMPOSITE_MODE,
    pub target_offset: *mut D2D1_POINT_2F,
    pub image_rect: *mut D2D1_RECT_F,
}
unsafe extern "C" fn impl_from_ID2D1CommandList(
    iface: *mut ID2D1CommandList,
) -> *mut d2d_command_list {
    return (iface as usize)
        .wrapping_sub(core::mem::offset_of!(d2d_command_list, ID2D1CommandList_iface))
        as *mut d2d_command_list;
}
unsafe extern "system" fn d2d_command_list_QueryInterface(
    iface: *mut ID2D1CommandList,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1CommandList)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Image)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1CommandList_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_command_list_AddRef(iface: *mut ID2D1CommandList) -> ULONG {
    let command_list: *mut d2d_command_list = impl_from_ID2D1CommandList(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*command_list).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_command_list_Release(iface: *mut ID2D1CommandList) -> ULONG {
    let command_list: *mut d2d_command_list = impl_from_ID2D1CommandList(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*command_list).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    let mut i: size_t;

    if refcount == 0 {
        ID2D1Factory_Release((*command_list).factory);
        i = 0;
        while i < (*command_list).objects_count {
            IUnknown_Release(*(*command_list).objects.add(i));
            i = i.wrapping_add(1);
        }
        free((*command_list).objects as *mut ::core::ffi::c_void);
        free((*command_list).data as *mut ::core::ffi::c_void);
        free(command_list as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_command_list_GetFactory(iface: *mut ID2D1CommandList, factory: *mut *mut ID2D1Factory) {
    let command_list: *mut d2d_command_list = impl_from_ID2D1CommandList(iface);
    TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*command_list).factory;
    ID2D1Factory_AddRef(*factory);
}

unsafe extern "system" fn d2d_command_list_Stream(iface: *mut ID2D1CommandList, sink: *mut ID2D1CommandSink) -> HRESULT {
    let command_list: *mut d2d_command_list = impl_from_ID2D1CommandList(iface);
    let mut data: *const core::ffi::c_void;
    let mut end: *const core::ffi::c_void;
    let mut hr: HRESULT;

    TRACE!("iface %p, sink %p.\n", iface, sink);

    if (*command_list).state != D2D_COMMAND_LIST_STATE_CLOSED {
        return S_OK;
    }

    hr = ID2D1CommandSink_BeginDraw(sink);
    if hr < 0 {
        return hr;
    }

    data = (*command_list).data;
    end = ((*command_list).data as *mut core::ffi::c_char).offset((*command_list).size as isize) as *const core::ffi::c_void;
    while data < end {
        let command: *const d2d_command = data as *const d2d_command;

        match (*command).op {
            D2D_COMMAND_SET_ANTIALIAS_MODE => {
                let c: *const d2d_command_set_antialias_mode = data as *const d2d_command_set_antialias_mode;
                hr = ID2D1CommandSink_SetAntialiasMode(sink, (*c).mode);
            }
            D2D_COMMAND_SET_TAGS => {
                let c: *const d2d_command_set_tags = data as *const d2d_command_set_tags;
                hr = ID2D1CommandSink_SetTags(sink, (*c).tag1, (*c).tag2);
            }
            D2D_COMMAND_SET_TEXT_ANTIALIAS_MODE => {
                let c: *const d2d_command_set_text_antialias_mode = data as *const d2d_command_set_text_antialias_mode;
                hr = ID2D1CommandSink_SetTextAntialiasMode(sink, (*c).mode);
            }
            D2D_COMMAND_SET_TEXT_RENDERING_PARAMS => {
                let c: *const d2d_command_set_text_rendering_params = data as *const d2d_command_set_text_rendering_params;
                hr = ID2D1CommandSink_SetTextRenderingParams(sink, (*c).params);
            }
            D2D_COMMAND_SET_TRANSFORM => {
                let c: *const d2d_command_set_transform = data as *const d2d_command_set_transform;
                hr = ID2D1CommandSink_SetTransform(sink, core::ptr::addr_of!((*c).transform));
            }
            D2D_COMMAND_SET_PRIMITIVE_BLEND => {
                let c: *const d2d_command_set_primitive_blend = data as *const d2d_command_set_primitive_blend;
                let mut sink1: *mut ID2D1CommandSink1 = core::ptr::null_mut();
                let mut sink4: *mut ID2D1CommandSink4 = core::ptr::null_mut();

                match (*c).primitive_blend {
                    D2D1_PRIMITIVE_BLEND_SOURCE_OVER | D2D1_PRIMITIVE_BLEND_COPY => {
                        hr = ID2D1CommandSink_SetPrimitiveBlend(sink, (*c).primitive_blend);
                    }
                    D2D1_PRIMITIVE_BLEND_MIN | D2D1_PRIMITIVE_BLEND_ADD => {
                        if ID2D1CommandSink_QueryInterface(sink, core::ptr::addr_of!(IID_ID2D1CommandSink1), core::ptr::addr_of_mut!(sink1) as *mut *mut core::ffi::c_void) >= 0 {
                            hr = ID2D1CommandSink1_SetPrimitiveBlend1(sink1, (*c).primitive_blend);
                            ID2D1CommandSink1_Release(sink1);
                        } else {
                            hr = ID2D1CommandSink_SetPrimitiveBlend(sink, D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                        }
                    }
                    D2D1_PRIMITIVE_BLEND_MAX => {
                        if ID2D1CommandSink_QueryInterface(sink, core::ptr::addr_of!(IID_ID2D1CommandSink4), core::ptr::addr_of_mut!(sink4) as *mut *mut core::ffi::c_void) >= 0 {
                            hr = ID2D1CommandSink4_SetPrimitiveBlend2(sink4, (*c).primitive_blend);
                            ID2D1CommandSink4_Release(sink4);
                        } else {
                            hr = ID2D1CommandSink_SetPrimitiveBlend(sink, D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                        }
                    }
                    _ => {
                        FIXME!("Unexpected blend mode %u.\n", (*c).primitive_blend);
                        hr = E_UNEXPECTED;
                    }
                }
            }
            D2D_COMMAND_SET_UNIT_MODE => {
                let c: *const d2d_command_set_unit_mode = data as *const d2d_command_set_unit_mode;
                hr = ID2D1CommandSink_SetUnitMode(sink, (*c).mode);
            }
            D2D_COMMAND_CLEAR => {
                let c: *const d2d_command_clear = data as *const d2d_command_clear;
                hr = ID2D1CommandSink_Clear(sink, core::ptr::addr_of!((*c).color));
            }
            D2D_COMMAND_DRAW_GLYPH_RUN => {
                let c: *const d2d_command_draw_glyph_run = data as *const d2d_command_draw_glyph_run;
                hr = ID2D1CommandSink_DrawGlyphRun(sink, (*c).origin, core::ptr::addr_of!((*c).run), (*c).run_desc, (*c).brush, (*c).measuring_mode);
            }
            D2D_COMMAND_DRAW_LINE => {
                let c: *const d2d_command_draw_line = data as *const d2d_command_draw_line;
                hr = ID2D1CommandSink_DrawLine(sink, (*c).p0, (*c).p1, (*c).brush, (*c).stroke_width, (*c).stroke_style);
            }
            D2D_COMMAND_DRAW_GEOMETRY => {
                let c: *const d2d_command_draw_geometry = data as *const d2d_command_draw_geometry;
                hr = ID2D1CommandSink_DrawGeometry(sink, (*c).geometry, (*c).brush, (*c).stroke_width, (*c).stroke_style);
            }
            D2D_COMMAND_DRAW_RECTANGLE => {
                let c: *const d2d_command_draw_rectangle = data as *const d2d_command_draw_rectangle;
                hr = ID2D1CommandSink_DrawRectangle(sink, core::ptr::addr_of!((*c).rect), (*c).brush, (*c).stroke_width, (*c).stroke_style);
            }
            D2D_COMMAND_DRAW_BITMAP => {
                let c: *const d2d_command_draw_bitmap = data as *const d2d_command_draw_bitmap;
                hr = ID2D1CommandSink_DrawBitmap(sink, (*c).bitmap, (*c).dst_rect, (*c).opacity, (*c).interpolation_mode, (*c).src_rect, (*c).perspective_transform);
            }
            D2D_COMMAND_DRAW_IMAGE => {
                let c: *const d2d_command_draw_image = data as *const d2d_command_draw_image;
                hr = ID2D1CommandSink_DrawImage(sink, (*c).image, (*c).target_offset, (*c).image_rect, (*c).interpolation_mode, (*c).composite_mode);
            }
            D2D_COMMAND_FILL_MESH => {
                let c: *const d2d_command_fill_mesh = data as *const d2d_command_fill_mesh;
                hr = ID2D1CommandSink_FillMesh(sink, (*c).mesh, (*c).brush);
            }
            D2D_COMMAND_FILL_OPACITY_MASK => {
                let c: *const d2d_command_fill_opacity_mask = data as *const d2d_command_fill_opacity_mask;
                hr = ID2D1CommandSink_FillOpacityMask(sink, (*c).bitmap, (*c).brush, (*c).dst_rect, (*c).src_rect);
            }
            D2D_COMMAND_FILL_GEOMETRY => {
                let c: *const d2d_command_fill_geometry = data as *const d2d_command_fill_geometry;
                hr = ID2D1CommandSink_FillGeometry(sink, (*c).geometry, (*c).brush, (*c).opacity_brush);
            }
            D2D_COMMAND_FILL_RECTANGLE => {
                let c: *const d2d_command_fill_rectangle = data as *const d2d_command_fill_rectangle;
                hr = ID2D1CommandSink_FillRectangle(sink, core::ptr::addr_of!((*c).rect), (*c).brush);
            }
            D2D_COMMAND_PUSH_CLIP => {
                let c: *const d2d_command_push_clip = data as *const d2d_command_push_clip;
                hr = ID2D1CommandSink_PushAxisAlignedClip(sink, core::ptr::addr_of!((*c).rect), (*c).mode);
            }
            D2D_COMMAND_PUSH_LAYER => {
                let c: *const d2d_command_push_layer = data as *const d2d_command_push_layer;
                hr = ID2D1CommandSink_PushLayer(sink, core::ptr::addr_of!((*c).params), (*c).layer);
            }
            D2D_COMMAND_POP_CLIP => {
                hr = ID2D1CommandSink_PopAxisAlignedClip(sink);
            }
            D2D_COMMAND_POP_LAYER => {
                hr = ID2D1CommandSink_PopLayer(sink);
            }
            _ => {
                FIXME!("Unhandled command %u.\n", (*command).op);
                hr = E_UNEXPECTED;
            }
        }

        if hr < 0 {
            return hr;
        }

        data = (data as *mut core::ffi::c_char).offset((*command).size as isize) as *const core::ffi::c_void;
    }

    return ID2D1CommandSink_EndDraw(sink);
}
unsafe extern "system" fn d2d_command_list_Close(iface: *mut ID2D1CommandList) -> HRESULT {
    let command_list: *mut d2d_command_list = impl_from_ID2D1CommandList(iface);
    WINE_FIXME!("iface %p stub.\n", iface);
    if (*command_list).state != D2D_COMMAND_LIST_STATE_OPEN {
        return D2DERR_WRONG_STATE;
    }
    (*command_list).state = D2D_COMMAND_LIST_STATE_CLOSED;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_create(factory: *mut ID2D1Factory, command_list: *mut *mut d2d_command_list) -> HRESULT {
    *command_list = calloc(
        1 as usize,
        core::mem::size_of::<d2d_command_list>(),
    ) as *mut d2d_command_list;
    if (*command_list).is_null() {
        return E_OUTOFMEMORY;
    }

    (**command_list).ID2D1CommandList_iface.lpVtbl = core::ptr::addr_of!(d2d_command_list_vtbl);
    (**command_list).refcount = 1;
    (**command_list).factory = factory;
    ID2D1Factory_AddRef((**command_list).factory);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1CommandList(iface: *mut ID2D1CommandList) -> *mut d2d_command_list {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl == core::ptr::addr_of!(d2d_command_list_vtbl) as *mut ID2D1CommandListVtbl) as i32);
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_command_list, ID2D1CommandList_iface)) as *mut d2d_command_list;
}

unsafe extern "C" fn d2d_command_list_require_space(command_list: *mut d2d_command_list, size: size_t) -> *mut core::ffi::c_void {
    let mut command: *mut d2d_command = core::ptr::null_mut::<d2d_command>();

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*command_list).data),
        core::ptr::addr_of_mut!((*command_list).capacity),
        (*command_list).size.wrapping_add(size),
        1,
    ) == 0
    {
        return core::ptr::null_mut();
    }

    command = ((*command_list).data as *mut core::ffi::c_char).offset((*command_list).size as isize) as *mut d2d_command;
    (*command).size = size;

    (*command_list).size = (*command_list).size.wrapping_add(size);

    return command as *mut core::ffi::c_void;
}

unsafe extern "C" fn d2d_command_list_reference_object(
    mut command_list: *mut d2d_command_list,
    mut object: *mut ::core::ffi::c_void,
) {
    let mut obj: *mut IUnknown = object as *mut IUnknown;

    if obj.is_null() {
        return;
    }

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*command_list).objects) as *mut *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*command_list).objects_capacity),
        (*command_list).objects_count.wrapping_add(1),
        core::mem::size_of::<*mut IUnknown>() as size_t,
    ) == 0
    {
        return;
    }

    let idx = (*command_list).objects_count;
    (*command_list).objects_count = idx.wrapping_add(1);
    *(*command_list).objects.add(idx as usize) = obj;
    IUnknown_AddRef(obj);
}

unsafe extern "C" fn d2d_command_list_create_brush(
    command_list: *mut d2d_command_list,
    ctx: *const d2d_device_context,
    orig_brush: *mut ID2D1Brush,
    ret: *mut *mut ID2D1Brush,
) -> HRESULT {
    let context: *mut ID2D1DeviceContext =
        core::ptr::addr_of!((*ctx).ID2D1DeviceContext6_iface) as *mut ID2D1DeviceContext;
    let brush: *mut d2d_brush = unsafe_impl_from_ID2D1Brush(orig_brush);
    let mut linear_properties: D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES = core::mem::zeroed();
    let mut radial_properties: D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES = core::mem::zeroed();
    let mut bitmap_properties: D2D1_BITMAP_BRUSH_PROPERTIES1 = core::mem::zeroed();
    let mut image_properties: D2D1_IMAGE_BRUSH_PROPERTIES = core::mem::zeroed();
    let mut properties: D2D1_BRUSH_PROPERTIES = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    properties.opacity = (*brush).opacity;
    properties.transform = (*brush).transform;

    match (*brush).type_ as u32 {
        D2D_BRUSH_TYPE_SOLID => {
            hr = ID2D1DeviceContext_CreateSolidColorBrush(
                context,
                core::ptr::addr_of_mut!((*brush).u.solid.color),
                core::ptr::addr_of_mut!(properties),
                ret as *mut *mut ID2D1SolidColorBrush,
            );
        }
        D2D_BRUSH_TYPE_LINEAR => {
            linear_properties.startPoint = (*brush).u.linear.start;
            linear_properties.endPoint = (*brush).u.linear.end;
            hr = ID2D1DeviceContext_CreateLinearGradientBrush(
                context,
                core::ptr::addr_of_mut!(linear_properties),
                core::ptr::addr_of_mut!(properties),
                core::ptr::addr_of_mut!((*(*brush).u.linear.gradient).ID2D1GradientStopCollection_iface),
                ret as *mut *mut ID2D1LinearGradientBrush,
            );
        }
        D2D_BRUSH_TYPE_RADIAL => {
            radial_properties.center = (*brush).u.radial.centre;
            radial_properties.gradientOriginOffset = (*brush).u.radial.offset;
            radial_properties.radiusX = (*brush).u.radial.radius.x;
            radial_properties.radiusY = (*brush).u.radial.radius.y;
            hr = ID2D1DeviceContext_CreateRadialGradientBrush(
                context,
                core::ptr::addr_of_mut!(radial_properties),
                core::ptr::addr_of_mut!(properties),
                core::ptr::addr_of_mut!((*(*brush).u.radial.gradient).ID2D1GradientStopCollection_iface),
                ret as *mut *mut ID2D1RadialGradientBrush,
            );
        }
        D2D_BRUSH_TYPE_BITMAP => {
            bitmap_properties.extendModeX = (*brush).u.bitmap.extend_mode_x;
            bitmap_properties.extendModeY = (*brush).u.bitmap.extend_mode_y;
            bitmap_properties.interpolationMode = (*brush).u.bitmap.interpolation_mode;
            hr = ID2D1DeviceContext_CreateBitmapBrush(
                context,
                core::ptr::addr_of_mut!((*(*brush).u.bitmap.bitmap).ID2D1Bitmap1_iface) as *mut ID2D1Bitmap,
                core::ptr::addr_of_mut!(bitmap_properties),
                core::ptr::addr_of_mut!(properties),
                (ret as *mut *mut ID2D1BitmapBrush1).cast(),
            );
        }
        D2D_BRUSH_TYPE_IMAGE => {
            image_properties.sourceRectangle = (*brush).u.image.source_rect;
            image_properties.extendModeX = (*brush).u.image.extend_mode_x;
            image_properties.extendModeY = (*brush).u.image.extend_mode_y;
            image_properties.interpolationMode = (*brush).u.image.interpolation_mode;
            hr = ID2D1DeviceContext_CreateImageBrush(
                context,
                (*brush).u.image.image,
                core::ptr::addr_of_mut!(image_properties),
                core::ptr::addr_of_mut!(properties),
                ret as *mut *mut ID2D1ImageBrush,
            );
        }
        _ => {
            FIXME!("Unsupported brush type %u.\n", (*brush).type_ as u32);
            return E_UNEXPECTED;
        }
    }

    if hr >= 0 {
        d2d_command_list_reference_object(command_list, (*ret).cast());
        ID2D1Brush_Release(*ret);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_antialias_mode(command_list: *mut d2d_command_list, mode: D2D1_ANTIALIAS_MODE) {
    let mut command: *mut d2d_command_set_antialias_mode =
        core::ptr::null_mut::<d2d_command_set_antialias_mode>();

    command = d2d_command_list_require_space(
        command_list,
        core::mem::size_of::<d2d_command_set_antialias_mode>(),
    ) as *mut d2d_command_set_antialias_mode;
    (*command).c.op = D2D_COMMAND_SET_ANTIALIAS_MODE;
    (*command).mode = mode;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_primitive_blend(command_list: *mut d2d_command_list, primitive_blend: D2D1_PRIMITIVE_BLEND) {
    let mut command: *mut d2d_command_set_primitive_blend = core::ptr::null_mut();

    command = d2d_command_list_require_space(
        command_list,
        core::mem::size_of::<d2d_command_set_primitive_blend>(),
    ) as *mut d2d_command_set_primitive_blend;
    (*command).c.op = D2D_COMMAND_SET_PRIMITIVE_BLEND;
    (*command).primitive_blend = primitive_blend;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_unit_mode(command_list: *mut d2d_command_list, mode: D2D1_UNIT_MODE) {
    let mut command: *mut d2d_command_set_unit_mode = core::ptr::null_mut();

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_set_unit_mode>()) as *mut d2d_command_set_unit_mode;
    (*command).c.op = D2D_COMMAND_SET_UNIT_MODE;
    (*command).mode = mode;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_text_antialias_mode(command_list: *mut d2d_command_list, mode: D2D1_TEXT_ANTIALIAS_MODE) {
    let mut command: *mut d2d_command_set_text_antialias_mode =
        core::ptr::null_mut::<d2d_command_set_text_antialias_mode>();

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_set_text_antialias_mode>() as size_t)
        as *mut d2d_command_set_text_antialias_mode;
    (*command).c.op = D2D_COMMAND_SET_TEXT_ANTIALIAS_MODE;
    (*command).mode = mode;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_tags(command_list: *mut d2d_command_list, tag1: D2D1_TAG, tag2: D2D1_TAG) {
    let mut command: *mut d2d_command_set_tags;

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_set_tags>()) as *mut d2d_command_set_tags;
    (*command).c.op = D2D_COMMAND_SET_TAGS;
    (*command).tag1 = tag1;
    (*command).tag2 = tag2;
}

#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_transform(command_list: *mut d2d_command_list, transform: *const D2D1_MATRIX_3X2_F) {
    let mut command: *mut d2d_command_set_transform = core::ptr::null_mut();
    command = d2d_command_list_require_space(
        command_list,
        core::mem::size_of::<d2d_command_set_transform>(),
    ) as *mut d2d_command_set_transform;
    (*command).c.op = D2D_COMMAND_SET_TRANSFORM;
    (*command).transform = *transform;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_begin_draw(command_list: *mut d2d_command_list, context: *const d2d_device_context) {
    if (*command_list).state != D2D_COMMAND_LIST_STATE_INITIAL {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    d2d_command_list_set_antialias_mode(command_list, (*context).drawing_state.antialiasMode);
    d2d_command_list_set_primitive_blend(command_list, (*context).drawing_state.primitiveBlend);
    d2d_command_list_set_unit_mode(command_list, (*context).drawing_state.unitMode);
    d2d_command_list_set_text_antialias_mode(command_list, (*context).drawing_state.textAntialiasMode);
    d2d_command_list_set_tags(
        command_list,
        (*context).drawing_state.tag1,
        (*context).drawing_state.tag2,
    );
    d2d_command_list_set_transform(command_list, &raw const (*context).drawing_state.transform);
    d2d_command_list_set_text_rendering_params(command_list, (*context).text_rendering_params);

    (*command_list).state = D2D_COMMAND_LIST_STATE_OPEN;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_push_clip(command_list: *mut d2d_command_list, rect: *const D2D1_RECT_F, mode: D2D1_ANTIALIAS_MODE) {
    let mut command: *mut d2d_command_push_clip = core::ptr::null_mut::<d2d_command_push_clip>();

    command = d2d_command_list_require_space(
        command_list,
        core::mem::size_of::<d2d_command_push_clip>() as size_t,
    ) as *mut d2d_command_push_clip;
    (*command).c.op = D2D_COMMAND_PUSH_CLIP;
    (*command).rect = *rect;
    (*command).mode = mode;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_pop_clip(command_list: *mut d2d_command_list) {
    let mut command: *mut d2d_command = core::ptr::null_mut();
    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command>()) as *mut d2d_command;
    (*command).op = D2D_COMMAND_POP_CLIP;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_push_layer(command_list: *mut d2d_command_list, context: *const d2d_device_context, params: *const D2D1_LAYER_PARAMETERS1, layer: *mut ID2D1Layer) {
    let mut command: *mut d2d_command_push_layer = core::ptr::null_mut();
    let mut opacity_brush: *mut ID2D1Brush = core::ptr::null_mut();

    if !(*params).opacityBrush.is_null()
        && (d2d_command_list_create_brush(
            command_list,
            context,
            (*params).opacityBrush,
            core::ptr::addr_of_mut!(opacity_brush),
        ) < 0)
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    d2d_command_list_reference_object(command_list, layer as *mut core::ffi::c_void);
    d2d_command_list_reference_object(command_list, (*params).geometricMask as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(
        command_list,
        core::mem::size_of::<d2d_command_push_layer>() as size_t,
    ) as *mut d2d_command_push_layer;
    (*command).c.op = D2D_COMMAND_PUSH_LAYER;
    (*command).params = *params;
    (*command).params.opacityBrush = opacity_brush;
    (*command).layer = layer;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_pop_layer(command_list: *mut d2d_command_list) {
    let mut command: *mut d2d_command = core::ptr::null_mut::<d2d_command>();
    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command>()) as *mut d2d_command;
    (*command).op = D2D_COMMAND_POP_LAYER;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_clear(command_list: *mut d2d_command_list, color: *const D2D1_COLOR_F) {
    let mut command: *mut d2d_command_clear;

    command = d2d_command_list_require_space(
        command_list,
        core::mem::size_of::<d2d_command_clear>() as usize,
    ) as *mut d2d_command_clear;
    (*command).c.op = D2D_COMMAND_CLEAR;
    if !color.is_null() {
        (*command).color = *color;
    } else {
        memset(
            core::ptr::addr_of_mut!((*command).color) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<D2D1_COLOR_F>() as usize,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_draw_line(command_list: *mut d2d_command_list, context: *const d2d_device_context, p0: D2D1_POINT_2F, p1: D2D1_POINT_2F, orig_brush: *mut ID2D1Brush, stroke_width: ::core::ffi::c_float, stroke_style: *mut ID2D1StrokeStyle) {
    let mut command: *mut d2d_command_draw_line = core::ptr::null_mut();
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();

    if (d2d_command_list_create_brush(command_list, context, orig_brush, core::ptr::addr_of_mut!(brush))) < 0 {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    d2d_command_list_reference_object(command_list, stroke_style as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_draw_line>() as size_t) as *mut d2d_command_draw_line;
    (*command).c.op = D2D_COMMAND_DRAW_LINE;
    (*command).p0 = p0;
    (*command).p1 = p1;
    (*command).brush = brush;
    (*command).stroke_width = stroke_width;
    (*command).stroke_style = stroke_style;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_draw_geometry(command_list: *mut d2d_command_list, context: *const d2d_device_context, geometry: *mut ID2D1Geometry, orig_brush: *mut ID2D1Brush, stroke_width: ::core::ffi::c_float, stroke_style: *mut ID2D1StrokeStyle) {
    let mut command: *mut d2d_command_draw_geometry = core::ptr::null_mut();
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();

    if (d2d_command_list_create_brush(command_list, context, orig_brush, core::ptr::addr_of_mut!(brush)) < 0)
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    d2d_command_list_reference_object(command_list, geometry as *mut core::ffi::c_void);
    d2d_command_list_reference_object(command_list, stroke_style as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_draw_geometry>() as size_t)
        as *mut d2d_command_draw_geometry;
    (*command).c.op = D2D_COMMAND_DRAW_GEOMETRY;
    (*command).brush = brush;
    (*command).stroke_width = stroke_width;
    (*command).stroke_style = stroke_style;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_draw_rectangle(command_list: *mut d2d_command_list, context: *const d2d_device_context, rect: *const D2D1_RECT_F, orig_brush: *mut ID2D1Brush, stroke_width: ::core::ffi::c_float, stroke_style: *mut ID2D1StrokeStyle) {
    let mut command: *mut d2d_command_draw_rectangle = core::ptr::null_mut();
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();

    if (d2d_command_list_create_brush(command_list, context, orig_brush, core::ptr::addr_of_mut!(brush)) as i32) < 0
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    d2d_command_list_reference_object(command_list, stroke_style as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_draw_rectangle>() as size_t)
        as *mut d2d_command_draw_rectangle;
    (*command).c.op = D2D_COMMAND_DRAW_RECTANGLE;
    (*command).rect = *rect;
    (*command).brush = brush;
    (*command).stroke_width = stroke_width;
    (*command).stroke_style = stroke_style;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_fill_geometry(mut command_list: *mut d2d_command_list, mut context: *const d2d_device_context, mut geometry: *mut ID2D1Geometry, mut orig_brush: *mut ID2D1Brush, mut orig_opacity_brush: *mut ID2D1Brush) {
    let mut brush: *mut ID2D1Brush = ::core::ptr::null_mut::<ID2D1Brush>();
    let mut opacity_brush: *mut ID2D1Brush = ::core::ptr::null_mut::<ID2D1Brush>();
    let mut command: *mut d2d_command_fill_geometry =
        ::core::ptr::null_mut::<d2d_command_fill_geometry>();
    if d2d_command_list_create_brush(command_list, context, orig_brush, &raw mut brush)
        < 0
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }
    if !orig_opacity_brush.is_null()
        && d2d_command_list_create_brush(
            command_list,
            context,
            orig_opacity_brush,
            &raw mut opacity_brush,
        ) < 0
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        ID2D1Brush_Release(brush);
        return;
    }
    d2d_command_list_reference_object(command_list, geometry as *mut ::core::ffi::c_void);
    command = d2d_command_list_require_space(
        command_list,
        ::core::mem::size_of::<d2d_command_fill_geometry>() as size_t,
    ) as *mut d2d_command_fill_geometry;
    (*command).c.op = D2D_COMMAND_FILL_GEOMETRY;
    (*command).geometry = geometry;
    (*command).brush = brush;
    (*command).opacity_brush = opacity_brush;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_fill_rectangle(command_list: *mut d2d_command_list, context: *const d2d_device_context, rect: *const D2D1_RECT_F, orig_brush: *mut ID2D1Brush) {
    let mut command: *mut d2d_command_fill_rectangle = core::ptr::null_mut();
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();

    if (d2d_command_list_create_brush(command_list, context, orig_brush, core::ptr::addr_of_mut!(brush))) < 0
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_fill_rectangle>() as size_t)
        as *mut d2d_command_fill_rectangle;
    (*command).c.op = D2D_COMMAND_FILL_RECTANGLE;
    (*command).rect = *rect;
    (*command).brush = brush;
}

unsafe extern "C" fn d2d_command_list_set_text_rendering_params_internal(
    mut command_list: *mut d2d_command_list,
    mut allow_null: BOOL,
    mut params: *mut IDWriteRenderingParams,
) {
    let mut command: *mut d2d_command_set_text_rendering_params =
        ::core::ptr::null_mut::<d2d_command_set_text_rendering_params>();
    if params.is_null() && allow_null == 0 {
        return;
    }
    if (*command_list).flags & (D2D_COMMAND_LIST_HAS_NULL_TEXT_RENDERING_PARAMS as u32) != 0 && params.is_null() {
        return;
    }
    d2d_command_list_reference_object(command_list, params as *mut ::core::ffi::c_void);
    if !params.is_null() {
        (*command_list).flags &= !(D2D_COMMAND_LIST_HAS_NULL_TEXT_RENDERING_PARAMS as u32);
    } else {
        (*command_list).flags |= D2D_COMMAND_LIST_HAS_NULL_TEXT_RENDERING_PARAMS as u32;
    }
    command = d2d_command_list_require_space(
        command_list,
        ::core::mem::size_of::<d2d_command_set_text_rendering_params>() as usize,
    ) as *mut d2d_command_set_text_rendering_params;
    (*command).c.op = D2D_COMMAND_SET_TEXT_RENDERING_PARAMS as _;
    (*command).params = params;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_set_text_rendering_params(command_list: *mut d2d_command_list, params: *mut IDWriteRenderingParams) {
    d2d_command_list_set_text_rendering_params_internal(command_list, (FALSE) as BOOL, params);
}

unsafe extern "C" fn d2d_command_list_write_field(data: *mut *mut BYTE, dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, size: size_t) {
    let ptr: *mut *mut core::ffi::c_void = dst as *mut *mut core::ffi::c_void;

    if src.is_null() {
        *ptr = core::ptr::null_mut();
        return;
    }

    *ptr = *data as *mut core::ffi::c_void;
    memcpy(*data as *mut core::ffi::c_void, src, size);
    *data = (*data).add(size as usize);
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_draw_glyph_run(command_list: *mut d2d_command_list, context: *const d2d_device_context, origin: D2D1_POINT_2F, run: *const DWRITE_GLYPH_RUN, run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION, orig_brush: *mut ID2D1Brush, measuring_mode: DWRITE_MEASURING_MODE) {
    let mut command: *mut d2d_command_draw_glyph_run =
        ::core::ptr::null_mut::<d2d_command_draw_glyph_run>();
    let mut d: *mut DWRITE_GLYPH_RUN_DESCRIPTION =
        ::core::ptr::null_mut::<DWRITE_GLYPH_RUN_DESCRIPTION>();
    let mut r: *mut DWRITE_GLYPH_RUN = ::core::ptr::null_mut::<DWRITE_GLYPH_RUN>();
    let mut glyph_count: UINT32 = 0;
    let mut brush: *mut ID2D1Brush = ::core::ptr::null_mut::<ID2D1Brush>();
    let mut size: size_t = 0;
    let mut data: *mut BYTE = ::core::ptr::null_mut::<BYTE>();

    if (d2d_command_list_create_brush(
        command_list,
        context,
        orig_brush,
        core::ptr::addr_of_mut!(brush),
    )) < (0 as HRESULT)
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    /* Set rendering parameters automatically. Explicitly set null parameters are not recorded,
       either separately or as a part of a restored state block. Forcing parameters update on
       DrawGlyphRun() ensures that state is reset correctly. */

    d2d_command_list_set_text_rendering_params_internal(
        command_list,
        TRUE as BOOL,
        (*context).text_rendering_params,
    );

    /* Get combined size of variable data. */

    glyph_count = (*run).glyphCount;
    size = ::core::mem::size_of::<d2d_command_draw_glyph_run>() as usize as size_t;
    if !(*run).glyphIndices.is_null() {
        size = size.wrapping_add(
            (glyph_count as size_t).wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
        );
    }
    if !(*run).glyphAdvances.is_null() {
        size = size.wrapping_add(
            (glyph_count as size_t).wrapping_mul(::core::mem::size_of::<FLOAT>() as size_t),
        );
    }
    if !(*run).glyphOffsets.is_null() {
        size = size.wrapping_add(
            (glyph_count as size_t)
                .wrapping_mul(::core::mem::size_of::<DWRITE_GLYPH_OFFSET>() as size_t),
        );
    }
    if !run_desc.is_null() {
        size = size.wrapping_add(
            ::core::mem::size_of::<DWRITE_GLYPH_RUN_DESCRIPTION>() as size_t,
        );
        if !(*run_desc).localeName.is_null() {
            size = size.wrapping_add(
                (wcslen((*run_desc).localeName as *const wchar_t) as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            );
        }
        if !(*run_desc).string.is_null() {
            size = size.wrapping_add(
                ((*run_desc).stringLength as size_t)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            );
        }
        if !(*run_desc).clusterMap.is_null() {
            size = size.wrapping_add(
                ((*run_desc).stringLength as size_t)
                    .wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
            );
        }
        size = size.wrapping_add(::core::mem::size_of::<UINT32>() as size_t);
        size = size.wrapping_add(::core::mem::size_of::<UINT32>() as size_t);
    }

    d2d_command_list_reference_object(command_list, (*run).fontFace as *mut ::core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, size) as *mut d2d_command_draw_glyph_run;
    (*command).c.op = D2D_COMMAND_DRAW_GLYPH_RUN;
    r = core::ptr::addr_of_mut!((*command).run);

    (*r).fontFace = (*run).fontFace;
    (*r).fontEmSize = (*run).fontEmSize;
    (*r).glyphCount = (*run).glyphCount;
    (*r).isSideways = (*run).isSideways;
    (*r).bidiLevel = (*run).bidiLevel;

    data = (command.offset(1 as isize)) as *mut BYTE;

    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*r).glyphIndices) as *mut ::core::ffi::c_void,
        (*run).glyphIndices as *const ::core::ffi::c_void,
        (glyph_count as size_t).wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
    );
    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*r).glyphAdvances) as *mut ::core::ffi::c_void,
        (*run).glyphAdvances as *const ::core::ffi::c_void,
        (glyph_count as size_t).wrapping_mul(::core::mem::size_of::<FLOAT>() as size_t),
    );
    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*r).glyphOffsets) as *mut ::core::ffi::c_void,
        (*run).glyphOffsets as *const ::core::ffi::c_void,
        (glyph_count as size_t)
            .wrapping_mul(::core::mem::size_of::<DWRITE_GLYPH_OFFSET>() as size_t),
    );

    (*command).run_desc = ::core::ptr::null_mut::<DWRITE_GLYPH_RUN_DESCRIPTION>();
    if !run_desc.is_null() {
        (*command).run_desc = data as *mut DWRITE_GLYPH_RUN_DESCRIPTION;
        d = (*command).run_desc;
        memset(
            d as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<DWRITE_GLYPH_RUN_DESCRIPTION>() as size_t,
        );
        data = data.offset(::core::mem::size_of::<DWRITE_GLYPH_RUN_DESCRIPTION>() as isize);

        d2d_command_list_write_field(
            core::ptr::addr_of_mut!(data),
            core::ptr::addr_of_mut!((*d).localeName) as *mut ::core::ffi::c_void,
            (*run_desc).localeName as *const ::core::ffi::c_void,
            (wcslen((*run_desc).localeName as *const wchar_t) as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        d2d_command_list_write_field(
            core::ptr::addr_of_mut!(data),
            core::ptr::addr_of_mut!((*d).string) as *mut ::core::ffi::c_void,
            (*run_desc).string as *const ::core::ffi::c_void,
            ((*run_desc).stringLength as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        (*d).stringLength = (*run_desc).stringLength;
        d2d_command_list_write_field(
            core::ptr::addr_of_mut!(data),
            core::ptr::addr_of_mut!((*d).clusterMap) as *mut ::core::ffi::c_void,
            (*run_desc).clusterMap as *const ::core::ffi::c_void,
            ((*run_desc).stringLength as size_t)
                .wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
        );
        (*d).textPosition = (*run_desc).textPosition;
    }

    (*command).brush = brush;
    (*command).origin = origin;
    (*command).measuring_mode = measuring_mode;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_draw_bitmap(command_list: *mut d2d_command_list, bitmap: *mut ID2D1Bitmap, dst_rect: *const D2D1_RECT_F, opacity: ::core::ffi::c_float, interpolation_mode: D2D1_INTERPOLATION_MODE, src_rect: *const D2D1_RECT_F, perspective_transform: *const D2D1_MATRIX_4X4_F) {
    let mut command: *mut d2d_command_draw_bitmap = core::ptr::null_mut();
    let mut size: size_t;
    let mut data: *mut BYTE;

    size = core::mem::size_of::<d2d_command_draw_bitmap>() as size_t;
    if !dst_rect.is_null() {
        size += core::mem::size_of::<D2D1_RECT_F>() as size_t;
    }
    if !src_rect.is_null() {
        size += core::mem::size_of::<D2D1_RECT_F>() as size_t;
    }
    if !perspective_transform.is_null() {
        size += core::mem::size_of::<D2D1_MATRIX_4X4_F>() as size_t;
    }

    d2d_command_list_reference_object(command_list, bitmap as *mut ::core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, size) as *mut d2d_command_draw_bitmap;
    (*command).c.op = D2D_COMMAND_DRAW_BITMAP;
    (*command).bitmap = bitmap;
    (*command).opacity = opacity;
    (*command).interpolation_mode = interpolation_mode;

    data = command.offset(1 as isize) as *mut BYTE;

    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).dst_rect) as *mut ::core::ffi::c_void,
        dst_rect as *const ::core::ffi::c_void,
        core::mem::size_of::<D2D1_RECT_F>() as size_t,
    );
    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).src_rect) as *mut ::core::ffi::c_void,
        src_rect as *const ::core::ffi::c_void,
        core::mem::size_of::<D2D1_RECT_F>() as size_t,
    );
    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).perspective_transform) as *mut ::core::ffi::c_void,
        perspective_transform as *const ::core::ffi::c_void,
        core::mem::size_of::<D2D1_MATRIX_4X4_F>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_draw_image(command_list: *mut d2d_command_list, image: *mut ID2D1Image, target_offset: *const D2D1_POINT_2F, image_rect: *const D2D1_RECT_F, interpolation_mode: D2D1_INTERPOLATION_MODE, composite_mode: D2D1_COMPOSITE_MODE) {
    let mut command: *mut d2d_command_draw_image = core::ptr::null_mut();
    let mut size: size_t;
    let mut data: *mut BYTE;

    size = core::mem::size_of::<d2d_command_draw_image>() as size_t;
    if !target_offset.is_null() {
        size += core::mem::size_of::<D2D1_POINT_2F>() as size_t;
    }
    if !image_rect.is_null() {
        size += core::mem::size_of::<D2D1_RECT_F>() as size_t;
    }

    d2d_command_list_reference_object(command_list, image as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, size) as *mut d2d_command_draw_image;
    (*command).c.op = D2D_COMMAND_DRAW_IMAGE;
    (*command).image = image;
    (*command).interpolation_mode = interpolation_mode;
    (*command).composite_mode = composite_mode;

    data = command.add(1) as *mut BYTE;

    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).target_offset) as *mut core::ffi::c_void,
        target_offset as *const core::ffi::c_void,
        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    );
    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).image_rect) as *mut core::ffi::c_void,
        image_rect as *const core::ffi::c_void,
        core::mem::size_of::<D2D1_RECT_F>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_fill_mesh(command_list: *mut d2d_command_list, context: *const d2d_device_context, mesh: *mut ID2D1Mesh, orig_brush: *mut ID2D1Brush) {
    let mut command: *mut d2d_command_fill_mesh = core::ptr::null_mut();
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();

    if (d2d_command_list_create_brush(command_list, context, orig_brush, core::ptr::addr_of_mut!(brush))) < 0
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    d2d_command_list_reference_object(command_list, mesh as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, core::mem::size_of::<d2d_command_fill_mesh>() as size_t)
        as *mut d2d_command_fill_mesh;
    (*command).c.op = D2D_COMMAND_FILL_MESH;
    (*command).mesh = mesh;
    (*command).brush = brush;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_command_list_fill_opacity_mask(command_list: *mut d2d_command_list, context: *const d2d_device_context, bitmap: *mut ID2D1Bitmap, orig_brush: *mut ID2D1Brush, dst_rect: *const D2D1_RECT_F, src_rect: *const D2D1_RECT_F) {
    let mut command: *mut d2d_command_fill_opacity_mask = core::ptr::null_mut();
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();
    let mut size: size_t = 0;
    let mut data: *mut BYTE = core::ptr::null_mut();

    if (d2d_command_list_create_brush(command_list, context, orig_brush, core::ptr::addr_of_mut!(brush)))
        < 0
    {
        (*command_list).state = D2D_COMMAND_LIST_STATE_ERROR;
        return;
    }

    size = core::mem::size_of::<d2d_command_fill_opacity_mask>() as usize as size_t;
    if !dst_rect.is_null() {
        size = (size as core::ffi::c_ulonglong)
            .wrapping_add(core::mem::size_of::<D2D1_RECT_F>() as usize as core::ffi::c_ulonglong)
            as size_t;
    }
    if !src_rect.is_null() {
        size = (size as core::ffi::c_ulonglong)
            .wrapping_add(core::mem::size_of::<D2D1_RECT_F>() as usize as core::ffi::c_ulonglong)
            as size_t;
    }

    d2d_command_list_reference_object(command_list, bitmap as *mut core::ffi::c_void);

    command = d2d_command_list_require_space(command_list, size) as *mut d2d_command_fill_opacity_mask;
    (*command).c.op = D2D_COMMAND_FILL_OPACITY_MASK;
    (*command).bitmap = bitmap;
    (*command).brush = brush;

    data = command.add(1) as *mut BYTE;

    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).dst_rect) as *mut core::ffi::c_void,
        dst_rect as *const core::ffi::c_void,
        core::mem::size_of::<D2D1_RECT_F>() as size_t,
    );
    d2d_command_list_write_field(
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!((*command).src_rect) as *mut core::ffi::c_void,
        src_rect as *const core::ffi::c_void,
        core::mem::size_of::<D2D1_RECT_F>() as size_t,
    );
}

// COM vtable tables — generated from command_list.c by vtbl_gen.py
/// command_list.c:488 `static const ID2D1CommandListVtbl d2d_command_list_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_command_list_vtbl: ID2D1CommandListVtbl = ID2D1CommandListVtbl {
    QueryInterface: Some(d2d_command_list_QueryInterface),
    AddRef: Some(d2d_command_list_AddRef),
    Release: Some(d2d_command_list_Release),
    GetFactory: Some(d2d_command_list_GetFactory),
    Stream: Some(d2d_command_list_Stream),
    Close: Some(d2d_command_list_Close),
};
