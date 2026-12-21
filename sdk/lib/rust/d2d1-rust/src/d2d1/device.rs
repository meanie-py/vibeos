use crate::d2d1::brush::d2d_bitmap_brush_create;
use crate::d2d1::bitmap::d2d_bitmap_create;
use crate::d2d1::bitmap::d2d_bitmap_create_from_wic_bitmap;
use crate::d2d1::bitmap::d2d_bitmap_create_shared;
use crate::d2d1::bitmap_render_target::d2d_bitmap_render_target_init;
use crate::d2d1::brush::d2d_brush_bind_resources;
use crate::d2d1::brush::d2d_brush_fill_cb;
use crate::d2d1::command_list::d2d_command_list_begin_draw;
use crate::d2d1::command_list::d2d_command_list_clear;
use crate::d2d1::command_list::d2d_command_list_create;
use crate::d2d1::command_list::d2d_command_list_draw_bitmap;
use crate::d2d1::command_list::d2d_command_list_draw_geometry;
use crate::d2d1::command_list::d2d_command_list_draw_glyph_run;
use crate::d2d1::command_list::d2d_command_list_draw_image;
use crate::d2d1::command_list::d2d_command_list_draw_line;
use crate::d2d1::command_list::d2d_command_list_draw_rectangle;
use crate::d2d1::command_list::d2d_command_list_fill_geometry;
use crate::d2d1::command_list::d2d_command_list_fill_mesh;
use crate::d2d1::command_list::d2d_command_list_fill_opacity_mask;
use crate::d2d1::command_list::d2d_command_list_fill_rectangle;
use crate::d2d1::command_list::d2d_command_list_pop_clip;
use crate::d2d1::command_list::d2d_command_list_pop_layer;
use crate::d2d1::command_list::d2d_command_list_push_clip;
use crate::d2d1::command_list::d2d_command_list_push_layer;
use crate::d2d1::command_list::d2d_command_list_set_antialias_mode;
use crate::d2d1::command_list::d2d_command_list_set_primitive_blend;
use crate::d2d1::command_list::d2d_command_list_set_tags;
use crate::d2d1::command_list::d2d_command_list_set_text_antialias_mode;
use crate::d2d1::command_list::d2d_command_list_set_text_rendering_params;
use crate::d2d1::command_list::d2d_command_list_set_transform;
use crate::d2d1::command_list::d2d_command_list_set_unit_mode;
use crate::d2d1::effect::d2d_effect_create;
use crate::d2d1::bitmap::d2d_get_bitmap_options_for_surface;
use crate::d2d1::brush::d2d_gradient_create;
use crate::d2d1::brush::d2d_image_brush_create;
use crate::d2d1::layer::d2d_layer_create;
use crate::d2d1::brush::d2d_linear_gradient_brush_create;
use crate::d2d1::mesh::d2d_mesh_create;
use crate::d2d1::brush::d2d_radial_gradient_brush_create;
use crate::d2d1::brush::d2d_solid_color_brush_create;
use crate::d2d1::bitmap::unsafe_impl_from_ID2D1Bitmap;
use crate::d2d1::brush::unsafe_impl_from_ID2D1Brush;
use crate::d2d1::command_list::unsafe_impl_from_ID2D1CommandList;
use crate::d2d1::state_block::unsafe_impl_from_ID2D1DrawingStateBlock;
use crate::d2d1::geometry::unsafe_impl_from_ID2D1Geometry;
use crate::d2d1::stroke::unsafe_impl_from_ID2D1StrokeStyle;
use crate::prelude::*;
use core::ffi::c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_56 {
    pub x: ::core::ffi::c_float,
    pub y: ::core::ffi::c_float,
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub _11: ::core::ffi::c_float,
    pub _12: ::core::ffi::c_float,
    pub _21: ::core::ffi::c_float,
    pub _22: ::core::ffi::c_float,
    pub _31: ::core::ffi::c_float,
    pub _32: ::core::ffi::c_float,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub c2rust_unnamed: C2RustUnnamed_20,
    pub c2rust_unnamed_0: C2RustUnnamed_19,
    pub m: [[::core::ffi::c_float; 2]; 3],
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub m11: ::core::ffi::c_float,
    pub m12: ::core::ffi::c_float,
    pub m21: ::core::ffi::c_float,
    pub m22: ::core::ffi::c_float,
    pub dx: ::core::ffi::c_float,
    pub dy: ::core::ffi::c_float,
}

static mut identity: D2D1_MATRIX_3X2_F = D2D_MATRIX_3X2_F {
    __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1 { __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1__bindgen_ty_1 {
            m11: 1.0f32,
            m12: 0.0f32,
            m21: 0.0f32,
            m22: 1.0f32,
            dx: 0.0f32,
            dy: 0.0f32,
        },
    },
};

// WINE_DEFAULT_DEBUG_CHANNEL(d2d): Wine debug-channel registration macro, no direct Rust equivalent.
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "d2d";

pub const INITIAL_CLIP_STACK_SIZE: usize = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_draw_text_layout_ctx {
    pub brush: *mut ID2D1Brush,
    pub options: D2D1_DRAW_TEXT_OPTIONS,
}

unsafe extern "C" fn impl_from_ID2D1Device(iface: *mut ID2D1Device6) -> *mut d2d_device {
    CONTAINING_RECORD!(iface, d2d_device, ID2D1Device6_iface)
}

unsafe extern "C" fn d2d_draw_get_text_brush(context: *mut d2d_draw_text_layout_ctx, effect: *mut IUnknown) -> *mut ID2D1Brush {
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut();

    if !effect.is_null() && (IUnknown_QueryInterface(effect, core::ptr::addr_of!(IID_ID2D1Brush), core::ptr::addr_of_mut!(brush) as *mut *mut core::ffi::c_void) >= 0) {
        return brush;
    }

    ID2D1Brush_AddRef((*context).brush);
    return (*context).brush;
}

unsafe extern "C" fn d2d_rect_intersect(dst: *mut D2D1_RECT_F, src: *const D2D1_RECT_F) {
    if (*src).left > (*dst).left {
        (*dst).left = (*src).left;
    }
    if (*src).top > (*dst).top {
        (*dst).top = (*src).top;
    }
    if (*src).right < (*dst).right {
        (*dst).right = (*src).right;
    }
    if (*src).bottom < (*dst).bottom {
        (*dst).bottom = (*src).bottom;
    }
}

unsafe extern "C" fn d2d_rect_set(dst: *mut D2D1_RECT_F, left: FLOAT, top: FLOAT, right: FLOAT, bottom: FLOAT) {
    (*dst).left = left;
    (*dst).top = top;
    (*dst).right = right;
    (*dst).bottom = bottom;
}

unsafe extern "C" fn d2d_size_set(dst: *mut D2D1_SIZE_U, width: f32, height: f32) {
    (*dst).width = width as UINT32;
    (*dst).height = height as UINT32;
}

unsafe extern "C" fn d2d_clip_stack_init(stack: *mut d2d_clip_stack) -> BOOL {
    (*stack).stack = malloc(
        (INITIAL_CLIP_STACK_SIZE as usize)
            .wrapping_mul(core::mem::size_of::<D2D1_RECT_F>()),
    ) as *mut D2D1_RECT_F;
    if (*stack).stack.is_null() {
        return (FALSE) as BOOL;
    }

    (*stack).size = INITIAL_CLIP_STACK_SIZE;
    (*stack).count = 0;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_clip_stack_cleanup(stack: *mut d2d_clip_stack) {
    free((*stack).stack as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn d2d_clip_stack_push(stack: *mut d2d_clip_stack, rect: *const D2D1_RECT_F) -> BOOL {
    let mut r: D2D1_RECT_F = core::mem::zeroed();

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*stack).stack) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*stack).size),
        (*stack).count + 1,
        core::mem::size_of::<D2D1_RECT_F>(),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    r = *rect;
    if (*stack).count != 0 {
        d2d_rect_intersect(
            core::ptr::addr_of_mut!(r),
            (*stack).stack.offset(((*stack).count - 1) as isize),
        );
    }
    let fresh = (*stack).count;
    (*stack).count += 1;
    *(*stack).stack.offset(fresh as isize) = r;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_clip_stack_pop(stack: *mut d2d_clip_stack) {
    if (*stack).count == 0 {
        return;
    }
    (*stack).count -= 1;
}

unsafe extern "C" fn d2d_device_context_draw(
    render_target: *mut d2d_device_context,
    shape_type: d2d_shape_type,
    ib: *mut ID3D11Buffer,
    index_count: u32,
    mut vb: *mut ID3D11Buffer,
    mut vb_stride: u32,
    brush: *mut d2d_brush,
    opacity_brush: *mut d2d_brush,
) {
    let shape_resources: *mut d2d_shape_resources =
        (&raw mut (*render_target).shape_resources as *mut d2d_shape_resources)
            .offset(shape_type as isize) as *mut d2d_shape_resources;
    let mut prev_state: *mut ID3DDeviceContextState = core::ptr::null_mut();
    let device: *mut ID3D11Device1 = (*render_target).d3d_device;
    let mut context: *mut ID3D11DeviceContext1 = core::ptr::null_mut();
    let mut vs_cb: *mut ID3D11Buffer = (*render_target).vs_cb;
    let mut ps_cb: *mut ID3D11Buffer = (*render_target).ps_cb;
    let mut scissor_rect: D3D11_RECT = core::mem::zeroed();
    let mut offset: u32;
    let mut vp: D3D11_VIEWPORT = core::mem::zeroed();

    vp.TopLeftX = 0.0;
    vp.TopLeftY = 0.0;
    vp.Width = (*render_target).pixel_size.width as f32;
    vp.Height = (*render_target).pixel_size.height as f32;
    vp.MinDepth = 0.0f32;
    vp.MaxDepth = 1.0f32;

    if !(*render_target).cs.is_null() {
        EnterCriticalSection((*render_target).cs as LPCRITICAL_SECTION);
    }

    ID3D11Device1_GetImmediateContext1(device, &raw mut context);
    ID3D11DeviceContext1_SwapDeviceContextState(context, (*render_target).d3d_state, &raw mut prev_state);

    ID3D11DeviceContext1_IASetInputLayout(context, (*shape_resources).il);
    ID3D11DeviceContext1_IASetPrimitiveTopology(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
    ID3D11DeviceContext1_IASetIndexBuffer(context, ib, DXGI_FORMAT_R16_UINT, 0);
    offset = 0;
    ID3D11DeviceContext1_IASetVertexBuffers(
        context,
        0,
        1,
        &raw mut vb,
        &raw mut vb_stride,
        &raw mut offset,
    );
    ID3D11DeviceContext1_VSSetConstantBuffers(context, 0, 1, &raw mut vs_cb);
    ID3D11DeviceContext1_VSSetShader(
        context,
        (*shape_resources).vs,
        core::ptr::null_mut(),
        0,
    );
    ID3D11DeviceContext1_PSSetConstantBuffers(context, 0, 1, &raw mut ps_cb);
    ID3D11DeviceContext1_PSSetShader(
        context,
        (*render_target).ps,
        core::ptr::null_mut(),
        0,
    );
    ID3D11DeviceContext1_RSSetViewports(context, 1, &raw mut vp);
    if (*render_target).clip_stack.count != 0 {
        let clip_rect: *const D2D1_RECT_F = (*render_target)
            .clip_stack
            .stack
            .offset(((*render_target).clip_stack.count - 1) as isize);

        scissor_rect.left = ceilf((*clip_rect).left - 0.5f32) as LONG;
        scissor_rect.top = ceilf((*clip_rect).top - 0.5f32) as LONG;
        scissor_rect.right = ceilf((*clip_rect).right - 0.5f32) as LONG;
        scissor_rect.bottom = ceilf((*clip_rect).bottom - 0.5f32) as LONG;
    } else {
        scissor_rect.left = 0.0f32 as LONG;
        scissor_rect.top = 0.0f32 as LONG;
        scissor_rect.right = (*render_target).pixel_size.width as LONG;
        scissor_rect.bottom = (*render_target).pixel_size.height as LONG;
    }
    ID3D11DeviceContext1_RSSetScissorRects(context, 1, &raw mut scissor_rect);
    ID3D11DeviceContext1_RSSetState(context, (*render_target).rs);
    ID3D11DeviceContext1_OMSetRenderTargets(
        context,
        1,
        &raw mut (*(*render_target).target.__bindgen_anon_1.bitmap).rtv,
        core::ptr::null_mut(),
    );
    if !brush.is_null() {
        ID3D11DeviceContext1_OMSetBlendState(
            context,
            (*render_target).bs,
            core::ptr::null(),
            D3D11_DEFAULT_SAMPLE_MASK,
        );
        d2d_brush_bind_resources(brush, render_target, 0);
    } else {
        ID3D11DeviceContext1_OMSetBlendState(
            context,
            core::ptr::null_mut(),
            core::ptr::null(),
            D3D11_DEFAULT_SAMPLE_MASK,
        );
    }
    if !opacity_brush.is_null() {
        d2d_brush_bind_resources(opacity_brush, render_target, 1);
    }

    if !ib.is_null() {
        ID3D11DeviceContext1_DrawIndexed(context, index_count, 0, 0);
    } else {
        ID3D11DeviceContext1_Draw(context, index_count, 0);
    }

    ID3D11DeviceContext1_SwapDeviceContextState(context, prev_state, core::ptr::null_mut());
    ID3D11DeviceContext1_Release(context);
    ID3DDeviceContextState_Release(prev_state);

    if !(*render_target).cs.is_null() {
        LeaveCriticalSection((*render_target).cs as LPCRITICAL_SECTION);
    }
}

unsafe extern "C" fn d2d_device_context_set_error(context: *mut d2d_device_context, code: HRESULT) {
    (*context).error.code = code;
    (*context).error.tag1 = (*context).drawing_state.tag1;
    (*context).error.tag2 = (*context).drawing_state.tag2;
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut d2d_device_context {
    return (iface as *mut u8).sub(core::mem::offset_of!(d2d_device_context, IUnknown_iface))
        as *mut d2d_device_context;
}

unsafe extern "C" fn impl_from_ID2D1DeviceContext(iface: *mut ID2D1DeviceContext6) -> *mut d2d_device_context {
    return CONTAINING_RECORD!(iface, d2d_device_context, ID2D1DeviceContext6_iface);
}
unsafe extern "system" fn d2d_device_context_inner_QueryInterface(iface: *mut IUnknown, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_IUnknown(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext6))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext5))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext4))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext3))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext2))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext1))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DeviceContext))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RenderTarget))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1DeviceContext6_AddRef(core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface));
        *out = core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface) as *mut core::ffi::c_void;
        return S_OK;
    }
    else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1GdiInteropRenderTarget))
    {
        ID2D1GdiInteropRenderTarget_AddRef(core::ptr::addr_of_mut!((*context).ID2D1GdiInteropRenderTarget_iface));
        *out = core::ptr::addr_of_mut!((*context).ID2D1GdiInteropRenderTarget_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_device_context_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let context: *mut d2d_device_context = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*context).refcount) as *mut i32) as ULONG;

    TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn d2d_device_context_inner_Release(iface: *mut IUnknown) -> ULONG {
    let context: *mut d2d_device_context = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*context).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        let mut i: ::core::ffi::c_uint;
        let mut j: ::core::ffi::c_uint;
        let mut k: ::core::ffi::c_uint;

        d2d_clip_stack_cleanup(core::ptr::addr_of_mut!((*context).clip_stack));
        IDWriteRenderingParams_Release((*context).default_text_rendering_params);
        if !(*context).text_rendering_params.is_null() {
            IDWriteRenderingParams_Release((*context).text_rendering_params);
        }
        if !(*context).bs.is_null() {
            ID3D11BlendState_Release((*context).bs);
        }
        ID3D11RasterizerState_Release((*context).rs);
        ID3D11Buffer_Release((*context).vb);
        ID3D11Buffer_Release((*context).ib);
        ID3D11Buffer_Release((*context).ps_cb);
        ID3D11PixelShader_Release((*context).ps);
        ID3D11Buffer_Release((*context).vs_cb);

        i = 0 as ::core::ffi::c_uint;
        while i < D2D_SHAPE_TYPE_COUNT as ::core::ffi::c_uint {
            ID3D11VertexShader_Release((*context).shape_resources[i as usize].vs);
            ID3D11InputLayout_Release((*context).shape_resources[i as usize].il);
            i = i.wrapping_add(1);
        }

        i = 0 as ::core::ffi::c_uint;
        while i < D2D_SAMPLER_INTERPOLATION_MODE_COUNT as ::core::ffi::c_uint {
            j = 0 as ::core::ffi::c_uint;
            while j < D2D_SAMPLER_EXTEND_MODE_COUNT as ::core::ffi::c_uint {
                k = 0 as ::core::ffi::c_uint;
                while k < D2D_SAMPLER_EXTEND_MODE_COUNT as ::core::ffi::c_uint {
                    if !(*context).sampler_states[i as usize][j as usize][k as usize].is_null() {
                        ID3D11SamplerState_Release(
                            (*context).sampler_states[i as usize][j as usize][k as usize],
                        );
                    }
                    k = k.wrapping_add(1);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        if !(*context).d3d_state.is_null() {
            ID3DDeviceContextState_Release((*context).d3d_state);
        }
        if !(*context).target.object.is_null() {
            IUnknown_Release(((*context).target.object).cast());
        }
        ID3D11Device1_Release((*context).d3d_device);
        ID2D1Factory_Release((*context).factory);
        ID2D1Device6_Release(core::ptr::addr_of_mut!(
            (*(*context).device).ID2D1Device6_iface
        ));
        d2d_device_indexed_objects_clear(core::ptr::addr_of_mut!((*context).vertex_buffers));
        free((context).cast());
    }

    return refcount;
}

unsafe extern "system" fn d2d_device_context_QueryInterface(iface: *mut ID2D1DeviceContext6, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return IUnknown_QueryInterface((*context).outer_unknown, iid, out);
}

unsafe extern "system" fn d2d_device_context_AddRef(iface: *mut ID2D1DeviceContext6) -> ULONG {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return IUnknown_AddRef((*context).outer_unknown);
}

unsafe extern "system" fn d2d_device_context_Release(iface: *mut ID2D1DeviceContext6) -> ULONG {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return IUnknown_Release((*context).outer_unknown);
}

unsafe extern "system" fn d2d_device_context_GetFactory(iface: *mut ID2D1DeviceContext6, factory: *mut *mut ID2D1Factory) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*render_target).factory;
    ID2D1Factory_AddRef(*factory);
}

unsafe extern "system" fn d2d_device_context_CreateBitmap(
    iface: *mut ID2D1DeviceContext6,
    size: D2D1_SIZE_U,
    src_data: *const core::ffi::c_void,
    pitch: UINT32,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed();
    let mut object: *mut d2d_bitmap = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !desc.is_null() {
        memcpy(
            core::ptr::addr_of_mut!(bitmap_desc) as *mut core::ffi::c_void,
            desc as *const core::ffi::c_void,
            core::mem::size_of::<D2D1_BITMAP_PROPERTIES>(),
        );
        bitmap_desc.bitmapOptions = 0;
        bitmap_desc.colorContext = core::ptr::null_mut();
    }

    hr = d2d_bitmap_create(
        context,
        size,
        src_data,
        pitch,
        if !desc.is_null() {
            core::ptr::addr_of_mut!(bitmap_desc)
        } else {
            core::ptr::null_mut()
        },
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *bitmap = core::ptr::addr_of_mut!((*object).ID2D1Bitmap1_iface) as *mut ID2D1Bitmap;
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateBitmapFromWicBitmap(
    iface: *mut ID2D1DeviceContext6,
    bitmap_source: *mut IWICBitmapSource,
    desc: *const D2D1_BITMAP_PROPERTIES,
    bitmap: *mut *mut ID2D1Bitmap,
) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_UNKNOWN,
            alphaMode: D2D1_ALPHA_MODE_UNKNOWN,
        },
        dpiX: 0.,
        dpiY: 0.,
        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
        colorContext: ::core::ptr::null_mut::<ID2D1ColorContext>(),
    };
    let mut object: *mut d2d_bitmap = ::core::ptr::null_mut::<d2d_bitmap>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, bitmap_source %p, desc %p, bitmap %p.\n", iface, bitmap_source, desc, bitmap);
    if !desc.is_null() {
        memcpy(
            &raw mut bitmap_desc as *mut ::core::ffi::c_void,
            desc as *const ::core::ffi::c_void,
            ::core::mem::size_of::<D2D1_BITMAP_PROPERTIES>() as size_t,
        );
        bitmap_desc.bitmapOptions = 0;
        bitmap_desc.colorContext = ::core::ptr::null_mut::<ID2D1ColorContext>();
    }
    hr = d2d_bitmap_create_from_wic_bitmap(
        context,
        bitmap_source,
        (if !desc.is_null() {
            &raw mut bitmap_desc
        } else {
            ::core::ptr::null_mut::<D2D1_BITMAP_PROPERTIES1>()
        }),
        &raw mut object,
    );
    if hr >= 0 {
        *bitmap = &raw mut (*object).ID2D1Bitmap1_iface as *mut ID2D1Bitmap;
    }
    return hr;
}
unsafe extern "system" fn d2d_device_context_CreateSharedBitmap(iface: *mut ID2D1DeviceContext6, iid: REFIID, data: *mut core::ffi::c_void, desc: *const D2D1_BITMAP_PROPERTIES, bitmap: *mut *mut ID2D1Bitmap) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed::<D2D1_BITMAP_PROPERTIES1>();
    let mut object: *mut d2d_bitmap = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !desc.is_null() {
        memcpy(
            core::ptr::addr_of_mut!(bitmap_desc) as *mut core::ffi::c_void,
            desc as *const core::ffi::c_void,
            core::mem::size_of::<D2D1_BITMAP_PROPERTIES>() as usize,
        );
        if ((IsEqualIID!(iid, core::ptr::addr_of!(IID_IDXGISurface) as REFIID)) != 0)
            || ((IsEqualIID!(iid, core::ptr::addr_of!(IID_IDXGISurface1) as REFIID)) != 0)
        {
            bitmap_desc.bitmapOptions = d2d_get_bitmap_options_for_surface(data as *mut IDXGISurface) as D2D1_BITMAP_OPTIONS;
        } else {
            bitmap_desc.bitmapOptions = D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
        }
        bitmap_desc.colorContext = core::ptr::null_mut();
    }

    hr = d2d_bitmap_create_shared(
        context,
        iid,
        data,
        if !desc.is_null() {
            core::ptr::addr_of_mut!(bitmap_desc) as *const D2D1_BITMAP_PROPERTIES1
        } else {
            core::ptr::null_mut::<D2D1_BITMAP_PROPERTIES1>() as *const D2D1_BITMAP_PROPERTIES1
        },
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *bitmap = core::ptr::addr_of_mut!((*object).ID2D1Bitmap1_iface) as *mut ID2D1Bitmap;
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateBitmapBrush(
    iface: *mut ID2D1DeviceContext6,
    bitmap: *mut ID2D1Bitmap,
    bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1BitmapBrush,
) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_brush = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, bitmap %p, bitmap_brush_desc %p, brush_desc %p, brush %p.\n", iface, bitmap, bitmap_brush_desc, brush_desc, brush);

    hr = d2d_bitmap_brush_create(
        (*context).factory,
        bitmap,
        bitmap_brush_desc as *const D2D1_BITMAP_BRUSH_PROPERTIES1,
        brush_desc,
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *brush = core::ptr::addr_of_mut!((*object).ID2D1Brush_iface) as *mut ID2D1BitmapBrush;
    }
    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateSolidColorBrush(iface: *mut ID2D1DeviceContext6, color: *const D2D1_COLOR_F, desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut ID2D1SolidColorBrush) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_brush = core::ptr::null_mut();
    let mut hr: HRESULT;

    if {
        hr = d2d_solid_color_brush_create((*render_target).factory, color, desc, core::ptr::addr_of_mut!(object));
        hr >= 0
    } {
        *brush = core::ptr::addr_of_mut!((*object).ID2D1Brush_iface) as *mut ID2D1SolidColorBrush;
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateGradientStopCollection(iface: *mut ID2D1DeviceContext6, stops: *const D2D1_GRADIENT_STOP, stop_count: UINT32, gamma: D2D1_GAMMA, extend_mode: D2D1_EXTEND_MODE, gradient: *mut *mut ID2D1GradientStopCollection) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_gradient = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, stops %p, stop_count %u, gamma %#x, extend_mode %#x, gradient %p.\n", iface, stops, stop_count, gamma as u32, extend_mode as u32, gradient);

    if ({
        hr = d2d_gradient_create((*render_target).factory, (*render_target).d3d_device,
            stops, stop_count, gamma, extend_mode, core::ptr::addr_of_mut!(object));
        hr
    }) >= 0
    {
        *gradient = core::ptr::addr_of_mut!((*object).ID2D1GradientStopCollection_iface);
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateLinearGradientBrush(
    iface: *mut ID2D1DeviceContext6,
    gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    gradient: *mut ID2D1GradientStopCollection,
    brush: *mut *mut ID2D1LinearGradientBrush,
) -> HRESULT {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_brush = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if ({
        hr = d2d_linear_gradient_brush_create(
            (*render_target).factory,
            gradient_brush_desc,
            brush_desc,
            gradient,
            core::ptr::addr_of_mut!(object),
        );
        hr
    } >= 0)
    {
        *brush = core::ptr::addr_of_mut!((*object).ID2D1Brush_iface) as *mut ID2D1LinearGradientBrush;
    }

    return hr;
}
unsafe extern "system" fn d2d_device_context_CreateRadialGradientBrush(
    mut iface: *mut ID2D1DeviceContext6,
    mut gradient_brush_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    mut brush_desc: *const D2D1_BRUSH_PROPERTIES,
    mut gradient: *mut ID2D1GradientStopCollection,
    mut brush: *mut *mut ID2D1RadialGradientBrush,
) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_brush = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, gradient_brush_desc %p, brush_desc %p, gradient %p, brush %p.\n", iface, gradient_brush_desc, brush_desc, gradient, brush);
    hr = d2d_radial_gradient_brush_create(
        (*render_target).factory,
        gradient_brush_desc,
        brush_desc,
        gradient,
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *brush = core::ptr::addr_of_mut!((*object).ID2D1Brush_iface) as *mut ID2D1RadialGradientBrush;
    }
    return hr;
}
unsafe extern "system" fn d2d_device_context_CreateCompatibleRenderTarget(
    iface: *mut ID2D1DeviceContext6,
    size: *const D2D1_SIZE_F,
    pixel_size: *const D2D1_SIZE_U,
    format: *const D2D1_PIXEL_FORMAT,
    options: D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS,
    rt: *mut *mut ID2D1BitmapRenderTarget,
) -> HRESULT {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_bitmap_render_target;
    let mut hr: HRESULT;

    object = calloc(1, core::mem::size_of::<d2d_bitmap_render_target>())
        as *mut d2d_bitmap_render_target;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_bitmap_render_target_init(object, render_target, size, pixel_size, format, options);
    if hr < 0 {
        WARN!("Failed to initialise render target, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *rt = core::ptr::addr_of_mut!((*object).ID2D1BitmapRenderTarget_iface);

    return S_OK;
}

unsafe extern "system" fn d2d_device_context_CreateLayer(
    iface: *mut ID2D1DeviceContext6,
    size: *const D2D1_SIZE_F,
    layer: *mut *mut ID2D1Layer,
) -> HRESULT {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_layer = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if {
        hr = d2d_layer_create((*render_target).factory, size, core::ptr::addr_of_mut!(object));
        hr
    } >= 0
    {
        *layer = core::ptr::addr_of_mut!((*object).ID2D1Layer_iface);
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateMesh(iface: *mut ID2D1DeviceContext6, mesh: *mut *mut ID2D1Mesh) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_mesh = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, mesh %p.\n", iface, mesh);

    hr = d2d_mesh_create((*render_target).factory, core::ptr::addr_of_mut!(object));
    if hr >= 0 {
        *mesh = core::ptr::addr_of_mut!((*object).ID2D1Mesh_iface);
    }

    return hr;
}
unsafe extern "system" fn d2d_device_context_DrawLine(iface: *mut ID2D1DeviceContext6, mut p0: D2D1_POINT_2F, mut p1: D2D1_POINT_2F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1PathGeometry = core::ptr::null_mut();
    let mut sink: *mut ID2D1GeometrySink = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("iface %p, p0 %s, p1 %s, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(p0)), debug_d2d_point_2f(core::ptr::addr_of_mut!(p1)), brush, stroke_width as f64, stroke_style);

    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST {
        d2d_command_list_draw_line((*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list, context, p0, p1, brush, stroke_width, stroke_style);
        return;
    }

    hr = ID2D1Factory_CreatePathGeometry((*context).factory, core::ptr::addr_of_mut!(geometry));
    if hr < 0 {
        WARN!("Failed to create path geometry, hr %#lx.\n", hr);
        return;
    }

    hr = ID2D1PathGeometry_Open(geometry, core::ptr::addr_of_mut!(sink));
    if hr < 0 {
        WARN!("Failed to open geometry sink, hr %#lx.\n", hr);
        ID2D1PathGeometry_Release(geometry);
        return;
    }

    ID2D1GeometrySink_BeginFigure(sink, p0, D2D1_FIGURE_BEGIN_HOLLOW);
    ID2D1GeometrySink_AddLine(sink, p1);
    ID2D1GeometrySink_EndFigure(sink, D2D1_FIGURE_END_OPEN);
    hr = ID2D1GeometrySink_Close(sink);
    if hr < 0 {
        WARN!("Failed to close geometry sink, hr %#lx.\n", hr);
    }
    ID2D1GeometrySink_Release(sink);

    ID2D1DeviceContext6_DrawGeometry(iface, geometry as *mut ID2D1Geometry, brush, stroke_width, stroke_style);
    ID2D1PathGeometry_Release(geometry);
}
unsafe extern "system" fn d2d_device_context_DrawRectangle(
    mut iface: *mut ID2D1DeviceContext6,
    mut rect: *const D2D1_RECT_F,
    mut brush: *mut ID2D1Brush,
    mut stroke_width: f32,
    mut stroke_style: *mut ID2D1StrokeStyle,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1RectangleGeometry = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, rect %s, brush %p, stroke_width %.8e, stroke_style %p.\n",
        iface,
        debug_d2d_rect_f(rect),
        brush,
        stroke_width as f64,
        stroke_style
    );

    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST {
        d2d_command_list_draw_rectangle(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            rect,
            brush,
            stroke_width,
            stroke_style,
        );
        return;
    }

    hr = ID2D1Factory_CreateRectangleGeometry((*context).factory, rect, &raw mut geometry);
    if hr < 0 {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    ID2D1DeviceContext6_DrawGeometry(
        iface,
        geometry as *mut ID2D1Geometry,
        brush,
        stroke_width,
        stroke_style,
    );
    ID2D1RectangleGeometry_Release(geometry);
}
unsafe extern "system" fn d2d_device_context_FillRectangle(
    mut iface: *mut ID2D1DeviceContext6,
    mut rect: *const D2D1_RECT_F,
    mut brush: *mut ID2D1Brush,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1RectangleGeometry = core::ptr::null_mut::<ID2D1RectangleGeometry>();
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, rect %s, brush %p.\n",
        iface,
        debug_d2d_rect_f(rect),
        brush
    );

    if (*context).target.type_ as ::core::ffi::c_uint == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_fill_rectangle(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            rect,
            brush,
        );
        return;
    }

    hr = ID2D1Factory_CreateRectangleGeometry((*context).factory, rect, core::ptr::addr_of_mut!(geometry));
    if hr < 0 {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    ID2D1DeviceContext6_FillGeometry(
        iface,
        geometry as *mut ID2D1Geometry,
        brush,
        core::ptr::null_mut::<ID2D1Brush>(),
    );
    ID2D1RectangleGeometry_Release(geometry);
}

unsafe extern "system" fn d2d_device_context_DrawRoundedRectangle(iface: *mut ID2D1DeviceContext6, rect: *const D2D1_ROUNDED_RECT, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1RoundedRectangleGeometry = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if ({
        hr = ID2D1Factory_CreateRoundedRectangleGeometry((*render_target).factory, rect, core::ptr::addr_of_mut!(geometry));
        hr
    } < 0)
    {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    ID2D1DeviceContext6_DrawGeometry(iface, geometry as *mut ID2D1Geometry, brush, stroke_width, stroke_style);
    ID2D1RoundedRectangleGeometry_Release(geometry);
}
unsafe extern "system" fn d2d_device_context_FillRoundedRectangle(iface: *mut ID2D1DeviceContext6, rect: *const D2D1_ROUNDED_RECT, brush: *mut ID2D1Brush) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1RoundedRectangleGeometry = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = ID2D1Factory_CreateRoundedRectangleGeometry((*render_target).factory, rect, &raw mut geometry);
    if hr < 0 {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    ID2D1DeviceContext6_FillGeometry(iface, geometry as *mut ID2D1Geometry, brush, core::ptr::null_mut());
    ID2D1RoundedRectangleGeometry_Release(geometry);
}
unsafe extern "system" fn d2d_device_context_DrawEllipse(
    iface: *mut ID2D1DeviceContext6,
    ellipse: *const D2D1_ELLIPSE,
    brush: *mut ID2D1Brush,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1EllipseGeometry = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, ellipse %p, brush %p, stroke_width %.8e, stroke_style %p.\n", iface, ellipse, brush, stroke_width as core::ffi::c_double, stroke_style);

    hr = ID2D1Factory_CreateEllipseGeometry((*render_target).factory, ellipse, core::ptr::addr_of_mut!(geometry));
    if hr < 0 {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    ID2D1DeviceContext6_DrawGeometry(
        iface,
        geometry as *mut ID2D1Geometry,
        brush,
        stroke_width,
        stroke_style,
    );
    ID2D1EllipseGeometry_Release(geometry);
}

unsafe extern "system" fn d2d_device_context_FillEllipse(
    iface: *mut ID2D1DeviceContext6,
    ellipse: *const D2D1_ELLIPSE,
    brush: *mut ID2D1Brush,
) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut geometry: *mut ID2D1EllipseGeometry = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = ID2D1Factory_CreateEllipseGeometry((*render_target).factory, ellipse, core::ptr::addr_of_mut!(geometry));
    if hr < 0 {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    ID2D1DeviceContext6_FillGeometry(
        iface,
        geometry as *mut ID2D1Geometry,
        brush,
        core::ptr::null_mut(),
    );
    ID2D1EllipseGeometry_Release(geometry);
}

unsafe extern "C" fn d2d_device_context_update_ps_cb(
    context: *mut d2d_device_context,
    brush: *mut d2d_brush,
    opacity_brush: *mut d2d_brush,
    outline: BOOL,
    is_arc: BOOL,
) -> HRESULT {
    let mut map_desc: D3D11_MAPPED_SUBRESOURCE = D3D11_MAPPED_SUBRESOURCE {
        pData: core::ptr::null_mut(),
        RowPitch: 0,
        DepthPitch: 0,
    };
    let mut d3d_context: *mut ID3D11DeviceContext = core::ptr::null_mut();
    let mut cb_data: *mut d2d_ps_cb = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    ID3D11Device1_GetImmediateContext((*context).d3d_device, &raw mut d3d_context);

    hr = ID3D11DeviceContext_Map(
        d3d_context,
        (*context).ps_cb as *mut ID3D11Resource,
        0 as UINT,
        D3D11_MAP_WRITE_DISCARD as D3D11_MAP,
        0 as UINT,
        &raw mut map_desc,
    );
    if hr < 0 as HRESULT {
        WARN!("Failed to map constant buffer, hr %#lx.\n", hr);
        ID3D11DeviceContext_Release(d3d_context);
        return hr;
    }

    cb_data = map_desc.pData as *mut d2d_ps_cb;
    (*cb_data).outline = outline;
    (*cb_data).is_arc = is_arc;
    (*cb_data).pad[0 as usize] = 0 as BOOL;
    (*cb_data).pad[1 as usize] = 0 as BOOL;
    if d2d_brush_fill_cb(brush, &raw mut (*cb_data).colour_brush) == 0 {
        WARN!("Failed to initialize colour brush buffer.\n");
    }
    if d2d_brush_fill_cb(opacity_brush, &raw mut (*cb_data).opacity_brush) == 0 {
        WARN!("Failed to initialize opacity brush buffer.\n");
    }

    ID3D11DeviceContext_Unmap(
        d3d_context,
        (*context).ps_cb as *mut ID3D11Resource,
        0 as UINT,
    );
    ID3D11DeviceContext_Release(d3d_context);

    return hr;
}

unsafe extern "C" fn d2d_device_context_update_vs_cb(
    context: *mut d2d_device_context,
    geometry_transform: *const D2D_MATRIX_3X2_F,
    stroke_width: f32,
) -> HRESULT {
    let mut map_desc: D3D11_MAPPED_SUBRESOURCE = D3D11_MAPPED_SUBRESOURCE {
        pData: core::ptr::null_mut(),
        RowPitch: 0,
        DepthPitch: 0,
    };
    let mut d3d_context: *mut ID3D11DeviceContext = core::ptr::null_mut();
    let mut w: *const D2D1_MATRIX_3X2_F = core::ptr::null();
    let mut cb_data: *mut d2d_vs_cb = core::ptr::null_mut();
    let mut tmp_x: f32 = 0.0;
    let mut tmp_y: f32 = 0.0;
    let mut hr: HRESULT;

    ID3D11Device1_GetImmediateContext((*context).d3d_device, &mut d3d_context as *mut *mut ID3D11DeviceContext);

    hr = ID3D11DeviceContext_Map(
        d3d_context,
        (*context).vs_cb as *mut ID3D11Resource,
        0 as UINT,
        D3D11_MAP_WRITE_DISCARD as D3D11_MAP,
        0 as UINT,
        &mut map_desc as *mut D3D11_MAPPED_SUBRESOURCE,
    );
    if hr < 0 as HRESULT {
        WARN!("Failed to map constant buffer, hr %#lx.\n", hr);
        ID3D11DeviceContext_Release(d3d_context);
        return hr;
    }

    cb_data = map_desc.pData as *mut d2d_vs_cb;
    (*cb_data).transform_geometry._11 = (*geometry_transform).__bindgen_anon_1.__bindgen_anon_2._11;
    (*cb_data).transform_geometry._21 = (*geometry_transform).__bindgen_anon_1.__bindgen_anon_2._21;
    (*cb_data).transform_geometry._31 = (*geometry_transform).__bindgen_anon_1.__bindgen_anon_2._31;
    (*cb_data).transform_geometry.pad0 = 0.0f32;
    (*cb_data).transform_geometry._12 = (*geometry_transform).__bindgen_anon_1.__bindgen_anon_2._12;
    (*cb_data).transform_geometry._22 = (*geometry_transform).__bindgen_anon_1.__bindgen_anon_2._22;
    (*cb_data).transform_geometry._32 = (*geometry_transform).__bindgen_anon_1.__bindgen_anon_2._32;
    (*cb_data).transform_geometry.stroke_width = stroke_width;

    w = &mut (*context).drawing_state.transform as *mut D2D1_MATRIX_3X2_F;

    tmp_x = (*context).desc.dpiX / 96.0f32;
    (*cb_data).transform_rtx.x = (*w).__bindgen_anon_1.__bindgen_anon_2._11 * tmp_x;
    (*cb_data).transform_rtx.y = (*w).__bindgen_anon_1.__bindgen_anon_2._21 * tmp_x;
    (*cb_data).transform_rtx.z = (*w).__bindgen_anon_1.__bindgen_anon_2._31 * tmp_x;
    (*cb_data).transform_rtx.w = 2.0f32 / (*context).pixel_size.width as f32;

    tmp_y = (*context).desc.dpiY / 96.0f32;
    (*cb_data).transform_rty.x = (*w).__bindgen_anon_1.__bindgen_anon_2._12 * tmp_y;
    (*cb_data).transform_rty.y = (*w).__bindgen_anon_1.__bindgen_anon_2._22 * tmp_y;
    (*cb_data).transform_rty.z = (*w).__bindgen_anon_1.__bindgen_anon_2._32 * tmp_y;
    (*cb_data).transform_rty.w = -2.0f32 / (*context).pixel_size.height as f32;

    ID3D11DeviceContext_Unmap(
        d3d_context,
        (*context).vs_cb as *mut ID3D11Resource,
        0 as UINT,
    );
    ID3D11DeviceContext_Release(d3d_context);

    return S_OK as HRESULT;
}

unsafe extern "C" fn d2d_device_context_draw_geometry(
    render_target: *mut d2d_device_context,
    geometry: *const d2d_geometry,
    brush: *mut d2d_brush,
    stroke_width: ::core::ffi::c_float,
) {
    let mut buffer_data: D3D11_SUBRESOURCE_DATA = core::mem::zeroed();
    let mut buffer_desc: D3D11_BUFFER_DESC = core::mem::zeroed();
    let mut ib: *mut ID3D11Buffer = core::ptr::null_mut();
    let mut vb: *mut ID3D11Buffer = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d2d_device_context_update_vs_cb(
        render_target,
        core::ptr::addr_of!((*geometry).transform),
        stroke_width,
    );
    if hr < 0 {
        WARN!("Failed to update vs constant buffer, hr %#lx.\n", hr);
        return;
    }

    hr = d2d_device_context_update_ps_cb(
        render_target,
        brush,
        core::ptr::null_mut(),
        TRUE as BOOL,
        FALSE as BOOL,
    );
    if hr < 0 {
        WARN!("Failed to update ps constant buffer, hr %#lx.\n", hr);
        return;
    }

    buffer_desc.Usage = D3D11_USAGE_DEFAULT;
    buffer_desc.CPUAccessFlags = 0;
    buffer_desc.MiscFlags = 0;

    buffer_data.SysMemPitch = 0;
    buffer_data.SysMemSlicePitch = 0;

    if (*geometry).outline.face_count != 0 {
        buffer_desc.ByteWidth = ((*geometry).outline.face_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_face>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_INDEX_BUFFER;
        buffer_data.pSysMem = (*geometry).outline.faces as *const ::core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(ib),
        );
        if hr < 0 {
            WARN!("Failed to create index buffer, hr %#lx.\n", hr);
            return;
        }

        buffer_desc.ByteWidth = ((*geometry).outline.vertex_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_outline_vertex>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER;
        buffer_data.pSysMem = (*geometry).outline.vertices as *const ::core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(vb),
        );
        if hr < 0 {
            ERR!("Failed to create vertex buffer, hr %#lx.\n", hr);
            ID3D11Buffer_Release(ib);
            return;
        }

        d2d_device_context_draw(
            render_target,
            D2D_SHAPE_TYPE_OUTLINE,
            ib,
            (3 as size_t).wrapping_mul((*geometry).outline.face_count)
                as ::core::ffi::c_uint,
            vb,
            core::mem::size_of::<d2d_outline_vertex>() as ::core::ffi::c_uint,
            brush,
            core::ptr::null_mut(),
        );

        ID3D11Buffer_Release(vb);
        ID3D11Buffer_Release(ib);
    }

    if (*geometry).outline.bezier_face_count != 0 {
        buffer_desc.ByteWidth = ((*geometry).outline.bezier_face_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_face>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_INDEX_BUFFER;
        buffer_data.pSysMem = (*geometry).outline.bezier_faces as *const ::core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(ib),
        );
        if hr < 0 {
            WARN!("Failed to create curves index buffer, hr %#lx.\n", hr);
            return;
        }

        buffer_desc.ByteWidth = ((*geometry).outline.bezier_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_curve_outline_vertex>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER;
        buffer_data.pSysMem = (*geometry).outline.beziers as *const ::core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(vb),
        );
        if hr < 0 {
            ERR!("Failed to create curves vertex buffer, hr %#lx.\n", hr);
            ID3D11Buffer_Release(ib);
            return;
        }

        d2d_device_context_draw(
            render_target,
            D2D_SHAPE_TYPE_BEZIER_OUTLINE,
            ib,
            (3 as size_t).wrapping_mul((*geometry).outline.bezier_face_count)
                as ::core::ffi::c_uint,
            vb,
            core::mem::size_of::<d2d_curve_outline_vertex>() as ::core::ffi::c_uint,
            brush,
            core::ptr::null_mut(),
        );

        ID3D11Buffer_Release(vb);
        ID3D11Buffer_Release(ib);
    }

    if (*geometry).outline.arc_face_count != 0 {
        buffer_desc.ByteWidth = ((*geometry).outline.arc_face_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_face>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_INDEX_BUFFER;
        buffer_data.pSysMem = (*geometry).outline.arc_faces as *const ::core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(ib),
        );
        if hr < 0 {
            WARN!("Failed to create arcs index buffer, hr %#lx.\n", hr);
            return;
        }

        buffer_desc.ByteWidth = ((*geometry).outline.arc_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_curve_outline_vertex>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER;
        buffer_data.pSysMem = (*geometry).outline.arcs as *const ::core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(vb),
        );
        if hr < 0 {
            ERR!("Failed to create arcs vertex buffer, hr %#lx.\n", hr);
            ID3D11Buffer_Release(ib);
            return;
        }

        if d2d_device_context_update_ps_cb(
            render_target,
            brush,
            core::ptr::null_mut(),
            TRUE as BOOL,
            TRUE as BOOL,
        ) >= 0
        {
            d2d_device_context_draw(
                render_target,
                D2D_SHAPE_TYPE_ARC_OUTLINE,
                ib,
                (3 as size_t).wrapping_mul((*geometry).outline.arc_face_count)
                    as ::core::ffi::c_uint,
                vb,
                core::mem::size_of::<d2d_curve_outline_vertex>() as ::core::ffi::c_uint,
                brush,
                core::ptr::null_mut(),
            );
        }

        ID3D11Buffer_Release(vb);
        ID3D11Buffer_Release(ib);
    }
}

unsafe extern "system" fn d2d_device_context_DrawGeometry(
    iface: *mut ID2D1DeviceContext6,
    geometry: *mut ID2D1Geometry,
    brush: *mut ID2D1Brush,
    mut stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
) {
    let geometry_impl: *const d2d_geometry = unsafe_impl_from_ID2D1Geometry(geometry);
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let brush_impl: *mut d2d_brush = unsafe_impl_from_ID2D1Brush(brush);
    let stroke_style_impl: *mut d2d_stroke_style = unsafe_impl_from_ID2D1StrokeStyle(stroke_style);

    if (*context).target.type_ as u32 == D2D_TARGET_COMMAND_LIST as u32 {
        d2d_command_list_draw_geometry(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            geometry,
            brush,
            stroke_width,
            stroke_style,
        );
        return;
    }

    if !stroke_style.is_null() {
        FIXME!("Ignoring stroke style %p.\n", stroke_style);
    }

    if !stroke_style_impl.is_null() {
        if (*stroke_style_impl).desc.transformType as u32 == D2D1_STROKE_TRANSFORM_TYPE_FIXED as u32 {
            stroke_width /= (*context)
                .drawing_state
                .transform


                .__bindgen_anon_1.__bindgen_anon_1.m11;
        }
    }

    d2d_device_context_draw_geometry(context, geometry_impl, brush_impl, stroke_width);
}

unsafe extern "C" fn d2d_device_context_fill_geometry(
    mut render_target: *mut d2d_device_context,
    mut geometry: *const d2d_geometry,
    mut brush: *mut d2d_brush,
    mut opacity_brush: *mut d2d_brush,
) {
    let mut buffer_data: D3D11_SUBRESOURCE_DATA = core::mem::zeroed();
    let mut buffer_desc: D3D11_BUFFER_DESC = core::mem::zeroed();
    let mut ib: *mut ID3D11Buffer = core::ptr::null_mut();
    let mut vb: *mut ID3D11Buffer = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    buffer_desc.Usage = D3D11_USAGE_DEFAULT;
    buffer_desc.CPUAccessFlags = 0;
    buffer_desc.MiscFlags = 0;

    buffer_data.SysMemPitch = 0;
    buffer_data.SysMemSlicePitch = 0;

    hr = d2d_device_context_update_vs_cb(render_target, &raw const (*geometry).transform, 0.0f32);
    if hr < 0 as HRESULT {
        WARN!("Failed to update vs constant buffer, hr %#lx.\n", hr);
        return;
    }

    hr = d2d_device_context_update_ps_cb(
        render_target,
        brush,
        opacity_brush,
        FALSE as BOOL,
        FALSE as BOOL,
    );
    if hr < 0 as HRESULT {
        WARN!("Failed to update ps constant buffer, hr %#lx.\n", hr);
        return;
    }

    if (*geometry).fill.face_count != 0 {
        buffer_desc.ByteWidth = ((*geometry).fill.face_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_face>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_INDEX_BUFFER as UINT;
        buffer_data.pSysMem = (*geometry).fill.faces as *const core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(ib),
        );
        if hr < 0 as HRESULT {
            WARN!("Failed to create index buffer, hr %#lx.\n", hr);
            return;
        }

        buffer_desc.ByteWidth = ((*geometry).fill.vertex_count as usize)
            .wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER as UINT;
        buffer_data.pSysMem = (*geometry).fill.vertices as *const core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(vb),
        );
        if hr < 0 as HRESULT {
            ERR!("Failed to create vertex buffer, hr %#lx.\n", hr);
            ID3D11Buffer_Release(ib);
            return;
        }

        d2d_device_context_draw(
            render_target,
            D2D_SHAPE_TYPE_TRIANGLE,
            ib,
            (3 as size_t).wrapping_mul((*geometry).fill.face_count) as core::ffi::c_uint,
            vb,
            core::mem::size_of::<D2D1_POINT_2F>() as core::ffi::c_uint,
            brush,
            opacity_brush,
        );

        ID3D11Buffer_Release(vb);
        ID3D11Buffer_Release(ib);
    }

    if (*geometry).fill.bezier_vertex_count != 0 {
        buffer_desc.ByteWidth = ((*geometry).fill.bezier_vertex_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_curve_vertex>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER as UINT;
        buffer_data.pSysMem = (*geometry).fill.bezier_vertices as *const core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(vb),
        );
        if hr < 0 as HRESULT {
            ERR!("Failed to create curves vertex buffer, hr %#lx.\n", hr);
            return;
        }

        d2d_device_context_draw(
            render_target,
            D2D_SHAPE_TYPE_CURVE,
            core::ptr::null_mut::<ID3D11Buffer>(),
            (*geometry).fill.bezier_vertex_count as core::ffi::c_uint,
            vb,
            core::mem::size_of::<d2d_curve_vertex>() as core::ffi::c_uint,
            brush,
            opacity_brush,
        );

        ID3D11Buffer_Release(vb);
    }

    if (*geometry).fill.arc_vertex_count != 0 {
        buffer_desc.ByteWidth = ((*geometry).fill.arc_vertex_count as usize)
            .wrapping_mul(core::mem::size_of::<d2d_curve_vertex>() as usize) as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER as UINT;
        buffer_data.pSysMem = (*geometry).fill.arc_vertices as *const core::ffi::c_void;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            core::ptr::addr_of_mut!(buffer_desc),
            core::ptr::addr_of_mut!(buffer_data),
            core::ptr::addr_of_mut!(vb),
        );
        if hr < 0 as HRESULT {
            ERR!("Failed to create arc vertex buffer, hr %#lx.\n", hr);
            return;
        }

        if d2d_device_context_update_ps_cb(
            render_target,
            brush,
            opacity_brush,
            FALSE as BOOL,
            TRUE as BOOL,
        ) >= 0 as HRESULT
        {
            d2d_device_context_draw(
                render_target,
                D2D_SHAPE_TYPE_CURVE,
                core::ptr::null_mut::<ID3D11Buffer>(),
                (*geometry).fill.arc_vertex_count as core::ffi::c_uint,
                vb,
                core::mem::size_of::<d2d_curve_vertex>() as core::ffi::c_uint,
                brush,
                opacity_brush,
            );
        }

        ID3D11Buffer_Release(vb);
    }
}

unsafe extern "system" fn d2d_device_context_FillGeometry(
    iface: *mut ID2D1DeviceContext6,
    geometry: *mut ID2D1Geometry,
    brush: *mut ID2D1Brush,
    opacity_brush: *mut ID2D1Brush,
) {
    let geometry_impl: *const d2d_geometry = unsafe_impl_from_ID2D1Geometry(geometry);
    let opacity_brush_impl: *mut d2d_brush = unsafe_impl_from_ID2D1Brush(opacity_brush);
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let brush_impl: *mut d2d_brush = unsafe_impl_from_ID2D1Brush(brush);

    if (*context).error.code < 0 {
        return;
    }

    if !opacity_brush.is_null() && (*brush_impl).type_ != D2D_BRUSH_TYPE_BITMAP {
        d2d_device_context_set_error(context, D2DERR_INCOMPATIBLE_BRUSH_TYPES);
        return;
    }

    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST {
        d2d_command_list_fill_geometry(
            (*context).target.__bindgen_anon_1.command_list,
            context,
            geometry,
            brush,
            opacity_brush,
        );
    } else {
        d2d_device_context_fill_geometry(context, geometry_impl, brush_impl, opacity_brush_impl);
    }
}

unsafe extern "system" fn d2d_device_context_FillMesh(
    mut iface: *mut ID2D1DeviceContext6,
    mut mesh: *mut ID2D1Mesh,
    mut brush: *mut ID2D1Brush,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_FIXME!("iface %p, mesh %p, brush %p stub!\n", iface, mesh, brush);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_fill_mesh(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            mesh,
            brush,
        );
    }
}

unsafe extern "system" fn d2d_device_context_FillOpacityMask(
    mut iface: *mut ID2D1DeviceContext6,
    mut mask: *mut ID2D1Bitmap,
    mut brush: *mut ID2D1Brush,
    mut content: D2D1_OPACITY_MASK_CONTENT,
    mut dst_rect: *const D2D1_RECT_F,
    mut src_rect: *const D2D1_RECT_F,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_FIXME!("iface %p, mask %p, brush %p, content %#x, dst_rect %s, src_rect %s stub!\n", iface, mask, brush, content as ::core::ffi::c_uint, debug_d2d_rect_f(dst_rect), debug_d2d_rect_f(src_rect));
    if (*context).error.code < 0 {
        return;
    }
    if (*context).drawing_state.antialiasMode as ::core::ffi::c_uint
        != D2D1_ANTIALIAS_MODE_ALIASED as ::core::ffi::c_uint
    {
        d2d_device_context_set_error(context, D2DERR_WRONG_STATE);
        return;
    }
    if content as ::core::ffi::c_uint > D2D1_OPACITY_MASK_CONTENT_TEXT_GDI_COMPATIBLE as ::core::ffi::c_uint {
        d2d_device_context_set_error(context, E_INVALIDARG);
        return;
    }
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_fill_opacity_mask(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            mask,
            brush,
            dst_rect,
            src_rect,
        );
    }
}

unsafe extern "C" fn d2d_device_context_draw_bitmap(
    context: *mut d2d_device_context,
    bitmap: *mut ID2D1Bitmap,
    dst_rect: *const D2D1_RECT_F,
    opacity: f32,
    interpolation_mode: D2D1_INTERPOLATION_MODE,
    src_rect: *const D2D1_RECT_F,
    offset: *const D2D1_POINT_2F,
    perspective_transform: *const D2D1_MATRIX_4X4_F,
) {
    let mut bitmap_brush_desc: D2D1_BITMAP_BRUSH_PROPERTIES1 = core::mem::zeroed();
    let mut brush_desc: D2D1_BRUSH_PROPERTIES = core::mem::zeroed();
    let mut brush: *mut d2d_brush = core::ptr::null_mut();
    let mut size: D2D1_SIZE_F = core::mem::zeroed();
    let mut s: D2D1_RECT_F = core::mem::zeroed();
    let mut d: D2D1_RECT_F = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if !perspective_transform.is_null() {
        FIXME!("Perspective transform is ignored.\n");
    }

    size = ID2D1Bitmap_GetSize(bitmap);
    d2d_rect_set(core::ptr::addr_of_mut!(s), 0.0f32, 0.0f32, size.width, size.height);
    if !src_rect.is_null()
        && (*src_rect).left <= (*src_rect).right
        && (*src_rect).top <= (*src_rect).bottom
    {
        d2d_rect_intersect(core::ptr::addr_of_mut!(s), src_rect);
    }

    if s.left == s.right || s.top == s.bottom {
        return;
    }

    if !dst_rect.is_null() {
        d = *dst_rect;
    } else {
        d.left = 0.0f32;
        d.top = 0.0f32;
        d.right = s.right - s.left;
        d.bottom = s.bottom - s.top;
    }

    if !offset.is_null() {
        d.left += (*offset).x;
        d.top += (*offset).y;
        d.right += (*offset).x;
        d.bottom += (*offset).y;
    }

    bitmap_brush_desc.extendModeX = D2D1_EXTEND_MODE_CLAMP;
    bitmap_brush_desc.extendModeY = D2D1_EXTEND_MODE_CLAMP;
    bitmap_brush_desc.interpolationMode = interpolation_mode;

    brush_desc.opacity = opacity;
    brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._11 = fabsf((d.right - d.left) / (s.right - s.left));
    brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._21 = 0.0f32;
    brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._31 = min!(d.left, d.right) - min!(s.left, s.right) * brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._11;
    brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._12 = 0.0f32;
    brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._22 = fabsf((d.bottom - d.top) / (s.bottom - s.top));
    brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._32 = min!(d.top, d.bottom) - min!(s.top, s.bottom) * brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._22;

    if { hr = d2d_bitmap_brush_create(
        (*context).factory,
        bitmap,
        core::ptr::addr_of_mut!(bitmap_brush_desc),
        core::ptr::addr_of_mut!(brush_desc),
        core::ptr::addr_of_mut!(brush),
    ); hr } < 0
    {
        ERR!("Failed to create bitmap brush, hr %#lx.\n", hr);
        return;
    }

    d2d_device_context_FillRectangle(
        core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface),
        core::ptr::addr_of_mut!(d),
        core::ptr::addr_of_mut!((*brush).ID2D1Brush_iface),
    );
    ID2D1Brush_Release(core::ptr::addr_of_mut!((*brush).ID2D1Brush_iface));
}

unsafe extern "system" fn d2d_device_context_DrawBitmap(
    mut iface: *mut ID2D1DeviceContext6,
    mut bitmap: *mut ID2D1Bitmap,
    mut dst_rect: *const D2D1_RECT_F,
    mut opacity: ::core::ffi::c_float,
    mut interpolation_mode: D2D1_BITMAP_INTERPOLATION_MODE,
    mut src_rect: *const D2D1_RECT_F,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, bitmap %p, dst_rect %s, opacity %.8e, interpolation_mode %#x, src_rect %s.\n", iface, bitmap, debug_d2d_rect_f(dst_rect), opacity as ::core::ffi::c_double, interpolation_mode as ::core::ffi::c_uint, debug_d2d_rect_f(src_rect));
    if interpolation_mode as ::core::ffi::c_uint
        != D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR as ::core::ffi::c_uint
        && interpolation_mode as ::core::ffi::c_uint
            != D2D1_BITMAP_INTERPOLATION_MODE_LINEAR as ::core::ffi::c_uint
    {
        d2d_device_context_set_error(context, E_INVALIDARG);
        return;
    }
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_draw_bitmap(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            bitmap,
            dst_rect,
            opacity,
            d2d1_1_interp_mode_from_d2d1(interpolation_mode),
            src_rect,
            ::core::ptr::null::<D2D1_MATRIX_4X4_F>(),
        );
    } else {
        d2d_device_context_draw_bitmap(
            context,
            bitmap,
            dst_rect,
            opacity,
            d2d1_1_interp_mode_from_d2d1(interpolation_mode),
            src_rect,
            ::core::ptr::null::<D2D1_POINT_2F>(),
            ::core::ptr::null::<D2D1_MATRIX_4X4_F>(),
        );
    };
}

unsafe extern "system" fn d2d_device_context_DrawText(
    iface: *mut ID2D1DeviceContext6,
    string: *const WCHAR,
    string_len: UINT32,
    text_format: *mut IDWriteTextFormat,
    layout_rect: *const D2D1_RECT_F,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut text_layout: *mut IDWriteTextLayout = core::ptr::null_mut();
    let mut dwrite_factory: *mut IDWriteFactory = core::ptr::null_mut();
    let mut origin: D2D1_POINT_2F = core::mem::zeroed();
    let mut width: f32 = 0.0;
    let mut height: f32 = 0.0;
    let mut hr: HRESULT = 0;

    hr = DWriteCreateFactory(
        DWRITE_FACTORY_TYPE_SHARED,
        core::ptr::addr_of!(IID_IDWriteFactory),
        core::ptr::addr_of_mut!(dwrite_factory) as *mut *mut IUnknown,
    );
    if hr < 0 {
        ERR!("Failed to create dwrite factory, hr %#lx.\n", hr);
        return;
    }

    width = max!(0.0f32, (*layout_rect).right - (*layout_rect).left);
    height = max!(0.0f32, (*layout_rect).bottom - (*layout_rect).top);
    if measuring_mode == DWRITE_MEASURING_MODE_NATURAL {
        hr = IDWriteFactory_CreateTextLayout(
            dwrite_factory,
            string,
            string_len,
            text_format,
            width,
            height,
            core::ptr::addr_of_mut!(text_layout),
        );
    } else {
        hr = IDWriteFactory_CreateGdiCompatibleTextLayout(
            dwrite_factory,
            string,
            string_len,
            text_format,
            width,
            height,
            (*render_target).desc.dpiX as FLOAT / 96.0f32,
            core::ptr::addr_of_mut!((*render_target).drawing_state.transform) as *mut DWRITE_MATRIX,
            (measuring_mode == DWRITE_MEASURING_MODE_GDI_NATURAL) as i32,
            core::ptr::addr_of_mut!(text_layout),
        );
    }
    IDWriteFactory_Release(dwrite_factory);
    if hr < 0 {
        ERR!("Failed to create text layout, hr %#lx.\n", hr);
        return;
    }

    d2d_point_set(
        core::ptr::addr_of_mut!(origin),
        min!((*layout_rect).left, (*layout_rect).right),
        min!((*layout_rect).top, (*layout_rect).bottom),
    );
    ID2D1DeviceContext1_DrawTextLayout(
        iface as *mut ID2D1DeviceContext1,
        origin,
        text_layout,
        brush,
        options,
    );
    IDWriteTextLayout_Release(text_layout);
}

unsafe extern "system" fn d2d_device_context_DrawTextLayout(
    iface: *mut ID2D1DeviceContext6,
    mut origin: D2D1_POINT_2F,
    layout: *mut IDWriteTextLayout,
    brush: *mut ID2D1Brush,
    options: D2D1_DRAW_TEXT_OPTIONS,
) {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut ctx: d2d_draw_text_layout_ctx = d2d_draw_text_layout_ctx {
        brush: core::ptr::null_mut::<ID2D1Brush>(),
        options: 0, // D2D1_DRAW_TEXT_OPTIONS_NONE
    };
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, origin %s, layout %p, brush %p, options %#x.\n",
        iface,
        debug_d2d_point_2f(core::ptr::addr_of_mut!(origin)),
        layout,
        brush,
        options as u32
    );

    ctx.brush = brush;
    ctx.options = options;

    hr = IDWriteTextLayout_Draw(
        layout,
        core::ptr::addr_of_mut!(ctx) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*render_target).IDWriteTextRenderer_iface),
        origin.x as FLOAT,
        origin.y as FLOAT,
    );
    if hr < 0 {
        FIXME!("Failed to draw text layout, hr %#lx.\n", hr);
    }
}

unsafe extern "C" fn d2d_device_context_set_aa_mode_from_text_aa_mode(rt: *mut d2d_device_context) -> D2D1_ANTIALIAS_MODE {
    let mut prev_antialias_mode: D2D1_ANTIALIAS_MODE = (*rt).drawing_state.antialiasMode;
    (*rt).drawing_state.antialiasMode = (if (*rt).drawing_state.textAntialiasMode as u32 == D2D1_TEXT_ANTIALIAS_MODE_ALIASED as u32 {
        D2D1_ANTIALIAS_MODE_ALIASED as i32
    } else {
        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE as i32
    }) as D2D1_ANTIALIAS_MODE;
    return prev_antialias_mode;
}

unsafe extern "C" fn d2d_device_context_draw_glyph_run_outline(
    render_target: *mut d2d_device_context,
    baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    brush: *mut ID2D1Brush,
) {
    let mut transform: *mut D2D1_MATRIX_3X2_F = core::ptr::null_mut::<D2D1_MATRIX_3X2_F>();
    let mut prev_transform: D2D1_MATRIX_3X2_F = core::mem::zeroed::<D2D1_MATRIX_3X2_F>();
    let mut prev_antialias_mode: D2D1_ANTIALIAS_MODE;
    let mut geometry: *mut ID2D1PathGeometry = core::ptr::null_mut::<ID2D1PathGeometry>();
    let mut sink: *mut ID2D1GeometrySink = core::ptr::null_mut::<ID2D1GeometrySink>();
    let mut hr: HRESULT;

    hr = ID2D1Factory_CreatePathGeometry((*render_target).factory, core::ptr::addr_of_mut!(geometry));
    if hr < 0 {
        ERR!("Failed to create geometry, hr %#lx.\n", hr);
        return;
    }

    hr = ID2D1PathGeometry_Open(geometry, core::ptr::addr_of_mut!(sink));
    if hr < 0 {
        ERR!("Failed to open geometry sink, hr %#lx.\n", hr);
        ID2D1PathGeometry_Release(geometry);
        return;
    }

    hr = IDWriteFontFace_GetGlyphRunOutline(
        (*glyph_run).fontFace,
        (*glyph_run).fontEmSize,
        (*glyph_run).glyphIndices,
        (*glyph_run).glyphAdvances,
        (*glyph_run).glyphOffsets,
        (*glyph_run).glyphCount,
        (*glyph_run).isSideways,
        ((*glyph_run).bidiLevel & 1) as BOOL,
        sink as *mut IDWriteGeometrySink,
    );
    if hr < 0 {
        ERR!("Failed to get glyph run outline, hr %#lx.\n", hr);
        ID2D1GeometrySink_Release(sink);
        ID2D1PathGeometry_Release(geometry);
        return;
    }

    hr = ID2D1GeometrySink_Close(sink);
    if hr < 0 {
        ERR!("Failed to close geometry sink, hr %#lx.\n", hr);
    }
    ID2D1GeometrySink_Release(sink);

    transform = core::ptr::addr_of_mut!((*render_target).drawing_state.transform);
    prev_transform = *transform;
    (*transform).__bindgen_anon_1.__bindgen_anon_2._31 += baseline_origin.x
        * (*transform).__bindgen_anon_1.__bindgen_anon_2._11
        + baseline_origin.y * (*transform).__bindgen_anon_1.__bindgen_anon_2._21;
    (*transform).__bindgen_anon_1.__bindgen_anon_2._32 += baseline_origin.x
        * (*transform).__bindgen_anon_1.__bindgen_anon_2._12
        + baseline_origin.y * (*transform).__bindgen_anon_1.__bindgen_anon_2._22;
    prev_antialias_mode = d2d_device_context_set_aa_mode_from_text_aa_mode(render_target);
    d2d_device_context_fill_geometry(
        render_target,
        unsafe_impl_from_ID2D1Geometry(geometry as *mut ID2D1Geometry),
        unsafe_impl_from_ID2D1Brush(brush),
        core::ptr::null_mut::<d2d_brush>(),
    );
    (*render_target).drawing_state.antialiasMode = prev_antialias_mode;
    *transform = prev_transform;

    ID2D1PathGeometry_Release(geometry);
}

unsafe extern "C" fn d2d_device_context_draw_glyph_run_bitmap(
    context: *mut d2d_device_context,
    baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    brush: *mut ID2D1Brush,
    rendering_mode: DWRITE_RENDERING_MODE,
    measuring_mode: DWRITE_MEASURING_MODE,
    antialias_mode: DWRITE_TEXT_ANTIALIAS_MODE,
) {
    let mut geometry: *mut ID2D1RectangleGeometry = core::ptr::null_mut();
    let mut opacity_brush: *mut ID2D1BitmapBrush = core::ptr::null_mut();
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES = core::mem::zeroed();
    let mut opacity_bitmap: *mut ID2D1Bitmap = core::ptr::null_mut();
    let mut analysis: *mut IDWriteGlyphRunAnalysis = core::ptr::null_mut();
    let mut texture_type: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_ALIASED_1x1;
    let mut brush_desc: D2D1_BRUSH_PROPERTIES = core::mem::zeroed();
    let mut dwrite_factory: *mut IDWriteFactory2 = core::ptr::null_mut();
    let mut transform: *mut D2D1_MATRIX_3X2_F = core::ptr::null_mut();
    let mut m: D2D1_MATRIX_3X2_F = core::mem::zeroed();
    let mut opacity_values: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut opacity_values_size: size_t = 0;
    let mut bitmap_size: D2D1_SIZE_U = core::mem::zeroed();
    let mut scale_x: f32 = 0.0;
    let mut scale_y: f32 = 0.0;
    let mut run_rect: D2D1_RECT_F = core::mem::zeroed();
    let mut bounds: RECT = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    hr = DWriteCreateFactory(
        DWRITE_FACTORY_TYPE_SHARED,
        core::ptr::addr_of!(IID_IDWriteFactory2),
        core::ptr::addr_of_mut!(dwrite_factory) as *mut *mut IUnknown,
    );
    if hr < 0 {
        ERR!("Failed to create dwrite factory, hr %#lx.\n", hr);
        return;
    }

    'done: {
        transform = core::ptr::addr_of_mut!((*context).drawing_state.transform);

        scale_x = (*context).desc.dpiX / 96.0f32;
        m.__bindgen_anon_1.__bindgen_anon_2._11 = (*transform).__bindgen_anon_1.__bindgen_anon_2._11 * scale_x;
        m.__bindgen_anon_1.__bindgen_anon_2._21 = (*transform).__bindgen_anon_1.__bindgen_anon_2._21 * scale_x;
        m.__bindgen_anon_1.__bindgen_anon_2._31 = (*transform).__bindgen_anon_1.__bindgen_anon_2._31 * scale_x;

        scale_y = (*context).desc.dpiY / 96.0f32;
        m.__bindgen_anon_1.__bindgen_anon_2._12 = (*transform).__bindgen_anon_1.__bindgen_anon_2._12 * scale_y;
        m.__bindgen_anon_1.__bindgen_anon_2._22 = (*transform).__bindgen_anon_1.__bindgen_anon_2._22 * scale_y;
        m.__bindgen_anon_1.__bindgen_anon_2._32 = (*transform).__bindgen_anon_1.__bindgen_anon_2._32 * scale_y;

        hr = IDWriteFactory2_CreateGlyphRunAnalysis(
            dwrite_factory,
            glyph_run,
            core::ptr::addr_of_mut!(m) as *mut DWRITE_MATRIX,
            rendering_mode,
            measuring_mode,
            DWRITE_GRID_FIT_MODE_DEFAULT,
            antialias_mode,
            baseline_origin.x,
            baseline_origin.y,
            core::ptr::addr_of_mut!(analysis),
        );
        IDWriteFactory2_Release(dwrite_factory);
        if hr < 0 {
            ERR!("Failed to create glyph run analysis, hr %#lx.\n", hr);
            return;
        }

        if rendering_mode == DWRITE_RENDERING_MODE_ALIASED || antialias_mode == DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE {
            texture_type = DWRITE_TEXTURE_ALIASED_1x1;
        } else {
            texture_type = DWRITE_TEXTURE_CLEARTYPE_3x1;
        }

        hr = IDWriteGlyphRunAnalysis_GetAlphaTextureBounds(
            analysis,
            texture_type,
            core::ptr::addr_of_mut!(bounds),
        );
        if hr < 0 {
            ERR!("Failed to get alpha texture bounds, hr %#lx.\n", hr);
            break 'done;
        }

        d2d_size_set(
            core::ptr::addr_of_mut!(bitmap_size),
            (bounds.right - bounds.left) as f32,
            (bounds.bottom - bounds.top) as f32,
        );
        if bitmap_size.width == 0 || bitmap_size.height == 0 {
            /* Empty run, nothing to do. */
            break 'done;
        }

        if texture_type == DWRITE_TEXTURE_CLEARTYPE_3x1 {
            bitmap_size.width = bitmap_size.width.wrapping_mul(3);
        }
        opacity_values = calloc(
            bitmap_size.height as size_t,
            bitmap_size.width as size_t,
        );
        if opacity_values.is_null() {
            ERR!("Failed to allocate opacity values.\n");
            break 'done;
        }
        opacity_values_size = bitmap_size.height.wrapping_mul(bitmap_size.width) as size_t;

        hr = IDWriteGlyphRunAnalysis_CreateAlphaTexture(
            analysis,
            texture_type,
            core::ptr::addr_of_mut!(bounds),
            opacity_values as *mut BYTE,
            opacity_values_size as UINT32,
        );
        if hr < 0 {
            ERR!("Failed to create alpha texture, hr %#lx.\n", hr);
            break 'done;
        }

        bitmap_desc.pixelFormat.format = DXGI_FORMAT_A8_UNORM;
        bitmap_desc.pixelFormat.alphaMode = D2D1_ALPHA_MODE_PREMULTIPLIED;
        bitmap_desc.dpiX = (*context).desc.dpiX;
        if texture_type == DWRITE_TEXTURE_CLEARTYPE_3x1 {
            bitmap_desc.dpiX *= 3.0f32;
        }
        bitmap_desc.dpiY = (*context).desc.dpiY;

        hr = d2d_device_context_CreateBitmap(
            core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface),
            bitmap_size,
            opacity_values,
            bitmap_size.width,
            core::ptr::addr_of_mut!(bitmap_desc),
            core::ptr::addr_of_mut!(opacity_bitmap),
        );
        if hr < 0 {
            ERR!("Failed to create opacity bitmap, hr %#lx.\n", hr);
            break 'done;
        }

        d2d_rect_set(
            core::ptr::addr_of_mut!(run_rect),
            bounds.left as f32 / scale_x,
            bounds.top as f32 / scale_y,
            bounds.right as f32 / scale_x,
            bounds.bottom as f32 / scale_y,
        );

        brush_desc.opacity = 1.0f32;
        brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._11 = 1.0f32;
        brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._12 = 0.0f32;
        brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._21 = 0.0f32;
        brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._22 = 1.0f32;
        brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._31 = run_rect.left;
        brush_desc.transform.__bindgen_anon_1.__bindgen_anon_2._32 = run_rect.top;

        hr = d2d_device_context_CreateBitmapBrush(
            core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface),
            opacity_bitmap,
            core::ptr::null::<D2D1_BITMAP_BRUSH_PROPERTIES>(),
            core::ptr::addr_of_mut!(brush_desc),
            core::ptr::addr_of_mut!(opacity_brush),
        );
        if hr < 0 {
            ERR!("Failed to create opacity bitmap brush, hr %#lx.\n", hr);
            break 'done;
        }

        hr = ID2D1Factory_CreateRectangleGeometry(
            (*context).factory,
            core::ptr::addr_of_mut!(run_rect),
            core::ptr::addr_of_mut!(geometry),
        );
        if hr < 0 {
            ERR!("Failed to create geometry, hr %#lx.\n", hr);
            break 'done;
        }

        m = *transform;
        *transform = identity;
        d2d_device_context_fill_geometry(
            context,
            unsafe_impl_from_ID2D1Geometry(geometry as *mut ID2D1Geometry),
            unsafe_impl_from_ID2D1Brush(brush),
            unsafe_impl_from_ID2D1Brush(opacity_brush as *mut ID2D1Brush),
        );
        *transform = m;
    }

    if !geometry.is_null() {
        ID2D1RectangleGeometry_Release(geometry);
    }
    if !opacity_brush.is_null() {
        ID2D1BitmapBrush_Release(opacity_brush);
    }
    if !opacity_bitmap.is_null() {
        ID2D1Bitmap_Release(opacity_bitmap);
    }
    free(opacity_values);
    IDWriteGlyphRunAnalysis_Release(analysis);
}

unsafe extern "C" fn d2d_device_context_draw_glyph_run(
    context: *mut d2d_device_context,
    baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    glyph_run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION,
    brush: *mut ID2D1Brush,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut antialias_mode: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE;
    let mut rendering_params: *mut IDWriteRenderingParams;
    let mut rendering_mode: DWRITE_RENDERING_MODE;
    let mut hr: HRESULT;

    if (*context).error.code < 0 {
        return;
    }

    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_draw_glyph_run(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            baseline_origin,
            glyph_run,
            glyph_run_desc,
            brush,
            measuring_mode,
        );
        return;
    }

    rendering_params = if !(*context).text_rendering_params.is_null() {
        (*context).text_rendering_params
    } else {
        (*context).default_text_rendering_params
    };

    rendering_mode = IDWriteRenderingParams_GetRenderingMode(rendering_params);

    match (*context).drawing_state.textAntialiasMode as ::core::ffi::c_uint {
        D2D1_TEXT_ANTIALIAS_MODE_ALIASED => {
            if rendering_mode as ::core::ffi::c_uint
                == DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL as ::core::ffi::c_uint
                || rendering_mode as ::core::ffi::c_uint
                    == DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL_SYMMETRIC as ::core::ffi::c_uint
                || rendering_mode as ::core::ffi::c_uint
                    == DWRITE_RENDERING_MODE_CLEARTYPE_GDI_NATURAL as ::core::ffi::c_uint
                || rendering_mode as ::core::ffi::c_uint
                    == DWRITE_RENDERING_MODE_CLEARTYPE_GDI_CLASSIC as ::core::ffi::c_uint
            {
                d2d_device_context_set_error(context, E_INVALIDARG);
            }
        }
        D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE => {
            if rendering_mode as ::core::ffi::c_uint
                == DWRITE_RENDERING_MODE_ALIASED as ::core::ffi::c_uint
                || rendering_mode as ::core::ffi::c_uint
                    == DWRITE_RENDERING_MODE_OUTLINE as ::core::ffi::c_uint
            {
                d2d_device_context_set_error(context, E_INVALIDARG);
            }
        }
        D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE => {
            if rendering_mode as ::core::ffi::c_uint
                == DWRITE_RENDERING_MODE_ALIASED as ::core::ffi::c_uint
            {
                d2d_device_context_set_error(context, E_INVALIDARG);
            }
        }
        _ => {}
    }

    if (*context).error.code < 0 {
        return;
    }

    rendering_mode = DWRITE_RENDERING_MODE_DEFAULT;
    match (*context).drawing_state.textAntialiasMode as ::core::ffi::c_uint {
        D2D1_TEXT_ANTIALIAS_MODE_DEFAULT => {
            if IDWriteRenderingParams_GetClearTypeLevel(rendering_params) > 0.0f32 {
                antialias_mode = DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE;
            }
        }
        D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE => {
            antialias_mode = DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE;
        }
        D2D1_TEXT_ANTIALIAS_MODE_ALIASED => {
            rendering_mode = DWRITE_RENDERING_MODE_ALIASED;
        }
        _ => {}
    }

    if rendering_mode as ::core::ffi::c_uint
        == DWRITE_RENDERING_MODE_DEFAULT as ::core::ffi::c_uint
    {
        hr = IDWriteFontFace_GetRecommendedRenderingMode(
            (*glyph_run).fontFace,
            (*glyph_run).fontEmSize,
            (if (*context).desc.dpiX > (*context).desc.dpiY {
                (*context).desc.dpiX as FLOAT
            } else {
                (*context).desc.dpiY as FLOAT
            }) / 96.0f32,
            measuring_mode,
            rendering_params,
            core::ptr::addr_of_mut!(rendering_mode),
        );
        if hr < 0 {
            ERR!("Failed to get recommended rendering mode, hr %#lx.\n", hr);
            rendering_mode = DWRITE_RENDERING_MODE_OUTLINE;
        }
    }

    if rendering_mode as ::core::ffi::c_uint
        == DWRITE_RENDERING_MODE_OUTLINE as ::core::ffi::c_uint
    {
        d2d_device_context_draw_glyph_run_outline(context, baseline_origin, glyph_run, brush);
    } else {
        d2d_device_context_draw_glyph_run_bitmap(
            context,
            baseline_origin,
            glyph_run,
            brush,
            rendering_mode,
            measuring_mode,
            antialias_mode,
        );
    }
}
unsafe extern "system" fn d2d_device_context_DrawGlyphRun(
    iface: *mut ID2D1DeviceContext6,
    baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    brush: *mut ID2D1Brush,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    // C source TRACE block (iface/baseline_origin/glyph_run/brush/measuring_mode) is absent here.

    d2d_device_context_draw_glyph_run(
        context,
        baseline_origin,
        glyph_run,
        core::ptr::null::<DWRITE_GLYPH_RUN_DESCRIPTION>(),
        brush,
        measuring_mode,
    );
}

unsafe extern "system" fn d2d_device_context_SetTransform(
    iface: *mut ID2D1DeviceContext6,
    transform: *const D2D1_MATRIX_3X2_F,
) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST {
        d2d_command_list_set_transform(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            transform,
        );
    }
    (*context).drawing_state.transform = *transform;
}
unsafe extern "system" fn d2d_device_context_GetTransform(
    iface: *mut ID2D1DeviceContext6,
    transform: *mut D2D1_MATRIX_3X2_F,
) {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    *transform = (*render_target).drawing_state.transform;
}
unsafe extern "system" fn d2d_device_context_SetAntialiasMode(
    mut iface: *mut ID2D1DeviceContext6,
    mut antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, antialias_mode %#x stub!\n", iface, antialias_mode as ::core::ffi::c_uint);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_set_antialias_mode(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            antialias_mode,
        );
    }
    (*context).drawing_state.antialiasMode = antialias_mode;
}
unsafe extern "system" fn d2d_device_context_GetAntialiasMode(iface: *mut ID2D1DeviceContext6) -> D2D1_ANTIALIAS_MODE {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return (*render_target).drawing_state.antialiasMode;
}

unsafe extern "system" fn d2d_device_context_SetTextAntialiasMode(
    iface: *mut ID2D1DeviceContext6,
    antialias_mode: D2D1_TEXT_ANTIALIAS_MODE,
) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    if (*context).target.type_ as core::ffi::c_uint == D2D_TARGET_COMMAND_LIST as core::ffi::c_uint {
        d2d_command_list_set_text_antialias_mode(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            antialias_mode,
        );
    }

    (*context).drawing_state.textAntialiasMode = antialias_mode;
}
unsafe extern "system" fn d2d_device_context_GetTextAntialiasMode(iface: *mut ID2D1DeviceContext6) -> D2D1_TEXT_ANTIALIAS_MODE {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return (*render_target).drawing_state.textAntialiasMode;
}
unsafe extern "system" fn d2d_device_context_SetTextRenderingParams(
    mut iface: *mut ID2D1DeviceContext6,
    mut text_rendering_params: *mut IDWriteRenderingParams,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_set_text_rendering_params(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            text_rendering_params,
        );
    }
    if !text_rendering_params.is_null() {
        IDWriteRenderingParams_AddRef(text_rendering_params);
    }
    if !(*context).text_rendering_params.is_null() {
        IDWriteRenderingParams_Release((*context).text_rendering_params);
    }
    (*context).text_rendering_params = text_rendering_params;
}
unsafe extern "system" fn d2d_device_context_GetTextRenderingParams(
    iface: *mut ID2D1DeviceContext6,
    text_rendering_params: *mut *mut IDWriteRenderingParams,
) {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    *text_rendering_params = (*render_target).text_rendering_params;
    if !(*text_rendering_params).is_null() {
        IDWriteRenderingParams_AddRef(*text_rendering_params);
    }
}

unsafe extern "system" fn d2d_device_context_SetTags(
    iface: *mut ID2D1DeviceContext6,
    tag1: D2D1_TAG,
    tag2: D2D1_TAG,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    if (*context).target.type_ as ::core::ffi::c_uint == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint {
        d2d_command_list_set_tags((*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list, tag1, tag2);
    }

    (*context).drawing_state.tag1 = tag1;
    (*context).drawing_state.tag2 = tag2;
}

unsafe extern "system" fn d2d_device_context_GetTags(iface: *mut ID2D1DeviceContext6, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    *tag1 = (*render_target).drawing_state.tag1;
    *tag2 = (*render_target).drawing_state.tag2;
}

unsafe extern "system" fn d2d_device_context_PushLayer(
    iface: *mut ID2D1DeviceContext6,
    layer_parameters: *const D2D1_LAYER_PARAMETERS,
    layer: *mut ID2D1Layer,
) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    if (*context).target.type_ as core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as core::ffi::c_uint
    {
        let mut parameters: D2D1_LAYER_PARAMETERS1 = core::mem::zeroed();

        memcpy(
            core::ptr::addr_of_mut!(parameters) as *mut core::ffi::c_void,
            layer_parameters as *const core::ffi::c_void,
            core::mem::size_of::<D2D1_LAYER_PARAMETERS>(),
        );
        parameters.layerOptions = D2D1_LAYER_OPTIONS1_NONE;
        d2d_command_list_push_layer(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            core::ptr::addr_of_mut!(parameters),
            layer,
        );
    }
}

unsafe extern "system" fn d2d_device_context_PopLayer(mut iface: *mut ID2D1DeviceContext6) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_FIXME!("iface %p stub!\n", iface);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_pop_layer(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
        );
    }
}

unsafe extern "system" fn d2d_device_context_Flush(iface: *mut ID2D1DeviceContext6, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    FIXME!("iface %p, tag1 %p, tag2 %p stub!\n", iface, tag1, tag2);
    if !(*context).ops.is_null() && (*(*context).ops).device_context_present.is_some() {
        (*(*context).ops)
            .device_context_present
            .unwrap_unchecked()((*context).outer_unknown);
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_device_context_SaveDrawingState(
    mut iface: *mut ID2D1DeviceContext6,
    mut state_block: *mut ID2D1DrawingStateBlock,
) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut state_block_impl: *mut d2d_state_block = core::ptr::null_mut::<d2d_state_block>();
    WINE_TRACE!("iface %p, state_block %p.\n", iface, state_block);
    state_block_impl = unsafe_impl_from_ID2D1DrawingStateBlock(state_block);
    if state_block_impl.is_null() {
        return;
    }
    (*state_block_impl).drawing_state = (*render_target).drawing_state;
    if !(*render_target).text_rendering_params.is_null() {
        IDWriteRenderingParams_AddRef((*render_target).text_rendering_params);
    }
    if !(*state_block_impl).text_rendering_params.is_null() {
        IDWriteRenderingParams_Release((*state_block_impl).text_rendering_params);
    }
    (*state_block_impl).text_rendering_params = (*render_target).text_rendering_params;
}

unsafe extern "system" fn d2d_device_context_RestoreDrawingState(
    iface: *mut ID2D1DeviceContext6,
    state_block: *mut ID2D1DrawingStateBlock,
) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut state_block_impl: *mut d2d_state_block;

    state_block_impl = unsafe_impl_from_ID2D1DrawingStateBlock(state_block);
    if state_block_impl.is_null() {
        return;
    }
    if (*context).target.type_ as u32 == D2D_TARGET_COMMAND_LIST as u32 {
        let command_list: *mut d2d_command_list =
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list;

        if (*context).drawing_state.antialiasMode as u32
            != (*state_block_impl).drawing_state.antialiasMode as u32
        {
            d2d_command_list_set_antialias_mode(
                command_list,
                (*state_block_impl).drawing_state.antialiasMode,
            );
        }
        d2d_command_list_set_text_antialias_mode(
            command_list,
            (*state_block_impl).drawing_state.textAntialiasMode,
        );
        d2d_command_list_set_tags(
            command_list,
            (*state_block_impl).drawing_state.tag1,
            (*state_block_impl).drawing_state.tag2,
        );
        d2d_command_list_set_transform(
            command_list,
            core::ptr::addr_of_mut!((*state_block_impl).drawing_state.transform),
        );
        d2d_command_list_set_primitive_blend(
            command_list,
            (*state_block_impl).drawing_state.primitiveBlend,
        );
        d2d_command_list_set_unit_mode(
            command_list,
            (*state_block_impl).drawing_state.unitMode,
        );
        d2d_command_list_set_text_rendering_params(
            command_list,
            (*state_block_impl).text_rendering_params,
        );
    }

    (*context).drawing_state = (*state_block_impl).drawing_state;
    if !(*state_block_impl).text_rendering_params.is_null() {
        IDWriteRenderingParams_AddRef((*state_block_impl).text_rendering_params);
    }
    if !(*context).text_rendering_params.is_null() {
        IDWriteRenderingParams_Release((*context).text_rendering_params);
    }
    (*context).text_rendering_params = (*state_block_impl).text_rendering_params;
}

unsafe extern "system" fn d2d_device_context_PushAxisAlignedClip(
    iface: *mut ID2D1DeviceContext6,
    clip_rect: *const D2D1_RECT_F,
    antialias_mode: D2D1_ANTIALIAS_MODE,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut transformed_rect: D2D1_RECT_F = core::mem::zeroed();
    let mut x_scale: f32 = 0.0;
    let mut y_scale: f32 = 0.0;
    let mut point: D2D1_POINT_2F = core::mem::zeroed();

    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST {
        d2d_command_list_push_clip(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            clip_rect,
            antialias_mode,
        );
    }

    if antialias_mode != D2D1_ANTIALIAS_MODE_ALIASED {
        FIXME!("Ignoring antialias_mode %#x.\n", antialias_mode);
    }

    x_scale = (*context).desc.dpiX / 96.0f32;
    y_scale = (*context).desc.dpiY / 96.0f32;
    d2d_point_transform(
        core::ptr::addr_of_mut!(point),
        core::ptr::addr_of_mut!((*context).drawing_state.transform),
        (*clip_rect).left * x_scale,
        (*clip_rect).top * y_scale,
    );
    d2d_rect_set(
        core::ptr::addr_of_mut!(transformed_rect),
        point.x,
        point.y,
        point.x,
        point.y,
    );
    d2d_point_transform(
        core::ptr::addr_of_mut!(point),
        core::ptr::addr_of_mut!((*context).drawing_state.transform),
        (*clip_rect).left * x_scale,
        (*clip_rect).bottom * y_scale,
    );
    d2d_rect_expand(
        core::ptr::addr_of_mut!(transformed_rect),
        core::ptr::addr_of_mut!(point),
    );
    d2d_point_transform(
        core::ptr::addr_of_mut!(point),
        core::ptr::addr_of_mut!((*context).drawing_state.transform),
        (*clip_rect).right * x_scale,
        (*clip_rect).top * y_scale,
    );
    d2d_rect_expand(
        core::ptr::addr_of_mut!(transformed_rect),
        core::ptr::addr_of_mut!(point),
    );
    d2d_point_transform(
        core::ptr::addr_of_mut!(point),
        core::ptr::addr_of_mut!((*context).drawing_state.transform),
        (*clip_rect).right * x_scale,
        (*clip_rect).bottom * y_scale,
    );
    d2d_rect_expand(
        core::ptr::addr_of_mut!(transformed_rect),
        core::ptr::addr_of_mut!(point),
    );

    if d2d_clip_stack_push(
        core::ptr::addr_of_mut!((*context).clip_stack),
        core::ptr::addr_of_mut!(transformed_rect),
    ) == 0
    {
        WARN!("Failed to push clip rect.\n");
    }
}

unsafe extern "system" fn d2d_device_context_PopAxisAlignedClip(iface: *mut ID2D1DeviceContext6) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_pop_clip(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
        );
    }

    d2d_clip_stack_pop(core::ptr::addr_of_mut!((*context).clip_stack));
}
unsafe extern "system" fn d2d_device_context_Clear(iface: *mut ID2D1DeviceContext6, colour: *const D2D1_COLOR_F) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut map_desc: D3D11_MAPPED_SUBRESOURCE = core::mem::zeroed();
    let mut d3d_context: *mut ID3D11DeviceContext = core::ptr::null_mut();
    let mut ps_cb_data: *mut d2d_ps_cb = core::ptr::null_mut();
    let mut vs_cb_data: *mut d2d_vs_cb = core::ptr::null_mut();
    let mut c: *mut D2D1_COLOR_F = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST
    {
        d2d_command_list_clear((*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list, colour);
        return;
    }

    ID3D11Device1_GetImmediateContext((*context).d3d_device, &mut d3d_context);

    hr = ID3D11DeviceContext_Map(d3d_context, (*context).vs_cb as *mut ID3D11Resource,
            0, D3D11_MAP_WRITE_DISCARD, 0, &mut map_desc);
    if hr < 0
    {
        WARN!("Failed to map vs constant buffer, hr %#lx.\n", hr);
        ID3D11DeviceContext_Release(d3d_context);
        return;
    }

    vs_cb_data = map_desc.pData as *mut d2d_vs_cb;
    (*vs_cb_data).transform_geometry._11 = 1.0f32;
    (*vs_cb_data).transform_geometry._21 = 0.0f32;
    (*vs_cb_data).transform_geometry._31 = 0.0f32;
    (*vs_cb_data).transform_geometry.pad0 = 0.0f32;
    (*vs_cb_data).transform_geometry._12 = 0.0f32;
    (*vs_cb_data).transform_geometry._22 = 1.0f32;
    (*vs_cb_data).transform_geometry._32 = 0.0f32;
    (*vs_cb_data).transform_geometry.stroke_width = 0.0f32;
    (*vs_cb_data).transform_rtx.x = 1.0f32;
    (*vs_cb_data).transform_rtx.y = 0.0f32;
    (*vs_cb_data).transform_rtx.z = 1.0f32;
    (*vs_cb_data).transform_rtx.w = 1.0f32;
    (*vs_cb_data).transform_rty.x = 0.0f32;
    (*vs_cb_data).transform_rty.y = 1.0f32;
    (*vs_cb_data).transform_rty.z = 1.0f32;
    (*vs_cb_data).transform_rty.w = -1.0f32;

    ID3D11DeviceContext_Unmap(d3d_context, (*context).vs_cb as *mut ID3D11Resource, 0);

    hr = ID3D11DeviceContext_Map(d3d_context, (*context).ps_cb as *mut ID3D11Resource,
            0, D3D11_MAP_WRITE_DISCARD, 0, &mut map_desc);
    if hr < 0
    {
        WARN!("Failed to map ps constant buffer, hr %#lx.\n", hr);
        ID3D11DeviceContext_Release(d3d_context);
        return;
    }

    ps_cb_data = map_desc.pData as *mut d2d_ps_cb;
    memset(ps_cb_data as *mut core::ffi::c_void, 0,
            core::mem::size_of::<d2d_ps_cb>() as size_t);
    (*ps_cb_data).colour_brush.type_ = D2D_BRUSH_TYPE_SOLID;
    (*ps_cb_data).colour_brush.opacity = 1.0f32;
    (*ps_cb_data).opacity_brush.type_ = D2D_BRUSH_TYPE_COUNT;
    c = &mut (*ps_cb_data).colour_brush.u.solid.colour;
    if !colour.is_null()
    {
        *c = *colour;
    }
    if (*context).desc.pixelFormat.alphaMode == D2D1_ALPHA_MODE_IGNORE
    {
        (*c).a = 1.0f32;
    }
    (*c).r *= (*c).a;
    (*c).g *= (*c).a;
    (*c).b *= (*c).a;

    ID3D11DeviceContext_Unmap(d3d_context, (*context).ps_cb as *mut ID3D11Resource, 0);
    ID3D11DeviceContext_Release(d3d_context);

    d2d_device_context_draw(context, D2D_SHAPE_TYPE_TRIANGLE, (*context).ib, 6,
            (*context).vb, (*context).vb_stride, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "system" fn d2d_device_context_BeginDraw(mut iface: *mut ID2D1DeviceContext6) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p.\n", iface);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_begin_draw(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
        );
    }
    memset(
        core::ptr::addr_of_mut!((*context).error) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<d2d_error_state>() as size_t,
    );
}
unsafe extern "system" fn d2d_device_context_EndDraw(
    mut iface: *mut ID2D1DeviceContext6,
    mut tag1: *mut D2D1_TAG,
    mut tag2: *mut D2D1_TAG,
) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, tag1 %p, tag2 %p.\n", iface, tag1, tag2);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("Unimplemented for command list target.\n");
        return E_NOTIMPL;
    }
    if !tag1.is_null() {
        *tag1 = (*context).error.tag1;
    }
    if !tag2.is_null() {
        *tag2 = (*context).error.tag2;
    }
    if !(*context).ops.is_null() && (*(*context).ops).device_context_present.is_some() {
        hr = (*(*context).ops)
            .device_context_present
            .unwrap_unchecked()((*context).outer_unknown);
        if hr < 0 as HRESULT {
            (*context).error.code = hr;
        }
    }
    return (*context).error.code;
}
unsafe extern "system" fn d2d_device_context_GetPixelFormat(
    iface: *mut ID2D1DeviceContext6,
    format: *mut D2D1_PIXEL_FORMAT,
) -> *mut D2D1_PIXEL_FORMAT {
    let render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    *format = (*render_target).desc.pixelFormat;
    return format;
}

unsafe extern "system" fn d2d_device_context_SetDpi(iface: *mut ID2D1DeviceContext6, mut dpi_x: f32, mut dpi_y: f32) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    TRACE!("iface %p, dpi_x %.8e, dpi_y %.8e.\n", iface, dpi_x as core::ffi::c_double, dpi_y as core::ffi::c_double);

    if dpi_x == 0.0f32 && dpi_y == 0.0f32 {
        dpi_x = 96.0f32;
        dpi_y = 96.0f32;
    } else if dpi_x <= 0.0f32 || dpi_y <= 0.0f32 {
        return;
    }

    (*render_target).desc.dpiX = dpi_x;
    (*render_target).desc.dpiY = dpi_y;
}
unsafe extern "system" fn d2d_device_context_GetDpi(iface: *mut ID2D1DeviceContext6, dpi_x: *mut f32, dpi_y: *mut f32) {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    *dpi_x = (*render_target).desc.dpiX;
    *dpi_y = (*render_target).desc.dpiY;
}
unsafe extern "system" fn d2d_device_context_GetSize(iface: *mut ID2D1DeviceContext6, size: *mut D2D1_SIZE_F) -> *mut D2D1_SIZE_F {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    TRACE!("iface %p, size %p.\n", iface, size);

    (*size).width = (*render_target).pixel_size.width as f32 / ((*render_target).desc.dpiX / 96.0f32);
    (*size).height = (*render_target).pixel_size.height as f32 / ((*render_target).desc.dpiY / 96.0f32);
    return size;
}
unsafe extern "system" fn d2d_device_context_GetPixelSize(
    mut iface: *mut ID2D1DeviceContext6,
    mut pixel_size: *mut D2D1_SIZE_U,
) -> *mut D2D1_SIZE_U {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, pixel_size %p.\n", iface, pixel_size);
    *pixel_size = (*render_target).pixel_size;
    return pixel_size;
}
unsafe extern "system" fn d2d_device_context_GetMaximumBitmapSize(
    iface: *mut ID2D1DeviceContext6,
) -> UINT32 {
    // TRACE("iface %p.\n", iface);
    D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION
}
unsafe extern "system" fn d2d_device_context_IsSupported(
    iface: *mut ID2D1DeviceContext6,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
) -> BOOL {
    // FIXME("iface %p, desc %p stub!\n", iface, desc);
    (FALSE as i32)
}

unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_CreateBitmap(iface: *mut ID2D1DeviceContext6, size: D2D1_SIZE_U, src_data: *const core::ffi::c_void, pitch: UINT32, desc: *const D2D1_BITMAP_PROPERTIES1, bitmap: *mut *mut ID2D1Bitmap1) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_bitmap = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ({ hr = d2d_bitmap_create(context, size, src_data, pitch, desc, core::ptr::addr_of_mut!(object)); hr } >= 0) {
        *bitmap = core::ptr::addr_of_mut!((*object).ID2D1Bitmap1_iface);
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_CreateBitmapFromWicBitmap(
    iface: *mut ID2D1DeviceContext6,
    bitmap_source: *mut IWICBitmapSource,
    desc: *const D2D1_BITMAP_PROPERTIES1,
    bitmap: *mut *mut ID2D1Bitmap1,
) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_bitmap = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d2d_bitmap_create_from_wic_bitmap(
        context,
        bitmap_source,
        desc,
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *bitmap = core::ptr::addr_of_mut!((*object).ID2D1Bitmap1_iface);
    }

    return hr;
}
unsafe extern "system" fn d2d_device_context_CreateColorContext(
    iface: *mut ID2D1DeviceContext6,
    space: D2D1_COLOR_SPACE,
    profile: *const BYTE,
    profile_size: UINT32,
    color_context: *mut *mut ID2D1ColorContext,
) -> HRESULT {
    // FIXME("iface %p, space %#x, profile %p, profile_size %u, color_context %p stub!\n", iface, space, profile, profile_size, color_context);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateColorContextFromFilename(
    iface: *mut ID2D1DeviceContext6,
    filename: *const WCHAR,
    color_context: *mut *mut ID2D1ColorContext,
) -> HRESULT {
    // FIXME("iface %p, filename %s, color_context %p stub!\n", iface, debugstr_w(filename), color_context);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateColorContextFromWicColorContext(
    iface: *mut ID2D1DeviceContext6,
    wic_color_context: *mut IWICColorContext,
    color_context: *mut *mut ID2D1ColorContext,
) -> HRESULT {
    // FIXME("iface %p, wic_color_context %p, color_context %p stub!\n", iface, wic_color_context, color_context);
    E_NOTIMPL
}

unsafe extern "C" fn d2d_bitmap_check_options_with_surface(
    mut options: ::core::ffi::c_uint,
    mut surface_options: ::core::ffi::c_uint,
) -> BOOL {
    let matched = options == D2D1_BITMAP_OPTIONS_NONE
        || options == D2D1_BITMAP_OPTIONS_TARGET
        || options == (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)
        || options == (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW | D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE)
        || options == (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE)
        || options == (D2D1_BITMAP_OPTIONS_CANNOT_DRAW | D2D1_BITMAP_OPTIONS_CPU_READ)
        || options == D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
    if !matched {
        WARN!("Invalid bitmap options %#x.\n", options);
        return (FALSE) as BOOL;
    }

    if options != 0
        && (options & D2D1_BITMAP_OPTIONS_TARGET) != (surface_options & D2D1_BITMAP_OPTIONS_TARGET)
    {
        return (FALSE) as BOOL;
    }
    if (options & D2D1_BITMAP_OPTIONS_CANNOT_DRAW) == 0 && (surface_options & D2D1_BITMAP_OPTIONS_CANNOT_DRAW) != 0 {
        return (FALSE) as BOOL;
    }
    if (options & D2D1_BITMAP_OPTIONS_TARGET) != 0 {
        if (options & D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE) != 0 && (surface_options & D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE) == 0 {
            return (FALSE) as BOOL;
        }
        return (TRUE) as BOOL;
    }

    if (options & D2D1_BITMAP_OPTIONS_CANNOT_DRAW) != 0 {
        if (surface_options & D2D1_BITMAP_OPTIONS_CANNOT_DRAW) == 0 {
            return (FALSE) as BOOL;
        }

        if (options & D2D1_BITMAP_OPTIONS_CPU_READ) != 0 && (surface_options & D2D1_BITMAP_OPTIONS_CPU_READ) == 0 {
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "system" fn d2d_device_context_CreateBitmapFromDxgiSurface(
    iface: *mut ID2D1DeviceContext6,
    surface: *mut IDXGISurface,
    mut desc: *const D2D1_BITMAP_PROPERTIES1,
    bitmap: *mut *mut ID2D1Bitmap1,
) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed();
    let mut surface_options: u32 = 0;
    let mut object: *mut d2d_bitmap = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    surface_options = d2d_get_bitmap_options_for_surface(surface);

    if !desc.is_null() {
        if d2d_bitmap_check_options_with_surface((*desc).bitmapOptions, surface_options) == 0 {
            WARN!(
                "Incompatible bitmap options %#x, surface options %#x.\n",
                (*desc).bitmapOptions,
                surface_options
            );
            return E_INVALIDARG;
        }
    } else {
        let mut surface_desc: DXGI_SURFACE_DESC = core::mem::zeroed();

        hr = IDXGISurface_GetDesc(surface, core::ptr::addr_of_mut!(surface_desc));
        if hr < 0 {
            WARN!("Failed to get surface desc, hr %#lx.\n", hr);
            return hr;
        }

        memset(
            core::ptr::addr_of_mut!(bitmap_desc) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<D2D1_BITMAP_PROPERTIES1>() as usize,
        );
        bitmap_desc.pixelFormat.format = surface_desc.Format;
        bitmap_desc.pixelFormat.alphaMode = D2D1_ALPHA_MODE_PREMULTIPLIED;
        bitmap_desc.bitmapOptions = surface_options as D2D1_BITMAP_OPTIONS;
        desc = core::ptr::addr_of_mut!(bitmap_desc);
    }

    hr = d2d_bitmap_create_shared(
        context,
        core::ptr::addr_of!(IID_IDXGISurface),
        surface as *mut core::ffi::c_void,
        desc,
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *bitmap = core::ptr::addr_of_mut!((*object).ID2D1Bitmap1_iface);
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateEffect(
    mut iface: *mut ID2D1DeviceContext6,
    effect_id: *const CLSID,
    mut effect: *mut *mut ID2D1Effect,
) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, effect_id %s, effect %p.\n", iface, debugstr_guid(effect_id as *const GUID), effect);
    return d2d_effect_create(context, effect_id, effect);
}
unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_CreateGradientStopCollection(
    iface: *mut ID2D1DeviceContext6,
    stops: *const D2D1_GRADIENT_STOP,
    stop_count: UINT32,
    preinterpolation_space: D2D1_COLOR_SPACE,
    postinterpolation_space: D2D1_COLOR_SPACE,
    buffer_precision: D2D1_BUFFER_PRECISION,
    extend_mode: D2D1_EXTEND_MODE,
    color_interpolation_mode: D2D1_COLOR_INTERPOLATION_MODE,
    gradient: *mut *mut ID2D1GradientStopCollection1,
) -> HRESULT {
    // FIXME("iface %p, stops %p, stop_count %u, preinterpolation_space %#x, postinterpolation_space %#x, buffer_precision %#x, extend_mode %#x, color_interpolation_mode %#x, gradient %p stub!\n", iface, stops, stop_count, preinterpolation_space, postinterpolation_space, buffer_precision, extend_mode, color_interpolation_mode, gradient);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_device_context_CreateImageBrush(
    iface: *mut ID2D1DeviceContext6,
    image: *mut ID2D1Image,
    image_brush_desc: *const D2D1_IMAGE_BRUSH_PROPERTIES,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1ImageBrush,
) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_brush = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if {
        hr = d2d_image_brush_create(
            (*context).factory,
            image,
            image_brush_desc,
            brush_desc,
            core::ptr::addr_of_mut!(object),
        );
        hr
    } >= 0
    {
        *brush = core::ptr::addr_of_mut!((*object).ID2D1Brush_iface) as *mut ID2D1ImageBrush;
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_CreateBitmapBrush(
    iface: *mut ID2D1DeviceContext6,
    bitmap: *mut ID2D1Bitmap,
    bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES1,
    brush_desc: *const D2D1_BRUSH_PROPERTIES,
    brush: *mut *mut ID2D1BitmapBrush1,
) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_brush = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d2d_bitmap_brush_create(
        (*context).factory,
        bitmap,
        bitmap_brush_desc,
        brush_desc,
        core::ptr::addr_of_mut!(object),
    );
    if hr >= 0 {
        *brush = core::ptr::addr_of_mut!((*object).ID2D1Brush_iface) as *mut ID2D1BitmapBrush1;
    }

    return hr;
}

unsafe extern "system" fn d2d_device_context_CreateCommandList(
    iface: *mut ID2D1DeviceContext6,
    command_list: *mut *mut ID2D1CommandList,
) -> HRESULT {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut object: *mut d2d_command_list = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d2d_command_list_create((*context).factory, core::ptr::addr_of_mut!(object));
    if hr >= 0 {
        *command_list = core::ptr::addr_of_mut!((*object).ID2D1CommandList_iface);
    }

    return hr;
}
unsafe extern "system" fn d2d_device_context_IsDxgiFormatSupported(
    iface: *mut ID2D1DeviceContext6,
    format: DXGI_FORMAT,
) -> BOOL {
    // FIXME("iface %p, format %#x stub!\n", iface, format);
    (FALSE as i32)
}

unsafe extern "system" fn d2d_device_context_IsBufferPrecisionSupported(iface: *mut ID2D1DeviceContext6, buffer_precision: D2D1_BUFFER_PRECISION) -> BOOL {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut format: DXGI_FORMAT;
    let mut support: UINT = 0;
    let mut hr: HRESULT;

    match buffer_precision {
        D2D1_BUFFER_PRECISION_8BPC_UNORM => { format = DXGI_FORMAT_R8G8B8A8_UNORM; }
        D2D1_BUFFER_PRECISION_8BPC_UNORM_SRGB => { format = DXGI_FORMAT_R8G8B8A8_UNORM_SRGB; }
        D2D1_BUFFER_PRECISION_16BPC_UNORM => { format = DXGI_FORMAT_R16G16B16A16_UNORM; }
        D2D1_BUFFER_PRECISION_16BPC_FLOAT => { format = DXGI_FORMAT_R16G16B16A16_FLOAT; }
        D2D1_BUFFER_PRECISION_32BPC_FLOAT => { format = DXGI_FORMAT_R32G32B32A32_FLOAT; }
        _ => {
            WARN!("Unexpected precision %u.\n", buffer_precision);
            return (FALSE) as BOOL;
        }
    }

    hr = ID3D11Device1_CheckFormatSupport((*context).d3d_device, format, core::ptr::addr_of_mut!(support));
    if hr < 0 {
        WARN!("Format support check failed, hr %#lx.\n", hr);
    }

    return ((support & D3D11_FORMAT_SUPPORT_BUFFER) != 0) as BOOL;
}

unsafe extern "system" fn d2d_device_context_GetImageLocalBounds(iface: *mut ID2D1DeviceContext6, image: *mut ID2D1Image, local_bounds: *mut D2D1_RECT_F) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut pixel_size: D2D_SIZE_U = D2D_SIZE_U { width: 0, height: 0 };
    let mut bitmap: *mut ID2D1Bitmap = core::ptr::null_mut();
    let mut size: D2D_SIZE_F = D2D_SIZE_F { width: 0.0, height: 0.0 };

    if ID2D1Image_QueryInterface(
        image,
        core::ptr::addr_of!(IID_ID2D1Bitmap),
        core::ptr::addr_of_mut!(bitmap) as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        (*local_bounds).left = 0.0f32;
        (*local_bounds).top = 0.0f32;
        match (*context).drawing_state.unitMode as u32 {
            D2D1_UNIT_MODE_DIPS => {
                size = ID2D1Bitmap_GetSize(bitmap);
                (*local_bounds).right = size.width;
                (*local_bounds).bottom = size.height;
            }
            D2D1_UNIT_MODE_PIXELS => {
                pixel_size = ID2D1Bitmap_GetPixelSize(bitmap);
                (*local_bounds).right = pixel_size.width as f32;
                (*local_bounds).bottom = pixel_size.height as f32;
            }
            _ => {
                WARN!("Unknown unit mode %#x.\n", (*context).drawing_state.unitMode);
            }
        }
        ID2D1Bitmap_Release(bitmap);

        return S_OK;
    } else {
        return E_NOTIMPL;
    }
}
unsafe extern "system" fn d2d_device_context_GetImageWorldBounds(
    iface: *mut ID2D1DeviceContext6,
    image: *mut ID2D1Image,
    world_bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, image %p, world_bounds %p stub!\n", iface, image, world_bounds);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_GetGlyphRunWorldBounds(
    iface: *mut ID2D1DeviceContext6,
    mut baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    measuring_mode: DWRITE_MEASURING_MODE,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    FIXME!(
        "iface %p, baseline_origin %s, glyph_run %p, measuring_mode %#x, bounds %p stub!\n",
        iface,
        debug_d2d_point_2f(core::ptr::addr_of_mut!(baseline_origin)),
        glyph_run,
        measuring_mode as u32,
        bounds
    );

    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_device_context_GetDevice(iface: *mut ID2D1DeviceContext6, device: *mut *mut ID2D1Device) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, device %p.\n", iface, device);
    *device = core::ptr::addr_of_mut!((*(*context).device).ID2D1Device6_iface) as *mut ID2D1Device;
    ID2D1Device_AddRef(*device);
}

unsafe extern "C" fn d2d_device_context_reset_target(context: *mut d2d_device_context) {
    if (*context).target.object.is_null() {
        return;
    }

    IUnknown_Release(((*context).target.object).cast());
    memset(
        core::ptr::addr_of_mut!((*context).target) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<d2d_device_context__bindgen_ty_1>() // C: sizeof(context->target),
    );

    /* Note that DPI settings are kept. */
    memset(
        core::ptr::addr_of_mut!((*context).desc.pixelFormat) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<D2D1_PIXEL_FORMAT>() as usize,
    );
    memset(
        core::ptr::addr_of_mut!((*context).pixel_size) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<D2D1_SIZE_U>() as usize,
    );

    if !(*context).bs.is_null() {
        ID3D11BlendState_Release((*context).bs);
    }
    (*context).bs = core::ptr::null_mut::<ID3D11BlendState>();
}
unsafe extern "system" fn d2d_device_context_SetTarget(iface: *mut ID2D1DeviceContext6, target: *mut ID2D1Image) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut command_list_impl: *mut d2d_command_list = core::ptr::null_mut::<d2d_command_list>();
    let mut bitmap_impl: *mut d2d_bitmap = core::ptr::null_mut::<d2d_bitmap>();
    let mut command_list: *mut ID2D1CommandList = core::ptr::null_mut::<ID2D1CommandList>();
    let mut blend_desc: D3D11_BLEND_DESC = core::mem::zeroed::<D3D11_BLEND_DESC>();
    let mut bitmap: *mut ID2D1Bitmap = core::ptr::null_mut::<ID2D1Bitmap>();
    let mut hr: HRESULT;

    TRACE!("iface %p, target %p.\n", iface, target);

    if target.is_null() {
        d2d_device_context_reset_target(context);
        return;
    }

    if ID2D1Image_QueryInterface(
        target,
        core::ptr::addr_of!(IID_ID2D1Bitmap),
        core::ptr::addr_of_mut!(bitmap) as *mut *mut core::ffi::c_void,
    ) >= (0 as HRESULT)
    {
        bitmap_impl = unsafe_impl_from_ID2D1Bitmap(bitmap);

        if ((*bitmap_impl).options & (D2D1_BITMAP_OPTIONS_TARGET as core::ffi::c_uint)) == 0 {
            ID2D1Bitmap_Release(bitmap);
            d2d_device_context_set_error(context, D2DERR_INVALID_TARGET as HRESULT);
            return;
        }

        d2d_device_context_reset_target(context);

        /* Set sizes and pixel format. */
        (*context).pixel_size = (*bitmap_impl).pixel_size;
        (*context).desc.pixelFormat = (*bitmap_impl).format;
        (*context).target.__bindgen_anon_1.bitmap = bitmap_impl as *mut d2d_bitmap;
        (*context).target.object = target;
        (*context).target.type_ = D2D_TARGET_BITMAP;

        memset(
            core::ptr::addr_of_mut!(blend_desc) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<D3D11_BLEND_DESC>(),
        );
        blend_desc.IndependentBlendEnable = FALSE as BOOL;
        blend_desc.RenderTarget[0 as usize].BlendEnable = TRUE as BOOL;
        blend_desc.RenderTarget[0 as usize].SrcBlend = D3D11_BLEND_ONE;
        blend_desc.RenderTarget[0 as usize].DestBlend = D3D11_BLEND_INV_SRC_ALPHA;
        blend_desc.RenderTarget[0 as usize].BlendOp = D3D11_BLEND_OP_ADD;
        blend_desc.RenderTarget[0 as usize].SrcBlendAlpha = D3D11_BLEND_ONE;
        blend_desc.RenderTarget[0 as usize].DestBlendAlpha = D3D11_BLEND_INV_SRC_ALPHA;
        blend_desc.RenderTarget[0 as usize].BlendOpAlpha = D3D11_BLEND_OP_ADD;
        blend_desc.RenderTarget[0 as usize].RenderTargetWriteMask =
            D3D11_COLOR_WRITE_ENABLE_ALL as UINT8;
        hr = ID3D11Device1_CreateBlendState(
            (*context).d3d_device,
            core::ptr::addr_of_mut!(blend_desc),
            core::ptr::addr_of_mut!((*context).bs),
        );
        if hr < (0 as HRESULT) {
            WARN!("Failed to create blend state, hr %#lx.\n", hr);
        }
    } else if ID2D1Image_QueryInterface(
        target,
        core::ptr::addr_of!(IID_ID2D1CommandList),
        core::ptr::addr_of_mut!(command_list) as *mut *mut core::ffi::c_void,
    ) >= (0 as HRESULT)
    {
        command_list_impl = unsafe_impl_from_ID2D1CommandList(command_list);

        d2d_device_context_reset_target(context);

        (*context).target.__bindgen_anon_1.command_list = command_list_impl as *mut d2d_command_list;
        (*context).target.object = target;
        (*context).target.type_ = D2D_TARGET_COMMAND_LIST;
    } else {
        WARN!("Unsupported target type.\n");
    }
}

unsafe extern "system" fn d2d_device_context_GetTarget(iface: *mut ID2D1DeviceContext6, target: *mut *mut ID2D1Image) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    *target = if !(*context).target.object.is_null() {
        (*context).target.object
    } else {
        core::ptr::null_mut()
    };
    if !(*target).is_null() {
        ID2D1Image_AddRef(*target);
    }
}
unsafe extern "system" fn d2d_device_context_SetRenderingControls(
    iface: *mut ID2D1DeviceContext6,
    rendering_controls: *const D2D1_RENDERING_CONTROLS,
) {
    // FIXME("iface %p, rendering_controls %p stub!\n", iface, rendering_controls);
}
unsafe extern "system" fn d2d_device_context_GetRenderingControls(
    iface: *mut ID2D1DeviceContext6,
    rendering_controls: *mut D2D1_RENDERING_CONTROLS,
) {
    // FIXME("iface %p, rendering_controls %p stub!\n", iface, rendering_controls);
}
unsafe extern "system" fn d2d_device_context_SetPrimitiveBlend(iface: *mut ID2D1DeviceContext6, primitive_blend: D2D1_PRIMITIVE_BLEND) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    if primitive_blend as u32 > D2D1_PRIMITIVE_BLEND_MAX as u32 {
        WARN!("Unknown blend mode %u.\n", primitive_blend);
        return;
    }

    if (*context).target.type_ as u32 == D2D_TARGET_COMMAND_LIST as u32 {
        d2d_command_list_set_primitive_blend(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            primitive_blend,
        );
    }

    (*context).drawing_state.primitiveBlend = primitive_blend;
}

unsafe extern "system" fn d2d_device_context_GetPrimitiveBlend(iface: *mut ID2D1DeviceContext6) -> D2D1_PRIMITIVE_BLEND {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return (*context).drawing_state.primitiveBlend;
}
unsafe extern "system" fn d2d_device_context_SetUnitMode(iface: *mut ID2D1DeviceContext6, unit_mode: D2D1_UNIT_MODE) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    TRACE!("iface %p, unit_mode %#x.\n", iface, unit_mode as u32);

    if unit_mode != D2D1_UNIT_MODE_DIPS && unit_mode != D2D1_UNIT_MODE_PIXELS {
        WARN!("Unknown unit mode %#x.\n", unit_mode as u32);
        return;
    }

    if (*context).target.type_ == D2D_TARGET_COMMAND_LIST {
        d2d_command_list_set_unit_mode((*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list, unit_mode);
    }

    (*context).drawing_state.unitMode = unit_mode;
}
unsafe extern "system" fn d2d_device_context_GetUnitMode(iface: *mut ID2D1DeviceContext6) -> D2D1_UNIT_MODE {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);

    return (*context).drawing_state.unitMode;
}
unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_DrawGlyphRun(
    mut iface: *mut ID2D1DeviceContext6,
    mut baseline_origin: D2D1_POINT_2F,
    mut glyph_run: *const DWRITE_GLYPH_RUN,
    mut glyph_run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION,
    mut brush: *mut ID2D1Brush,
    mut measuring_mode: DWRITE_MEASURING_MODE,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, baseline_origin %s, glyph_run %p, glyph_run_desc %p, brush %p, measuring_mode %#x.\n", iface, debug_d2d_point_2f(&raw mut baseline_origin), glyph_run, glyph_run_desc, brush, measuring_mode as u32);
    d2d_device_context_draw_glyph_run(
        context,
        baseline_origin,
        glyph_run,
        glyph_run_desc,
        brush,
        measuring_mode,
    );
}
unsafe extern "system" fn d2d_device_context_DrawImage(
    iface: *mut ID2D1DeviceContext6,
    image: *mut ID2D1Image,
    target_offset: *const D2D1_POINT_2F,
    image_rect: *const D2D1_RECT_F,
    interpolation_mode: D2D1_INTERPOLATION_MODE,
    composite_mode: D2D1_COMPOSITE_MODE,
) {
    let context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    let mut bitmap: *mut ID2D1Bitmap = core::ptr::null_mut();

    TRACE!(
        "iface %p, image %p, target_offset %s, image_rect %s, interpolation_mode %#x, composite_mode %#x.\n",
        iface,
        image,
        debug_d2d_point_2f(target_offset),
        debug_d2d_rect_f(image_rect),
        interpolation_mode as ::core::ffi::c_uint,
        composite_mode as ::core::ffi::c_uint
    );

    if (*context).target.type_ as ::core::ffi::c_uint == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint {
        d2d_command_list_draw_image(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            image,
            target_offset,
            image_rect,
            interpolation_mode,
            composite_mode,
        );
        return;
    }

    if composite_mode as ::core::ffi::c_uint != D2D1_COMPOSITE_MODE_SOURCE_OVER as ::core::ffi::c_uint {
        FIXME!("Unhandled composite mode %#x.\n", composite_mode as ::core::ffi::c_uint);
    }

    if ID2D1Image_QueryInterface(
        image,
        core::ptr::addr_of!(IID_ID2D1Bitmap),
        core::ptr::addr_of_mut!(bitmap) as *mut *mut ::core::ffi::c_void,
    ) >= 0 as HRESULT
    {
        d2d_device_context_draw_bitmap(
            context,
            bitmap,
            core::ptr::null::<D2D1_RECT_F>(),
            1.0f32,
            interpolation_mode,
            image_rect,
            target_offset,
            core::ptr::null::<D2D1_MATRIX_4X4_F>(),
        );

        ID2D1Bitmap_Release(bitmap);
        return;
    }

    FIXME!("Unhandled image %p.\n", image);
}
unsafe extern "system" fn d2d_device_context_DrawGdiMetafile(
    mut iface: *mut ID2D1DeviceContext6,
    mut metafile: *mut ID2D1GdiMetafile,
    mut target_offset: *const D2D1_POINT_2F,
) {
    WINE_FIXME!("iface %p, metafile %p, target_offset %s stub!\n", iface, metafile, debug_d2d_point_2f(target_offset));
}
unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_DrawBitmap(
    iface: *mut ID2D1DeviceContext6,
    bitmap: *mut ID2D1Bitmap,
    dst_rect: *const D2D1_RECT_F,
    opacity: ::core::ffi::c_float,
    interpolation_mode: D2D1_INTERPOLATION_MODE,
    src_rect: *const D2D1_RECT_F,
    perspective_transform: *const D2D1_MATRIX_4X4_F,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_TRACE!("iface %p, bitmap %p, dst_rect %s, opacity %.8e, interpolation_mode %#x, src_rect %s, perspective_transform %p.\n", iface, bitmap, debug_d2d_rect_f(dst_rect), opacity as ::core::ffi::c_double, interpolation_mode as ::core::ffi::c_uint, debug_d2d_rect_f(src_rect), perspective_transform);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_draw_bitmap(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            bitmap,
            dst_rect,
            opacity,
            interpolation_mode,
            src_rect,
            perspective_transform,
        );
    } else {
        d2d_device_context_draw_bitmap(
            context,
            bitmap,
            dst_rect,
            opacity,
            interpolation_mode,
            src_rect,
            ::core::ptr::null::<D2D1_POINT_2F>(),
            perspective_transform,
        );
    };
}
unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_PushLayer(
    mut iface: *mut ID2D1DeviceContext6,
    mut layer_parameters: *const D2D1_LAYER_PARAMETERS1,
    mut layer: *mut ID2D1Layer,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_FIXME!("iface %p, layer_parameters %p, layer %p stub!\n", iface, layer_parameters, layer);
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_push_layer(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            layer_parameters,
            layer,
        );
    }
}
unsafe extern "system" fn d2d_device_context_InvalidateEffectInputRectangle(
    mut iface: *mut ID2D1DeviceContext6,
    mut effect: *mut ID2D1Effect,
    mut input: UINT32,
    mut input_rect: *const D2D1_RECT_F,
) -> HRESULT {
    WINE_FIXME!("iface %p, effect %p, input %u, input_rect %s stub!\n", iface, effect, input, debug_d2d_rect_f(input_rect));
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_device_context_GetEffectInvalidRectangleCount(
    iface: *mut ID2D1DeviceContext6,
    effect: *mut ID2D1Effect,
    rect_count: *mut UINT32,
) -> HRESULT {
    // FIXME("iface %p, effect %p, rect_count %p stub!\n", iface, effect, rect_count);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_GetEffectInvalidRectangles(
    iface: *mut ID2D1DeviceContext6,
    effect: *mut ID2D1Effect,
    rectangles: *mut D2D1_RECT_F,
    rect_count: UINT32,
) -> HRESULT {
    // FIXME("iface %p, effect %p, rectangles %p, rect_count %u stub!\n", iface, effect, rectangles, rect_count);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_GetEffectRequiredInputRectangles(
    mut iface: *mut ID2D1DeviceContext6,
    mut effect: *mut ID2D1Effect,
    mut image_rect: *const D2D1_RECT_F,
    mut desc: *const D2D1_EFFECT_INPUT_DESCRIPTION,
    mut input_rect: *mut D2D1_RECT_F,
    mut input_count: UINT32,
) -> HRESULT {
    WINE_FIXME!("iface %p, effect %p, image_rect %s, desc %p, input_rect %p, input_count %u stub!\n", iface, effect, debug_d2d_rect_f(image_rect), desc, input_rect, input_count);
    return E_NOTIMPL;
}

unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext_FillOpacityMask(
    mut iface: *mut ID2D1DeviceContext6,
    mut mask: *mut ID2D1Bitmap,
    mut brush: *mut ID2D1Brush,
    mut dst_rect: *const D2D1_RECT_F,
    mut src_rect: *const D2D1_RECT_F,
) {
    let mut context: *mut d2d_device_context = impl_from_ID2D1DeviceContext(iface);
    WINE_FIXME!("iface %p, mask %p, brush %p, dst_rect %s, src_rect %s stub!\n", iface, mask, brush, debug_d2d_rect_f(dst_rect), debug_d2d_rect_f(src_rect));
    if (*context).error.code < 0 {
        return;
    }
    if (*context).drawing_state.antialiasMode as ::core::ffi::c_uint
        != D2D1_ANTIALIAS_MODE_ALIASED as ::core::ffi::c_uint
    {
        d2d_device_context_set_error(context, D2DERR_WRONG_STATE);
        return;
    }
    if (*context).target.type_ as ::core::ffi::c_uint
        == D2D_TARGET_COMMAND_LIST as ::core::ffi::c_uint
    {
        d2d_command_list_fill_opacity_mask(
            (*context).target.__bindgen_anon_1.command_list as *mut d2d_command_list,
            context,
            mask,
            brush,
            dst_rect,
            src_rect,
        );
    }
}
unsafe extern "system" fn d2d_device_context_CreateFilledGeometryRealization(
    iface: *mut ID2D1DeviceContext6,
    geometry: *mut ID2D1Geometry,
    tolerance: f32,
    realization: *mut *mut ID2D1GeometryRealization,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, tolerance %.8e, realization %p stub!\n", iface, geometry, tolerance, realization);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateStrokedGeometryRealization(
    iface: *mut ID2D1DeviceContext6,
    geometry: *mut ID2D1Geometry,
    tolerance: f32,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    realization: *mut *mut ID2D1GeometryRealization,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, tolerance %.8e, stroke_width %.8e, stroke_style %p, realization %p stub!\n", iface, geometry, tolerance, stroke_width, stroke_style, realization);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_DrawGeometryRealization(
    iface: *mut ID2D1DeviceContext6,
    realization: *mut ID2D1GeometryRealization,
    brush: *mut ID2D1Brush,
) {
    // FIXME("iface %p, realization %p, brush %p stub!\n", iface, realization, brush);
}
unsafe extern "system" fn d2d_device_context_CreateInk(
    iface: *mut ID2D1DeviceContext6,
    start_point: *const D2D1_INK_POINT,
    ink: *mut *mut ID2D1Ink,
) -> HRESULT {
    // FIXME("iface %p, start_point %p, ink %p stub!\n", iface, start_point, ink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateInkStyle(
    iface: *mut ID2D1DeviceContext6,
    ink_style_properties: *const D2D1_INK_STYLE_PROPERTIES,
    ink_style: *mut *mut ID2D1InkStyle,
) -> HRESULT {
    // FIXME("iface %p, ink_style_properties %p, ink_style %p stub!\n", iface, ink_style_properties, ink_style);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateGradientMesh(
    iface: *mut ID2D1DeviceContext6,
    patches: *const D2D1_GRADIENT_MESH_PATCH,
    patches_count: UINT32,
    gradient_mesh: *mut *mut ID2D1GradientMesh,
) -> HRESULT {
    // FIXME("iface %p, patches %p, patches_count %u, gradient_mesh %p stub!\n", iface, patches, patches_count, gradient_mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateImageSourceFromWic(
    iface: *mut ID2D1DeviceContext6,
    wic_bitmap_source: *mut IWICBitmapSource,
    loading_options: D2D1_IMAGE_SOURCE_LOADING_OPTIONS,
    alpha_mode: D2D1_ALPHA_MODE,
    image_source: *mut *mut ID2D1ImageSourceFromWic,
) -> HRESULT {
    // FIXME("iface %p, wic_bitmap_source %p, loading_options %#x, alpha_mode %u, image_source %p stub!\n", iface, wic_bitmap_source, loading_options, alpha_mode, image_source);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateLookupTable3D(
    iface: *mut ID2D1DeviceContext6,
    precision: D2D1_BUFFER_PRECISION,
    extents: *const UINT32,
    data: *const BYTE,
    data_count: UINT32,
    strides: *const UINT32,
    lookup_table: *mut *mut ID2D1LookupTable3D,
) -> HRESULT {
    // FIXME("iface %p, precision %u, extents %p, data %p, data_count %u, strides %p, lookup_table %p stub!\n", iface, precision, extents, data, data_count, strides, lookup_table);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateImageSourceFromDxgi(
    iface: *mut ID2D1DeviceContext6,
    surfaces: *mut *mut IDXGISurface,
    surface_count: UINT32,
    color_space: DXGI_COLOR_SPACE_TYPE,
    options: D2D1_IMAGE_SOURCE_FROM_DXGI_OPTIONS,
    image_source: *mut *mut ID2D1ImageSource,
) -> HRESULT {
    // FIXME("iface %p, surfaces %p, surface_count %u, color_space %u, options %#x, image_source %p stub!\n", iface, surfaces, surface_count, color_space, options, image_source);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_GetGradientMeshWorldBounds(
    iface: *mut ID2D1DeviceContext6,
    gradient_mesh: *mut ID2D1GradientMesh,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, gradient_mesh %p, bounds %p stub!\n", iface, gradient_mesh, bounds);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_DrawInk(
    iface: *mut ID2D1DeviceContext6,
    ink: *mut ID2D1Ink,
    brush: *mut ID2D1Brush,
    ink_style: *mut ID2D1InkStyle,
) {
    // FIXME("iface %p, ink %p, brush %p, ink_style %p stub!\n", iface, ink, brush, ink_style);
}
unsafe extern "system" fn d2d_device_context_DrawGradientMesh(
    iface: *mut ID2D1DeviceContext6,
    gradient_mesh: *mut ID2D1GradientMesh,
) {
    // FIXME("iface %p, gradient_mesh %p stub!\n", iface, gradient_mesh);
}

unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext2_DrawGdiMetafile(
    mut iface: *mut ID2D1DeviceContext6,
    mut gdi_metafile: *mut ID2D1GdiMetafile,
    mut dst_rect: *const D2D1_RECT_F,
    mut src_rect: *const D2D1_RECT_F,
) {
    WINE_FIXME!("iface %p, gdi_metafile %p, dst_rect %s, src_rect %s stub!\n", iface, gdi_metafile, debug_d2d_rect_f(dst_rect), debug_d2d_rect_f(src_rect));
}
unsafe extern "system" fn d2d_device_context_CreateTransformedImageSource(
    iface: *mut ID2D1DeviceContext6,
    source: *mut ID2D1ImageSource,
    props: *const D2D1_TRANSFORMED_IMAGE_SOURCE_PROPERTIES,
    transformed: *mut *mut ID2D1TransformedImageSource,
) -> HRESULT {
    // FIXME("iface %p, source %p, props %p, transformed %p stub!\n", iface, source, props, transformed);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateSpriteBatch(
    iface: *mut ID2D1DeviceContext6,
    sprite_batch: *mut *mut ID2D1SpriteBatch,
) -> HRESULT {
    // FIXME("iface %p, sprite_batch %p stub!\n", iface, sprite_batch);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_DrawSpriteBatch(
    iface: *mut ID2D1DeviceContext6,
    sprite_batch: *mut ID2D1SpriteBatch,
    start_index: UINT32,
    sprite_count: UINT32,
    bitmap: *mut ID2D1Bitmap,
    interpolation_mode: D2D1_BITMAP_INTERPOLATION_MODE,
    sprite_options: D2D1_SPRITE_OPTIONS,
) {
    // FIXME("iface %p, sprite_batch %p, start_index %u, sprite_count %u, bitmap %p, interpolation_mode %u,sprite_options %u stub!\n", iface, sprite_batch, start_index, sprite_count, bitmap, interpolation_mode, sprite_options);
}
unsafe extern "system" fn d2d_device_context_CreateSvgGlyphStyle(
    iface: *mut ID2D1DeviceContext6,
    svg_glyph_style: *mut *mut ID2D1SvgGlyphStyle,
) -> HRESULT {
    // FIXME("iface %p, svg_glyph_style %p stub!\n", iface, svg_glyph_style);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext4_DrawText(
    iface: *mut ID2D1DeviceContext6,
    string: *const WCHAR,
    string_length: UINT32,
    text_format: *mut IDWriteTextFormat,
    layout_rect: *const D2D1_RECT_F,
    default_fill_brush: *mut ID2D1Brush,
    svg_glyph_style: *mut ID2D1SvgGlyphStyle,
    color_palette_index: UINT32,
    options: D2D1_DRAW_TEXT_OPTIONS,
    measuring_mode: DWRITE_MEASURING_MODE,
) {
    WINE_FIXME!("iface %p, string %s, string_length %u, text_format %p, layout_rect %s, default_fill_brush %p,svg_glyph_style %p, color_palette_index %u, options %#x, measuring_mode %u stub!\n", iface, debugstr_wn(string, string_length as ::core::ffi::c_int), string_length, text_format, debug_d2d_rect_f(layout_rect), default_fill_brush, svg_glyph_style, color_palette_index, options as ::core::ffi::c_uint, measuring_mode as ::core::ffi::c_uint);
}
unsafe extern "system" fn d2d_device_context_ID2D1DeviceContext4_DrawTextLayout(
    mut iface: *mut ID2D1DeviceContext6,
    mut origin: D2D1_POINT_2F,
    mut text_layout: *mut IDWriteTextLayout,
    mut default_fill_brush: *mut ID2D1Brush,
    mut svg_glyph_style: *mut ID2D1SvgGlyphStyle,
    mut color_palette_index: UINT32,
    mut options: D2D1_DRAW_TEXT_OPTIONS,
) {
    WINE_FIXME!("iface %p, origin %s, text_layout %p, default_fill_brush %p, svg_glyph_style %p, color_palette_index %u,options %#x stub!\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(origin)), text_layout, default_fill_brush, svg_glyph_style, color_palette_index, options as u32);
}

unsafe extern "system" fn d2d_device_context_DrawColorBitmapGlyphRun(
    iface: *mut ID2D1DeviceContext6,
    glyph_image_format: DWRITE_GLYPH_IMAGE_FORMATS,
    baseline_origin: D2D1_POINT_2F,
    glyph_run: *const DWRITE_GLYPH_RUN,
    measuring_mode: DWRITE_MEASURING_MODE,
    bitmap_snap_option: D2D1_COLOR_BITMAP_GLYPH_SNAP_OPTION,
) {
    let mut baseline_origin = baseline_origin;
    WINE_FIXME!("iface %p, glyph_image_format %#x, baseline_origin %s, glyph_run %p, measuring_mode %u, bitmap_snap_option %#x stub!\n", iface, glyph_image_format as u32, debug_d2d_point_2f(core::ptr::addr_of_mut!(baseline_origin)), glyph_run, measuring_mode as u32, bitmap_snap_option as u32);
}
unsafe extern "system" fn d2d_device_context_DrawSvgGlyphRun(
    mut iface: *mut ID2D1DeviceContext6,
    mut baseline_origin: D2D1_POINT_2F,
    mut glyph_run: *const DWRITE_GLYPH_RUN,
    mut default_fill_brush: *mut ID2D1Brush,
    mut svg_glyph_style: *mut ID2D1SvgGlyphStyle,
    mut color_palette_index: UINT32,
    mut measuring_mode: DWRITE_MEASURING_MODE,
) {
    WINE_FIXME!("iface %p, baseline_origin %s, glyph_run %p, default_fill_brush %p, svg_glyph_style %p,color_palette_index %u, measuring_mode %u stub!\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(baseline_origin)), glyph_run, default_fill_brush, svg_glyph_style, color_palette_index, measuring_mode as core::ffi::c_uint);
}
unsafe extern "system" fn d2d_device_context_GetColorBitmapGlyphImage(
    mut iface: *mut ID2D1DeviceContext6,
    mut glyph_image_format: DWRITE_GLYPH_IMAGE_FORMATS,
    mut glyph_origin: D2D1_POINT_2F,
    mut font_face: *mut IDWriteFontFace,
    mut font_em_size: FLOAT,
    mut glyph_index: UINT16,
    mut is_sideways: BOOL,
    mut world_transform: *const D2D1_MATRIX_3X2_F,
    mut dpi_x: FLOAT,
    mut dpi_y: FLOAT,
    mut glyph_transform: *mut D2D1_MATRIX_3X2_F,
    mut glyph_image: *mut *mut ID2D1Image,
) -> HRESULT {
    WINE_FIXME!("iface %p, glyph_image_format %u, glyph_origin %s, font_face %p, font_em_size %f, glyph_index %u,is_sideways %d, world_transform %p, dpi_x %f, dpi_y %f, glyph_transform %p, glyph_image %p stub!\n", iface, glyph_image_format as ::core::ffi::c_uint, debug_d2d_point_2f(core::ptr::addr_of_mut!(glyph_origin)), font_face, font_em_size as ::core::ffi::c_double, glyph_index as ::core::ffi::c_int, is_sideways, world_transform, dpi_x as ::core::ffi::c_double, dpi_y as ::core::ffi::c_double, glyph_transform, glyph_image);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_device_context_GetSvgGlyphImage(
    mut iface: *mut ID2D1DeviceContext6,
    mut glyph_origin: D2D1_POINT_2F,
    mut font_face: *mut IDWriteFontFace,
    mut font_em_size: FLOAT,
    mut glyph_index: UINT16,
    mut is_sideways: BOOL,
    mut world_transform: *const D2D1_MATRIX_3X2_F,
    mut default_fill_brush: *mut ID2D1Brush,
    mut svg_glyph_style: *mut ID2D1SvgGlyphStyle,
    mut color_palette_index: UINT32,
    mut glyph_transform: *mut D2D1_MATRIX_3X2_F,
    mut glyph_image: *mut *mut ID2D1CommandList,
) -> HRESULT {
    WINE_FIXME!("iface %p, glyph_origin %s, font_face %p, font_em_size %f, glyph_index %u, is_sideways %d,world_transform %p, default_fill_brush %p, svg_glyph_style %p, color_palette_index %u,glyph_transform %p, glyph_image %p stub!\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(glyph_origin)), font_face, font_em_size as f64, glyph_index as i32, is_sideways, world_transform, default_fill_brush, svg_glyph_style, color_palette_index, glyph_transform, glyph_image);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_device_context_CreateSvgDocument(
    iface: *mut ID2D1DeviceContext6,
    input_xml_stream: *mut IStream,
    viewport_size: D2D1_SIZE_F,
    svg_document: *mut *mut ID2D1SvgDocument,
) -> HRESULT {
    // FIXME("iface %p, input_xml_stream %p, svg_document %p stub!\n", iface, input_xml_stream, svg_document);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_DrawSvgDocument(
    iface: *mut ID2D1DeviceContext6,
    svg_document: *mut ID2D1SvgDocument,
) {
    // FIXME("iface %p, svg_document %p stub!\n", iface, svg_document);
}
unsafe extern "system" fn d2d_device_context_CreateColorContextFromDxgiColorSpace(
    iface: *mut ID2D1DeviceContext6,
    color_space: DXGI_COLOR_SPACE_TYPE,
    color_context: *mut *mut ID2D1ColorContext1,
) -> HRESULT {
    // FIXME("iface %p, color_space %u, color_context %p stub!\n", iface, color_space, color_context);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_CreateColorContextFromSimpleColorProfile(
    iface: *mut ID2D1DeviceContext6,
    simple_profile: *const D2D1_SIMPLE_COLOR_PROFILE,
    color_context: *mut *mut ID2D1ColorContext1,
) -> HRESULT {
    // FIXME("iface %p, simple_profile %p, color_context %p stub!\n", iface, simple_profile, color_context);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_context_BlendImage(
    mut iface: *mut ID2D1DeviceContext6,
    mut image: *mut ID2D1Image,
    mut blend_mode: D2D1_BLEND_MODE,
    mut target_offset: *const D2D1_POINT_2F,
    mut image_rect: *const D2D1_RECT_F,
    mut interpolation_mode: D2D1_INTERPOLATION_MODE,
) {
    WINE_FIXME!("iface %p, image %p, blend_mode %u, target_offset %s, image_rect %s, interpolation_mode %u stub!\n", iface, image, blend_mode as ::core::ffi::c_uint, debug_d2d_point_2f(target_offset), debug_d2d_rect_f(image_rect), interpolation_mode as ::core::ffi::c_uint);
}

unsafe extern "C" fn impl_from_IDWriteTextRenderer(iface: *mut IDWriteTextRenderer) -> *mut d2d_device_context {
    return CONTAINING_RECORD!(iface, d2d_device_context, IDWriteTextRenderer_iface);
}

unsafe extern "system" fn d2d_text_renderer_QueryInterface(iface: *mut IDWriteTextRenderer, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDWriteTextRenderer))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDWritePixelSnapping))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        IDWriteTextRenderer_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_text_renderer_AddRef(iface: *mut IDWriteTextRenderer) -> ULONG {
    let mut context: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);
    TRACE!("iface %p.\n", iface);
    return d2d_device_context_AddRef(core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface));
}
unsafe extern "system" fn d2d_text_renderer_Release(iface: *mut IDWriteTextRenderer) -> ULONG {
    let mut context: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d2d_device_context_Release(core::ptr::addr_of_mut!((*context).ID2D1DeviceContext6_iface));
}
unsafe extern "system" fn d2d_text_renderer_IsPixelSnappingDisabled(
    iface: *mut IDWriteTextRenderer,
    ctx: *mut core::ffi::c_void,
    disabled: *mut BOOL,
) -> HRESULT {
    let context: *mut d2d_draw_text_layout_ctx = ctx as *mut d2d_draw_text_layout_ctx;

    *disabled = (((*context).options as u32) & (D2D1_DRAW_TEXT_OPTIONS_NO_SNAP as u32)) as BOOL;

    return S_OK;
}
unsafe extern "system" fn d2d_text_renderer_GetCurrentTransform(
    mut iface: *mut IDWriteTextRenderer,
    mut ctx: *mut ::core::ffi::c_void,
    mut transform: *mut DWRITE_MATRIX,
) -> HRESULT {
    let mut context: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);
    d2d_device_context_GetTransform(
        &raw mut (*context).ID2D1DeviceContext6_iface,
        transform as *mut D2D1_MATRIX_3X2_F,
    );
    return S_OK;
}

unsafe extern "system" fn d2d_text_renderer_GetPixelsPerDip(iface: *mut IDWriteTextRenderer, ctx: *mut core::ffi::c_void, ppd: *mut f32) -> HRESULT {
    let render_target: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);

    *ppd = (*render_target).desc.dpiY / 96.0f32;

    return S_OK;
}

unsafe extern "system" fn d2d_text_renderer_DrawGlyphRun(
    iface: *mut IDWriteTextRenderer,
    ctx: *mut ::core::ffi::c_void,
    baseline_origin_x: FLOAT,
    baseline_origin_y: FLOAT,
    measuring_mode: DWRITE_MEASURING_MODE,
    glyph_run: *const DWRITE_GLYPH_RUN,
    glyph_run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION,
    effect: *mut IUnknown,
) -> HRESULT {
    let render_target: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);
    let baseline_origin: D2D1_POINT_2F = D2D_POINT_2F {
        x: baseline_origin_x,
        y: baseline_origin_y,
    };
    let context: *mut d2d_draw_text_layout_ctx = ctx as *mut d2d_draw_text_layout_ctx;
    let mut color_font: BOOL = (FALSE) as BOOL;
    let mut brush: *mut ID2D1Brush = ::core::ptr::null_mut::<ID2D1Brush>();

    TRACE!(
        "iface %p, ctx %p, baseline_origin_x %.8e, baseline_origin_y %.8e, measuring_mode %#x, glyph_run %p, glyph_run_desc %p, effect %p.\n",
        iface,
        ctx,
        baseline_origin_x as f64,
        baseline_origin_y as f64,
        measuring_mode as ::core::ffi::c_uint,
        glyph_run,
        glyph_run_desc,
        effect
    );

    if (*context).options as ::core::ffi::c_uint
        & !(D2D1_DRAW_TEXT_OPTIONS_NO_SNAP as ::core::ffi::c_uint
            | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT as ::core::ffi::c_uint)
        != 0
    {
        FIXME!("Ignoring options %#x.\n", (*context).options as ::core::ffi::c_uint);
    }

    brush = d2d_draw_get_text_brush(context, effect);

    TRACE!("%s\n", debugstr_wn((*glyph_run_desc).string, (*glyph_run_desc).stringLength as ::core::ffi::c_int));

    if (*context).options as ::core::ffi::c_uint
        & D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT as ::core::ffi::c_uint
        != 0
    {
        let mut fontface: *mut IDWriteFontFace2 = ::core::ptr::null_mut::<IDWriteFontFace2>();

        if IDWriteFontFace_QueryInterface(
            (*glyph_run).fontFace,
            core::ptr::addr_of!(IID_IDWriteFontFace2),
            core::ptr::addr_of_mut!(fontface) as *mut *mut ::core::ffi::c_void,
        ) >= 0
        {
            color_font = IDWriteFontFace2_IsColorFont(fontface);
            IDWriteFontFace2_Release(fontface);
        }
    }

    if color_font != 0 {
        let mut layers: *mut IDWriteColorGlyphRunEnumerator =
            ::core::ptr::null_mut::<IDWriteColorGlyphRunEnumerator>();
        let mut dwrite_factory: *mut IDWriteFactory2 = ::core::ptr::null_mut::<IDWriteFactory2>();
        let mut hr: HRESULT = 0;

        hr = DWriteCreateFactory(
            DWRITE_FACTORY_TYPE_SHARED,
            core::ptr::addr_of!(IID_IDWriteFactory2),
            core::ptr::addr_of_mut!(dwrite_factory) as *mut *mut IUnknown,
        );
        if hr < 0 {
            ERR!("Failed to create dwrite factory, hr %#lx.\n", hr);
            ID2D1Brush_Release(brush);
            return hr;
        }

        hr = IDWriteFactory2_TranslateColorGlyphRun(
            dwrite_factory,
            baseline_origin_x,
            baseline_origin_y,
            glyph_run,
            glyph_run_desc,
            measuring_mode,
            core::ptr::addr_of_mut!((*render_target).drawing_state.transform) as *mut DWRITE_MATRIX,
            0,
            core::ptr::addr_of_mut!(layers),
        );
        IDWriteFactory2_Release(dwrite_factory);
        if hr < 0 {
            ERR!("Failed to create colour glyph run enumerator, hr %#lx.\n", hr);
            ID2D1Brush_Release(brush);
            return hr;
        }

        loop {
            let mut color_run: *const DWRITE_COLOR_GLYPH_RUN =
                ::core::ptr::null::<DWRITE_COLOR_GLYPH_RUN>();
            let mut color_brush: *mut ID2D1Brush = ::core::ptr::null_mut::<ID2D1Brush>();
            let mut origin: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
            let mut has_run: BOOL = (FALSE) as BOOL;

            hr = IDWriteColorGlyphRunEnumerator_MoveNext(layers, core::ptr::addr_of_mut!(has_run));
            if hr < 0 {
                ERR!("Failed to switch colour glyph layer, hr %#lx.\n", hr);
                break;
            }

            if has_run == 0 {
                break;
            }

            hr = IDWriteColorGlyphRunEnumerator_GetCurrentRun(layers, core::ptr::addr_of_mut!(color_run));
            if hr < 0 {
                ERR!("Failed to get current colour run, hr %#lx.\n", hr);
                break;
            }

            if (*color_run).paletteIndex as ::core::ffi::c_int == 0xffff {
                color_brush = brush;
            } else {
                hr = d2d_device_context_CreateSolidColorBrush(
                    core::ptr::addr_of_mut!((*render_target).ID2D1DeviceContext6_iface),
                    core::ptr::addr_of!((*color_run).runColor),
                    ::core::ptr::null::<D2D1_BRUSH_PROPERTIES>(),
                    core::ptr::addr_of_mut!(color_brush) as *mut *mut ID2D1SolidColorBrush,
                );
                if hr < 0 {
                    ERR!("Failed to create solid colour brush, hr %#lx.\n", hr);
                    break;
                }
            }

            origin.x = (*color_run).baselineOriginX as FLOAT;
            origin.y = (*color_run).baselineOriginY as FLOAT;
            d2d_device_context_draw_glyph_run(
                render_target,
                origin,
                core::ptr::addr_of!((*color_run).glyphRun),
                (*color_run).glyphRunDescription,
                color_brush,
                measuring_mode,
            );

            if color_brush != brush {
                ID2D1Brush_Release(color_brush);
            }
        }

        IDWriteColorGlyphRunEnumerator_Release(layers);
    } else {
        d2d_device_context_draw_glyph_run(
            render_target,
            baseline_origin,
            glyph_run,
            glyph_run_desc,
            brush,
            measuring_mode,
        );
    }

    ID2D1Brush_Release(brush);

    return S_OK;
}
unsafe extern "system" fn d2d_text_renderer_DrawUnderline(
    mut iface: *mut IDWriteTextRenderer,
    mut ctx: *mut ::core::ffi::c_void,
    mut baseline_origin_x: ::core::ffi::c_float,
    mut baseline_origin_y: ::core::ffi::c_float,
    mut underline: *const DWRITE_UNDERLINE,
    mut effect: *mut IUnknown,
) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);
    let mut m: *const D2D1_MATRIX_3X2_F = &raw mut (*render_target).drawing_state.transform;
    let mut context: *mut d2d_draw_text_layout_ctx = ctx as *mut d2d_draw_text_layout_ctx;
    let mut prev_antialias_mode: D2D1_ANTIALIAS_MODE = D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
    let mut start: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut end: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut brush: *mut ID2D1Brush = ::core::ptr::null_mut::<ID2D1Brush>();
    let mut thickness: ::core::ffi::c_float = 0.;
    WINE_TRACE!("iface %p, ctx %p, baseline_origin_x %.8e, baseline_origin_y %.8e, underline %p, effect %p\n", iface, ctx, baseline_origin_x as ::core::ffi::c_double, baseline_origin_y as ::core::ffi::c_double, underline, effect);
    thickness = max!(
        96.0f32
            / ((*render_target).desc.dpiY
                * sqrtf(
                    (*m).__bindgen_anon_1.__bindgen_anon_2._21 * (*m).__bindgen_anon_1.__bindgen_anon_2._21
                        + (*m).__bindgen_anon_1.__bindgen_anon_2._22
                            * (*m).__bindgen_anon_1.__bindgen_anon_2._22,
                )),
        (*underline).thickness,
    );
    brush = d2d_draw_get_text_brush(context, effect);
    start.x = baseline_origin_x;
    start.y = baseline_origin_y + (*underline).offset as ::core::ffi::c_float + thickness / 2.0f32;
    end.x = (start.x as FLOAT + (*underline).width) as ::core::ffi::c_float;
    end.y = start.y;
    prev_antialias_mode = d2d_device_context_set_aa_mode_from_text_aa_mode(render_target);
    d2d_device_context_DrawLine(
        &raw mut (*render_target).ID2D1DeviceContext6_iface,
        start,
        end,
        brush,
        thickness,
        ::core::ptr::null_mut::<ID2D1StrokeStyle>(),
    );
    (*render_target).drawing_state.antialiasMode = prev_antialias_mode;
    ID2D1Brush_Release(brush);
    return S_OK;
}
unsafe extern "system" fn d2d_text_renderer_DrawStrikethrough(
    mut iface: *mut IDWriteTextRenderer,
    mut ctx: *mut ::core::ffi::c_void,
    mut baseline_origin_x: ::core::ffi::c_float,
    mut baseline_origin_y: ::core::ffi::c_float,
    mut strikethrough: *const DWRITE_STRIKETHROUGH,
    mut effect: *mut IUnknown,
) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_IDWriteTextRenderer(iface);
    let m: *const D2D1_MATRIX_3X2_F = core::ptr::addr_of!((*render_target).drawing_state.transform);
    let context: *mut d2d_draw_text_layout_ctx = ctx as *mut d2d_draw_text_layout_ctx;
    let mut prev_antialias_mode: D2D1_ANTIALIAS_MODE = D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
    let mut start: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut end: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut::<ID2D1Brush>();
    let mut thickness: ::core::ffi::c_float = 0.;
    WINE_TRACE!("iface %p, ctx %p, baseline_origin_x %.8e, baseline_origin_y %.8e, strikethrough %p, effect %p.\n", iface, ctx, baseline_origin_x as ::core::ffi::c_double, baseline_origin_y as ::core::ffi::c_double, strikethrough, effect);

    /* minimal thickness in DIPs that will result in at least 1 pixel thick line */
    thickness = max!(
        96.0f32
            / ((*render_target).desc.dpiY
                * sqrtf(
                    (*m).__bindgen_anon_1.__bindgen_anon_2._21
                        * (*m).__bindgen_anon_1.__bindgen_anon_2._21
                        + (*m).__bindgen_anon_1.__bindgen_anon_2._22
                            * (*m).__bindgen_anon_1.__bindgen_anon_2._22,
                )),
        (*strikethrough).thickness,
    );

    brush = d2d_draw_get_text_brush(context, effect);

    start.x = baseline_origin_x;
    start.y = baseline_origin_y + (*strikethrough).offset as ::core::ffi::c_float + thickness / 2.0f32;
    end.x = start.x + (*strikethrough).width;
    end.y = start.y;
    prev_antialias_mode = d2d_device_context_set_aa_mode_from_text_aa_mode(render_target);
    d2d_device_context_DrawLine(
        core::ptr::addr_of_mut!((*render_target).ID2D1DeviceContext6_iface),
        start,
        end,
        brush,
        thickness,
        core::ptr::null_mut::<ID2D1StrokeStyle>(),
    );
    (*render_target).drawing_state.antialiasMode = prev_antialias_mode;

    ID2D1Brush_Release(brush);

    return S_OK;
}

unsafe extern "system" fn d2d_text_renderer_DrawInlineObject(
    iface: *mut IDWriteTextRenderer,
    ctx: *mut core::ffi::c_void,
    origin_x: core::ffi::c_float,
    origin_y: core::ffi::c_float,
    object: *mut IDWriteInlineObject,
    is_sideways: BOOL,
    is_rtl: BOOL,
    effect: *mut IUnknown,
) -> HRESULT {
    let context: *mut d2d_draw_text_layout_ctx = ctx as *mut d2d_draw_text_layout_ctx;
    let mut brush: *mut ID2D1Brush = core::ptr::null_mut::<ID2D1Brush>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, ctx %p, origin_x %.8e, origin_y %.8e, object %p, is_sideways %#x, is_rtl %#x, effect %p.\n", iface, ctx, origin_x as core::ffi::c_double, origin_y as core::ffi::c_double, object, is_sideways, is_rtl, effect);

    /* Inline objects may not pass effects all the way down, when using layout object internally for example.
       This is how default trimming sign object in DirectWrite works - it does not use effect passed to Draw(),
       and resulting DrawGlyphRun() is always called with NULL effect, however original effect is used and correct
       brush is selected at Direct2D level. */
    brush = (*context).brush;
    (*context).brush = d2d_draw_get_text_brush(context, effect);

    hr = IDWriteInlineObject_Draw(
        object,
        ctx,
        iface,
        origin_x as FLOAT,
        origin_y as FLOAT,
        is_sideways,
        is_rtl,
        effect,
    );

    ID2D1Brush_Release((*context).brush);
    (*context).brush = brush;

    return hr;
}

unsafe extern "C" fn impl_from_ID2D1GdiInteropRenderTarget(
    iface: *mut ID2D1GdiInteropRenderTarget,
) -> *mut d2d_device_context {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d2d_device_context, ID2D1GdiInteropRenderTarget_iface),
    ) as *mut d2d_device_context;
}

unsafe extern "system" fn d2d_gdi_interop_render_target_QueryInterface(iface: *mut ID2D1GdiInteropRenderTarget, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1GdiInteropRenderTarget(iface);

    return IUnknown_QueryInterface((*render_target).outer_unknown, iid, out);
}

unsafe extern "system" fn d2d_gdi_interop_render_target_AddRef(iface: *mut ID2D1GdiInteropRenderTarget) -> ULONG {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1GdiInteropRenderTarget(iface);

    return IUnknown_AddRef((*render_target).outer_unknown);
}

unsafe extern "system" fn d2d_gdi_interop_render_target_Release(iface: *mut ID2D1GdiInteropRenderTarget) -> ULONG {
    let render_target: *mut d2d_device_context = impl_from_ID2D1GdiInteropRenderTarget(iface);

    TRACE!("iface %p.\n", iface);

    return IUnknown_Release((*render_target).outer_unknown);
}

unsafe extern "C" fn d2d_gdi_interop_get_surface(
    context: *mut d2d_device_context,
    surface: *mut *mut IDXGISurface1,
) -> HRESULT {
    let mut resource: *mut ID3D11Resource = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*context).target.type_ as u32 != D2D_TARGET_BITMAP as u32 {
        return E_NOTIMPL;
    }

    if ((*(*context).target.__bindgen_anon_1.bitmap).options as u32 & D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE as u32) == 0 {
        return D2DERR_TARGET_NOT_GDI_COMPATIBLE;
    }

    ID3D11RenderTargetView_GetResource(
        (*(*context).target.__bindgen_anon_1.bitmap).rtv,
        core::ptr::addr_of_mut!(resource),
    );
    hr = ID3D11Resource_QueryInterface(
        resource,
        core::ptr::addr_of!(IID_IDXGISurface1),
        surface as *mut *mut core::ffi::c_void,
    );
    ID3D11Resource_Release(resource);
    if hr < 0 {
        *surface = core::ptr::null_mut();
        WARN!("Failed to get DXGI surface, %#lx.\n", hr);
        return hr;
    }

    return hr;
}
unsafe extern "system" fn d2d_gdi_interop_render_target_GetDC(iface: *mut ID2D1GdiInteropRenderTarget, mode: D2D1_DC_INITIALIZE_MODE, dc: *mut HDC) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1GdiInteropRenderTarget(iface);
    let mut surface: *mut IDXGISurface1 = core::ptr::null_mut();
    let mut hr: HRESULT;

    *dc = core::ptr::null_mut();

    if !(*render_target).target.hdc.is_null() {
        return D2DERR_WRONG_STATE;
    }

    hr = d2d_gdi_interop_get_surface(render_target, core::ptr::addr_of_mut!(surface));
    if hr < 0 {
        return hr;
    }

    hr = IDXGISurface1_GetDC(
        surface,
        (mode as u32 != D2D1_DC_INITIALIZE_MODE_COPY) as i32,
        core::ptr::addr_of_mut!((*render_target).target.hdc),
    );
    IDXGISurface1_Release(surface);

    if hr >= 0 {
        *dc = (*render_target).target.hdc;
    }

    return hr;
}
unsafe extern "system" fn d2d_gdi_interop_render_target_ReleaseDC(
    mut iface: *mut ID2D1GdiInteropRenderTarget,
    mut update: *const RECT,
) -> HRESULT {
    let mut render_target: *mut d2d_device_context = impl_from_ID2D1GdiInteropRenderTarget(iface);
    let mut surface: *mut IDXGISurface1 = core::ptr::null_mut::<IDXGISurface1>();
    let mut update_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, update rect %s.\n", iface, wine_dbgstr_rect(update));
    if (*render_target).target.hdc.is_null() {
        return D2DERR_WRONG_STATE;
    }
    if {
        hr = d2d_gdi_interop_get_surface(render_target, &raw mut surface);
        hr
    } < 0
    {
        return hr;
    }
    (*render_target).target.hdc = core::ptr::null_mut();
    if !update.is_null() {
        update_rect = *update;
    }
    hr = IDXGISurface1_ReleaseDC(
        surface,
        if !update.is_null() {
            &raw mut update_rect
        } else {
            core::ptr::null_mut::<RECT>()
        },
    );
    IDXGISurface1_Release(surface);

    return hr;
}

unsafe extern "C" fn d2d_device_context_init(
    render_target: *mut d2d_device_context,
    device: *mut d2d_device,
    outer_unknown: *mut IUnknown,
    ops: *const d2d_device_context_ops,
) -> HRESULT {
    let mut buffer_data: D3D11_SUBRESOURCE_DATA = ::core::mem::zeroed();
    let mut dwrite_factory: *mut IDWriteFactory = ::core::ptr::null_mut();
    let mut rs_desc: D3D11_RASTERIZER_DESC = ::core::mem::zeroed();
    let mut buffer_desc: D3D11_BUFFER_DESC = ::core::mem::zeroed();
    let mut factory: *mut d2d_factory = ::core::ptr::null_mut();
    let mut compiled: *mut ID3D10Blob = ::core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    let il_desc_outline: [D3D11_INPUT_ELEMENT_DESC; 3] = [
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"POSITION\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 0,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"PREV\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 8,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"NEXT\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 16,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
    ];
    let il_desc_curve_outline: [D3D11_INPUT_ELEMENT_DESC; 6] = [
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"POSITION\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 0,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"P\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 8,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"P\0".as_ptr() as LPCSTR,
            SemanticIndex: 1,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 16,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"P\0".as_ptr() as LPCSTR,
            SemanticIndex: 2,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 24,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"PREV\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 32,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"NEXT\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 40,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
    ];
    let il_desc_triangle: [D3D11_INPUT_ELEMENT_DESC; 1] = [D3D11_INPUT_ELEMENT_DESC {
        SemanticName: b"POSITION\0".as_ptr() as LPCSTR,
        SemanticIndex: 0,
        Format: DXGI_FORMAT_R32G32_FLOAT,
        InputSlot: 0,
        AlignedByteOffset: 0,
        InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
        InstanceDataStepRate: 0,
    }];
    let il_desc_curve: [D3D11_INPUT_ELEMENT_DESC; 2] = [
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"POSITION\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 0,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: b"TEXCOORD\0".as_ptr() as LPCSTR,
            SemanticIndex: 0,
            Format: DXGI_FORMAT_R32G32B32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: 8,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        },
    ];

    let vs_code_outline: &str = concat!(
        "float3x2 transform_geometry;\n",
        "float stroke_width;\n",
        "float4 transform_rtx;\n",
        "float4 transform_rty;\n",
        "\n",
        "struct output\n",
        "{\n",
        "    float2 p : WORLD_POSITION;\n",
        "    float4 b : BEZIER;\n",
        "    nointerpolation float2x2 stroke_transform : STROKE_TRANSFORM;\n",
        "    float4 position : SV_POSITION;\n",
        "};\n",
        "\n",
        "/* The lines PₚᵣₑᵥP₀ and P₀Pₙₑₓₜ, both offset by ±½w, intersect each other at:\n",
        " *\n",
        " *   Pᵢ = P₀ ± w · ½q⃑ᵢ.\n",
        " *\n",
        " * Where:\n",
        " *\n",
        " *   q⃑ᵢ = q̂ₚᵣₑᵥ⊥ + tan(½θ) · -q̂ₚᵣₑᵥ\n",
        " *   θ  = ∠PₚᵣₑᵥP₀Pₙₑₓₜ\n",
        " *   q⃑ₚᵣₑᵥ = P₀ - Pₚᵣₑᵥ */\n",
        "void main(float2 position : POSITION, float2 prev : PREV, float2 next : NEXT, out struct output o)\n",
        "{\n",
        "    float2 q_prev, q_next, v_p, q_i;\n",
        "    float2x2 geom;\n",
        "    float l;\n",
        "\n",
        "    o.stroke_transform = float2x2(transform_rtx.xy, transform_rty.xy) * stroke_width * 0.5f;\n",
        "\n",
        "    geom = float2x2(transform_geometry._11_21, transform_geometry._12_22);\n",
        "    q_prev = normalize(mul(geom, prev));\n",
        "    q_next = normalize(mul(geom, next));\n",
        "\n",
        "    /* tan(½θ) = sin(θ) / (1 + cos(θ))\n",
        "     *         = (q̂ₚᵣₑᵥ⊥ · q̂ₙₑₓₜ) / (1 + (q̂ₚᵣₑᵥ · q̂ₙₑₓₜ)) */\n",
        "    v_p = float2(-q_prev.y, q_prev.x);\n",
        "    l = -dot(v_p, q_next) / (1.0f + dot(q_prev, q_next));\n",
        "    q_i = l * q_prev + v_p;\n",
        "\n",
        "    o.b = float4(0.0, 0.0, 0.0, 0.0);\n",
        "\n",
        "    o.p = mul(float3(position, 1.0f), transform_geometry) + stroke_width * 0.5f * q_i;\n",
        "    position = mul(float2x3(transform_rtx.xyz, transform_rty.xyz), float3(o.p, 1.0f))\n",
        "            * float2(transform_rtx.w, transform_rty.w);\n",
        "    o.position = float4(position + float2(-1.0f, 1.0f), 0.0f, 1.0f);\n",
        "}\n",
        "\0",
    );
    let vs_code_bezier_outline: &str = concat!(
        "float3x2 transform_geometry;\n",
        "float stroke_width;\n",
        "float4 transform_rtx;\n",
        "float4 transform_rty;\n",
        "\n",
        "struct output\n",
        "{\n",
        "    float2 p : WORLD_POSITION;\n",
        "    float4 b : BEZIER;\n",
        "    nointerpolation float2x2 stroke_transform : STROKE_TRANSFORM;\n",
        "    float4 position : SV_POSITION;\n",
        "};\n",
        "\n",
        "void main(float2 position : POSITION, float2 p0 : P0, float2 p1 : P1, float2 p2 : P2,\n",
        "        float2 prev : PREV, float2 next : NEXT, out struct output o)\n",
        "{\n",
        "    float2 q_prev, q_next, v_p, q_i, p;\n",
        "    float2x2 geom, rt;\n",
        "    float l;\n",
        "\n",
        "    geom = float2x2(transform_geometry._11_21, transform_geometry._12_22);\n",
        "    rt = float2x2(transform_rtx.xy, transform_rty.xy);\n",
        "    o.stroke_transform = rt * stroke_width * 0.5f;\n",
        "\n",
        "    p = mul(geom, position);\n",
        "    p0 = mul(geom, p0);\n",
        "    p1 = mul(geom, p1);\n",
        "    p2 = mul(geom, p2);\n",
        "\n",
        "    p -= p0;\n",
        "    p1 -= p0;\n",
        "    p2 -= p0;\n",
        "\n",
        "    q_prev = normalize(mul(geom, prev));\n",
        "    q_next = normalize(mul(geom, next));\n",
        "\n",
        "    v_p = float2(-q_prev.y, q_prev.x);\n",
        "    l = -dot(v_p, q_next) / (1.0f + dot(q_prev, q_next));\n",
        "    q_i = l * q_prev + v_p;\n",
        "    p += 0.5f * stroke_width * q_i;\n",
        "\n",
        "    v_p = mul(rt, p2);\n",
        "    v_p = normalize(float2(-v_p.y, v_p.x));\n",
        "    if (abs(dot(mul(rt, p1), v_p)) < 1.0f)\n",
        "    {\n",
        "        o.b.xzw = float3(0.0f, 0.0f, 0.0f);\n",
        "        o.b.y = dot(mul(rt, p), v_p);\n",
        "    }\n",
        "    else\n",
        "    {\n",
        "        o.b.zw = sign(dot(mul(rt, p1), v_p)) * v_p;\n",
        "        v_p = -float2(-p.y, p.x) / dot(float2(-p1.y, p1.x), p2);\n",
        "        o.b.x = dot(v_p, p1 - 0.5f * p2);\n",
        "        o.b.y = dot(v_p, p1);\n",
        "    }\n",
        "\n",
        "    o.p = mul(float3(position, 1.0f), transform_geometry) + 0.5f * stroke_width * q_i;\n",
        "    position = mul(float2x3(transform_rtx.xyz, transform_rty.xyz), float3(o.p, 1.0f))\n",
        "            * float2(transform_rtx.w, transform_rty.w);\n",
        "    o.position = float4(position + float2(-1.0f, 1.0f), 0.0f, 1.0f);\n",
        "}\n",
        "\0",
    );
    let vs_code_arc_outline: &str = concat!(
        "float3x2 transform_geometry;\n",
        "float stroke_width;\n",
        "float4 transform_rtx;\n",
        "float4 transform_rty;\n",
        "\n",
        "struct output\n",
        "{\n",
        "    float2 p : WORLD_POSITION;\n",
        "    float4 b : BEZIER;\n",
        "    nointerpolation float2x2 stroke_transform : STROKE_TRANSFORM;\n",
        "    float4 position : SV_POSITION;\n",
        "};\n",
        "\n",
        "void main(float2 position : POSITION, float2 p0 : P0, float2 p1 : P1, float2 p2 : P2,\n",
        "        float2 prev : PREV, float2 next : NEXT, out struct output o)\n",
        "{\n",
        "    float2 q_prev, q_next, v_p, q_i, p;\n",
        "    float2x2 geom, rt, p_inv;\n",
        "    float l;\n",
        "    float a;\n",
        "    float2 bc;\n",
        "\n",
        "    geom = float2x2(transform_geometry._11_21, transform_geometry._12_22);\n",
        "    rt = float2x2(transform_rtx.xy, transform_rty.xy);\n",
        "    o.stroke_transform = rt * stroke_width * 0.5f;\n",
        "\n",
        "    p = mul(geom, position);\n",
        "    p0 = mul(geom, p0);\n",
        "    p1 = mul(geom, p1);\n",
        "    p2 = mul(geom, p2);\n",
        "\n",
        "    p -= p0;\n",
        "    p1 -= p0;\n",
        "    p2 -= p0;\n",
        "\n",
        "    q_prev = normalize(mul(geom, prev));\n",
        "    q_next = normalize(mul(geom, next));\n",
        "\n",
        "    v_p = float2(-q_prev.y, q_prev.x);\n",
        "    l = -dot(v_p, q_next) / (1.0f + dot(q_prev, q_next));\n",
        "    q_i = l * q_prev + v_p;\n",
        "    p += 0.5f * stroke_width * q_i;\n",
        "\n",
        "    p_inv = float2x2(p1.y, -p1.x, p2.y - p1.y, p1.x - p2.x) / (p1.x * p2.y - p2.x * p1.y);\n",
        "    o.b.xy = mul(p_inv, p) + float2(1.0f, 0.0f);\n",
        "    o.b.zw = 0.0f;\n",
        "\n",
        "    o.p = mul(float3(position, 1.0f), transform_geometry) + 0.5f * stroke_width * q_i;\n",
        "    position = mul(float2x3(transform_rtx.xyz, transform_rty.xyz), float3(o.p, 1.0f))\n",
        "            * float2(transform_rtx.w, transform_rty.w);\n",
        "    o.position = float4(position + float2(-1.0f, 1.0f), 0.0f, 1.0f);\n",
        "}\n",
        "\0",
    );
    let vs_code_triangle: &str = concat!(
        "float3x2 transform_geometry;\n",
        "float4 transform_rtx;\n",
        "float4 transform_rty;\n",
        "\n",
        "struct output\n",
        "{\n",
        "    float2 p : WORLD_POSITION;\n",
        "    float4 b : BEZIER;\n",
        "    nointerpolation float2x2 stroke_transform : STROKE_TRANSFORM;\n",
        "    float4 position : SV_POSITION;\n",
        "};\n",
        "\n",
        "void main(float2 position : POSITION, out struct output o)\n",
        "{\n",
        "    o.p = mul(float3(position, 1.0f), transform_geometry);\n",
        "    o.b = float4(1.0, 0.0, 1.0, 1.0);\n",
        "    o.stroke_transform = float2x2(1.0, 0.0, 0.0, 1.0);\n",
        "    position = mul(float2x3(transform_rtx.xyz, transform_rty.xyz), float3(o.p, 1.0f))\n",
        "            * float2(transform_rtx.w, transform_rty.w);\n",
        "    o.position = float4(position + float2(-1.0f, 1.0f), 0.0f, 1.0f);\n",
        "}\n",
        "\0",
    );
    let vs_code_curve: &str = concat!(
        "float3x2 transform_geometry;\n",
        "float4 transform_rtx;\n",
        "float4 transform_rty;\n",
        "\n",
        "struct output\n",
        "{\n",
        "    float2 p : WORLD_POSITION;\n",
        "    float4 b : BEZIER;\n",
        "    nointerpolation float2x2 stroke_transform : STROKE_TRANSFORM;\n",
        "    float4 position : SV_POSITION;\n",
        "};\n",
        "\n",
        "void main(float2 position : POSITION, float3 texcoord : TEXCOORD0, out struct output o)\n",
        "{\n",
        "    o.p = mul(float3(position, 1.0f), transform_geometry);\n",
        "    o.b = float4(texcoord, 1.0);\n",
        "    o.stroke_transform = float2x2(1.0, 0.0, 0.0, 1.0);\n",
        "    position = mul(float2x3(transform_rtx.xyz, transform_rty.xyz), float3(o.p, 1.0f))\n",
        "            * float2(transform_rtx.w, transform_rty.w);\n",
        "    o.position = float4(position + float2(-1.0f, 1.0f), 0.0f, 1.0f);\n",
        "}\n",
        "\0",
    );
    let ps_code: &str = concat!(
        "#define BRUSH_TYPE_SOLID    0\n",
        "#define BRUSH_TYPE_LINEAR   1\n",
        "#define BRUSH_TYPE_RADIAL   2\n",
        "#define BRUSH_TYPE_BITMAP   3\n",
        "#define BRUSH_TYPE_COUNT    4\n",
        "\n",
        "bool outline;\n",
        "bool is_arc;\n",
        "struct brush\n",
        "{\n",
        "    uint type;\n",
        "    float opacity;\n",
        "    float4 data[3];\n",
        "} colour_brush, opacity_brush;\n",
        "\n",
        "SamplerState s0, s1;\n",
        "Texture2D t0, t1;\n",
        "Buffer<float4> b0, b1;\n",
        "\n",
        "struct input\n",
        "{\n",
        "    float2 p : WORLD_POSITION;\n",
        "    float4 b : BEZIER;\n",
        "    nointerpolation float2x2 stroke_transform : STROKE_TRANSFORM;\n",
        "};\n",
        "\n",
        "float4 sample_gradient(Buffer<float4> gradient, uint stop_count, float position)\n",
        "{\n",
        "    float4 c_low, c_high;\n",
        "    float p_low, p_high;\n",
        "    uint i;\n",
        "\n",
        "    p_low = gradient.Load(0).x;\n",
        "    c_low = gradient.Load(1);\n",
        "    c_high = c_low;\n",
        "\n",
        "    if (position < p_low)\n",
        "        return c_low;\n",
        "\n",
        "    [loop]\n",
        "    for (i = 1; i < stop_count; ++i)\n",
        "    {\n",
        "        p_high = gradient.Load(i * 2).x;\n",
        "        c_high = gradient.Load(i * 2 + 1);\n",
        "\n",
        "        if (position >= p_low && position <= p_high)\n",
        "            return lerp(c_low, c_high, (position - p_low) / (p_high - p_low));\n",
        "\n",
        "        p_low = p_high;\n",
        "        c_low = c_high;\n",
        "    }\n",
        "\n",
        "    return c_high;\n",
        "}\n",
        "\n",
        "float4 brush_linear(struct brush brush, Buffer<float4> gradient, float2 position)\n",
        "{\n",
        "    float2 start, end, v_p, v_q;\n",
        "    uint stop_count;\n",
        "    float p;\n",
        "\n",
        "    start = brush.data[0].xy;\n",
        "    end = brush.data[0].zw;\n",
        "    stop_count = asuint(brush.data[1].x);\n",
        "\n",
        "    v_p = position - start;\n",
        "    v_q = end - start;\n",
        "    p = dot(v_q, v_p) / dot(v_q, v_q);\n",
        "\n",
        "    return sample_gradient(gradient, stop_count, p);\n",
        "}\n",
        "\n",
        "float4 brush_radial(struct brush brush, Buffer<float4> gradient, float2 position)\n",
        "{\n",
        "    float2 centre, offset, ra, rb, v_p, v_q, r;\n",
        "    float b, c, l, t;\n",
        "    uint stop_count;\n",
        "\n",
        "    centre = brush.data[0].xy;\n",
        "    offset = brush.data[0].zw;\n",
        "    ra = brush.data[1].xy;\n",
        "    rb = brush.data[1].zw;\n",
        "    stop_count = asuint(brush.data[2].x);\n",
        "\n",
        "    /* Project onto ra, rb. */\n",
        "    r = float2(dot(ra, ra), dot(rb, rb));\n",
        "    v_p = position - (centre + offset);\n",
        "    v_p = float2(dot(v_p, ra), dot(v_p, rb)) / r;\n",
        "    v_q = float2(dot(offset, ra), dot(offset, rb)) / r;\n",
        "\n",
        "    /* ‖t·p̂ + q⃑‖ = 1\n",
        "     * (t·p̂ + q⃑) · (t·p̂ + q⃑) = 1\n",
        "     * t² + 2·(p̂·q⃑)·t + (q⃑·q⃑) = 1\n",
        "     *\n",
        "     * b = p̂·q⃑\n",
        "     * c = q⃑·q⃑ - 1\n",
        "     * t = -b + √(b² - c) */\n",
        "    l = length(v_p);\n",
        "    b = dot(v_p, v_q) / l;\n",
        "    c = dot(v_q, v_q) - 1.0;\n",
        "    t = -b + sqrt(b * b - c);\n",
        "\n",
        "    return sample_gradient(gradient, stop_count, l / t);\n",
        "}\n",
        "\n",
        "float4 brush_bitmap(struct brush brush, Texture2D t, SamplerState s, float2 position)\n",
        "{\n",
        "    float3 transform[2];\n",
        "    bool ignore_alpha;\n",
        "    float2 texcoord;\n",
        "    float4 colour;\n",
        "\n",
        "    transform[0] = brush.data[0].xyz;\n",
        "    transform[1] = brush.data[1].xyz;\n",
        "    ignore_alpha = asuint(brush.data[1].w);\n",
        "\n",
        "    texcoord.x = dot(position.xy, transform[0].xy) + transform[0].z;\n",
        "    texcoord.y = dot(position.xy, transform[1].xy) + transform[1].z;\n",
        "    colour = t.Sample(s, texcoord);\n",
        "    if (ignore_alpha)\n",
        "        colour.a = 1.0;\n",
        "    return colour;\n",
        "}\n",
        "\n",
        "float4 sample_brush(struct brush brush, Texture2D t, SamplerState s, Buffer<float4> b, float2 position)\n",
        "{\n",
        "    if (brush.type == BRUSH_TYPE_SOLID)\n",
        "        return brush.data[0] * brush.opacity;\n",
        "    if (brush.type == BRUSH_TYPE_LINEAR)\n",
        "        return brush_linear(brush, b, position) * brush.opacity;\n",
        "    if (brush.type == BRUSH_TYPE_RADIAL)\n",
        "        return brush_radial(brush, b, position) * brush.opacity;\n",
        "    if (brush.type == BRUSH_TYPE_BITMAP)\n",
        "        return brush_bitmap(brush, t, s, position) * brush.opacity;\n",
        "    return float4(0.0, 0.0, 0.0, brush.opacity);\n",
        "}\n",
        "\n",
        "float4 main(struct input i) : SV_Target\n",
        "{\n",
        "    float4 colour;\n",
        "\n",
        "    colour = sample_brush(colour_brush, t0, s0, b0, i.p);\n",
        "    if (opacity_brush.type < BRUSH_TYPE_COUNT)\n",
        "        colour *= sample_brush(opacity_brush, t1, s1, b1, i.p).a;\n",
        "\n",
        "    if (outline)\n",
        "    {\n",
        "        float2 du, dv, df;\n",
        "        float4 uv;\n",
        "\n",
        "        /* Evaluate the implicit form of the curve (u² - v = 0\n",
        "         * for Béziers, u² + v² - 1 = 0 for arcs) in texture\n",
        "         * space, using the screen-space partial derivatives\n",
        "         * to convert the calculated distance to object space.\n",
        "         *\n",
        "         * d(x, y) = |f(x, y)| / ‖∇f(x, y)‖\n",
        "         *         = |f(x, y)| / √((∂f/∂x)² + (∂f/∂y)²)\n",
        "         *\n",
        "         * For Béziers:\n",
        "         * f(x, y) = u(x, y)² - v(x, y)\n",
        "         * ∂f/∂x = 2u · ∂u/∂x - ∂v/∂x\n",
        "         * ∂f/∂y = 2u · ∂u/∂y - ∂v/∂y\n",
        "         *\n",
        "         * For arcs:\n",
        "         * f(x, y) = u(x, y)² + v(x, y)² - 1\n",
        "         * ∂f/∂x = 2u · ∂u/∂x + 2v · ∂v/∂x\n",
        "         * ∂f/∂y = 2u · ∂u/∂y + 2v · ∂v/∂y */\n",
        "        uv = i.b;\n",
        "        du = float2(ddx(uv.x), ddy(uv.x));\n",
        "        dv = float2(ddx(uv.y), ddy(uv.y));\n",
        "\n",
        "        if (!is_arc)\n",
        "        {\n",
        "            df = 2.0f * uv.x * du - dv;\n",
        "\n",
        "            clip(dot(df, uv.zw));\n",
        "            clip(length(mul(i.stroke_transform, df)) - abs(uv.x * uv.x - uv.y));\n",
        "        }\n",
        "        else\n",
        "        {\n",
        "            df = 2.0f * uv.x * du + 2.0f * uv.y * dv;\n",
        "\n",
        "            clip(dot(df, uv.zw));\n",
        "            clip(length(mul(i.stroke_transform, df)) - abs(uv.x * uv.x + uv.y * uv.y - 1.0f));\n",
        "        }\n",
        "    }\n",
        "    else\n",
        "    {\n",
        "        /* Evaluate the implicit form of the curve in texture space.\n",
        "         * \"i.b.z\" determines which side of the curve is shaded. */\n",
        "        if (!is_arc)\n",
        "        {\n",
        "            clip((i.b.x * i.b.x - i.b.y) * i.b.z);\n",
        "        }\n",
        "        else\n",
        "        {\n",
        "            clip((i.b.x * i.b.x + i.b.y * i.b.y - 1.0) * i.b.z);\n",
        "        }\n",
        "    }\n",
        "\n",
        "    return colour;\n",
        "}\n",
        "\0",
    );

    let shape_info: [shape_info; 5] = [
        shape_info {
            shape_type: D2D_SHAPE_TYPE_OUTLINE,
            il_desc: &raw const il_desc_outline as *const D3D11_INPUT_ELEMENT_DESC,
            il_element_count: ARRAY_SIZE!(il_desc_outline) as ::core::ffi::c_uint,
            name: "outline\0".as_ptr() as *const ::core::ffi::c_char,
            vs_code: vs_code_outline.as_ptr() as *const ::core::ffi::c_char,
            vs_code_size: vs_code_outline.len() - 1,
        },
        shape_info {
            shape_type: D2D_SHAPE_TYPE_BEZIER_OUTLINE,
            il_desc: &raw const il_desc_curve_outline as *const D3D11_INPUT_ELEMENT_DESC,
            il_element_count: ARRAY_SIZE!(il_desc_curve_outline) as ::core::ffi::c_uint,
            name: "bezier_outline\0".as_ptr() as *const ::core::ffi::c_char,
            vs_code: vs_code_bezier_outline.as_ptr() as *const ::core::ffi::c_char,
            vs_code_size: vs_code_bezier_outline.len() - 1,
        },
        shape_info {
            shape_type: D2D_SHAPE_TYPE_ARC_OUTLINE,
            il_desc: &raw const il_desc_curve_outline as *const D3D11_INPUT_ELEMENT_DESC,
            il_element_count: ARRAY_SIZE!(il_desc_curve_outline) as ::core::ffi::c_uint,
            name: "arc_outline\0".as_ptr() as *const ::core::ffi::c_char,
            vs_code: vs_code_arc_outline.as_ptr() as *const ::core::ffi::c_char,
            vs_code_size: vs_code_arc_outline.len() - 1,
        },
        shape_info {
            shape_type: D2D_SHAPE_TYPE_TRIANGLE,
            il_desc: &raw const il_desc_triangle as *const D3D11_INPUT_ELEMENT_DESC,
            il_element_count: ARRAY_SIZE!(il_desc_triangle) as ::core::ffi::c_uint,
            name: "triangle\0".as_ptr() as *const ::core::ffi::c_char,
            vs_code: vs_code_triangle.as_ptr() as *const ::core::ffi::c_char,
            vs_code_size: vs_code_triangle.len() - 1,
        },
        shape_info {
            shape_type: D2D_SHAPE_TYPE_CURVE,
            il_desc: &raw const il_desc_curve as *const D3D11_INPUT_ELEMENT_DESC,
            il_element_count: ARRAY_SIZE!(il_desc_curve) as ::core::ffi::c_uint,
            name: "curve\0".as_ptr() as *const ::core::ffi::c_char,
            vs_code: vs_code_curve.as_ptr() as *const ::core::ffi::c_char,
            vs_code_size: vs_code_curve.len() - 1,
        },
    ];
    let quad: [C2RustUnnamed_56; 4] = [
        C2RustUnnamed_56 { x: -1.0f32, y: 1.0f32 },
        C2RustUnnamed_56 { x: -1.0f32, y: -1.0f32 },
        C2RustUnnamed_56 { x: 1.0f32, y: 1.0f32 },
        C2RustUnnamed_56 { x: 1.0f32, y: -1.0f32 },
    ];
    let indices: [UINT16; 6] = [
        0,
        1,
        2,
        2,
        1,
        3,
    ];
    let feature_levels: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_10_0;

    'err: {
        (*render_target).ID2D1DeviceContext6_iface.lpVtbl =
            &raw const d2d_device_context_vtbl as *const ID2D1DeviceContext6Vtbl;
        (*render_target).ID2D1GdiInteropRenderTarget_iface.lpVtbl =
            &raw const d2d_gdi_interop_render_target_vtbl as *const ID2D1GdiInteropRenderTargetVtbl;
        (*render_target).IDWriteTextRenderer_iface.lpVtbl =
            &raw const d2d_text_renderer_vtbl as *const IDWriteTextRendererVtbl;
        (*render_target).IUnknown_iface.lpVtbl =
            &raw const d2d_device_context_inner_unknown_vtbl as *const IUnknownVtbl;
        (*render_target).refcount = 1;
        ID2D1Device1_GetFactory(
            &raw mut (*device).ID2D1Device6_iface as *mut ID2D1Device1,
            &raw mut (*render_target).factory,
        );
        (*render_target).device = device;
        ID2D1Device6_AddRef(&raw mut (*(*render_target).device).ID2D1Device6_iface);

        factory = unsafe_impl_from_ID2D1Factory((*render_target).factory);
        if (*factory).factory_type == D2D1_FACTORY_TYPE_MULTI_THREADED {
            (*render_target).cs = &raw mut (*factory).cs;
        }

        (*render_target).outer_unknown = if !outer_unknown.is_null() {
            outer_unknown
        } else {
            &raw mut (*render_target).IUnknown_iface
        };
        (*render_target).ops = ops;

        hr = IDXGIDevice_QueryInterface(
            (*device).dxgi_device,
            &raw const IID_ID3D11Device1,
            &raw mut (*render_target).d3d_device as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            WARN!("Failed to query ID3D11Device1 interface, hr %#lx.\n", hr);
            break 'err;
        }

        hr = ID3D11Device1_CreateDeviceContextState(
            (*render_target).d3d_device,
            0,
            &raw const feature_levels,
            1,
            D3D11_SDK_VERSION,
            &raw const IID_ID3D11Device1,
            ::core::ptr::null_mut(),
            &raw mut (*render_target).d3d_state,
        );
        if hr < 0 {
            WARN!("Failed to create device context state, hr %#lx.\n", hr);
            break 'err;
        }

        i = 0;
        while (i as usize) < ARRAY_SIZE!(shape_info) as usize {
            let si: *const shape_info = &raw const shape_info[i as usize];

            hr = D3DCompile(
                (*si).vs_code as *const ::core::ffi::c_void,
                (*si).vs_code_size as SIZE_T,
                (*si).name,
                ::core::ptr::null(),
                ::core::ptr::null_mut(),
                "main\0".as_ptr() as *const ::core::ffi::c_char,
                "vs_4_0\0".as_ptr() as *const ::core::ffi::c_char,
                0,
                0,
                &raw mut compiled,
                ::core::ptr::null_mut(),
            );
            if hr < 0 {
                WARN!(
                    "Failed to compile shader for shape type %#x, hr %#lx.\n",
                    (*si).shape_type as ::core::ffi::c_uint,
                    hr
                );
                break 'err;
            }

            hr = ID3D11Device1_CreateInputLayout(
                (*render_target).d3d_device,
                (*si).il_desc,
                (*si).il_element_count as UINT,
                ID3D10Blob_GetBufferPointer(compiled),
                ID3D10Blob_GetBufferSize(compiled),
                &raw mut (*render_target).shape_resources[(*si).shape_type as usize].il,
            );
            if hr < 0 {
                WARN!(
                    "Failed to create input layout for shape type %#x, hr %#lx.\n",
                    (*si).shape_type as ::core::ffi::c_uint,
                    hr
                );
                ID3D10Blob_Release(compiled);
                break 'err;
            }

            hr = ID3D11Device1_CreateVertexShader(
                (*render_target).d3d_device,
                ID3D10Blob_GetBufferPointer(compiled),
                ID3D10Blob_GetBufferSize(compiled),
                ::core::ptr::null_mut(),
                &raw mut (*render_target).shape_resources[(*si).shape_type as usize].vs,
            );
            if hr < 0 {
                WARN!(
                    "Failed to create vertex shader for shape type %#x, hr %#lx.\n",
                    (*si).shape_type as ::core::ffi::c_uint,
                    hr
                );
                ID3D10Blob_Release(compiled);
                break 'err;
            }

            ID3D10Blob_Release(compiled);
            i = i.wrapping_add(1);
        }

        buffer_desc.ByteWidth = ::core::mem::size_of::<d2d_vs_cb>() as UINT;
        buffer_desc.Usage = D3D11_USAGE_DYNAMIC;
        buffer_desc.BindFlags = D3D11_BIND_CONSTANT_BUFFER;
        buffer_desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
        buffer_desc.MiscFlags = 0;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            &raw mut buffer_desc,
            ::core::ptr::null(),
            &raw mut (*render_target).vs_cb,
        );
        if hr < 0 {
            WARN!("Failed to create constant buffer, hr %#lx.\n", hr);
            break 'err;
        }

        hr = D3DCompile(
            ps_code.as_ptr() as *const ::core::ffi::c_void,
            (ps_code.len() - 1) as SIZE_T,
            "ps\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null(),
            ::core::ptr::null_mut(),
            "main\0".as_ptr() as *const ::core::ffi::c_char,
            "ps_4_0\0".as_ptr() as *const ::core::ffi::c_char,
            0,
            0,
            &raw mut compiled,
            ::core::ptr::null_mut(),
        );
        if hr < 0 {
            WARN!("Failed to compile the pixel shader, hr %#lx.\n", hr);
            break 'err;
        }

        hr = ID3D11Device1_CreatePixelShader(
            (*render_target).d3d_device,
            ID3D10Blob_GetBufferPointer(compiled),
            ID3D10Blob_GetBufferSize(compiled),
            ::core::ptr::null_mut(),
            &raw mut (*render_target).ps,
        );
        if hr < 0 {
            WARN!("Failed to create pixel shader, hr %#lx.\n", hr);
            ID3D10Blob_Release(compiled);
            break 'err;
        }

        ID3D10Blob_Release(compiled);

        buffer_desc.ByteWidth = ::core::mem::size_of::<d2d_ps_cb>() as UINT;
        buffer_desc.Usage = D3D11_USAGE_DYNAMIC;
        buffer_desc.BindFlags = D3D11_BIND_CONSTANT_BUFFER;
        buffer_desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
        buffer_desc.MiscFlags = 0;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            &raw mut buffer_desc,
            ::core::ptr::null(),
            &raw mut (*render_target).ps_cb,
        );
        if hr < 0 {
            WARN!("Failed to create constant buffer, hr %#lx.\n", hr);
            break 'err;
        }

        buffer_desc.ByteWidth = ::core::mem::size_of::<[UINT16; 6]>() as UINT;
        buffer_desc.Usage = D3D11_USAGE_DEFAULT;
        buffer_desc.BindFlags = D3D11_BIND_INDEX_BUFFER;
        buffer_desc.CPUAccessFlags = 0;
        buffer_desc.MiscFlags = 0;

        buffer_data.pSysMem = &raw const indices as *const ::core::ffi::c_void;
        buffer_data.SysMemPitch = 0;
        buffer_data.SysMemSlicePitch = 0;

        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            &raw mut buffer_desc,
            &raw mut buffer_data,
            &raw mut (*render_target).ib,
        );
        if hr < 0 {
            WARN!("Failed to create clear index buffer, hr %#lx.\n", hr);
            break 'err;
        }

        buffer_desc.ByteWidth = ::core::mem::size_of::<[C2RustUnnamed_56; 4]>() as UINT;
        buffer_desc.BindFlags = D3D11_BIND_VERTEX_BUFFER;
        buffer_data.pSysMem = &raw const quad as *const ::core::ffi::c_void;

        (*render_target).vb_stride = ::core::mem::size_of::<C2RustUnnamed_56>() as ::core::ffi::c_uint;
        hr = ID3D11Device1_CreateBuffer(
            (*render_target).d3d_device,
            &raw mut buffer_desc,
            &raw mut buffer_data,
            &raw mut (*render_target).vb,
        );
        if hr < 0 {
            WARN!("Failed to create clear vertex buffer, hr %#lx.\n", hr);
            break 'err;
        }

        rs_desc.FillMode = D3D11_FILL_SOLID;
        rs_desc.CullMode = D3D11_CULL_NONE;
        rs_desc.FrontCounterClockwise = (FALSE as i32);
        rs_desc.DepthBias = 0;
        rs_desc.DepthBiasClamp = 0.0f32;
        rs_desc.SlopeScaledDepthBias = 0.0f32;
        rs_desc.DepthClipEnable = (TRUE as i32);
        rs_desc.ScissorEnable = (TRUE as i32);
        rs_desc.MultisampleEnable = (FALSE as i32);
        rs_desc.AntialiasedLineEnable = (FALSE as i32);
        hr = ID3D11Device1_CreateRasterizerState(
            (*render_target).d3d_device,
            &raw mut rs_desc,
            &raw mut (*render_target).rs,
        );
        if hr < 0 {
            WARN!("Failed to create clear rasteriser state, hr %#lx.\n", hr);
            break 'err;
        }

        hr = DWriteCreateFactory(
            DWRITE_FACTORY_TYPE_SHARED,
            &raw const IID_IDWriteFactory,
            &raw mut dwrite_factory as *mut *mut IUnknown,
        );
        if hr < 0 {
            ERR!("Failed to create dwrite factory, hr %#lx.\n", hr);
            break 'err;
        }

        hr = IDWriteFactory_CreateRenderingParams(
            dwrite_factory,
            &raw mut (*render_target).default_text_rendering_params,
        );
        IDWriteFactory_Release(dwrite_factory);
        if (hr) < 0 {
            ERR!("Failed to create default text rendering parameters, hr %#lx.\n", hr);
            break 'err;
        }

        (*render_target).drawing_state.transform = identity;

        if d2d_clip_stack_init(&raw mut (*render_target).clip_stack) == 0 {
            WARN!("Failed to initialize clip stack.\n");
            hr = E_FAIL;
            break 'err;
        }

        (*render_target).desc.dpiX = 96.0f32;
        (*render_target).desc.dpiY = 96.0f32;

        return S_OK;
    }

    if !(*render_target).default_text_rendering_params.is_null() {
        IDWriteRenderingParams_Release((*render_target).default_text_rendering_params);
    }
    if !(*render_target).rs.is_null() {
        ID3D11RasterizerState_Release((*render_target).rs);
    }
    if !(*render_target).vb.is_null() {
        ID3D11Buffer_Release((*render_target).vb);
    }
    if !(*render_target).ib.is_null() {
        ID3D11Buffer_Release((*render_target).ib);
    }
    if !(*render_target).ps_cb.is_null() {
        ID3D11Buffer_Release((*render_target).ps_cb);
    }
    if !(*render_target).ps.is_null() {
        ID3D11PixelShader_Release((*render_target).ps);
    }
    if !(*render_target).vs_cb.is_null() {
        ID3D11Buffer_Release((*render_target).vs_cb);
    }
    i = 0;
    while i < D2D_SHAPE_TYPE_COUNT {
        if !(*render_target).shape_resources[i as usize].vs.is_null() {
            ID3D11VertexShader_Release((*render_target).shape_resources[i as usize].vs);
        }
        if !(*render_target).shape_resources[i as usize].il.is_null() {
            ID3D11InputLayout_Release((*render_target).shape_resources[i as usize].il);
        }
        i = i.wrapping_add(1);
    }
    if !(*render_target).d3d_state.is_null() {
        ID3DDeviceContextState_Release((*render_target).d3d_state);
    }
    if !(*render_target).d3d_device.is_null() {
        ID3D11Device1_Release((*render_target).d3d_device);
    }
    ID2D1Device6_Release(&raw mut (*(*render_target).device).ID2D1Device6_iface);
    ID2D1Factory_Release((*render_target).factory);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_d3d_create_render_target(
    device: *mut d2d_device,
    surface: *mut IDXGISurface,
    outer_unknown: *mut IUnknown,
    ops: *const d2d_device_context_ops,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
    render_target: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_UNKNOWN,
            alphaMode: D2D1_ALPHA_MODE_UNKNOWN,
        },
        dpiX: 0.,
        dpiY: 0.,
        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
        colorContext: ::core::ptr::null_mut::<ID2D1ColorContext>(),
    };
    let mut object: *mut d2d_device_context = ::core::ptr::null_mut::<d2d_device_context>();
    let mut bitmap: *mut ID2D1Bitmap1 = ::core::ptr::null_mut::<ID2D1Bitmap1>();
    let mut hr: HRESULT = 0;

    if (*desc).type_ != D2D1_RENDER_TARGET_TYPE_DEFAULT && (*desc).type_ != D2D1_RENDER_TARGET_TYPE_HARDWARE {
        WARN!("Ignoring render target type %#x.\n", (*desc).type_);
    }
    if (*desc).usage != D2D1_RENDER_TARGET_USAGE_NONE {
        FIXME!("Ignoring render target usage %#x.\n", (*desc).usage);
    }
    if (*desc).minLevel != D2D1_FEATURE_LEVEL_DEFAULT {
        WARN!("Ignoring feature level %#x.\n", (*desc).minLevel);
    }

    bitmap_desc.dpiX = (*desc).dpiX;
    bitmap_desc.dpiY = (*desc).dpiY;

    if bitmap_desc.dpiX == 0.0f32 && bitmap_desc.dpiY == 0.0f32 {
        bitmap_desc.dpiX = 96.0f32;
        bitmap_desc.dpiY = 96.0f32;
    } else if bitmap_desc.dpiX <= 0.0f32 || bitmap_desc.dpiY <= 0.0f32 {
        return E_INVALIDARG;
    }

    object = calloc(
        1 as size_t,
        ::core::mem::size_of::<d2d_device_context>() as size_t,
    ) as *mut d2d_device_context;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_device_context_init(object, device, outer_unknown, ops);
    if hr < 0 {
        WARN!("Failed to initialise render target, hr %#lx.\n", hr);
        free(object as *mut ::core::ffi::c_void);
        return hr;
    }

    ID2D1DeviceContext6_SetDpi(
        core::ptr::addr_of_mut!((*object).ID2D1DeviceContext6_iface),
        bitmap_desc.dpiX,
        bitmap_desc.dpiY,
    );

    if !surface.is_null() {
        bitmap_desc.pixelFormat = (*desc).pixelFormat;
        bitmap_desc.bitmapOptions =
            (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW) as D2D1_BITMAP_OPTIONS;
        if ((*desc).usage & D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE) != 0 {
            bitmap_desc.bitmapOptions |= D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE;
        }
        bitmap_desc.colorContext = ::core::ptr::null_mut::<ID2D1ColorContext>();

        hr = ID2D1DeviceContext6_CreateBitmapFromDxgiSurface(
            core::ptr::addr_of_mut!((*object).ID2D1DeviceContext6_iface),
            surface,
            core::ptr::addr_of_mut!(bitmap_desc),
            core::ptr::addr_of_mut!(bitmap),
        );
        if hr < 0 {
            WARN!("Failed to create target bitmap, hr %#lx.\n", hr);
            IUnknown_Release(core::ptr::addr_of_mut!((*object).IUnknown_iface));
            return hr;
        }

        ID2D1DeviceContext6_SetTarget(
            core::ptr::addr_of_mut!((*object).ID2D1DeviceContext6_iface),
            bitmap as *mut ID2D1Image,
        );
        ID2D1Bitmap1_Release(bitmap);
    } else {
        (*object).desc.pixelFormat = (*desc).pixelFormat;
    }

    TRACE!("Created render target %p.\n", object);

    *render_target = (if !outer_unknown.is_null() {
        core::ptr::addr_of_mut!((*object).IUnknown_iface)
    } else {
        core::ptr::addr_of_mut!((*object).ID2D1DeviceContext6_iface) as *mut IUnknown
    }) as *mut ::core::ffi::c_void;

    return S_OK;
}

unsafe extern "system" fn d2d_device_QueryInterface(iface: *mut ID2D1Device6, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device6)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device5)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device4)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device3)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device2)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device1)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Device)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1Device6_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as *const i8, debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_device_AddRef(iface: *mut ID2D1Device6) -> ULONG {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        &raw mut (*device).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_device_indexed_objects_clear(objects: *mut d2d_indexed_objects) {
    let mut i: size_t = 0;
    while i < (*objects).count {
        IUnknown_Release((*(*objects).elements.add(i)).object);
        i += 1;
    }
    free((*objects).elements as *mut core::ffi::c_void);
    (*objects).elements = core::ptr::null_mut();
}

unsafe extern "system" fn d2d_device_Release(iface: *mut ID2D1Device6) -> ULONG {
    let device: *mut d2d_device = impl_from_ID2D1Device(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*device).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        IDXGIDevice_Release((*device).dxgi_device);
        ID2D1Factory1_Release((*device).factory);
        d2d_device_indexed_objects_clear(core::ptr::addr_of_mut!((*device).shaders));
        free(device as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_device_GetFactory(iface: *mut ID2D1Device6, factory: *mut *mut ID2D1Factory) {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);

    *factory = (*device).factory as *mut ID2D1Factory;
    ID2D1Factory1_AddRef((*device).factory);
}

unsafe extern "C" fn d2d_device_create_device_context(
    mut device: *mut d2d_device,
    mut options: D2D1_DEVICE_CONTEXT_OPTIONS,
    iid: *const GUID,
    mut context: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut object: *mut d2d_device_context = core::ptr::null_mut();
    let mut hr: HRESULT;

    if options != 0 {
        FIXME!("Options are ignored %#x.\n", options as u32);
    }

    object = calloc(1, core::mem::size_of::<d2d_device_context>() as usize)
        as *mut d2d_device_context;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_device_context_init(
        object,
        device,
        core::ptr::null_mut(),
        core::ptr::null(),
    );
    if hr < 0 {
        WARN!("Failed to initialise device context, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = ID2D1DeviceContext6_QueryInterface(
        core::ptr::addr_of_mut!((*object).ID2D1DeviceContext6_iface),
        iid,
        context,
    );
    ID2D1DeviceContext6_Release(core::ptr::addr_of_mut!((*object).ID2D1DeviceContext6_iface));

    return hr;
}

unsafe extern "system" fn d2d_device_CreateDeviceContext(iface: *mut ID2D1Device6, options: D2D1_DEVICE_CONTEXT_OPTIONS, context: *mut *mut ID2D1DeviceContext) -> HRESULT {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);

    return d2d_device_create_device_context(device, options, &raw const IID_ID2D1DeviceContext, context as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn d2d_device_CreatePrintControl(
    iface: *mut ID2D1Device6,
    wic_factory: *mut IWICImagingFactory,
    document_target: *mut IPrintDocumentPackageTarget,
    desc: *const D2D1_PRINT_CONTROL_PROPERTIES,
    print_control: *mut *mut ID2D1PrintControl,
) -> HRESULT {
    // FIXME("iface %p, wic_factory %p, document_target %p, desc %p, print_control %p stub!\n", iface, wic_factory, document_target, desc, print_control);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_SetMaximumTextureMemory(
    iface: *mut ID2D1Device6,
    max_texture_memory: UINT64,
) {
    // FIXME("iface %p, max_texture_memory %s stub!\n", iface, wine_dbgstr_longlong(max_texture_memory));
}
unsafe extern "system" fn d2d_device_GetMaximumTextureMemory(
    iface: *mut ID2D1Device6,
) -> UINT64 {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d2d_device_ClearResources(
    iface: *mut ID2D1Device6,
    msec_since_use: UINT,
) -> HRESULT {
    // FIXME("iface %p, msec_since_use %u stub!\n", iface, msec_since_use);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_device_GetRenderingPriority(
    iface: *mut ID2D1Device6,
) -> D2D1_RENDERING_PRIORITY {
    // FIXME("iface %p stub!\n", iface);
    D2D1_RENDERING_PRIORITY_NORMAL
}
unsafe extern "system" fn d2d_device_SetRenderingPriority(
    iface: *mut ID2D1Device6,
    priority: D2D1_RENDERING_PRIORITY,
) {
    // FIXME("iface %p, priority %#x stub!\n", iface, priority);
}

unsafe extern "system" fn d2d_device_CreateDeviceContext1(
    iface: *mut ID2D1Device6,
    options: D2D1_DEVICE_CONTEXT_OPTIONS,
    context: *mut *mut ID2D1DeviceContext1,
) -> HRESULT {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);
    WINE_TRACE!("iface %p, options %#x, context %p.\n", iface, options as u32, context);
    return d2d_device_create_device_context(
        device,
        options,
        core::ptr::addr_of!(IID_ID2D1DeviceContext1),
        context as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn d2d_device_ID2D1Device2_CreateDeviceContext(iface: *mut ID2D1Device6, options: D2D1_DEVICE_CONTEXT_OPTIONS, context: *mut *mut ID2D1DeviceContext2) -> HRESULT {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);

    return d2d_device_create_device_context(device, options, &raw const IID_ID2D1DeviceContext2, context as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn d2d_device_FlushDeviceContexts(
    iface: *mut ID2D1Device6,
    bitmap: *mut ID2D1Bitmap,
) {
    // FIXME("iface %p, bitmap %p stub!\n", iface, bitmap);
}

unsafe extern "system" fn d2d_device_GetDxgiDevice(
    iface: *mut ID2D1Device6,
    dxgi_device: *mut *mut IDXGIDevice,
) -> HRESULT {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);

    if !(*device).allow_get_dxgi_device {
        *dxgi_device = core::ptr::null_mut();
        return D2DERR_INVALID_CALL;
    }

    IDXGIDevice_AddRef((*device).dxgi_device);
    *dxgi_device = (*device).dxgi_device;
    return S_OK;
}

unsafe extern "system" fn d2d_device_ID2D1Device3_CreateDeviceContext(
    mut iface: *mut ID2D1Device6,
    mut options: D2D1_DEVICE_CONTEXT_OPTIONS,
    mut context: *mut *mut ID2D1DeviceContext3,
) -> HRESULT {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);
    WINE_TRACE!("iface %p, options %#x, context %p.\n", iface, options as ::core::ffi::c_uint, context);
    return d2d_device_create_device_context(
        device,
        options,
        &raw const IID_ID2D1DeviceContext3,
        context as *mut *mut ::core::ffi::c_void,
    );
}

unsafe extern "system" fn d2d_device_ID2D1Device4_CreateDeviceContext(
    mut iface: *mut ID2D1Device6,
    mut options: D2D1_DEVICE_CONTEXT_OPTIONS,
    mut context: *mut *mut ID2D1DeviceContext4,
) -> HRESULT {
    let mut device: *mut d2d_device = impl_from_ID2D1Device(iface);
    WINE_TRACE!("iface %p, options %#x, context %p.\n", iface, options as ::core::ffi::c_uint, context);
    return d2d_device_create_device_context(
        device,
        options,
        &raw const IID_ID2D1DeviceContext4,
        context as *mut *mut ::core::ffi::c_void,
    );
}
unsafe extern "system" fn d2d_device_SetMaximumColorGlyphCacheMemory(
    iface: *mut ID2D1Device6,
    size: UINT64,
) {
    // FIXME("iface %p, size %s stub!\n", iface, wine_dbgstr_longlong(size));
}
unsafe extern "system" fn d2d_device_GetMaximumColorGlyphCacheMemory(
    iface: *mut ID2D1Device6,
) -> UINT64 {
    // FIXME("iface %p stub!\n", iface);
    0
}

unsafe extern "system" fn d2d_device_ID2D1Device5_CreateDeviceContext(
    iface: *mut ID2D1Device6,
    options: D2D1_DEVICE_CONTEXT_OPTIONS,
    context: *mut *mut ID2D1DeviceContext5,
) -> HRESULT {
    let device: *mut d2d_device = impl_from_ID2D1Device(iface);

    return d2d_device_create_device_context(
        device,
        options,
        core::ptr::addr_of!(IID_ID2D1DeviceContext5),
        context as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn d2d_device_ID2D1Device6_CreateDeviceContext(
    iface: *mut ID2D1Device6,
    options: D2D1_DEVICE_CONTEXT_OPTIONS,
    context: *mut *mut ID2D1DeviceContext6,
) -> HRESULT {
    let device: *mut d2d_device = impl_from_ID2D1Device(iface);

    return d2d_device_create_device_context(
        device,
        options,
        core::ptr::addr_of!(IID_ID2D1DeviceContext6),
        context as *mut *mut core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1Device(iface: *mut ID2D1Device1) -> *mut d2d_device {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(
        ((*iface).lpVtbl == (&raw const d2d_device_vtbl as *const ID2D1Device1Vtbl)) as core::ffi::c_int,
    );
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_device, ID2D1Device6_iface))
        as *mut d2d_device;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_device_init(
    device: *mut d2d_device,
    factory: *mut ID2D1Factory1,
    dxgi_device: *mut IDXGIDevice,
    allow_get_dxgi_device: bool,
) {
    (*device).ID2D1Device6_iface.lpVtbl = core::ptr::addr_of!(d2d_device_vtbl) as *const ID2D1Device6Vtbl;
    (*device).refcount = 1 as LONG;
    (*device).factory = factory;
    ID2D1Factory1_AddRef((*device).factory);
    (*device).dxgi_device = dxgi_device;
    IDXGIDevice_AddRef((*device).dxgi_device);
    (*device).allow_get_dxgi_device = allow_get_dxgi_device;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_device_add_indexed_object(
    objects: *mut d2d_indexed_objects,
    id: *const GUID,
    object: *mut IUnknown,
) -> HRESULT {
    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*objects).elements) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*objects).size),
        (*objects).count.wrapping_add(1),
        pointee_size((*objects).elements) // C: sizeof(*objects->elements),
    ) == 0
    {
        WARN!("Failed to resize elements array.\n");
        return E_OUTOFMEMORY;
    }

    (*(*objects).elements.add((*objects).count)).id = *id;
    (*(*objects).elements.add((*objects).count)).object = object;
    IUnknown_AddRef(object);
    (*objects).count = (*objects).count.wrapping_add(1);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_device_get_indexed_object(
    objects: *mut d2d_indexed_objects,
    id: *const GUID,
    object: *mut *mut IUnknown,
) -> BOOL {
    let mut i: size_t = 0;
    while i < (*objects).count {
        if IsEqualGUID!(
            id,
            core::ptr::addr_of!((*(*objects).elements.offset(i as isize)).id),
        ) != false
        {
            if !object.is_null() {
                *object = (*(*objects).elements.offset(i as isize)).object;
                IUnknown_AddRef(*object);
            }
            return (TRUE) as BOOL;
        }
        i += 1;
    }

    if !object.is_null() {
        *object = core::ptr::null_mut::<IUnknown>();
    }
    return (FALSE) as BOOL;
}

// COM vtable tables — generated from device.c by vtbl_gen.py
/// device.c:314 `static const IUnknownVtbl d2d_device_context_inner_unknown_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static d2d_device_context_inner_unknown_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(d2d_device_context_inner_QueryInterface),
    AddRef: Some(d2d_device_context_inner_AddRef),
    Release: Some(d2d_device_context_inner_Release),
};

/// device.c:2919 `static const ID2D1DeviceContext6Vtbl d2d_device_context_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_device_context_vtbl: ID2D1DeviceContext6Vtbl = ID2D1DeviceContext6Vtbl {
    QueryInterface: Some(d2d_device_context_QueryInterface),
    AddRef: Some(d2d_device_context_AddRef),
    Release: Some(d2d_device_context_Release),
    GetFactory: Some(d2d_device_context_GetFactory),
    CreateBitmap: Some(d2d_device_context_CreateBitmap),
    CreateBitmapFromWicBitmap: Some(d2d_device_context_CreateBitmapFromWicBitmap),
    CreateSharedBitmap: Some(d2d_device_context_CreateSharedBitmap),
    CreateBitmapBrush: Some(d2d_device_context_CreateBitmapBrush),
    CreateSolidColorBrush: Some(d2d_device_context_CreateSolidColorBrush),
    CreateGradientStopCollection: Some(d2d_device_context_CreateGradientStopCollection),
    CreateLinearGradientBrush: Some(d2d_device_context_CreateLinearGradientBrush),
    CreateRadialGradientBrush: Some(d2d_device_context_CreateRadialGradientBrush),
    CreateCompatibleRenderTarget: Some(d2d_device_context_CreateCompatibleRenderTarget),
    CreateLayer: Some(d2d_device_context_CreateLayer),
    CreateMesh: Some(d2d_device_context_CreateMesh),
    DrawLine: Some(d2d_device_context_DrawLine),
    DrawRectangle: Some(d2d_device_context_DrawRectangle),
    FillRectangle: Some(d2d_device_context_FillRectangle),
    DrawRoundedRectangle: Some(d2d_device_context_DrawRoundedRectangle),
    FillRoundedRectangle: Some(d2d_device_context_FillRoundedRectangle),
    DrawEllipse: Some(d2d_device_context_DrawEllipse),
    FillEllipse: Some(d2d_device_context_FillEllipse),
    DrawGeometry: Some(d2d_device_context_DrawGeometry),
    FillGeometry: Some(d2d_device_context_FillGeometry),
    FillMesh: Some(d2d_device_context_FillMesh),
    FillOpacityMask: Some(d2d_device_context_FillOpacityMask),
    DrawBitmap: Some(d2d_device_context_DrawBitmap),
    DrawText: Some(d2d_device_context_DrawText),
    DrawTextLayout: Some(d2d_device_context_DrawTextLayout),
    DrawGlyphRun: Some(d2d_device_context_DrawGlyphRun),
    SetTransform: Some(d2d_device_context_SetTransform),
    GetTransform: Some(d2d_device_context_GetTransform),
    SetAntialiasMode: Some(d2d_device_context_SetAntialiasMode),
    GetAntialiasMode: Some(d2d_device_context_GetAntialiasMode),
    SetTextAntialiasMode: Some(d2d_device_context_SetTextAntialiasMode),
    GetTextAntialiasMode: Some(d2d_device_context_GetTextAntialiasMode),
    SetTextRenderingParams: Some(d2d_device_context_SetTextRenderingParams),
    GetTextRenderingParams: Some(d2d_device_context_GetTextRenderingParams),
    SetTags: Some(d2d_device_context_SetTags),
    GetTags: Some(d2d_device_context_GetTags),
    PushLayer: Some(d2d_device_context_PushLayer),
    PopLayer: Some(d2d_device_context_PopLayer),
    Flush: Some(d2d_device_context_Flush),
    SaveDrawingState: Some(d2d_device_context_SaveDrawingState),
    RestoreDrawingState: Some(d2d_device_context_RestoreDrawingState),
    PushAxisAlignedClip: Some(d2d_device_context_PushAxisAlignedClip),
    PopAxisAlignedClip: Some(d2d_device_context_PopAxisAlignedClip),
    Clear: Some(d2d_device_context_Clear),
    BeginDraw: Some(d2d_device_context_BeginDraw),
    EndDraw: Some(d2d_device_context_EndDraw),
    GetPixelFormat: Some(d2d_device_context_GetPixelFormat),
    SetDpi: Some(d2d_device_context_SetDpi),
    GetDpi: Some(d2d_device_context_GetDpi),
    GetSize: Some(d2d_device_context_GetSize),
    GetPixelSize: Some(d2d_device_context_GetPixelSize),
    GetMaximumBitmapSize: Some(d2d_device_context_GetMaximumBitmapSize),
    IsSupported: Some(d2d_device_context_IsSupported),
    ID2D1DeviceContext_CreateBitmap: Some(d2d_device_context_ID2D1DeviceContext_CreateBitmap),
    ID2D1DeviceContext_CreateBitmapFromWicBitmap: Some(d2d_device_context_ID2D1DeviceContext_CreateBitmapFromWicBitmap),
    CreateColorContext: Some(d2d_device_context_CreateColorContext),
    CreateColorContextFromFilename: Some(d2d_device_context_CreateColorContextFromFilename),
    CreateColorContextFromWicColorContext: Some(d2d_device_context_CreateColorContextFromWicColorContext),
    CreateBitmapFromDxgiSurface: Some(d2d_device_context_CreateBitmapFromDxgiSurface),
    CreateEffect: Some(d2d_device_context_CreateEffect),
    ID2D1DeviceContext_CreateGradientStopCollection: Some(d2d_device_context_ID2D1DeviceContext_CreateGradientStopCollection),
    CreateImageBrush: Some(d2d_device_context_CreateImageBrush),
    ID2D1DeviceContext_CreateBitmapBrush: Some(d2d_device_context_ID2D1DeviceContext_CreateBitmapBrush),
    CreateCommandList: Some(d2d_device_context_CreateCommandList),
    IsDxgiFormatSupported: Some(d2d_device_context_IsDxgiFormatSupported),
    IsBufferPrecisionSupported: Some(d2d_device_context_IsBufferPrecisionSupported),
    GetImageLocalBounds: Some(d2d_device_context_GetImageLocalBounds),
    GetImageWorldBounds: Some(d2d_device_context_GetImageWorldBounds),
    GetGlyphRunWorldBounds: Some(d2d_device_context_GetGlyphRunWorldBounds),
    GetDevice: Some(d2d_device_context_GetDevice),
    SetTarget: Some(d2d_device_context_SetTarget),
    GetTarget: Some(d2d_device_context_GetTarget),
    SetRenderingControls: Some(d2d_device_context_SetRenderingControls),
    GetRenderingControls: Some(d2d_device_context_GetRenderingControls),
    SetPrimitiveBlend: Some(d2d_device_context_SetPrimitiveBlend),
    GetPrimitiveBlend: Some(d2d_device_context_GetPrimitiveBlend),
    SetUnitMode: Some(d2d_device_context_SetUnitMode),
    GetUnitMode: Some(d2d_device_context_GetUnitMode),
    ID2D1DeviceContext_DrawGlyphRun: Some(d2d_device_context_ID2D1DeviceContext_DrawGlyphRun),
    DrawImage: Some(d2d_device_context_DrawImage),
    DrawGdiMetafile: Some(d2d_device_context_DrawGdiMetafile),
    ID2D1DeviceContext_DrawBitmap: Some(d2d_device_context_ID2D1DeviceContext_DrawBitmap),
    ID2D1DeviceContext_PushLayer: Some(d2d_device_context_ID2D1DeviceContext_PushLayer),
    InvalidateEffectInputRectangle: Some(d2d_device_context_InvalidateEffectInputRectangle),
    GetEffectInvalidRectangleCount: Some(d2d_device_context_GetEffectInvalidRectangleCount),
    GetEffectInvalidRectangles: Some(d2d_device_context_GetEffectInvalidRectangles),
    GetEffectRequiredInputRectangles: Some(d2d_device_context_GetEffectRequiredInputRectangles),
    ID2D1DeviceContext_FillOpacityMask: Some(d2d_device_context_ID2D1DeviceContext_FillOpacityMask),
    CreateFilledGeometryRealization: Some(d2d_device_context_CreateFilledGeometryRealization),
    CreateStrokedGeometryRealization: Some(d2d_device_context_CreateStrokedGeometryRealization),
    DrawGeometryRealization: Some(d2d_device_context_DrawGeometryRealization),
    CreateInk: Some(d2d_device_context_CreateInk),
    CreateInkStyle: Some(d2d_device_context_CreateInkStyle),
    CreateGradientMesh: Some(d2d_device_context_CreateGradientMesh),
    CreateImageSourceFromWic: Some(d2d_device_context_CreateImageSourceFromWic),
    CreateLookupTable3D: Some(d2d_device_context_CreateLookupTable3D),
    CreateImageSourceFromDxgi: Some(d2d_device_context_CreateImageSourceFromDxgi),
    GetGradientMeshWorldBounds: Some(d2d_device_context_GetGradientMeshWorldBounds),
    DrawInk: Some(d2d_device_context_DrawInk),
    DrawGradientMesh: Some(d2d_device_context_DrawGradientMesh),
    ID2D1DeviceContext2_DrawGdiMetafile: Some(d2d_device_context_ID2D1DeviceContext2_DrawGdiMetafile),
    CreateTransformedImageSource: Some(d2d_device_context_CreateTransformedImageSource),
    CreateSpriteBatch: Some(d2d_device_context_CreateSpriteBatch),
    DrawSpriteBatch: Some(d2d_device_context_DrawSpriteBatch),
    CreateSvgGlyphStyle: Some(d2d_device_context_CreateSvgGlyphStyle),
    ID2D1DeviceContext4_DrawText: Some(d2d_device_context_ID2D1DeviceContext4_DrawText),
    ID2D1DeviceContext4_DrawTextLayout: Some(d2d_device_context_ID2D1DeviceContext4_DrawTextLayout),
    DrawColorBitmapGlyphRun: Some(d2d_device_context_DrawColorBitmapGlyphRun),
    DrawSvgGlyphRun: Some(d2d_device_context_DrawSvgGlyphRun),
    GetColorBitmapGlyphImage: Some(d2d_device_context_GetColorBitmapGlyphImage),
    GetSvgGlyphImage: Some(d2d_device_context_GetSvgGlyphImage),
    CreateSvgDocument: Some(d2d_device_context_CreateSvgDocument),
    DrawSvgDocument: Some(d2d_device_context_DrawSvgDocument),
    CreateColorContextFromDxgiColorSpace: Some(d2d_device_context_CreateColorContextFromDxgiColorSpace),
    CreateColorContextFromSimpleColorProfile: Some(d2d_device_context_CreateColorContextFromSimpleColorProfile),
    BlendImage: Some(d2d_device_context_BlendImage),
};

/// device.c:3323 `static const IDWriteTextRendererVtbl d2d_text_renderer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_text_renderer_vtbl: IDWriteTextRendererVtbl = IDWriteTextRendererVtbl {
    QueryInterface: Some(d2d_text_renderer_QueryInterface),
    AddRef: Some(d2d_text_renderer_AddRef),
    Release: Some(d2d_text_renderer_Release),
    IsPixelSnappingDisabled: Some(d2d_text_renderer_IsPixelSnappingDisabled),
    GetCurrentTransform: Some(d2d_text_renderer_GetCurrentTransform),
    GetPixelsPerDip: Some(d2d_text_renderer_GetPixelsPerDip),
    DrawGlyphRun: Some(d2d_text_renderer_DrawGlyphRun),
    DrawUnderline: Some(d2d_text_renderer_DrawUnderline),
    DrawStrikethrough: Some(d2d_text_renderer_DrawStrikethrough),
    DrawInlineObject: Some(d2d_text_renderer_DrawInlineObject),
};

/// device.c:3448 `static const ID2D1GdiInteropRenderTargetVtbl d2d_gdi_interop_render_target_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_gdi_interop_render_target_vtbl: ID2D1GdiInteropRenderTargetVtbl = ID2D1GdiInteropRenderTargetVtbl {
    QueryInterface: Some(d2d_gdi_interop_render_target_QueryInterface),
    AddRef: Some(d2d_gdi_interop_render_target_AddRef),
    Release: Some(d2d_gdi_interop_render_target_Release),
    GetDC: Some(d2d_gdi_interop_render_target_GetDC),
    ReleaseDC: Some(d2d_gdi_interop_render_target_ReleaseDC),
};

/// device.c:4497 `static const ID2D1Device6Vtbl d2d_device_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_device_vtbl: ID2D1Device6Vtbl = ID2D1Device6Vtbl {
    QueryInterface: Some(d2d_device_QueryInterface),
    AddRef: Some(d2d_device_AddRef),
    Release: Some(d2d_device_Release),
    GetFactory: Some(d2d_device_GetFactory),
    CreateDeviceContext: Some(d2d_device_CreateDeviceContext),
    CreatePrintControl: Some(d2d_device_CreatePrintControl),
    SetMaximumTextureMemory: Some(d2d_device_SetMaximumTextureMemory),
    GetMaximumTextureMemory: Some(d2d_device_GetMaximumTextureMemory),
    ClearResources: Some(d2d_device_ClearResources),
    GetRenderingPriority: Some(d2d_device_GetRenderingPriority),
    SetRenderingPriority: Some(d2d_device_SetRenderingPriority),
    ID2D1Device1_CreateDeviceContext: Some(d2d_device_CreateDeviceContext1),
    ID2D1Device2_CreateDeviceContext: Some(d2d_device_ID2D1Device2_CreateDeviceContext),
    FlushDeviceContexts: Some(d2d_device_FlushDeviceContexts),
    GetDxgiDevice: Some(d2d_device_GetDxgiDevice),
    ID2D1Device3_CreateDeviceContext: Some(d2d_device_ID2D1Device3_CreateDeviceContext),
    ID2D1Device4_CreateDeviceContext: Some(d2d_device_ID2D1Device4_CreateDeviceContext),
    SetMaximumColorGlyphCacheMemory: Some(d2d_device_SetMaximumColorGlyphCacheMemory),
    GetMaximumColorGlyphCacheMemory: Some(d2d_device_GetMaximumColorGlyphCacheMemory),
    ID2D1Device5_CreateDeviceContext: Some(d2d_device_ID2D1Device5_CreateDeviceContext),
    ID2D1Device6_CreateDeviceContext: Some(d2d_device_ID2D1Device6_CreateDeviceContext),
};
